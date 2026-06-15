// src/lib/events/run-events.ts — Run event types + subscription helpers
import { subscribe } from "./bus";
import type { RunEvent, ConfirmRequiredEvent } from "@/types/events";

/** Subscribe to workflow/skill/agent run progress events */
export function onRunEvent(
  handler: (event: RunEvent) => void,
) {
  return subscribe<RunEvent>("run-event", handler);
}

/** Subscribe to a specific run's events */
export function onRunById(
  _runId: string,
  handler: (event: RunEvent) => void,
) {
  // MVP: filter client-side; future: use Tauri channel per run
  return subscribe<RunEvent>("run-event", handler);
}

/** Subscribe to confirmation requests from permissions guard */
export function onConfirmRequired(
  handler: (event: ConfirmRequiredEvent) => void,
) {
  return subscribe<ConfirmRequiredEvent>("confirm-required", handler);
}
