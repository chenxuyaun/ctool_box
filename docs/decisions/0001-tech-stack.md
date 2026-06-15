# ADR 0001: Technology Stack

- **Date**: 2026-06-15
- **Status**: Accepted
- **Deciders**: Architecture phase (Phase 1)

## Context

We need a technology stack for a Windows desktop AI toolbox application that must:
- Run locally on Windows (future: macOS/Linux)
- Integrate AI model providers, file tools, skills, agents, workflows
- Store data persistently with a strong security model
- Be extensible via a plugin system
- Be reproducible and testable

## Decision

| Layer | Choice | Rationale |
|-------|--------|----------|
| Desktop framework | **Tauri 2** | Smaller binary than Electron; Rust backend; native WebView2 on Windows; strong security ACL |
| Frontend | **React 19 + TypeScript (strict) + Vite 6** | Mature ecosystem; strict TS catches errors at compile time; Vite is fast with good Tauri integration |
| UI | **Tailwind CSS 4** | Utility-first; zero-runtime; works well in WebView2; avoids heavy component library lock-in |
| State | **Zustand 5** | Minimal boilerplate; per-feature stores; no provider wrappers needed |
| Backend | **Rust (Tauri commands)** | All business logic in Rust for security, performance, and audit enforcement |
| Database | **SQLite 3 via `rusqlite` (bundled)** | Zero system dependency (bundled compilation); WAL mode; single file in `%APPDATA%` |
| ORM layer | **Custom Repository trait** | Not bound to `rusqlite`; testable; trait isolates future DB migration |
| Migration | **Custom `_migrations` table** (ADR 0002) | Avoids `user_version` limitations; human-readable; audit-friendly |
| Secret storage | **Windows Credential Manager via `keyring`** | API keys never touch SQLite or frontend; DB stores only `SecretRef` references |
| Package manager | **pnpm** | Fast, strict, workspace-ready |
| Testing | **Vitest + Playwright (frontend), cargo test (Rust)** | Standard choices; vitest is Vite-native |
| Code quality | **ESLint 9 + Prettier** | Flat config; TypeScript-aware rules |

## Alternatives Considered

| Rejected | Why |
|----------|-----|
| Electron | Larger binary; less strict security model; Node.js in renderer |
| tauri-plugin-sql | SQL runs in webview; weaker permission/audit centralization |
| SeaORM / Diesel | Heavier compile times; Windows setup friction; overkill for single-user desktop |
| stronghold (Tauri) | Requires master password UX; `keyring` is simpler and Windows-native |
| Redux / Jotai | More boilerplate than Zustand for this use case |
| `user_version` for migrations | Single integer, no history; see ADR 0002 |

## Consequences

- **Positive**: Thin binary (~11MB release .exe + ~3-4MB installer). All Rust logic is type-safe and testable. Frontend is pure TypeScript with zero Node.js backend processes.
- **Negative**: `rusqlite` bundled compilation adds ~30s to clean builds. `keyring` requires Windows Credential Manager. WebView2 must be present on the target machine (pre-installed on Win11).
- **Risk**: Tauri 2's per-command permission system is still maturing. Currently using `core:default` with `invoke_handler` registration; will need refinement before opening third-party plugin capabilities.
