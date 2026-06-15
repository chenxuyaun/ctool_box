-- v001_initial.sql — AI Toolbox MVP 18 data tables + _migrations
-- file_jobs and translation_jobs deferred to future migration
-- All tables use TEXT primary key (UUID v4), ISO8601 timestamps

-- ============================================================
-- Migration version tracking
-- ============================================================
CREATE TABLE IF NOT EXISTS _migrations (
    version     INTEGER PRIMARY KEY,
    applied_at  TEXT NOT NULL DEFAULT (datetime('now'))
);

-- ============================================================
-- 1. secret_refs — Key references, never store values
-- ============================================================
CREATE TABLE IF NOT EXISTS secret_refs (
    id          TEXT PRIMARY KEY,
    alias       TEXT NOT NULL UNIQUE,
    store       TEXT NOT NULL DEFAULT 'os_keychain',
    key_name    TEXT NOT NULL,
    created_at  TEXT NOT NULL,
    updated_at  TEXT NOT NULL
);

-- ============================================================
-- 2. model_providers
-- ============================================================
CREATE TABLE IF NOT EXISTS model_providers (
    id          TEXT PRIMARY KEY,
    name        TEXT NOT NULL,
    kind        TEXT NOT NULL CHECK (kind IN (
                    'openai', 'claude', 'gemini', 'ollama',
                    'openrouter', 'custom'
                )),
    base_url    TEXT NOT NULL DEFAULT '',
    enabled     INTEGER NOT NULL DEFAULT 1,
    created_at  TEXT NOT NULL,
    updated_at  TEXT NOT NULL
);

