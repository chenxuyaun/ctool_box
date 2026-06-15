// Repository for model_providers, model_configs, and secret_refs
use rusqlite::{params, Connection};
use uuid::Uuid;

use crate::domain::model_provider::{ModelConfig, ModelProvider, ProviderKind};
use crate::domain::secret_ref::{SecretRef, SecretStore};
use crate::domain::{AppError, AppResult};

pub struct ModelRepo;

impl ModelRepo {
    // ─── Providers ───

    pub fn list_providers(&self, conn: &Connection) -> AppResult<Vec<ModelProvider>> {
        let mut stmt = conn
            .prepare("SELECT id, name, kind, base_url, enabled, created_at, updated_at FROM model_providers ORDER BY name")
            .map_err(|e| AppError::Database(e.to_string()))?;

        let rows = stmt
            .query_map([], |row| {
                let kind_str: String = row.get(2)?;
                Ok(ModelProvider {
                    id: row.get::<_, String>(0)?.parse().unwrap_or_default(),
                    name: row.get(1)?,
                    kind: serde_json::from_value(serde_json::json!(kind_str))
                        .unwrap_or(ProviderKind::Custom),
                    base_url: row.get(3)?,
                    enabled: row.get::<_, i32>(4)? != 0,
                    created_at: chrono::DateTime::parse_from_rfc3339(&row.get::<_, String>(5)?)
                        .unwrap_or_default()
                        .into(),
                    updated_at: chrono::DateTime::parse_from_rfc3339(&row.get::<_, String>(6)?)
                        .unwrap_or_default()
                        .into(),
                })
            })
            .map_err(|e| AppError::Database(e.to_string()))?;

        rows.collect::<Result<Vec<_>, _>>()
            .map_err(|e| AppError::Database(e.to_string()))
    }

    pub fn get_provider(&self, conn: &Connection, id: Uuid) -> AppResult<Option<ModelProvider>> {
        let mut stmt = conn
            .prepare("SELECT id, name, kind, base_url, enabled, created_at, updated_at FROM model_providers WHERE id = ?1")
            .map_err(|e| AppError::Database(e.to_string()))?;

        let mut rows = stmt
            .query_map(params![id.to_string()], |row| {
                let kind_str: String = row.get(2)?;
                Ok(ModelProvider {
                    id: row.get::<_, String>(0)?.parse().unwrap_or_default(),
                    name: row.get(1)?,
                    kind: serde_json::from_value(serde_json::json!(kind_str))
                        .unwrap_or(ProviderKind::Custom),
                    base_url: row.get(3)?,
                    enabled: row.get::<_, i32>(4)? != 0,
                    created_at: chrono::DateTime::parse_from_rfc3339(&row.get::<_, String>(5)?)
                        .unwrap_or_default()
                        .into(),
                    updated_at: chrono::DateTime::parse_from_rfc3339(&row.get::<_, String>(6)?)
                        .unwrap_or_default()
                        .into(),
                })
            })
            .map_err(|e| AppError::Database(e.to_string()))?;

        rows.next()
            .transpose()
            .map_err(|e| AppError::Database(e.to_string()))
    }

