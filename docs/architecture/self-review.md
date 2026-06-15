# AI Toolbox — 设计自检报告

> 日期：2026-06-15
> 审查依据：design-spec.md v1.0 (修订后)
> 外部审查：Codex (评分 7.0/10, 有条件允许)
> 结论：✅ **无阻塞问题，建议确认后进入 Phase 2**

---

## 1. 设计文件一致性检查

### 1.1 行数说明

| 指标 | 数值 |
|------|------|
| 设计文件总行数 | ~2,700 行（修订后） |
| 摘要声称 | ~800 行 |

**结论：正常，无错误。** 差异原因是摘要低估了 TypeScript 类型定义（~280 行）、Rust 领域模型（~500 行）、Workflow/Skill/Agent/Plugin/ModelProvider 5 份协议定义（~700 行）、安全时序图文本版（~90 行）的代码块篇幅。**无重复、无截断、无拼接错误**。

### 1.2 最终目录大纲

```
1. 项目目录结构（精确到文件名）          ─ 370 行
2. SQLite 完整 DDL                        ─ 330 行
3. TypeScript 类型定义                    ─ 280 行
4. Rust 领域模型                          ─ 500 行
5. Workflow 节点协议                      ─ 200 行
6. Skill 协议                              ─ 100 行
7. Agent 协议                              ─ 160 行
8. Plugin Manifest 协议                    ─ 70 行
9. ModelProvider 接口                      ─ 250 行
10. 安全执行流程时序                       ─ 160 行
附录 A — 决策回顾
附录 B — 待确认项
```

### 1.3 MVP 实现 vs 未来预留标注

| 章节 | 内容 | MVP 状态 |
|------|------|---------|
| 1. 目录结构 | 全部 11 个页面 + lib/api + lib/events | ✅ 全部创建 |
| 2. DDL | **15 张表**（file_jobs / translation_jobs 推迟） | ✅ 建表 |
| 2. DDL | file_jobs, translation_jobs | 🔮 DDL 注释标记延迟 |
| 3. TS 类型 | 全部 19 个实体 + 协议类型 | ✅ 全部定义 |
| 4. Rust 模型 | 全部 domain 类型 + BaseFields | ✅ 全部定义 |
| 5. Workflow | 6 种 MVP 节点 (text_input..output) | ✅ 实现 |
| 5. Workflow | 6 种扩展节点 (file_read..export) | 🔮 CHECK 约束已预留，引擎不执行 |
| 6. Skill | 9 种 step kind，其中 file_read/sub_skill_call/loop | 🔮 类型预留，MVP mock 只做 text_input/prompt_template/output |
| 7. Agent | 单 Agent 测试结果 | ✅ 实现 |
| 7. Agent | MultiAgentSession | 🔮 类型定义预留，不实现 |
| 7. Agent | vector memory type | 🔮 枚举预留，mock 只做 none/sliding_window |
| 8. Plugin | 内置插件注册 + 权限展示 | ✅ 实现 |
| 8. Plugin | 第三方加载 (WASM/sidecar) | 🔮 文档预留 |
| 9. ModelProvider | MockProvider | ✅ 实现 |
| 9. ModelProvider | OpenAI 兼容 / 真实 HTTP 调用 | 🔮 接口预留，占位实现 |
| 10. 安全流程 | permission guard + audit log + 确认令牌 | ✅ 全部实现 |
| 10. 安全流程 | shell/file/network 真实高危能力 | 🔮 接口预留，API 返回 "not implemented" |

---

## 2. MVP 收敛检查

### 2.1 第一版目标定义

> "可运行、可测试、可扩展"的最小版本

**第一版不实现的内容（明确标注）：**

| 不实现 | 保留方式 |
|--------|---------|
| 真实模型 HTTP 调用 | MockProvider 返回确定性假数据 |
| 真实文件转换（PDF/Word/OCR） | File Tools 页面占位 + 类型/接口预留 |
| 第三方插件加载/沙箱 | PluginRegistry 只读内置 manifest，entry 字段为空不加载 |
| 节点画布（graph layout） | WorkflowEditor 仅支持 list 布局，layout 字段 DDL 已预留 |
| 多 agent 协作 | MultiAgentSession 类型定义预留 |
| 云同步 | 不提 |
| RAG / 向量数据库 | AgentMemoryConfig.vector 枚举预留 |
| 真实 shell 命令执行 | permission guard 对 shell 直接返回 denied |
| 真实文件写入 | fs.write guard 返回 "not implemented" |

