// JSON serialization helpers — keep serde_json details contained here
use serde::{de::DeserializeOwned, Serialize};

use crate::domain::{AppError, AppResult};

/// Deserialize a JSON text column into a Rust type
pub fn from_json<T: DeserializeOwned>(text: &str) -> AppResult<T> {
    serde_json::from_str(text)
        .map_err(|e| AppError::Internal(format!("JSON deserialize error: {e}")))
}

/// Serialize a Rust value to a JSON string for DB storage
pub fn to_json<T: Serialize>(value: &T) -> AppResult<String> {
    serde_json::to_string(value)
        .map_err(|e| AppError::Internal(format!("JSON serialize error: {e}")))
}

/// Deserialize a JSON text column, returning a default on failure (for optional fields)
pub fn from_json_or_default<T: DeserializeOwned + Default>(text: &str) -> T {
    serde_json::from_str(text).unwrap_or_default()
}
