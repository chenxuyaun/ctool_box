use rusqlite::{params, Connection};
use uuid::Uuid;

use super::base::{from_json_or_default, to_json};
use crate::domain::common::RunStatus;
use crate::domain::workflow::{LogLevel, StepLogEntry, WorkflowRun, WorkflowRunStep};
use crate::domain::{AppError, AppResult};

fn ts(row: &rusqlite::Row, idx: usize) -> chrono::DateTime<chrono::Utc> {
    row.get::<_, String>(idx)
        .ok()
        .and_then(|s| chrono::DateTime::parse_from_rfc3339(&s).ok())
        .map(|dt| dt.into())
        .unwrap_or_else(chrono::Utc::now)
}
fn ts_opt(row: &rusqlite::Row, idx: usize) -> Option<chrono::DateTime<chrono::Utc>> {
    row.get::<_, Option<String>>(idx)
        .ok()
        .flatten()
        .and_then(|s| chrono::DateTime::parse_from_rfc3339(&s).ok())
        .map(|dt| dt.into())
}

pub struct RunRepo;

impl RunRepo {
    // ─── Workflow Runs ───
    pub fn create_run(&self, conn: &Connection, r: &WorkflowRun) -> AppResult<WorkflowRun> {
        let now = chrono::Utc::now().to_rfc3339();
        let status_str = run_status_str(&r.status);
        let inp = to_json(&r.input)?;
        let out = to_json(&r.output)?;
        conn.execute(
            "INSERT INTO workflow_runs (id, workflow_id, status, input, output, error, started_at, ended_at, duration_ms, token_in, token_out, cost, created_at, updated_at) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14)",
            params![
                r.id.to_string(), r.workflow_id.to_string(), status_str, inp, out,
                r.error, r.started_at.map(|t| t.to_rfc3339()), r.ended_at.map(|t| t.to_rfc3339()),
                r.duration_ms, r.token_in, r.token_out, r.cost, now, now,
            ],
        ).map_err(|e| AppError::Database(e.to_string()))?;
        Ok(WorkflowRun {
            created_at: chrono::Utc::now(),
            updated_at: chrono::Utc::now(),
            ..r.clone()
        })
    }

    pub fn update_run_status(
        &self,
        conn: &Connection,
        run_id: Uuid,
        status: RunStatus,
        output: Option<serde_json::Value>,
        error: Option<&str>,
    ) -> AppResult<()> {
        let now = chrono::Utc::now().to_rfc3339();
        let ended = if matches!(
            status,
            RunStatus::Completed | RunStatus::Failed | RunStatus::Cancelled
        ) {
            Some(chrono::Utc::now().to_rfc3339())
        } else {
            None
        };
        let out = output.map(|v| to_json(&v)).transpose()?;
        conn.execute(
            "UPDATE workflow_runs SET status=?2, output=COALESCE(?3,output), error=?4, ended_at=COALESCE(?5,ended_at), updated_at=?6 WHERE id=?1",
            params![run_id.to_string(), run_status_str(&status), out, error, ended, now],
        ).map_err(|e| AppError::Database(e.to_string()))?;
        Ok(())
    }

    pub fn get_run(&self, conn: &Connection, id: Uuid) -> AppResult<Option<WorkflowRun>> {
        let mut stmt = conn
            .prepare("SELECT id, workflow_id, status, input, output, error, started_at, ended_at, duration_ms, token_in, token_out, cost, created_at, updated_at FROM workflow_runs WHERE id = ?1")
            .map_err(|e| AppError::Database(e.to_string()))?;
        let mut rows = stmt
            .query_map(params![id.to_string()], |row| {
                let st: String = row.get(2)?;
                Ok(WorkflowRun {
                    id: row.get::<_, String>(0)?.parse().unwrap_or_default(),
                    workflow_id: row.get::<_, String>(1)?.parse().unwrap_or_default(),
                    status: str_to_run_status(&st),
                    input: from_json_or_default(&row.get::<_, String>(3)?),
                    output: from_json_or_default(&row.get::<_, String>(4)?),
                    error: row.get(5)?,
                    started_at: ts_opt(row, 6),
                    ended_at: ts_opt(row, 7),
                    duration_ms: row.get(8)?,
                    token_in: row.get(9)?,
                    token_out: row.get(10)?,
                    cost: row.get(11)?,
                    created_at: ts(row, 12),
                    updated_at: ts(row, 13),
                })
            })
            .map_err(|e| AppError::Database(e.to_string()))?;
        rows.next()
            .transpose()
            .map_err(|e| AppError::Database(e.to_string()))
    }