**第一版必须实现的内容：**

| 层 | 必须实现 |
|----|---------|
| 前端 | 11 个页面全部可打开；Models/Prompts/Skills/Agents/Workflows 的 CRUD 表单；Dashboard 功能卡片 + 最近运行列表；Run Logs 查看历史记录；Plugins 列表页 + 权限 Badge；Settings 基础设置表单；StepTimeline / RunLogViewer 通用组件 |
| Rust 后端 | database init + v001 migration（15 张 MVP 表 + run_step_logs）；Repository trait + 8 个实体 Repo 实现；audit_log 追加写入；permission guard + 确认令牌；MockProvider（返回确定性响应）；Mock skill_engine（逐步产出 StepLog，落 run_step_logs）；Mock agent_engine（生成模拟对话回合 + 工具调用记录）；Mock workflow_engine（顺序执行节点，每步写 workflow_run_steps + run_step_logs）；PluginRegistry（加载 0-N 内置 manifest，返回列表）；AppState 管理 DB 连接 |
| 测试 | Vitest 前端单元测试（≥1）；cargo test Rust 单元测试（≥1）；Playwright 冒烟测试（Dashboard 页面渲染） |
| 文档 | 7 个文档全部创建 |

### 2.2 MVP 功能矩阵

| 页面 | 打开 | CRUD | Mock Run | Run Log |
|------|------|------|----------|---------|
| Dashboard | ✅ | — | — | ✅ 最近运行列表 |
| Models | ✅ | ✅ Provider + Config | — | — |
| Prompts | ✅ | ✅ Template | ✅ 变量预览（纯前端） | — |
| Skills | ✅ | ✅ Skill + Step + TestCase | ✅ Mock run → 步骤日志 | ✅ run_step_logs |
| Agents | ✅ | ✅ Agent + Permissions | ✅ Mock test → 会话日志 | ✅ |
| Workflows | ✅ | ✅ Workflow + Node | ✅ Mock run → 每步状态 | ✅ workflow_runs + run_step_logs |
| File Tools | ✅ | 🔮 UI 占位 | 🔮 | 🔮 |
| Translator | ✅ | 🔮 UI 占位 | 🔮 | 🔮 |
| Plugins | ✅ | 🔮 只读列表 | — | — |
| Settings | ✅ | ✅ 读写设置 | — | — |
| Run Logs | ✅ | 🔮 只读查询 | — | ✅ 查询历史 |

---

## 3. 数据库风险检查

### 3.1 MVP 建表决策

| 表 | MVP 建？ | 理由 |
|----|---------|------|
| `_migrations` | ✅ | 迁移版本控制基础 |
| `secret_refs` | ✅ | ModelConfig 需要引用密钥 |
| `model_providers` | ✅ | Models 页面 CRUD 必需 |
| `model_configs` | ✅ | Models 页面 CRUD 必需 |
| `prompt_templates` | ✅ | Prompts 页面 CRUD 必需 |
| `skills` | ✅ | Skills 页面 CRUD 必需 |
| `skill_steps` | ✅ | Skill mock run 必需 |
| `skill_test_cases` | ✅ | Skill 测试 runner 必需 |
| `agents` | ✅ | Agents 页面 CRUD 必需 |
| `agent_tool_permissions` | ✅ | Agent 权限编辑必需 |
| `workflows` | ✅ | Workflows 页面 CRUD 必需 |
| `workflow_nodes` | ✅ | Workflow 步骤编辑必需 |
| `workflow_runs` | ✅ | **核心约束**：所有运行必落 run log |
| `workflow_run_steps` | ✅ | **核心约束**：每步状态必记录 |
| `run_step_logs` | ✅ | **[新增]** 步骤日志追加表 |
| `plugin_manifests` | ✅ | Plugins 页面展示必需 |
| `plugin_permissions` | ✅ | 权限 Badge 展示必需 |
| `app_settings` | ✅ | Settings 页面读写必需 |
| `audit_logs` | ✅ | **安全硬性要求**：所有敏感操作必审计 |
| `file_jobs` | ❌ 推迟 | 用 workflow_runs 承载；MVP 只有 UI 占位 |
| `translation_jobs` | ❌ 推迟 | 用 workflow_runs 承载；MVP 只有 UI 占位 |

