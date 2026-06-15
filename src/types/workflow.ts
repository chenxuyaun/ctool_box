// src/types/workflow.ts — Workflow node protocol types (mirror design-spec §5)
import type { Uuid } from "./common";

// ─── Config types per node type ───
export interface TextInputConfig {
  label: string;
  placeholder?: string;
  defaultValue?: string;
  required: boolean;
  multiline: boolean;
}

export interface PromptTemplateConfig {
  promptTemplateId: Uuid;
  variableOverrides?: Record<string, string>;
}

export interface ModelCallConfig {
  modelConfigId: Uuid;
  temperature?: number;
  maxTokens?: number;
  inputMapping: string;
}

export interface SkillCallConfig {
  skillId: Uuid;
  inputMapping: Record<string, string>;
  timeoutMs?: number;
}

export interface AgentCallConfig {
  agentId: Uuid;
  taskDescription: string;
  maxTurns?: number;
  timeoutMs?: number;
}

export interface OutputConfig {
  format: "json" | "text" | "markdown";
  template?: string;
  collectFrom?: Uuid[];
}

// ─── Context ───
export interface WorkflowContext {
  workflowId: Uuid;
  runId: Uuid;
  variables: Record<string, string>;
  nodeOutputs: Record<string, Record<string, unknown>>;
  globals: Record<string, unknown>;
}

// ─── Error ───
export type ErrorCode =
  | "PERMISSION_DENIED" | "MODEL_TIMEOUT" | "MODEL_RATE_LIMITED"
  | "MODEL_AUTH_ERROR" | "MODEL_INVALID_RESPONSE"
  | "SKILL_NOT_FOUND" | "AGENT_NOT_FOUND"
  | "SKILL_STEP_FAILED" | "AGENT_TOOL_DENIED"
  | "NODE_INPUT_MISSING" | "NODE_CONFIG_INVALID"
  | "WORKFLOW_CANCELLED" | "INTERNAL_ERROR";

export interface WorkflowError {
  code: ErrorCode;
  message: string;
  nodeId?: Uuid;
  stepIndex?: number;
  retryable: boolean;
  detail?: Record<string, unknown>;
}
