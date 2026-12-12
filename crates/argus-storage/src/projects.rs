use crate::db::Db;
use argus_core::error::{ArgusError, Result};
use argus_core::ids::{new_id, now_ms, Timestamp};
use argus_core::models::Project;
use rusqlite::{params, OptionalExtension};

impl Db {
    pub fn create_project(&self, name: &str, description: &str) -> Result<Project> {
        let name = name.trim();
        if name.is_empty() {
            return Err(ArgusError::Invalid("project name is required".into()));
        }
        let id = new_id("prj");
        let now = now_ms();
        self.with_conn(|conn| {
            conn.execute(
                "INSERT INTO projects (id, name, description, created_at, updated_at)
                 VALUES (?1, ?2, ?3, ?4, ?4)",
                params![id, name, description.trim(), now],
            )?;
            Ok(())
        })?;
        self.get_project(&id)?
            .ok_or_else(|| ArgusError::Storage("project vanished after insert".into()))
    }

    pub fn get_project(&self, id: &str) -> Result<Option<Project>> {
        self.with_conn(|conn| {
            let mut stmt = conn.prepare(
                "SELECT p.id, p.name, p.description, p.created_at, p.updated_at,
                        (SELECT COUNT(*) FROM memories m WHERE m.project_id = p.id)
                 FROM projects p WHERE p.id = ?1",
            )?;
            let mut project = stmt
                .query_row(params![id], |row| {
                    Ok(Project {
                        id: row.get(0)?,
                        name: row.get(1)?,
                        description: row.get(2)?,
                        created_at: Timestamp(row.get(3)?),
                        updated_at: Timestamp(row.get(4)?),
                        folder_ids: Vec::new(),
                        memory_count: row.get(5)?,
                    })
                })
                .optional()?;
            if let Some(project) = project.as_mut() {
                project.folder_ids = folder_ids(conn, &project.id)?;
            }
            Ok(project)
        })
    }

    pub fn list_projects(&self) -> Result<Vec<Project>> {
        self.with_conn(|conn| {
            let mut stmt = conn.prepare(
                "SELECT p.id, p.name, p.description, p.created_at, p.updated_at,
                        (SELECT COUNT(*) FROM memories m WHERE m.project_id = p.id)
                 FROM projects p ORDER BY p.updated_at DESC",
            )?;
            let mut projects = stmt
                .query_map([], |row| {
                    Ok(Project {
                        id: row.get(0)?,
                        name: row.get(1)?,
                        description: row.get(2)?,
                        created_at: Timestamp(row.get(3)?),
                        updated_at: Timestamp(row.get(4)?),
                        folder_ids: Vec::new(),
                        memory_count: row.get(5)?,
                    })
                })?
                .collect::<std::result::Result<Vec<_>, _>>()?;
            for project in projects.iter_mut() {
                project.folder_ids = folder_ids(conn, &project.id)?;
            }
            Ok(projects)
        })
    }

    pub fn update_project(&self, id: &str, name: &str, description: &str) -> Result<()> {
        self.with_conn(|conn| {
            let changed = conn.execute(
                "UPDATE projects SET name = ?2, description = ?3, updated_at = ?4 WHERE id = ?1",
                params![id, name.trim(), description.trim(), now_ms()],
            )?;
            if changed == 0 {
                return Err(ArgusError::NotFound(format!("project {id}")));
            }
            Ok(())
        })
    }

    pub fn delete_project(&self, id: &str) -> Result<()> {
        self.with_conn(|conn| {
            conn.execute("DELETE FROM projects WHERE id = ?1", params![id])?;
            Ok(())
        })
    }

    /// Attach a folder. The project only ever sees documents from folders the
    /// user explicitly linked, never the whole index.
    pub fn link_folder(&self, project_id: &str, folder_id: &str) -> Result<()> {
        self.with_conn(|conn| {
            conn.execute(
                "INSERT OR IGNORE INTO project_folders (project_id, folder_id) VALUES (?1, ?2)",
                params![project_id, folder_id],
            )?;
            Ok(())
        })
    }

    pub fn unlink_folder(&self, project_id: &str, folder_id: &str) -> Result<()> {
        self.with_conn(|conn| {
            conn.execute(
                "DELETE FROM project_folders WHERE project_id = ?1 AND folder_id = ?2",
                params![project_id, folder_id],
            )?;
            Ok(())
        })
    }
}

fn folder_ids(conn: &rusqlite::Connection, project_id: &str) -> Result<Vec<String>> {
    let mut stmt = conn.prepare("SELECT folder_id FROM project_folders WHERE project_id = ?1")?;
    let rows = stmt
        .query_map(params![project_id], |r| r.get::<_, String>(0))?
        .collect::<std::result::Result<Vec<_>, _>>()?;
    Ok(rows)
}
