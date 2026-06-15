use rusqlite::{params, Connection};

use super::base::from_json_or_default;
use crate::domain::audit_log::{AuditLog, AuditResult};
use crate::domain::{AppError, AppResult};

pub struct AuditRepo;

impl AuditRepo {
    /// Append an immutable audit log entry
    pub fn insert(&self, conn: &Connection, entry: &AuditLog) -> AppResult<()> {
        conn.execute(
            "INSERT INTO audit_logs (id, actor, action, capability, target, result, detail, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                entry.id.to_string(),
                entry.actor,
                entry.action,
                entry.capability,
                entry.target,
                audit_result_str(&entry.result),
                super::base::to_json(&entry.detail)?,
                entry.created_at.to_rfc3339(),
            ],
        )
        .map_err(|e| AppError::Database(e.to_string()))?;
        Ok(())
    }

    /// List audit logs, newest first, with optional limit
    pub fn list(&self, conn: &Connection, limit: i64) -> AppResult<Vec<AuditLog>> {
        let mut stmt = conn
            .prepare(
                "SELECT id, actor, action, capability, target, result, detail, created_at
                 FROM audit_logs ORDER BY created_at DESC LIMIT ?1",
            )
            .map_err(|e| AppError::Database(e.to_string()))?;
        let rows = stmt
            .query_map(params![limit], |row| {
                let result_str: String = row.get(5)?;
                Ok(AuditLog {
                    id: row.get::<_, String>(0)?.parse().unwrap_or_default(),
                    actor: row.get(1)?,
                    action: row.get(2)?,
                    capability: row.get(3)?,
                    target: row.get(4)?,
                    result: match result_str.as_str() {
                        "denied" => AuditResult::Denied,
                        "confirmed" => AuditResult::Confirmed,
                        "started" => AuditResult::Started,
                        "completed" => AuditResult::Completed,
                        "cancelled" => AuditResult::Cancelled,
                        "error" => AuditResult::Error,
                        _ => AuditResult::Allowed,
                    },
                    detail: from_json_or_default(&row.get::<_, String>(6)?),
                    created_at: chrono::DateTime::parse_from_rfc3339(&row.get::<_, String>(7)?)
                        .unwrap_or_default()
                        .into(),
                })
            })
            .map_err(|e| AppError::Database(e.to_string()))?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(|e| AppError::Database(e.to_string()))
    }

    /// List audit logs by actor
    pub fn list_by_actor(
        &self,
        conn: &Connection,
        actor: &str,
        limit: i64,
    ) -> AppResult<Vec<AuditLog>> {
        let mut stmt = conn
            .prepare("SELECT id, actor, action, capability, target, result, detail, created_at FROM audit_logs WHERE actor = ?1 ORDER BY created_at DESC LIMIT ?2")
            .map_err(|e| AppError::Database(e.to_string()))?;
        let rows = stmt
            .query_map(params![actor, limit], |row| {
                let result_str: String = row.get(5)?;
                Ok(AuditLog {
                    id: row.get::<_, String>(0)?.parse().unwrap_or_default(),
                    actor: row.get(1)?,
                    action: row.get(2)?,
                    capability: row.get(3)?,
                    target: row.get(4)?,
                    result: match result_str.as_str() {
                        "denied" => AuditResult::Denied,
                        "confirmed" => AuditResult::Confirmed,
                        "started" => AuditResult::Started,
                        "completed" => AuditResult::Completed,
                        "cancelled" => AuditResult::Cancelled,
                        "error" => AuditResult::Error,
                        _ => AuditResult::Allowed,
                    },
                    detail: from_json_or_default(&row.get::<_, String>(6)?),
                    created_at: chrono::DateTime::parse_from_rfc3339(&row.get::<_, String>(7)?)
                        .unwrap_or_default()
                        .into(),
                })
            })
            .map_err(|e| AppError::Database(e.to_string()))?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(|e| AppError::Database(e.to_string()))
    }
}

pub fn audit_result_str(r: &AuditResult) -> &str {
    match r {
        AuditResult::Allowed => "allowed",
        AuditResult::Denied => "denied",
        AuditResult::Confirmed => "confirmed",
        AuditResult::Started => "started",
        AuditResult::Completed => "completed",
        AuditResult::Cancelled => "cancelled",
        AuditResult::Error => "error",
    }
}
