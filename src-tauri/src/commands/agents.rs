use crate::app_state::AppState;
use crate::db::repository::AgentRepo;
use crate::domain::agent::{Agent, AgentMemoryConfig, AgentStrategy};
use crate::engines::agent_engine::AgentEngine;
use tauri::State;
use uuid::Uuid;

#[tauri::command]
pub fn list_agents(state: State<AppState>) -> Result<Vec<Agent>, String> {
    let conn = state.db.conn.lock().map_err(|e| e.to_string())?;
    AgentRepo.list(&conn).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn create_agent(
    state: State<AppState>,
    name: String,
    role: String,
    system_prompt: String,
    allowed_tools: Vec<String>,
    permission_scope: serde_json::Value,
    memory_config: serde_json::Value,
    strategy: serde_json::Value,
) -> Result<Agent, String> {
    let conn = state.db.conn.lock().map_err(|e| e.to_string())?;
    let now = chrono::Utc::now();
    let a = Agent {
        id: Uuid::new_v4(),
        name,
        role,
        system_prompt,
        allowed_tools,
        permission_scope,
        memory_config: serde_json::from_value(memory_config)
            .unwrap_or(AgentMemoryConfig::default()),
        strategy: serde_json::from_value(strategy).unwrap_or(AgentStrategy::default()),
        enabled: true,
        created_at: now,
        updated_at: now,
    };
    AgentRepo.insert(&conn, &a).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn update_agent(
    state: State<AppState>,
    id: String,
    name: Option<String>,
    role: Option<String>,
    system_prompt: Option<String>,
    allowed_tools: Option<Vec<String>>,
    permission_scope: Option<serde_json::Value>,
    memory_config: Option<serde_json::Value>,
    strategy: Option<serde_json::Value>,
    enabled: Option<bool>,
) -> Result<Agent, String> {
    let conn = state.db.conn.lock().map_err(|e| e.to_string())?;
    let uid: Uuid = id.parse().map_err(|e: uuid::Error| e.to_string())?;
    let mut a = AgentRepo.get(&conn, uid)?.ok_or("not found")?;
    if let Some(v) = name {
        a.name = v;
    }
    if let Some(v) = role {
        a.role = v;
    }
    if let Some(v) = system_prompt {
        a.system_prompt = v;
    }
    if let Some(v) = allowed_tools {
        a.allowed_tools = v;
    }
    if let Some(v) = permission_scope {
        a.permission_scope = v;
    }
    if let Some(v) = memory_config {
        a.memory_config = serde_json::from_value(v).unwrap_or_default();
    }
    if let Some(v) = strategy {
        a.strategy = serde_json::from_value(v).unwrap_or_default();
    }
    if let Some(v) = enabled {
        a.enabled = v;
    }
    a.updated_at = chrono::Utc::now();
    AgentRepo.update(&conn, &a).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn delete_agent(state: State<AppState>, id: String) -> Result<(), String> {
    let conn = state.db.conn.lock().map_err(|e| e.to_string())?;
    AgentRepo
        .delete(&conn, id.parse().map_err(|e: uuid::Error| e.to_string())?)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn run_agent_test(
    state: State<AppState>,
    agent_id: String,
    user_message: String,
) -> Result<serde_json::Value, String> {
    AgentEngine::run_test(
        &state.db,
        agent_id.parse().map_err(|e: uuid::Error| e.to_string())?,
        &user_message,
    )
    .map_err(|e| e.to_string())
}
