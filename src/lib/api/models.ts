// src/lib/api/models.ts — Model provider / config / secret commands
import { apiInvoke } from "./client";
import type { Paginated } from "@/types/common";
import type { ModelProvider, ModelConfig, SecretRef } from "@/types/domain";
import type { CreateModelProviderInput, UpdateModelProviderInput, CreateModelConfigInput, UpdateModelConfigInput, CreateSecretRefInput } from "@/types/api";

// ─── Providers ───
export async function listProviders(): Promise<Paginated<ModelProvider>> {
  return apiInvoke<Paginated<ModelProvider>>("list_providers");
}
export async function createProvider(input: CreateModelProviderInput): Promise<ModelProvider> {
  return apiInvoke<ModelProvider>("create_provider", input as unknown as Record<string, unknown>);
}
export async function updateProvider(input: UpdateModelProviderInput): Promise<ModelProvider> {
  return apiInvoke<ModelProvider>("update_provider", input as unknown as Record<string, unknown>);
}
export async function deleteProvider(id: string): Promise<null> {
  return apiInvoke<null>("delete_provider", { id });
}

// ─── Configs ───
export async function listConfigs(providerId?: string): Promise<Paginated<ModelConfig>> {
  return apiInvoke<Paginated<ModelConfig>>("list_configs", providerId ? { providerId } : {});
}
export async function createConfig(input: CreateModelConfigInput): Promise<ModelConfig> {
  return apiInvoke<ModelConfig>("create_config", input as unknown as Record<string, unknown>);
}
export async function updateConfig(input: UpdateModelConfigInput): Promise<ModelConfig> {
  return apiInvoke<ModelConfig>("update_config", input as unknown as Record<string, unknown>);
}
export async function deleteConfig(id: string): Promise<null> {
  return apiInvoke<null>("delete_config", { id });
}

// ─── Secrets ───
export async function listSecretRefs(): Promise<SecretRef[]> {
  return apiInvoke<SecretRef[]>("list_secret_refs");
}
export async function createSecretRef(input: CreateSecretRefInput): Promise<SecretRef> {
  return apiInvoke<SecretRef>("create_secret_ref", input as unknown as Record<string, unknown>);
}
export async function deleteSecretRef(id: string): Promise<null> {
  return apiInvoke<null>("delete_secret_ref", { id });
}
