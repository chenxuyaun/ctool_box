use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PromptTemplate {
    pub id: Uuid,
    pub name: String,
    pub category: String,
    pub body: String,
    pub variables: Vec<String>,
    pub favorite: bool,
    pub version: String,
    pub bound_skill_id: Option<Uuid>,
    pub bound_agent_id: Option<Uuid>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}
