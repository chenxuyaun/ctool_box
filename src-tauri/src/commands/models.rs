use crate::app_state::AppState;
use crate::db::repository::ModelRepo;
use crate::domain::model_provider::{ModelConfig, ModelProvider};
use tauri::State;
use uuid::Uuid;

#[tauri::command]
pub fn list_providers(state: State<AppState>) -> Result<Vec<ModelProvider>, String> {
    let conn = state.db.conn.lock().map_err(|e| e.to_string())?;
    ModelRepo.list_providers(&conn).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn create_provider(
    state: State<AppState>,
    name: String,
    kind: String,
    base_url: String,
    enabled: bool,
) -> Result<ModelProvider, String> {
    let conn = state.db.conn.lock().map_err(|e| e.to_string())?;
    let now = chrono::Utc::now();
    let p = ModelProvider {
        id: Uuid::new_v4(),
        name,
        kind: serde_json::from_value(serde_json::json!(kind))
            .unwrap_or(crate::domain::model_provider::ProviderKind::Custom),
        base_url,
        enabled,
        created_at: now,
        updated_at: now,
    };
    ModelRepo
        .insert_provider(&conn, &p)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn update_provider(
    state: State<AppState>,
    id: String,
    name: Option<String>,
    base_url: Option<String>,
    enabled: Option<bool>,
) -> Result<ModelProvider, String> {
    let conn = state.db.conn.lock().map_err(|e| e.to_string())?;
    let uid: Uuid = id.parse().map_err(|e: uuid::Error| e.to_string())?;
    let mut p = ModelRepo.get_provider(&conn, uid)?.ok_or("not found")?;
    if let Some(n) = name {
        p.name = n;
    }
    if let Some(u) = base_url {
        p.base_url = u;
    }
    if let Some(e) = enabled {
        p.enabled = e;
    }
    p.updated_at = chrono::Utc::now();
    ModelRepo
        .update_provider(&conn, &p)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn delete_provider(state: State<AppState>, id: String) -> Result<(), String> {
    let conn = state.db.conn.lock().map_err(|e| e.to_string())?;
    ModelRepo
        .delete_provider(&conn, id.parse().map_err(|e: uuid::Error| e.to_string())?)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn list_configs(
    state: State<AppState>,
    provider_id: Option<String>,
) -> Result<Vec<ModelConfig>, String> {
    let conn = state.db.conn.lock().map_err(|e| e.to_string())?;
    let pid = provider_id.and_then(|s| s.parse().ok());
    ModelRepo
        .list_configs(&conn, pid)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn create_config(
    state: State<AppState>,
    provider_id: String,
    name: String,
    model_id: String,
    api_key_ref_id: Option<String>,
    context_length: i64,
    default_temperature: f64,
    price_note: String,
    enabled: bool,
) -> Result<ModelConfig, String> {
    let conn = state.db.conn.lock().map_err(|e| e.to_string())?;
    let now = chrono::Utc::now();
    let c = ModelConfig {
        id: Uuid::new_v4(),
        provider_id: provider_id
            .parse()
            .map_err(|e: uuid::Error| e.to_string())?,
        name,
        model_id,
        api_key_ref_id: api_key_ref_id.and_then(|s| s.parse().ok()),
        context_length,
        default_temperature,
        price_note,
        enabled,
        created_at: now,
        updated_at: now,
    };
    ModelRepo
        .insert_config(&conn, &c)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn update_config(
    state: State<AppState>,
    id: String,
    name: Option<String>,
    api_key_ref_id: Option<Option<String>>,
    context_length: Option<i64>,
    default_temperature: Option<f64>,
    price_note: Option<String>,
    enabled: Option<bool>,
) -> Result<ModelConfig, String> {
    let conn = state.db.conn.lock().map_err(|e| e.to_string())?;
    let uid: Uuid = id.parse().map_err(|e: uuid::Error| e.to_string())?;
    let mut c = ModelRepo.get_config(&conn, uid)?.ok_or("not found")?;
    if let Some(n) = name {
        c.name = n;
    }
    if let Some(v) = api_key_ref_id {
        c.api_key_ref_id = v.and_then(|s| s.parse().ok());
    }
    if let Some(v) = context_length {
        c.context_length = v;
    }
    if let Some(v) = default_temperature {
        c.default_temperature = v;
    }
    if let Some(v) = price_note {
        c.price_note = v;
    }
    if let Some(v) = enabled {
        c.enabled = v;
    }
    c.updated_at = chrono::Utc::now();
    ModelRepo
        .update_config(&conn, &c)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn delete_config(state: State<AppState>, id: String) -> Result<(), String> {
    let conn = state.db.conn.lock().map_err(|e| e.to_string())?;
    ModelRepo
        .delete_config(&conn, id.parse().map_err(|e: uuid::Error| e.to_string())?)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn list_secret_refs(
    state: State<AppState>,
) -> Result<Vec<crate::domain::secret_ref::SecretRef>, String> {
    let conn = state.db.conn.lock().map_err(|e| e.to_string())?;
    ModelRepo.list_secret_refs(&conn).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn create_secret_ref(
    state: State<AppState>,
    alias: String,
    store: String,
    key_name: String,
) -> Result<crate::domain::secret_ref::SecretRef, String> {
    let conn = state.db.conn.lock().map_err(|e| e.to_string())?;
    let s = crate::domain::secret_ref::SecretRef {
        id: Uuid::new_v4(),
        alias,
        store: if store == "env" {
            crate::domain::secret_ref::SecretStore::Env
        } else if store == "file" {
            crate::domain::secret_ref::SecretStore::File
        } else {
            crate::domain::secret_ref::SecretStore::OsKeychain
        },
        key_name,
        created_at: chrono::Utc::now(),
        updated_at: chrono::Utc::now(),
    };
    ModelRepo
        .insert_secret_ref(&conn, &s)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn delete_secret_ref(state: State<AppState>, id: String) -> Result<(), String> {
    let conn = state.db.conn.lock().map_err(|e| e.to_string())?;
    ModelRepo
        .delete_secret_ref(&conn, id.parse().map_err(|e: uuid::Error| e.to_string())?)
        .map_err(|e| e.to_string())
}
