// src/lib/api/client.ts — Unified Tauri invoke() wrapper
import { invoke } from "@tauri-apps/api/core";

/**
 * Typed invoke helper. Throws on error.
 * This is the single entry point for all frontend→backend communication.
 */
export async function apiInvoke<T>(command: string, args?: Record<string, unknown>): Promise<T> {
  return invoke<T>(command, args);
}
