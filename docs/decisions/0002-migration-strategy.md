# ADR 0002: Migration Strategy — Custom `_migrations` Table

- **Date**: 2026-06-15
- **Status**: Accepted
- **Deciders**: Architecture review (Phase 4 implementation)

## Context

We need a database migration strategy for AI Toolbox's SQLite backend. Two options were considered:

1. **SQLite `user_version` PRAGMA** — The conventional approach: `PRAGMA user_version` stores a single integer tracking the current schema version. Many Rust SQLite migration crates (`rusqlite_migration`, `refinery`) use this internally.

2. **Custom `_migrations` table** — A dedicated table that records each migration's version number and timestamp, serving as both a version tracker and an audit log of applied migrations.

## Decision

**We use a custom `_migrations` table** rather than SQLite's `user_version` PRAGMA.

```sql
CREATE TABLE IF NOT EXISTS _migrations (
    version     INTEGER PRIMARY KEY,
    applied_at  TEXT NOT NULL DEFAULT (datetime('now'))
);
```

Implementation: a simple `Migration` trait with `version()` and `sql()` methods, and a `run()` function that checks `_migrations` for already-applied versions before executing each migration's SQL.

## Rationale

1. **Auditability**: The `_migrations` table records *when* each migration was applied, which is valuable for debugging and support scenarios. `user_version` only stores a single integer with no history.

2. **Extended metadata**: Future columns can be added to `_migrations` (e.g., `applied_by`, `checksum`, `description`) without changing the migration framework.

3. **No external crate dependency**: We avoid depending on `rusqlite_migration` or `refinery` — our migration runner is ~40 lines of straightforward Rust code. This keeps the dependency tree small and gives us full control.

4. **Human-readable**: A table is easier to inspect with standard SQLite tooling (`SELECT * FROM _migrations ORDER BY version`) than `PRAGMA user_version`.

5. **Consistent with `app_settings`**: We already use a key-value table for application settings rather than PRAGMAs. `_migrations` follows the same pattern.

## Consequences

- **Positive**: Migration history is queryable. No external migration crate needed. Simple trait-based design with no magic.
- **Negative**: We do not benefit from `rusqlite_migration`'s built-in features (embedding migrations as macros, automatic rollback support). Rollbacks, if ever needed, must be implemented manually.
- **Risk**: If `user_version` is ever modified by external tools, our migration system won't notice. This is low risk for a desktop application where only our code accesses the database.

## Migration runner design

```rust
pub trait Migration {
    fn version(&self) -> i64;
    fn sql(&self) -> &'static str;
}

pub fn run(conn: &Connection) -> AppResult<()> {
    // 1. Ensure _migrations table exists
    // 2. For each registered Migration:
    //    a. If version not in _migrations → execute SQL → insert record
    //    b. If version already in _migrations → skip (idempotent)
}
```

Each migration is a struct implementing `Migration`, registered in order in `run()`. The `v001_initial` migration loads its SQL from `src-tauri/sql/v001_initial.sql` via `include_str!()` for compile-time embedding.

## Current migrations

| Version | Description | Tables Created |
|---------|------------|----------------|
| 1 | Initial MVP schema | 18 business tables + `_migrations` |
| (future) | File tools | `file_jobs` (deferred) |
| (future) | Translation tools | `translation_jobs` (deferred) |
