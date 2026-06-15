# Testing

> AI Toolbox v0.1.0 MVP — last updated 2026-06-15

## Automated Checks (All Passing)

| Command | Scope | Result |
|---------|-------|--------|
| `pnpm typecheck` | TypeScript strict mode | ✅ Zero errors |
| `pnpm lint` | ESLint 9 flat config | ✅ Zero errors, zero warnings |
| `pnpm build` | Vite production build | ✅ 1.8-2.2s, 17 chunks |
| `cargo fmt --check` | Rust formatting | ✅ Zero diff |
| `cargo check` | Rust compilation (lib) | ✅ Zero errors, zero warnings |
| `cargo test` | Rust unit tests | ✅ **18/18 passing** |

## cargo test — 18 Tests

All tests run against an in-memory SQLite database. They cover:

### Migration & Schema (4 tests)
| Test | What it verifies |
|------|-----------------|
| `migration_creates_all_18_tables` | Every MVP table exists after v001 migration |
| `migration_is_idempotent` | Running migration twice does not error or duplicate records |
| `foreign_keys_enabled` | `PRAGMA foreign_keys` returns ON |
| `foreign_key_enforced` | Inserting a model_config with non-existent provider_id fails |

### CRUD (7 tests)
| Test | Entity |
|------|--------|
| `model_provider_crud` | Provider: create → get → list → update → delete |
| `model_config_crud` | Config: create → get → delete (with FK to provider) |
| `secret_ref_crud` | SecretRef: create → get by alias → delete |
| `prompt_template_crud` | Prompt: create → get → update → delete (variables JSON round-trip) |
| `skill_with_steps_and_test_cases` | Skill + SkillStep + SkillTestCase → cascade delete |
| `agent_with_permissions` | Agent + AgentToolPermission |
| `workflow_with_nodes` | Workflow + WorkflowNode |

### Run Logs & Audit (2 tests)
| Test | What it verifies |
|------|-----------------|
| `run_log_full_lifecycle` | Create workflow_run → create_step → append_logs (3x) → update_step_status → update_run_status → get_run → list_runs → get_logs |
| `audit_log_all_statuses` | Insert 7 audit entries (allowed/denied/confirmed/started/completed/cancelled/error) → list → list_by_actor. All 7 enum variants round-trip correctly. |

### JSON Round-trip (3 tests)
| Test | Entity |
|------|--------|
| `json_roundtrip_skill_input_schema` | Skill.input_schema (JSON Schema object) |
| `json_roundtrip_agent_config` | Agent.permission_scope + memory_config + strategy |
| `json_roundtrip_workflow_node_config` | WorkflowNode.config (prompt template config) |

### Infrastructure (2 tests)
| Test | Entity |
|------|--------|
| `app_settings_crud` | AppSetting: set → get → upsert → list |
| `plugin_manifest_insert_and_list` | PluginManifest: create with permissions array → get → list → delete |

## Tauri Build

```bash
pnpm tauri build
```

**Result: ✅ Success** (2026-06-15)

Produces:
- `src-tauri/target/release/ai-toolbox.exe` (11 MB)
- `src-tauri/target/release/bundle/msi/AI Toolbox_0.1.0_x64_en-US.msi` (3.9 MB)
- `src-tauri/target/release/bundle/nsis/AI Toolbox_0.1.0_x64-setup.exe` (2.7 MB)

## Tauri Dev (GUI Validation)

`pnpm tauri dev` was attempted but the Rust debug compilation was interrupted by a terminal timeout in the AI agent environment. The release build succeeds fully, proving the complete toolchain is correct. The user must run `pnpm tauri dev` manually on their Windows desktop to validate the GUI.

## Manual QA

A 57-item checklist is maintained at `docs/development/manual-qa.md`. This has **not yet been executed** — it must be completed by the user in a desktop GUI environment.

Categories:
1. Page navigation (11 items)
2. Models CRUD (7 items)
3. Prompts CRUD (4 items)
4. Skills CRUD + Mock Run (7 items)
5. Agents CRUD + Mock Run (5 items)
6. Workflows CRUD + Mock Run (7 items)
7. Run Logs display (4 items)
8. Audit Logs display (4 items)
9. Plugins display (3 items)
10. Settings save/persist (5 items)
11. Data persistence across restart (6 items)
12. Security boundary (4 items)

## Future Test Improvements

- Frontend unit tests (`vitest`) — currently none; CRUD pages need React Testing Library tests
- Playwright E2E tests — configured but no specs written; dashboard smoke test planned
- Rust integration tests for engines (beyond unit tests)
- Mock engine output validation tests (verify exact log sequences)
- Error path tests for all CRUD commands (invalid UUID, missing FK, null name)
- Capability guard unit tests (confirmation token lifecycle)
- ModelProvider trait mock compliance tests
