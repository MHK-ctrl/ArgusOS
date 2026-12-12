use serde_json::Value;

/// Patterns that indicate a credential. Plain substrings, so this module has no
/// regex dependency.
const SECRET_PREFIXES: &[&str] = &[
    "sk-",
    "sk_live_",
    "ghp_",
    "gho_",
    "ghs_",
    "github_pat_",
    "xoxb-",
    "xoxp-",
    "AKIA",
    "AIza",
    "eyJhbGci", // JWT header
];

const SENSITIVE_KEYS: &[&str] = &[
    "password",
    "passwd",
    "secret",
    "token",
    "api_key",
    "apikey",
    "api-key",
    "authorization",
    "cookie",
    "private_key",
    "privatekey",
    "access_key",
];

/// Redact credentials from free text. Returns the redacted text and whether
/// anything changed.
pub fn redact_text(input: &str) -> (String, bool) {
    let mut changed = false;

    // 1. PEM blocks are removed wholesale: their body is the secret.
    if input.contains("-----BEGIN") {
        let mut output = String::with_capacity(input.len());
        let mut skipping = false;
        for line in input.lines() {
            if line.contains("-----BEGIN") {
                skipping = true;
                output.push_str("-----BEGIN [redacted]-----\n");
                continue;
            }
            if skipping {
                if line.contains("-----END") {
                    skipping = false;
                    output.push_str("-----END [redacted]-----\n");
                }
                continue;
            }
            output.push_str(line);
            output.push('\n');
        }
        return (output.trim_end().to_string(), true);
    }

    // 2. Known token prefixes anywhere in the text.
    let mut result = input.to_string();
    for prefix in SECRET_PREFIXES {
        let mut from = 0;
        while let Some(rel) = result[from..].find(prefix) {
            let start = from + rel;
            let mut end = start + prefix.len();
            for (offset, ch) in result[start + prefix.len()..].char_indices() {
                if ch.is_ascii_alphanumeric() || ch == '_' || ch == '-' || ch == '.' {
                    end = start + prefix.len() + offset + ch.len_utf8();
                } else {
                    break;
                }
            }
            if end.saturating_sub(start) <= prefix.len() + 6 {
                // Too short to be a real credential; skip past it.
                from = start + prefix.len();
                if from >= result.len() {
                    break;
                }
                continue;
            }
            result.replace_range(start..end, "[redacted]");
            changed = true;
            from = start + "[redacted]".len();
            if from >= result.len() {
                break;
            }
        }
    }

    // 3. `Bearer <token>` regardless of casing.
    let mut cursor = 0;
    loop {
        let lower = result.to_ascii_lowercase();
        if cursor >= lower.len() {
            break;
        }
        let Some(rel) = lower[cursor..].find("bearer ") else {
            break;
        };
        let value_start = cursor + rel + "bearer ".len();
        if value_start >= result.len() {
            break;
        }
        let value_end = result[value_start..]
            .find(|c: char| c.is_whitespace() || c == '"' || c == '\'')
            .map(|o| value_start + o)
            .unwrap_or(result.len());
        if value_end.saturating_sub(value_start) > 8 {
            result.replace_range(value_start..value_end, "[redacted]");
            changed = true;
        }
        let next = value_start + "[redacted]".len();
        if next <= cursor {
            break;
        }
        cursor = next;
    }

    // 4. `key = value` / `key: value` pairs, one line at a time. Only explicit
    //    separators are treated as assignments, so prose containing the word
    //    "token" is not mangled.
    let mut output = String::with_capacity(result.len());
    for line in result.lines() {
        let lower = line.to_ascii_lowercase();
        let mut line_out = line.to_string();
        if let Some((key_pos, key_len)) = SENSITIVE_KEYS
            .iter()
            .filter_map(|key| lower.find(key).map(|p| (p, key.len())))
            .min_by_key(|(p, _)| *p)
        {
            let after_key = key_pos + key_len;
            if let Some(sep_offset) = line[after_key..].find(['=', ':']) {
                let value_start = after_key + sep_offset + 1;
                let rest = &line[value_start..];
                let leading = rest.len() - rest.trim_start().len();
                let candidate_end = rest[leading..]
                    .find(|c: char| c.is_whitespace() || c == ',' || c == ';' || c == '"')
                    .map(|o| leading + o)
                    .unwrap_or(rest.len());
                let candidate = &rest[leading..candidate_end];
                if candidate.len() >= 4 {
                    line_out = format!(
                        "{}{}[redacted]{}",
                        &line[..value_start + leading],
                        "",
                        &rest[candidate_end..]
                    );
                    changed = true;
                }
            }
        }
        output.push_str(&line_out);
        output.push('\n');
    }

    (output.trim_end_matches('\n').to_string(), changed)
}

