// src/types/plugin.ts — Plugin manifest types (mirror design-spec §8)
import type { PluginPermissionDecl } from "./domain";

export interface PluginManifestFull {
  id: string;
  name: string;
  version: string;
  description: string;
  permissions: PluginPermissionDef[];
  entry: string;
  settingsSchema: Record<string, unknown>;
  builtin: boolean;
  enabled: boolean;
  icon?: string;
  homepage?: string;
  minAppVersion?: string;
}

export interface PluginPermissionDef {
  capability: PluginPermissionDecl;
  reason: string;
  required: boolean;
}

export const PLUGIN_TO_SYSTEM_CAPABILITY: Record<PluginPermissionDecl, string[]> = {
  fileRead: ["fs.read"],
  fileWrite: ["fs.write"],
  network: ["network"],
  modelCall: ["model.call"],
  shell: ["shell"],
  clipboard: ["clipboard"],
};
