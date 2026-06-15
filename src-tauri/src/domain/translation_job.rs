use crate::domain::common::RunStatus;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

// TranslationJob type reserved for future use — table deferred beyond MVP
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TranslationMode {
    Text,
    File,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TranslationJob {
    pub id: Uuid,
    pub mode: TranslationMode,
    pub source_lang: String,
    pub target_lang: String,
    pub glossary_id: Option<Uuid>,
    pub model_config_id: Option<Uuid>,
    pub status: RunStatus,
    pub input_ref: Option<serde_json::Value>,
    pub output_ref: Option<serde_json::Value>,
    pub error: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}
