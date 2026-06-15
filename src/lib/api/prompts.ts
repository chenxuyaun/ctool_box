// src/lib/api/prompts.ts — Prompt template commands
import { apiInvoke } from "./client";
import type { Paginated } from "@/types/common";
import type { PromptTemplate } from "@/types/domain";
import type { CreatePromptInput, UpdatePromptInput } from "@/types/api";

export async function listPrompts(category?: string): Promise<Paginated<PromptTemplate>> {
  return apiInvoke<Paginated<PromptTemplate>>("list_prompts", category ? { category } : {});
}
export async function createPrompt(input: CreatePromptInput): Promise<PromptTemplate> {
  return apiInvoke<PromptTemplate>("create_prompt", input as unknown as Record<string, unknown>);
}
export async function updatePrompt(input: UpdatePromptInput): Promise<PromptTemplate> {
  return apiInvoke<PromptTemplate>("update_prompt", input as unknown as Record<string, unknown>);
}
export async function deletePrompt(id: string): Promise<null> {
  return apiInvoke<null>("delete_prompt", { id });
}