    pub fn insert_provider(
        &self,
        conn: &Connection,
        p: &ModelProvider,
    ) -> AppResult<ModelProvider> {
        let now = chrono::Utc::now().to_rfc3339();
        conn.execute(
            "INSERT INTO model_providers (id, name, kind, base_url, enabled, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                p.id.to_string(),
                p.name,
                kind_to_str(&p.kind),
                p.base_url,
                p.enabled as i32,
                now,
                now,
            ],
        )
        .map_err(|e| AppError::Database(e.to_string()))?;
        Ok(ModelProvider {
            created_at: chrono::Utc::now(),
            updated_at: chrono::Utc::now(),
            ..p.clone()
        })
    }

    pub fn update_provider(
        &self,
        conn: &Connection,
        p: &ModelProvider,
    ) -> AppResult<ModelProvider> {
        let now = chrono::Utc::now().to_rfc3339();
        let affected = conn
            .execute(
                "UPDATE model_providers SET name=?2, kind=?3, base_url=?4, enabled=?5, updated_at=?6 WHERE id=?1",
                params![p.id.to_string(), p.name, kind_to_str(&p.kind), p.base_url, p.enabled as i32, now],
            )
            .map_err(|e| AppError::Database(e.to_string()))?;
        if affected == 0 {
            return Err(AppError::NotFound(format!("provider {}", p.id)));
        }
        Ok(ModelProvider {
            updated_at: chrono::Utc::now(),
            ..p.clone()
        })
    }

    pub fn delete_provider(&self, conn: &Connection, id: Uuid) -> AppResult<()> {
        conn.execute(
            "DELETE FROM model_providers WHERE id = ?1",
            params![id.to_string()],
        )
        .map_err(|e| AppError::Database(e.to_string()))?;
        Ok(())
    }

    // ─── Model Configs ───

    pub fn list_configs(
        &self,
        conn: &Connection,
        provider_id: Option<Uuid>,
    ) -> AppResult<Vec<ModelConfig>> {
        let sql = if provider_id.is_some() {
            "SELECT id, provider_id, name, model_id, api_key_ref_id, context_length, default_temperature, price_note, enabled, created_at, updated_at FROM model_configs WHERE provider_id = ?1 ORDER BY name"
        } else {
            "SELECT id, provider_id, name, model_id, api_key_ref_id, context_length, default_temperature, price_note, enabled, created_at, updated_at FROM model_configs ORDER BY name"
        };
        let mut stmt = conn
            .prepare(sql)
            .map_err(|e| AppError::Database(e.to_string()))?;

        let rows = if let Some(pid) = provider_id {
            stmt.query_map(params![pid.to_string()], row_to_config)
        } else {
            stmt.query_map([], row_to_config)
        }
        .map_err(|e| AppError::Database(e.to_string()))?;

        rows.collect::<Result<Vec<_>, _>>()
            .map_err(|e| AppError::Database(e.to_string()))
    }

    pub fn get_config(&self, conn: &Connection, id: Uuid) -> AppResult<Option<ModelConfig>> {
        let mut stmt = conn
            .prepare("SELECT id, provider_id, name, model_id, api_key_ref_id, context_length, default_temperature, price_note, enabled, created_at, updated_at FROM model_configs WHERE id = ?1")
            .map_err(|e| AppError::Database(e.to_string()))?;
        let mut rows = stmt
            .query_map(params![id.to_string()], row_to_config)
            .map_err(|e| AppError::Database(e.to_string()))?;
        rows.next()
            .transpose()
            .map_err(|e| AppError::Database(e.to_string()))
    }

    pub fn insert_config(&self, conn: &Connection, c: &ModelConfig) -> AppResult<ModelConfig> {
        let now = chrono::Utc::now().to_rfc3339();
        conn.execute(
            "INSERT INTO model_configs (id, provider_id, name, model_id, api_key_ref_id, context_length, default_temperature, price_note, enabled, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
            params![
                c.id.to_string(),
                c.provider_id.to_string(),
                c.name,
                c.model_id,
                c.api_key_ref_id.map(|u| u.to_string()),
                c.context_length,
                c.default_temperature,
                c.price_note,
                c.enabled as i32,
                now,
                now,
            ],
        ).map_err(|e| AppError::Database(e.to_string()))?;
        Ok(ModelConfig {
            created_at: chrono::Utc::now(),
            updated_at: chrono::Utc::now(),
            ..c.clone()
        })
    }

    pub fn update_config(&self, conn: &Connection, c: &ModelConfig) -> AppResult<ModelConfig> {
        let now = chrono::Utc::now().to_rfc3339();
        let affected = conn.execute(
            "UPDATE model_configs SET name=?2, api_key_ref_id=?3, context_length=?4, default_temperature=?5, price_note=?6, enabled=?7, updated_at=?8 WHERE id=?1",
            params![
                c.id.to_string(),
                c.name,
                c.api_key_ref_id.map(|u| u.to_string()),
                c.context_length,
                c.default_temperature,
                c.price_note,
                c.enabled as i32,
                now,
            ],
        ).map_err(|e| AppError::Database(e.to_string()))?;
        if affected == 0 {
            return Err(AppError::NotFound(format!("config {}", c.id)));
        }
        Ok(ModelConfig {
            updated_at: chrono::Utc::now(),
            ..c.clone()
        })
    }

    pub fn delete_config(&self, conn: &Connection, id: Uuid) -> AppResult<()> {
        conn.execute(
            "DELETE FROM model_configs WHERE id = ?1",
            params![id.to_string()],
        )
        .map_err(|e| AppError::Database(e.to_string()))?;
        Ok(())
    }

    // ─── Secret Refs ───

    pub fn list_secret_refs(&self, conn: &Connection) -> AppResult<Vec<SecretRef>> {
        let mut stmt = conn
            .prepare("SELECT id, alias, store, key_name, created_at, updated_at FROM secret_refs ORDER BY alias")
            .map_err(|e| AppError::Database(e.to_string()))?;
        let rows = stmt
            .query_map([], row_to_secret_ref)
            .map_err(|e| AppError::Database(e.to_string()))?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(|e| AppError::Database(e.to_string()))
    }

    pub fn get_secret_ref_by_alias(
        &self,
        conn: &Connection,
        alias: &str,
    ) -> AppResult<Option<SecretRef>> {
        let mut stmt = conn
            .prepare("SELECT id, alias, store, key_name, created_at, updated_at FROM secret_refs WHERE alias = ?1")
            .map_err(|e| AppError::Database(e.to_string()))?;
        let mut rows = stmt
            .query_map(params![alias], row_to_secret_ref)
            .map_err(|e| AppError::Database(e.to_string()))?;
        rows.next()
            .transpose()
            .map_err(|e| AppError::Database(e.to_string()))
    }

    pub fn insert_secret_ref(&self, conn: &Connection, s: &SecretRef) -> AppResult<SecretRef> {
        let now = chrono::Utc::now().to_rfc3339();
        conn.execute(
            "INSERT INTO secret_refs (id, alias, store, key_name, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                s.id.to_string(),
                s.alias,
                store_to_str(&s.store),
                s.key_name,
                now,
                now,
            ],
        )
        .map_err(|e| AppError::Database(e.to_string()))?;
        Ok(SecretRef {
            created_at: chrono::Utc::now(),
            updated_at: chrono::Utc::now(),
            ..s.clone()
        })
    }

    pub fn delete_secret_ref(&self, conn: &Connection, id: Uuid) -> AppResult<()> {
        conn.execute(
            "DELETE FROM secret_refs WHERE id = ?1",
            params![id.to_string()],
        )
        .map_err(|e| AppError::Database(e.to_string()))?;
        Ok(())
    }
}

