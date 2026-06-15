use rusqlite::{params, Connection};
use uuid::Uuid;

use super::base::{from_json_or_default, to_json};
use crate::domain::prompt_template::PromptTemplate;
use crate::domain::{AppError, AppResult};

pub struct PromptRepo;

fn row_to_prompt(row: &rusqlite::Row) -> rusqlite::Result<PromptTemplate> {
    let vars_str: String = row.get(5)?;
    Ok(PromptTemplate {
        id: row.get::<_, String>(0)?.parse().unwrap_or_default(),
        name: row.get(1)?,
        category: row.get(2)?,
        body: row.get(3)?,
        favorite: row.get::<_, i32>(4)? != 0,
        variables: from_json_or_default(&vars_str),
        version: row.get(6)?,
        bound_skill_id: row
            .get::<_, Option<String>>(7)?
            .and_then(|s| s.parse().ok()),
        bound_agent_id: row
            .get::<_, Option<String>>(8)?
            .and_then(|s| s.parse().ok()),
        created_at: ts(row, 9),
        updated_at: ts(row, 10),
    })
}

fn ts(row: &rusqlite::Row, idx: usize) -> chrono::DateTime<chrono::Utc> {
    row.get::<_, String>(idx)
        .ok()
        .and_then(|s| chrono::DateTime::parse_from_rfc3339(&s).ok())
        .map(|dt| dt.into())
        .unwrap_or_else(chrono::Utc::now)
}

impl PromptRepo {
    pub fn list(
        &self,
        conn: &Connection,
        category: Option<&str>,
    ) -> AppResult<Vec<PromptTemplate>> {
        let (sql, p): (&str, Option<&str>) = if let Some(c) = category {
            ("SELECT id, name, category, body, favorite, variables, version, bound_skill_id, bound_agent_id, created_at, updated_at FROM prompt_templates WHERE category = ?1 ORDER BY name", Some(c))
        } else {
            ("SELECT id, name, category, body, favorite, variables, version, bound_skill_id, bound_agent_id, created_at, updated_at FROM prompt_templates ORDER BY name", None)
        };
        let mut stmt = conn
            .prepare(sql)
            .map_err(|e| AppError::Database(e.to_string()))?;
        let rows = if p.is_some() {
            stmt.query_map(params![p.unwrap()], row_to_prompt)
        } else {
            stmt.query_map([], row_to_prompt)
        }
        .map_err(|e| AppError::Database(e.to_string()))?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(|e| AppError::Database(e.to_string()))
    }

    pub fn get(&self, conn: &Connection, id: Uuid) -> AppResult<Option<PromptTemplate>> {
        let mut stmt = conn
            .prepare("SELECT id, name, category, body, favorite, variables, version, bound_skill_id, bound_agent_id, created_at, updated_at FROM prompt_templates WHERE id = ?1")
            .map_err(|e| AppError::Database(e.to_string()))?;
        let mut rows = stmt
            .query_map(params![id.to_string()], row_to_prompt)
            .map_err(|e| AppError::Database(e.to_string()))?;
        rows.next()
            .transpose()
            .map_err(|e| AppError::Database(e.to_string()))
    }

    pub fn insert(&self, conn: &Connection, p: &PromptTemplate) -> AppResult<PromptTemplate> {
        let now = chrono::Utc::now().to_rfc3339();
        let vars = to_json(&p.variables)?;
        conn.execute(
            "INSERT INTO prompt_templates (id, name, category, body, favorite, variables, version, bound_skill_id, bound_agent_id, created_at, updated_at) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11)",
            params![
                p.id.to_string(), p.name, p.category, p.body, p.favorite as i32, vars, p.version,
                p.bound_skill_id.map(|u| u.to_string()),
                p.bound_agent_id.map(|u| u.to_string()),
                now, now,
            ],
        ).map_err(|e| AppError::Database(e.to_string()))?;
        Ok(PromptTemplate {
            created_at: chrono::Utc::now(),
            updated_at: chrono::Utc::now(),
            ..p.clone()
        })
    }

    pub fn update(&self, conn: &Connection, p: &PromptTemplate) -> AppResult<PromptTemplate> {
        let now = chrono::Utc::now().to_rfc3339();
        let vars = to_json(&p.variables)?;
        let affected = conn.execute(
            "UPDATE prompt_templates SET name=?2, category=?3, body=?4, favorite=?5, variables=?6, version=?7, bound_skill_id=?8, bound_agent_id=?9, updated_at=?10 WHERE id=?1",
            params![
                p.id.to_string(), p.name, p.category, p.body, p.favorite as i32, vars, p.version,
                p.bound_skill_id.map(|u| u.to_string()),
                p.bound_agent_id.map(|u| u.to_string()),
                now,
            ],
        ).map_err(|e| AppError::Database(e.to_string()))?;
        if affected == 0 {
            return Err(AppError::NotFound(format!("prompt {}", p.id)));
        }
        Ok(PromptTemplate {
            updated_at: chrono::Utc::now(),
            ..p.clone()
        })
    }

    pub fn delete(&self, conn: &Connection, id: Uuid) -> AppResult<()> {
        conn.execute(
            "DELETE FROM prompt_templates WHERE id = ?1",
            params![id.to_string()],
        )
        .map_err(|e| AppError::Database(e.to_string()))?;
        Ok(())
    }
}
