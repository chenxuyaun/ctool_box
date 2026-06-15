use crate::app_state::AppState;
use crate::db::repository::PromptRepo;
use crate::domain::prompt_template::PromptTemplate;
use tauri::State;
use uuid::Uuid;

#[tauri::command]
pub fn list_prompts(
    state: State<AppState>,
    category: Option<String>,
) -> Result<Vec<PromptTemplate>, String> {
    let conn = state.db.conn.lock().map_err(|e| e.to_string())?;
    PromptRepo
        .list(&conn, category.as_deref())
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn create_prompt(
    state: State<AppState>,
    name: String,
    category: String,
    body: String,
    variables: Vec<String>,
    favorite: bool,
    version: String,
) -> Result<PromptTemplate, String> {
    let conn = state.db.conn.lock().map_err(|e| e.to_string())?;
    let now = chrono::Utc::now();
    let p = PromptTemplate {
        id: Uuid::new_v4(),
        name,
        category,
        body,
        variables,
        favorite,
        version,
        bound_skill_id: None,
        bound_agent_id: None,
        created_at: now,
        updated_at: now,
    };
    PromptRepo.insert(&conn, &p).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn update_prompt(
    state: State<AppState>,
    id: String,
    name: Option<String>,
    category: Option<String>,
    body: Option<String>,
    variables: Option<Vec<String>>,
    favorite: Option<bool>,
    version: Option<String>,
) -> Result<PromptTemplate, String> {
    let conn = state.db.conn.lock().map_err(|e| e.to_string())?;
    let uid: Uuid = id.parse().map_err(|e: uuid::Error| e.to_string())?;
    let mut p = PromptRepo.get(&conn, uid)?.ok_or("not found")?;
    if let Some(v) = name {
        p.name = v;
    }
    if let Some(v) = category {
        p.category = v;
    }
    if let Some(v) = body {
        p.body = v;
    }
    if let Some(v) = variables {
        p.variables = v;
    }
    if let Some(v) = favorite {
        p.favorite = v;
    }
    if let Some(v) = version {
        p.version = v;
    }
    p.updated_at = chrono::Utc::now();
    PromptRepo.update(&conn, &p).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn delete_prompt(state: State<AppState>, id: String) -> Result<(), String> {
    let conn = state.db.conn.lock().map_err(|e| e.to_string())?;
    PromptRepo
        .delete(&conn, id.parse().map_err(|e: uuid::Error| e.to_string())?)
        .map_err(|e| e.to_string())
}
