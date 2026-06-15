// Shared types for ModelProvider — re-export from provider.rs
pub use super::provider::{
    ChatChoice, ChatMessage, ChatRequest, ChatResponse, ChatResponseSummary, ContentBlock,
    CredentialStatus, FunctionSpec, ImageUrl, MessageContent, MessageRole, ModelError, ModelEvent,
    ModelEventSink, ModelInfo, ModelPricing, ProviderCapabilities, RequestContext, ResponseFormat,
    TokenUsage, ToolSpec,
};
