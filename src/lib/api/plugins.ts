// src/lib/api/plugins.ts — Plugin list commands (read-only for MVP)
import { apiInvoke } from "./client";
import type { PluginManifest } from "@/types/domain";

export async function listPlugins(): Promise<PluginManifest[]> {
  return apiInvoke<PluginManifest[]>("list_plugins");
}
export async function getPluginManifest(id: string): Promise<PluginManifest> {
  return apiInvoke<PluginManifest>("get_plugin_manifest", { id });
}
