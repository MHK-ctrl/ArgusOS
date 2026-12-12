use crate::db::Db;
use argus_core::error::Result;
use argus_core::ids::{new_id, now_ms, Timestamp};
use argus_core::models::{Confidence, Memory, MemoryKind, Provenance};
use rusqlite::{params, OptionalExtension};

impl Db {
    /// Store a memory. Provenance and confidence are mandatory by construction
    /// (they are non-optional fields on `Memory`), so nothing can enter memory
    /// without saying where it came from and whether it is confirmed.
    pub fn create_memory(&self, memory: &NewMemory) -> Result<Memory> {
        let id = new_id("mem");
        let now = now_ms();
        let record = Memory {
            id: id.clone(),
            project_id: memory.project_id.clone(),
            kind: memory.kind,
            title: memory.title.trim().to_string(),
            body: memory.body.clone(),
            provenance: memory.provenance.clone(),
            confidence: memory.confidence,
            created_at: Timestamp(now),
            updated_at: Timestamp(now),
        };
        self.with_conn(|conn| {
            conn.execute(
                "INSERT INTO memories
                   (id, project_id, kind, title, body, origin, source_ref, note, confidence, created_at, updated_at)
                 VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11)",
                params![
                    record.id,
                    record.project_id,
                    kind_str(record.kind),
                    record.title,
                    record.body,
                    record.provenance.origin,
                    record.provenance.source_ref,
                    record.provenance.note,
                    confidence_str(record.confidence),
                    now,
                    now,
                ],
            )?;
            Ok(())
        })?;
        Ok(record)
    }

    pub fn update_memory(
        &self,
        id: &str,
        title: &str,
        body: &str,
        confidence: Confidence,
    ) -> Result<Memory> {
        self.with_conn(|conn| {
            let changed = conn.execute(
                "UPDATE memories SET title = ?2, body = ?3, confidence = ?4, updated_at = ?5 WHERE id = ?1",
                params![id, title, body, confidence_str(confidence), now_ms()],
            )?;
            if changed == 0 {
                return Err(argus_core::error::ArgusError::NotFound(format!("memory {id}")));
            }
            Ok(())
        })?;
        self.get_memory(id)?
            .ok_or_else(|| argus_core::error::ArgusError::NotFound(format!("memory {id}")))
    }

    pub fn get_memory(&self, id: &str) -> Result<Option<Memory>> {
        self.with_conn(|conn| {
            let mut stmt = conn.prepare(
                "SELECT id, project_id, kind, title, body, origin, source_ref, note, confidence, created_at, updated_at
                 FROM memories WHERE id = ?1",
            )?;
            Ok(stmt.query_row(params![id], map_memory).optional()?)
        })
    }

    pub fn delete_memory(&self, id: &str) -> Result<bool> {
        self.with_conn(|conn| {
            let changed = conn.execute("DELETE FROM memories WHERE id = ?1", params![id])?;
            Ok(changed > 0)
        })
    }

    /// List memories, newest first. `project_id` filters to one project; any
    /// project-level memory is always visible in that project's context.
    pub fn list_memories(
        &self,
        project_id: Option<&str>,
        kind: Option<MemoryKind>,
    ) -> Result<Vec<Memory>> {
        self.with_conn(|conn| {
            let mut stmt = conn.prepare(
                "SELECT id, project_id, kind, title, body, origin, source_ref, note, confidence, created_at, updated_at
                 FROM memories
                 WHERE (?1 IS NULL OR project_id = ?1)
                   AND (?2 IS NULL OR kind = ?2)
                 ORDER BY updated_at DESC",
            )?;
            let rows = stmt
                .query_map(params![project_id, kind.map(kind_str)], map_memory)?
                .collect::<std::result::Result<Vec<_>, _>>()?;
            Ok(rows)
        })
    }

    /// Lexical memory search (title/body substring, case-insensitive).
    ///
    /// Deliberately *not* semantic: v0.1 must not imply retrieval quality it
    /// cannot guarantee offline. Semantic recall is a separate, opt-in layer.
    pub fn search_memories(&self, query: &str, limit: u32) -> Result<Vec<Memory>> {
        let pattern = format!("%{}%", crate::documents::escape_like(query.trim()));
        self.with_conn(|conn| {
            let mut stmt = conn.prepare(
                "SELECT id, project_id, kind, title, body, origin, source_ref, note, confidence, created_at, updated_at
                 FROM memories
                 WHERE title LIKE ?1 ESCAPE '\\' OR body LIKE ?1 ESCAPE '\\'
                 ORDER BY updated_at DESC LIMIT ?2",
            )?;
            let rows = stmt
                .query_map(params![pattern, limit as i64], map_memory)?
                .collect::<std::result::Result<Vec<_>, _>>()?;
            Ok(rows)
        })
    }

    /// Export every memory as portable JSON (user-owned data, no lock-in).
    pub fn export_memories(&self, project_id: Option<&str>) -> Result<serde_json::Value> {
        let memories = self.list_memories(project_id, None)?;
        Ok(serde_json::json!({
            "exportedAt": now_ms(),
            "schema": "argusos.memory.v1",
            "memories": memories,
        }))
    }
}

/// Input for [`Db::create_memory`]. The id and timestamps are assigned here.
pub struct NewMemory {
    pub project_id: Option<String>,
    pub kind: MemoryKind,
    pub title: String,
    pub body: String,
    pub provenance: Provenance,
    pub confidence: Confidence,
}

fn map_memory(row: &rusqlite::Row<'_>) -> rusqlite::Result<Memory> {
    let kind: String = row.get(2)?;
    let confidence: String = row.get(8)?;
    Ok(Memory {
        id: row.get(0)?,
        project_id: row.get(1)?,
        kind: parse_kind(&kind),
        title: row.get(3)?,
        body: row.get(4)?,
        provenance: Provenance {
            origin: row.get(5)?,
            source_ref: row.get(6)?,
            note: row.get(7)?,
        },
        confidence: if confidence == "confirmed" {
            Confidence::Confirmed
        } else {
            Confidence::Inferred
        },
        created_at: Timestamp(row.get(9)?),
        updated_at: Timestamp(row.get(10)?),
    })
}

fn kind_str(kind: MemoryKind) -> &'static str {
    match kind {
        MemoryKind::Preference => "preference",
        MemoryKind::Project => "project",
        MemoryKind::Decision => "decision",
        MemoryKind::Architecture => "architecture",
        MemoryKind::File => "file",
        MemoryKind::Task => "task",
        MemoryKind::Note => "note",
        MemoryKind::Research => "research",
    }
}

fn parse_kind(value: &str) -> MemoryKind {
    match value {
        "project" => MemoryKind::Project,
        "decision" => MemoryKind::Decision,
        "architecture" => MemoryKind::Architecture,
        "file" => MemoryKind::File,
        "task" => MemoryKind::Task,
        "note" => MemoryKind::Note,
        "research" => MemoryKind::Research,
        _ => MemoryKind::Preference,
    }
}

fn confidence_str(value: Confidence) -> &'static str {
    match value {
        Confidence::Confirmed => "confirmed",
        Confidence::Inferred => "inferred",
    }
}
