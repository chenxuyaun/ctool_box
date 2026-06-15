# Security Model

> AI Toolbox v0.1.0 MVP — last updated 2026-06-15

## Current Capability State

```
capabilities/default.json:
{
  "permissions": ["core:default"]
}
```

**No shell, file system, or network permissions are declared.** Custom Tauri commands are registered via `invoke_handler` and are callable through the default IPC channel. This is the MVP posture — not the final security boundary.

## Why shell/fs/network are closed

| Capability | Risk | MVP Policy |
|-----------|------|------------|
| `shell` | Arbitrary command execution, system compromise | **Denied**. No `shell:*` permission. `permissions::guard.rs` denies shell by policy. |
| `fs.write` | Unauthorized file modification or deletion | **Denied**. No `fs:*` permission. Future file tools will operate within a user-authorized workspace directory only. |
| `fs.read` | Unauthorized file access | **Denied** (when via plugin). Future: workspace-scoped with audit. |
| `network` | Data exfiltration, unauthorized API calls | **Denied** at capability level. Future model providers will make HTTP calls from Rust (not webview), with audit trail. |

These capabilities will be introduced one at a time, with:
1. Explicit per-command Tauri capability declarations
2. Application-layer `permissions::guard` checks
3. User confirmation for high-risk operations
4. Audit log entries for every operation
5. Scope restrictions (allowed paths, allowed domains, max file sizes)

## Secret Storage: SecretRef + keyring

### Design

- API keys and other secrets are stored in **Windows Credential Manager** via the `keyring` Rust crate.
- The SQLite database stores only a **`SecretRef`** — a row containing:
  - `alias`: human-friendly label ("openai-main")
  - `store`: `os_keychain` (default), `env`, or `file`
  - `key_name`: the keyring entry name ("ai-toolbox/openai-api-key")
- **The actual secret value is never written to SQLite, never serialized to JSON, and never sent to the frontend.**

### Frontend interaction

- Frontend sees only `SecretRef` objects (alias, store type, key name).
- Frontend can create/delete refs, but never reads the secret value.
- When a model call is needed, the frontend passes a `model_config_id` (which references a `secret_ref_id`). The Rust backend resolves the actual key from keyring at call time.

### Future improvements

- Support for `env` store (reading from environment variables) for CI/testing.
- Support for `file` store (encrypted file) for portability.
- Key rotation and expiration metadata on `SecretRef`.

## Permission Guard (Two-Layer Defense)

| Layer | Location | Responsibility |
|-------|----------|---------------|
| Tauri capability ACL | `capabilities/default.json` | Whether a command/plugin can be invoked at all |
| Application guard | `permissions/guard.rs` | Whether the specific actor (user/agent/plugin) has the capability + whether confirmation is required |

### Confirmation Flow (for high-risk operations in future)

1. Command handler calls `permissions::guard::check_capability(actor, capability, action, target)`
2. Guard returns `Ok(Some(ConfirmationToken))` (needs approval) or `Ok(None)` (auto-allowed) or `Err(...)` (denied)
3. If confirmation required, a `confirm-required` Tauri event is emitted to the frontend
4. Frontend shows a confirmation dialog with `actor`, `action`, `capability`, `target`, and detail
5. User approves/denies → frontend calls `confirm_respond(token_id, approved)`
6. Guard validates: token exists, not expired, not consumed → marks consumed → allows/denies
7. Audit log entry is written regardless of outcome

### ConfirmationToken (anti-replay)

Each token contains: `id`, `actor`, `action`, `capability`, `target`, `args_hash` (SHA256 of serialized arguments), `nonce`, `issued_at`, `expires_at` (60s TTL), `consumed` flag. Tokens are single-use and validated on each `confirm_respond` call.

## CRUD Audit Log — Current Limitations

**MVP (v0.1.0):** Audit log entries are written when mock engines run (skill.run, agent.run, workflow.run). CRUD operations (create/update/delete of providers, configs, prompts, skills, agents, workflows, settings) do **not** currently write audit entries.

**v0.2 goal:** Every CRUD mutation will write an audit entry with `action = "{entity}.create|update|delete"`, `result = completed|denied|error`, and relevant detail (entity id, changed fields summary).

The audit_logs table schema already supports all 7 result states (`allowed`, `denied`, `confirmed`, `started`, `completed`, `cancelled`, `error`) and the `AuditRepo` is implemented. Adding CRUD audit is a matter of calling `AuditRepo::insert()` in each command handler — not a schema change.

## Future Permission Requirements

| Feature | New Capabilities Needed | Additional Controls |
|---------|----------------------|-------------------|
| Real model provider (HTTP) | `network` (scoped to provider base URLs) | Domain allowlist per provider; audit every call with token count |
| File tools | `fs.read`, `fs.write` (workspace-scoped) | Workspace root directory; path traversal prevention; file size limits |
| Third-party plugins | `plugin.exec` (WASM or sidecar) | Sandbox per plugin; capability declaration in manifest; user approval on install; signature verification |
| Shell commands (agent tool) | `shell` (whitelist only) | Command allowlist per agent; confirmation required every time; full command logging |
| Clipboard access | `clipboard` | Confirmation required on first access per session |
