// src/lib/events/bus.ts — Tauri event listen() / channel wrapper
import { listen, type UnlistenFn } from "@tauri-apps/api/event";

/**
 * Subscribe to a Tauri event. Returns the unlisten function for cleanup.
 * This is the single entry point for all Rust→frontend event subscriptions.
 */
export function subscribe<T>(eventName: string, handler: (payload: T) => void): Promise<UnlistenFn> {
  return listen<T>(eventName, (event) => {
    handler(event.payload);
  });
}
