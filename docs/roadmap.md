# Roadmap

> AI Toolbox — versioned development plan. Last updated 2026-06-15.

## v0.1.0 — MVP Launch ✅ *(current)*

**Status:** Core scaffold, data model, repositories, mock engines, 11 interactive UI pages.

Features:
- Dashboard with feature cards + recent runs
- Models: Provider/Config/SecretRef CRUD (mock)
- Prompts: Template CRUD with `{{variable}}` preview
- Skills: CRUD + Steps + Test Cases + Mock Run (generates step logs)
- Agents: CRUD + Tools/Permissions config + Mock Test
- Workflows: List-based CRUD + 6 node types + Mock Run (sequential, with logs)
- Run Logs: Browse + expand detail + step logs
- Audit Logs: View audit entries tab
- Plugins: Built-in manifest list + permission display
- Settings: Theme + log retention, persisted to DB
- File Tools / Translator: Placeholder pages
- SQLite database with 18 tables, WAL, foreign keys
- Windows Credential Manager secret storage
- Release build: `.exe` + `.msi` + `.nsis`

## v0.1.1 — MVP Polish

- Frontend form validation (non-empty names, valid UUIDs in selects)
- Error display improvements (toast/notification instead of raw `alert()`)
- Page state refresh after CRUD operations (improve data flow)
- Loading spinners / skeleton states on API calls
- First vitest frontend unit test
- First Playwright E2E smoke test (Dashboard render)

## v0.2 — Validation + Audit

- CRUD audit logging: every create/update/delete writes to `audit_logs`
- Permission guard: confirmation token lifecycle tested end-to-end
- Input validation at command layer (not just frontend)
- Settings: default model config selector (reads from `model_configs`)
- Log retention: automatic cleanup of old `workflow_runs` and `audit_logs`
- Rust integration tests for engines

## v0.3 — Real Model Provider

- `OpenAICompatibleProvider`: HTTP client calling OpenAI/Ollama/OpenRouter
- Streaming: Tauri channel for token-by-token UI update
- API key resolution from keyring (real keyring integration)
- Model validation: "test connection" button in Models page
- Token usage tracking: `token_in`, `token_out`, `cost` fields populated
- Rate limit handling + retry with backoff
- Multiple provider selection in workflow/model_call node

## v0.4 — File Tools + Translator

- `file_jobs` and `translation_jobs` tables (v002 migration)
- File readers: TXT, Markdown, PDF (via `lopdf` or similar), basic images
- File drop zone in File Tools page (Tauri drag-and-drop)
- Text translation via model provider (single model)
- Translation comparison view (side-by-side model outputs)
- File translation: TXT → TXT with language pairs
- Batch file listing and status tracking

## v0.5 — Plugin Runtime + MCP

- Plugin runtime: load plugin manifests from `%APPDATA%/ai-toolbox/plugins/`
- WASM sandbox execution for third-party plugins (wasmtime or similar)
- Plugin settings panel (rendered from `settings_schema` JSON Schema)
- MCP (Model Context Protocol) client integration
- Plugin capability enforcement (runtime guard checks)
- Plugin install/uninstall flow with user permission grant

## v0.6 — Workflow Graph + Multi-Agent

- Workflow graph canvas (node-and-edge visual editor)
- Condition and loop node types executed by workflow engine
- Multi-agent collaboration: `MultiAgentSession` with coordinator
- Agent memory: sliding window + summary (real LLM-based summarization)
- Agent error policy: retry with backoff, ask_user escalation
- Workflow templates (pre-built workflows for common tasks)

## v1.0 — Stable Desktop Release

- Code signing for Windows installer
- Auto-update via Tauri updater
- Comprehensive test suite (≥80% coverage)
- Full user documentation
- Performance profiling and optimization
- Accessibility audit
- macOS and Linux builds (Tauri cross-platform)
- License finalized

---

## Feature Readiness Matrix

| Feature | v0.1 | v0.2 | v0.3 | v0.4 | v0.5 | v0.6 | v1.0 |
|---------|:----:|:----:|:----:|:----:|:----:|:----:|:----:|
| CRUD (all entities) | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| Mock engines | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| Run logs | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| Audit logs (basic) | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| Form validation | — | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| CRUD audit | — | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| Real model calls | — | — | ✅ | ✅ | ✅ | ✅ | ✅ |
| Streaming | — | — | ✅ | ✅ | ✅ | ✅ | ✅ |
| Token tracking | — | — | ✅ | ✅ | ✅ | ✅ | ✅ |
| File tools | — | — | — | ✅ | ✅ | ✅ | ✅ |
| Translator | — | — | — | ✅ | ✅ | ✅ | ✅ |
| Plugin runtime | — | — | — | — | ✅ | ✅ | ✅ |
| MCP | — | — | — | — | ✅ | ✅ | ✅ |
| Graph canvas | — | — | — | — | — | ✅ | ✅ |
| Multi-agent | — | — | — | — | — | ✅ | ✅ |
| Code signing | — | — | — | — | — | — | ✅ |
| Cross-platform | — | — | — | — | — | — | ✅ |
