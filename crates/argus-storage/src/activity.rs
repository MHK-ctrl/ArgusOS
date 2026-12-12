use crate::db::Db;
use argus_core::error::Result;
use argus_core::ids::{new_id, now_ms, Timestamp};
use argus_core::models::{ActivityKind, ActivityRecord, ActivityStatus};
use rusqlite::params;

impl Db {
    /// Append an audit record. Every privileged operation funnels through here;
    /// `detail` is expected to be redacted by the caller before it arrives.
    pub fn record_activity(&self, record: &NewActivity) -> Result<ActivityRecord> {
        let id = new_id("act");
        let ts = now_ms();
        let detail = record.detail.to_string();
        self.with_conn(|conn| {
            conn.execute(
                "INSERT INTO activity (id, ts, kind, actor, summary, detail, status, redacted)
                 VALUES (?1,?2,?3,?4,?5,?6,?7,?8)",
                params![
                    id,
                    ts,
                    kind_str(record.kind),
                    record.actor,
                    record.summary,
                    detail,
                    status_str(record.status),
                    record.redacted as i64,
                ],
            )?;
            Ok(())
        })?;
        Ok(ActivityRecord {
            id,
            ts: Timestamp(ts),
            kind: record.kind,
            actor: record.actor.clone(),
            summary: record.summary.clone(),
            detail: record.detail.clone(),
            status: record.status,
            redacted: record.redacted,
        })
    }

    pub fn list_activity(
        &self,
        kind: Option<ActivityKind>,
        limit: u32,
        offset: u32,
    ) -> Result<Vec<ActivityRecord>> {
        self.with_conn(|conn| {
            let mut stmt = conn.prepare(
                "SELECT id, ts, kind, actor, summary, detail, status, redacted
                 FROM activity
                 WHERE (?1 IS NULL OR kind = ?1)
                 ORDER BY ts DESC, rowid DESC
                 LIMIT ?2 OFFSET ?3",
            )?;
            let rows = stmt
                .query_map(
                    params![kind.map(kind_str), limit as i64, offset as i64],
                    |row| {
                        let detail: String = row.get(5)?;
                        let status: String = row.get(6)?;
                        Ok(ActivityRecord {
                            id: row.get(0)?,
                            ts: Timestamp(row.get(1)?),
                            kind: parse_kind(&row.get::<_, String>(2)?),
                            actor: row.get(3)?,
                            summary: row.get(4)?,
                            detail: serde_json::from_str(&detail)
                                .unwrap_or(serde_json::Value::Null),
                            status: parse_status(&status),
                            redacted: row.get::<_, i64>(7)? == 1,
                        })
                    },
                )?
                .collect::<std::result::Result<Vec<_>, _>>()?;
            Ok(rows)
        })
    }

    pub fn count_activity(&self, kind: Option<ActivityKind>) -> Result<i64> {
        self.with_conn(|conn| {
            let count: i64 = conn.query_row(
                "SELECT COUNT(*) FROM activity WHERE (?1 IS NULL OR kind = ?1)",
                params![kind.map(kind_str)],
                |r| r.get(0),
            )?;
            Ok(count)
        })
    }

    pub fn clear_activity(&self) -> Result<usize> {
        self.with_conn(|conn| {
            let removed = conn.execute("DELETE FROM activity", [])?;
            Ok(removed)
        })
    }

    /// Activity as newline-delimited JSON, for a plain `export` action.
    pub fn export_activity(&self, limit: u32) -> Result<String> {
        let records = self.list_activity(None, limit, 0)?;
        let mut out = String::new();
        for record in records {
            out.push_str(&serde_json::to_string(&record)?);
            out.push('\n');
        }
        Ok(out)
    }
}

pub struct NewActivity {
    pub kind: ActivityKind,
    pub actor: String,
    pub summary: String,
    pub detail: serde_json::Value,
    pub status: ActivityStatus,
    pub redacted: bool,
}

fn kind_str(kind: ActivityKind) -> &'static str {
    match kind {
        ActivityKind::Index => "index",
        ActivityKind::Search => "search",
        ActivityKind::Chat => "chat",
        ActivityKind::Agent => "agent",
        ActivityKind::Permission => "permission",
        ActivityKind::Memory => "memory",
        ActivityKind::Project => "project",
        ActivityKind::System => "system",
    }
}

fn parse_kind(value: &str) -> ActivityKind {
    match value {
        "index" => ActivityKind::Index,
        "search" => ActivityKind::Search,
        "chat" => ActivityKind::Chat,
        "agent" => ActivityKind::Agent,
        "permission" => ActivityKind::Permission,
        "memory" => ActivityKind::Memory,
        "project" => ActivityKind::Project,
        _ => ActivityKind::System,
    }
}

fn status_str(status: ActivityStatus) -> &'static str {
    match status {
        ActivityStatus::Ok => "ok",
        ActivityStatus::Denied => "denied",
        ActivityStatus::Failed => "failed",
        ActivityStatus::Pending => "pending",
        ActivityStatus::Cancelled => "cancelled",
    }
}

fn parse_status(value: &str) -> ActivityStatus {
    match value {
        "denied" => ActivityStatus::Denied,
        "failed" => ActivityStatus::Failed,
        "pending" => ActivityStatus::Pending,
        "cancelled" => ActivityStatus::Cancelled,
        _ => ActivityStatus::Ok,
    }
}
