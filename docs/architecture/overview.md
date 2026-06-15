# Architecture Overview

> AI Toolbox v0.1.0 MVP — last updated 2026-06-15

## High-Level Architecture

```
┌──────────────────────────────────────────────────────┐
│  Webview Frontend  (React 19 + TS strict + Tailwind) │
│  ─ 11 feature pages                                  │
│  ─ lib/api (typed invoke)                            │
│  ─ lib/events (Tauri event subscriptions)            │
│  ─ Zustand stores                                    │
│  ─ Zero execution logic                              │
└──────────────────────┬───────────────────────────────┘
                       │ invoke() / events
                       │ (Tauri IPC)
┌──────────────────────┴───────────────────────────────┐
│  Rust Backend  (Tauri 2 commands + engines)          │
│  ─ domain/    Zero-dependency types                  │
│  ─ commands/  Thin handlers → repository/engine      │
│  ─ db/        rusqlite + WAL + migrations            │
│  ─ engines/   Mock skill/agent/workflow execution    │
│  ─ model_providers/  Trait + MockProvider            │
│  ─ permissions/  Capability guard + confirmation     │
│  ─ security/  Keyring secrets + audit log            │
└──────────────────────┬───────────────────────────────┘
                       │
        ┌──────────────┼──────────────┐
        ▼              ▼              ▼
      SQLite    Windows Credential    Local FS
   (app data dir)  Manager (keys)  (future workspace)
```

## Key Design Decisions

| Decision | Rationale |
|----------|----------|
| DB in Rust, not frontend | Centralized permissions + audit, zero DB access from webview |
| `rusqlite` (bundled) + Repository trait | Zero Windows system deps; trait isolates ORM choice |
| `_migrations` table (not `user_version`) | Audit history, extensible metadata, human-readable (ADR 0002) |
| `keyring` → Windows Credential Manager | API keys never in SQLite or frontend memory |
| Engines in Rust, not TypeScript | Authoritative execution with audit/permission enforcement |
| `pnpm tauri dev` (local CLI, not global) | Reproducible builds |
| JSON columns for config/metadata only | High-frequency query fields are columnar with indexes |
| MVP: mock engines, no real I/O | Fast iteration; safe by default |

## Data Flow

```
User Action → React component
    → lib/api/invoke("command_name", args)
        → #[tauri::command] handler (Rust)
            → permissions::guard (check capability)
                → [if high-risk: emit confirm-required → await user approval]
            → repository/service/engine (execute)
                → write audit_log (append-only)
                → write run_log (if applicable)
            → return AppResult<T> (serialized to frontend)
    → React state update
```

If execution produces streaming events (future real providers):
```
Rust engine → emit Tauri event ("run-event")
    → lib/events/onRunEvent() subscription
    → React state update (step-by-step progress)
```

## Module Map

### Frontend (`src/`)

| Directory | Responsibility |
|-----------|---------------|
| `app/` | Router, AppLayout, Sidebar, Navbar, ThemeProvider |
| `components/` | Reusable UI: PageHeader, StatusBadge, RunLogViewer, ConfirmDialog, etc. |
| `features/{module}/` | Page-level components per feature domain |
| `lib/api/` | Typed `invoke()` wrappers — **only IPC entry point** |
| `lib/events/` | `listen()` subscriptions — Rust→frontend streaming |
| `lib/permissions/` | UI-layer gating (button disable/confirm dialog) |
| `store/` | Zustand stores per feature |
| `types/` | Domain types mirroring Rust `domain/` |

### Backend (`src-tauri/src/`)

| Directory | Responsibility |
|-----------|---------------|
| `domain/` | Pure data types (14 modules, zero deps beyond serde/uuid/chrono) |
| `commands/` | `#[tauri::command]` handlers (~45 registered) — thin delegation |
| `db/` | Connection pool, WAL pragma, migration runner, 10 repos |
| `engines/` | SkillEngine, AgentEngine, WorkflowEngine (mock) |
| `model_providers/` | ModelProvider trait + MockProvider (future: OpenAI compat) |
| `permissions/` | Capability enum, guard with confirmation tokens, policy |
| `security/` | `keyring` integration (`secrets.rs`) + `audit.rs` |
| `plugins/` | PluginRegistry (built-in manifest loader) |
| `logs/` | Run log writer + tracing config |

### Database (SQLite, 19 tables)

18 business tables + `_migrations` (version tracking). Full DDL: `docs/architecture/design-spec.md` §2.

Key tables: `secret_refs`, `model_providers`, `model_configs`, `prompt_templates`, `skills`, `skill_steps`, `skill_test_cases`, `agents`, `agent_tool_permissions`, `workflows`, `workflow_nodes`, `workflow_runs`, `workflow_run_steps`, `run_step_logs`, `plugin_manifests`, `plugin_permissions`, `app_settings`, `audit_logs`.

Deferred: `file_jobs`, `translation_jobs` (future migration).

## Related Documents

- `docs/architecture/design-spec.md` — Full technical specification
- `docs/architecture/self-review.md` — Phase 4 self-review with MVP convergence
- `docs/decisions/` — Architecture Decision Records
- `docs/development/setup-windows.md` — Windows dev environment
- `docs/security.md` — Security model
- `docs/testing.md` — Test coverage
- `docs/roadmap.md` — Version roadmap
