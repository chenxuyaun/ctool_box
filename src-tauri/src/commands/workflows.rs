use crate::app_state::AppState;
use crate::db::repository::{RunRepo, WorkflowRepo};
use crate::domain::workflow::{
    Workflow, WorkflowLayout, WorkflowNode, WorkflowNodeType, WorkflowRun,
};
use crate::engines::workflow_engine::WorkflowEngine;
use tauri::State;
use uuid::Uuid;

#[tauri::command]
pub fn list_workflows(state: State<AppState>) -> Result<Vec<Workflow>, String> {
    let conn = state.db.conn.lock().map_err(|e| e.to_string())?;
    let mut wfs = WorkflowRepo.list(&conn).map_err(|e| e.to_string())?;
    for wf in &mut wfs {
        wf.nodes = Some(
            WorkflowRepo
                .list_nodes(&conn, wf.id)
                .map_err(|e| e.to_string())?,
        );
    }
    Ok(wfs)
}

#[tauri::command]
pub fn create_workflow(
    state: State<AppState>,
    name: String,
    description: String,
    layout: String,
    version: String,
) -> Result<Workflow, String> {
    let conn = state.db.conn.lock().map_err(|e| e.to_string())?;
    let now = chrono::Utc::now();
    let w = Workflow {
        id: Uuid::new_v4(),
        name,
        description,
        layout: if layout == "graph" {
            WorkflowLayout::Graph
        } else {
            WorkflowLayout::List
        },
        version,
        created_at: now,
        updated_at: now,
        nodes: None,
    };
    WorkflowRepo.insert(&conn, &w).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn update_workflow(
    state: State<AppState>,
    id: String,
    name: Option<String>,
    description: Option<String>,
    layout: Option<String>,
    version: Option<String>,
) -> Result<Workflow, String> {
    let conn = state.db.conn.lock().map_err(|e| e.to_string())?;
    let uid: Uuid = id.parse().map_err(|e: uuid::Error| e.to_string())?;
    let mut w = WorkflowRepo.get(&conn, uid)?.ok_or("not found")?;
    if let Some(v) = name {
        w.name = v;
    }
    if let Some(v) = description {
        w.description = v;
    }
    if let Some(v) = layout {
        w.layout = if v == "graph" {
            WorkflowLayout::Graph
        } else {
            WorkflowLayout::List
        };
    }
    if let Some(v) = version {
        w.version = v;
    }
    w.updated_at = chrono::Utc::now();
    WorkflowRepo.update(&conn, &w).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn delete_workflow(state: State<AppState>, id: String) -> Result<(), String> {
    let conn = state.db.conn.lock().map_err(|e| e.to_string())?;
    WorkflowRepo
        .delete(&conn, id.parse().map_err(|e: uuid::Error| e.to_string())?)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn add_workflow_node(
    state: State<AppState>,
    workflow_id: String,
    order_index: i32,
    r#type: String,
    config: serde_json::Value,
) -> Result<WorkflowNode, String> {
    let conn = state.db.conn.lock().map_err(|e| e.to_string())?;
    let now = chrono::Utc::now();
    let n = WorkflowNode {
        id: Uuid::new_v4(),
        workflow_id: workflow_id
            .parse()
            .map_err(|e: uuid::Error| e.to_string())?,
        order_index,
        node_type: serde_json::from_value(serde_json::json!(r#type))
            .unwrap_or(WorkflowNodeType::Output),
        config,
        next_on_success: None,
        next_on_failure: None,
        created_at: now,
        updated_at: now,
    };
    WorkflowRepo
        .insert_node(&conn, &n)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn delete_workflow_node(state: State<AppState>, id: String) -> Result<(), String> {
    let conn = state.db.conn.lock().map_err(|e| e.to_string())?;
    WorkflowRepo
        .delete_node(&conn, id.parse().map_err(|e: uuid::Error| e.to_string())?)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn run_workflow(
    state: State<AppState>,
    workflow_id: String,
    input: serde_json::Value,
) -> Result<serde_json::Value, String> {
    WorkflowEngine::run(
        &state.db,
        workflow_id
            .parse()
            .map_err(|e: uuid::Error| e.to_string())?,
        input,
    )
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn list_run_logs(
    state: State<AppState>,
    workflow_id: Option<String>,
    status: Option<String>,
) -> Result<Vec<WorkflowRun>, String> {
    let conn = state.db.conn.lock().map_err(|e| e.to_string())?;
    RunRepo
        .list_runs(
            &conn,
            workflow_id.and_then(|s| s.parse().ok()),
            status.as_deref(),
        )
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_run_log(state: State<AppState>, run_id: String) -> Result<Option<WorkflowRun>, String> {
    let conn = state.db.conn.lock().map_err(|e| e.to_string())?;
    RunRepo
        .get_run(
            &conn,
            run_id.parse().map_err(|e: uuid::Error| e.to_string())?,
        )
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_run_step_logs(
    state: State<AppState>,
    run_id: String,
) -> Result<serde_json::Value, String> {
    let conn = state.db.conn.lock().map_err(|e| e.to_string())?;
    let rid: Uuid = run_id.parse().map_err(|e: uuid::Error| e.to_string())?;
    let steps = RunRepo
        .list_steps_by_run(&conn, rid)
        .map_err(|e| e.to_string())?;
    let mut result = Vec::new();
    for step in steps {
        let logs = RunRepo
            .get_logs(&conn, step.id)
            .map_err(|e| e.to_string())?;
        result.push(serde_json::json!({
            "step": {"id": step.id.to_string(), "order_index": step.order_index, "status": format!("{:?}", step.status), "input": step.input, "output": step.output, "error": step.error, "duration_ms": step.duration_ms},
            "logs": logs.iter().map(|l| serde_json::json!({"level": format!("{:?}", l.level), "source": l.source, "message": l.message, "timestamp": l.timestamp.to_rfc3339(), "data": l.data})).collect::<Vec<_>>()
        }));
    }
    Ok(serde_json::json!(result))
}

#[tauri::command]
pub fn list_audit_logs(
    state: State<AppState>,
    limit: Option<i64>,
) -> Result<Vec<crate::domain::audit_log::AuditLog>, String> {
    let conn = state.db.conn.lock().map_err(|e| e.to_string())?;
    crate::db::repository::AuditRepo
        .list(&conn, limit.unwrap_or(50))
        .map_err(|e| e.to_string())
}
