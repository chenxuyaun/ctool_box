use rusqlite::{params, Connection};
use uuid::Uuid;

use super::base::{from_json_or_default, to_json};
use crate::domain::workflow::{Workflow, WorkflowLayout, WorkflowNode, WorkflowNodeType};
use crate::domain::{AppError, AppResult};

fn ts(row: &rusqlite::Row, idx: usize) -> chrono::DateTime<chrono::Utc> {
    row.get::<_, String>(idx)
        .ok()
        .and_then(|s| chrono::DateTime::parse_from_rfc3339(&s).ok())
        .map(|dt| dt.into())
        .unwrap_or_else(chrono::Utc::now)
}

pub struct WorkflowRepo;

impl WorkflowRepo {
    // ─── Workflows ───
    pub fn list(&self, conn: &Connection) -> AppResult<Vec<Workflow>> {
        let mut stmt = conn
            .prepare("SELECT id, name, description, layout, version, created_at, updated_at FROM workflows ORDER BY name")
            .map_err(|e| AppError::Database(e.to_string()))?;
        let rows = stmt
            .query_map([], |row| {
                let ly: String = row.get(3)?;
                Ok(Workflow {
                    id: row.get::<_, String>(0)?.parse().unwrap_or_default(),
                    name: row.get(1)?,
                    description: row.get(2)?,
                    layout: if ly == "graph" {
                        WorkflowLayout::Graph
                    } else {
                        WorkflowLayout::List
                    },
                    version: row.get(4)?,
                    created_at: ts(row, 5),
                    updated_at: ts(row, 6),
                    nodes: None,
                })
            })
            .map_err(|e| AppError::Database(e.to_string()))?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(|e| AppError::Database(e.to_string()))
    }

    pub fn get(&self, conn: &Connection, id: Uuid) -> AppResult<Option<Workflow>> {
        let mut stmt = conn
            .prepare("SELECT id, name, description, layout, version, created_at, updated_at FROM workflows WHERE id = ?1")
            .map_err(|e| AppError::Database(e.to_string()))?;
        let mut rows = stmt
            .query_map(params![id.to_string()], |row| {
                let ly: String = row.get(3)?;
                Ok(Workflow {
                    id: row.get::<_, String>(0)?.parse().unwrap_or_default(),
                    name: row.get(1)?,
                    description: row.get(2)?,
                    layout: if ly == "graph" {
                        WorkflowLayout::Graph
                    } else {
                        WorkflowLayout::List
                    },
                    version: row.get(4)?,
                    created_at: ts(row, 5),
                    updated_at: ts(row, 6),
                    nodes: None,
                })
            })
            .map_err(|e| AppError::Database(e.to_string()))?;
        rows.next()
            .transpose()
            .map_err(|e| AppError::Database(e.to_string()))
    }

    pub fn insert(&self, conn: &Connection, w: &Workflow) -> AppResult<Workflow> {
        let now = chrono::Utc::now().to_rfc3339();
        let ly = match w.layout {
            WorkflowLayout::List => "list",
            WorkflowLayout::Graph => "graph",
        };
        conn.execute(
            "INSERT INTO workflows (id,name,description,layout,version,created_at,updated_at) VALUES (?1,?2,?3,?4,?5,?6,?7)",
            params![w.id.to_string(), w.name, w.description, ly, w.version, now, now],
        ).map_err(|e| AppError::Database(e.to_string()))?;
        Ok(Workflow {
            created_at: chrono::Utc::now(),
            updated_at: chrono::Utc::now(),
            ..w.clone()
        })
    }

    pub fn update(&self, conn: &Connection, w: &Workflow) -> AppResult<Workflow> {
        let now = chrono::Utc::now().to_rfc3339();
        let ly = match w.layout {
            WorkflowLayout::List => "list",
            WorkflowLayout::Graph => "graph",
        };
        let aff = conn.execute(
            "UPDATE workflows SET name=?2,description=?3,layout=?4,version=?5,updated_at=?6 WHERE id=?1",
            params![w.id.to_string(), w.name, w.description, ly, w.version, now],
        ).map_err(|e| AppError::Database(e.to_string()))?;
        if aff == 0 {
            return Err(AppError::NotFound(format!("workflow {}", w.id)));
        }
        Ok(Workflow {
            updated_at: chrono::Utc::now(),
            ..w.clone()
        })
    }

