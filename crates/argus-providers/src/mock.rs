use crate::types::{ChatRequest, ModelProvider, ProviderError, Usage};
use argus_core::ids::Timestamp;
use argus_core::models::{ProviderCheck, ProviderInfo, ProviderKind};

/// A deterministic, offline provider.
///
/// Its purpose is honest: it lets the whole chat path (storage, streaming IPC,
/// cancellation, persistence) be tested and demonstrated without downloading a
/// model or calling a network. It is clearly labelled in the UI and it never
/// pretends to be an LLM.
pub struct MockProvider {
    info: ProviderInfo,
}

impl Default for MockProvider {
    fn default() -> Self {
        Self::new()
    }
}

impl MockProvider {
    pub fn new() -> Self {
        Self {
            info: ProviderInfo {
                id: "mock".into(),
                label: "Mock (offline demo)".into(),
                kind: ProviderKind::Mock,
                base_url: None,
                models: vec!["mock-echo".into()],
                default_model: Some("mock-echo".into()),
                has_credential: false,
                is_local: true,
                enabled: true,
                last_check: None,
            },
        }
    }
}

impl ModelProvider for MockProvider {
    fn info(&self) -> ProviderInfo {
        self.info.clone()
    }

    fn stream(
        &self,
        request: &ChatRequest,
        sink: &mut dyn FnMut(&str) -> bool,
    ) -> Result<Usage, ProviderError> {
        let last_user = request
            .messages
            .iter()
            .rev()
            .find(|m| m.role == "user")
            .map(|m| m.content.as_str())
            .unwrap_or("(no message)");

        let reply = format!(
            "Mock provider — no model is running and nothing left this machine.\n\n\
             You said: “{}”\n\n\
             Wire up a local llama.cpp server or an OpenAI-compatible endpoint in Models to get a real answer. \
             Everything else on this screen (persistence, streaming, cancellation, context references) is real.",
            truncate(last_user, 500)
        );

        // Stream in small pieces to exercise the incremental IPC path.
        for piece in reply.split_inclusive(' ') {
            if !sink(piece) {
                break;
            }
        }
        Ok(Usage {
            prompt_tokens: Some(estimate_tokens(request)),
            completion_tokens: Some(reply.len() as u32 / 4),
        })
    }

    fn check(&self) -> Result<ProviderCheck, ProviderError> {
        Ok(ProviderCheck {
            at: Timestamp::now(),
            ok: true,
            message: "Mock provider is always available and always offline.".into(),
            latency_ms: Some(0),
        })
    }
}

fn truncate(input: &str, max: usize) -> String {
    if input.chars().count() <= max {
        return input.to_string();
    }
    let mut out: String = input.chars().take(max).collect();
    out.push('…');
    out
}

fn estimate_tokens(request: &ChatRequest) -> u32 {
    let chars: usize = request.messages.iter().map(|m| m.content.len()).sum();
    (chars / 4) as u32
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::ChatMessage;

    #[test]
    fn streams_a_reply_and_usage() {
        let provider = MockProvider::new();
        let mut collected = String::new();
        let usage = provider
            .stream(
                &ChatRequest::new(
                    "mock-echo",
                    vec![ChatMessage {
                        role: "user".into(),
                        content: "hello argus".into(),
                    }],
                ),
                &mut |delta| {
                    collected.push_str(delta);
                    true
                },
            )
            .expect("mock never fails");
        assert!(collected.contains("hello argus"));
        assert!(collected.contains("nothing left this machine"));
        assert!(usage.prompt_tokens.unwrap() > 0);
    }

    #[test]
    fn a_sink_returning_false_stops_the_stream_promptly() {
        let provider = MockProvider::new();
        let mut pieces = 0usize;
        let usage = provider
            .stream(
                &ChatRequest::new(
                    "mock-echo",
                    vec![ChatMessage {
                        role: "user".into(),
                        content: "hello".into(),
                    }],
                ),
                &mut |_delta| {
                    pieces += 1;
                    false
                },
            )
            .expect("stopping is not an error");
        assert_eq!(pieces, 1, "the provider stops on the first refusal");
        assert!(usage.completion_tokens.unwrap() > 0);
    }

    #[test]
    fn info_is_marked_local_and_offline() {
        let info = MockProvider::new().info();
        assert!(info.is_local);
        assert_eq!(info.kind, ProviderKind::Mock);
        assert!(!info.has_credential);
    }
}
