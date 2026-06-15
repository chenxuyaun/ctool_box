# Windows Development Environment Setup

> AI Toolbox v0.1.0 — last updated 2026-06-15

## Prerequisites

### Required

| Tool | Minimum Version | Verify |
|------|----------------|--------|
| Windows 10 or 11 (x64) | 10.0.19041+ | `winver` |
| Node.js | 18+ | `node --version` |
| pnpm | 9+ | `pnpm --version` |
| Rust | 1.75+ | `rustc --version` |
| Git | 2.40+ | `git --version` |
| Visual Studio Build Tools | 2022 (MSVC) | `where cl` (or install) |
| WebView2 Runtime | Evergreen | Pre-installed on Win11; see below for Win10 |

### Install Commands (PowerShell as Administrator)

```powershell
# Node.js (via winget)
winget install OpenJS.NodeJS.LTS

# pnpm
npm install -g pnpm

# Rust
winget install Rustlang.Rustup
rustup default stable

# Visual Studio Build Tools (for C++ linker)
winget install Microsoft.VisualStudio.2022.BuildTools --override "--add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"

# WebView2 Runtime (Windows 10 only; Windows 11 already has it)
winget install Microsoft.EdgeWebView2Runtime

# Git
winget install Git.Git
```

## Quick Start

```bash
# Clone (or navigate to project root)
cd ai-toolbox

# Install all dependencies
pnpm install

# Start Tauri development (opens desktop window + Vite HMR)
pnpm tauri dev

# Frontend only (browser, no Rust backend)
pnpm dev
```

## Project Verification

```bash
# All checks should pass with zero errors
pnpm typecheck      # TypeScript strict check
pnpm lint           # ESLint
pnpm build          # Vite production build
cargo check         # Rust compilation check (from src-tauri/)
cargo test          # Rust unit tests (18 tests)
cargo fmt --check   # Rust formatting
```

## Build for Distribution

```bash
pnpm tauri build
```

Produces:
- `src-tauri/target/release/ai-toolbox.exe`
- `src-tauri/target/release/bundle/msi/AI Toolbox_0.1.0_x64_en-US.msi`
- `src-tauri/target/release/bundle/nsis/AI Toolbox_0.1.0_x64-setup.exe`

## Database

On first launch, SQLite database is created automatically at:

```
%APPDATA%\ai-toolbox\ai-toolbox.db
```

Settings and all CRUD data persist across restarts. Delete the `.db` file to reset to a clean state.

## Troubleshooting

| Symptom | Likely Cause | Fix |
|---------|-------------|-----|
| `cargo check` fails with linker errors | Missing MSVC build tools | Install VS 2022 Build Tools with C++ workload |
| Tauri window is blank/white | WebView2 not installed | `winget install Microsoft.EdgeWebView2Runtime` |
| `pnpm tauri dev` fails to connect | Port 1420 in use | Kill the process or change port in `vite.config.ts` |
| `rusqlite` fails to compile | Missing `bundled` feature | Already set in `Cargo.toml`; if custom build, ensure `bundled` is enabled |
| `keyring` fails at runtime | Windows Credential Manager unavailable | Fallback to `env` or `file` store in `SecretRef.store` |