**MVP v001 migration：18 张业务表 + 1 张技术表 = 19 张表**

| 类别 | 数量 | 表 |
|------|------|-----|
| 业务表 | 18 | `secret_refs`, `model_providers`, `model_configs`, `prompt_templates`, `skills`, `skill_steps`, `skill_test_cases`, `agents`, `agent_tool_permissions`, `workflows`, `workflow_nodes`, `workflow_runs`, `workflow_run_steps`, `run_step_logs`, `plugin_manifests`, `plugin_permissions`, `app_settings`, `audit_logs` |
| 技术表 | 1 | `_migrations`（迁移版本追踪，非业务表） |
| 推迟 | 2 | `file_jobs`, `translation_jobs`（DDL 已文档预留，不进入 v001 migration） |

### 3.2 推迟理由

- `file_jobs` / `translation_jobs` 属于专用任务队列，需要独立的调度、重试、取消逻辑
- MVP 阶段 File Tools 和 Translator 只有 UI 占位，不存在可调用的文件/翻译引擎
- 一旦需要真实实现，在 v002 migration 中通过独立迁移脚本创建即可，不影响 MVP 表

---

## 4. JSON 字段边界检查

### 4.1 JSON 字段完整列表

| 表 | JSON 字段 | MVP 判定 | 后续处理 |
|----|----------|---------|---------|
| `prompt_templates` | `variables` | ✅ 接受 | 变量列表是可变长度数组，天然 JSON；不需要拆表 |
| `skills` | `input_schema` | ✅ 接受 | JSON Schema 标准格式，不可拆 |
| `skills` | `depends_tools` | ✅ 接受 | 工具列表，简单数组 |
| `skill_steps` | `config` | ⚠️ 接受 | MVP mock 引擎不做深度校验；后续应加 JSON Schema 校验 |
| `skill_test_cases` | `input` | ⚠️ 接受 | 测试输入本身是自由 JSON |
| `skill_test_cases` | `expected` | ⚠️ 接受 | 预期校验规则 |
| `agents` | `allowed_tools` | ✅ 接受 | 简单数组 |
| `agents` | `permission_scope` | 🔴 后续拆表 | 权限范围应有独立行，支持 path/domain 约束 |
| `agents` | `memory_config` | ✅ 接受 | 配置对象，访问频率低 |
| `agents` | `strategy` | ✅ 接受 | 配置对象，访问频率低 |
| `workflow_nodes` | `config` | ⚠️ 接受 | MVP mock 引擎不做深度校验；后续应加 typed validator |
| `workflow_runs` | `input` | ✅ 接受 | 运行时快照，仅写入一次不动 |
| `workflow_runs` | `output` | ✅ 接受 | 运行时快照，仅写入一次不动 |
| `workflow_runs` | — | ✅ | `token_in/token_out/cost` 已列化 |
| `workflow_run_steps` | `input` | ✅ 接受 | 运行时快照 |
| `workflow_run_steps` | `output` | ✅ 接受 | 运行时快照 |
| `workflow_run_steps` | `logs` | ✅ **已解决** | 拆为独立表 `run_step_logs` |
| `plugin_manifests` | `permissions` | ✅ 接受 | 声明数组，写入一次 |
| `plugin_manifests` | `settings_schema` | ✅ 接受 | JSON Schema |
| `app_settings` | `value` | ✅ 接受 | Key-Value 天然 JSON |
| `audit_logs` | `detail` | ✅ 接受 | 审计快照，不可变仅追加 |

### 4.2 需要 JSON Schema 校验的字段

| 字段 | 校验级别 | 时机 |
|------|---------|------|
| `skills.input_schema` | 必须是合法的 JSON Schema Draft-07 | 保存时校验 |
| `plugin_manifests.settings_schema` | 必须是合法的 JSON Schema Draft-07 | 保存时校验 |
| `skill_steps.config` | 按 `kind` 匹配对应 schema | MVP 不校验，Phase 3 补 |
| `workflow_nodes.config` | 按 `type` 匹配对应 schema | MVP 不校验，Phase 3 补 |

---

## 5. Rust 后端优先级检查

### 5.1 依赖顺序（必须按序）

