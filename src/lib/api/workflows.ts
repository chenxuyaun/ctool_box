import { apiInvoke } from "./client";
import type { Paginated } from "@/types/common";
import type { AuditLog, Workflow, WorkflowNode, WorkflowRun } from "@/types/domain";
import type { CreateWorkflowInput, AddWorkflowNodeInput, RunWorkflowInput } from "@/types/api";

export async function listWorkflows(): Promise<Paginated<Workflow>> {
  return apiInvoke<Paginated<Workflow>>("list_workflows");
}
export async function createWorkflow(input: CreateWorkflowInput): Promise<Workflow> {
  return apiInvoke<Workflow>("create_workflow", input as unknown as Record<string, unknown>);
}
export async function updateWorkflow(id: string, input: Partial<CreateWorkflowInput>): Promise<Workflow> {
  return apiInvoke<Workflow>("update_workflow", { id, ...input } as unknown as Record<string, unknown>);
}
export async function deleteWorkflow(id: string): Promise<null> {
  return apiInvoke<null>("delete_workflow", { id });
}
export async function addNode(input: AddWorkflowNodeInput): Promise<WorkflowNode> {
  return apiInvoke<WorkflowNode>("add_workflow_node", input as unknown as Record<string, unknown>);
}
export async function deleteNode(id: string): Promise<null> {
  return apiInvoke<null>("delete_workflow_node", { id });
}
export async function runWorkflow(input: RunWorkflowInput): Promise<Record<string, unknown>> {
  return apiInvoke<Record<string, unknown>>("run_workflow", input as unknown as Record<string, unknown>);
}
export async function listRunLogs(workflowId?: string, status?: string): Promise<WorkflowRun[]> {
  return apiInvoke<WorkflowRun[]>("list_run_logs", { workflowId, status });
}
export async function getRunLog(runId: string): Promise<WorkflowRun | null> {
  return apiInvoke<WorkflowRun | null>("get_run_log", { runId });
}
export async function getRunStepLogs(runId: string): Promise<unknown> {
  return apiInvoke<unknown>("get_run_step_logs", { runId });
}
export async function invokeWorkflowCmd<T>(cmd: string, args: Record<string, unknown>): Promise<T> {
  return apiInvoke<T>(cmd, args);
}

// ─── Audit Logs ───
export async function listAuditLogs(limit?: number): Promise<AuditLog[]> {
  return apiInvoke<AuditLog[]>("list_audit_logs", { limit: limit ?? 50 });
}
