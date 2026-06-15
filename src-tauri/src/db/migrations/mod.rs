use rusqlite::Connection;

use crate::domain::{AppError, AppResult};

pub mod v001_initial;

/// Run all pending migrations in version order.
/// Idempotent: each migration runs only once, tracked in `_migrations` table.
pub fn run(conn: &Connection) -> AppResult<()> {
    // Ensure version table exists (created by v001 SQL, but safe here for idempotency)
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS _migrations (
            version     INTEGER PRIMARY KEY,
            applied_at  TEXT NOT NULL DEFAULT (datetime('now'))
        );",
    )
    .map_err(|e| AppError::Database(format!("migration bootstrap: {e}")))?;

    let migrations: Vec<Box<dyn Migration>> = vec![Box::new(v001_initial::MigrationV001)];

    for m in &migrations {
        let already_applied: bool = conn
            .query_row(
                "SELECT COUNT(*) > 0 FROM _migrations WHERE version = ?1",
                [m.version()],
                |row| row.get(0),
            )
            .unwrap_or(false);

        if !already_applied {
            conn.execute_batch(m.sql()).map_err(|e| {
                AppError::Database(format!("migration v{} failed: {e}", m.version()))
            })?;

            conn.execute(
                "INSERT INTO _migrations (version) VALUES (?1)",
                [m.version()],
            )
            .map_err(|e| {
                AppError::Database(format!("migration v{} record failed: {e}", m.version()))
            })?;
        }
    }

    Ok(())
}

/// Trait for versioned migrations
pub trait Migration {
    fn version(&self) -> i64;
    fn sql(&self) -> &'static str;
}
