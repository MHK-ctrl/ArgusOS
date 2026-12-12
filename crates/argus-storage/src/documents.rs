use crate::db::Db;
use argus_core::error::Result;
use argus_core::ids::Timestamp;
use argus_core::models::{DocKind, Document, SearchHit, SearchQuery};
use rusqlite::{params, OptionalExtension};

/// A chunk ready to be written next to its document.
#[derive(Debug, Clone)]
pub struct StoredChunk {
    pub ord: i64,
    pub text: String,
}

/// How many chunks to read back for previews.
#[derive(Debug, Clone)]
pub struct SearchOptions {
    pub limit: u32,
    pub folder_id: Option<String>,
}

impl From<SearchQuery> for SearchOptions {
    fn from(q: SearchQuery) -> Self {
        Self {
            limit: q.limit.clamp(1, 200),
            folder_id: q.folder_id,
        }
    }
}

impl Db {
    /// Insert or replace a document and its chunks atomically.
    pub fn upsert_document(&self, doc: &Document, chunks: &[StoredChunk]) -> Result<()> {
        self.with_conn_mut(|conn| {
            let tx = conn.transaction()?;
            tx.execute(
                "INSERT INTO documents
                   (id, folder_id, path, rel_path, name, ext, size, mtime, kind, indexed_at, extract_note)
                 VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11)
                 ON CONFLICT(path) DO UPDATE SET
                   folder_id = excluded.folder_id,
                   rel_path  = excluded.rel_path,
                   name      = excluded.name,
                   ext       = excluded.ext,
                   size      = excluded.size,
                   mtime     = excluded.mtime,
                   kind      = excluded.kind,
                   indexed_at= excluded.indexed_at,
                   extract_note = excluded.extract_note",
                params![
                    doc.id,
                    doc.folder_id,
                    doc.path,
                    doc.rel_path,
                    doc.name,
                    doc.ext,
                    doc.size as i64,
                    doc.mtime,
                    kind_str(doc.kind),
                    doc.indexed_at.0,
                    doc.extract_note,
                ],
            )?;
            // Replacing content: drop old chunks (the FTS delete trigger fires).
            tx.execute("DELETE FROM chunks WHERE document_id = ?1", params![doc.id])?;
            {
                let mut stmt =
                    tx.prepare("INSERT INTO chunks (document_id, ord, text) VALUES (?1, ?2, ?3)")?;
                for chunk in chunks {
                    stmt.execute(params![doc.id, chunk.ord, chunk.text])?;
                }
            }
            tx.commit()?;
            Ok(())
        })
    }

    /// Cheap incremental check: a file is unchanged when size and mtime match.
    pub fn existing_document_state(&self, path: &str) -> Result<Option<(String, i64, i64)>> {
        self.with_conn(|conn| {
            let mut stmt = conn.prepare("SELECT id, size, mtime FROM documents WHERE path = ?1")?;
            let row = stmt
                .query_row(params![path], |r| {
                    Ok((
                        r.get::<_, String>(0)?,
                        r.get::<_, i64>(1)?,
                        r.get::<_, i64>(2)?,
                    ))
                })
                .optional()?;
            Ok(row)
        })
    }

    pub fn document_paths_in_folder(&self, folder_id: &str) -> Result<Vec<(String, String)>> {
        self.with_conn(|conn| {
            let mut stmt = conn.prepare("SELECT id, path FROM documents WHERE folder_id = ?1")?;
            let rows = stmt
                .query_map(params![folder_id], |r| {
                    Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))
                })?
                .collect::<std::result::Result<Vec<_>, _>>()?;
            Ok(rows)
        })
    }

    pub fn delete_documents(&self, ids: &[String]) -> Result<()> {
        if ids.is_empty() {
            return Ok(());
        }
        self.with_conn_mut(|conn| {
            let tx = conn.transaction()?;
            {
                let mut stmt = tx.prepare("DELETE FROM documents WHERE id = ?1")?;
                for id in ids {
                    stmt.execute(params![id])?;
                }
            }
            tx.commit()?;
            Ok(())
        })
    }

    pub fn get_document(&self, id: &str) -> Result<Option<Document>> {
        self.with_conn(|conn| {
            let mut stmt = conn.prepare(
                "SELECT id, folder_id, path, rel_path, name, ext, size, mtime, kind, indexed_at, extract_note
                 FROM documents WHERE id = ?1",
            )?;
            Ok(stmt.query_row(params![id], map_document).optional()?)
        })
    }

    /// Full text of a document, for the preview pane. Bounded so the IPC layer
    /// never has to move an unbounded string.
    pub fn document_text(&self, id: &str, max_chars: usize) -> Result<String> {
        self.with_conn(|conn| {
            let mut stmt =
                conn.prepare("SELECT text FROM chunks WHERE document_id = ?1 ORDER BY ord ASC")?;
            let rows = stmt
                .query_map(params![id], |r| r.get::<_, String>(0))?
                .collect::<std::result::Result<Vec<_>, _>>()?;
            let mut out = String::new();
            for part in rows {
                if out.len() >= max_chars {
                    break;
                }
                out.push_str(&part);
            }
            if out.len() > max_chars {
                let mut cut = max_chars;
                while cut > 0 && !out.is_char_boundary(cut) {
                    cut -= 1;
                }
                out.truncate(cut);
                out.push('…');
            }
            Ok(out)
        })
    }

    /// Lexical search over chunk text, ranked with bm25, with the matched
    /// excerpt returned so the UI can show *why* a document matched.
    ///
    /// Strategy: an `AND` query first (precise). If nothing matches, retry with
    /// `OR` over the meaningful terms, because people ask full questions while
    /// documents contain keywords. If that also fails, fall back to file names.
    pub fn search(&self, query: &str, opts: SearchOptions) -> Result<Vec<SearchHit>> {
        let trimmed = query.trim();
        if trimmed.is_empty() {
            return Ok(Vec::new());
        }
        if let Some(expr) = fts_expr(trimmed) {
            let hits = self.query_fts(&expr, &opts)?;
            if !hits.is_empty() {
                return Ok(hits);
            }
        }
        if let Some(any) = fts_any_expr(trimmed) {
            let hits = self.query_fts(&any, &opts)?;
            if !hits.is_empty() {
                return Ok(hits);
            }
        }
        self.search_by_name(trimmed, opts)
    }

    fn query_fts(&self, expr: &str, opts: &SearchOptions) -> Result<Vec<SearchHit>> {
        self.with_conn(|conn| {
            let mut stmt = conn.prepare(
                "SELECT d.id, d.folder_id, d.path, d.rel_path, d.name, d.ext, d.size, d.mtime,
                        d.kind, d.indexed_at, d.extract_note,
                        snippet(chunks_fts, 0, '«', '»', '…', 24) AS snip,
                        bm25(chunks_fts) AS score,
                        c.ord
                 FROM chunks_fts
                 JOIN chunks c    ON c.id = chunks_fts.rowid
                 JOIN documents d ON d.id = c.document_id
                 WHERE chunks_fts MATCH ?1
                   AND (?2 IS NULL OR d.folder_id = ?2)
                 ORDER BY score ASC, d.mtime DESC
                 LIMIT ?3",
            )?;
            let rows = stmt
                .query_map(params![expr, opts.folder_id, opts.limit as i64], |row| {
                    let doc = map_document(row)?;
                    Ok(SearchHit {
                        document: doc,
                        excerpt: row.get::<_, String>(11)?.trim().to_string(),
                        score: row.get::<_, f64>(12)?,
                        chunk_index: row.get::<_, i64>(13)?,
                    })
                })?
                .collect::<std::result::Result<Vec<_>, _>>()?;
            Ok(rows)
        })
    }

    /// Name/path fallback: useful for filenames and for metadata-only docs
    /// whose content was never extracted.
    pub fn search_by_name(&self, query: &str, opts: SearchOptions) -> Result<Vec<SearchHit>> {
        let pattern = format!("%{}%", escape_like(query.trim()));
        self.with_conn(|conn| {
            let mut stmt = conn.prepare(
                "SELECT id, folder_id, path, rel_path, name, ext, size, mtime, kind, indexed_at, extract_note
                 FROM documents
                 WHERE (name LIKE ?1 ESCAPE '\\' OR rel_path LIKE ?1 ESCAPE '\\')
                   AND (?2 IS NULL OR folder_id = ?2)
                 ORDER BY mtime DESC
                 LIMIT ?3",
            )?;
            let rows = stmt
                .query_map(params![pattern, opts.folder_id, opts.limit as i64], |row| {
                    Ok(SearchHit {
                        document: map_document(row)?,
                        excerpt: String::new(),
                        score: 0.0,
                        chunk_index: 0,
                    })
                })?
                .collect::<std::result::Result<Vec<_>, _>>()?;
            Ok(rows)
        })
    }

    pub fn recent_documents(&self, limit: u32) -> Result<Vec<Document>> {
        self.with_conn(|conn| {
            let mut stmt = conn.prepare(
                "SELECT id, folder_id, path, rel_path, name, ext, size, mtime, kind, indexed_at, extract_note
                 FROM documents ORDER BY indexed_at DESC LIMIT ?1",
            )?;
            let rows = stmt
                .query_map(params![limit as i64], map_document)?
                .collect::<std::result::Result<Vec<_>, _>>()?;
            Ok(rows)
        })
    }

    pub fn document_counts(&self) -> Result<(i64, i64, i64)> {
        self.with_conn(|conn| {
            let total: i64 = conn.query_row("SELECT COUNT(*) FROM documents", [], |r| r.get(0))?;
            let text: i64 = conn.query_row(
                "SELECT COUNT(*) FROM documents WHERE kind = 'text'",
                [],
                |r| r.get(0),
            )?;
            let chunks: i64 = conn.query_row("SELECT COUNT(*) FROM chunks", [], |r| r.get(0))?;
            Ok((total, text, chunks))
        })
    }

    pub fn total_indexed_bytes(&self) -> Result<i64> {
        self.with_conn(|conn| {
            let bytes: i64 =
                conn.query_row("SELECT COALESCE(SUM(size), 0) FROM documents", [], |r| {
                    r.get(0)
                })?;
            Ok(bytes)
        })
    }
}

