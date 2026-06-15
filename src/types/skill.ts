// src/types/skill.ts — Skill protocol types (mirror design-spec §6)
import type { Uuid, Timestamp } from "./common";
import type { RunStatus, SkillStepKind } from "./domain";
import type { WorkflowError } from "./workflow";

export interface SkillManifest {
  id: Uuid;
  name: string;
  description: string;
  triggerScenario: string;
  version: string;
  inputSchema: Record<string, unknown>;
  dependsTools: string[];
  steps: SkillStepDef[];
  testCases?: SkillTestCaseDef[];
}

export interface SkillStepDef {
  id: Uuid;
  orderIndex: number;
  kind: SkillStepKind;
  description: string;
  config: Record<string, unknown>;
  onError?: "abort" | "skip" | "retry";
  retryCount?: number;
  timeoutMs?: number;
}

export interface SkillTestCaseDef {
  id: Uuid;
  name: string;
  description?: string;
  input: Record<string, unknown>;
  expected: {
    status: "completed" | "failed";
    outputContains?: string[];
    outputSchema?: Record<string, unknown>;
  };
}

export interface SkillRunResult {
  runId: Uuid;
  skillId: Uuid;
  skillName: string;
  skillVersion: string;
  status: RunStatus;
  startedAt: Timestamp;
  endedAt: Timestamp | null;
  durationMs: number;
  input: Record<string, unknown>;
  output: Record<string, unknown> | null;
  stepResults: SkillStepResult[];
  error: WorkflowError | null;
}

export interface SkillStepResult {
  stepId: Uuid;
  orderIndex: number;
  kind: SkillStepKind;
  status: RunStatus;
  input: Record<string, unknown>;
  output: Record<string, unknown> | null;
  error: WorkflowError | null;
  durationMs: number;
}
