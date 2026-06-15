// Database initialization — connection pool, WAL, foreign keys, migrations
use rusqlite::Connection;
use std::path::PathBuf;
use std::sync::Mutex;

use crate::domain::AppResult;

pub mod migrations;
pub mod repository;

#[cfg(test)]
mod tests;

/// Thread-safe DB handle (rusqlite Connection is not Sync, wrap in Mutex)
pub struct DbPool {
    pub conn: Mutex<Connection>,
}

impl DbPool {
    /// Open (or create) the SQLite database at `path`, apply pragmas, run migrations
    pub fn open(path: &PathBuf) -> AppResult<Self> {
        let conn = Connection::open(path).map_err(|e| {
            crate::domain::AppError::Database(format!("failed to open database: {e}"))
        })?;

        // Essential pragmas
        conn.execute_batch(
            "PRAGMA journal_mode=WAL;
             PRAGMA foreign_keys=ON;
             PRAGMA busy_timeout=5000;",
        )
        .map_err(|e| crate::domain::AppError::Database(format!("failed to set pragmas: {e}")))?;

        // Run all pending migrations
        migrations::run(&conn)?;

        Ok(DbPool {
            conn: Mutex::new(conn),
        })
    }

    /// Open an in-memory database for testing
    #[cfg(test)]
    pub fn open_memory() -> AppResult<Self> {
        let conn = Connection::open_in_memory().map_err(|e| {
            crate::domain::AppError::Database(format!("failed to open in-memory db: {e}"))
        })?;

        conn.execute_batch(
            "PRAGMA foreign_keys=ON;
             PRAGMA busy_timeout=5000;",
        )
        .map_err(|e| crate::domain::AppError::Database(format!("failed to set pragmas: {e}")))?;

        migrations::run(&conn)?;

        Ok(DbPool {
            conn: Mutex::new(conn),
        })
    }
}
