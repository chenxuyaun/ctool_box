// src/types/domain.ts — 15 MVP entities + 2 future (FileJob, TranslationJob)
// 与 Rust domain 类型镜像，字段名和语义一一对应
import type { BaseEntity, Timestamp, Uuid } from "./common";
import type { Capability } from "./permission";

// ─── Model Provider ───
export type ProviderKind = "openai" | "claude" | "gemini" | "ollama" | "openrouter" | "custom";

export interface ModelProvider extends BaseEntity {
  name: string;
  kind: ProviderKind;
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

export interface SecretRef extends BaseEntity {
  alias: string;
  store: "os_keychain" | "env" | "file";
  keyName: string;
}

// ─── Prompt Template ───
export interface PromptTemplate extends BaseEntity {
  name: string;
  category: string;
  body: string;
  variables: string[];
  favorite: boolean;
  version: string;
  boundSkillId: Uuid | null;
  boundAgentId: Uuid | null;
}

// ─── Skill ───
export interface Skill extends BaseEntity {
  name: string;
  description: string;
  triggerScenario: string;
  inputSchema: Record<string, unknown>;
  dependsTools: string[];
  version: string;
  enabled: boolean;
  steps?: SkillStep[];
  testCases?: SkillTestCase[];
}

export type SkillStepKind =
  | "text_input" | "file_read" | "text_process" | "model_call"
  | "prompt_template" | "condition" | "loop" | "output" | "sub_skill_call";

export interface SkillStep extends BaseEntity {
  skillId: Uuid;
  orderIndex: number;
  kind: SkillStepKind;
  config: Record<string, unknown>;
}

export interface SkillTestCase extends BaseEntity {
  skillId: Uuid;
  name: string;
  input: Record<string, unknown>;
  expected: Record<string, unknown>;
}

// ─── Agent ───
export interface Agent extends BaseEntity {
  name: string;
  role: string;
  systemPrompt: string;
  allowedTools: string[];
  permissionScope: Record<string, "none" | "sandbox" | "workspace" | "full">;
  memoryConfig: AgentMemoryConfig;
  strategy: AgentStrategy;
  enabled: boolean;
}

export interface AgentMemoryConfig {
  type: "none" | "sliding_window" | "summary" | "vector";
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

// ─── Workflow ───
export type WorkflowLayout = "list" | "graph";
export type RunStatus = "pending" | "running" | "completed" | "failed" | "cancelled" | "skipped";

export interface Workflow extends BaseEntity {
  name: string;
  description: string;
  layout: WorkflowLayout;
  version: string;
  nodes?: WorkflowNode[];
}

export type WorkflowNodeType =
  | "text_input" | "prompt_template" | "skill_call" | "agent_call"
  | "model_call" | "output"
  | "file_read" | "text_process" | "translate" | "condition" | "loop" | "export";

export interface WorkflowNode extends BaseEntity {
  workflowId: Uuid;
  orderIndex: number;
  type: WorkflowNodeType;
  config: Record<string, unknown>;
  nextOnSuccess: Uuid | null;
  nextOnFailure: Uuid | null;
}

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

export interface WorkflowRunStep extends BaseEntity {
  runId: Uuid;
  nodeId: Uuid;
  orderIndex: number;
  status: RunStatus;
  input: Record<string, unknown>;
  output: Record<string, unknown>;
  error: string | null;
  durationMs: number | null;
}

export interface StepLogEntry {
  timestamp: Timestamp;
  level: "info" | "warn" | "error" | "debug";
  source: "engine" | "model" | "user" | "system";
  message: string;
  data?: Record<string, unknown>;
}

// ─── Plugin ───
export type PluginPermissionDecl =
  | "fileRead" | "fileWrite" | "network" | "modelCall" | "shell" | "clipboard";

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

export interface PluginPermission extends BaseEntity {
  pluginId: Uuid;
  capability: PluginPermissionDecl;
  granted: boolean;
}

// ─── FileJob (type reserved, table deferred) ───
export interface FileJob extends BaseEntity {
  kind: "read" | "convert" | "compress" | "ocr" | "batch";
  sourcePaths: string[];
  targetPath: string | null;
  status: RunStatus;
  result: Record<string, unknown> | null;
  error: string | null;
}

// ─── TranslationJob (type reserved, table deferred) ───
export interface TranslationJob extends BaseEntity {
  mode: "text" | "file";
  sourceLang: string;
  targetLang: string;
  glossaryId: Uuid | null;
  modelConfigId: Uuid | null;
  status: RunStatus;
  inputRef: Record<string, unknown> | null;
  outputRef: Record<string, unknown> | null;
  error: string | null;
}

// ─── App Setting ───
export interface AppSetting {
  key: string;
  value: Record<string, unknown>;
  updatedAt: Timestamp;
}

// ─── Audit Log ───
export interface AuditLog {
  id: Uuid;
  actor: string;
  action: string;
  capability: string;
  target: string;
  result: "allowed" | "denied" | "confirmed" | "started" | "completed" | "cancelled" | "error";
  detail: Record<string, unknown>;
  createdAt: Timestamp;
}