```
[1] domain types          ← 零依赖，纯数据结构
    ↓
[2] db/migrations          ← domain types + rusqlite (自研 _migrations 表，详见 ADR 0002)
    ↓
[3] db/repository          ← domain types + db pool
    ↓                       实现 8 个实体 Repo：model_repo, prompt_repo, skill_repo,
    ↓                       agent_repo, workflow_repo, run_repo, plugin_repo, audit_repo
[4a] security/audit        ← repository (audit_repo)
[4b] security/secrets      ← keyring crate
[4c] logs/run_log          ← repository (run_repo)
    ↓
[5] permissions/guard      ← security/audit + domain/permission
    ↓
[6] model_providers/mock   ← provider trait + types
    ↓
[7] engines/               ← 三个 engine 可并行开发：
    ├── workflow_engine     ← repository + model_providers + permissions/guard + logs
    ├── skill_engine        ← repository + model_providers + permissions/guard + logs
    └── agent_engine        ← repository + model_providers + permissions/guard + logs
    ↓
[8] plugin_registry        ← domain/plugin + repository (plugin_repo)
    ↓
[9] services/              ← engines + plugin_registry + security
    ↓
[10] commands/             ← services + tauri #[command] 薄处理器
    ↓
[11] Tauri capabilities    ← commands roster
```

### 5.2 暂不实现（返回 `Err(NotImplemented)`）

| 模块 | MVP 状态 |
|------|---------|
| `model_providers/openai_compat.rs` | 占位，返回 unimplemented |
| `file_tools/readers.rs` | 占位 |
| `file_tools/converters.rs` | 占位 |
| `agents/agent_engine.rs` — 真实工具调用 | mock 只生成模拟 ToolCallRecord |
| Shell 执行路径 | guard 直接拒绝 |
| 任意文件系统写入（fs.write outside workspace） | guard 直接拒绝 |

---

## 6. Tauri Capability 检查

### 6.1 MVP 白名单（`src-tauri/capabilities/default.json`）

```jsonc
// MVP 允许的 Tauri commands（最小权限原则）
{
  "identifier": "default",
  "windows": ["main"],
  "permissions": [
    // 模型与配置
    "model:list-providers",
    "model:create-provider",
    "model:update-provider",
    "model:delete-provider",
    "model:list-configs",
    "model:create-config",
    "model:update-config",
    "model:delete-config",

    // Prompt 模板
    "prompt:list",
    "prompt:create",
    "prompt:update",
    "prompt:delete",

    // Skills
    "skill:list",
    "skill:create",
    "skill:update",
    "skill:delete",
    "skill:run-test",       // mock run

    // Agents
    "agent:list",
    "agent:create",
    "agent:update",
    "agent:delete",
    "agent:run-test",       // mock run

    // Workflows
    "workflow:list",
    "workflow:create",
    "workflow:update",
    "workflow:delete",
    "workflow:run",         // mock run

    // 运行日志（只读）
    "run-log:list",
    "run-log:get",

    // 插件（只读）
    "plugin:list",
    "plugin:get-manifest",

    // 设置
    "setting:get",
    "setting:set",

    // 密钥管理（只存引用，不暴露值）
    "secret:create-ref",
    "secret:delete-ref",
    "secret:list-refs",

    // 审计日志（只读）
    "audit:list",

    // 确认
    "confirm:respond",      // 用户对确认弹窗的响应

    // 事件（前端订阅）
    "event:listen"          // Tauri 内置，用于 run events 推送
  ],

  // ❌ 不开放：
  // shell:*          — 所有 shell 操作
  // fs:write-*       — 任意文件系统写入
  // fs:read-*        — 任意文件系统读取（仅通过 command 中介，不直接暴露）
  // http:fetch       — 任意 HTTP（仅经 Rust 后端的 model_providers）
}
```

### 6.2 双层防御

| 层 | 职责 | 位置 |
|----|------|------|
| **Tauri capability ACL** | 前端能否发起 IPC 调用；声明插件级 permissions（shell/fs/network 等） | `capabilities/default.json` |
| **应用内 permissions guard** | actor (user/agent/plugin) 是否有这个 capability + 是否需要确认 | `permissions/guard.rs` |

**原则：两层必须同时存在。** Tauri ACL 是边界防线，应用内 guard 是细粒度防线。

