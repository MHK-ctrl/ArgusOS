use crate::chunk::chunk_text;
use crate::exclusions::{matches_gitignore, read_gitignore, should_skip_dir};
use crate::extract::extract;
use argus_core::config::IndexingConfig;
use argus_core::error::{ArgusError, Result};
use argus_core::ids::{new_id, now_ms, Timestamp};
use argus_core::models::{DocKind, Document, Folder, IndexReport};
use argus_storage::{Db, StoredChunk};
use std::collections::HashSet;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Instant;
use walkdir::WalkDir;

/// Cooperative cancellation, checked between files so a cancelled index stops
/// quickly without leaving a half-written document behind (each document is
/// committed atomically by storage).
#[derive(Debug, Clone, Default)]
pub struct CancelToken(Arc<AtomicBool>);

impl CancelToken {
    pub fn new() -> Self {
        Self(Arc::new(AtomicBool::new(false)))
    }
    pub fn cancel(&self) {
        self.0.store(true, Ordering::SeqCst);
    }
    pub fn is_cancelled(&self) -> bool {
        self.0.load(Ordering::SeqCst)
    }
}

/// Progress snapshot. Counts are always real; there is deliberately no
/// percentage, because the total number of eligible files is unknown until the
/// walk finishes.
#[derive(Debug, Clone, Copy, Default)]
pub struct Progress {
    pub scanned: u64,
    pub added: u64,
    pub updated: u64,
    pub skipped: u64,
    pub bytes_read: u64,
}

/// Index one approved folder incrementally.
///
/// `on_progress` is called at most every 100 files or 250 ms, so a large tree
/// produces a steady stream without flooding the IPC channel.
pub fn index_folder(
    db: &Db,
    folder: &Folder,
    cfg: &IndexingConfig,
    cancel: &CancelToken,
    on_progress: &mut dyn FnMut(Progress),
) -> Result<IndexReport> {
    let started = Instant::now();
    let root = std::path::PathBuf::from(&folder.path);
    if !root.is_dir() {
        return Err(ArgusError::Invalid(format!(
            "{} is no longer a directory; remove it or re-add it",
            folder.path
        )));
    }

    let mut report = IndexReport::empty(&folder.id);
    let mut seen: HashSet<String> = HashSet::new();
    let mut last_emit = Instant::now();
    let root_gitignore = if cfg.respect_gitignore {
        read_gitignore(&root)
    } else {
        Vec::new()
    };

    let walker = WalkDir::new(&root)
        .follow_links(cfg.follow_symlinks)
        .sort_by_file_name();
    let mut iter = walker.into_iter();

    while let Some(entry) = iter.next() {
        if cancel.is_cancelled() {
            break;
        }
        let entry = match entry {
            Ok(e) => e,
            Err(_) => {
                report.skipped += 1;
                continue;
            }
        };
        let path = entry.path().to_path_buf();
        let name = entry.file_name().to_string_lossy().to_string();

        if entry.file_type().is_dir() {
            if should_skip_dir(&name) || (!cfg.include_hidden && name.starts_with('.')) {
                // Counted so the UI can explain that work was skipped, not lost.
                if entry.depth() > 0 {
                    report.skipped += 1;
                }
                iter.skip_current_dir();
            }
            continue;
        }
        if entry.file_type().is_symlink() {
            // Default policy: never follow a link, even if the walker is told
            // to follow, unless the user explicitly opted in.
            if !cfg.follow_symlinks {
                report.skipped += 1;
                continue;
            }
        }
        if !entry.file_type().is_file() {
            report.skipped += 1;
            continue;
        }
        if !cfg.include_hidden && name.starts_with('.') {
            report.skipped += 1;
            continue;
        }
        // Credentials and key material are never indexed, even inside an
        // approved folder.
        if argus_security::paths::is_denied_path(&path) {
            report.skipped += 1;
            continue;
        }
        let rel = path
            .strip_prefix(&root)
            .unwrap_or(&path)
            .to_string_lossy()
            .to_string();
        if cfg.respect_gitignore && matches_gitignore(&name, &rel, &root_gitignore) {
            report.skipped += 1;
            continue;
        }
        let Ok(meta) = entry.metadata() else {
            report.skipped += 1;
            continue;
        };
        let size = meta.len();
        let mtime = meta
            .modified()
            .ok()
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map(|d| d.as_millis() as i64)
            .unwrap_or(0);
        let path_str = path.to_string_lossy().to_string();

        report.scanned += 1;
        seen.insert(path_str.clone());

        let existing = db.existing_document_state(&path_str)?;
        let was_existing = existing.is_some();
        if let Some((_, existing_size, existing_mtime)) = &existing {
            if *existing_size == size as i64 && *existing_mtime == mtime {
                report.unchanged += 1;
                continue;
            }
        }

        let extracted = extract(&path, size, cfg);
        report.bytes_read += extracted.bytes_read;

        let chunks: Vec<StoredChunk> = match &extracted.text {
            Some(text) => chunk_text(
                text,
                cfg.chunk_chars as usize,
                cfg.max_chunks_per_doc as usize,
            )
            .into_iter()
            .enumerate()
            .map(|(ord, text)| StoredChunk {
                ord: ord as i64,
                text,
            })
            .collect(),
            None => Vec::new(),
        };

        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or_default()
            .to_ascii_lowercase();
        let doc = Document {
            id: existing
                .as_ref()
                .map(|(id, _, _)| id.clone())
                .unwrap_or_else(|| new_id("doc")),
            folder_id: folder.id.clone(),
            path: path_str,
            rel_path: rel,
            name: name.clone(),
            ext,
            size,
            mtime,
            kind: if chunks.is_empty() {
                extracted.kind
            } else {
                DocKind::Text
            },
            indexed_at: Timestamp(now_ms()),
            extract_note: extracted.note.clone(),
        };
        db.upsert_document(&doc, &chunks)?;
        if was_existing {
            report.updated += 1;
        } else {
            report.added += 1;
        }

        let now = Instant::now();
        if report.scanned.is_multiple_of(100) || now.duration_since(last_emit).as_millis() >= 250 {
            last_emit = now;
            on_progress(Progress {
                scanned: report.scanned,
                added: report.added,
                updated: report.updated,
                skipped: report.skipped,
                bytes_read: report.bytes_read,
            });
        }
    }

    // Removals: anything recorded for this folder that we did not see.
    if !cancel.is_cancelled() {
        let recorded = db.document_paths_in_folder(&folder.id)?;
        let stale: Vec<String> = recorded
            .into_iter()
            .filter(|(_, path)| !seen.contains(path))
            .map(|(id, _)| id)
            .collect();
        report.removed = stale.len() as u64;
        db.delete_documents(&stale)?;
    }

    db.mark_folder_indexed(&folder.id)?;
    report.duration_ms = started.elapsed().as_millis() as u64;
    Ok(report)
}
