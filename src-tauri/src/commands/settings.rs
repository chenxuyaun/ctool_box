use crate::app_state::AppState;
use crate::db::repository::SettingRepo;
use crate::domain::app_setting::AppSetting;
use tauri::State;

#[tauri::command]
pub fn get_setting(state: State<AppState>, key: String) -> Result<Option<AppSetting>, String> {
    let conn = state.db.conn.lock().map_err(|e| e.to_string())?;
    SettingRepo.get(&conn, &key).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn set_setting(
    state: State<AppState>,
    key: String,
    value: serde_json::Value,
) -> Result<(), String> {
    let conn = state.db.conn.lock().map_err(|e| e.to_string())?;
    let s = AppSetting {
        key,
        value,
        updated_at: chrono::Utc::now(),
    };
    SettingRepo.set(&conn, &s).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn list_settings(state: State<AppState>) -> Result<Vec<AppSetting>, String> {
    let conn = state.db.conn.lock().map_err(|e| e.to_string())?;
    SettingRepo.list(&conn).map_err(|e| e.to_string())
}