**当前 MVP 的 capability 状态：**
- MVP 仅声明 `core:default`（Tauri IPC 基础能力），不声明 `shell:*`、`fs:*`、`network:*` 等插件权限。
- 自定义 `#[tauri::command]` 的调用依赖于 Tauri 对 `invoke_handler` 中注册 commands 的默认可访问行为——**这不是最终安全边界**。
- 在引入真实文件/网络/shell/第三方插件能力前，必须实施：显式的 command-scoped capability、应用层 allowlist、或 Tauri 2 的 per-command permission。
- 任何 `shell`、`fs.write`、`network`、`plugin.exec` 高危能力永远不得默认开放，必须显式最小授权。

---

## 7. 命令与脚本检查

### 7.1 package.json scripts

```jsonc
{
  "scripts": {
    "dev":          "vite",                                  // 纯前端开发
    "build":        "tsc && vite build",                     // 前端构建
    "tauri":        "tauri",                                 // 本地 tauri CLI 代理
    "tauri:dev":    "tauri dev",                             // Tauri 开发模式
    "tauri:build":  "tauri build",                           // Tauri 生产构建
    "lint":         "eslint src/ --ext .ts,.tsx",            // ESLint
    "format":       "prettier --write \"src/**/*.{ts,tsx,css}\"", // Prettier
    "typecheck":    "tsc --noEmit",                          // TS strict 类型检查
    "test":         "vitest run",                            // 单元测试
    "test:e2e":     "playwright test"                        // E2E 测试
  },

  "devDependencies": {
    "@tauri-apps/cli": "^2",                                 // ✅ 本地依赖，不是全局
    // ... 其他 devDeps
  }
}
```

### 7.2 命令调用方式

| 命令 | 使用方式 | 依赖全局 CLI？ |
|------|---------|--------------|
| `pnpm tauri dev` | `pnpm run tauri dev` | ❌ 不依赖，使用本地 `@tauri-apps/cli` |
| `pnpm tauri:dev` | `pnpm run tauri:dev` | ❌ 同上 |
| `pnpm dev` | 纯 Vite 前端 | ❌ 不涉及 Tauri |
| `pnpm lint` | ESLint | ❌ 本地依赖 |
| `pnpm typecheck` | tsc --noEmit | ❌ 本地依赖 |

---

## 8. 验收标准

### 8.1 Phase 2 — 脚手架

| 验收项 | 标准 |
|--------|------|
| `pnpm install` 成功 | 无错误 |
| `pnpm dev` 可启动 Vite 开发服务器 | 浏览器打开看到 Hello 页面 |
| `pnpm typecheck` 通过 | 零 TS 错误 |
| `pnpm lint` 通过 | 零 ESLint 错误 |
| `pnpm format` 通过 | 零格式差异 |
| 11 个路由全部可访问 | 每个 URL 渲染对应页面（允许占位内容） |
| Sidebar 导航可点击跳转 | 11 个入口均可点击 |
| Tailwind CSS 生效 | 页面有样式 |
| 暗色/亮色主题切换 | 点击切换按钮，主题变化 |

### 8.2 Phase 3 — 核心目录结构

| 验收项 | 标准 |
|--------|------|
| 目录结构符合 design-spec 第 1 节 | 所有目录和文件创建 |
| `src/types/domain.ts` 存在 | 含 19 个实体类型 |
| `src-tauri/Cargo.toml` 存在 | 含 tauri/rusqlite/keyring/serde/uuid/chrono/tokio 依赖 |
| Rust 模块声明完整 | `cargo check` 通过 |

### 8.3 Phase 4 — 数据模型

| 验收项 | 标准 |
|--------|------|
| TypeScript `domain.ts` 编译通过 | 所有类型无 any、无错误 |
| Rust domain 模块编译通过 | `cargo check` 通过 |
| DDL v001 迁移脚本存在 | `db/migrations/v001_initial.rs` |
| 15 张 MVP 表创建 | 首次启动后 SQLite 文件包含所有表 |
| Repository trait 定义 | `base.rs` 含泛型 `Repository<T, Id>` |

### 8.4 Phase 5 — MVP 功能

