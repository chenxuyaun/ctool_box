use rusqlite::{params, Connection};

use super::base::from_json_or_default;
use crate::domain::app_setting::AppSetting;
use crate::domain::{AppError, AppResult};

pub struct SettingRepo;

impl SettingRepo {
    pub fn get(&self, conn: &Connection, key: &str) -> AppResult<Option<AppSetting>> {
        let mut stmt = conn
            .prepare("SELECT key, value, updated_at FROM app_settings WHERE key = ?1")
            .map_err(|e| AppError::Database(e.to_string()))?;
        let mut rows = stmt
            .query_map(params![key], |row| {
                Ok(AppSetting {
                    key: row.get(0)?,
                    value: from_json_or_default(&row.get::<_, String>(1)?),
                    updated_at: chrono::DateTime::parse_from_rfc3339(&row.get::<_, String>(2)?)
                        .unwrap_or_default()
                        .into(),
                })
            })
            .map_err(|e| AppError::Database(e.to_string()))?;
        rows.next()
            .transpose()
            .map_err(|e| AppError::Database(e.to_string()))
    }

    pub fn set(&self, conn: &Connection, setting: &AppSetting) -> AppResult<()> {
        let now = chrono::Utc::now().to_rfc3339();
        let val = super::base::to_json(&setting.value)?;
        conn.execute(
            "INSERT INTO app_settings (key, value, updated_at) VALUES (?1, ?2, ?3)
             ON CONFLICT(key) DO UPDATE SET value = excluded.value, updated_at = excluded.updated_at",
            params![setting.key, val, now],
        ).map_err(|e| AppError::Database(e.to_string()))?;
        Ok(())
    }

    pub fn list(&self, conn: &Connection) -> AppResult<Vec<AppSetting>> {
        let mut stmt = conn
            .prepare("SELECT key, value, updated_at FROM app_settings ORDER BY key")
            .map_err(|e| AppError::Database(e.to_string()))?;
        let rows = stmt
            .query_map([], |row| {
                Ok(AppSetting {
                    key: row.get(0)?,
                    value: from_json_or_default(&row.get::<_, String>(1)?),
                    updated_at: chrono::DateTime::parse_from_rfc3339(&row.get::<_, String>(2)?)
                        .unwrap_or_default()
                        .into(),
                })
            })
            .map_err(|e| AppError::Database(e.to_string()))?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(|e| AppError::Database(e.to_string()))
    }
}
