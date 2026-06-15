# AI Toolbox

> **Status:** v0.1.0 MVP — under active development. Not production-ready.

AI Toolbox is a Windows desktop application that integrates AI, file processing, automation, Agent management, Skills testing, and workflow orchestration into a single extensible platform. It is not a single-purpose chat app — it is a modular local toolbox you grow over time.

## Current MVP Features (v0.1.0)

| Module | MVP Status |
|--------|-----------|
| **Dashboard** | Feature entry cards + recent run list |
| **Models** | Provider/Config/SecretRef CRUD (stored in SQLite, no real API calls) |
| **Prompts** | Template CRUD with `{{variable}}` preview |
| **Skills** | CRUD + Steps + Test Cases + Mock Run (generates step logs) |
| **Agents** | CRUD + Role/SystemPrompt/Tools/Permissions + Mock Test |
| **Workflows** | List-based CRUD + Nodes (6 types) + Mock Run (sequential execution with logs) |
| **Run Logs** | Browse workflow_runs, expand detail with steps + step logs |
| **Audit Logs** | View audit entries (action/result/actor/target) — currently covers mock runs |
| **Plugins** | Read-only built-in plugin manifest list + permission display |
| **Settings** | Theme toggle (light/dark), log retention days, persisted to DB |
| **File Tools** | Placeholder UI — no real file processing |
| **Translator** | Placeholder UI — no real translation |

## Not Yet Implemented (Known Gaps)

| Feature | Status |
|---------|--------|
| Real model API calls (OpenAI/Claude/Gemini/Ollama) | ❌ Mock only |
| File conversion (PDF/Word/Excel/images) | ❌ Placeholder |
| Shell command execution | ❌ Disabled by policy |
| Network requests from plugins | ❌ Not open |
| Third-party plugin loading (WASM/sidecar) | ❌ Future |
| Node graph canvas for workflows | ❌ List only |
| Multi-agent collaboration | ❌ Single agent tests only |
| RAG / vector database / knowledge base | ❌ Future |
| Cloud sync / team collaboration | ❌ Local only |
| Frontend form validation (empty names, etc.) | ⚠️ Partial |
| CRUD audit logging (currently mock runs only) | ⚠️ Partial |
| GUI manual QA (57 checklist items) | ⚠️ Pending user execution |

## Tech Stack

| Layer | Technology |
|-------|-----------|
| Desktop Framework | Tauri 2 |
| Frontend | React 19 + TypeScript (strict) + Vite 6 |
| UI | Tailwind CSS 4 + custom components |
| State | Zustand 5 |
| Backend | Rust (via Tauri commands) |
| Database | SQLite 3 (bundled via `rusqlite`) |
| Secret Storage | Windows Credential Manager (via `keyring` crate) |
| Migration | Custom `_migrations` table (see ADR 0002) |
| Package Manager | pnpm |
| Tests | Vitest + Playwright (frontend), cargo test (Rust) |
| Linting | ESLint 9 + Prettier |

## Windows Development Prerequisites

- **Windows 10/11** (x64)
- **Node.js** ≥ 18 (`node --version`)
- **pnpm** ≥ 9 (`pnpm --version`)
- **Rust** ≥ 1.75 (`rustc --version`)
- **Visual Studio Build Tools** (for MSVC linker) or `winget install Microsoft.VisualStudio.2022.BuildTools`
- **WebView2 Runtime** (pre-installed on Windows 11; on Windows 10: `winget install Microsoft.EdgeWebView2Runtime`)

## Getting Started

```bash
# Clone and enter
cd ai-toolbox

# Install dependencies
pnpm install

# Start development (Tauri window + Vite hot-reload)
pnpm tauri dev

# Or: frontend only (no Rust backend)
pnpm dev
```

## Build

```bash
# Type-check and build
pnpm typecheck
pnpm build

# Build Windows installer
pnpm tauri build
```

