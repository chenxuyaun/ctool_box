# Plugin Manifest Specification

> AI Toolbox v0.1.0 — last updated 2026-06-15

## Overview

Plugins extend AI Toolbox with additional capabilities. Each plugin declares its identity, required permissions, entry point, and settings schema in a manifest.

## Manifest Structure

```json
{
  "id": "builtin.file-converter",
  "name": "File Converter",
  "version": "1.0.0",
  "description": "Converts files between common formats",
  "permissions": [
    {"capability": "fileRead", "reason": "Read source files for conversion", "required": true},
    {"capability": "fileWrite", "reason": "Write converted output files", "required": true}
  ],
  "entry": "",
  "settingsSchema": {
    "type": "object",
    "properties": {
      "maxFileSizeMb": {"type": "number", "default": 50},
      "outputFormat": {"type": "string", "enum": ["pdf", "docx", "txt"]}
    }
  },
  "builtin": true,
  "enabled": true
}
```

## Fields

| Field | Type | Required | Description |
|-------|------|----------|-------------|
| `id` | string | Yes | Unique identifier, e.g. `builtin.file-converter` |
| `name` | string | Yes | Display name |
| `version` | string | Yes | Semantic version |
| `description` | string | Yes | Human-readable description |
| `permissions` | array | Yes | List of required capabilities with reasons |
| `entry` | string | Yes | Relative path to plugin entry file. Empty for built-in plugins (compiled into Rust). |
| `settingsSchema` | object | Yes | JSON Schema for the plugin's settings panel |
| `builtin` | boolean | Yes | `true` = built-in (compiled with app), `false` = third-party |
| `enabled` | boolean | Yes | Whether the plugin is active |

### Optional Fields

| Field | Type | Description |
|-------|------|-------------|
| `icon` | string | Path to plugin icon |
| `homepage` | string | Project homepage URL |
| `minAppVersion` | string | Minimum AI Toolbox version required |

## Plugin Capabilities

Plugins declare required capabilities using these identifiers:

| Plugin Capability | Maps to System Capabilities | Description |
|-------------------|---------------------------|-------------|
| `fileRead` | `fs.read` | Read files within authorized workspace |
| `fileWrite` | `fs.write` | Write files within authorized workspace |
| `network` | `network` | Make network requests |
| `modelCall` | `model.call` | Invoke AI model providers |
| `shell` | `shell` | Execute shell commands (default denied) |
| `clipboard` | `clipboard` | Read/write system clipboard |

## Built-in vs Third-Party Plugins

| Dimension | Built-in | Third-Party |
|-----------|----------|-------------|
| Storage | `src-tauri/src/plugins/builtin/` | `%APPDATA%/ai-toolbox/plugins/` |
| `builtin` flag | `true` | `false` |
| `entry` field | `""` (empty — compiled in) | Relative path to entry file |
| Loading | At compile time | At runtime (future: WASM/sidecar) |
| Permission approval | Default-granted | User approves on install |
| Updates | With app updates | Independent |
| Signature verification | None (trusted) | Required (future) |

## MVP Implementation (v0.1.0)

- Plugin manifests are stored in the `plugin_manifests` SQLite table.
- On first launch, one built-in plugin ("Built-in: File Reader") is seeded.
- The Plugins page displays the list with permission badges.
- Plugin permissions are mapped to system capabilities for display.
- No plugin execution or third-party loading is implemented.

## Future (v0.5+)

- WASM sandbox for third-party plugin execution
- Plugin settings panel rendered from `settingsSchema`
- Runtime capability enforcement via `permissions::guard`
- Plugin install/uninstall with user-facing permission grant flow
- Digital signature verification for third-party plugins
