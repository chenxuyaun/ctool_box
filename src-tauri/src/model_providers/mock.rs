// Mock ModelProvider — deterministic mock for MVP testing
use async_trait::async_trait;
use uuid::Uuid;

use super::provider::{
    ChatRequest, ChatResponse, ChatResponseSummary, CredentialStatus, ModelError, ModelEvent,
    ModelEventSink, ModelInfo, ModelPricing, ModelProvider, ProviderCapabilities, RequestContext,
};
use crate::domain::model_provider::ProviderKind;

pub struct MockProvider {
    pub id: String,
}

#[async_trait]
impl ModelProvider for MockProvider {
    fn id(&self) -> &str {
        &self.id
    }
    fn kind(&self) -> ProviderKind {
        ProviderKind::Custom
    }

    fn capabilities(&self) -> ProviderCapabilities {
        ProviderCapabilities {
            supports_streaming: true,
            supports_tools: false,
            supports_vision: false,
            supports_json_mode: false,
            max_context_length: 8192,
            max_output_tokens: 2048,
        }
    }

    async fn list_models(&self) -> Result<Vec<ModelInfo>, ModelError> {
        Ok(vec![ModelInfo {
            id: "mock-gpt-4o".into(),
            name: "Mock GPT-4o".into(),
            context_length: 8192,
            max_output_tokens: 2048,
        }])
    }

    async fn validate_credentials(
        &self,
        _secret: &crate::domain::secret_ref::SecretRef,
    ) -> Result<CredentialStatus, ModelError> {
        Ok(CredentialStatus::Valid)
    }

    async fn complete(
        &self,
        req: ChatRequest,
        _ctx: &RequestContext,
    ) -> Result<ChatResponse, ModelError> {
        let content = format!(
            "[Mock] Response to: {}",
            req.messages
                .last()
                .map(|m| m.content_text().unwrap_or(""))
                .unwrap_or("")
        );
        Ok(ChatResponse {
            id: Uuid::new_v4().to_string(),
            model: req.model,
            choices: vec![super::provider::ChatChoice {
                index: 0,
                message: super::provider::ChatMessage {
                    role: super::provider::MessageRole::Assistant,
                    content: super::provider::MessageContent::Text(content),
                    name: None,
                    tool_call_id: None,
                },
                finish_reason: Some("stop".into()),
            }],
            usage: Some(super::provider::TokenUsage {
                input_tokens: 10,
                output_tokens: 20,
                cache_read_tokens: None,
                cache_write_tokens: None,
            }),
            finish_reason: Some("stop".into()),
        })
    }

    async fn stream(
        &self,
        req: ChatRequest,
        _ctx: &RequestContext,
        sink: ModelEventSink,
    ) -> Result<ChatResponseSummary, ModelError> {
        let request_id = Uuid::new_v4().to_string();
        let _ = sink.send(ModelEvent::Started {
            request_id: request_id.clone(),
        });
        let text = format!(
            "[Mock] Response to: {}",
            req.messages
                .last()
                .map(|m| m.content_text().unwrap_or(""))
                .unwrap_or("")
        );
        for word in text.split(' ') {
            let _ = sink.send(ModelEvent::TokenDelta {
                delta: format!("{word} "),
                index: 0,
            });
        }
        let _ = sink.send(ModelEvent::Finished {
            finish_reason: "stop".into(),
        });
        Ok(ChatResponseSummary {
            id: request_id,
            finish_reason: Some("stop".into()),
            usage: Some(super::provider::TokenUsage {
                input_tokens: 10,
                output_tokens: 20,
                cache_read_tokens: None,
                cache_write_tokens: None,
            }),
        })
    }

    async fn cancel(&self, _request_id: Uuid) -> Result<(), ModelError> {
        Ok(())
    }

    fn pricing(&self, _model: &str) -> Option<ModelPricing> {
        Some(ModelPricing {
            input_per_1k: 0.0,
            output_per_1k: 0.0,
            currency: "USD".into(),
        })
    }
}