Output in `src-tauri/target/release/bundle/`:
- `msi/AI Toolbox_0.1.0_x64_en-US.msi`
- `nsis/AI Toolbox_0.1.0_x64-setup.exe`

## Project Structure

```
ai-toolbox/
├── src/                    # React frontend
│   ├── app/                # Router, AppLayout, Sidebar, Navbar, ThemeProvider
│   ├── components/         # Shared UI (PageHeader, StatusBadge, RunLogViewer, ...)
│   ├── features/           # 11 feature pages (dashboard, models, skills, ...)
│   ├── lib/
│   │   ├── api/            # Typed invoke() wrappers (frontend→Rust IPC)
│   │   ├── events/         # Tauri event subscriptions (Rust→frontend streaming)
│   │   └── permissions/    # UI-layer capability gating
│   ├── store/              # Zustand stores (per feature)
│   └── types/              # TypeScript domain types (mirrored from Rust)
├── src-tauri/              # Rust backend
│   ├── src/
│   │   ├── commands/       # Tauri #[command] handlers (thin wrappers)
│   │   ├── domain/         # Domain types (zero-dependency)
│   │   ├── db/             # SQLite init, migrations, repository
│   │   ├── engines/        # Mock skill/agent/workflow engines
│   │   ├── model_providers/# ModelProvider trait + MockProvider
│   │   ├── permissions/    # Capability guard + confirmation tokens
│   │   └── security/       # Keyring secrets + audit log
│   ├── capabilities/       # Tauri ACL (currently core:default only)
│   └── sql/                # Migration SQL files
└── docs/                   # Architecture, decisions, development, specifications
```

## Database Location

SQLite database is created at:
```
%APPDATA%\ai-toolbox\ai-toolbox.db
```
Schema: 18 business tables + `_migrations` (19 total). WAL journal mode, foreign keys enforced. See `docs/architecture/design-spec.md` §2 for full DDL.

## Security Boundary

- **Capability**: Only `core:default` is declared. No `shell:*`, `fs:*`, or `network:*` permissions.
- **API Keys**: Stored in Windows Credential Manager via `keyring` crate. DB stores only a `SecretRef` (alias → keyring key name). Real values never touch SQLite or frontend.
- **Audit Log**: Append-only `audit_logs` table. Currently covers mock runs (skill/agent/workflow). Full CRUD audit is a v0.2 goal.
- **High-risk operations**: `shell` is denied by policy. `fs.write` and `network` will require explicit per-capability authorization in future releases.

See `docs/security.md` for full details.

## Manual QA

A 57-item checklist is available at `docs/development/manual-qa.md`. This has **not yet been executed** by the user — it must be run manually in a desktop environment via `pnpm tauri dev` or the built installer.

## Testing

```bash
pnpm typecheck      # TypeScript strict
pnpm lint           # ESLint zero-error
pnpm test           # Vitest (frontend)
cargo test          # Rust (18 tests, all passing)
```

## Known Limitations

1. `pnpm tauri dev` was not fully validated in the AI agent terminal (timeout on debug compilation). Release build (`pnpm tauri build`) succeeds fully.
2. GUI manual QA is pending user execution.
3. Frontend form validation is minimal — empty names pass through to SQLite.
4. CRUD operations (create/update/delete) do not write audit log entries — audit covers mock runs only.
5. Mock engines return hardcoded outputs; no real LLM inference.
6. No hot-reload bridging for page state refreshes after CRUD (manual refresh needed on some pages).

## Roadmap

| Version | Theme |
|---------|-------|
| v0.1 | MVP polish — validation, error handling, UI refinements |
| v0.2 | Full CRUD audit logging + form validation |
| v0.3 | Real model provider (OpenAI-compatible) with streaming |
| v0.4 | File tools (readers) + translator (text) |
| v0.5 | Plugin runtime + MCP integration |
| v0.6 | Workflow graph canvas + multi-agent collaboration |
| v1.0 | Stable desktop release |

Full roadmap: `docs/roadmap.md`

## License

Proprietary (for now). License to be determined before public release.
