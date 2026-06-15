use crate::domain::permission::Capability;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Agent {
    pub id: Uuid,
    pub name: String,
    pub role: String,
    pub system_prompt: String,
    pub allowed_tools: Vec<String>,
    pub permission_scope: serde_json::Value,
    pub memory_config: AgentMemoryConfig,
    pub strategy: AgentStrategy,
    pub enabled: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum MemoryType {
    #[default]
    None,
    SlidingWindow,
    Summary,
    Vector,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AgentMemoryConfig {
    #[serde(rename = "type")]
    pub memory_type: MemoryType,
    pub max_turns: i32,
    pub persist: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AgentStrategy {
    pub max_retries: i32,
    pub timeout_ms: i64,
    pub stop_condition: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentToolPermission {
    pub id: Uuid,
    pub agent_id: Uuid,
    pub capability: Capability,
    pub allowed: bool,
    pub require_confirm: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}
