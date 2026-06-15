use crate::domain::common::RunStatus;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

// FileJob type reserved for future use — table deferred beyond MVP
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FileJobKind {
    Read,
    Convert,
    Compress,
    Ocr,
    Batch,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileJob {
    pub id: Uuid,
    pub kind: FileJobKind,
    pub source_paths: Vec<String>,
    pub target_path: Option<String>,
    pub status: RunStatus,
    pub result: Option<serde_json::Value>,
    pub error: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}
