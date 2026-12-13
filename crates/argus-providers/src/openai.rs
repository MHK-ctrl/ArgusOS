use crate::types::{ChatRequest, ModelProvider, ProviderError, Usage};
use argus_core::ids::Timestamp;
use argus_core::models::{ProviderCheck, ProviderInfo, ProviderKind};
use std::io::{BufRead, BufReader, Read};
use std::time::{Duration, Instant};

/// Any endpoint that speaks OpenAI's `/chat/completions` protocol: a hosted
/// vendor, an on-prem gateway, or a local llama.cpp server.
///
/// The base URL is used verbatim (including any `/v1` suffix) so the same
/// adapter works for `http://127.0.0.1:8080/v1` and `https://api.example.com/v1`.
pub struct OpenAiCompatProvider {
    info: ProviderInfo,
    api_key: Option<String>,
    client: reqwest::blocking::Client,
}

impl OpenAiCompatProvider {
    pub fn new(info: ProviderInfo, api_key: Option<String>) -> Result<Self, ProviderError> {
        if info.base_url.is_none() {
            return Err(ProviderError::NotConfigured);
        }
        let client = reqwest::blocking::Client::builder()
            .connect_timeout(Duration::from_secs(10))
            // Generous read timeout: local models on a laptop are slow.
            .timeout(Duration::from_secs(300))
            .user_agent("ArgusOS/0.1 (+https://github.com/argusos/argusos)")
            .build()
            .map_err(|e| ProviderError::Network(e.to_string()))?;
        Ok(Self {
            info,
            api_key,
            client,
        })
    }

    fn base(&self) -> Result<&str, ProviderError> {
        self.info
            .base_url
            .as_deref()
            .ok_or(ProviderError::NotConfigured)
    }

    fn endpoint(&self, path: &str) -> Result<String, ProviderError> {
        let base = self.base()?;
        Ok(format!(
            "{}/{}",
            base.trim_end_matches('/'),
            path.trim_start_matches('/')
        ))
    }

    fn auth(
        &self,
        request: reqwest::blocking::RequestBuilder,
    ) -> reqwest::blocking::RequestBuilder {
        match &self.api_key {
            Some(key) if !key.is_empty() => request.bearer_auth(key),
            _ => request,
        }
    }

    /// Bounded error body so a provider cannot flood the UI (or the log) with
    /// an enormous HTML page.
    fn read_error_body(response: reqwest::blocking::Response) -> String {
        let mut text = String::new();
        let _ = response.take(600).read_to_string(&mut text);
        text.replace('\n', " ").trim().to_string()
    }
}

impl ModelProvider for OpenAiCompatProvider {
    fn info(&self) -> ProviderInfo {
        self.info.clone()
    }

    fn stream(
        &self,
        request: &ChatRequest,
        sink: &mut dyn FnMut(&str) -> bool,
    ) -> Result<Usage, ProviderError> {
        let url = self.endpoint("chat/completions")?;
        let body = serde_json::json!({
            "model": request.model,
            "messages": request.messages,
            "stream": true,
            "stream_options": { "include_usage": true },
            "temperature": request.temperature,
            "max_tokens": request.max_tokens,
        });

        let response = self
            .auth(self.client.post(&url).json(&body))
            .send()
            .map_err(|e| ProviderError::Network(e.to_string()))?;

        let status = response.status();
        if !status.is_success() {
            let detail = Self::read_error_body(response);
            return Err(ProviderError::Rejected(format!("HTTP {status}: {detail}")));
        }

        let mut usage = Usage::default();
        let reader = BufReader::new(response);
        for line in reader.lines() {
            let line = line.map_err(|e| ProviderError::Network(e.to_string()))?;
            let Some(payload) = line.strip_prefix("data:") else {
                continue;
            };
            let payload = payload.trim();
            if payload.is_empty() {
                continue;
            }
            if payload == "[DONE]" {
                break;
            }
            let Ok(value) = serde_json::from_str::<serde_json::Value>(payload) else {
                // Some servers emit keep-alives; ignore anything unparsable
                // rather than aborting a working stream.
                continue;
            };
            if let Some(delta) = value["choices"][0]["delta"]["content"].as_str() {
                if !delta.is_empty() && !sink(delta) {
                    // Cancelled: stop reading; dropping the response closes the
                    // connection instead of draining the whole body.
                    return Ok(usage);
                }
            }
            if let Some(u) = value.get("usage").filter(|u| !u.is_null()) {
                usage.prompt_tokens = u["prompt_tokens"].as_u64().map(|v| v as u32);
                usage.completion_tokens = u["completion_tokens"].as_u64().map(|v| v as u32);
            }
        }
        Ok(usage)
    }

