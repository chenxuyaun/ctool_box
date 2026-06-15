use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum SecretStore {
    OsKeychain,
    Env,
    File,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecretRef {
    pub id: Uuid,
    pub alias: String,
    pub store: SecretStore,
    pub key_name: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}
