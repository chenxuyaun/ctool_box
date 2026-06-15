// src/types/agent.ts — Agent protocol types (mirror design-spec §7)
import type { Uuid, Timestamp } from "./common";
import type { RunStatus, AgentMemoryConfig, AgentStrategy } from "./domain";
import type { Capability } from "./permission";
import type { WorkflowError } from "./workflow";

export interface AgentManifest {
  id: Uuid;
  name: string;
  role: string;
  systemPrompt: string;
  allowedTools: string[];
  permissionScope: Record<string, "none" | "sandbox" | "workspace" | "full">;
  memoryConfig: AgentMemoryConfig;
  strategy: AgentStrategy;
  enabled: boolean;
}

export interface AgentToolPermissionDef {
  agentId: Uuid;
  capability: Capability;
  allowed: boolean;
  requireConfirm: boolean;
  scope?: {
    allowedPaths?: string[];
    allowedDomains?: string[];
    allowedCommands?: string[];
    maxFileSizeBytes?: number;
  };
}

export interface AgentTestCase {
  userMessage: string;
  expectedBehaviors?: string[];
  expectedToolCalls?: string[];
  maxTurns?: number;
}

export interface AgentTestResult {
  testId: Uuid;
  agentId: Uuid;
  agentName: string;
  status: RunStatus;
  startedAt: Timestamp;
  endedAt: Timestamp | null;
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

export interface AgentTurn {
  turnIndex: number;
  role: "user" | "assistant" | "tool";
  content: string;
  timestamp: Timestamp;
  toolCalls?: ToolCallRecord[];
}

export interface ToolCallRecord {
  id: Uuid;
  toolName: string;
  input: Record<string, unknown>;
  output: Record<string, unknown> | null;
  error: string | null;
  durationMs: number;
  permissionChecked: boolean;
  permissionResult: "allowed" | "confirmed" | "denied";
}
