use rusqlite::{params, Connection};
use uuid::Uuid;

use super::base::{from_json_or_default, to_json};
use crate::domain::skill::{Skill, SkillStep, SkillStepKind, SkillTestCase};
use crate::domain::{AppError, AppResult};

pub struct SkillRepo;

fn ts(row: &rusqlite::Row, idx: usize) -> chrono::DateTime<chrono::Utc> {
    row.get::<_, String>(idx)
        .ok()
        .and_then(|s| chrono::DateTime::parse_from_rfc3339(&s).ok())
        .map(|dt| dt.into())
        .unwrap_or_else(chrono::Utc::now)
}

impl SkillRepo {
    // ─── Skills ───
    pub fn list(&self, conn: &Connection) -> AppResult<Vec<Skill>> {
        let mut stmt = conn
            .prepare("SELECT id, name, description, trigger_scenario, input_schema, depends_tools, version, enabled, created_at, updated_at FROM skills ORDER BY name")
            .map_err(|e| AppError::Database(e.to_string()))?;
        let rows = stmt
            .query_map([], |row| {
                Ok(Skill {
                    id: row.get::<_, String>(0)?.parse().unwrap_or_default(),
                    name: row.get(1)?,
                    description: row.get(2)?,
                    trigger_scenario: row.get(3)?,
                    input_schema: from_json_or_default(&row.get::<_, String>(4)?),
                    depends_tools: from_json_or_default(&row.get::<_, String>(5)?),
                    version: row.get(6)?,
                    enabled: row.get::<_, i32>(7)? != 0,
                    created_at: ts(row, 8),
                    updated_at: ts(row, 9),
                    steps: None,
                    test_cases: None,
                })
            })
            .map_err(|e| AppError::Database(e.to_string()))?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(|e| AppError::Database(e.to_string()))
    }

    pub fn get(&self, conn: &Connection, id: Uuid) -> AppResult<Option<Skill>> {
        let mut stmt = conn.prepare(
            "SELECT id, name, description, trigger_scenario, input_schema, depends_tools, version, enabled, created_at, updated_at FROM skills WHERE id = ?1"
        ).map_err(|e| AppError::Database(e.to_string()))?;
        let mut rows = stmt
            .query_map(params![id.to_string()], |row| {
                Ok(Skill {
                    id: row.get::<_, String>(0)?.parse().unwrap_or_default(),
                    name: row.get(1)?,
                    description: row.get(2)?,
                    trigger_scenario: row.get(3)?,
                    input_schema: from_json_or_default(&row.get::<_, String>(4)?),
                    depends_tools: from_json_or_default(&row.get::<_, String>(5)?),
                    version: row.get(6)?,
                    enabled: row.get::<_, i32>(7)? != 0,
                    created_at: ts(row, 8),
                    updated_at: ts(row, 9),
                    steps: None,
                    test_cases: None,
                })
            })
            .map_err(|e| AppError::Database(e.to_string()))?;
        rows.next()
            .transpose()
            .map_err(|e| AppError::Database(e.to_string()))
    }

    pub fn insert(&self, conn: &Connection, s: &Skill) -> AppResult<Skill> {
        let now = chrono::Utc::now().to_rfc3339();
        let schema = to_json(&s.input_schema)?;
        let tools = to_json(&s.depends_tools)?;
        conn.execute(
            "INSERT INTO skills (id, name, description, trigger_scenario, input_schema, depends_tools, version, enabled, created_at, updated_at) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10)",
            params![s.id.to_string(), s.name, s.description, s.trigger_scenario, schema, tools, s.version, s.enabled as i32, now, now],
        ).map_err(|e| AppError::Database(e.to_string()))?;
        Ok(Skill {
            created_at: chrono::Utc::now(),
            updated_at: chrono::Utc::now(),
            ..s.clone()
        })
    }

    pub fn update(&self, conn: &Connection, s: &Skill) -> AppResult<Skill> {
        let now = chrono::Utc::now().to_rfc3339();
        let schema = to_json(&s.input_schema)?;
        let tools = to_json(&s.depends_tools)?;
        let aff = conn.execute(
            "UPDATE skills SET name=?2, description=?3, trigger_scenario=?4, input_schema=?5, depends_tools=?6, version=?7, enabled=?8, updated_at=?9 WHERE id=?1",
            params![s.id.to_string(), s.name, s.description, s.trigger_scenario, schema, tools, s.version, s.enabled as i32, now],
        ).map_err(|e| AppError::Database(e.to_string()))?;
        if aff == 0 {
            return Err(AppError::NotFound(format!("skill {}", s.id)));
        }
        Ok(Skill {
            updated_at: chrono::Utc::now(),
            ..s.clone()
        })
    }

    pub fn delete(&self, conn: &Connection, id: Uuid) -> AppResult<()> {
        conn.execute("DELETE FROM skills WHERE id = ?1", params![id.to_string()])
            .map_err(|e| AppError::Database(e.to_string()))?;
        Ok(())
    }

