use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Skill {
    pub id: Uuid,
    pub name: String,
    pub description: String,
    pub trigger_scenario: String,
    pub input_schema: serde_json::Value,
    pub depends_tools: Vec<String>,
    pub version: String,
    pub enabled: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub steps: Option<Vec<SkillStep>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub test_cases: Option<Vec<SkillTestCase>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SkillStepKind {
    TextInput,
    FileRead,
    TextProcess,
    ModelCall,
    PromptTemplate,
    Condition,
    Loop,
    Output,
    SubSkillCall,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SkillStep {
    pub id: Uuid,
    pub skill_id: Uuid,
    pub order_index: i32,
    pub kind: SkillStepKind,
    pub config: serde_json::Value,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SkillTestCase {
    pub id: Uuid,
    pub skill_id: Uuid,
    pub name: String,
    pub input: serde_json::Value,
    pub expected: serde_json::Value,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}
