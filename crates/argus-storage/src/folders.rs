use crate::db::Db;
use argus_core::error::{ArgusError, Result};
use argus_core::ids::{new_id, now_ms, Timestamp};
use argus_core::models::Folder;
use rusqlite::{params, OptionalExtension};

impl Db {
    pub fn add_folder(&self, path: &str, label: &str) -> Result<Folder> {
        let path = path.trim_end_matches('/');
        if path.is_empty() {
            return Err(ArgusError::Invalid("folder path is empty".into()));
        }
        let meta = std::fs::metadata(path)
            .map_err(|e| ArgusError::Invalid(format!("cannot read {path}: {e}")))?;
        if !meta.is_dir() {
            return Err(ArgusError::Invalid(format!("{path} is not a directory")));
        }
        let id = new_id("fld");
        let now = now_ms();
        self.with_conn(|conn| {
            conn.execute(
                "INSERT INTO folders (id, path, label, enabled, created_at) VALUES (?1, ?2, ?3, 1, ?4)
                 ON CONFLICT(path) DO UPDATE SET label = excluded.label",
                params![id, path, label, now],
            )?;
            Ok(())
        })?;
        self.get_folder_by_path(path)?
            .ok_or_else(|| ArgusError::Storage("folder vanished after insert".into()))
    }

    pub fn get_folder_by_path(&self, path: &str) -> Result<Option<Folder>> {
        self.with_conn(|conn| {
            let mut stmt = conn.prepare(
                "SELECT f.id, f.path, f.label, f.enabled, f.created_at, f.last_indexed_at,
                        (SELECT COUNT(*) FROM documents d WHERE d.folder_id = f.id)
                 FROM folders f WHERE f.path = ?1",
            )?;
            let row = stmt.query_row(params![path], map_folder).optional()?;
            Ok(row)
        })
    }

    pub fn list_folders(&self) -> Result<Vec<Folder>> {
        self.with_conn(|conn| {
            let mut stmt = conn.prepare(
                "SELECT f.id, f.path, f.label, f.enabled, f.created_at, f.last_indexed_at,
                        (SELECT COUNT(*) FROM documents d WHERE d.folder_id = f.id)
                 FROM folders f ORDER BY f.created_at ASC",
            )?;
            let rows = stmt
                .query_map([], map_folder)?
                .collect::<std::result::Result<Vec<_>, _>>()?;
            Ok(rows)
        })
    }

    pub fn set_folder_enabled(&self, id: &str, enabled: bool) -> Result<()> {
        self.with_conn(|conn| {
            conn.execute(
                "UPDATE folders SET enabled = ?2 WHERE id = ?1",
                params![id, enabled as i64],
            )?;
            Ok(())
        })
    }

    pub fn remove_folder(&self, id: &str) -> Result<()> {
        self.with_conn(|conn| {
            conn.execute("DELETE FROM folders WHERE id = ?1", params![id])?;
            Ok(())
        })
    }

    pub fn mark_folder_indexed(&self, id: &str) -> Result<()> {
        self.with_conn(|conn| {
            conn.execute(
                "UPDATE folders SET last_indexed_at = ?2 WHERE id = ?1",
                params![id, now_ms()],
            )?;
            Ok(())
        })
    }
}

fn map_folder(row: &rusqlite::Row<'_>) -> rusqlite::Result<Folder> {
    Ok(Folder {
        id: row.get(0)?,
        path: row.get(1)?,
        label: row.get(2)?,
        enabled: row.get::<_, i64>(3)? == 1,
        created_at: Timestamp(row.get(4)?),
        last_indexed_at: row.get::<_, Option<i64>>(5)?.map(Timestamp),
        document_count: row.get(6)?,
    })
}
