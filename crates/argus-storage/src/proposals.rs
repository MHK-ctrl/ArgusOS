use crate::db::Db;
use argus_core::error::Result;
use argus_core::ids::{new_id, now_ms, Timestamp};
use argus_core::models::{AgentRun, ProposalStatus, RunStatus, WriteProposal};
use rusqlite::{params, OptionalExtension};

impl Db {
    pub fn create_proposal(
        &self,
        run_id: Option<&str>,
        path: &str,
        before: &str,
        after: &str,
    ) -> Result<WriteProposal> {
        let id = new_id("prop");
        let now = now_ms();
        self.with_conn(|conn| {
            conn.execute(
                "INSERT INTO proposals (id, run_id, path, before, after, created_at, status)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, 'pending')",
                params![id, run_id, path, before, after, now],
            )?;
            Ok(())
        })?;
        Ok(WriteProposal {
            id,
            run_id: run_id.map(str::to_string),
            path: path.to_string(),
            before: before.to_string(),
            after: after.to_string(),
            created_at: Timestamp(now),
            status: ProposalStatus::Pending,
        })
    }

    pub fn get_proposal(&self, id: &str) -> Result<Option<WriteProposal>> {
        self.with_conn(|conn| {
            let mut stmt = conn.prepare(
                "SELECT id, run_id, path, before, after, created_at, status
                 FROM proposals WHERE id = ?1",
            )?;
            Ok(stmt.query_row(params![id], map_proposal).optional()?)
        })
    }

    pub fn list_proposals(&self, status: Option<ProposalStatus>) -> Result<Vec<WriteProposal>> {
        self.with_conn(|conn| {
            let mut stmt = conn.prepare(
                "SELECT id, run_id, path, before, after, created_at, status
                 FROM proposals WHERE (?1 IS NULL OR status = ?1)
                 ORDER BY created_at DESC",
            )?;
            let rows = stmt
                .query_map(params![status.map(status_str)], map_proposal)?
                .collect::<std::result::Result<Vec<_>, _>>()?;
            Ok(rows)
        })
    }

    pub fn set_proposal_status(&self, id: &str, status: ProposalStatus) -> Result<()> {
        self.with_conn(|conn| {
            conn.execute(
                "UPDATE proposals SET status = ?2 WHERE id = ?1",
                params![id, status_str(status)],
            )?;
            Ok(())
        })
    }

    pub fn create_run(&self, agent_id: &str, task: &str) -> Result<AgentRun> {
        let id = new_id("run");
        let now = now_ms();
        self.with_conn(|conn| {
            conn.execute(
                "INSERT INTO agent_runs (id, agent_id, task, status, started_at)
                 VALUES (?1, ?2, ?3, 'running', ?4)",
                params![id, agent_id, task, now],
            )?;
            Ok(())
        })?;
        Ok(AgentRun {
            id,
            agent_id: agent_id.to_string(),
            task: task.to_string(),
            status: RunStatus::Running,
            started_at: Timestamp(now),
            finished_at: None,
            error: None,
            result: None,
        })
    }

    pub fn finish_run(
        &self,
        id: &str,
        status: RunStatus,
        result: Option<&str>,
        error: Option<&str>,
    ) -> Result<()> {
        self.with_conn(|conn| {
            conn.execute(
                "UPDATE agent_runs SET status = ?2, finished_at = ?3, result = ?4, error = ?5 WHERE id = ?1",
                params![id, status_str_run(status), now_ms(), result, error],
            )?;
            Ok(())
        })
    }

    pub fn list_runs(&self, limit: u32) -> Result<Vec<AgentRun>> {
        self.with_conn(|conn| {
            let mut stmt = conn.prepare(
                "SELECT id, agent_id, task, status, started_at, finished_at, error, result
                 FROM agent_runs ORDER BY started_at DESC LIMIT ?1",
            )?;
            let rows = stmt
                .query_map(params![limit as i64], |row| {
                    Ok(AgentRun {
                        id: row.get(0)?,
                        agent_id: row.get(1)?,
                        task: row.get(2)?,
                        status: parse_run(&row.get::<_, String>(3)?),
                        started_at: Timestamp(row.get(4)?),
                        finished_at: row.get::<_, Option<i64>>(5)?.map(Timestamp),
                        error: row.get(6)?,
                        result: row.get(7)?,
                    })
                })?
                .collect::<std::result::Result<Vec<_>, _>>()?;
            Ok(rows)
        })
    }
}

fn map_proposal(row: &rusqlite::Row<'_>) -> rusqlite::Result<WriteProposal> {
    Ok(WriteProposal {
        id: row.get(0)?,
        run_id: row.get(1)?,
        path: row.get(2)?,
        before: row.get(3)?,
        after: row.get(4)?,
        created_at: Timestamp(row.get(5)?),
        status: match row.get::<_, String>(6)?.as_str() {
            "applied" => ProposalStatus::Applied,
            "rejected" => ProposalStatus::Rejected,
            _ => ProposalStatus::Pending,
        },
    })
}

fn status_str(status: ProposalStatus) -> &'static str {
    match status {
        ProposalStatus::Pending => "pending",
        ProposalStatus::Applied => "applied",
        ProposalStatus::Rejected => "rejected",
    }
}

fn status_str_run(status: RunStatus) -> &'static str {
    match status {
        RunStatus::Queued => "queued",
        RunStatus::Running => "running",
        RunStatus::Completed => "completed",
        RunStatus::Failed => "failed",
        RunStatus::Cancelled => "cancelled",
        RunStatus::AwaitingApproval => "awaitingapproval",
    }
}

fn parse_run(value: &str) -> RunStatus {
    match value {
        "queued" => RunStatus::Queued,
        "completed" => RunStatus::Completed,
        "failed" => RunStatus::Failed,
        "cancelled" => RunStatus::Cancelled,
        "awaitingapproval" => RunStatus::AwaitingApproval,
        _ => RunStatus::Running,
    }
}
