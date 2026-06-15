// src/types/api.ts — Tauri command input/output types
import type { Uuid, Timestamp } from "./common";

// ─── Generic ───
export interface CommandResult<T> {
  data: T | null;
  error: string | null;
}

// ─── Model Provider ───
export interface CreateModelProviderInput {
  name: string;
  kind: string;
  baseUrl: string;
  enabled: boolean;
}

export interface UpdateModelProviderInput {
  id: Uuid;
  name?: string;
  baseUrl?: string;
  enabled?: boolean;
}

// ─── Model Config ───
export interface CreateModelConfigInput {
  providerId: Uuid;
  name: string;
  modelId: string;
  apiKeyRefId: Uuid | null;
  contextLength: number;
  defaultTemperature: number;
  priceNote: string;
  enabled: boolean;
}

export interface UpdateModelConfigInput {
  id: Uuid;
  name?: string;
  apiKeyRefId?: Uuid | null;
  contextLength?: number;
  defaultTemperature?: number;
  priceNote?: string;
  enabled?: boolean;
}

// ─── Prompt Template ───
export interface CreatePromptInput {
  name: string;
  category: string;
  body: string;
  variables: string[];
  favorite: boolean;
  version: string;
}

export interface UpdatePromptInput {
  id: Uuid;
  name?: string;
  category?: string;
  body?: string;
  variables?: string[];
  favorite?: boolean;
  version?: string;
  boundSkillId?: Uuid | null;
  boundAgentId?: Uuid | null;
}

// ─── Skill ───
export interface CreateSkillInput {
  name: string;
  description: string;
  triggerScenario: string;
  inputSchema: Record<string, unknown>;
  dependsTools: string[];
  version: string;
}

export interface RunSkillTestInput {
  skillId: Uuid;
  testCaseId: Uuid;
}

// ─── Agent ───
export interface CreateAgentInput {
  name: string;
  role: string;
  systemPrompt: string;
  allowedTools: string[];
  permissionScope: Record<string, string>;
  memoryConfig: Record<string, unknown>;
  strategy: Record<string, unknown>;
}

export interface RunAgentTestInput {
  agentId: Uuid;
  userMessage: string;
}

// ─── Workflow ───
export interface CreateWorkflowInput {
  name: string;
  description: string;
  layout: string;
  version: string;
}

export interface AddWorkflowNodeInput {
  workflowId: Uuid;
  orderIndex: number;
  type: string;
  config: Record<string, unknown>;
}

export interface RunWorkflowInput {
  workflowId: Uuid;
  input: Record<string, unknown>;
}

// ─── Secret ───
export interface CreateSecretRefInput {
  alias: string;
  store: string;
  keyName: string;
}

// ─── Settings ───
export interface SetSettingInput {
  key: string;
  value: Record<string, unknown>;
}

// ─── Run Logs ───
export interface ListRunLogsFilter {
  status?: string;
  workflowId?: Uuid;
  since?: Timestamp;
}

// ─── Confirmation ───
export interface ConfirmResponseInput {
  tokenId: string;
  approved: boolean;
}
