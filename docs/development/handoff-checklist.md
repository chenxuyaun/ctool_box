# AI Toolbox — Handoff Checklist

> For developers picking up this project. Last updated: 2026-06-15 (v0.1.0 MVP freeze).

## 1. Install Dependencies

```bash
# From project root
pnpm install
```

Requires: Node.js ≥ 18, pnpm ≥ 9, Rust ≥ 1.75, Visual Studio Build Tools 2022 (MSVC), WebView2 Runtime.
Full setup guide: `docs/development/setup-windows.md`

## 2. Run the Development Environment

```bash
# Full Tauri desktop app (Rust backend + React frontend)
pnpm tauri dev

# Frontend only (browser at http://localhost:1420, no Rust backend)
pnpm dev
```

**⚠️ First `pnpm tauri dev` will be slow** (Rust debug compilation: 2-5 minutes). Subsequent runs use incremental compilation (~10-30 seconds). Vite HMR is instant.

If the Rust compilation fails, run `cargo check` from `src-tauri/` to see compiler errors independently.

## 3. Run All Tests

```bash
# Frontend type-check
pnpm typecheck

# Frontend lint
pnpm lint

# Frontend build check
pnpm build

# Rust formatting
cargo fmt --check        # from src-tauri/

# Rust compilation
cargo check              # from src-tauri/

# Rust unit tests (18 tests)
cargo test               # from src-tauri/

# E2E tests (configured but no tests written yet)
pnpm test:e2e            # from project root
```

All commands must pass with **zero errors** before considering the build healthy.

## 4. Build Windows Installer

```bash
pnpm tauri build
```

Output:
```
src-tauri/target/release/ai-toolbox.exe
src-tauri/target/release/bundle/msi/AI Toolbox_0.1.0_x64_en-US.msi
src-tauri/target/release/bundle/nsis/AI Toolbox_0.1.0_x64-setup.exe
```

The `.msi` is for system-wide install. The `.nsis` is a standard setup wizard. Either works.

## 5. Find the SQLite Database

The database is created automatically on first launch at:

```
%APPDATA%\ai-toolbox\ai-toolbox.db
```

Full path example: `C:\Users\<YourName>\AppData\Roaming\ai-toolbox\ai-toolbox.db`

Open with any SQLite browser (DB Browser for SQLite, `sqlite3` CLI, etc.).

## 6. Clear Local Test Data

```bash
# Delete the database file (will be recreated on next launch)
del %APPDATA%\ai-toolbox\ai-toolbox.db

# Or: delete the entire app data directory
rmdir /s %APPDATA%\ai-toolbox
```

The app will recreate the database and run migrations fresh on next launch. All CRUD data, run logs, and audit logs will be gone.

## 7. Execute Manual QA

1. Launch the app: `pnpm tauri dev` (or run the built `.exe`)
2. Open `docs/development/manual-qa.md`
3. Work through all 57 items in order
4. Mark each item ✅ (pass) or ⚠️ (fail with note)
5. File GitHub issues for any failures

**Key areas to focus on:**
- All 11 pages open without JavaScript errors (check browser console via right-click → Inspect)
- CRUD works for Models, Prompts, Skills, Agents, Workflows
- Mock runs produce visible logs in Run Logs and Audit Logs tabs
- Data survives app restart
- No unexpected Windows permission dialogs appear

## 8. Project Structure at a Glance

```
ai-toolbox/
├── src/                    # React frontend (src/features/ = 11 pages)
├── src-tauri/              # Rust backend
│   ├── src/
│   │   ├── commands/       # 45 Tauri command handlers
│   │   ├── domain/         # 14 domain type modules
│   │   ├── db/             # SQLite init, migrations, repos
│   │   ├── engines/        # Mock skill/agent/workflow engines
│   │   ├── model_providers/# Provider trait + MockProvider
│   │   └── permissions/    # Capability guard
│   ├── capabilities/       # Tauri ACL (core:default only)
│   └── sql/                # Migration SQL
├── docs/                   # 17 documentation files
│   ├── architecture/       # Design spec, overview, self-review
│   ├── decisions/          # ADRs (tech stack, migration)
│   ├── development/        # Setup, QA, handoff
│   ├── release/            # v0.1.0 release notes
│   ├── roadmap/            # v0.2 backlog
│   ├── agents/ skills/ workflows/ plugin-system/  # Spec docs
│   ├── security.md testing.md roadmap.md
└── README.md               # Project overview
```

## 9. Key Architecture Facts

- **Frontend never touches SQLite, filesystem, or secrets directly.** All IPC goes through `src/lib/api/*.ts` → Tauri invoke → Rust commands.
- **All execution logic lives in Rust.** Frontend `lib/api/` and `lib/events/` are pure wrappers.
- **Mock engines** (`skill_engine`, `agent_engine`, `workflow_engine`) are in `src-tauri/src/engines/`. They produce deterministic outputs and write real run logs to SQLite.
- **Capability file** is at `src-tauri/capabilities/default.json`. Currently only `core:default`. Do not add shell/fs/network without explicit design review.
- **Secrets** are designed to use Windows Credential Manager via `keyring`. In MVP, only `SecretRef` objects are stored; real keyring integration is deferred.

## 10. Common Tasks

### Add a new Tauri command
1. Write the `#[tauri::command]` function in `src-tauri/src/commands/<module>.rs`
2. Register it in `src-tauri/src/lib.rs` → `generate_handler![...]`
3. Add a typed wrapper in `src/lib/api/<module>.ts` using `apiInvoke<T>(...)`

### Add a new frontend page
1. Create `src/features/<name>/<Name>Page.tsx`
2. Add lazy import + route in `src/app/router.tsx`
3. Add sidebar entry in `src/app/Sidebar.tsx` → `NAV_GROUPS`

### Add a new database migration
1. Create `src-tauri/sql/v002_<description>.sql`
2. Create `src-tauri/src/db/migrations/v002_<description>.rs` implementing `Migration`
3. Add `Box::new(v002_...::MigrationV002)` to the `migrations` vec in `db/migrations/mod.rs::run()`

### Troubleshoot a blank/white Tauri window
1. Check WebView2 is installed: `reg query "HKLM\SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}" /v name`
2. Open DevTools: `ctrl+shift+i` in the Tauri window (if devtools feature is enabled)
3. Check Tauri console output for Rust panics
4. Verify Vite dev server is running on port 1420
