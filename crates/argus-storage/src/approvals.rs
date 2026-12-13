//! Persisted permission approvals.
//!
//! An approval is a short-lived, single-use request. Persisting it means the
//! desktop app, the CLI and a restart all see the same pending request, and an
//! expired one can never be resurrected from memory.

use crate::db::Db;
use argus_core::error::Result;
use argus_core::permissions::{Capability, PermissionRequest};
use rusqlite::{params, OptionalExtension};

pub struct StoredApproval {
    pub id: String,
    pub request: PermissionRequest,
    pub created_at: i64,
    pub expires_at: i64,
}

impl Db {
    pub fn create_approval(
        &self,
        request: &PermissionRequest,
        created_at: i64,
        expires_at: i64,
    ) -> Result<String> {
        let id = argus_core::new_id("apr");
        self.with_conn(|conn| {
            conn.execute(
                "INSERT INTO approvals (id, agent_id, capability, resource, reason, created_at, expires_at)
                 VALUES (?1,?2,?3,?4,?5,?6,?7)",
                params![
                    id,
                    request.agent_id,
                    request.capability.as_str(),
                    request.resource,
                    request.reason,
                    created_at,
                    expires_at,
                ],
            )?;
            Ok(())
        })?;
        Ok(id)
    }

    pub fn list_approvals(&self, now: i64) -> Result<Vec<StoredApproval>> {
        self.with_conn(|conn| {
            let mut stmt = conn.prepare(
                "SELECT id, agent_id, capability, resource, reason, created_at, expires_at
                 FROM approvals WHERE expires_at > ?1 ORDER BY created_at ASC",
            )?;
            let rows = stmt
                .query_map(params![now], |row| {
                    let capability: String = row.get(2)?;
                    Ok(StoredApproval {
                        id: row.get(0)?,
                        request: PermissionRequest {
                            agent_id: row.get(1)?,
                            capability: Capability::parse(&capability)
                                .unwrap_or(Capability::FilesystemRead),
                            resource: row.get(3)?,
                            reason: row.get(4)?,
                        },
                        created_at: row.get(5)?,
                        expires_at: row.get(6)?,
                    })
                })?
                .collect::<std::result::Result<Vec<_>, _>>()?;
            Ok(rows)
        })
    }

    /// Remove and return one approval. Deletion is the claim: two concurrent
    /// approvals cannot both succeed for the same id.
    pub fn take_approval(&self, id: &str) -> Result<Option<StoredApproval>> {
        self.with_conn_mut(|conn| {
            let tx = conn.transaction()?;
            let found = {
                let mut stmt = tx.prepare(
                    "SELECT id, agent_id, capability, resource, reason, created_at, expires_at
                     FROM approvals WHERE id = ?1",
                )?;
                stmt.query_row(params![id], |row| {
                    let capability: String = row.get(2)?;
                    Ok(StoredApproval {
                        id: row.get(0)?,
                        request: PermissionRequest {
                            agent_id: row.get(1)?,
                            capability: Capability::parse(&capability)
                                .unwrap_or(Capability::FilesystemRead),
                            resource: row.get(3)?,
                            reason: row.get(4)?,
                        },
                        created_at: row.get(5)?,
                        expires_at: row.get(6)?,
                    })
                })
                .optional()?
            };
            tx.execute("DELETE FROM approvals WHERE id = ?1", params![id])?;
            tx.commit()?;
            Ok(found)
        })
    }

    pub fn delete_expired_approvals(&self, now: i64) -> Result<usize> {
        self.with_conn(|conn| {
            let removed =
                conn.execute("DELETE FROM approvals WHERE expires_at <= ?1", params![now])?;
            Ok(removed)
        })
    }

    pub fn delete_approvals_for_agent(&self, agent_id: &str) -> Result<usize> {
        self.with_conn(|conn| {
            let removed = conn.execute(
                "DELETE FROM approvals WHERE agent_id = ?1",
                params![agent_id],
            )?;
            Ok(removed)
        })
    }
}
