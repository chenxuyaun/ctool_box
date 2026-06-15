# AI Toolbox — Phase 6 Manual QA Checklist

> 在 `pnpm tauri dev` 或 `pnpm tauri build` 后的运行实例中逐项验证。
> 每项通过打 ✅，失败记 ⚠️ 并附简短原因。

---

## 1. 页面导航

| # | 检查项 | 预期 | 结果 |
|---|--------|------|------|
| 1.1 | Dashboard 能打开 | 显示功能卡片 + 最近运行列表（或空状态） | ⬜ |
| 1.2 | File Tools 能打开 | 显示 placeholder 占位说明 | ⬜ |
| 1.3 | Translator 能打开 | 显示 placeholder 占位说明 | ⬜ |
| 1.4 | Skills 能打开 | 显示空列表或已有 skill | ⬜ |
| 1.5 | Agents 能打开 | 显示空列表或已有 agent | ⬜ |
| 1.6 | Workflows 能打开 | 显示空列表或已有 workflow | ⬜ |
| 1.7 | Prompts 能打开 | 显示空列表或已有 prompt | ⬜ |
| 1.8 | Models 能打开 | 显示 Providers/Configs/Secrets tabs | ⬜ |
| 1.9 | Plugins 能打开 | 显示内置 plugin 列表 | ⬜ |
| 1.10 | Settings 能打开 | 显示主题切换 + 日志保留天数 | ⬜ |
| 1.11 | Run Logs 能打开 | 显示 Run Logs / Audit Logs tabs | ⬜ |

---

## 2. Models (Providers / Configs / Secrets)

| # | 检查项 | 预期 | 结果 |
|---|--------|------|------|
| 2.1 | + New Provider | 弹窗出现，填写后列表新增一条 | ⬜ |
| 2.2 | Delete Provider | 确认删除后列表减少 | ⬜ |
| 2.3 | Switch to Configs tab | 显示 Config 列表 | ⬜ |
| 2.4 | + New Config | 弹窗可选 Provider，填写后新增 | ⬜ |
| 2.5 | Delete Config | 删除成功 | ⬜ |
| 2.6 | Switch to Secrets tab | 显示 Secret Ref 列表 | ⬜ |
| 2.7 | + New Secret Ref | 填写后新增，alias 显示正确 | ⬜ |

---

## 3. Prompts + 变量预览

| # | 检查项 | 预期 | 结果 |
|---|--------|------|------|
| 3.1 | + New Prompt | 弹窗，填 name/body/variables | ⬜ |
| 3.2 | 变量预览 | body 含 `{{var}}`，下方输入变量值实时渲染 | ⬜ |
| 3.3 | Edit prompt | 可修改并保存 | ⬜ |
| 3.4 | Delete prompt | 删除成功 | ⬜ |

---

## 4. Skills (CRUD + Steps + Test Cases + Mock Run)

| # | 检查项 | 预期 | 结果 |
|---|--------|------|------|
| 4.1 | + New Skill | 弹窗，填写后列表新增 | ⬜ |
| 4.2 | Open skill detail | 显示详情页，含 Steps + Test Cases | ⬜ |
| 4.3 | + Add Step | prompt 输入 kind + label，新增 step | ⬜ |
| 4.4 | + Add Test Case | prompt 输入 name，新增 test case | ⬜ |
| 4.5 | ▶ Run Mock Test | 生成 run result JSON，显示 step logs | ⬜ |
| 4.6 | 运行后 Run Logs 页面有记录 | tab Runs 中出现新记录 | ⬜ |
| 4.7 | Delete skill | 回到列表，该项已删除 | ⬜ |

---

## 5. Agents (CRUD + Mock Run)

| # | 检查项 | 预期 | 结果 |
|---|--------|------|------|
| 5.1 | + New Agent | 弹窗填 name/role/prompt/tools，新增 | ⬜ |
| 5.2 | Open agent detail | 显示 System Prompt, Memory, Strategy | ⬜ |
| 5.3 | ▶ Run Mock Test | 输入 test message，生成对话结果 + logs | ⬜ |
| 5.4 | 运行后 Run Logs 有记录 | tab Runs 中出现新记录 | ⬜ |
| 5.5 | Delete agent | 删除成功 | ⬜ |

---

## 6. Workflows (CRUD + Nodes + Mock Run)

