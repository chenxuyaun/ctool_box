# Skill Specification

> AI Toolbox v0.1.0 — last updated 2026-06-15

## Overview

A Skill is a reusable, versioned pipeline of steps that performs a specific task. Skills can be tested independently, bound to workflows, exported, and shared.

## Skill Entity

| Field | Type | Description |
|-------|------|-------------|
| `id` | UUID | Unique identifier |
| `name` | string | Display name |
| `description` | string | What this skill does |
| `triggerScenario` | string | When a user would use this skill |
| `inputSchema` | JSON Schema | Expected input parameters |
| `dependsTools` | string[] | Required tools (`file_read`, `model_call`, etc.) |
| `version` | string | Semantic version |
| `enabled` | boolean | Active/inactive |
| `steps` | SkillStep[] | Ordered execution steps |
| `testCases` | SkillTestCase[] | Test inputs and expected outputs |

## Skill Step Types

| Kind | Description | Config |
|------|-------------|--------|
| `text_input` | Prompt user for text | `{prompt: string}` |
| `file_read` | Read a file from workspace | `{path: string, encoding?: string}` |
| `text_process` | Transform text (regex, template, etc.) | `{operation: string, params: object}` |
| `model_call` | Call an AI model | `{modelConfigId: UUID, promptTemplate: string, temperature?: number}` |
| `prompt_template` | Render a prompt template | `{templateId: UUID}` |
| `condition` | Branch based on expression | `{expression: string, trueBranch: string, falseBranch: string}` |
| `loop` | Iterate over items | `{itemsSource: string, subSteps: SkillStepDef[], maxIterations: number}` |
| `output` | Produce final output | `{format: "json" \| "text"}` |
| `sub_skill_call` | Call another skill | `{skillId: UUID}` |

Each step has an `onError` policy: `abort` (stop), `skip` (continue to next), or `retry` (retry N times).

## Test Case

```json
{
  "id": "uuid",
  "name": "Basic translation",
  "input": {"text": "Hello", "sourceLang": "en", "targetLang": "zh"},
  "expected": {
    "status": "completed",
    "outputContains": ["你好"],
    "stepStatuses": {"0": "completed", "1": "completed"}
  }
}
```

## Execution Result (SkillRunResult)

```json
{
  "runId": "uuid",
  "skillId": "uuid",
  "skillName": "Translate Text",
  "status": "completed",
  "startedAt": "2026-06-15T00:00:00Z",
  "durationMs": 450,
  "input": {"text": "Hello"},
  "output": {"translated": "你好"},
  "stepResults": [
    {
      "stepId": "uuid",
      "orderIndex": 0,
      "kind": "text_input",
      "status": "completed",
      "input": {},
      "output": {"value": "Hello"},
      "durationMs": 100,
      "error": null
    }
  ]
}
```

## MVP Implementation (v0.1.0)

- Skills are defined and stored in SQLite (`skills`, `skill_steps`, `skill_test_cases` tables).
- The mock `SkillEngine` executes steps sequentially, generating deterministic outputs and step logs.
- Step logs are written to `run_step_logs` (append-only table).
- Run results are stored as `workflow_runs` and displayed in Run Logs.
- Step types `file_read`, `condition`, `loop`, `sub_skill_call` are defined but not executed by the mock engine (they return placeholder output).

## Future (v0.2+)

- Real `model_call` step (calls actual AI provider)
- Skill import/export (JSON or YAML format)
- Skill marketplace / sharing
- Sub-skill call with context passing
