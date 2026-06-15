// File tool commands — placeholder, real file operations not implemented in MVP
use crate::app_state::AppState;
use tauri::State;

#[tauri::command]
pub fn list_file_jobs(_state: State<AppState>) -> Result<Vec<serde_json::Value>, String> {
    // Placeholder: file_jobs table not created in MVP
    Ok(vec![])
}
