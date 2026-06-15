use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ProviderKind {
    OpenAI,
    Claude,
    Gemini,
    Ollama,
    OpenRouter,
    Custom,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ModelProvider {
    pub id: Uuid,
    pub name: String,
    pub kind: ProviderKind,
    pub base_url: String,
    pub enabled: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ModelConfig {
    pub id: Uuid,
    pub provider_id: Uuid,
    pub name: String,
    pub model_id: String,
    pub api_key_ref_id: Option<Uuid>,
    pub context_length: i64,
    pub default_temperature: f64,
    pub price_note: String,
    pub enabled: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}