    pub fn list_runs(
        &self,
        conn: &Connection,
        workflow_id: Option<Uuid>,
        status_filter: Option<&str>,
    ) -> AppResult<Vec<WorkflowRun>> {
        let mut sql = String::from("SELECT id, workflow_id, status, input, output, error, started_at, ended_at, duration_ms, token_in, token_out, cost, created_at, updated_at FROM workflow_runs WHERE 1=1");
        let mut param_values: Vec<String> = vec![];
        if let Some(wid) = workflow_id {
            sql.push_str(" AND workflow_id = ?");
            param_values.push(wid.to_string());
        }
        if let Some(s) = status_filter {
            sql.push_str(" AND status = ?");
            param_values.push(s.to_string());
        }
        sql.push_str(" ORDER BY created_at DESC LIMIT 100");

        let mut stmt = conn
            .prepare(&sql)
            .map_err(|e| AppError::Database(e.to_string()))?;
        let params_refs: Vec<&dyn rusqlite::types::ToSql> = param_values
            .iter()
            .map(|s| s as &dyn rusqlite::types::ToSql)
            .collect();
        let rows = stmt
            .query_map(params_refs.as_slice(), |row| {
                let st: String = row.get(2)?;
                Ok(WorkflowRun {
                    id: row.get::<_, String>(0)?.parse().unwrap_or_default(),
                    workflow_id: row.get::<_, String>(1)?.parse().unwrap_or_default(),
                    status: str_to_run_status(&st),
                    input: from_json_or_default(&row.get::<_, String>(3)?),
                    output: from_json_or_default(&row.get::<_, String>(4)?),
                    error: row.get(5)?,
                    started_at: ts_opt(row, 6),
                    ended_at: ts_opt(row, 7),
                    duration_ms: row.get(8)?,
                    token_in: row.get(9)?,
                    token_out: row.get(10)?,
                    cost: row.get(11)?,
                    created_at: ts(row, 12),
                    updated_at: ts(row, 13),
                })
            })
            .map_err(|e| AppError::Database(e.to_string()))?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(|e| AppError::Database(e.to_string()))
    }

    // ─── Workflow Run Steps ───
    pub fn create_step(
        &self,
        conn: &Connection,
        s: &WorkflowRunStep,
    ) -> AppResult<WorkflowRunStep> {
        let now = chrono::Utc::now().to_rfc3339();
        let inp = to_json(&s.input)?;
        let out = to_json(&s.output)?;
        conn.execute(
            "INSERT INTO workflow_run_steps (id, run_id, node_id, order_index, status, input, output, error, duration_ms, created_at, updated_at) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11)",
            params![s.id.to_string(), s.run_id.to_string(), s.node_id.to_string(), s.order_index, run_status_str(&s.status), inp, out, s.error, s.duration_ms, now, now],
        ).map_err(|e| AppError::Database(e.to_string()))?;
        Ok(WorkflowRunStep {
            created_at: chrono::Utc::now(),
            updated_at: chrono::Utc::now(),
            ..s.clone()
        })
    }

    pub fn update_step_status(
        &self,
        conn: &Connection,
        id: Uuid,
        status: RunStatus,
        output: Option<serde_json::Value>,
        error: Option<&str>,
        duration_ms: Option<i64>,
    ) -> AppResult<()> {
        let now = chrono::Utc::now().to_rfc3339();
        let out = output.map(|v| to_json(&v)).transpose()?;
        conn.execute(
            "UPDATE workflow_run_steps SET status=?2, output=COALESCE(?3,output), error=COALESCE(?4,error), duration_ms=COALESCE(?5,duration_ms), updated_at=?6 WHERE id=?1",
            params![id.to_string(), run_status_str(&status), out, error, duration_ms, now],
        ).map_err(|e| AppError::Database(e.to_string()))?;
        Ok(())
    }

