use crate::app_state::AppState;
use crate::db::repository::PluginRepo;
use crate::domain::plugin::{PluginManifest, PluginPermissionDecl};
use tauri::State;
use uuid::Uuid;

#[tauri::command]
pub fn list_plugins(state: State<AppState>) -> Result<Vec<PluginManifest>, String> {
    let conn = state.db.conn.lock().map_err(|e| e.to_string())?;
    let manifests = PluginRepo
        .list_manifests(&conn)
        .map_err(|e| e.to_string())?;
    // If no plugins exist, seed one built-in example
    if manifests.is_empty() {
        drop(conn);
        Ok(vec![seed_builtin_plugin(&state.db)?])
    } else {
        Ok(manifests)
    }
}

#[tauri::command]
pub fn get_plugin_manifest(state: State<AppState>, id: String) -> Result<PluginManifest, String> {
    let conn = state.db.conn.lock().map_err(|e| e.to_string())?;
    PluginRepo
        .get_manifest(&conn, id.parse().map_err(|e: uuid::Error| e.to_string())?)
        .map_err(|e| e.to_string())?
        .ok_or_else(|| "plugin not found".into())
}

fn seed_builtin_plugin(db: &crate::db::DbPool) -> Result<PluginManifest, String> {
    let conn = db.conn.lock().map_err(|e| e.to_string())?;
    let now = chrono::Utc::now();
    let p = PluginManifest {
        id: Uuid::new_v4(),
        name: "Built-in: File Reader".into(),
        version: "1.0.0".into(),
        description: "Reads common file formats within the workspace directory".into(),
        permissions: vec![PluginPermissionDecl::FileRead],
        entry: "".into(),
        settings_schema: serde_json::json!({"maxFileSizeMb": {"type": "number", "default": 50}}),
        builtin: true,
        enabled: true,
        created_at: now,
        updated_at: now,
    };
    PluginRepo
        .insert_manifest(&conn, &p)
        .map_err(|e| e.to_string())?;
    Ok(p)
}
