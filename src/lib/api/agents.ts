// src/lib/api/agents.ts — Agent CRUD + test commands
import { apiInvoke } from "./client";
import type { Paginated } from "@/types/common";
import type { Agent } from "@/types/domain";
import type { CreateAgentInput, RunAgentTestInput } from "@/types/api";
import type { AgentTestResult } from "@/types/agent";

export async function listAgents(): Promise<Paginated<Agent>> {
  return apiInvoke<Paginated<Agent>>("list_agents");
}
export async function createAgent(input: CreateAgentInput): Promise<Agent> {
  return apiInvoke<Agent>("create_agent", input as unknown as Record<string, unknown>);
}
export async function updateAgent(id: string, input: Partial<CreateAgentInput>): Promise<Agent> {
  return apiInvoke<Agent>("update_agent", { id, ...input });
}
export async function deleteAgent(id: string): Promise<null> {
  return apiInvoke<null>("delete_agent", { id });
}
export async function runAgentTest(input: RunAgentTestInput): Promise<AgentTestResult> {
  return apiInvoke<AgentTestResult>("run_agent_test", input as unknown as Record<string, unknown>);
}
