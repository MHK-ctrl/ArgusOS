use argus_core::models::{ProviderCheck, ProviderInfo};
use thiserror::Error;

#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ChatMessage {
    /// `system` | `user` | `assistant`.
    pub role: String,
    pub content: String,
}

#[derive(Debug, Clone)]
pub struct ChatRequest {
    pub model: String,
    pub messages: Vec<ChatMessage>,
    pub temperature: f32,
    pub max_tokens: u32,
}

impl ChatRequest {
    pub fn new(model: impl Into<String>, messages: Vec<ChatMessage>) -> Self {
        Self {
            model: model.into(),
            messages,
            temperature: 0.3,
            max_tokens: 1024,
        }
    }
}

#[derive(Debug, Clone, Default, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Usage {
    pub prompt_tokens: Option<u32>,
    pub completion_tokens: Option<u32>,
}

#[derive(Debug, Error)]
pub enum ProviderError {
    #[error("provider is not configured")]
    NotConfigured,
    #[error("provider rejected the request: {0}")]
    Rejected(String),
    #[error("network error: {0}")]
    Network(String),
    #[error("provider returned an unreadable response: {0}")]
    BadResponse(String),
    #[error("cancelled")]
    Cancelled,
    #[error("this provider does not support {0}")]
    Unsupported(&'static str),
}

/// Implementors must be safe to call from a background thread and must never
/// log credentials. `sink` receives incremental text deltas.
pub trait ModelProvider: Send + Sync {
    fn info(&self) -> ProviderInfo;

    /// Stream a completion. The method returns once the stream ends.
    fn stream(
        &self,
        request: &ChatRequest,
        sink: &mut dyn FnMut(&str) -> bool,
    ) -> Result<Usage, ProviderError>;

    /// Cheap liveness/credential check used by the Models screen.
    fn check(&self) -> Result<ProviderCheck, ProviderError>;

    /// Advisory list of model ids. Providers without a listing endpoint return
    /// the models declared in their configuration.
    fn list_models(&self) -> Result<Vec<String>, ProviderError> {
        Ok(self.info().models)
    }
}
