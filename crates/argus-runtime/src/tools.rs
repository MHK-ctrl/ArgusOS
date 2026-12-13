use argus_security::PathPolicy;
use std::io::Read;
use std::path::Path;

/// Result of an attempt to use a capability.
#[derive(Debug, Clone, serde::Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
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
/// The file is opened through `PathPolicy::open_read`, which re-verifies the
/// opened descriptor's real path against the approved roots, and only regular
/// files are read (a FIFO or device could otherwise block or leak).
pub fn read_text_file(policy: &PathPolicy, path: &Path) -> ToolOutcome {
    let (file, resolved) = match policy.open_read(path) {
        Ok(opened) => opened,
        Err(err) => {
            return ToolOutcome::Denied {
                reason: err.to_string(),
            }
        }
    };
    let total_bytes = file.metadata().map(|meta| meta.len()).unwrap_or(0);
    let mut bytes = Vec::new();
    match file
        .take(MAX_TOOL_READ_BYTES as u64 + 1)
        .read_to_end(&mut bytes)
    {
        Ok(_) => {
            let truncated = total_bytes > MAX_TOOL_READ_BYTES as u64;
            if bytes.len() > MAX_TOOL_READ_BYTES {
                bytes.truncate(MAX_TOOL_READ_BYTES);
            }
            match String::from_utf8(bytes) {
                Ok(content) => ToolOutcome::Allowed {
                    content,
                    truncated,
                    bytes: total_bytes,
                },
                Err(_) => ToolOutcome::Denied {
                    reason: "file is not valid UTF-8 text".into(),
                },
            }
        }
        Err(err) => ToolOutcome::Denied {
            reason: format!("cannot read {}: {err}", resolved.path.display()),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::io::Write;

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

    #[test]
    fn truncates_large_files_but_reports_the_real_size() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().join("root");
        fs::create_dir_all(&root).unwrap();
        let mut file = fs::File::create(root.join("big.txt")).unwrap();
        file.write_all(&vec![b'a'; MAX_TOOL_READ_BYTES + 10])
            .unwrap();
        drop(file);
        let policy = PathPolicy::new([root.clone()]).unwrap();
        match read_text_file(&policy, &root.join("big.txt")) {
            ToolOutcome::Allowed {
                content,
                truncated,
                bytes,
            } => {
                assert!(truncated);
                assert_eq!(content.len(), MAX_TOOL_READ_BYTES);
                assert_eq!(bytes, MAX_TOOL_READ_BYTES as u64 + 10);
            }
            other => panic!("expected allowed, got {other:?}"),
        }
    }

    #[cfg(unix)]
    #[test]
    fn refuses_to_read_a_fifo() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().join("root");
        fs::create_dir_all(&root).unwrap();
        let fifo = root.join("pipe");
        let status = std::process::Command::new("mkfifo")
            .arg(&fifo)
            .status()
            .expect("mkfifo available on unix");
        assert!(status.success());
        let policy = PathPolicy::new([root]).unwrap();
        match read_text_file(&policy, &fifo) {
            ToolOutcome::Denied { reason } => {
                assert!(reason.contains("regular file"), "got {reason}")
            }
            other => panic!("a FIFO must be denied, got {other:?}"),
        }
    }

    #[test]
    fn protected_names_are_denied() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().join("root");
        fs::create_dir_all(&root).unwrap();
        fs::write(root.join(".env"), "TOKEN=1").unwrap();
        let policy = PathPolicy::new([root.clone()]).unwrap();
        assert!(matches!(
            read_text_file(&policy, &root.join(".env")),
            ToolOutcome::Denied { .. }
        ));
    }
}
