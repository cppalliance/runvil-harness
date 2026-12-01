//! Tests for the `Completion` that a client `Reply` becomes: the backend
//! sections and the client's clock merge into one `CallMetrics`, and the
//! request and reassembled response bodies travel as the raw exchange.

use gateway_client::{GatewayChat, GatewayEndpoint, Options, SecretString, StreamDelta};
use runvil::metrics::{LlamaTimings, VllmMetrics};
use runvil::model::Message;
use serde_json::json;

use super::*;
use crate::test_support::{
    TEST_KEY, assert_bounded_clean_diagnostic, content_chunk, serve, sse_app, sse_body,
};

async fn sse_client(body: String) -> GatewayChat {
    GatewayChat::new(
        GatewayEndpoint::new(&serve(sse_app(body)).await).expect("valid test endpoint"),
        SecretString::new(TEST_KEY).expect("non-empty test key"),
    )
}

fn openai_options() -> Options {
    Options::new("m")
}

async fn round_of(payloads: &[Value]) -> Completion {
    let reply = sse_client(sse_body(payloads))
        .await
        .complete(&[Message::user("hi")], None, &openai_options(), |_| {})
        .await
        .expect("a complete turn finishes");
    into_engine_reply(&reply).expect("the reply converts")
}

fn text_and_stop() -> [Value; 2] {
    [
        json!({
            "model": "qwen3-30b",
            "choices": [{ "index": 0, "delta": { "content": "Hello!" }, "finish_reason": null }]
        }),
        json!({
            "model": "qwen3-30b",
            "choices": [{ "index": 0, "delta": {}, "finish_reason": "stop" }]
        }),
    ]
}

fn measured_client_timing(completion: &Completion) -> ClientTiming {
    completion
        .metrics()
        .and_then(|metrics| metrics.client.clone())
        .expect("the client's clock is measured on every round")
}

#[tokio::test]
async fn streamed_text_usage_timings_and_client_timing_accumulate() {
    let client = sse_client(sse_body(&[
        content_chunk("Hel"),
        content_chunk("lo!"),
        json!({
            "model": "qwen3-30b",
            "choices": [{ "index": 0, "delta": {}, "finish_reason": "stop" }]
        }),
        json!({
            "model": "qwen3-30b",
            "choices": [],
            "usage": { "completion_tokens": 3, "prompt_tokens": 7, "total_tokens": 10 },
            "timings": {
                "prompt_n": 7, "prompt_ms": 12.5, "prompt_per_second": 560.0,
                "predicted_n": 3, "predicted_ms": 30.5, "predicted_per_second": 98.5
            }
        }),
    ]))
    .await;
    let seen = std::sync::Mutex::new(Vec::new());
    let reply = client
        .complete(&[Message::user("hi")], None, &openai_options(), |delta| {
            seen.lock().expect("delta log").push(delta);
        })
        .await
        .expect("a streamed text turn completes");
    let completion = into_engine_reply(&reply).expect("the reply converts");
    assert_eq!(
        completion.result(),
        &CompletionResult::Text("Hello!".to_owned())
    );
    assert_eq!(
        *seen.lock().expect("delta log"),
        vec![
            StreamDelta::Text("Hel".to_owned()),
            StreamDelta::Text("lo!".to_owned()),
        ]
    );
    assert_eq!(completion.finish_reason(), Some("stop"));
    assert_eq!(completion.model(), "m");
    let metrics = completion.metrics().expect("the round reported metrics");
    assert_eq!(metrics.usage.as_ref().expect("usage").total_tokens, 10);
    assert_eq!(metrics.llama.as_ref().expect("timings").predicted_n, 3);
    assert_eq!(metrics.vllm, None);
    let timing = metrics.client.as_ref().expect("client clock");
    assert!(timing.ttft_ms.is_some_and(|ttft| ttft >= 0.0));
    assert!(timing.mean_itl_ms.is_some_and(|itl| itl >= 0.0));
    assert!(timing.e2e_ms >= 0.0);
    let raw = completion.raw().expect("raw exchange");
    assert_eq!(raw.request()["messages"][0]["content"], "hi");
    assert_eq!(raw.request()["stream"], true);
    assert_eq!(raw.response()["choices"][0]["message"]["content"], "Hello!");
}

