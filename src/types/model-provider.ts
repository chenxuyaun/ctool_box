// src/types/model-provider.ts — ModelProvider protocol types (mirror design-spec §9)
import type { ProviderKind } from "./domain";

// ─── Messages ───
export type MessageRole = "system" | "user" | "assistant" | "tool";

export interface ChatMessage {
  role: MessageRole;
  content: string | ContentBlock[];
  name?: string;
  toolCallId?: string;
}

export interface ContentBlock {
  type: "text" | "image_url" | "tool_use" | "tool_result";
  text?: string;
  imageUrl?: { url: string; detail?: "low" | "high" | "auto" };
  toolUse?: { id: string; name: string; input: Record<string, unknown> };
  toolResult?: { toolUseId: string; content: string };
}

// ─── Tools ───
export interface ToolSpec {
  type: "function";
  function: {
    name: string;
    description: string;
    parameters: Record<string, unknown>;
  };
}

// ─── Request / Response ───
export interface ChatRequest {
  model: string;
  messages: ChatMessage[];
  tools?: ToolSpec[];
  temperature?: number;
  maxTokens?: number;
  stopSequences?: string[];
  responseFormat?: { type: "text" | "json_object" | "json_schema"; schema?: Record<string, unknown> };
  providerOptions?: Record<string, unknown>;
}

export interface ChatResponse {
  id: string;
  model: string;
  choices: ChatChoice[];
  usage?: TokenUsage;
  finishReason?: string;
}

export interface ChatChoice {
  index: number;
  message: ChatMessage;
  finishReason?: string;
}

export interface TokenUsage {
  inputTokens: number;
  outputTokens: number;
  cacheReadTokens?: number;
  cacheWriteTokens?: number;
}

// ─── Stream Events ───
export type ModelStreamEvent =
  | { type: "started"; requestId: string }
  | { type: "token_delta"; delta: string; index: number }
  | { type: "tool_call_delta"; id: string; name?: string; arguments_delta: string }
  | { type: "tool_call_complete"; id: string; name: string; arguments: Record<string, unknown> }
  | { type: "usage"; usage: TokenUsage }
  | { type: "finished"; finishReason: string }
  | { type: "error"; code: string; message: string; retryable: boolean };

// ─── Provider Info (frontend mirror) ───
export interface ModelProviderInfo {
  id: string;
  kind: ProviderKind;
  capabilities: ProviderCapabilities;
}

export interface ProviderCapabilities {
  supportsStreaming: boolean;
  supportsTools: boolean;
  supportsVision: boolean;
  supportsJsonMode: boolean;
  maxContextLength: number;
  maxOutputTokens: number;
}