    pub fn list_steps_by_run(
        &self,
        conn: &Connection,
        run_id: Uuid,
    ) -> AppResult<Vec<WorkflowRunStep>> {
        let mut stmt = conn
            .prepare("SELECT id, run_id, node_id, order_index, status, input, output, error, duration_ms, created_at, updated_at FROM workflow_run_steps WHERE run_id = ?1 ORDER BY order_index")
            .map_err(|e| AppError::Database(e.to_string()))?;
        let rows = stmt
            .query_map(params![run_id.to_string()], |row| {
                let st: String = row.get(4)?;
                Ok(WorkflowRunStep {
                    id: row.get::<_, String>(0)?.parse().unwrap_or_default(),
                    run_id: row.get::<_, String>(1)?.parse().unwrap_or_default(),
                    node_id: row.get::<_, String>(2)?.parse().unwrap_or_default(),
                    order_index: row.get(3)?,
                    status: str_to_run_status(&st),
                    input: from_json_or_default(&row.get::<_, String>(5)?),
                    output: from_json_or_default(&row.get::<_, String>(6)?),
                    error: row.get(7)?,
                    duration_ms: row.get(8)?,
                    created_at: ts(row, 9),
                    updated_at: ts(row, 10),
                })
            })
            .map_err(|e| AppError::Database(e.to_string()))?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(|e| AppError::Database(e.to_string()))
    }

    // ─── Run Step Logs (append-only) ───
    pub fn append_log(
        &self,
        conn: &Connection,
        run_step_id: Uuid,
        seq: i32,
        level: &str,
        source: &str,
        message: &str,
        data: Option<&serde_json::Value>,
    ) -> AppResult<()> {
        let now = chrono::Utc::now().to_rfc3339();
        let data_str = data.map(|v| to_json(v)).transpose()?;
        conn.execute(
            "INSERT INTO run_step_logs (run_step_id, seq, level, source, message, data, created_at) VALUES (?1,?2,?3,?4,?5,?6,?7)",
            params![run_step_id.to_string(), seq, level, source, message, data_str, now],
        ).map_err(|e| AppError::Database(e.to_string()))?;
        Ok(())
    }

    pub fn get_logs(&self, conn: &Connection, run_step_id: Uuid) -> AppResult<Vec<StepLogEntry>> {
        let mut stmt = conn
            .prepare("SELECT level, source, message, data, created_at FROM run_step_logs WHERE run_step_id = ?1 ORDER BY seq")
            .map_err(|e| AppError::Database(e.to_string()))?;
        let rows = stmt
            .query_map(params![run_step_id.to_string()], |row| {
                let lev: String = row.get(0)?;
                let src: String = row.get(1)?;
                Ok(StepLogEntry {
                    level: match lev.as_str() {
                        "warn" => LogLevel::Warn,
                        "error" => LogLevel::Error,
                        "debug" => LogLevel::Debug,
                        _ => LogLevel::Info,
                    },
                    source: src,
                    message: row.get(2)?,
                    data: row
                        .get::<_, Option<String>>(3)?
                        .and_then(|s| serde_json::from_str(&s).ok()),
                    timestamp: ts(row, 4),
                })
            })
            .map_err(|e| AppError::Database(e.to_string()))?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(|e| AppError::Database(e.to_string()))
    }
}

pub fn run_status_str(s: &RunStatus) -> &str {
    match s {
        RunStatus::Pending => "pending",
        RunStatus::Running => "running",
        RunStatus::Completed => "completed",
        RunStatus::Failed => "failed",
        RunStatus::Cancelled => "cancelled",
        RunStatus::Skipped => "skipped",
    }
}

pub fn str_to_run_status(s: &str) -> RunStatus {
    match s {
        "pending" => RunStatus::Pending,
        "running" => RunStatus::Running,
        "completed" => RunStatus::Completed,
        "failed" => RunStatus::Failed,
        "cancelled" => RunStatus::Cancelled,
        "skipped" => RunStatus::Skipped,
        _ => RunStatus::Pending,
    }
}
