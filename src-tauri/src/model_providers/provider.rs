// ModelProvider trait + request/response types
use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use tokio::sync::mpsc;
use uuid::Uuid;

use crate::domain::{model_provider::ProviderKind, secret_ref::SecretRef};

// ─── Types ───

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProviderCapabilities {
    pub supports_streaming: bool,
    pub supports_tools: bool,
    pub supports_vision: bool,
    pub supports_json_mode: bool,
    pub max_context_length: usize,
    pub max_output_tokens: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatRequest {
    pub model: String,
    pub messages: Vec<ChatMessage>,
    pub tools: Option<Vec<ToolSpec>>,
    pub temperature: Option<f32>,
    pub max_tokens: Option<u32>,
    pub stop_sequences: Option<Vec<String>>,
    pub response_format: Option<ResponseFormat>,
    pub provider_options: serde_json::Value,
}

impl ChatRequest {
    pub fn simple(model: &str, user_message: &str) -> Self {
        ChatRequest {
            model: model.into(),
            messages: vec![ChatMessage {
                role: MessageRole::User,
                content: MessageContent::Text(user_message.into()),
                name: None,
                tool_call_id: None,
            }],
            tools: None,
            temperature: None,
            max_tokens: None,
            stop_sequences: None,
            response_format: None,
            provider_options: serde_json::Value::Null,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatResponse {
    pub id: String,
    pub model: String,
    pub choices: Vec<ChatChoice>,
    pub usage: Option<TokenUsage>,
    pub finish_reason: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatChoice {
    pub index: usize,
    pub message: ChatMessage,
    pub finish_reason: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatMessage {
    pub role: MessageRole,
    pub content: MessageContent,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool_call_id: Option<String>,
}

impl ChatMessage {
    pub fn content_text(&self) -> Option<&str> {
        match &self.content {
            MessageContent::Text(t) => Some(t),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum MessageContent {
    Text(String),
    Blocks(Vec<ContentBlock>),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ContentBlock {
    Text {
        text: String,
    },
    #[serde(rename = "image_url")]
    ImageUrl {
        image_url: ImageUrl,
    },
    ToolUse {
        id: String,
        name: String,
        input: serde_json::Value,
    },
    ToolResult {
        tool_use_id: String,
        content: String,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImageUrl {
    pub url: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MessageRole {
    System,
    User,
    Assistant,
    Tool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolSpec {
    #[serde(rename = "type")]
    pub tool_type: String,
    pub function: FunctionSpec,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FunctionSpec {
    pub name: String,
    pub description: String,
    pub parameters: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TokenUsage {
    pub input_tokens: u32,
    pub output_tokens: u32,
    pub cache_read_tokens: Option<u32>,
    pub cache_write_tokens: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ResponseFormat {
    Text,
    JsonObject,
    JsonSchema { schema: serde_json::Value },
}

// ─── Stream Events ───

pub type ModelEventSink = mpsc::Sender<ModelEvent>;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ModelEvent {
    Started {
        request_id: String,
    },
    TokenDelta {
        delta: String,
        index: usize,
    },
    ToolCallDelta {
        id: String,
        name: Option<String>,
        arguments_delta: String,
    },
    ToolCallComplete {
        id: String,
        name: String,
        arguments: serde_json::Value,
    },
    Usage {
        usage: TokenUsage,
    },
    Finished {
        finish_reason: String,
    },
    Error {
        code: String,
        message: String,
        retryable: bool,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelInfo {
    pub id: String,
    pub name: String,
    pub context_length: usize,
    pub max_output_tokens: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RequestContext {
    pub request_id: Uuid,
    pub run_id: Option<Uuid>,
    pub timeout_ms: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatResponseSummary {
    pub id: String,
    pub finish_reason: Option<String>,
    pub usage: Option<TokenUsage>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelPricing {
    pub input_per_1k: f64,
    pub output_per_1k: f64,
    pub currency: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum CredentialStatus {
    Valid,
    Invalid { reason: String },
    Unknown,
}

#[derive(Debug, Clone, thiserror::Error)]
pub enum ModelError {
    #[error("timeout after {0}ms")]
    Timeout(u64),
    #[error("rate limited")]
    RateLimited,
    #[error("auth error: {0}")]
    AuthError(String),
    #[error("invalid response: {0}")]
    InvalidResponse(String),
    #[error("network error: {0}")]
    NetworkError(String),
    #[error("request cancelled")]
    Cancelled,
    #[error("provider error: code={code} message={message}")]
    ProviderError { code: String, message: String },
    #[error("internal error: {0}")]
    Internal(String),
}

impl ModelError {
    pub fn retryable(&self) -> bool {
        matches!(
            self,
            ModelError::Timeout(_) | ModelError::RateLimited | ModelError::NetworkError(_)
        )
    }
}

// ─── Provider Trait ───

#[async_trait]
pub trait ModelProvider: Send + Sync {
    fn id(&self) -> &str;
    fn kind(&self) -> ProviderKind;
    fn capabilities(&self) -> ProviderCapabilities;
    async fn list_models(&self) -> Result<Vec<ModelInfo>, ModelError>;
    async fn validate_credentials(
        &self,
        secret: &SecretRef,
    ) -> Result<CredentialStatus, ModelError>;
    async fn complete(
        &self,
        req: ChatRequest,
        ctx: &RequestContext,
    ) -> Result<ChatResponse, ModelError>;
    async fn stream(
        &self,
        req: ChatRequest,
        ctx: &RequestContext,
        sink: ModelEventSink,
    ) -> Result<ChatResponseSummary, ModelError>;
    async fn cancel(&self, request_id: Uuid) -> Result<(), ModelError>;
    fn pricing(&self, model: &str) -> Option<ModelPricing>;
}
