# AI Toolbox — 完整设计规范 v1.0

> 状态：草案，待用户确认
> 日期：2026-06-15
> 目标：在写任何一行项目代码前，定稿所有核心协议、类型和架构决策

---

## 目录

1. [项目目录结构（精确到文件名）](#1-项目目录结构精确到文件名)
2. [SQLite 完整 DDL](#2-sqlite-完整-ddl)
3. [TypeScript 类型定义](#3-typescript-类型定义)
4. [Rust 领域模型](#4-rust-领域模型)
5. [Workflow 节点协议](#5-workflow-节点协议)
6. [Skill 协议](#6-skill-协议)
7. [Agent 协议](#7-agent-协议)
8. [Plugin Manifest 协议](#8-plugin-manifest-协议)
9. [ModelProvider 接口](#9-modelprovider-接口)
10. [安全执行流程时序](#10-安全执行流程时序)

---

## 1. 项目目录结构（精确到文件名）

```
ai-toolbox/
│
├── README.md
├── .gitignore
├── .prettierrc
├── .eslintrc.cjs
├── tsconfig.json                    # strict: true, path aliases
├── tsconfig.node.json               # Vite/Node tooling
├── vite.config.ts
├── tailwind.config.ts
├── postcss.config.cjs
├── index.html                       # Vite entry HTML
├── package.json                     # name: "ai-toolbox", pnpm workspace
├── pnpm-lock.yaml
├── .env.example                     # 模板，不含真实密钥
│
├── src/                             # ═══ React 前端 ═══
│   ├── main.tsx                     # ReactDOM.createRoot 入口
│   ├── App.tsx                      # 路由 + AppLayout
│   │
│   ├── app/
│   │   ├── router.tsx               # react-router 路由表（11 页面）
│   │   ├── AppLayout.tsx            # Sidebar + Navbar + <Outlet/>
│   │   ├── Sidebar.tsx              # 导航侧边栏（分组 + 折叠）
│   │   ├── Navbar.tsx               # 顶栏（面包屑、快捷操作）
│   │   └── ThemeProvider.tsx        # 暗色/亮色主题切换
│   │
│   ├── components/                  # 通用 UI 组件
│   │   ├── DataTable.tsx
│   │   ├── FormDialog.tsx
│   │   ├── ConfirmDialog.tsx
│   │   ├── EmptyState.tsx
│   │   ├── StatusBadge.tsx
│   │   ├── CodeBlock.tsx
│   │   ├── JsonEditor.tsx
│   │   ├── VariablePreview.tsx
│   │   ├── StepTimeline.tsx
│   │   ├── RunLogViewer.tsx
│   │   └── PageHeader.tsx
│   │
│   ├── features/                    # 按功能域拆分
│   │   ├── dashboard/
│   │   │   ├── DashboardPage.tsx
│   │   │   ├── components/
│   │   │   │   ├── FeatureCards.tsx
│   │   │   │   └── RecentRunsList.tsx
│   │   │   └── hooks/
│   │   │       └── useDashboardData.ts
│   │   │
│   │   ├── file-tools/
│   │   │   ├── FileToolsPage.tsx
│   │   │   ├── components/
│   │   │   │   ├── FileDropZone.tsx
│   │   │   │   ├── FileJobList.tsx
│   │   │   │   └── FileJobDetail.tsx
│   │   │   └── hooks/
│   │   │       └── useFileJobs.ts
│   │   │
│   │   ├── translator/
│   │   │   ├── TranslatorPage.tsx
│   │   │   ├── components/
│   │   │   │   ├── TextTranslationPanel.tsx
│   │   │   │   ├── FileTranslationPanel.tsx
│   │   │   │   ├── GlossaryEditor.tsx
│   │   │   │   └── ModelComparisonView.tsx
│   │   │   └── hooks/
│   │   │       └── useTranslation.ts
│   │   │
│   │   ├── skills/
│   │   │   ├── SkillsPage.tsx
│   │   │   ├── components/
│   │   │   │   ├── SkillList.tsx
│   │   │   │   ├── SkillEditor.tsx
│   │   │   │   ├── SkillStepEditor.tsx
│   │   │   │   ├── SkillTestRunner.tsx
│   │   │   │   └── SkillTestResult.tsx
│   │   │   └── hooks/
│   │   │       └── useSkills.ts
│   │   │
│   │   ├── agents/
│   │   │   ├── AgentsPage.tsx
│   │   │   ├── components/
│   │   │   │   ├── AgentList.tsx
│   │   │   │   ├── AgentEditor.tsx
│   │   │   │   ├── AgentPermissionGrid.tsx
│   │   │   │   ├── AgentTestRunner.tsx
│   │   │   │   └── AgentTestResult.tsx
│   │   │   └── hooks/
│   │   │       └── useAgents.ts
│   │   │
│   │   ├── workflows/
│   │   │   ├── WorkflowsPage.tsx
│   │   │   ├── components/
│   │   │   │   ├── WorkflowList.tsx
│   │   │   │   ├── WorkflowEditor.tsx
│   │   │   │   ├── WorkflowStepList.tsx
│   │   │   │   ├── WorkflowStepCard.tsx
│   │   │   │   ├── WorkflowRunViewer.tsx
│   │   │   │   └── WorkflowStepLog.tsx
│   │   │   └── hooks/
│   │   │       └── useWorkflows.ts
│   │   │
│   │   ├── prompts/
│   │   │   ├── PromptsPage.tsx
│   │   │   ├── components/
│   │   │   │   ├── PromptList.tsx
│   │   │   │   ├── PromptEditor.tsx
│   │   │   │   ├── VariableTag.tsx
│   │   │   │   └── PromptPreview.tsx
│   │   │   └── hooks/
│   │   │       └── usePrompts.ts
│   │   │
│   │   ├── models/
│   │   │   ├── ModelsPage.tsx
│   │   │   ├── components/
│   │   │   │   ├── ModelProviderList.tsx
│   │   │   │   ├── ModelProviderEditor.tsx
│   │   │   │   ├── ModelConfigList.tsx
│   │   │   │   ├── ModelConfigEditor.tsx
│   │   │   │   └── ApiKeyInput.tsx
│   │   │   └── hooks/
│   │   │       └── useModels.ts
│   │   │
│   │   ├── plugins/
│   │   │   ├── PluginsPage.tsx
│   │   │   ├── components/
│   │   │   │   ├── PluginList.tsx
│   │   │   │   ├── PluginDetail.tsx
│   │   │   │   └── PluginPermissionBadge.tsx
│   │   │   └── hooks/
│   │   │       └── usePlugins.ts
│   │   │
│   │   ├── settings/
│   │   │   ├── SettingsPage.tsx
│   │   │   ├── components/
│   │   │   │   ├── GeneralSettings.tsx
│   │   │   │   ├── SecuritySettings.tsx
│   │   │   │   └── LogRetentionSettings.tsx
│   │   │   └── hooks/
│   │   │       └── useSettings.ts
│   │   │
│   │   └── run-logs/
│   │       ├── RunLogsPage.tsx
│   │       ├── components/
│   │       │   ├── RunLogList.tsx
│   │       │   ├── RunLogDetail.tsx
│   │       │   └── RunLogFilter.tsx
│   │       └── hooks/
│   │           └── useRunLogs.ts
│   │
│   ├── lib/                         # 前端基础设施（纯客户端，零编排逻辑）
│   │   ├── api/                     # Tauri invoke() 类型化封装（前端 → 后端的唯一入口）
│   │   │   ├── client.ts            # invoke() 包装器，统一错误处理
│   │   │   ├── models.ts            # model_providers / model_configs / secret_refs
│   │   │   ├── prompts.ts           # prompt_templates CRUD
│   │   │   ├── skills.ts            # skills CRUD + test 触发
│   │   │   ├── agents.ts            # agents CRUD + test 触发
│   │   │   ├── workflows.ts         # workflows CRUD + run 触发
│   │   │   ├── file-tools.ts        # file_jobs 发起 + 状态查询
│   │   │   ├── translator.ts        # translation_jobs 发起 + 状态查询
│   │   │   ├── plugins.ts           # plugins 列表 + manifest 读取
│   │   │   └── settings.ts          # app_settings 读写
│   │   │
│   │   ├── events/                  # Tauri event/channel 订阅层（Rust → 前端实时推送）
│   │   │   ├── bus.ts               # listen() / listenToChannel() 封装
│   │   │   ├── run-events.ts        # workflow/skill/agent 运行事件类型 + 订阅
│   │   │   └── notification.ts      # 系统通知事件
│   │   │
│   │   ├── logger/                  # 前端日志 → 转发后端落库
│   │   │   └── index.ts
│   │   │
│   │   └── permissions/             # 前端权限门控（纯 UI 层：按钮禁用/确认弹窗）
│   │       └── guard.ts
│   │
│   ├── store/                       # Zustand 状态管理（按功能域拆分）
│   │   ├── dashboard-store.ts
│   │   ├── file-tools-store.ts
│   │   ├── translator-store.ts
│   │   ├── skills-store.ts
│   │   ├── agents-store.ts
│   │   ├── workflows-store.ts
│   │   ├── prompts-store.ts
│   │   ├── models-store.ts
│   │   ├── plugins-store.ts
│   │   ├── settings-store.ts
│   │   └── run-logs-store.ts
│   │
│   ├── types/                       # 领域类型（与 Rust 镜像，单一事实来源）
│   │   ├── domain.ts                # 19 个核心实体类型
│   │   ├── api.ts                   # Command 入参 / 出参类型
│   │   ├── events.ts                # Tauri event payload 类型
│   │   ├── workflow.ts              # Workflow 节点协议类型
│   │   ├── skill.ts                 # Skill 协议类型
│   │   ├── agent.ts                 # Agent 协议类型
│   │   ├── plugin.ts                # Plugin manifest 类型
│   │   ├── model-provider.ts        # ModelProvider 协议类型
│   │   ├── permission.ts            # Capability 枚举
│   │   └── common.ts                # Timestamp, UUID, Page, Filter 等
│   │
│   └── styles/
│       ├── globals.css              # @tailwind base/components/utilities
│       └── theme.css                # CSS 变量（暗色/亮色）
│
├── src-tauri/                       # ═══ Rust 后端 ═══
│   ├── Cargo.toml                   # [dependencies] tauri 2, rusqlite, keyring, ...
│   ├── tauri.conf.json              # Tauri 配置（窗口、权限、bundle）
│   ├── build.rs
│   │
│   ├── capabilities/                # Tauri 2 ACL（前端可调用的 command 白名单）
│   │   └── default.json
│   │
│   ├── src/
│   │   ├── main.rs                  # fn main() — 初始化 DB、注册 commands、加载插件
│   │   ├── lib.rs                   # 模块声明、共享状态 AppState
│   │   │
│   │   ├── commands/                # Tauri #[command] 薄处理器
│   │   │   ├── mod.rs
│   │   │   ├── models.rs
│   │   │   ├── prompts.rs
│   │   │   ├── skills.rs
│   │   │   ├── agents.rs
│   │   │   ├── workflows.rs
│   │   │   ├── file_tools.rs
│   │   │   ├── translator.rs
│   │   │   ├── plugins.rs
│   │   │   ├── settings.rs
│   │   │   └── secrets.rs
│   │   │
│   │   ├── services/                # 应用服务层（编排 logic）
│   │   │   ├── mod.rs
│   │   │   ├── skill_service.rs
│   │   │   ├── agent_service.rs
│   │   │   ├── workflow_service.rs
│   │   │   ├── file_service.rs
│   │   │   ├── translation_service.rs
│   │   │   └── model_gateway.rs     # 模型调用统一网关
│   │   │
│   │   ├── engines/                 # ⚡ 权威执行引擎（Rust 侧唯一执行层）
│   │   │   ├── mod.rs
│   │   │   ├── skill_engine.rs      # Skill 步骤解释器
│   │   │   ├── agent_engine.rs      # Agent 对话/工具调用循环
│   │   │   └── workflow_engine.rs   # Workflow DAG 执行器
│   │   │
│   │   ├── domain/                  # 领域类型（纯数据，零依赖）
│   │   │   ├── mod.rs
│   │   │   ├── model_provider.rs
│   │   │   ├── model_config.rs
│   │   │   ├── prompt_template.rs
│   │   │   ├── skill.rs
│   │   │   ├── agent.rs
│   │   │   ├── workflow.rs
│   │   │   ├── plugin.rs
│   │   │   ├── file_job.rs
│   │   │   ├── translation_job.rs
│   │   │   ├── app_setting.rs
│   │   │   ├── secret_ref.rs
│   │   │   ├── audit_log.rs
│   │   │   ├── permission.rs
│   │   │   └── common.rs
│   │   │
│   │   ├── db/                      # 数据库层
│   │   │   ├── mod.rs               # 连接池初始化（WAL + foreign_keys + busy_timeout）
│   │   │   ├── migrations/          # SQL 迁移脚本
│   │   │   │   ├── mod.rs
│   │   │   │   └── v001_initial.rs
│   │   │   └── repository/          # Repository trait 实现
│   │   │       ├── mod.rs
│   │   │       ├── base.rs          # Repository<T, Id> 泛型 trait
│   │   │       ├── model_repo.rs
│   │   │       ├── prompt_repo.rs
│   │   │       ├── skill_repo.rs
│   │   │       ├── agent_repo.rs
│   │   │       ├── workflow_repo.rs
│   │   │       ├── run_repo.rs
│   │   │       ├── plugin_repo.rs
│   │   │       ├── file_job_repo.rs
│   │   │       ├── translation_job_repo.rs
│   │   │       ├── setting_repo.rs
│   │   │       └── audit_repo.rs
│   │   │
│   │   ├── model_providers/         # ModelProvider trait + 实现
│   │   │   ├── mod.rs
│   │   │   ├── provider.rs          # ModelProvider trait 定义
│   │   │   ├── types.rs             # ChatRequest / ChatResponse / ModelEvent
│   │   │   ├── mock.rs              # MockProvider（MVP 用）
│   │   │   └── openai_compat.rs     # OpenAI 兼容 Provider（占位）
│   │   │
│   │   ├── permissions/             # 权限系统
│   │   │   ├── mod.rs
│   │   │   ├── capability.rs        # Capability 枚举
│   │   │   ├── guard.rs             # 权限校验 + 确认门控
│   │   │   └── policy.rs            # 策略（哪些操作需要确认）
│   │   │
│   │   ├── security/                # 安全
│   │   │   ├── mod.rs
│   │   │   ├── secrets.rs           # keyring 集成（get/put/delete）
│   │   │   └── audit.rs             # audit_log 写入
│   │   │
│   │   ├── plugins/                 # 插件系统
│   │   │   ├── mod.rs
│   │   │   ├── registry.rs          # PluginRegistry（加载内置 manifest）
│   │   │   ├── manifest.rs          # PluginManifest 结构
│   │   │   └── builtin/             # 内置插件 manifest 目录
│   │   │       └── .gitkeep
│   │   │
│   │   ├── file_tools/              # 文件工具
│   │   │   ├── mod.rs
│   │   │   ├── readers.rs
│   │   │   └── converters.rs
│   │   │
│   │   └── logs/                    # 日志
│   │       ├── mod.rs
│   │       ├── run_log.rs           # 运行日志写入
│   │       └── tracing.rs           # tracing 配置
│   │
│   └── icons/                       # 应用图标
│       └── icon.png
│
├── tests/                           # ═══ 端到端 / 集成测试 ═══
│   ├── e2e/                         # Playwright
│   │   └── dashboard.spec.ts
│   └── integration/                 # Rust 集成测试
│       └── workflow_run.rs
│
├── docs/                            # ═══ 文档 ═══
│   ├── architecture/
│   │   ├── overview.md
│   │   └── design-spec.md           # ← 本文件
│   ├── decisions/
│   │   └── 0001-tech-stack.md
│   ├── development/
│   │   └── setup-windows.md
│   ├── plugin-system/
│   │   └── plugin-manifest.md
│   ├── skills/
│   │   └── skill-spec.md
│   ├── agents/
│   │   └── agent-spec.md
│   └── workflows/
│       └── workflow-spec.md
│
└── scripts/                         # ═══ 辅助脚本 ═══
    ├── dev.ps1                      # 启动开发环境
    └── build.ps1                    # 构建发布包
```

> **关键修正**：
> - ❌ 不存在 `frontend/lib/skill-engine/`、`frontend/lib/agent-engine/`、`frontend/lib/workflow-engine/`
> - ✅ 前端 `lib/api/` 是类型化的 `invoke()` 封装层
> - ✅ 前端 `lib/events/` 是 Tauri event 订阅层
> - ✅ 真正执行在 `src-tauri/src/engines/`
> - ✅ tauri-cli 作为本地 devDependency（`pnpm tauri dev`），不依赖全局安装

---

## 2. SQLite 完整 DDL

> 所有表统一约定：
> - `id`：TEXT PRIMARY KEY，UUID v4
> - `created_at` / `updated_at`：TEXT NOT NULL，ISO8601 UTC
> - JSON 列仅用于可变/扩展数据，高频查询字段必须列化并建索引
> - 外键约束 ON DELETE CASCADE / SET NULL 按语义选择

```sql
-- ============================================================
-- 迁移版本控制
-- ============================================================
CREATE TABLE IF NOT EXISTS _migrations (
    version     INTEGER PRIMARY KEY,
    applied_at  TEXT NOT NULL DEFAULT (datetime('now'))
);

-- ============================================================
-- 1. 密钥引用（只存引用，绝不存值）
-- ============================================================
CREATE TABLE IF NOT EXISTS secret_refs (
    id          TEXT PRIMARY KEY,
    alias       TEXT NOT NULL UNIQUE,            -- 用户友好的别名，如 "openai-main"
    store       TEXT NOT NULL DEFAULT 'os_keychain', -- os_keychain | env | file
    key_name    TEXT NOT NULL,                   -- keyring 中的键名
    created_at  TEXT NOT NULL,
    updated_at  TEXT NOT NULL
);

-- ============================================================
-- 2. 模型供应商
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
-- 3. 模型配置（关联供应商 + 密钥引用）
-- ============================================================
CREATE TABLE IF NOT EXISTS model_configs (
    id                  TEXT PRIMARY KEY,
    provider_id         TEXT NOT NULL REFERENCES model_providers(id) ON DELETE CASCADE,
    name                TEXT NOT NULL,
    model_id            TEXT NOT NULL,            -- 如 "gpt-4o", "claude-sonnet-4-6"
    api_key_ref_id      TEXT REFERENCES secret_refs(id) ON DELETE SET NULL,
    context_length      INTEGER NOT NULL DEFAULT 8192,
    default_temperature REAL NOT NULL DEFAULT 0.7,
    price_note          TEXT NOT NULL DEFAULT '', -- "$0.15/1M input tokens"
    enabled             INTEGER NOT NULL DEFAULT 1,
    created_at          TEXT NOT NULL,
    updated_at          TEXT NOT NULL
);
CREATE INDEX idx_model_configs_provider ON model_configs(provider_id);

-- ============================================================
-- 4. Prompt 模板
-- ============================================================
CREATE TABLE IF NOT EXISTS prompt_templates (
    id              TEXT PRIMARY KEY,
    name            TEXT NOT NULL,
    category        TEXT NOT NULL DEFAULT 'general',
    body            TEXT NOT NULL,                -- 含 {{variable}} 占位符
    variables       TEXT NOT NULL DEFAULT '[]',   -- JSON: ["grade","topic","language"]
    favorite        INTEGER NOT NULL DEFAULT 0,
    version         TEXT NOT NULL DEFAULT '1.0.0',
    bound_skill_id  TEXT REFERENCES skills(id) ON DELETE SET NULL,
    bound_agent_id  TEXT REFERENCES agents(id) ON DELETE SET NULL,
    created_at      TEXT NOT NULL,
    updated_at      TEXT NOT NULL
);
CREATE INDEX idx_prompt_templates_category ON prompt_templates(category);
CREATE INDEX idx_prompt_templates_favorite ON prompt_templates(favorite);

-- ============================================================
-- 5. Skills
-- ============================================================
CREATE TABLE IF NOT EXISTS skills (
    id              TEXT PRIMARY KEY,
    name            TEXT NOT NULL,
    description     TEXT NOT NULL DEFAULT '',
    trigger_scenario TEXT NOT NULL DEFAULT '',    -- 触发场景描述
    input_schema    TEXT NOT NULL DEFAULT '{}',   -- JSON Schema
    depends_tools   TEXT NOT NULL DEFAULT '[]',   -- JSON: ["file_read","model_call"]
    version         TEXT NOT NULL DEFAULT '1.0.0',
    enabled         INTEGER NOT NULL DEFAULT 1,
    created_at      TEXT NOT NULL,
    updated_at      TEXT NOT NULL
);

-- 6. Skill 步骤
CREATE TABLE IF NOT EXISTS skill_steps (
    id          TEXT PRIMARY KEY,
    skill_id    TEXT NOT NULL REFERENCES skills(id) ON DELETE CASCADE,
    order_index INTEGER NOT NULL,
    kind        TEXT NOT NULL CHECK (kind IN (
                    'text_input', 'file_read', 'text_process',
                    'model_call', 'prompt_template', 'condition',
                    'loop', 'output', 'sub_skill_call'
                )),
    config      TEXT NOT NULL DEFAULT '{}',       -- JSON，按 kind 不同结构
    created_at  TEXT NOT NULL,
    updated_at  TEXT NOT NULL
);
CREATE INDEX idx_skill_steps_skill ON skill_steps(skill_id, order_index);

-- 7. Skill 测试用例
CREATE TABLE IF NOT EXISTS skill_test_cases (
    id          TEXT PRIMARY KEY,
    skill_id    TEXT NOT NULL REFERENCES skills(id) ON DELETE CASCADE,
    name        TEXT NOT NULL,
    input       TEXT NOT NULL DEFAULT '{}',       -- JSON
    expected    TEXT NOT NULL DEFAULT '{}',       -- JSON（预期输出/断言）
    created_at  TEXT NOT NULL,
    updated_at  TEXT NOT NULL
);
CREATE INDEX idx_skill_test_cases_skill ON skill_test_cases(skill_id);

-- ============================================================
-- 8. Agents
-- ============================================================
CREATE TABLE IF NOT EXISTS agents (
    id                TEXT PRIMARY KEY,
    name              TEXT NOT NULL,
    role              TEXT NOT NULL DEFAULT '',
    system_prompt     TEXT NOT NULL DEFAULT '',
    allowed_tools     TEXT NOT NULL DEFAULT '[]',     -- JSON: ["file_read","model_call","web_search"]
    permission_scope  TEXT NOT NULL DEFAULT '{}',     -- JSON: {capability: scope}
    memory_config     TEXT NOT NULL DEFAULT '{}',     -- JSON: {type, max_turns, persist}
    strategy          TEXT NOT NULL DEFAULT '{}',     -- JSON: {max_retries, timeout_ms, stop_condition}
    enabled           INTEGER NOT NULL DEFAULT 1,
    created_at        TEXT NOT NULL,
    updated_at        TEXT NOT NULL
);

-- 9. Agent 工具权限明细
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
CREATE INDEX idx_agent_perms_agent ON agent_tool_permissions(agent_id);

-- ============================================================
-- 10. Workflows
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

-- 11. Workflow 节点
CREATE TABLE IF NOT EXISTS workflow_nodes (
    id              TEXT PRIMARY KEY,
    workflow_id     TEXT NOT NULL REFERENCES workflows(id) ON DELETE CASCADE,
    order_index     INTEGER NOT NULL,
    type            TEXT NOT NULL CHECK (type IN (
                        'text_input', 'prompt_template', 'skill_call',
                        'agent_call', 'model_call', 'output',
                        -- 未来扩展:
                        'file_read', 'text_process', 'translate',
                        'condition', 'loop', 'export'
                    )),
    config          TEXT NOT NULL DEFAULT '{}',   -- JSON，按 type 不同结构
    next_on_success TEXT,                         -- 分支：成功后的节点 id
    next_on_failure TEXT,                         -- 分支：失败后的节点 id
    created_at      TEXT NOT NULL,
    updated_at      TEXT NOT NULL
);
CREATE INDEX idx_workflow_nodes_wf ON workflow_nodes(workflow_id, order_index);

-- ============================================================
-- 12. Workflow 运行记录
-- ============================================================
CREATE TABLE IF NOT EXISTS workflow_runs (
    id              TEXT PRIMARY KEY,
    workflow_id     TEXT NOT NULL REFERENCES workflows(id) ON DELETE CASCADE,
    status          TEXT NOT NULL DEFAULT 'pending'
                    CHECK (status IN ('pending','running','completed','failed','cancelled')),
    input           TEXT NOT NULL DEFAULT '{}',   -- JSON
    output          TEXT NOT NULL DEFAULT '{}',   -- JSON
    error           TEXT,                         -- 顶层错误信息
    started_at      TEXT,
    ended_at        TEXT,
    duration_ms     INTEGER,
    token_in        INTEGER,                      -- 占位：输入 token 数
    token_out       INTEGER,                      -- 占位：输出 token 数
    cost            REAL,                         -- 占位：费用估算
    created_at      TEXT NOT NULL,
    updated_at      TEXT NOT NULL
);
CREATE INDEX idx_workflow_runs_wf ON workflow_runs(workflow_id);
CREATE INDEX idx_workflow_runs_status ON workflow_runs(status);
CREATE INDEX idx_workflow_runs_started ON workflow_runs(started_at);

-- 13. Workflow 运行步骤记录
CREATE TABLE IF NOT EXISTS workflow_run_steps (
    id              TEXT PRIMARY KEY,
    run_id          TEXT NOT NULL REFERENCES workflow_runs(id) ON DELETE CASCADE,
    node_id         TEXT NOT NULL,
    order_index     INTEGER NOT NULL,
    status          TEXT NOT NULL DEFAULT 'pending'
                    CHECK (status IN ('pending','running','completed','failed','skipped','cancelled')),
    input           TEXT NOT NULL DEFAULT '{}',   -- JSON
    output          TEXT NOT NULL DEFAULT '{}',   -- JSON
    error           TEXT,
    duration_ms     INTEGER,
    created_at      TEXT NOT NULL,
    updated_at      TEXT NOT NULL
);
CREATE INDEX idx_workflow_run_steps_run ON workflow_run_steps(run_id, order_index);

-- 13a. 运行步骤日志（仅追加，不可变 — 解决 JSON 数组重写问题）
CREATE TABLE IF NOT EXISTS run_step_logs (
    id              INTEGER PRIMARY KEY AUTOINCREMENT,
    run_step_id     TEXT NOT NULL REFERENCES workflow_run_steps(id) ON DELETE CASCADE,
    seq             INTEGER NOT NULL,            -- 步内递增序号
    level           TEXT NOT NULL DEFAULT 'info' CHECK (level IN ('info','warn','error','debug')),
    source          TEXT NOT NULL DEFAULT 'engine' CHECK (source IN ('engine','model','user','system')),
    message         TEXT NOT NULL,
    data            TEXT,                         -- JSON: 可选的附加数据
    created_at      TEXT NOT NULL
);
CREATE INDEX idx_run_step_logs_step ON run_step_logs(run_step_id, seq);

-- ============================================================
-- 14. 插件清单
-- ============================================================
CREATE TABLE IF NOT EXISTS plugin_manifests (
    id              TEXT PRIMARY KEY,
    name            TEXT NOT NULL,
    version         TEXT NOT NULL DEFAULT '1.0.0',
    description     TEXT NOT NULL DEFAULT '',
    permissions     TEXT NOT NULL DEFAULT '[]',   -- JSON: ["fileRead","fileWrite","network",...]
    entry           TEXT NOT NULL DEFAULT '',     -- 入口文件路径（内置插件为空）
    settings_schema TEXT NOT NULL DEFAULT '{}',   -- JSON Schema
    builtin         INTEGER NOT NULL DEFAULT 0,   -- 0=第三方, 1=内置
    enabled         INTEGER NOT NULL DEFAULT 1,
    created_at      TEXT NOT NULL,
    updated_at      TEXT NOT NULL
);

-- 15. 插件权限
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
CREATE INDEX idx_plugin_perms_plugin ON plugin_permissions(plugin_id);

-- ============================================================
-- 16. 文件处理任务 [MVP 延迟 — 表结构预留，不进入 v001 迁移]
--    理由：workflow_runs + workflow_run_steps 已可承载通用执行历史
--    Phase 2 仅定义 TS/Rust 类型和占位 UI，不创建此表
-- ============================================================
-- CREATE TABLE IF NOT EXISTS file_jobs (
--     ... 表定义保留供未来迁移使用 ...
-- );

-- ============================================================
-- 18. 应用设置（Key-Value）
-- ============================================================
CREATE TABLE IF NOT EXISTS app_settings (
    key         TEXT PRIMARY KEY,
    value       TEXT NOT NULL DEFAULT '{}',       -- JSON
    updated_at  TEXT NOT NULL
);

-- ============================================================
-- 19. 审计日志（不可变，仅追加）
-- ============================================================
CREATE TABLE IF NOT EXISTS audit_logs (
    id          TEXT PRIMARY KEY,
    actor       TEXT NOT NULL,                    -- "user" | "agent:<id>" | "plugin:<id>" | "system"
    action      TEXT NOT NULL,                    -- "model.call" | "fs.write" | "skill.run" | ...
    capability  TEXT NOT NULL,
    target      TEXT NOT NULL DEFAULT '',         -- 操作对象标识
    result      TEXT NOT NULL CHECK (result IN (
                    'allowed','denied','confirmed','started','completed','cancelled','error'
                )),
    detail      TEXT NOT NULL DEFAULT '{}',       -- JSON: 审计快照
    created_at  TEXT NOT NULL
);
CREATE INDEX idx_audit_logs_actor ON audit_logs(actor);
CREATE INDEX idx_audit_logs_action ON audit_logs(action);
CREATE INDEX idx_audit_logs_created ON audit_logs(created_at);

-- ============================================================
-- 初始化 pragma（连接时执行）
-- ============================================================
-- PRAGMA journal_mode=WAL;
-- PRAGMA foreign_keys=ON;
-- PRAGMA busy_timeout=5000;
```

---

## 3. TypeScript 类型定义

```typescript
// ============================================================
// src/types/common.ts — 通用类型
// ============================================================

/** ISO8601 UTC 时间戳 */
export type Timestamp = string;

/** UUID v4 */
export type Uuid = string;

/** 分页参数 */
export interface Page {
  offset: number;
  limit: number;
}

/** 分页结果 */
export interface Paginated<T> {
  items: T[];
  total: number;
}

/** 基础实体（所有核心对象必需） */
export interface BaseEntity {
  id: Uuid;
  createdAt: Timestamp;
  updatedAt: Timestamp;
}

// ============================================================
// src/types/permission.ts — 权限枚举
// ============================================================

export enum Capability {
  FsRead = 'fs.read',
  FsWrite = 'fs.write',
  Network = 'network',
  ModelCall = 'model.call',
  Clipboard = 'clipboard',
  Shell = 'shell',
}

/** 高危能力集合 — 当这些能力被请求时，默认要求用户确认 */
export const HIGH_RISK_CAPABILITIES: Capability[] = [
  Capability.FsWrite,
  Capability.Network,
  Capability.Shell,
];

export enum RiskLevel {
  Low = 'low',       // 自动放行
  Medium = 'medium', // 可配置确认
  High = 'high',     // 每次强制确认
}

// ============================================================
// src/types/domain.ts — 19 个核心实体（与 DB 表对应）
// ============================================================

export interface SecretRef extends BaseEntity {
  alias: string;
  store: 'os_keychain' | 'env' | 'file';
  keyName: string;
}

export interface ModelProvider extends BaseEntity {
  name: string;
  kind: 'openai' | 'claude' | 'gemini' | 'ollama' | 'openrouter' | 'custom';
  baseUrl: string;
  enabled: boolean;
}

export interface ModelConfig extends BaseEntity {
  providerId: Uuid;
  name: string;
  modelId: string;
  apiKeyRefId: Uuid | null;
  contextLength: number;
  defaultTemperature: number;
  priceNote: string;
  enabled: boolean;
}

export interface PromptTemplate extends BaseEntity {
  name: string;
  category: string;
  body: string;                         // 含 {{variable}}
  variables: string[];                  // JSON column
  favorite: boolean;
  version: string;
  boundSkillId: Uuid | null;
  boundAgentId: Uuid | null;
}

export interface Skill extends BaseEntity {
  name: string;
  description: string;
  triggerScenario: string;
  inputSchema: Record<string, unknown>; // JSON Schema
  dependsTools: string[];
  version: string;
  enabled: boolean;
  steps?: SkillStep[];
  testCases?: SkillTestCase[];
}

export interface SkillStep extends BaseEntity {
  skillId: Uuid;
  orderIndex: number;
  kind: SkillStepKind;
  config: Record<string, unknown>;
}

export type SkillStepKind =
  | 'text_input'
  | 'file_read'
  | 'text_process'
  | 'model_call'
  | 'prompt_template'
  | 'condition'
  | 'loop'
  | 'output'
  | 'sub_skill_call';

export interface SkillTestCase extends BaseEntity {
  skillId: Uuid;
  name: string;
  input: Record<string, unknown>;
  expected: Record<string, unknown>;
}

export interface Agent extends BaseEntity {
  name: string;
  role: string;
  systemPrompt: string;
  allowedTools: string[];
  permissionScope: AgentPermissionScope;
  memoryConfig: AgentMemoryConfig;
  strategy: AgentStrategy;
  enabled: boolean;
}

export interface AgentPermissionScope {
  [capability: string]: 'none' | 'sandbox' | 'workspace' | 'full';
}

export interface AgentMemoryConfig {
  type: 'none' | 'sliding_window' | 'summary' | 'vector';
  maxTurns: number;
  persist: boolean;
}

export interface AgentStrategy {
  maxRetries: number;
  timeoutMs: number;
  stopCondition: string;
}

export interface AgentToolPermission extends BaseEntity {
  agentId: Uuid;
  capability: Capability;
  allowed: boolean;
  requireConfirm: boolean;
}

export interface Workflow extends BaseEntity {
  name: string;
  description: string;
  layout: 'list' | 'graph';
  version: string;
  nodes?: WorkflowNode[];
}

export interface WorkflowNode extends BaseEntity {
  workflowId: Uuid;
  orderIndex: number;
  type: WorkflowNodeType;
  config: Record<string, unknown>;
  nextOnSuccess: Uuid | null;
  nextOnFailure: Uuid | null;
}

export type WorkflowNodeType =
  | 'text_input' | 'prompt_template' | 'skill_call'
  | 'agent_call' | 'model_call' | 'output'
  | 'file_read' | 'text_process' | 'translate'
  | 'condition' | 'loop' | 'export';

export interface WorkflowRun extends BaseEntity {
  workflowId: Uuid;
  status: RunStatus;
  input: Record<string, unknown>;
  output: Record<string, unknown>;
  error: string | null;
  startedAt: Timestamp | null;
  endedAt: Timestamp | null;
  durationMs: number | null;
  tokenIn: number | null;
  tokenOut: number | null;
  cost: number | null;
  steps?: WorkflowRunStep[];
}

export type RunStatus =
  | 'pending' | 'running' | 'completed' | 'failed' | 'cancelled' | 'skipped';

export interface WorkflowRunStep extends BaseEntity {
  runId: Uuid;
  nodeId: Uuid;
  orderIndex: number;
  status: RunStatus;
  input: Record<string, unknown>;
  output: Record<string, unknown>;
  logs: StepLogEntry[];
  error: string | null;
  durationMs: number | null;
}

export interface StepLogEntry {
  timestamp: Timestamp;
  level: 'info' | 'warn' | 'error' | 'debug';
  message: string;
  data?: Record<string, unknown>;
}

export interface PluginManifest extends BaseEntity {
  name: string;
  version: string;
  description: string;
  permissions: PluginPermissionDecl[];
  entry: string;
  settingsSchema: Record<string, unknown>;
  builtin: boolean;
  enabled: boolean;
}

export type PluginPermissionDecl =
  | 'fileRead' | 'fileWrite' | 'network' | 'modelCall' | 'shell' | 'clipboard';

export interface PluginPermission extends BaseEntity {
  pluginId: Uuid;
  capability: PluginPermissionDecl;
  granted: boolean;
}

export interface FileJob extends BaseEntity {
  kind: 'read' | 'convert' | 'compress' | 'ocr' | 'batch';
  sourcePaths: string[];
  targetPath: string | null;
  status: RunStatus;
  result: Record<string, unknown> | null;
  error: string | null;
}

export interface TranslationJob extends BaseEntity {
  mode: 'text' | 'file';
  sourceLang: string;
  targetLang: string;
  glossaryId: Uuid | null;
  modelConfigId: Uuid | null;
  status: RunStatus;
  inputRef: Record<string, unknown> | null;
  outputRef: Record<string, unknown> | null;
  error: string | null;
}

export interface AppSetting extends Pick<BaseEntity, 'updatedAt'> {
  key: string;
  value: Record<string, unknown>;
}

export interface AuditLog extends Pick<BaseEntity, 'id' | 'createdAt'> {
  actor: string;
  action: string;
  capability: string;
  target: string;
  result: 'allowed' | 'denied' | 'confirmed' | 'error';
  detail: Record<string, unknown>;
}
```

---

## 4. Rust 领域模型

> 原则：
> - 与 TypeScript 类型保持字段名和语义一致
> - 使用 `serde::{Serialize, Deserialize}` 支持 IPC 序列化
> - 使用 `uuid::Uuid`、`chrono::DateTime<Utc>` 作为基础类型
> - JSON 字段用 `serde_json::Value` 承载可变结构，Tauri command 边界自动序列化

```rust
// ============================================================
// src-tauri/src/domain/common.rs
// ============================================================

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

pub type Timestamp = DateTime<Utc>;

/// 所有核心实体的基础字段
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BaseFields {
    pub id: Uuid,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

/// 运行状态
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum RunStatus {
    Pending,
    Running,
    Completed,
    Failed,
    Cancelled,
    Skipped,     // 对应 workflow_run_steps 的 skipped 状态
}

/// 分页参数
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Page {
    pub offset: i64,
    pub limit: i64,
}

/// 分页结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Paginated<T> {
    pub items: Vec<T>,
    pub total: i64,
}

// ============================================================
// src-tauri/src/domain/permission.rs
// ============================================================

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum Capability {
    #[serde(rename = "fs.read")]
    FsRead,
    #[serde(rename = "fs.write")]
    FsWrite,
    Network,
    #[serde(rename = "model.call")]
    ModelCall,
    Clipboard,
    Shell,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RiskLevel {
    Low,
    Medium,
    High,
}

impl Capability {
    pub fn risk_level(&self) -> RiskLevel {
        match self {
            Capability::FsRead => RiskLevel::Low,
            Capability::FsWrite | Capability::Network | Capability::ModelCall | Capability::Clipboard => RiskLevel::Medium,
            Capability::Shell => RiskLevel::High,
        }
    }
}

// ============================================================
// src-tauri/src/domain/model_provider.rs
// ============================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProviderKind {
    OpenAI,
    Claude,
    Gemini,
    Ollama,
    OpenRouter,
    Custom,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelProvider {
    #[serde(flatten)]
    pub base: BaseFields,
    pub name: String,
    pub kind: ProviderKind,
    pub base_url: String,
    pub enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelConfig {
    #[serde(flatten)]
    pub base: BaseFields,
    pub provider_id: Uuid,
    pub name: String,
    pub model_id: String,
    pub api_key_ref_id: Option<Uuid>,
    pub context_length: i64,
    pub default_temperature: f64,
    pub price_note: String,
    pub enabled: bool,
}

// ============================================================
// src-tauri/src/domain/prompt_template.rs
// ============================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PromptTemplate {
    #[serde(flatten)]
    pub base: BaseFields,
    pub name: String,
    pub category: String,
    pub body: String,
    pub variables: Vec<String>,           // serde_json::Value → Vec<String>
    pub favorite: bool,
    pub version: String,
    pub bound_skill_id: Option<Uuid>,
    pub bound_agent_id: Option<Uuid>,
}

// ============================================================
// src-tauri/src/domain/skill.rs
// ============================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Skill {
    #[serde(flatten)]
    pub base: BaseFields,
    pub name: String,
    pub description: String,
    pub trigger_scenario: String,
    pub input_schema: serde_json::Value,
    pub depends_tools: Vec<String>,
    pub version: String,
    pub enabled: bool,
    // 关联（非 DB 列，查询时填充）
    #[serde(skip_serializing_if = "Option::is_none")]
    pub steps: Option<Vec<SkillStep>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub test_cases: Option<Vec<SkillTestCase>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SkillStepKind {
    TextInput,
    FileRead,
    TextProcess,
    ModelCall,
    PromptTemplate,
    Condition,
    Loop,
    Output,
    SubSkillCall,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SkillStep {
    #[serde(flatten)]
    pub base: BaseFields,
    pub skill_id: Uuid,
    pub order_index: i32,
    pub kind: SkillStepKind,
    pub config: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SkillTestCase {
    #[serde(flatten)]
    pub base: BaseFields,
    pub skill_id: Uuid,
    pub name: String,
    pub input: serde_json::Value,
    pub expected: serde_json::Value,
}

// ============================================================
// src-tauri/src/domain/agent.rs
// ============================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Agent {
    #[serde(flatten)]
    pub base: BaseFields,
    pub name: String,
    pub role: String,
    pub system_prompt: String,
    pub allowed_tools: Vec<String>,
    pub permission_scope: AgentPermissionScope,
    pub memory_config: AgentMemoryConfig,
    pub strategy: AgentStrategy,
    pub enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentPermissionScope {
    #[serde(flatten)]
    pub capabilities: std::collections::HashMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MemoryType {
    None,
    SlidingWindow,
    Summary,
    Vector,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentMemoryConfig {
    #[serde(rename = "type")]
    pub memory_type: MemoryType,
    pub max_turns: i32,
    pub persist: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentStrategy {
    pub max_retries: i32,
    pub timeout_ms: i64,
    pub stop_condition: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentToolPermission {
    #[serde(flatten)]
    pub base: BaseFields,
    pub agent_id: Uuid,
    pub capability: Capability,
    pub allowed: bool,
    pub require_confirm: bool,
}

// ============================================================
// src-tauri/src/domain/workflow.rs
// ============================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WorkflowLayout {
    List,
    Graph,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Workflow {
    #[serde(flatten)]
    pub base: BaseFields,
    pub name: String,
    pub description: String,
    pub layout: WorkflowLayout,
    pub version: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nodes: Option<Vec<WorkflowNode>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WorkflowNodeType {
    TextInput,
    PromptTemplate,
    SkillCall,
    AgentCall,
    ModelCall,
    Output,
    // 未来扩展
    FileRead,
    TextProcess,
    Translate,
    Condition,
    Loop,
    Export,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkflowNode {
    #[serde(flatten)]
    pub base: BaseFields,
    pub workflow_id: Uuid,
    pub order_index: i32,
    #[serde(rename = "type")]
    pub node_type: WorkflowNodeType,
    pub config: serde_json::Value,
    pub next_on_success: Option<Uuid>,
    pub next_on_failure: Option<Uuid>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkflowRun {
    #[serde(flatten)]
    pub base: BaseFields,
    pub workflow_id: Uuid,
    pub status: RunStatus,
    pub input: serde_json::Value,
    pub output: serde_json::Value,
    pub error: Option<String>,
    pub started_at: Option<Timestamp>,
    pub ended_at: Option<Timestamp>,
    pub duration_ms: Option<i64>,
    pub token_in: Option<i64>,
    pub token_out: Option<i64>,
    pub cost: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkflowRunStep {
    #[serde(flatten)]
    pub base: BaseFields,
    pub run_id: Uuid,
    pub node_id: Uuid,
    pub order_index: i32,
    pub status: RunStatus,
    pub input: serde_json::Value,
    pub output: serde_json::Value,
    pub logs: Vec<StepLogEntry>,
    pub error: Option<String>,
    pub duration_ms: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StepLogEntry {
    pub timestamp: Timestamp,
    pub level: LogLevel,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LogLevel {
    Info,
    Warn,
    Error,
    Debug,
}

// ============================================================
// src-tauri/src/domain/plugin.rs
// ============================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum PluginPermissionDecl {
    FileRead,
    FileWrite,
    Network,
    ModelCall,
    Shell,
    Clipboard,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginManifest {
    #[serde(flatten)]
    pub base: BaseFields,
    pub name: String,
    pub version: String,
    pub description: String,
    pub permissions: Vec<PluginPermissionDecl>,
    pub entry: String,
    pub settings_schema: serde_json::Value,
    pub builtin: bool,
    pub enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginPermission {
    #[serde(flatten)]
    pub base: BaseFields,
    pub plugin_id: Uuid,
    pub capability: PluginPermissionDecl,
    pub granted: bool,
}

// ============================================================
// src-tauri/src/domain/file_job.rs
// ============================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FileJobKind {
    Read,
    Convert,
    Compress,
    Ocr,
    Batch,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileJob {
    #[serde(flatten)]
    pub base: BaseFields,
    pub kind: FileJobKind,
    pub source_paths: Vec<String>,
    pub target_path: Option<String>,
    pub status: RunStatus,
    pub result: Option<serde_json::Value>,
    pub error: Option<String>,
}

// ============================================================
// src-tauri/src/domain/translation_job.rs
// ============================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TranslationMode {
    Text,
    File,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TranslationJob {
    #[serde(flatten)]
    pub base: BaseFields,
    pub mode: TranslationMode,
    pub source_lang: String,
    pub target_lang: String,
    pub glossary_id: Option<Uuid>,
    pub model_config_id: Option<Uuid>,
    pub status: RunStatus,
    pub input_ref: Option<serde_json::Value>,
    pub output_ref: Option<serde_json::Value>,
    pub error: Option<String>,
}

// ============================================================
// src-tauri/src/domain/secret_ref.rs
// ============================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SecretStore {
    OsKeychain,
    Env,
    File,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecretRef {
    #[serde(flatten)]
    pub base: BaseFields,
    pub alias: String,
    pub store: SecretStore,
    pub key_name: String,
}

// ============================================================
// src-tauri/src/domain/app_setting.rs
// ============================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppSetting {
    pub key: String,
    pub value: serde_json::Value,
    pub updated_at: Timestamp,
}

// ============================================================
// src-tauri/src/domain/audit_log.rs
// ============================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AuditResult {
    Allowed,
    Denied,
    Confirmed,
    Error,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditLog {
    pub id: Uuid,
    pub actor: String,
    pub action: String,
    pub capability: String,
    pub target: String,
    pub result: AuditResult,
    pub detail: serde_json::Value,
    pub created_at: Timestamp,
}
```

---

## 5. Workflow 节点协议

### 5.1 MVP 节点类型（6 种）

#### 5.1.1 `text_input` — 文本输入

```typescript
// config
interface TextInputConfig {
  label: string;             // 输入框标签
  placeholder?: string;      // 占位文字
  defaultValue?: string;     // 默认值
  required: boolean;         // 是否必填
  multiline: boolean;        // 是否多行
}

// 运行时 input（由用户/上游提供）
interface TextInputInput {
  value: string;
}

// 运行时 output
interface TextInputOutput {
  value: string;
}
```

#### 5.1.2 `prompt_template` — Prompt 模板渲染

```typescript
interface PromptTemplateConfig {
  promptTemplateId: string;  // 引用已保存的 prompt 模板 UUID
  variableOverrides?: Record<string, string>; // 变量覆盖值
}

interface PromptTemplateInput {
  variables: Record<string, string>; // 来自上下文/上游的变量值
}

interface PromptTemplateOutput {
  renderedPrompt: string;    // 变量替换后的完整 prompt
}
```

#### 5.1.3 `model_call` — 模型调用

```typescript
interface ModelCallConfig {
  modelConfigId: string;     // 引用已配置的模型 UUID
  temperature?: number;
  maxTokens?: number;
  inputMapping: string;      // 从哪个上游节点取 prompt（节点 UUID 或 "$context.prompt"）
}

interface ModelCallInput {
  messages: ChatMessage[];   // 或直接传 prompt 文本
}

interface ModelCallOutput {
  text: string;
  usage?: { inputTokens: number; outputTokens: number };
  finishReason?: string;
}
```

#### 5.1.4 `skill_call` — Skill 调用

```typescript
interface SkillCallConfig {
  skillId: string;           // 引用已注册的 skill UUID
  inputMapping: Record<string, string>; // skill 输入参数 ← 上下文映射
  timeoutMs?: number;
}

interface SkillCallInput {
  [param: string]: unknown;  // skill 输入参数值
}

interface SkillCallOutput {
  success: boolean;
  result: Record<string, unknown>;
  stepLogs: WorkflowRunStep[];
}
```

#### 5.1.5 `agent_call` — Agent 调用

```typescript
interface AgentCallConfig {
  agentId: string;           // 引用已注册的 agent UUID
  taskDescription: string;   // 任务描述（可用 {{variable}}）
  maxTurns?: number;
  timeoutMs?: number;
}

interface AgentCallInput {
  task: string;              // 渲染后的任务描述
  context?: Record<string, unknown>;
}

interface AgentCallOutput {
  success: boolean;
  result: Record<string, unknown>;
  conversationHistory: ChatMessage[];
  toolCalls: ToolCallRecord[];
}
```

#### 5.1.6 `output` — 输出汇总

```typescript
interface OutputConfig {
  format: 'json' | 'text' | 'markdown';  // 输出格式
  template?: string;         // 输出模板（用 {{node.xxx.output}} 引用上游）
  collectFrom?: string[];    // 要汇总的上游节点 UUID 列表
}

interface OutputInput {
  [nodeId: string]: unknown; // 上游节点输出
}

interface OutputOutput {
  formatted: string | Record<string, unknown>;
}
```

### 5.2 错误结构

```typescript
interface WorkflowError {
  code: string;              // 错误码，如 "MODEL_TIMEOUT", "SKILL_STEP_FAILED", "PERMISSION_DENIED"
  message: string;           // 人类可读描述
  nodeId?: string;           // 出错的节点 UUID
  stepIndex?: number;        // 出错步骤索引
  retryable: boolean;        // 是否可重试
  detail?: Record<string, unknown>; // 额外上下文
}

// 标准错误码枚举
type ErrorCode =
  | 'PERMISSION_DENIED'
  | 'MODEL_TIMEOUT'
  | 'MODEL_RATE_LIMITED'
  | 'MODEL_AUTH_ERROR'
  | 'MODEL_INVALID_RESPONSE'
  | 'SKILL_NOT_FOUND'
  | 'AGENT_NOT_FOUND'
  | 'SKILL_STEP_FAILED'
  | 'AGENT_TOOL_DENIED'
  | 'NODE_INPUT_MISSING'
  | 'NODE_CONFIG_INVALID'
  | 'WORKFLOW_CANCELLED'
  | 'INTERNAL_ERROR';
```

### 5.3 Run Step 日志结构

```typescript
// 每个 step 产生的日志条目
interface StepLogEntry {
  timestamp: string;         // ISO8601
  level: 'info' | 'warn' | 'error' | 'debug';
  source: 'engine' | 'model' | 'user' | 'system';
  message: string;
  data?: Record<string, unknown>;
}

// WorkflowRunStep（完整结构）
interface WorkflowRunStep {
  id: string;
  runId: string;
  nodeId: string;
  nodeType: WorkflowNodeType;
  orderIndex: number;
  status: RunStatus;
  input: Record<string, unknown>;
  output: Record<string, unknown>;
  logs: StepLogEntry[];
  error: WorkflowError | null;
  startedAt: string | null;
  endedAt: string | null;
  durationMs: number | null;
}
```

### 5.4 上下文传递模型

```typescript
// 全局 workflow context — 所有节点可读
interface WorkflowContext {
  workflowId: string;
  runId: string;
  variables: Record<string, string>;     // 用户输入 / 上游产出
  nodeOutputs: Record<string, Record<string, unknown>>; // nodeId → output
  globals: Record<string, unknown>;      // 跨节点共享状态（谨慎使用）
}

// 单步执行输入
interface StepExecutionContext {
  context: WorkflowContext;
  node: WorkflowNode;
}
```

---

## 6. Skill 协议

### 6.1 Skill Manifest（完整结构）

```typescript
interface SkillManifest {
  id: string;
  name: string;
  description: string;
  triggerScenario: string;   // "当用户上传PDF并请求翻译时"
  version: string;           // semver "1.2.0"
  inputSchema: JSONSchema;   // 输入参数 JSON Schema
  dependsTools: string[];    // ["file_read", "model_call", "file_write"]
  steps: SkillStepDef[];     // 有序步骤列表
  testCases?: SkillTestCase[];
  metadata?: {
    author?: string;
    tags?: string[];
    category?: string;
  };
}
```

### 6.2 Skill Step 类型

```typescript
interface SkillStepDef {
  id: string;
  orderIndex: number;
  kind: SkillStepKind;
  description: string;       // 人类可读的步骤说明
  config: SkillStepConfig;
  onError?: 'abort' | 'skip' | 'retry'; // 错误处理策略
  retryCount?: number;
  timeoutMs?: number;
}

type SkillStepConfig =
  | { type: 'text_input'; prompt: string }
  | { type: 'file_read'; path: string; encoding?: string }
  | { type: 'text_process'; operation: string; params: Record<string, unknown> }
  | { type: 'model_call'; modelConfigId: string; promptTemplate: string; temperature?: number }
  | { type: 'prompt_template'; templateId: string }
  | { type: 'condition'; expression: string; trueBranch: string; falseBranch: string }
  | { type: 'loop'; itemsSource: string; subSteps: SkillStepDef[]; maxIterations: number }
  | { type: 'output'; format: 'json' | 'text' }
  | { type: 'sub_skill_call'; skillId: string };
```

### 6.3 Test Case 格式

```typescript
interface SkillTestCase {
  id: string;
  name: string;
  description?: string;
  input: Record<string, unknown>;     // 测试输入
  expected: {
    status: 'completed' | 'failed';   // 预期最终状态
    outputContains?: string[];        // 输出应包含的关键词
    outputSchema?: JSONSchema;        // 输出应满足的 JSON Schema
    stepStatuses?: Record<number, 'completed' | 'failed'>; // 各步骤预期状态
  };
}
```

### 6.4 执行结果格式

```typescript
// 单次 Skill 运行结果
interface SkillRunResult {
  runId: string;
  skillId: string;
  skillName: string;
  skillVersion: string;
  status: RunStatus;
  startedAt: string;
  endedAt: string | null;
  durationMs: number;
  input: Record<string, unknown>;
  output: Record<string, unknown> | null;
  stepResults: SkillStepResult[];     // 每步执行结果
  error: WorkflowError | null;
}

interface SkillStepResult {
  stepId: string;
  orderIndex: number;
  kind: SkillStepKind;
  status: RunStatus;
  input: Record<string, unknown>;
  output: Record<string, unknown> | null;
  logs: StepLogEntry[];
  error: WorkflowError | null;
  durationMs: number;
}
```

---

## 7. Agent 协议

### 7.1 Agent Manifest（完整结构）

```typescript
interface AgentManifest {
  id: string;
  name: string;
  role: string;              // "文件整理助手"
  systemPrompt: string;      // 系统提示词（可用 {{variable}}）
  allowedTools: string[];    // ["file_read", "file_write", "model_call"]
  permissionScope: {
    [capability: string]: 'none' | 'sandbox' | 'workspace' | 'full';
  };
  memoryConfig: AgentMemoryConfig;
  strategy: AgentStrategy;
  enabled: boolean;
  metadata?: {
    author?: string;
    tags?: string[];
    requiresModel?: boolean;
    modelConfigId?: string;
  };
}
```

### 7.2 Tool Permission

```typescript
interface AgentToolPermission {
  agentId: string;
  capability: Capability;
  allowed: boolean;
  requireConfirm: boolean;
  scope?: {
    allowedPaths?: string[];          // 允许的文件路径 glob
    allowedDomains?: string[];        // 允许的网络域名
    allowedCommands?: string[];       // 允许的 shell 命令（白名单）
    maxFileSizeBytes?: number;
  };
}
```

### 7.3 Memory Config

```typescript
interface AgentMemoryConfig {
  type: 'none' | 'sliding_window' | 'summary' | 'vector';
  maxTurns: number;                    // 保留最近 N 轮对话
  persist: boolean;                    // 是否持久化到 DB
  summaryModel?: string;               // 做摘要的模型（如 type=summary）
  vectorConfig?: {
    embeddingModel: string;
    topK: number;
    similarityThreshold: number;
  };
}
```

### 7.4 Strategy

```typescript
interface AgentStrategy {
  maxRetries: number;                  // 失败最大重试次数
  timeoutMs: number;                   // 单次工具调用超时
  stopCondition: string;               // 停止条件表达式或描述
  toolCallPolicy: 'sequential' | 'parallel'; // 工具调用策略
  errorPolicy: 'abort' | 'retry' | 'skip' | 'ask_user';
}
```

### 7.5 单 Agent 测试结果

```typescript
interface AgentTestResult {
  testId: string;
  agentId: string;
  agentName: string;
  status: RunStatus;
  startedAt: string;
  endedAt: string | null;
  durationMs: number;
  testCase: AgentTestCase;
  conversation: AgentTurn[];
  toolCalls: ToolCallRecord[];
  finalOutput: string | null;
  error: WorkflowError | null;
  summary: {
    totalTurns: number;
    totalToolCalls: number;
    tokensUsed: { input: number; output: number };
    cost: number;
  };
}

interface AgentTestCase {
  userMessage: string;                 // 测试输入
  expectedBehaviors?: string[];        // 期望行为描述列表
  expectedToolCalls?: string[];        // 期望调用的工具
  maxTurns?: number;
}

interface AgentTurn {
  turnIndex: number;
  role: 'user' | 'assistant' | 'tool';
  content: string;
  timestamp: string;
  toolCalls?: ToolCallRecord[];
}

interface ToolCallRecord {
  id: string;
  toolName: string;
  input: Record<string, unknown>;
  output: Record<string, unknown> | null;
  error: string | null;
  durationMs: number;
  permissionChecked: boolean;
  permissionResult: 'allowed' | 'confirmed' | 'denied';
}
```

### 7.6 多 Agent 协作预留字段

```typescript
// 未来扩展 — 不在 MVP 实现，但类型已预定义
interface MultiAgentSession {
  sessionId: string;
  agents: MultiAgentRole[];
  coordinator: CoordinatorConfig;
  communicationMode: 'broadcast' | 'directed' | 'hierarchical';
  sharedContext: Record<string, unknown>;
  status: RunStatus;
  turns: MultiAgentTurn[];
}

interface MultiAgentRole {
  agentId: string;
  role: string;              // 在该协作中的角色
  canSpeakWhen: string;      // 发言条件表达式
  canSeeOutputFrom: string[];// 能看到哪些 agent 的输出
}

interface CoordinatorConfig {
  type: 'round_robin' | 'llm_coordinator' | 'fixed_sequence';
  maxRounds: number;
  aggregationStrategy: 'last' | 'vote' | 'llm_summary';
}

interface MultiAgentTurn {
  roundIndex: number;
  agentId: string;
  input: Record<string, unknown>;
  output: Record<string, unknown>;
  timestamp: string;
}
```

---

## 8. Plugin Manifest 协议

### 8.1 Manifest 结构

```typescript
interface PluginManifestFull {
  // 标识
  id: string;                           // 唯一 ID，如 "builtin.file-converter"
  name: string;                         // 显示名 "File Converter"
  version: string;                      // semver "1.0.0"
  description: string;

  // 权限声明（插件必须声明所需权限，未声明即拒绝）
  permissions: PluginPermission[];

  // 入口（内置插件为空字符串）
  entry: string;                        // 入口文件相对路径（第三方插件）

  // 设置
  settingsSchema: JSONSchema;           // 设置面板 JSON Schema

  // 元数据
  builtin: boolean;                     // true = 内置插件
  enabled: boolean;

  // 可选
  icon?: string;                        // 图标路径
  homepage?: string;                    // 项目主页
  minAppVersion?: string;               // 最低 App 版本要求
}

interface PluginPermission {
  capability: PluginCapability;
  reason: string;                       // 为什么需要这个权限
  required: boolean;                    // 是否必需（非必需权限用户可选关闭）
}
```

### 8.2 内置插件 vs 第三方插件

| 维度 | 内置插件 | 第三方插件 |
|------|---------|-----------|
| 存储位置 | `src-tauri/src/plugins/builtin/` | `%APPDATA%/ai-toolbox/plugins/` |
| `builtin` 字段 | `true` | `false` |
| `entry` 字段 | 空字符串 `""` | 相对路径 `"index.js"` 或 `"plugin.wasm"` |
| 加载方式 | 编译时嵌入，Rust 原生 | 运行时动态加载（未来支持 WASM/sidecar） |
| 权限审批 | 默认授予已声明权限 | 安装时用户逐项审批 |
| 更新 | 随 App 更新 | 独立更新 |
| 签名验证 | 无（信任内置） | 未来要求数字签名 |

### 8.3 插件权限 → 系统 Capability 映射

```typescript
// 插��声明的权限 → 系统 Capability 的精确映射
const PLUGIN_TO_SYSTEM_CAPABILITY: Record<PluginCapability, Capability[]> = {
  fileRead:    ['fs.read'],                // 文件读取（与写入分离粒度）
  fileWrite:   ['fs.write'],               // 文件写入
  network:     ['network'],                // 网络
  modelCall:   ['model.call'],             // 模型调用
  shell:       ['shell'],                  // Shell（默认禁用）
  clipboard:   ['clipboard'],              // 剪贴板
};

type PluginCapability = 'fileRead' | 'fileWrite' | 'network' | 'modelCall' | 'shell' | 'clipboard';

// 运行时权限检查流程：
// 1. 插件声明 plugin_capability: "fileRead"
// 2. 映射为系统 capability: [fs.read]
// 3. 权限 guard 检查：当前 plugin 的 plugin_permissions 表中是否 granted
// 4. 如果 capability 为高危（shell / fs.write），还须经用户确认
// 5. 如 plugin_permissions.scope 约束了 allowed_paths/allowed_domains，附加校验
// 6. 记录 audit_log
// 7. 允许/拒绝执行
```

---

## 9. ModelProvider 接口

### 9.1 TypeScript 侧类型（前端镜像，用于类型安全）

```typescript
// ============================================================
// 消息类型
// ============================================================

type MessageRole = 'system' | 'user' | 'assistant' | 'tool';

interface ChatMessage {
  role: MessageRole;
  content: string | ContentBlock[];    // 纯文本或多模态块
  name?: string;                       // 可选发送者名称
  toolCallId?: string;                 // tool 角色的关联 ID
}

interface ContentBlock {
  type: 'text' | 'image_url' | 'tool_use' | 'tool_result';
  text?: string;
  imageUrl?: { url: string; detail?: 'low' | 'high' | 'auto' };
  toolUse?: { id: string; name: string; input: Record<string, unknown> };
  toolResult?: { toolUseId: string; content: string };
}

// ============================================================
// 工具定义
// ============================================================

interface ToolSpec {
  type: 'function';
  function: {
    name: string;
    description: string;
    parameters: JSONSchema;
  };
}

// ============================================================
// 请求 / 响应
// ============================================================

interface ChatRequest {
  model: string;                       // provider-specific model id
  messages: ChatMessage[];
  tools?: ToolSpec[];
  temperature?: number;
  maxTokens?: number;
  stopSequences?: string[];
  responseFormat?: { type: 'text' | 'json_object' | 'json_schema'; schema?: JSONSchema };
  providerOptions?: Record<string, unknown>; // 供应商特有参数
}

interface ChatResponse {
  id: string;
  model: string;
  choices: ChatChoice[];
  usage?: TokenUsage;
  finishReason?: 'stop' | 'length' | 'tool_calls' | 'content_filter' | 'error';
}

interface ChatChoice {
  index: number;
  message: ChatMessage;
  finishReason?: string;
}

interface TokenUsage {
  inputTokens: number;
  outputTokens: number;
  cacheReadTokens?: number;
  cacheWriteTokens?: number;
}

// ============================================================
// 流式事件
// ============================================================

type ModelStreamEvent =
  | { type: 'started'; requestId: string }
  | { type: 'token_delta'; delta: string; index: number }
  | { type: 'tool_call_delta'; id: string; name?: string; arguments_delta: string }
  | { type: 'tool_call_complete'; id: string; name: string; arguments: Record<string, unknown> }
  | { type: 'usage'; usage: TokenUsage }
  | { type: 'finished'; finishReason: string }
  | { type: 'error'; code: string; message: string; retryable: boolean };

// ============================================================
// ModelProvider 抽象（TypeScript 镜像，实现仅在 Rust）
// ============================================================

interface ModelProviderInfo {
  id: string;
  kind: ProviderKind;
  capabilities: ProviderCapabilities;
}

interface ProviderCapabilities {
  supportsStreaming: boolean;
  supportsTools: boolean;
  supportsVision: boolean;
  supportsJsonMode: boolean;
  maxContextLength: number;
  maxOutputTokens: number;
}
```

### 9.2 Rust 侧 Trait（权威定义）

```rust
// ============================================================
// src-tauri/src/model_providers/provider.rs
// ============================================================

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::domain::model_provider::ProviderKind;

pub type RequestId = Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProviderCapabilities {
    pub supports_streaming: bool,
    pub supports_tools: bool,
    pub supports_vision: bool,
    pub supports_json_mode: bool,
    pub max_context_length: usize,
    pub max_output_tokens: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatRequest {
    pub model: String,
    pub messages: Vec<ChatMessage>,
    pub tools: Option<Vec<ToolSpec>>,
    pub temperature: Option<f32>,
    pub max_tokens: Option<u32>,
    pub stop_sequences: Option<Vec<String>>,
    pub response_format: Option<ResponseFormat>,
    pub provider_options: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatResponse {
    pub id: String,
    pub model: String,
    pub choices: Vec<ChatChoice>,
    pub usage: Option<TokenUsage>,
    pub finish_reason: Option<String>,
}

// 模型事件（流式 + 非流式统一）
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ModelEvent {
    Started { request_id: String },
    TokenDelta { delta: String, index: usize },
    ToolCallDelta { id: String, name: Option<String>, arguments_delta: String },
    ToolCallComplete { id: String, name: String, arguments: serde_json::Value },
    Usage { usage: TokenUsage },
    Finished { finish_reason: String },
    Error { code: String, message: String, retryable: bool },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatMessage {
    pub role: MessageRole,
    pub content: MessageContent,
    pub name: Option<String>,
    pub tool_call_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum MessageContent {
    Text(String),
    Blocks(Vec<ContentBlock>),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ContentBlock {
    Text { text: String },
    #[serde(rename = "image_url")]
    ImageUrl { image_url: ImageUrl },
    ToolUse { id: String, name: String, input: serde_json::Value },
    ToolResult { tool_use_id: String, content: String },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImageUrl {
    pub url: String,
    pub detail: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MessageRole {
    System,
    User,
    Assistant,
    Tool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolSpec {
    #[serde(rename = "type")]
    pub tool_type: String,  // "function"
    pub function: FunctionSpec,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FunctionSpec {
    pub name: String,
    pub description: String,
    pub parameters: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TokenUsage {
    pub input_tokens: u32,
    pub output_tokens: u32,
    pub cache_read_tokens: Option<u32>,
    pub cache_write_tokens: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ResponseFormat {
    Text,
    JsonObject,
    JsonSchema { schema: serde_json::Value },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatChoice {
    pub index: usize,
    pub message: ChatMessage,
    pub finish_reason: Option<String>,
}

// ════════════════════════════════════════════════════════════
// ModelProvider Trait — 所有供应商必须实现的抽象
// ════════════════════════════════════════════════════════════

/// 事件推送通道（模拟 channel sender）
pub type ModelEventSink = tokio::sync::mpsc::UnboundedSender<ModelEvent>;

#[async_trait]
pub trait ModelProvider: Send + Sync {
    /// 唯一标识
    fn id(&self) -> &str;

    /// 供应商类型
    fn kind(&self) -> ProviderKind;

    /// 能力声明
    fn capabilities(&self) -> ProviderCapabilities;

    /// 列出可用模型
    async fn list_models(&self) -> Result<Vec<ModelInfo>, ModelError>;

    /// 验证凭据
    async fn validate_credentials(
        &self,
        secret_ref: &crate::domain::secret_ref::SecretRef,
    ) -> Result<CredentialStatus, ModelError>;

    /// 非流式完成
    async fn complete(
        &self,
        req: ChatRequest,
        ctx: &RequestContext,
    ) -> Result<ChatResponse, ModelError>;

    /// 流式完成（事件经 sink 推送）
    async fn stream(
        &self,
        req: ChatRequest,
        ctx: &RequestContext,
        sink: ModelEventSink,
    ) -> Result<ChatResponseSummary, ModelError>;

    /// 取消请求
    async fn cancel(&self, request_id: RequestId) -> Result<(), ModelError>;

    /// 获取 token 价格（用于 cost 估算）
    fn pricing(&self, model: &str) -> Option<ModelPricing>;
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelInfo {
    pub id: String,
    pub name: String,
    pub context_length: usize,
    pub max_output_tokens: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RequestContext {
    pub request_id: RequestId,
    pub run_id: Option<Uuid>,
    pub timeout_ms: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatResponseSummary {
    pub id: String,
    pub finish_reason: Option<String>,
    pub usage: Option<TokenUsage>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelPricing {
    pub input_per_1k: f64,
    pub output_per_1k: f64,
    pub currency: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum CredentialStatus {
    Valid,
    Invalid { reason: String },
    Unknown,
}

#[derive(Debug, Clone, thiserror::Error)]
pub enum ModelError {
    #[error("timeout after {0}ms")]
    Timeout(u64),
    #[error("rate limited")]
    RateLimited,
    #[error("auth error: {0}")]
    AuthError(String),
    #[error("invalid response: {0}")]
    InvalidResponse(String),
    #[error("network error: {0}")]
    NetworkError(String),
    #[error("request cancelled")]
    Cancelled,
    #[error("provider error: code={code} message={message}")]
    ProviderError { code: String, message: String },
    #[error("internal error: {0}")]
    Internal(String),
}

impl ModelError {
    pub fn retryable(&self) -> bool {
        matches!(
            self,
            ModelError::Timeout(_) | ModelError::RateLimited | ModelError::NetworkError(_)
        )
    }
}
```

---

## 10. 安全执行流程时序

### 10.1 完整时序图（文本）

```
用户          前端 UI         Tauri Command     Permissions Guard    Engine            Audit/Log        密钥存储
 │              │                │                    │                 │                   │               │
 │  点击操作    │                │                    │                 │                   │               │
 │─────────────>│                │                    │                 │                   │               │
 │              │                │                    │                 │                   │               │
 │              │ invoke(        │                    │                 │                   │               │
 │              │   cmd, args)   │                    │                 │                   │               │
 │              │───────────────>│                    │                 │                   │               │
 │              │                │                    │                 │                   │               │
 │              │                │ 解析入参，         │                 │                   │               │
 │              │                │ 验证参数格式       │                 │                   │               │
 │              │                │                    │                 │                   │               │
 │              │                │ check_capability(  │                 │                   │               │
 │              │                │   actor, action)   │                 │                   │               │
 │              │                │───────────────────>│                 │                   │               │
 │              │                │                    │                 │                   │               │
 │              │                │                    │ 查找actor权限   │                   │               │
 │              │                │                    │ (user/agent/   │                   │               │
 │              │                │                    │  plugin)        │                   │               │
 │              │                │                    │                 │                   │               │
 │              │                │                    │ 判断风险等级:   │                   │               │
 │              │                │                    │ Low→放行        │                   │               │
 │              │                │                    │ Medium→查策略   │                   │               │
 │              │                │                    │ High→必须确认   │                   │               │
 │              │                │                    │                 │                   │               │
 │              │                │  返回: 需要确认    │                 │                   │               │
 │              │                │<───────────────────│                 │                   │               │
 │              │                │                    │                 │                   │               │
 │              │  [如果需要确认] │                    │                 │                   │               │
 │              │                │                    │                 │                   │               │
 │  确认弹窗    │ emit(confirm_   │                    │                 │                   │               │
 │<─────────────│  required,     │                    │                 │                   │               │
 │              │  capability,   │                    │                 │                   │               │
 │              │  detail)       │                    │                 │                   │               │
 │              │                │                    │                 │                   │               │
 │  用户点击    │                │                    │                 │                   │               │
 │  "确认"      │                │                    │                 │                   │               │
 │─────────────>│                │                    │                 │                   │               │
 │              │                │                    │                 │                   │               │
 │              │ confirm(       │                    │                 │                   │               │
 │              │   request_id)  │                    │                 │                   │               │
 │              │───────────────>│                    │                 │                   │               │
 │              │                │                    │                 │                   │               │
 │              │                │ 记录audit:         │                 │                   │               │
 │              │                │ action=confirmed   │                 │                   │               │
 │              │                │────────────────────────────────────────────────────────────────>│               │
 │              │                │                    │                 │         log/audit          │               │
 │              │                │                    │                 │                   │               │
 │              │                │                    │  [需要密钥?]    │                   │               │
 │              │                │                    │ get_secret(ref) │                   │               │
 │              │                │                    │─────────────────────────────────────────────────────────────>│
 │              │                │                    │                 │                   │   keyring      │
 │              │                │                    │<─────────────────────────────────────────────────────────────│
 │              │                │                    │                 │                   │               │
 │              │                │  放行 → 调用引擎   │                 │                   │               │
 │              │                │────────────────────────────────────>│                   │               │
 │              │                │                    │                 │                   │               │
 │              │                │                    │                 │ 执行             │               │
 │              │                │                    │                 │ (可能需要多次    │               │
 │              │                │                    │                 │  子步骤)         │               │
 │              │                │                    │                 │                   │               │
 │              │  [实时进度推送: Tauri event/channel] │                 │                   │               │
 │              │<─────────────────────────────────────────────────────│ emit(run_event)   │               │
 │              │                │                    │                 │                   │               │
 │              │ 更新 UI 步骤   │                    │                 │                   │               │
 │              │ 卡片/日志      │                    │                 │                   │               │
 │              │                │                    │                 │                   │               │
 │              │                │                    │                 │ 完成/失败         │               │
 │              │                │                    │                 │                   │               │
 │              │                │                    │                 │ 写 run_log       │               │
 │              │                │                    │                 │──────────────────>│               │
 │              │                │                    │                 │                   │               │
 │              │                │                    │                 │ 写 audit_log     │               │
 │              │                │                    │                 │──────────────────>│               │
 │              │                │                    │                 │                   │               │
 │              │  emit(run_completed, summary)       │                 │                   │               │
 │              │<─────────────────────────────────────────────────────│                   │               │
 │              │                │                    │                 │                   │               │
 │              │ 更新最终结果   │                    │                 │                   │               │
 │              │                │                    │                 │                   │               │
 │              │ return result  │                    │                 │                   │               │
 │              │<───────────────│                    │                 │                   │               │
 │              │                │                    │                 │                   │               │
 │  显示结果   │                │                    │                 │                   │               │
 │<─────────────│                │                    │                 │                   │               │
```

### 10.2 权限确认决策表

| Capability | Risk | 默认行为 | 用户可配置 | 确认频率 |
|-----------|------|---------|-----------|---------|
| `fs.read` | Low | 自动放行（限授权根目录） | 否 | — |
| `fs.write` | Medium | 可配置确认 | 是 | 首次/每次 |
| `network` | Medium | 可配置确认 | 是 | 首次/每次 |
| `model.call` | Medium | 自动放行（已启用模型） | 是 | 首次/每次 |
| `clipboard` | Medium | 可配置确认 | 是 | 首次/每次 |
| `shell` | High | **默认禁用 + 每次强制确认** | 需显式启用 | 每次 |

### 10.3 Audit Log 写入时机

| 时机 | 记录内容 |
|------|---------|
| 权限检查通过 | `actor, action, capability, target, result=allowed` |
| 权限检查被拒 | `actor, action, capability, target, result=denied, detail={reason}` |
| 用户确认 | `actor, action, capability, target, result=confirmed` |
| 执行开始 | `actor, action, capability, target, result=started` |
| 执行成功 | `actor, action, capability, target, result=completed, detail={summary}` |
| 执行失败 | `actor, action, capability, target, result=error, detail={error}` |
| 执行取消 | `actor, action, capability, target, result=cancelled` |

### 10.4 确认令牌结构（防重放）

```typescript
// 当 Permissions Guard 判定需用户确认时，生成一次性确认令牌
interface ConfirmationToken {
  id: string;                    // 唯一 ID
  actor: string;                 // "user" | "agent:<id>" | "plugin:<id>"
  action: string;
  capability: Capability;
  target: string;
  argsHash: string;              // SHA256(serialize(args)) — 绑定参数，防篡改
  nonce: string;                 // 随机数，一次性消费
  issuedAt: string;              // ISO8601 UTC
  expiresAt: string;             // TTL 默认 60s，超时自动拒绝
  consumed: boolean;             // 是否已消费（拒绝重放）
}

// 确认流程：
// 1. Permissions Guard 生成 ConfirmationToken，存于内存（不落 DB）
// 2. 经 Tauri event emit 到前端 UI，展示确认弹窗
// 3. 用户在 TTL 内点击确认 → 前端 invoke confirm(token.id)
// 4. Guard 校验：token 存在、未过期、未消费 → 标记 consumed → 放行
// 5. 超时或拒绝 → 写入 audit_log(result=cancelled, detail={reason})
// 6. 同一 token 的多次确认请求只生效一次（consume 后拒绝）
```

### 10.5 ModelEventSink 背压控制

```rust
// 改为一：使用 bounded channel 避免无界内存积压
pub type ModelEventSink = tokio::sync::mpsc::Sender<ModelEvent>;  // bounded, e.g. capacity 256

// 策略：
// - channel capacity = 256，接近满时 provider 侧 send().await 自然背压
// - 前端侧通过 Tauri channel 接收，20-50ms 批量 flush token delta
// - 支持 cancel: 收到取消信号后 drop sink → provider 检测到 send 失败 → 终止请求
```

---

## 附录 A：决策回顾

| 决策 | 内容 | 理由 |
|------|------|------|
| A | DB 在 Rust 后端，经 Tauri command 暴露 | 集中权限校验 + 审计，前端零 DB 访问 |
| B | `rusqlite` (bundled) + Repository trait | Windows 零系统依赖，trait 隔离换库风险 |
| C | `keyring` crate → Windows 凭据管理器 | API Key 物理隔离，DB 只存引用 |
| D | Engines 在 Rust 侧权威执行 | 统一安全模型，前端只做 API client + 事件订阅 |
| E | `pnpm tauri dev`（本地 devDependency） | 保证项目可复现，不依赖全局 tauri-cli |
| F | JSON 字段仅存可变/扩展数据，高频列列化 + 索引 | SQLite JSON 性能可控 |

---

## 附录 B：待确认项

在进入 Phase 2 前，请确认以下设计选择：

1. ✅ 18 张业务表 + 1 技术表 `_migrations` 的 DDL 是否满足 MVP 需求？（file_jobs/translation_jobs 已推迟）
2. ✅ TypeScript / Rust 类型字段名和语义是否对齐？
3. ✅ MVP 工作流 6 种节点类型（text_input / prompt_template / model_call / skill_call / agent_call / output） — 是否合适？
4. ✅ 插件权限从 5 种 PluginCapability 映射到 6 种系统 Capability（fileSystem → fs.read+fs.write）— 粒度是否合适？
5. ✅ ModelProvider trait 覆盖了 streaming / cancel / validate / pricing — 是否还有遗漏？
6. ✅ 安全确认频率（"首次/每次"）— 默认策略是否合理？
7. ✅ 目录结构中 `lib/*-engine` 已全部移除，改为 `lib/api/` + `lib/events/` — 是否正确？
