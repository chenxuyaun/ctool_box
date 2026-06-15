// src/types/events.ts — Tauri event payload types
import type { Uuid, Timestamp } from "./common";

// ─── Run Events (workflow/skill/agent execution → UI) ───
export type RunEventType = "run_started" | "step_started" | "step_log" | "step_completed" | "step_failed" | "run_completed" | "run_failed" | "run_cancelled";

export interface RunEventBase {
  eventType: RunEventType;
  runId: Uuid;
  timestamp: Timestamp;
}

export interface RunStartedEvent extends RunEventBase {
  eventType: "run_started";
  runType: "workflow" | "skill" | "agent";
  targetId: Uuid;
  targetName: string;
}

export interface StepStartedEvent extends RunEventBase {
  eventType: "step_started";
  stepId: Uuid;
  orderIndex: number;
  stepType: string;
}

export interface StepLogEvent extends RunEventBase {
  eventType: "step_log";
  stepId: Uuid;
  level: "info" | "warn" | "error" | "debug";
  message: string;
  data?: Record<string, unknown>;
}

export interface StepCompletedEvent extends RunEventBase {
  eventType: "step_completed";
  stepId: Uuid;
  output: Record<string, unknown>;
  durationMs: number;
}

export interface StepFailedEvent extends RunEventBase {
  eventType: "step_failed";
  stepId: Uuid;
  error: string;
  durationMs: number;
}

export interface RunCompletedEvent extends RunEventBase {
  eventType: "run_completed";
  output: Record<string, unknown>;
  durationMs: number;
  tokenIn?: number;
  tokenOut?: number;
}

export interface RunFailedEvent extends RunEventBase {
  eventType: "run_failed";
  error: string;
  durationMs: number;
}

export interface RunCancelledEvent extends RunEventBase {
  eventType: "run_cancelled";
}

export type RunEvent =
  | RunStartedEvent
  | StepStartedEvent
  | StepLogEvent
  | StepCompletedEvent
  | StepFailedEvent
  | RunCompletedEvent
  | RunFailedEvent
  | RunCancelledEvent;

// ─── Confirmation Event ───
export interface ConfirmRequiredEvent {
  tokenId: string;
  actor: string;
  action: string;
  capability: string;
  target: string;
  detail: Record<string, unknown>;
}
