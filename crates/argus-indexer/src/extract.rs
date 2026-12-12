use crate::exclusions::{is_binary_ext, is_text_ext};
use argus_core::config::IndexingConfig;
use argus_core::models::DocKind;
use std::path::Path;

/// Result of trying to read a file.
#[derive(Debug, Clone)]
pub struct Extracted {
    pub text: Option<String>,
    pub kind: DocKind,
    /// Always set when `text` is `None`: the UI must be able to explain why a
    /// document is metadata-only instead of implying it was understood.
    pub note: Option<String>,
    pub bytes_read: u64,
}

impl Extracted {
    fn metadata(note: impl Into<String>) -> Self {
        Self {
            text: None,
            kind: DocKind::Metadata,
            note: Some(note.into()),
            bytes_read: 0,
        }
    }
}

/// Maximum bytes we are willing to read for a single document, regardless of
/// configuration, so a misconfiguration cannot OOM the app.
const HARD_CAP_BYTES: u64 = 16 * 1024 * 1024;

pub fn extract(path: &Path, size: u64, cfg: &IndexingConfig) -> Extracted {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();

    if is_binary_ext(&ext) {
        return Extracted::metadata(match ext.as_str() {
            "pdf" => "PDF text extraction is not enabled in this version; indexed by name only.",
            "doc" | "docx" | "xls" | "xlsx" | "ppt" | "pptx" => {
                "Office document text extraction is not enabled in this version; indexed by name only."
            }
            _ => "Binary file; indexed by name only.",
        });
    }

    if size > cfg.max_file_bytes {
        return Extracted::metadata(format!(
            "File is larger than the {} content limit; indexed by name only.",
            argus_core::ids::Bytes(cfg.max_file_bytes).as_human()
        ));
    }
    if size > HARD_CAP_BYTES {
        return Extracted::metadata("File exceeds the hard extraction cap; indexed by name only.");
    }

    // Unknown extension: try text, but only if the whole file is <= limit.
    if !is_text_ext(&ext) && !ext.is_empty() && ext != "log" {
        // Unknown types are attempted as text only when they look textual;
        // this keeps extensionless README-ish files discoverable without
        // pretending arbitrary binaries are text.
        if !looks_textual(path, size) {
            return Extracted::metadata("Unrecognised binary format; indexed by name only.");
        }
    }

    match std::fs::read(path) {
        Ok(bytes) => {
            let read = bytes.len() as u64;
            match String::from_utf8(bytes) {
                Ok(text) => {
                    if text.trim().is_empty() {
                        return Extracted {
                            text: None,
                            kind: DocKind::Text,
                            note: Some("File is empty.".into()),
                            bytes_read: read,
                        };
                    }
                    Extracted {
                        text: Some(text),
                        kind: DocKind::Text,
                        note: None,
                        bytes_read: read,
                    }
                }
                Err(_) => {
                    Extracted::metadata("File is not valid UTF-8 text; indexed by name only.")
                }
            }
        }
        Err(err) => Extracted {
            text: None,
            kind: DocKind::Metadata,
            note: Some(format!("Could not read file: {err}")),
            bytes_read: 0,
        },
    }
}

/// Heuristic: sample the first 4 KiB; if it parses as UTF-8 with few control
/// characters it is probably text.
fn looks_textual(path: &Path, size: u64) -> bool {
    use std::io::Read;
    let Ok(mut file) = std::fs::File::open(path) else {
        return false;
    };
    let mut buf = vec![0u8; size.min(4096) as usize];
    let Ok(n) = file.read(&mut buf) else {
        return false;
    };
    buf.truncate(n);
    if buf.is_empty() {
        return true;
    }
    if std::str::from_utf8(&buf).is_err() {
        return false;
    }
    let control = buf.iter().filter(|b| **b < 0x09).count();
    control * 100 / buf.len() < 5
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn write_tmp(dir: &Path, name: &str, bytes: &[u8]) -> std::path::PathBuf {
        let path = dir.join(name);
        let mut f = std::fs::File::create(&path).unwrap();
        f.write_all(bytes).unwrap();
        path
    }

    #[test]
    fn reads_markdown() {
        let tmp = tempfile::tempdir().unwrap();
        let path = write_tmp(tmp.path(), "a.md", b"# Title\n\nBody");
        let out = extract(&path, 13, &IndexingConfig::default());
        assert_eq!(out.kind, DocKind::Text);
        assert!(out.text.unwrap().contains("Title"));
        assert!(out.note.is_none());
    }

    #[test]
    fn pdf_is_metadata_with_an_honest_note() {
        let tmp = tempfile::tempdir().unwrap();
        let path = write_tmp(tmp.path(), "a.pdf", b"%PDF-1.4");
        let out = extract(&path, 8, &IndexingConfig::default());
        assert_eq!(out.kind, DocKind::Metadata);
        assert!(out.note.unwrap().contains("PDF"));
    }

    #[test]
    fn oversized_files_are_metadata() {
        let tmp = tempfile::tempdir().unwrap();
        let path = write_tmp(tmp.path(), "big.txt", b"hello");
        let cfg = IndexingConfig {
            max_file_bytes: 2,
            ..Default::default()
        };
        let out = extract(&path, 5, &cfg);
        assert_eq!(out.kind, DocKind::Metadata);
        assert!(out.note.unwrap().contains("content limit"));
    }

    #[test]
    fn invalid_utf8_is_not_guessed() {
        let tmp = tempfile::tempdir().unwrap();
        let path = write_tmp(tmp.path(), "x.dat", &[0xff, 0xfe, 0x00, 0x01]);
        let out = extract(&path, 4, &IndexingConfig::default());
        assert!(out.text.is_none());
    }
}
