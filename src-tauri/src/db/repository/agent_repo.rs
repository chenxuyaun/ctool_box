use rusqlite::{params, Connection};
use uuid::Uuid;

use super::base::{from_json_or_default, to_json};
use crate::domain::agent::{Agent, AgentToolPermission};
use crate::domain::permission::Capability;
use crate::domain::{AppError, AppResult};

fn ts(row: &rusqlite::Row, idx: usize) -> chrono::DateTime<chrono::Utc> {
    row.get::<_, String>(idx)
        .ok()
        .and_then(|s| chrono::DateTime::parse_from_rfc3339(&s).ok())
        .map(|dt| dt.into())
        .unwrap_or_else(chrono::Utc::now)
}

pub struct AgentRepo;

impl AgentRepo {
    // ─── Agents ───
    pub fn list(&self, conn: &Connection) -> AppResult<Vec<Agent>> {
        let mut stmt = conn
            .prepare("SELECT id, name, role, system_prompt, allowed_tools, permission_scope, memory_config, strategy, enabled, created_at, updated_at FROM agents ORDER BY name")
            .map_err(|e| AppError::Database(e.to_string()))?;
        let rows = stmt
            .query_map([], |row| {
                Ok(Agent {
                    id: row.get::<_, String>(0)?.parse().unwrap_or_default(),
                    name: row.get(1)?,
                    role: row.get(2)?,
                    system_prompt: row.get(3)?,
                    allowed_tools: from_json_or_default(&row.get::<_, String>(4)?),
                    permission_scope: from_json_or_default(&row.get::<_, String>(5)?),
                    memory_config: from_json_or_default(&row.get::<_, String>(6)?),
                    strategy: from_json_or_default(&row.get::<_, String>(7)?),
                    enabled: row.get::<_, i32>(8)? != 0,
                    created_at: ts(row, 9),
                    updated_at: ts(row, 10),
                })
            })
            .map_err(|e| AppError::Database(e.to_string()))?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(|e| AppError::Database(e.to_string()))
    }

    pub fn get(&self, conn: &Connection, id: Uuid) -> AppResult<Option<Agent>> {
        let mut stmt = conn
            .prepare("SELECT id, name, role, system_prompt, allowed_tools, permission_scope, memory_config, strategy, enabled, created_at, updated_at FROM agents WHERE id = ?1")
            .map_err(|e| AppError::Database(e.to_string()))?;
        let mut rows = stmt
            .query_map(params![id.to_string()], |row| {
                Ok(Agent {
                    id: row.get::<_, String>(0)?.parse().unwrap_or_default(),
                    name: row.get(1)?,
                    role: row.get(2)?,
                    system_prompt: row.get(3)?,
                    allowed_tools: from_json_or_default(&row.get::<_, String>(4)?),
                    permission_scope: from_json_or_default(&row.get::<_, String>(5)?),
                    memory_config: from_json_or_default(&row.get::<_, String>(6)?),
                    strategy: from_json_or_default(&row.get::<_, String>(7)?),
                    enabled: row.get::<_, i32>(8)? != 0,
                    created_at: ts(row, 9),
                    updated_at: ts(row, 10),
                })
            })
            .map_err(|e| AppError::Database(e.to_string()))?;
        rows.next()
            .transpose()
            .map_err(|e| AppError::Database(e.to_string()))
    }

    pub fn insert(&self, conn: &Connection, a: &Agent) -> AppResult<Agent> {
        let now = chrono::Utc::now().to_rfc3339();
        let tools = to_json(&a.allowed_tools)?;
        let scope = to_json(&a.permission_scope)?;
        let mem = to_json(&a.memory_config)?;
        let strat = to_json(&a.strategy)?;
        conn.execute(
            "INSERT INTO agents (id,name,role,system_prompt,allowed_tools,permission_scope,memory_config,strategy,enabled,created_at,updated_at) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11)",
            params![a.id.to_string(), a.name, a.role, a.system_prompt, tools, scope, mem, strat, a.enabled as i32, now, now],
        ).map_err(|e| AppError::Database(e.to_string()))?;
        Ok(Agent {
            created_at: chrono::Utc::now(),
            updated_at: chrono::Utc::now(),
            ..a.clone()
        })
    }