    // ─── Skill Steps ───
    pub fn list_steps(&self, conn: &Connection, skill_id: Uuid) -> AppResult<Vec<SkillStep>> {
        let mut stmt = conn
            .prepare("SELECT id, skill_id, order_index, kind, config, created_at, updated_at FROM skill_steps WHERE skill_id = ?1 ORDER BY order_index")
            .map_err(|e| AppError::Database(e.to_string()))?;
        let rows = stmt
            .query_map(params![skill_id.to_string()], |row| {
                let kind_str: String = row.get(3)?;
                Ok(SkillStep {
                    id: row.get::<_, String>(0)?.parse().unwrap_or_default(),
                    skill_id: row.get::<_, String>(1)?.parse().unwrap_or_default(),
                    order_index: row.get(2)?,
                    kind: serde_json::from_value(serde_json::json!(kind_str))
                        .unwrap_or(SkillStepKind::Output),
                    config: from_json_or_default(&row.get::<_, String>(4)?),
                    created_at: ts(row, 5),
                    updated_at: ts(row, 6),
                })
            })
            .map_err(|e| AppError::Database(e.to_string()))?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(|e| AppError::Database(e.to_string()))
    }

    pub fn insert_step(&self, conn: &Connection, step: &SkillStep) -> AppResult<SkillStep> {
        let now = chrono::Utc::now().to_rfc3339();
        let cfg = to_json(&step.config)?;
        conn.execute(
            "INSERT INTO skill_steps (id, skill_id, order_index, kind, config, created_at, updated_at) VALUES (?1,?2,?3,?4,?5,?6,?7)",
            params![step.id.to_string(), step.skill_id.to_string(), step.order_index, kind_to_str(&step.kind), cfg, now, now],
        ).map_err(|e| AppError::Database(e.to_string()))?;
        Ok(SkillStep {
            created_at: chrono::Utc::now(),
            updated_at: chrono::Utc::now(),
            ..step.clone()
        })
    }

    pub fn delete_step(&self, conn: &Connection, id: Uuid) -> AppResult<()> {
        conn.execute(
            "DELETE FROM skill_steps WHERE id = ?1",
            params![id.to_string()],
        )
        .map_err(|e| AppError::Database(e.to_string()))?;
        Ok(())
    }

    // ─── Skill Test Cases ───
    pub fn list_test_cases(
        &self,
        conn: &Connection,
        skill_id: Uuid,
    ) -> AppResult<Vec<SkillTestCase>> {
        let mut stmt = conn
            .prepare("SELECT id, skill_id, name, input, expected, created_at, updated_at FROM skill_test_cases WHERE skill_id = ?1 ORDER BY name")
            .map_err(|e| AppError::Database(e.to_string()))?;
        let rows = stmt
            .query_map(params![skill_id.to_string()], |row| {
                Ok(SkillTestCase {
                    id: row.get::<_, String>(0)?.parse().unwrap_or_default(),
                    skill_id: row.get::<_, String>(1)?.parse().unwrap_or_default(),
                    name: row.get(2)?,
                    input: from_json_or_default(&row.get::<_, String>(3)?),
                    expected: from_json_or_default(&row.get::<_, String>(4)?),
                    created_at: ts(row, 5),
                    updated_at: ts(row, 6),
                })
            })
            .map_err(|e| AppError::Database(e.to_string()))?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(|e| AppError::Database(e.to_string()))
    }

    pub fn insert_test_case(
        &self,
        conn: &Connection,
        tc: &SkillTestCase,
    ) -> AppResult<SkillTestCase> {
        let now = chrono::Utc::now().to_rfc3339();
        let inp = to_json(&tc.input)?;
        let exp = to_json(&tc.expected)?;
        conn.execute(
            "INSERT INTO skill_test_cases (id, skill_id, name, input, expected, created_at, updated_at) VALUES (?1,?2,?3,?4,?5,?6,?7)",
            params![tc.id.to_string(), tc.skill_id.to_string(), tc.name, inp, exp, now, now],
        ).map_err(|e| AppError::Database(e.to_string()))?;
        Ok(SkillTestCase {
            created_at: chrono::Utc::now(),
            updated_at: chrono::Utc::now(),
            ..tc.clone()
        })
    }

    pub fn delete_test_case(&self, conn: &Connection, id: Uuid) -> AppResult<()> {
        conn.execute(
            "DELETE FROM skill_test_cases WHERE id = ?1",
            params![id.to_string()],
        )
        .map_err(|e| AppError::Database(e.to_string()))?;
        Ok(())
    }
}

fn kind_to_str(k: &SkillStepKind) -> &str {
    match k {
        SkillStepKind::TextInput => "text_input",
        SkillStepKind::FileRead => "file_read",
        SkillStepKind::TextProcess => "text_process",
        SkillStepKind::ModelCall => "model_call",
        SkillStepKind::PromptTemplate => "prompt_template",
        SkillStepKind::Condition => "condition",
        SkillStepKind::Loop => "loop",
        SkillStepKind::Output => "output",
        SkillStepKind::SubSkillCall => "sub_skill_call",
    }
}