-- ============================================================
-- 3. model_configs
-- ============================================================
CREATE TABLE IF NOT EXISTS model_configs (
    id                  TEXT PRIMARY KEY,
    provider_id         TEXT NOT NULL REFERENCES model_providers(id) ON DELETE CASCADE,
    name                TEXT NOT NULL,
    model_id            TEXT NOT NULL,
    api_key_ref_id      TEXT REFERENCES secret_refs(id) ON DELETE SET NULL,
    context_length      INTEGER NOT NULL DEFAULT 8192,
    default_temperature REAL NOT NULL DEFAULT 0.7,
    price_note          TEXT NOT NULL DEFAULT '',
    enabled             INTEGER NOT NULL DEFAULT 1,
    created_at          TEXT NOT NULL,
    updated_at          TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_model_configs_provider ON model_configs(provider_id);

-- ============================================================
-- 4. prompt_templates
-- ============================================================
CREATE TABLE IF NOT EXISTS prompt_templates (
    id              TEXT PRIMARY KEY,
    name            TEXT NOT NULL,
    category        TEXT NOT NULL DEFAULT 'general',
    body            TEXT NOT NULL,
    variables       TEXT NOT NULL DEFAULT '[]',
    favorite        INTEGER NOT NULL DEFAULT 0,
    version         TEXT NOT NULL DEFAULT '1.0.0',
    bound_skill_id  TEXT REFERENCES skills(id) ON DELETE SET NULL,
    bound_agent_id  TEXT REFERENCES agents(id) ON DELETE SET NULL,
    created_at      TEXT NOT NULL,
    updated_at      TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_prompt_templates_category ON prompt_templates(category);

-- ============================================================
-- 5. skills
-- ============================================================
CREATE TABLE IF NOT EXISTS skills (
    id               TEXT PRIMARY KEY,
    name             TEXT NOT NULL,
    description      TEXT NOT NULL DEFAULT '',
    trigger_scenario TEXT NOT NULL DEFAULT '',
    input_schema     TEXT NOT NULL DEFAULT '{}',
    depends_tools    TEXT NOT NULL DEFAULT '[]',
    version          TEXT NOT NULL DEFAULT '1.0.0',
    enabled          INTEGER NOT NULL DEFAULT 1,
    created_at       TEXT NOT NULL,
    updated_at       TEXT NOT NULL
);

-- 6. skill_steps
CREATE TABLE IF NOT EXISTS skill_steps (
    id          TEXT PRIMARY KEY,
    skill_id    TEXT NOT NULL REFERENCES skills(id) ON DELETE CASCADE,
    order_index INTEGER NOT NULL,
    kind        TEXT NOT NULL CHECK (kind IN (
                    'text_input', 'file_read', 'text_process',
                    'model_call', 'prompt_template', 'condition',
                    'loop', 'output', 'sub_skill_call'
                )),
    config      TEXT NOT NULL DEFAULT '{}',
    created_at  TEXT NOT NULL,
    updated_at  TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_skill_steps_skill ON skill_steps(skill_id, order_index);

-- 7. skill_test_cases
CREATE TABLE IF NOT EXISTS skill_test_cases (
    id          TEXT PRIMARY KEY,
    skill_id    TEXT NOT NULL REFERENCES skills(id) ON DELETE CASCADE,
    name        TEXT NOT NULL,
    input       TEXT NOT NULL DEFAULT '{}',
    expected    TEXT NOT NULL DEFAULT '{}',
    created_at  TEXT NOT NULL,
    updated_at  TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_skill_test_cases_skill ON skill_test_cases(skill_id);

-- ============================================================
-- 8. agents
-- ============================================================
CREATE TABLE IF NOT EXISTS agents (
    id               TEXT PRIMARY KEY,
    name             TEXT NOT NULL,
    role             TEXT NOT NULL DEFAULT '',
    system_prompt    TEXT NOT NULL DEFAULT '',
    allowed_tools    TEXT NOT NULL DEFAULT '[]',
    permission_scope TEXT NOT NULL DEFAULT '{}',
    memory_config    TEXT NOT NULL DEFAULT '{}',
    strategy         TEXT NOT NULL DEFAULT '{}',
    enabled          INTEGER NOT NULL DEFAULT 1,
    created_at       TEXT NOT NULL,
    updated_at       TEXT NOT NULL
);

-- 9. agent_tool_permissions
CREATE TABLE IF NOT EXISTS agent_tool_permissions (
    id              TEXT PRIMARY KEY,
    agent_id        TEXT NOT NULL REFERENCES agents(id) ON DELETE CASCADE,
    capability      TEXT NOT NULL CHECK (capability IN (
                        'fs.read', 'fs.write', 'network',
                        'model.call', 'clipboard', 'shell'
                    )),
    allowed         INTEGER NOT NULL DEFAULT 0,
    require_confirm INTEGER NOT NULL DEFAULT 0,
    created_at      TEXT NOT NULL,
    updated_at      TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_agent_perms_agent ON agent_tool_permissions(agent_id);

-- ============================================================
-- 10. workflows
-- ============================================================
CREATE TABLE IF NOT EXISTS workflows (
    id          TEXT PRIMARY KEY,
    name        TEXT NOT NULL,
    description TEXT NOT NULL DEFAULT '',
    layout      TEXT NOT NULL DEFAULT 'list' CHECK (layout IN ('list', 'graph')),
    version     TEXT NOT NULL DEFAULT '1.0.0',
    created_at  TEXT NOT NULL,
    updated_at  TEXT NOT NULL
);

-- 11. workflow_nodes
CREATE TABLE IF NOT EXISTS workflow_nodes (
    id              TEXT PRIMARY KEY,
    workflow_id     TEXT NOT NULL REFERENCES workflows(id) ON DELETE CASCADE,
    order_index     INTEGER NOT NULL,
    type            TEXT NOT NULL CHECK (type IN (
                        'text_input', 'prompt_template', 'skill_call',
                        'agent_call', 'model_call', 'output',
                        'file_read', 'text_process', 'translate',
                        'condition', 'loop', 'export'
                    )),
    config          TEXT NOT NULL DEFAULT '{}',
    next_on_success TEXT,
    next_on_failure TEXT,
    created_at      TEXT NOT NULL,
    updated_at      TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_workflow_nodes_wf ON workflow_nodes(workflow_id, order_index);

-- ============================================================
-- 12. workflow_runs
-- ============================================================
CREATE TABLE IF NOT EXISTS workflow_runs (
    id              TEXT PRIMARY KEY,
    workflow_id     TEXT NOT NULL REFERENCES workflows(id) ON DELETE CASCADE,
    status          TEXT NOT NULL DEFAULT 'pending'
                    CHECK (status IN ('pending','running','completed','failed','cancelled')),
    input           TEXT NOT NULL DEFAULT '{}',
    output          TEXT NOT NULL DEFAULT '{}',
    error           TEXT,
    started_at      TEXT,
    ended_at        TEXT,
    duration_ms     INTEGER,
    token_in        INTEGER,
    token_out       INTEGER,
    cost            REAL,
    created_at      TEXT NOT NULL,
    updated_at      TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_workflow_runs_wf ON workflow_runs(workflow_id);
CREATE INDEX IF NOT EXISTS idx_workflow_runs_status ON workflow_runs(status);
CREATE INDEX IF NOT EXISTS idx_workflow_runs_started ON workflow_runs(started_at);

-- 13. workflow_run_steps
CREATE TABLE IF NOT EXISTS workflow_run_steps (
    id              TEXT PRIMARY KEY,
    run_id          TEXT NOT NULL REFERENCES workflow_runs(id) ON DELETE CASCADE,
    node_id         TEXT NOT NULL,
    order_index     INTEGER NOT NULL,
    status          TEXT NOT NULL DEFAULT 'pending'
                    CHECK (status IN ('pending','running','completed','failed','skipped','cancelled')),
    input           TEXT NOT NULL DEFAULT '{}',
    output          TEXT NOT NULL DEFAULT '{}',
    error           TEXT,
    duration_ms     INTEGER,
    created_at      TEXT NOT NULL,
    updated_at      TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_workflow_run_steps_run ON workflow_run_steps(run_id, order_index);

-- 14. run_step_logs (append-only)
CREATE TABLE IF NOT EXISTS run_step_logs (
    id              INTEGER PRIMARY KEY AUTOINCREMENT,
    run_step_id     TEXT NOT NULL REFERENCES workflow_run_steps(id) ON DELETE CASCADE,
    seq             INTEGER NOT NULL,
    level           TEXT NOT NULL DEFAULT 'info' CHECK (level IN ('info','warn','error','debug')),
    source          TEXT NOT NULL DEFAULT 'engine' CHECK (source IN ('engine','model','user','system')),
    message         TEXT NOT NULL,
    data            TEXT,
    created_at      TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_run_step_logs_step ON run_step_logs(run_step_id, seq);

-- ============================================================
-- 15. plugin_manifests
-- ============================================================
CREATE TABLE IF NOT EXISTS plugin_manifests (
    id              TEXT PRIMARY KEY,
    name            TEXT NOT NULL,
    version         TEXT NOT NULL DEFAULT '1.0.0',
    description     TEXT NOT NULL DEFAULT '',
    permissions     TEXT NOT NULL DEFAULT '[]',
    entry           TEXT NOT NULL DEFAULT '',
    settings_schema TEXT NOT NULL DEFAULT '{}',
    builtin         INTEGER NOT NULL DEFAULT 0,
    enabled         INTEGER NOT NULL DEFAULT 1,
    created_at      TEXT NOT NULL,
    updated_at      TEXT NOT NULL
);

-- 16. plugin_permissions
CREATE TABLE IF NOT EXISTS plugin_permissions (
    id          TEXT PRIMARY KEY,
    plugin_id   TEXT NOT NULL REFERENCES plugin_manifests(id) ON DELETE CASCADE,
    capability  TEXT NOT NULL CHECK (capability IN (
                    'fileRead', 'fileWrite', 'network', 'modelCall', 'shell', 'clipboard'
                )),
    granted     INTEGER NOT NULL DEFAULT 0,
    created_at  TEXT NOT NULL,
    updated_at  TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_plugin_perms_plugin ON plugin_permissions(plugin_id);

-- ============================================================
-- 17. app_settings (Key-Value)
-- ============================================================
CREATE TABLE IF NOT EXISTS app_settings (
    key         TEXT PRIMARY KEY,
    value       TEXT NOT NULL DEFAULT '{}',
    updated_at  TEXT NOT NULL
);

-- ============================================================
-- 18. audit_logs (immutable append-only)
-- ============================================================
CREATE TABLE IF NOT EXISTS audit_logs (
    id          TEXT PRIMARY KEY,
    actor       TEXT NOT NULL,
    action      TEXT NOT NULL,
    capability  TEXT NOT NULL,
    target      TEXT NOT NULL DEFAULT '',
    result      TEXT NOT NULL CHECK (result IN (
                    'allowed','denied','confirmed','started','completed','cancelled','error'
                )),
    detail      TEXT NOT NULL DEFAULT '{}',
    created_at  TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_audit_logs_actor ON audit_logs(actor);
CREATE INDEX IF NOT EXISTS idx_audit_logs_action ON audit_logs(action);
CREATE INDEX IF NOT EXISTS idx_audit_logs_created ON audit_logs(created_at);