    fn check(&self) -> Result<ProviderCheck, ProviderError> {
        let started = Instant::now();
        let url = self.endpoint("models")?;
        let response = self
            .auth(self.client.get(&url))
            .send()
            .map_err(|e| ProviderError::Network(e.to_string()))?;
        let latency = started.elapsed().as_millis() as u64;
        let status = response.status();
        if status.is_success() {
            Ok(ProviderCheck {
                at: Timestamp::now(),
                ok: true,
                message: format!("Reachable at {} (HTTP {status})", self.base()?),
                latency_ms: Some(latency),
            })
        } else {
            let detail = Self::read_error_body(response);
            Ok(ProviderCheck {
                at: Timestamp::now(),
                ok: false,
                message: format!("HTTP {status}: {detail}"),
                latency_ms: Some(latency),
            })
        }
    }

    fn list_models(&self) -> Result<Vec<String>, ProviderError> {
        let url = self.endpoint("models")?;
        let response = self
            .auth(self.client.get(&url))
            .send()
            .map_err(|e| ProviderError::Network(e.to_string()))?;
        if !response.status().is_success() {
            // Fall back to the declared models: not every server implements
            // /models, and that is not an error for chat to work.
            return Ok(self.info.models.clone());
        }
        let value: serde_json::Value = response
            .json()
            .map_err(|e| ProviderError::BadResponse(e.to_string()))?;
        let mut models: Vec<String> = value["data"]
            .as_array()
            .map(|rows| {
                rows.iter()
                    .filter_map(|row| row["id"].as_str().map(str::to_string))
                    .collect()
            })
            .unwrap_or_default();
        models.sort();
        models.dedup();
        if models.is_empty() {
            return Ok(self.info.models.clone());
        }
        Ok(models)
    }
}

/// Reject a base URL that cannot be a local endpoint, used when registering a
/// `Local` provider so the UI cannot label a cloud URL as "local".
pub fn is_loopback_url(base: &str) -> bool {
    let Ok(parsed) = reqwest::Url::parse(base) else {
        return false;
    };
    matches!(
        parsed.host_str(),
        Some("localhost")
            | Some("127.0.0.1")
            | Some("[::1]")
            | Some("0.0.0.0")
            | Some("host.docker.internal")
    )
}

pub fn looks_like_local_kind(kind: ProviderKind, base: Option<&str>) -> bool {
    matches!(kind, ProviderKind::Local) || base.map(is_loopback_url).unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn info() -> ProviderInfo {
        ProviderInfo {
            id: "test".into(),
            label: "Test".into(),
            kind: ProviderKind::OpenAiCompatible,
            base_url: Some("http://127.0.0.1:9/v1".into()),
            models: vec!["some-model".into()],
            default_model: Some("some-model".into()),
            has_credential: false,
            is_local: true,
            enabled: true,
            last_check: None,
        }
    }

    #[test]
    fn requires_a_base_url() {
        let mut broken = info();
        broken.base_url = None;
        assert!(matches!(
            OpenAiCompatProvider::new(broken, None),
            Err(ProviderError::NotConfigured)
        ));
    }

    #[test]
    fn loopback_detection() {
        assert!(is_loopback_url("http://127.0.0.1:8080/v1"));
        assert!(is_loopback_url("http://localhost:8080/v1"));
        assert!(!is_loopback_url("https://api.openai.com/v1"));
        assert!(!is_loopback_url("not a url"));
    }

    #[test]
    fn unreachable_endpoint_reports_a_network_error_not_a_panic() {
        let provider = OpenAiCompatProvider::new(info(), None).unwrap();
        let err = provider.check().unwrap_err();
        assert!(matches!(err, ProviderError::Network(_)), "got {err:?}");
    }
}
