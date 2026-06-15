use crate::app_state::AppState;
use crate::db::repository::SkillRepo;
use crate::domain::skill::{Skill, SkillStep, SkillStepKind, SkillTestCase};
use crate::engines::skill_engine::SkillEngine;
use tauri::State;
use uuid::Uuid;

#[tauri::command]
pub fn list_skills(state: State<AppState>) -> Result<Vec<Skill>, String> {
    let conn = state.db.conn.lock().map_err(|e| e.to_string())?;
    let mut skills = SkillRepo.list(&conn).map_err(|e| e.to_string())?;
    for skill in &mut skills {
        skill.steps = Some(
            SkillRepo
                .list_steps(&conn, skill.id)
                .map_err(|e| e.to_string())?,
        );
        skill.test_cases = Some(
            SkillRepo
                .list_test_cases(&conn, skill.id)
                .map_err(|e| e.to_string())?,
        );
    }
    Ok(skills)
}

#[tauri::command]
pub fn create_skill(
    state: State<AppState>,
    name: String,
    description: String,
    trigger_scenario: String,
    input_schema: serde_json::Value,
    depends_tools: Vec<String>,
    version: String,
) -> Result<Skill, String> {
    let conn = state.db.conn.lock().map_err(|e| e.to_string())?;
    let now = chrono::Utc::now();
    let s = Skill {
        id: Uuid::new_v4(),
        name,
        description,
        trigger_scenario,
        input_schema,
        depends_tools,
        version,
        enabled: true,
        created_at: now,
        updated_at: now,
        steps: None,
        test_cases: None,
    };
    SkillRepo.insert(&conn, &s).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn update_skill(
    state: State<AppState>,
    id: String,
    name: Option<String>,
    description: Option<String>,
    input_schema: Option<serde_json::Value>,
    depends_tools: Option<Vec<String>>,
    version: Option<String>,
    enabled: Option<bool>,
) -> Result<Skill, String> {
    let conn = state.db.conn.lock().map_err(|e| e.to_string())?;
    let uid: Uuid = id.parse().map_err(|e: uuid::Error| e.to_string())?;
    let mut s = SkillRepo.get(&conn, uid)?.ok_or("not found")?;
    if let Some(v) = name {
        s.name = v;
    }
    if let Some(v) = description {
        s.description = v;
    }
    if let Some(v) = input_schema {
        s.input_schema = v;
    }
    if let Some(v) = depends_tools {
        s.depends_tools = v;
    }
    if let Some(v) = version {
        s.version = v;
    }
    if let Some(v) = enabled {
        s.enabled = v;
    }
    s.updated_at = chrono::Utc::now();
    SkillRepo.update(&conn, &s).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn delete_skill(state: State<AppState>, id: String) -> Result<(), String> {
    let conn = state.db.conn.lock().map_err(|e| e.to_string())?;
    SkillRepo
        .delete(&conn, id.parse().map_err(|e: uuid::Error| e.to_string())?)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn add_skill_step(
    state: State<AppState>,
    skill_id: String,
    order_index: i32,
    kind: String,
    config: serde_json::Value,
) -> Result<SkillStep, String> {
    let conn = state.db.conn.lock().map_err(|e| e.to_string())?;
    let now = chrono::Utc::now();
    let step = SkillStep {
        id: Uuid::new_v4(),
        skill_id: skill_id.parse().map_err(|e: uuid::Error| e.to_string())?,
        order_index,
        kind: serde_json::from_value(serde_json::json!(kind)).unwrap_or(SkillStepKind::Output),
        config,
        created_at: now,
        updated_at: now,
    };
    SkillRepo
        .insert_step(&conn, &step)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn delete_skill_step(state: State<AppState>, id: String) -> Result<(), String> {
    let conn = state.db.conn.lock().map_err(|e| e.to_string())?;
    SkillRepo
        .delete_step(&conn, id.parse().map_err(|e: uuid::Error| e.to_string())?)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn add_skill_test_case(
    state: State<AppState>,
    skill_id: String,
    name: String,
    input: serde_json::Value,
    expected: serde_json::Value,
) -> Result<SkillTestCase, String> {
    let conn = state.db.conn.lock().map_err(|e| e.to_string())?;
    let now = chrono::Utc::now();
    let tc = SkillTestCase {
        id: Uuid::new_v4(),
        skill_id: skill_id.parse().map_err(|e: uuid::Error| e.to_string())?,
        name,
        input,
        expected,
        created_at: now,
        updated_at: now,
    };
    SkillRepo
        .insert_test_case(&conn, &tc)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn delete_skill_test_case(state: State<AppState>, id: String) -> Result<(), String> {
    let conn = state.db.conn.lock().map_err(|e| e.to_string())?;
    SkillRepo
        .delete_test_case(&conn, id.parse().map_err(|e: uuid::Error| e.to_string())?)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn run_skill_test(
    state: State<AppState>,
    skill_id: String,
    test_case_id: String,
) -> Result<serde_json::Value, String> {
    SkillEngine::run_test(
        &state.db,
        skill_id.parse().map_err(|e: uuid::Error| e.to_string())?,
        test_case_id
            .parse()
            .map_err(|e: uuid::Error| e.to_string())?,
    )
    .map_err(|e| e.to_string())
}