fn map_document(row: &rusqlite::Row<'_>) -> rusqlite::Result<Document> {
    let kind: String = row.get(8)?;
    Ok(Document {
        id: row.get(0)?,
        folder_id: row.get(1)?,
        path: row.get(2)?,
        rel_path: row.get(3)?,
        name: row.get(4)?,
        ext: row.get(5)?,
        size: row.get::<_, i64>(6)? as u64,
        mtime: row.get(7)?,
        kind: if kind == "text" {
            DocKind::Text
        } else {
            DocKind::Metadata
        },
        indexed_at: Timestamp(row.get(9)?),
        extract_note: row.get(10)?,
    })
}

fn kind_str(kind: DocKind) -> &'static str {
    match kind {
        DocKind::Text => "text",
        DocKind::Metadata => "metadata",
    }
}

/// Extract word-ish tokens, lowercased. Anything that is not alphanumeric,
/// `_` or `-` is a separator, so FTS5 operators can never survive.
fn fts_tokens(input: &str) -> Vec<String> {
    let mut tokens: Vec<String> = Vec::new();
    let mut current = String::new();
    for ch in input.chars() {
        if ch.is_alphanumeric() || ch == '_' || ch == '-' {
            current.extend(ch.to_lowercase());
        } else if !current.is_empty() {
            tokens.push(std::mem::take(&mut current));
        }
    }
    if !current.is_empty() {
        tokens.push(current);
    }
    tokens.retain(|t| t.chars().any(|c| c.is_alphanumeric()) && t.len() > 1);
    tokens
}

