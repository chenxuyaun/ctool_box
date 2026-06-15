// AI Toolbox — application state shared across commands
use crate::db::DbPool;
use std::sync::Arc;

/// Shared application state, passed to all Tauri commands via tauri::State
pub struct AppState {
    pub db: Arc<DbPool>,
}
