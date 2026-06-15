// src/lib/api/settings.ts — App settings commands
import { apiInvoke } from "./client";
import type { AppSetting } from "@/types/domain";
import type { SetSettingInput } from "@/types/api";

export async function getSetting(key: string): Promise<AppSetting | null> {
  return apiInvoke<AppSetting | null>("get_setting", { key });
}
export async function setSetting(input: SetSettingInput): Promise<null> {
  return apiInvoke<null>("set_setting", input as unknown as Record<string, unknown>);
}
export async function listSettings(): Promise<AppSetting[]> {
  return apiInvoke<AppSetting[]>("list_settings");
}
