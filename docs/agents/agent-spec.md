# Agent Specification

> AI Toolbox v0.1.0 — last updated 2026-06-15

## Overview

An Agent is a configured AI persona with a role, system prompt, tool permissions, memory settings, and execution strategy. Agents can be tested independently and invoked from workflows.

## Agent Entity

| Field | Type | Description |
|-------|------|-------------|
| `id` | UUID | Unique identifier |
| `name` | string | Display name |
| `role` | string | E.g. "File Organizer", "Code Reviewer" |
| `systemPrompt` | string | System-level instructions (supports `{{variable}}`) |
| `allowedTools` | string[] | Tools the agent can invoke (`file_read`, `model_call`, `web_search`) |
| `permissionScope` | object | Per-capability scope restrictions |
| `memoryConfig` | object | Memory type and parameters |
| `strategy` | object | Execution behavior (retries, timeout, stop conditions) |
| `enabled` | boolean | Active/inactive |

## Tool Permissions

Each capability the agent uses has a tool permission record:

| Field | Type | Description |
|-------|------|-------------|
| `capability` | Capability | `fs.read`, `fs.write`, `network`, `model.call`, `clipboard`, `shell` |
| `allowed` | boolean | Whether the agent can use this capability |
| `requireConfirm` | boolean | Whether each use requires user confirmation |
| `scope` | object (optional) | Restrictions: `allowedPaths`, `allowedDomains`, `allowedCommands`, `maxFileSizeBytes` |

## Memory Config

| Type | Description | Parameters |
|------|-------------|------------|
| `none` | No memory between turns | — |
| `sliding_window` | Keep last N turns | `maxTurns: number` |
| `summary` | Summarize conversation periodically | `maxTurns`, `summaryModel: string` |
| `vector` | Vector embedding-based memory (future) | `embeddingModel`, `topK`, `similarityThreshold` |

Common field: `persist: boolean` — whether memory survives app restart.

## Strategy

| Field | Type | Description |
|-------|------|-------------|
| `maxRetries` | number | Max retry attempts on tool failure |
| `timeoutMs` | number | Per-tool-call timeout |
| `stopCondition` | string | When to stop (e.g. "task_done", "max_turns_reached") |
| `toolCallPolicy` | `sequential` \| `parallel` | Execute tools one at a time or concurrently |
| `errorPolicy` | `abort` \| `retry` \| `skip` \| `ask_user` | Behavior on tool error |

## Agent Test

An agent test sends a user message and observes the conversation:

```json
{
  "testId": "uuid",
  "agentId": "uuid",
  "agentName": "Code Reviewer",
  "status": "completed",
  "testCase": {
    "userMessage": "Review this code for bugs",
    "expectedBehaviors": ["identifies null reference", "suggests fix"],
    "expectedToolCalls": ["file_read"],
    "maxTurns": 5
  },
  "conversation": [
    {"turnIndex": 0, "role": "user", "content": "Review this code..."},
    {"turnIndex": 1, "role": "assistant", "content": "I'll analyze the code..."},
    {"turnIndex": 2, "role": "tool", "content": "[file_read output]"}
  ],
  "toolCalls": [
    {
      "id": "uuid",
      "toolName": "file_read",
      "input": {"path": "src/main.rs"},
      "output": {"content": "..."},
      "permissionChecked": true,
      "permissionResult": "allowed"
    }
  ],
  "summary": {
    "totalTurns": 4,
    "totalToolCalls": 1,
    "tokensUsed": {"input": 50, "output": 120},
    "cost": 0.0
  }
}
```

## Multi-Agent Collaboration (v0.6+ Future)

Reserved types (defined but not implemented):

```typescript
interface MultiAgentSession {
  sessionId: string;
  agents: MultiAgentRole[];
  coordinator: CoordinatorConfig;
  communicationMode: "broadcast" | "directed" | "hierarchical";
  turns: MultiAgentTurn[];
}

interface CoordinatorConfig {
  type: "round_robin" | "llm_coordinator" | "fixed_sequence";
  maxRounds: number;
  aggregationStrategy: "last" | "vote" | "llm_summary";
}
```

## MVP Implementation (v0.1.0)

- Agents are stored in SQLite (`agents`, `agent_tool_permissions` tables).
- The mock `AgentEngine` generates 4-turn conversations with simulated tool calls.
- No real LLM calls, no real tool execution.
- Agent memory types `summary` and `vector` are defined in the enum but not implemented.
- Multi-agent collaboration is not implemented.

## Future (v0.3+)

- Real model calls for agent conversation loop
- Tool execution (file_read, web_search via real providers)
- Memory persistence across sessions
- Multi-agent coordinator (round-robin + LLM judge)
