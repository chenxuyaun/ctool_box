use serde::Serialize;
use thiserror::Error;

/// Unified application error type
#[derive(Debug, Error)]
pub enum AppError {
    #[error("database error: {0}")]
    Database(String),

    #[error("not found: {0}")]
    NotFound(String),

    #[error("validation error: {0}")]
    Validation(String),

    #[error("permission denied: {0}")]
    PermissionDenied(String),

    #[error("secret store error: {0}")]
    SecretStore(String),

    #[error("internal error: {0}")]
    Internal(String),
}

impl AppError {
    pub fn code(&self) -> &'static str {
        match self {
            AppError::Database(_) => "DATABASE_ERROR",
            AppError::NotFound(_) => "NOT_FOUND",
            AppError::Validation(_) => "VALIDATION_ERROR",
            AppError::PermissionDenied(_) => "PERMISSION_DENIED",
            AppError::SecretStore(_) => "SECRET_STORE_ERROR",
            AppError::Internal(_) => "INTERNAL_ERROR",
        }
    }

    pub fn message(&self) -> String {
        self.to_string()
    }
}

/// Serializable error shape returned to frontend via Tauri commands
#[derive(Debug, Clone, Serialize)]
pub struct AppErrorPayload {
    pub code: String,
    pub message: String,
}

impl From<AppError> for AppErrorPayload {
    fn from(e: AppError) -> Self {
        AppErrorPayload {
            code: e.code().to_string(),
            message: e.message(),
        }
    }
}

impl From<rusqlite::Error> for AppError {
    fn from(e: rusqlite::Error) -> Self {
        AppError::Database(e.to_string())
    }
}

impl std::convert::From<AppError> for String {
    fn from(e: AppError) -> Self {
        e.to_string()
    }
}

impl From<serde_json::Error> for AppError {
    fn from(e: serde_json::Error) -> Self {
        AppError::Internal(format!("JSON error: {e}"))
    }
}

pub type AppResult<T> = Result<T, AppError>;