/// Recursively redact a JSON value, including values under sensitive keys.
pub fn redact_json(value: &Value) -> (Value, bool) {
    let mut changed = false;
    let redacted = walk(value, &mut changed);
    (redacted, changed)
}

fn walk(value: &Value, changed: &mut bool) -> Value {
    match value {
        Value::Object(map) => {
            let mut out = serde_json::Map::new();
            for (k, v) in map {
                let key_lower = k.to_ascii_lowercase();
                let key_is_sensitive = SENSITIVE_KEYS.iter().any(|s| {
                    key_lower == *s
                        || key_lower.ends_with(&format!("_{s}"))
                        || key_lower.ends_with(&format!("-{s}"))
                });
                if key_is_sensitive {
                    if let Value::String(text) = v {
                        if !text.is_empty() {
                            out.insert(k.clone(), Value::String("[redacted]".into()));
                            *changed = true;
                            continue;
                        }
                    }
                }
                out.insert(k.clone(), walk(v, changed));
            }
            Value::Object(out)
        }
        Value::Array(items) => Value::Array(items.iter().map(|item| walk(item, changed)).collect()),
        Value::String(text) => {
            let (redacted, did) = redact_text(text);
            if did {
                *changed = true;
            }
            Value::String(redacted)
        }
        other => other.clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn redacts_assignment_style_secrets() {
        let (out, changed) =
            redact_text("OPENAI_API_KEY=sk-abcdefghijklmnop1234567890\nplain text stays");
        assert!(changed);
        assert!(!out.contains("sk-abcdefghijklmnop"), "{out}");
        assert!(out.contains("plain text stays"));
    }

    #[test]
    fn redacts_bearer_tokens() {
        let (out, changed) = redact_text("Authorization: Bearer eyJhbGciOiJIUzI1NiJ9abcdef");
        assert!(changed);
        assert!(!out.contains("eyJhbGci"), "{out}");
    }

    #[test]
    fn leaves_ordinary_prose_alone() {
        let source =
            "The project ships in March; the token budget is fine and the secret sauce is people.";
        let (out, changed) = redact_text(source);
        assert!(!changed, "{out}");
        assert_eq!(out, source);
    }

    #[test]
    fn redacts_pem_blocks() {
        let (out, _) = redact_text(
            "before\n-----BEGIN RSA PRIVATE KEY-----\nMIIEow\n-----END RSA PRIVATE KEY-----\nafter",
        );
        assert!(!out.contains("MIIEow"), "{out}");
        assert!(out.contains("before"));
        assert!(out.contains("after"));
    }

    #[test]
    fn json_keys_are_redacted() {
        let (value, changed) = redact_json(&json!({
            "provider": "local",
            "apiKey": "something-secret",
            "detail": "nothing to see",
        }));
        assert!(changed);
        assert_eq!(value["apiKey"], json!("[redacted]"));
        assert_eq!(value["provider"], json!("local"));
    }

    #[test]
    fn nested_json_is_walked() {
        let (value, changed) = redact_json(&json!({"outer": [{"token": "abc123"}, {"ok": true}]}));
        assert!(changed);
        assert_eq!(value["outer"][0]["token"], json!("[redacted]"));
        assert_eq!(value["outer"][1]["ok"], json!(true));
    }
}