/// Words that carry no retrieval signal on their own. Only used for the `OR`
/// fallback; the precise `AND` query keeps every token.
const STOPWORDS: &[&str] = &[
    "what", "when", "where", "who", "why", "how", "did", "does", "the", "and", "or", "for", "with",
    "about", "from", "that", "this", "are", "was", "were", "is", "be", "my", "me", "we", "you",
    "our", "your", "has", "have", "had", "can", "could", "should", "would", "tell", "show", "find",
    "give", "which", "any", "all", "there",
];

/// Turn arbitrary user text into a safe FTS5 `MATCH` expression (all terms).
///
/// FTS5 treats many characters as operators. Instead of escaping, we extract
/// word-ish tokens and quote each one, which makes the query inert: a search
/// for `foo" OR NEAR("` is just a search for those words.
pub(crate) fn fts_expr(input: &str) -> Option<String> {
    let tokens = fts_tokens(input);
    if tokens.is_empty() {
        return None;
    }
    Some(
        tokens
            .iter()
            .map(|t| format!("\"{t}\""))
            .collect::<Vec<_>>()
            .join(" AND "),
    )
}

/// Any-of expression used when a precise `AND` match found nothing.
pub(crate) fn fts_any_expr(input: &str) -> Option<String> {
    let tokens: Vec<String> = fts_tokens(input)
        .into_iter()
        .filter(|t| !STOPWORDS.contains(&t.as_str()) && t.len() > 2)
        .collect();
    if tokens.is_empty() {
        return None;
    }
    Some(
        tokens
            .iter()
            .map(|t| format!("\"{t}\""))
            .collect::<Vec<_>>()
            .join(" OR "),
    )
}

pub(crate) fn escape_like(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '\\' | '%' | '_' => {
                out.push('\\');
                out.push(ch);
            }
            _ => out.push(ch),
        }
    }
    out
}