#[tokio::test]
async fn finish_merges_every_reported_section_and_handles_missing_or_degraded_sections() {
    let [text, stop] = text_and_stop();
    let summary = json!({
        "model": "qwen3-30b",
        "choices": [],
        "usage": {
            "prompt_tokens": 20,
            "completion_tokens": 5,
            "total_tokens": 25,
            "prompt_tokens_details": { "cached_tokens": 16 },
            "completion_tokens_details": { "reasoning_tokens": 2 }
        },
        "timings": {
            "prompt_n": 20, "prompt_ms": 12.5, "prompt_per_second": 1600.0,
            "predicted_n": 5, "predicted_ms": 30.5, "predicted_per_second": 98.5
        },
        "metrics": { "time_to_first_token_ms": 8.5 }
    });
    let completion = round_of(&[text, stop, summary]).await;
    assert_eq!(
        completion.metrics(),
        Some(
            &CallMetrics::new()
                .with_usage(Some(
                    Usage::new(20, 5, 25)
                        .with_cached_tokens(Some(16))
                        .with_reasoning_tokens(Some(2))
                ))
                .with_llama(Some(LlamaTimings::new(20, 12.5, 1600.0, 5, 30.5, 98.5)))
                .with_vllm(Some(
                    VllmMetrics::new().with_time_to_first_token_ms(Some(8.5))
                ))
                .with_client(Some(measured_client_timing(&completion)))
        )
    );

    // No usage chunk yields only client timing
    let bare = round_of(&text_and_stop()).await;
    let bare_metrics = bare.metrics().expect("client clock");
    assert!(
        bare_metrics.usage.is_none() && bare_metrics.llama.is_none() && bare_metrics.vllm.is_none()
    );
    assert_eq!(bare_metrics.client, Some(measured_client_timing(&bare)));

    // Malformed usage degrades while preserving timings
    let [text, stop] = text_and_stop();
    let partial = round_of(&[
        text,
        stop,
        json!({
            "choices": [],
            "usage": "broken",
            "timings": {
                "prompt_n": 7, "prompt_ms": 12.5, "prompt_per_second": 560.0,
                "predicted_n": 3, "predicted_ms": 30.5, "predicted_per_second": 98.5
            }
        }),
    ])
    .await;
    let pm = partial.metrics().expect("timings measured");
    assert!(pm.usage.is_none() && pm.llama.is_some());
    assert_eq!(partial.metadata_diagnostics().len(), 1);

    // Simultaneous 4-way metadata degradation (missing model + broken usage + broken timings + broken metrics)
    let quad = round_of(&[
        json!({ "choices": [{ "index": 0, "delta": { "content": "Hello!" }, "finish_reason": null }] }),
        json!({
            "choices": [{ "index": 0, "delta": {}, "finish_reason": "stop" }],
            "usage": "bad-usage",
            "timings": "bad-timings",
            "metrics": "bad-metrics"
        }),
    ])
    .await;
    assert_eq!(quad.result(), &CompletionResult::Text("Hello!".to_owned()));
    assert_eq!(quad.metadata_diagnostics().len(), 4);
    assert!(quad.metadata_diagnostics()[0].contains("model"));
    assert!(quad.metadata_diagnostics()[1].contains("usage"));
    assert!(quad.metadata_diagnostics()[2].contains("timings"));
    assert!(quad.metadata_diagnostics()[3].contains("metrics"));
}

#[tokio::test]
async fn huge_and_control_char_usage_diagnostics_are_bounded_and_escaped() {
    for payload in ["x".repeat(100_000), "\u{0007}".repeat(10_000)] {
        let [text, stop] = text_and_stop();
        let completion = round_of(&[text, stop, json!({ "choices": [], "usage": payload })]).await;
        assert_eq!(completion.metadata_diagnostics().len(), 1);
        assert_bounded_clean_diagnostic(&completion.metadata_diagnostics()[0]);
    }
}
