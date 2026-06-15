import { apiInvoke } from "./client";
import type { Paginated } from "@/types/common";
import type { Skill } from "@/types/domain";
import type { CreateSkillInput, RunSkillTestInput } from "@/types/api";
import type { SkillRunResult } from "@/types/skill";

export async function listSkills(): Promise<Paginated<Skill>> {
  return apiInvoke<Paginated<Skill>>("list_skills");
}
export async function createSkill(input: CreateSkillInput): Promise<Skill> {
  return apiInvoke<Skill>("create_skill", input as unknown as Record<string, unknown>);
}
export async function updateSkill(id: string, input: Partial<CreateSkillInput & { enabled: boolean }>): Promise<Skill> {
  return apiInvoke<Skill>("update_skill", { id, ...input } as unknown as Record<string, unknown>);
}
export async function deleteSkill(id: string): Promise<null> {
  return apiInvoke<null>("delete_skill", { id });
}
export async function runSkillTest(input: RunSkillTestInput): Promise<SkillRunResult> {
  return apiInvoke<SkillRunResult>("run_skill_test", input as unknown as Record<string, unknown>);
}
// Generic invoke for skill sub-commands
export async function invokeSkillCmd<T>(cmd: string, args: Record<string, unknown>): Promise<T> {
  return apiInvoke<T>(cmd, args);
}
