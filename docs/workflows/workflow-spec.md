# Workflow Specification

> AI Toolbox v0.1.0 — last updated 2026-06-15

## Overview

A Workflow is an ordered (or graph-based) sequence of nodes that orchestrate a multi-step AI task. Each node has a type, configuration, and can produce output consumed by downstream nodes.

## Workflow Entity

| Field | Type | Description |
|-------|------|-------------|
| `id` | UUID | Unique identifier |
| `name` | string | Display name |
| `description` | string | What this workflow does |
| `layout` | `list` \| `graph` | MVP: `list` only. `graph` reserved for future canvas. |
| `version` | string | Semantic version |
| `nodes` | WorkflowNode[] | Ordered execution nodes |

## Node Types

### MVP (Implemented in mock engine)

| Type | Description | Config |
|------|-------------|--------|
| `text_input` | User-provided text | `{label, placeholder?, defaultValue?, required, multiline}` |
| `prompt_template` | Render a prompt with variables | `{promptTemplateId, variableOverrides?}` |
| `model_call` | Call an AI model | `{modelConfigId, temperature?, maxTokens?, inputMapping}` |
| `skill_call` | Invoke a skill | `{skillId, inputMapping, timeoutMs?}` |
| `agent_call` | Invoke an agent | `{agentId, taskDescription, maxTurns?, timeoutMs?}` |
| `output` | Aggregate and format results | `{format: "json"\|"text"\|"markdown", template?, collectFrom?}` |

### Future (Defined but not executed)

| Type | Description |
|------|-------------|
| `file_read` | Read a file from workspace |
| `text_process` | Transform text |
| `translate` | Translate text via model |
| `condition` | Branch based on runtime expression |
| `loop` | Iterate over collection |
| `export` | Write output to file |

## Node Structure

```json
{
  "id": "uuid",
  "workflowId": "uuid",
  "orderIndex": 0,
  "type": "text_input",
  "config": {"label": "Enter text to translate", "required": true},
  "nextOnSuccess": null,
  "nextOnFailure": null
}
```

The `nextOnSuccess` / `nextOnFailure` fields support branching in future `graph` layouts. In `list` layout, nodes execute sequentially by `orderIndex`.

## Workflow Context

All nodes share a context object:

```typescript
interface WorkflowContext {
  workflowId: string;
  runId: string;
  variables: Record<string, string>;        // User input + accumulated outputs
  nodeOutputs: Record<string, object>;       // nodeId → output
  globals: Record<string, unknown>;          // Cross-node shared state (use sparingly)
}
```

## Error Handling

Standard error codes:

| Code | Description | Retryable |
|------|-------------|-----------|
| `PERMISSION_DENIED` | Capability not authorized | No |
| `MODEL_TIMEOUT` | Model call timed out | Yes |
| `MODEL_RATE_LIMITED` | API rate limit hit | Yes |
| `MODEL_AUTH_ERROR` | Invalid API key | No |
| `MODEL_INVALID_RESPONSE` | Model returned malformed data | Yes |
| `SKILL_NOT_FOUND` | Referenced skill does not exist | No |
| `AGENT_NOT_FOUND` | Referenced agent does not exist | No |
| `SKILL_STEP_FAILED` | A skill step execution failed | Depends on `onError` |
| `AGENT_TOOL_DENIED` | Agent tool call rejected | No |
| `NODE_INPUT_MISSING` | Required input not provided | No |
| `NODE_CONFIG_INVALID` | Node configuration is malformed | No |
| `WORKFLOW_CANCELLED` | User cancelled execution | No |
| `INTERNAL_ERROR` | Unexpected internal failure | No |

## Run Lifecycle

1. User triggers `run_workflow(workflowId, input)`
2. Engine creates `workflow_runs` row (status: `running`)
3. For each node in order:
   a. Create `workflow_run_steps` row (status: `running`)
   b. Execute node logic → produce output
   c. Append entries to `run_step_logs` (append-only)
   d. Update step status to `completed` or `failed`
4. Update run status to `completed` or `failed`
5. Write `audit_logs` entry
6. Return result to frontend

## MVP Implementation (v0.1.0)

- Only `list` layout is supported.
- 6 node types are implemented in the mock engine: `text_input`, `prompt_template`, `model_call`, `skill_call`, `agent_call`, `output`.
- Each node produces deterministic mock output.
- Execution logs are written to `workflow_runs`, `workflow_run_steps`, and `run_step_logs`.
- Node branching (`nextOnSuccess`/`nextOnFailure`) is stored but not used in list mode.
- No file_read, condition, loop, or export execution.

## Future (v0.6+)

- `graph` layout with visual node editor
- Condition and loop node execution
- Node branching with parallel execution paths
- Workflow templates and import/export
