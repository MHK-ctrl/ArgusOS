//! Incremental, opt-in indexing for the Neural File System.
//!
//! Rules that this crate enforces, all covered by tests:
//! * Only folders the user added are ever walked.
//! * Symlinks are skipped by default.
//! * Build output, dependencies, caches and credential files are excluded.
//! * Files above the size limit are recorded as metadata, never as content.
//! * Re-indexing is incremental: unchanged `(size, mtime)` is a no-op.
//! * Removed files are removed from the index.

mod chunk;
mod exclusions;
mod extract;
mod scan;

pub use chunk::chunk_text;
pub use scan::{index_folder, CancelToken, Progress};

/// Raised when the caller cancelled indexing; nothing is left half-written
/// because each document is committed in its own transaction.
#[derive(Debug, Clone, Copy)]
pub struct Cancelled;

#[cfg(test)]
mod tests;
