// src/lib/permissions/guard.ts — Frontend permission gating (UI layer only)
// Disables buttons / shows confirm dialogs. Real enforcement in Rust.
import { Capability, HIGH_RISK_CAPABILITIES } from "@/types/permission";

/** Whether a capability requires user confirmation before executing */
export function requiresConfirm(capability: Capability): boolean {
  return HIGH_RISK_CAPABILITIES.includes(capability);
}

/** Whether a capability is safe to execute without any UI prompt */
export function isAutoAllowed(capability: Capability): boolean {
  return capability === Capability.FsRead;
}

/** Check if the current actor context has a specific capability (stub — real check in Rust) */
export function hasCapability(_capability: Capability): boolean {
  // MVP: always returns true for UI rendering; Rust guard is the authoritative check
  return true;
}