    pub fn delete(&self, conn: &Connection, id: Uuid) -> AppResult<()> {
        conn.execute(
            "DELETE FROM workflows WHERE id = ?1",
            params![id.to_string()],
        )
        .map_err(|e| AppError::Database(e.to_string()))?;
        Ok(())
    }

    // ─── Workflow Nodes ───
    pub fn list_nodes(&self, conn: &Connection, workflow_id: Uuid) -> AppResult<Vec<WorkflowNode>> {
        let mut stmt = conn
            .prepare("SELECT id, workflow_id, order_index, type, config, next_on_success, next_on_failure, created_at, updated_at FROM workflow_nodes WHERE workflow_id = ?1 ORDER BY order_index")
            .map_err(|e| AppError::Database(e.to_string()))?;
        let rows = stmt
            .query_map(params![workflow_id.to_string()], |row| {
                let ty: String = row.get(3)?;
                Ok(WorkflowNode {
                    id: row.get::<_, String>(0)?.parse().unwrap_or_default(),
                    workflow_id: row.get::<_, String>(1)?.parse().unwrap_or_default(),
                    order_index: row.get(2)?,
                    node_type: serde_json::from_value(serde_json::json!(ty))
                        .unwrap_or(WorkflowNodeType::Output),
                    config: from_json_or_default(&row.get::<_, String>(4)?),
                    next_on_success: row
                        .get::<_, Option<String>>(5)?
                        .and_then(|s| s.parse().ok()),
                    next_on_failure: row
                        .get::<_, Option<String>>(6)?
                        .and_then(|s| s.parse().ok()),
                    created_at: ts(row, 7),
                    updated_at: ts(row, 8),
                })
            })
            .map_err(|e| AppError::Database(e.to_string()))?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(|e| AppError::Database(e.to_string()))
    }

    pub fn insert_node(&self, conn: &Connection, n: &WorkflowNode) -> AppResult<WorkflowNode> {
        let now = chrono::Utc::now().to_rfc3339();
        let cfg = to_json(&n.config)?;
        conn.execute(
            "INSERT INTO workflow_nodes (id,workflow_id,order_index,type,config,next_on_success,next_on_failure,created_at,updated_at) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9)",
            params![n.id.to_string(), n.workflow_id.to_string(), n.order_index, node_type_str(&n.node_type), cfg, n.next_on_success.map(|u| u.to_string()), n.next_on_failure.map(|u| u.to_string()), now, now],
        ).map_err(|e| AppError::Database(e.to_string()))?;
        Ok(WorkflowNode {
            created_at: chrono::Utc::now(),
            updated_at: chrono::Utc::now(),
            ..n.clone()
        })
    }

    pub fn delete_node(&self, conn: &Connection, id: Uuid) -> AppResult<()> {
        conn.execute(
            "DELETE FROM workflow_nodes WHERE id = ?1",
            params![id.to_string()],
        )
        .map_err(|e| AppError::Database(e.to_string()))?;
        Ok(())
    }
}

fn node_type_str(t: &WorkflowNodeType) -> &str {
    match t {
        WorkflowNodeType::TextInput => "text_input",
        WorkflowNodeType::PromptTemplate => "prompt_template",
        WorkflowNodeType::SkillCall => "skill_call",
        WorkflowNodeType::AgentCall => "agent_call",
        WorkflowNodeType::ModelCall => "model_call",
        WorkflowNodeType::Output => "output",
        WorkflowNodeType::FileRead => "file_read",
        WorkflowNodeType::TextProcess => "text_process",
        WorkflowNodeType::Translate => "translate",
        WorkflowNodeType::Condition => "condition",
        WorkflowNodeType::Loop => "loop",
        WorkflowNodeType::Export => "export",
    }
}
