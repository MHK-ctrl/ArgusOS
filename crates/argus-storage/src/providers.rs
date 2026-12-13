use crate::db::Db;
use argus_core::error::Result;
use argus_core::ids::now_ms;
use argus_core::models::{ProviderInfo, ProviderKind};
use rusqlite::{params, OptionalExtension};

impl Db {
    /// Persist provider *configuration* only. Credentials live in the OS
    /// keychain and are never written to SQLite or to any log.
    pub fn upsert_provider(&self, info: &ProviderInfo) -> Result<()> {
        self.with_conn(|conn| {
            conn.execute(
                "INSERT INTO providers (id, label, kind, base_url, models, default_model, enabled, added_at)
                 VALUES (?1,?2,?3,?4,?5,?6,?7,?8)
                 ON CONFLICT(id) DO UPDATE SET
                   label = excluded.label,
                   kind = excluded.kind,
                   base_url = excluded.base_url,
                   models = excluded.models,
                   default_model = excluded.default_model,
                   enabled = excluded.enabled",
                params![
                    info.id,
                    info.label,
                    kind_str(info.kind),
                    info.base_url,
                    serde_json::to_string(&info.models)?,
                    info.default_model,
                    info.enabled as i64,
                    now_ms(),
                ],
            )?;
            Ok(())
        })
    }

    pub fn list_providers(&self) -> Result<Vec<ProviderInfo>> {
        self.with_conn(|conn| {
            let mut stmt = conn.prepare(
                "SELECT id, label, kind, base_url, models, default_model, enabled
                 FROM providers ORDER BY added_at ASC",
            )?;
            let rows = stmt
                .query_map([], |row| {
                    let kind: String = row.get(2)?;
                    let models: String = row.get(4)?;
                    Ok(ProviderInfo {
                        id: row.get(0)?,
                        label: row.get(1)?,
                        kind: parse_kind(&kind),
                        base_url: row.get(3)?,
                        models: serde_json::from_str(&models).unwrap_or_default(),
                        default_model: row.get(5)?,
                        has_credential: false,
                        is_local: matches!(
                            parse_kind(&kind),
                            ProviderKind::Local | ProviderKind::Mock
                        ),
                        enabled: row.get::<_, i64>(6)? == 1,
                        last_check: None,
                    })
                })?
                .collect::<std::result::Result<Vec<_>, _>>()?;
            Ok(rows)
        })
    }

    pub fn get_provider(&self, id: &str) -> Result<Option<ProviderInfo>> {
        Ok(self.list_providers()?.into_iter().find(|p| p.id == id))
    }

    pub fn delete_provider(&self, id: &str) -> Result<()> {
        self.with_conn(|conn| {
            conn.execute("DELETE FROM providers WHERE id = ?1", params![id])?;
            Ok(())
        })
    }

    pub fn provider_exists(&self, id: &str) -> Result<bool> {
        self.with_conn(|conn| {
            let found = conn
                .query_row("SELECT 1 FROM providers WHERE id = ?1", params![id], |_| {
                    Ok(())
                })
                .optional()?;
            Ok(found.is_some())
        })
    }
}

fn kind_str(kind: ProviderKind) -> &'static str {
    match kind {
        ProviderKind::Mock => "mock",
        ProviderKind::OpenAiCompatible => "openaicompatible",
        ProviderKind::Local => "local",
    }
}

fn parse_kind(value: &str) -> ProviderKind {
    match value {
        "mock" => ProviderKind::Mock,
        "local" => ProviderKind::Local,
        _ => ProviderKind::OpenAiCompatible,
    }
}

/// Grants are small enough to live here rather than in their own module.
impl Db {
    /// Add a scoped grant. `expires_at` is mandatory in practice: the service
    /// only issues approvals with a short lifetime.
    pub fn add_grant(
        &self,
        agent_id: &str,
        capability: argus_core::permissions::Capability,
        scope: &str,
        note: &str,
        expires_at: Option<i64>,
    ) -> Result<()> {
        let id = argus_core::new_id("grt");
        self.with_conn(|conn| {
            conn.execute(
                "INSERT INTO grants (id, agent_id, capability, scope, granted_at, expires_at, note)
                 VALUES (?1,?2,?3,?4,?5,?6,?7)",
                params![
                    id,
                    agent_id,
                    capability.as_str(),
                    scope,
                    now_ms(),
                    expires_at,
                    note
                ],
            )?;
            Ok(())
        })
    }

    /// Remove one grant by id. Used to consume a one-shot approval.
    pub fn delete_grant(&self, id: &str) -> Result<()> {
        self.with_conn(|conn| {
            conn.execute("DELETE FROM grants WHERE id = ?1", params![id])?;
            Ok(())
        })
    }

    /// Consume one-shot grants matching an exact action. Returns the number
    /// removed; the caller logs the consumption.
    pub fn consume_one_shot_grants(
        &self,
        agent_id: &str,
        capability: argus_core::permissions::Capability,
        scope: &str,
        note_prefix: &str,
    ) -> Result<usize> {
        self.with_conn(|conn| {
            let removed = conn.execute(
                "DELETE FROM grants WHERE agent_id = ?1 AND capability = ?2 AND scope = ?3 AND note LIKE ?4",
                params![
                    agent_id,
                    capability.as_str(),
                    scope,
                    format!("{note_prefix}%")
                ],
            )?;
            Ok(removed)
        })
    }

    /// Delete expired grants. Returns how many were removed.
    pub fn delete_expired_grants(&self, now: i64) -> Result<usize> {
        self.with_conn(|conn| {
            let removed = conn.execute(
                "DELETE FROM grants WHERE expires_at IS NOT NULL AND expires_at < ?1",
                params![now],
            )?;
            Ok(removed)
        })
    }

    pub fn list_grants(
        &self,
        agent_id: &str,
    ) -> Result<Vec<argus_core::permissions::PermissionGrant>> {
        self.with_conn(|conn| {
            let mut stmt = conn.prepare(
                "SELECT id, agent_id, capability, scope, granted_at, expires_at, note
                 FROM grants WHERE agent_id = ?1",
            )?;
            let rows = stmt
                .query_map(params![agent_id], |row| {
                    let cap: String = row.get(2)?;
                    Ok(argus_core::permissions::PermissionGrant {
                        id: row.get(0)?,
                        agent_id: row.get(1)?,
                        capability: argus_core::permissions::Capability::parse(&cap)
                            .unwrap_or(argus_core::permissions::Capability::FilesystemRead),
                        scope: row.get(3)?,
                        granted_at: row.get(4)?,
                        expires_at: row.get(5)?,
                        note: row.get(6)?,
                    })
                })?
                .collect::<std::result::Result<Vec<_>, _>>()?;
            Ok(rows)
        })
    }

    pub fn revoke_grant(&self, id: &str) -> Result<()> {
        self.with_conn(|conn| {
            conn.execute("DELETE FROM grants WHERE id = ?1", params![id])?;
            Ok(())
        })
    }
}