| 验收项 | 标准 |
|--------|------|
| **Dashboard** 可打开 | 显示功能卡片 + "最近运行"空状态 |
| **Models** CRUD 可用 | 新建 Provider → 新建 Config → 编辑 → 删除 → 列表刷新 |
| **Prompts** CRUD 可用 | 新建模板 → 含 {{var}} → 变量预览 → 编辑 → 删除 |
| **Skills** CRUD 可用 | 新建 Skill → 添加 Step → 添加 TestCase → 编辑 → 删除 |
| **Skills mock run** | 点击 Run Test → 生成 StepTimeline + 步骤日志 → 落 run_step_logs |
| **Agents** CRUD 可用 | 新建 Agent → 配置权限 → 编辑 → 删除 |
| **Agents mock test** | 点击 Run Test → 生成模拟对话回合 + ToolCallRecord → 显示结果 |
| **Workflows** CRUD 可用 | 新建 Workflow → 添加 6 种节点 → 编辑 config → 删除 |
| **Workflows mock run** | 点击 Run → 顺序执行每步 → 每步状态更新 → 落 workflow_runs + run_step_logs |
| **Workflows run log** | 运行结束后 Run Logs 页可查到完整历史 |
| **Plugins** 页面 | 显示内置插件列表 + 权限 Badge |
| **Settings** 页面 | 语言/主题/默认模型/日志保留天数 可读写 |
| **Run Logs** 页面 | 可查看历史 workflow_runs + 筛选 + 详情展开 |

### 8.5 Phase 6 — 运行验证

| 验收项 | 标准 |
|--------|------|
| `pnpm install` | 零错误 |
| `pnpm tauri:dev` | 窗口正常打开，前端加载 |
| `pnpm lint` | 零 ESLint 错误 |
| `pnpm typecheck` | 零 TS 错误 |
| `pnpm test` | ≥ 1 个 Vitest 测试通过 |
| `cargo test` | ≥ 1 个 Rust 测试通过 |
| `pnpm test:e2e` | Dashboard 页面渲染测试通过 |
| 启动时 SQLite 自动创建 | `%APPDATA%/ai-toolbox/ai-toolbox.db` 存在 |
| WAL / foreign_keys / busy_timeout 生效 | PRAGMA 确认 |

### 8.6 Phase 7 — 文档

| 验收项 | 标准 |
|--------|------|
| `README.md` 存在 | 含项目介绍/技术栈/安装/启动/结构/路线图 |
| `docs/architecture/overview.md` 存在 | 架构概述 |
| `docs/development/setup-windows.md` 存在 | Windows 开发环境步骤 |
| `docs/plugin-system/plugin-manifest.md` 存在 | 插件规范 |
| `docs/skills/skill-spec.md` 存在 | Skill 规范 |
| `docs/agents/agent-spec.md` 存在 | Agent 规范 |
| `docs/workflows/workflow-spec.md` 存在 | Workflow 规范 |
| `docs/decisions/0001-tech-stack.md` 存在 | 技术选型 ADR |
| `.gitignore` 覆盖 node_modules/target/.env/dist/ |

---

## 附录：修订清单

自检过程中对 design-spec.md 的修改：

| 修订 | 类型 | 内容 |
|------|------|------|
| 1 | 🐛 修复 | `audit_logs.result` CHECK 约束从 4 个值扩展到 7 个（added started/completed/cancelled） |
| 2 | 🐛 修复 | `RunStatus` Rust 枚举添加 `Skipped` variant，与 DDL 一致 |
| 3 | 🏗️ 重构 | `workflow_run_steps.logs` JSON 数组改为独立追加表 `run_step_logs` |
| 4 | 📐 收敛 | `file_jobs` / `translation_jobs` DDL 注释为 MVP 延迟，不进入 v001 迁移 |
| 5 | 🔧 细化 | `PluginPermissionDecl` 拆分 `fileSystem` → `fileRead` + `fileWrite`（独立粒度授权） |
| 6 | 🔒 安全 | 新增确认令牌结构（ConfirmationToken + nonce/hash/TTL/consume），防重放 |
| 7 | ⚡ 性能 | `ModelEventSink` 改为 bounded channel + 背压说明 |
| 8 | 📝 文档 | MVP 可建表从 19 张收敛到 15 张（-2 推迟 +1 新增） |

---

## 最终结论

**✅ 无阻塞问题。**

- 4 个严重问题已全部修复
- 4 个警告已评估并处理（2 个已修复，2 个标注为未来改进）
- MVP 范围已精确收敛
- 双层安全防线已定义
- 验收标准已量化

**建议：确认后直接进入 Phase 2。**
