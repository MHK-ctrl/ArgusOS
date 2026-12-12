use argus_core::permissions::Capability;
use argus_security::PathPolicy;
use std::path::Path;

/// Result of an attempt to use a capability.
#[derive(Debug, Clone)]
pub enum ToolOutcome {
    Allowed {
        content: String,
        truncated: bool,
        bytes: u64,
    },
    Denied {
        reason: String,
    },
}

const MAX_TOOL_READ_BYTES: usize = 256 * 1024;

/// Read a file on behalf of an agent.
///
/// The policy check happens *here*, outside the model. The caller passes the
/// agent's approved roots; a denied result is a normal outcome, not an error.
pub fn read_text_file(policy: &PathPolicy, path: &Path) -> ToolOutcome {
    let resolved = match policy.resolve(path, Capability::FilesystemRead) {
        Ok(resolved) => resolved,
        Err(err) => {
            return ToolOutcome::Denied {
                reason: err.to_string(),
            }
        }
    };
    match std::fs::read(&resolved.path) {
        Ok(bytes) => {
            let bytes_len = bytes.len() as u64;
            let truncated = bytes.len() > MAX_TOOL_READ_BYTES;
            let slice = if truncated {
                &bytes[..MAX_TOOL_READ_BYTES]
            } else {
                &bytes[..]
            };
            match String::from_utf8(slice.to_vec()) {
                Ok(content) => ToolOutcome::Allowed {
                    content,
                    truncated,
                    bytes: bytes_len,
                },
                Err(_) => ToolOutcome::Denied {
                    reason: "file is not valid UTF-8 text".into(),
                },
            }
        }
        Err(err) => ToolOutcome::Denied {
            reason: format!("cannot read file: {err}"),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn reads_inside_and_denies_outside() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().join("root");
        fs::create_dir_all(&root).unwrap();
        fs::write(root.join("a.md"), "hello").unwrap();
        fs::write(tmp.path().join("secret.txt"), "nope").unwrap();
        let policy = PathPolicy::new([root.clone()]).unwrap();

        match read_text_file(&policy, &root.join("a.md")) {
            ToolOutcome::Allowed { content, .. } => assert_eq!(content, "hello"),
            other => panic!("expected allowed, got {other:?}"),
        }
        match read_text_file(&policy, &tmp.path().join("secret.txt")) {
            ToolOutcome::Denied { reason } => assert!(reason.contains("outside")),
            other => panic!("expected denied, got {other:?}"),
        }
    }
}