| # | 检查项 | 预期 | 结果 |
|---|--------|------|------|
| 6.1 | + New Workflow | 弹窗填 name/description，新增 | ⬜ |
| 6.2 | Open workflow detail | 显示 Nodes 列表 | ⬜ |
| 6.3 | + Add Node | prompt 输入 type + label，新增 node | ⬜ |
| 6.4 | Delete node | 删除成功 | ⬜ |
| 6.5 | ▶ Run Mock | 输入 text，生成 node-by-node 结果 + logs | ⬜ |
| 6.6 | 运行后 Run Logs 有记录 | tab Runs 中出现新记录 | ⬜ |
| 6.7 | Delete workflow | 删除成功 | ⬜ |

---

## 7. Run Logs 展示

| # | 检查项 | 预期 | 结果 |
|---|--------|------|------|
| 7.1 | Run Logs tab 显示历史 | 之前 mock runs 的记录全部可见 | ⬜ |
| 7.2 | 状态筛选 | 选 Completed 只显示已完成 | ⬜ |
| 7.3 | 点击展开 Detail | 显示 input/output/steps/logs | ⬜ |
| 7.4 | Step logs 有内容 | 显示 timestamp/level/message | ⬜ |

---

## 8. Audit Logs 展示

| # | 检查项 | 预期 | 结果 |
|---|--------|------|------|
| 8.1 | Audit Logs tab 可切换 | 切换到 Audit Logs tab | ⬜ |
| 8.2 | Refresh 有数据 | 至少包含 mock run 的 audit 记录 | ⬜ |
| 8.3 | 记录显示字段完整 | id, action, result, actor, target, createdAt | ⬜ |
| 8.4 | result 状态样式正常 | completed/denied/error 等颜色区分 | ⬜ |

---

## 9. Plugins 展示

| # | 检查项 | 预期 | 结果 |
|---|--------|------|------|
| 9.1 | 内置 plugin 可见 | 至少显示 "Built-in: File Reader" | ⬜ |
| 9.2 | 权限映射显示 | fileRead → [fs.read] 等标签 | ⬜ |
| 9.3 | builtin/enabled 状态显示 | 绿色 Enabled 标签 | ⬜ |

---

## 10. Settings 保存

| # | 检查项 | 预期 | 结果 |
|---|--------|------|------|
| 10.1 | 主题切换 | 点击按钮在 Light/Dark 间切换 | ⬜ |
| 10.2 | 日志保留天数修改 | 修改数字 | ⬜ |
| 10.3 | Save Settings | 点击后显示 "Saved ✓" | ⬜ |
| 10.4 | 重启后 theme 保留 | 重启应用，主题不变 | ⬜ |
| 10.5 | 重启后 log_retention_days 保留 | 重启后数值不变 | ⬜ |

---

## 11. 数据持久化

| # | 检查项 | 预期 | 结果 |
|---|--------|------|------|
| 11.1 | 重启后 Models 数据保留 | Provider/Config/Secret 仍在 | ⬜ |
| 11.2 | 重启后 Prompts 数据保留 | Prompts 列表不变 | ⬜ |
| 11.3 | 重启后 Skills/Agents/Workflows 保留 | 实体和子表数据均保留 | ⬜ |
| 11.4 | 重启后 Run Logs 保留 | 运行历史仍可查看 | ⬜ |
| 11.5 | 重启后 Audit Logs 保留 | 审计记录仍可查看 | ⬜ |
| 11.6 | 重启后 Settings 保留 | Theme/log_retention_days 值正确 | ⬜ |

---

## 12. 安全边界检查

| # | 检查项 | 预期 | 结果 |
|---|--------|------|------|
| 12.1 | 无 shell 权限请求 | 应用运行期间无 cmd/powershell 弹窗或 elevation prompt | ⬜ |
| 12.2 | 无文件系统权限请求 | 应用运行期间无 Windows 文件访问弹窗（除 SQLite DB 本身） | ⬜ |
| 12.3 | 无网络权限提示 | 无防火墙弹窗或代理请求（mock engine 不发网络） | ⬜ |
| 12.4 | capability 文件内容正确 | `capabilities/default.json` 仅含 `core:default` | ⬜ |

---

## 结果汇总

| 类别 | 通过/总计 | 备注 |
|------|-----------|------|
| Page Navigation | /11 | |
| Models CRUD | /7 | |
| Prompts CRUD | /4 | |
| Skills CRUD+Run | /7 | |
| Agents CRUD+Run | /5 | |
| Workflows CRUD+Run | /7 | |
| Run Logs Display | /4 | |
| Audit Logs Display | /4 | |
| Plugins Display | /3 | |
| Settings | /5 | |
| Data Persistence | /6 | |
| Security Boundary | /4 | |
| **Total** | **/57** | |
