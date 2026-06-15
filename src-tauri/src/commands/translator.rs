// Translator commands — placeholder, real translation not implemented in MVP
use crate::app_state::AppState;
use tauri::State;

#[tauri::command]
pub fn list_translation_jobs(_state: State<AppState>) -> Result<Vec<serde_json::Value>, String> {
    Ok(vec![])
}
