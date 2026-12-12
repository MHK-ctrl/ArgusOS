//! Model-provider abstraction.
//!
//! One trait, several adapters. The router never silently falls back to a
//! different provider: if the selected provider fails, the caller gets the
//! error, because silently sending the same prompt to a cloud vendor would be a
//! privacy bug.

mod mock;
mod openai;
mod registry;
mod types;

pub use mock::MockProvider;
pub use openai::{is_loopback_url, looks_like_local_kind, OpenAiCompatProvider};
pub use registry::{ProviderRegistry, Route, RouteError};
pub use types::{ChatMessage, ChatRequest, ModelProvider, ProviderError, Usage};
