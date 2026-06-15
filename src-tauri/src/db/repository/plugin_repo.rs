use rusqlite::{params, Connection};
use uuid::Uuid;

use super::base::{from_json_or_default, to_json};
use crate::domain::plugin::{PluginManifest, PluginPermission, PluginPermissionDecl};
use crate::domain::{AppError, AppResult};

fn ts(row: &rusqlite::Row, idx: usize) -> chrono::DateTime<chrono::Utc> {
    row.get::<_, String>(idx)
        .ok()
        .and_then(|s| chrono::DateTime::parse_from_rfc3339(&s).ok())
        .map(|dt| dt.into())
        .unwrap_or_else(chrono::Utc::now)
}

pub struct PluginRepo;

impl PluginRepo {
    pub fn list_manifests(&self, conn: &Connection) -> AppResult<Vec<PluginManifest>> {
        let mut stmt = conn
            .prepare("SELECT id, name, version, description, permissions, entry, settings_schema, builtin, enabled, created_at, updated_at FROM plugin_manifests ORDER BY name")
            .map_err(|e| AppError::Database(e.to_string()))?;
        let rows = stmt
            .query_map([], |row| {
                Ok(PluginManifest {
                    id: row.get::<_, String>(0)?.parse().unwrap_or_default(),
                    name: row.get(1)?,
                    version: row.get(2)?,
                    description: row.get(3)?,
                    permissions: from_json_or_default(&row.get::<_, String>(4)?),
                    entry: row.get(5)?,
                    settings_schema: from_json_or_default(&row.get::<_, String>(6)?),
                    builtin: row.get::<_, i32>(7)? != 0,
                    enabled: row.get::<_, i32>(8)? != 0,
                    created_at: ts(row, 9),
                    updated_at: ts(row, 10),
                })
            })
            .map_err(|e| AppError::Database(e.to_string()))?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(|e| AppError::Database(e.to_string()))
    }

    pub fn get_manifest(&self, conn: &Connection, id: Uuid) -> AppResult<Option<PluginManifest>> {
        let mut stmt = conn
            .prepare("SELECT id, name, version, description, permissions, entry, settings_schema, builtin, enabled, created_at, updated_at FROM plugin_manifests WHERE id = ?1")
            .map_err(|e| AppError::Database(e.to_string()))?;
        let mut rows = stmt
            .query_map(params![id.to_string()], |row| {
                Ok(PluginManifest {
                    id: row.get::<_, String>(0)?.parse().unwrap_or_default(),
                    name: row.get(1)?,
                    version: row.get(2)?,
                    description: row.get(3)?,
                    permissions: from_json_or_default(&row.get::<_, String>(4)?),
                    entry: row.get(5)?,
                    settings_schema: from_json_or_default(&row.get::<_, String>(6)?),
                    builtin: row.get::<_, i32>(7)? != 0,
                    enabled: row.get::<_, i32>(8)? != 0,
                    created_at: ts(row, 9),
                    updated_at: ts(row, 10),
                })
            })
            .map_err(|e| AppError::Database(e.to_string()))?;
        rows.next()
            .transpose()
            .map_err(|e| AppError::Database(e.to_string()))
    }

    pub fn insert_manifest(
        &self,
        conn: &Connection,
        m: &PluginManifest,
    ) -> AppResult<PluginManifest> {
        let now = chrono::Utc::now().to_rfc3339();
        let perms = to_json(&m.permissions)?;
        let schema = to_json(&m.settings_schema)?;
        conn.execute(
            "INSERT INTO plugin_manifests (id,name,version,description,permissions,entry,settings_schema,builtin,enabled,created_at,updated_at) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11)",
            params![m.id.to_string(), m.name, m.version, m.description, perms, m.entry, schema, m.builtin as i32, m.enabled as i32, now, now],
        ).map_err(|e| AppError::Database(e.to_string()))?;
        Ok(PluginManifest {
            created_at: chrono::Utc::now(),
            updated_at: chrono::Utc::now(),
            ..m.clone()
        })
    }

    pub fn delete_manifest(&self, conn: &Connection, id: Uuid) -> AppResult<()> {
        conn.execute(
            "DELETE FROM plugin_manifests WHERE id = ?1",
            params![id.to_string()],
        )
        .map_err(|e| AppError::Database(e.to_string()))?;
        Ok(())
    }

    pub fn list_permissions(
        &self,
        conn: &Connection,
        plugin_id: Uuid,
    ) -> AppResult<Vec<PluginPermission>> {
        let mut stmt = conn
            .prepare("SELECT id, plugin_id, capability, granted, created_at, updated_at FROM plugin_permissions WHERE plugin_id = ?1")
            .map_err(|e| AppError::Database(e.to_string()))?;
        let rows = stmt
            .query_map(params![plugin_id.to_string()], |row| {
                let cap: String = row.get(2)?;
                Ok(PluginPermission {
                    id: row.get::<_, String>(0)?.parse().unwrap_or_default(),
                    plugin_id: row.get::<_, String>(1)?.parse().unwrap_or_default(),
                    capability: serde_json::from_value(serde_json::json!(cap))
                        .unwrap_or(PluginPermissionDecl::FileRead),
                    granted: row.get::<_, i32>(3)? != 0,
                    created_at: ts(row, 4),
                    updated_at: ts(row, 5),
                })
            })
            .map_err(|e| AppError::Database(e.to_string()))?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(|e| AppError::Database(e.to_string()))
    }
}