// ─── Row mappers (contain serde_json details) ───

fn row_to_config(row: &rusqlite::Row) -> rusqlite::Result<ModelConfig> {
    Ok(ModelConfig {
        id: row.get::<_, String>(0)?.parse().unwrap_or_default(),
        provider_id: row.get::<_, String>(1)?.parse().unwrap_or_default(),
        name: row.get(2)?,
        model_id: row.get(3)?,
        api_key_ref_id: row
            .get::<_, Option<String>>(4)?
            .and_then(|s| s.parse().ok()),
        context_length: row.get(5)?,
        default_temperature: row.get(6)?,
        price_note: row.get(7)?,
        enabled: row.get::<_, i32>(8)? != 0,
        created_at: chrono::DateTime::parse_from_rfc3339(&row.get::<_, String>(9)?)
            .unwrap_or_default()
            .into(),
        updated_at: chrono::DateTime::parse_from_rfc3339(&row.get::<_, String>(10)?)
            .unwrap_or_default()
            .into(),
    })
}

fn row_to_secret_ref(row: &rusqlite::Row) -> rusqlite::Result<SecretRef> {
    let store_str: String = row.get(2)?;
    Ok(SecretRef {
        id: row.get::<_, String>(0)?.parse().unwrap_or_default(),
        alias: row.get(1)?,
        store: str_to_store(&store_str),
        key_name: row.get(3)?,
        created_at: chrono::DateTime::parse_from_rfc3339(&row.get::<_, String>(4)?)
            .unwrap_or_default()
            .into(),
        updated_at: chrono::DateTime::parse_from_rfc3339(&row.get::<_, String>(5)?)
            .unwrap_or_default()
            .into(),
    })
}

// ─── Enum ↔ text converters ───

fn kind_to_str(k: &ProviderKind) -> &str {
    match k {
        ProviderKind::OpenAI => "openai",
        ProviderKind::Claude => "claude",
        ProviderKind::Gemini => "gemini",
        ProviderKind::Ollama => "ollama",
        ProviderKind::OpenRouter => "openrouter",
        ProviderKind::Custom => "custom",
    }
}

fn store_to_str(s: &SecretStore) -> &str {
    match s {
        SecretStore::OsKeychain => "os_keychain",
        SecretStore::Env => "env",
        SecretStore::File => "file",
    }
}

fn str_to_store(s: &str) -> SecretStore {
    match s {
        "env" => SecretStore::Env,
        "file" => SecretStore::File,
        _ => SecretStore::OsKeychain,
    }
}