    pub fn update(&self, conn: &Connection, a: &Agent) -> AppResult<Agent> {
        let now = chrono::Utc::now().to_rfc3339();
        let aff = conn.execute(
            "UPDATE agents SET name=?2,role=?3,system_prompt=?4,allowed_tools=?5,permission_scope=?6,memory_config=?7,strategy=?8,enabled=?9,updated_at=?10 WHERE id=?1",
            params![a.id.to_string(), a.name, a.role, a.system_prompt, to_json(&a.allowed_tools)?, to_json(&a.permission_scope)?, to_json(&a.memory_config)?, to_json(&a.strategy)?, a.enabled as i32, now],
        ).map_err(|e| AppError::Database(e.to_string()))?;
        if aff == 0 {
            return Err(AppError::NotFound(format!("agent {}", a.id)));
        }
        Ok(Agent {
            updated_at: chrono::Utc::now(),
            ..a.clone()
        })
    }

    pub fn delete(&self, conn: &Connection, id: Uuid) -> AppResult<()> {
        conn.execute("DELETE FROM agents WHERE id = ?1", params![id.to_string()])
            .map_err(|e| AppError::Database(e.to_string()))?;
        Ok(())
    }

    // ─── Agent Tool Permissions ───
    pub fn list_permissions(
        &self,
        conn: &Connection,
        agent_id: Uuid,
    ) -> AppResult<Vec<AgentToolPermission>> {
        let mut stmt = conn
            .prepare("SELECT id, agent_id, capability, allowed, require_confirm, created_at, updated_at FROM agent_tool_permissions WHERE agent_id = ?1")
            .map_err(|e| AppError::Database(e.to_string()))?;
        let rows = stmt
            .query_map(params![agent_id.to_string()], |row| {
                let cap_str: String = row.get(2)?;
                Ok(AgentToolPermission {
                    id: row.get::<_, String>(0)?.parse().unwrap_or_default(),
                    agent_id: row.get::<_, String>(1)?.parse().unwrap_or_default(),
                    capability: str_to_capability(&cap_str),
                    allowed: row.get::<_, i32>(3)? != 0,
                    require_confirm: row.get::<_, i32>(4)? != 0,
                    created_at: ts(row, 5),
                    updated_at: ts(row, 6),
                })
            })
            .map_err(|e| AppError::Database(e.to_string()))?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(|e| AppError::Database(e.to_string()))
    }

    pub fn insert_permission(
        &self,
        conn: &Connection,
        p: &AgentToolPermission,
    ) -> AppResult<AgentToolPermission> {
        let now = chrono::Utc::now().to_rfc3339();
        conn.execute(
            "INSERT INTO agent_tool_permissions (id,agent_id,capability,allowed,require_confirm,created_at,updated_at) VALUES (?1,?2,?3,?4,?5,?6,?7)",
            params![p.id.to_string(), p.agent_id.to_string(), capability_to_str(&p.capability), p.allowed as i32, p.require_confirm as i32, now, now],
        ).map_err(|e| AppError::Database(e.to_string()))?;
        Ok(AgentToolPermission {
            created_at: chrono::Utc::now(),
            updated_at: chrono::Utc::now(),
            ..p.clone()
        })
    }
}

fn capability_to_str(c: &Capability) -> &str {
    match c {
        Capability::FsRead => "fs.read",
        Capability::FsWrite => "fs.write",
        Capability::Network => "network",
        Capability::ModelCall => "model.call",
        Capability::Clipboard => "clipboard",
        Capability::Shell => "shell",
    }
}

fn str_to_capability(s: &str) -> Capability {
    match s {
        "fs.read" => Capability::FsRead,
        "fs.write" => Capability::FsWrite,
        "network" => Capability::Network,
        "model.call" => Capability::ModelCall,
        "clipboard" => Capability::Clipboard,
        _ => Capability::Shell,
    }
}
