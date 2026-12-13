use crate::db::Db;
use argus_core::error::{ArgusError, Result};
use argus_core::ids::{new_id, now_ms, Timestamp};
use argus_core::models::{ContextRef, Conversation, Message, Role};

/// Input for [`Db::append_message`].
pub struct NewMessage<'a> {
    pub conversation_id: &'a str,
    pub role: Role,
    pub content: &'a str,
    pub model_id: Option<&'a str>,
    pub provider_id: Option<&'a str>,
    pub context_refs: &'a [ContextRef],
    pub error: Option<&'a str>,
}
use rusqlite::{params, OptionalExtension};

impl Db {
    pub fn create_conversation(
        &self,
        project_id: Option<&str>,
        title: &str,
    ) -> Result<Conversation> {
        let id = new_id("cnv");
        let now = now_ms();
        let title = if title.trim().is_empty() {
            "New conversation"
        } else {
            title.trim()
        };
        self.with_conn(|conn| {
            conn.execute(
                "INSERT INTO conversations (id, project_id, title, created_at, updated_at)
                 VALUES (?1, ?2, ?3, ?4, ?4)",
                params![id, project_id, title, now],
            )?;
            Ok(())
        })?;
        self.get_conversation(&id)?
            .ok_or_else(|| ArgusError::Storage("conversation vanished after insert".into()))
    }

    pub fn get_conversation(&self, id: &str) -> Result<Option<Conversation>> {
        self.with_conn(|conn| {
            let mut stmt = conn.prepare(
                "SELECT c.id, c.project_id, c.title, c.created_at, c.updated_at, c.model_id,
                        (SELECT COUNT(*) FROM messages m WHERE m.conversation_id = c.id)
                 FROM conversations c WHERE c.id = ?1",
            )?;
            Ok(stmt.query_row(params![id], map_conversation).optional()?)
        })
    }

    pub fn list_conversations(
        &self,
        project_id: Option<&str>,
        limit: u32,
    ) -> Result<Vec<Conversation>> {
        self.with_conn(|conn| {
            let mut stmt = conn.prepare(
                "SELECT c.id, c.project_id, c.title, c.created_at, c.updated_at, c.model_id,
                        (SELECT COUNT(*) FROM messages m WHERE m.conversation_id = c.id)
                 FROM conversations c
                 WHERE (?1 IS NULL OR c.project_id = ?1)
                 ORDER BY c.updated_at DESC LIMIT ?2",
            )?;
            let rows = stmt
                .query_map(params![project_id, limit as i64], map_conversation)?
                .collect::<std::result::Result<Vec<_>, _>>()?;
            Ok(rows)
        })
    }

    pub fn rename_conversation(&self, id: &str, title: &str) -> Result<()> {
        self.with_conn(|conn| {
            conn.execute(
                "UPDATE conversations SET title = ?2, updated_at = ?3 WHERE id = ?1",
                params![id, title.trim(), now_ms()],
            )?;
            Ok(())
        })
    }

    pub fn delete_conversation(&self, id: &str) -> Result<()> {
        self.with_conn(|conn| {
            conn.execute("DELETE FROM conversations WHERE id = ?1", params![id])?;
            Ok(())
        })
    }

    /// Append a message. Bundled into a struct so a caller cannot transpose the
    /// optional model/provider/error arguments.
    pub fn append_message(&self, new: NewMessage<'_>) -> Result<Message> {
        let id = new_id("msg");
        let now = now_ms();
        let refs_json = serde_json::to_string(new.context_refs)?;
        let message = Message {
            id: id.clone(),
            conversation_id: new.conversation_id.to_string(),
            role: new.role,
            content: new.content.to_string(),
            created_at: Timestamp(now),
            model_id: new.model_id.map(str::to_string),
            provider_id: new.provider_id.map(str::to_string),
            context_refs: new.context_refs.to_vec(),
            error: new.error.map(str::to_string),
        };
        self.with_conn(|conn| {
            conn.execute(
                "INSERT INTO messages
                   (id, conversation_id, role, content, created_at, model_id, provider_id, context_refs, error)
                 VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9)",
                params![
                    message.id,
                    message.conversation_id,
                    role_str(new.role),
                    message.content,
                    now,
                    message.model_id,
                    message.provider_id,
                    refs_json,
                    message.error,
                ],
            )?;
            conn.execute(
                "UPDATE conversations SET updated_at = ?2 WHERE id = ?1",
                params![new.conversation_id, now],
            )?;
            Ok(())
        })?;
        Ok(message)
    }

    pub fn list_messages(&self, conversation_id: &str) -> Result<Vec<Message>> {
        self.with_conn(|conn| {
            let mut stmt = conn.prepare(
                "SELECT id, conversation_id, role, content, created_at, model_id, provider_id, context_refs, error
                 FROM messages WHERE conversation_id = ?1 ORDER BY created_at ASC, rowid ASC",
            )?;
            let rows = stmt
                .query_map(params![conversation_id], |row| {
                    let role: String = row.get(2)?;
                    let refs: String = row.get(7)?;
                    Ok(Message {
                        id: row.get(0)?,
                        conversation_id: row.get(1)?,
                        role: parse_role(&role),
                        content: row.get(3)?,
                        created_at: Timestamp(row.get(4)?),
                        model_id: row.get(5)?,
                        provider_id: row.get(6)?,
                        context_refs: serde_json::from_str(&refs).unwrap_or_default(),
                        error: row.get(8)?,
                    })
                })?
                .collect::<std::result::Result<Vec<_>, _>>()?;
            Ok(rows)
        })
    }

    /// Count conversations that *would* be removed by the retention window.
    /// Used by the preview so a destructive action always has a number first.
    pub fn count_prunable_conversations(&self, retention_days: u32) -> Result<usize> {
        let cutoff = now_ms() - (retention_days as i64 * 86_400_000);
        self.with_conn(|conn| {
            let count: i64 = conn.query_row(
                "SELECT COUNT(*) FROM conversations WHERE updated_at < ?1",
                params![cutoff],
                |row| row.get(0),
            )?;
            Ok(count as usize)
        })
    }

    /// Delete conversations older than the retention window. Returns the
    /// number removed so the caller can log a real count.
    pub fn prune_conversations(&self, retention_days: u32) -> Result<usize> {
        let cutoff = now_ms() - (retention_days as i64 * 86_400_000);
        self.with_conn(|conn| {
            let removed = conn.execute(
                "DELETE FROM conversations WHERE updated_at < ?1",
                params![cutoff],
            )?;
            Ok(removed)
        })
    }
}

fn map_conversation(row: &rusqlite::Row<'_>) -> rusqlite::Result<Conversation> {
    Ok(Conversation {
        id: row.get(0)?,
        project_id: row.get(1)?,
        title: row.get(2)?,
        created_at: Timestamp(row.get(3)?),
        updated_at: Timestamp(row.get(4)?),
        model_id: row.get(5)?,
        message_count: row.get(6)?,
    })
}

fn role_str(role: Role) -> &'static str {
    match role {
        Role::User => "user",
        Role::Assistant => "assistant",
        Role::System => "system",
    }
}

fn parse_role(value: &str) -> Role {
    match value {
        "assistant" => Role::Assistant,
        "system" => Role::System,
        _ => Role::User,
    }
}
