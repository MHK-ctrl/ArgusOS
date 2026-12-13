//! Deterministic local HTTP fixture for the OpenAI-compatible adapter.
//!
//! No external network, no credentials, no model. Each test binds a loopback
//! listener, serves a scripted HTTP/1.1 response, and asserts what the adapter
//! does with it.

use argus_core::models::{ProviderInfo, ProviderKind};
use argus_providers::{
    ChatMessage, ChatRequest, ModelProvider, OpenAiCompatProvider, ProviderError,
};
use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::mpsc;
use std::thread;

/// Start a one-shot HTTP server. `respond` receives the request line and the
/// raw request head, and returns the full raw HTTP response.
fn serve<F>(respond: F) -> (String, thread::JoinHandle<()>)
where
    F: Fn(&str) -> String + Send + 'static,
{
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind loopback");
    let port = listener.local_addr().unwrap().port();
    let handle = thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { continue };
            let mut buf = [0u8; 8192];
            let n = stream.read(&mut buf).unwrap_or(0);
            let head = String::from_utf8_lossy(&buf[..n]).to_string();
            let request_line = head.lines().next().unwrap_or("").to_string();
            let response = respond(&request_line);
            let _ = stream.write_all(response.as_bytes());
            let _ = stream.flush();
            // One request per test server keeps assertions deterministic.
            break;
        }
    });
    (format!("http://127.0.0.1:{port}/v1"), handle)
}

fn provider(base: &str, key: Option<&str>) -> OpenAiCompatProvider {
    OpenAiCompatProvider::new(
        ProviderInfo {
            id: "fixture".into(),
            label: "Fixture".into(),
            kind: ProviderKind::Local,
            base_url: Some(base.to_string()),
            models: vec!["fixture-model".into()],
            default_model: Some("fixture-model".into()),
            has_credential: key.is_some(),
            is_local: true,
            enabled: true,
            last_check: None,
        },
        key.map(str::to_string),
    )
    .expect("fixture provider builds")
}

fn request() -> ChatRequest {
    ChatRequest::new(
        "fixture-model",
        vec![ChatMessage {
            role: "user".into(),
            content: "hello".into(),
        }],
    )
}

fn sse(body: &str) -> String {
    format!(
        "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nCache-Control: no-cache\r\nConnection: close\r\n\r\n{body}"
    )
}

#[test]
fn streams_multiple_chunks_unicode_and_usage() {
    let body = concat!(
        "data: {\"choices\":[{\"delta\":{\"content\":\"Hel\"}}]}\r\n\r\n",
        ": keep-alive\r\n\r\n",
        "data: {\"choices\":[{\"delta\":{\"content\":\"lo ✓\"}}]}\r\n\r\n",
        "data: {\"choices\":[{\"delta\":{}}],\"usage\":{\"prompt_tokens\":7,\"completion_tokens\":2}}\r\n\r\n",
        "data: [DONE]\r\n\r\n"
    );
    let (base, handle) = serve(move |_| sse(body));
    let mut text = String::new();
    let mut calls = 0;
    let usage = provider(&base, None)
        .stream(&request(), &mut |delta| {
            calls += 1;
            text.push_str(delta);
            true
        })
        .expect("stream succeeds");
    handle.join().unwrap();

    assert_eq!(text, "Hello ✓");
    assert_eq!(calls, 2, "usage-only chunks do not emit text");
    assert_eq!(usage.prompt_tokens, Some(7));
    assert_eq!(usage.completion_tokens, Some(2));
}

#[test]
fn malformed_and_unexpected_events_are_skipped_without_aborting() {
    let body = concat!(
        "data: {this is not json}\r\n\r\n",
        "event: ping\r\n\r\n",
        "data: {\"choices\":[{\"delta\":{\"content\":\"ok\"}}]}\r\n\r\n",
        "data: {\"unexpected\":true}\r\n\r\n",
        "data: [DONE]\r\n\r\n"
    );
    let (base, handle) = serve(move |_| sse(body));
    let mut text = String::new();
    provider(&base, None)
        .stream(&request(), &mut |delta| {
            text.push_str(delta);
            true
        })
        .expect("malformed events are tolerated");
    handle.join().unwrap();
    assert_eq!(text, "ok");
}

#[test]
fn http_error_is_reported_without_leaking_the_key() {
    let (base, handle) = serve(|_| {
        "HTTP/1.1 401 Unauthorized\r\nContent-Type: application/json\r\nContent-Length: 27\r\nConnection: close\r\n\r\n{\"error\":\"invalid api key\"}".to_string()
    });
    let err = provider(&base, Some("sk-fixture-secret-value"))
        .stream(&request(), &mut |_| true)
        .expect_err("401 must fail");
    handle.join().unwrap();
    let text = err.to_string();
    assert!(matches!(err, ProviderError::Rejected(_)), "{err:?}");
    assert!(text.contains("401"), "{text}");
    assert!(
        !text.contains("sk-fixture-secret-value"),
        "key leaked: {text}"
    );
}

#[test]
fn an_interrupted_stream_returns_what_arrived_and_does_not_panic() {
    let (base, handle) = serve(|_| {
        // No [DONE], no trailing blank line: the connection simply ends.
        sse("data: {\"choices\":[{\"delta\":{\"content\":\"partial\"}}]}\r\n")
    });
    let mut text = String::new();
    provider(&base, None)
        .stream(&request(), &mut |delta| {
            text.push_str(delta);
            true
        })
        .expect("an interrupted stream is not a hard error");
    handle.join().unwrap();
    assert_eq!(text, "partial");
}

#[test]
fn cancellation_stops_reading_after_the_first_delta() {
    let body = (0..50)
        .map(|i| format!("data: {{\"choices\":[{{\"delta\":{{\"content\":\"{i}\"}}}}]}}\r\n\r\n"))
        .collect::<String>();
    let (base, handle) = serve(move |_| sse(&body));
    let mut calls = 0;
    provider(&base, None)
        .stream(&request(), &mut |_| {
            calls += 1;
            false
        })
        .expect("cancellation is not an error");
    handle.join().unwrap();
    assert_eq!(calls, 1, "the adapter stops at the first refused delta");
}

#[test]
fn check_uses_the_models_endpoint_and_reports_success() {
    let (base, handle) = serve(|line| {
        if line.starts_with("GET /v1/models") {
            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: 34\r\nConnection: close\r\n\r\n{\"data\":[{\"id\":\"fixture-model\"}]}".to_string()
        } else {
            "HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_string()
        }
    });
    let check = provider(&base, None)
        .check()
        .expect("check returns a result");
    handle.join().unwrap();
    assert!(check.ok, "{check:?}");
    assert_eq!(check.latency_ms.map(|_| ()), Some(()));
}

#[test]
fn stream_requests_carry_the_authorization_header_only_over_headers() {
    let (tx, rx) = mpsc::channel::<String>();
    let (base, handle) = serve(move |line| {
        let _ = tx.send(line.to_string());
        sse("data: [DONE]\r\n\r\n")
    });
    // The handler only records the request line; the key must never be part of
    // a URL or query string.
    provider(&base, Some("sk-fixture-secret-value"))
        .stream(&request(), &mut |_| true)
        .expect("empty stream is fine");
    handle.join().unwrap();
    let line = rx.recv().expect("request line recorded");
    assert!(line.starts_with("POST /v1/chat/completions"), "{line}");
    assert!(
        !line.contains("sk-fixture-secret-value"),
        "key in request line: {line}"
    );
}
