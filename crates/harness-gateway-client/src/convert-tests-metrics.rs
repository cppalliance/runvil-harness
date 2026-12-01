//! Tests for the lenient parse of the llama.cpp and vLLM sections and its
//! degrade policy.

use runvil::metrics::{CallMetrics, LlamaTimings, VllmMetrics};
use serde_json::json;

use super::*;
use crate::test_support::assert_bounded_clean_diagnostic;

struct ResponseMetadata {
    metrics: CallMetrics,
    diagnostics: Vec<String>,
}

fn response_metadata(body: &Value) -> ResponseMetadata {
    let mut diagnostics = Vec::new();
    let metrics = CallMetrics::new()
        .with_llama(parse_section::<LlamaTimings>(
            body,
            "timings",
            &mut diagnostics,
        ))
        .with_vllm(parse_section(body, "metrics", &mut diagnostics));
    ResponseMetadata {
        metrics,
        diagnostics,
    }
}

fn reply_choice() -> Value {
    json!([{
        "index": 0,
        "message": { "role": "assistant", "content": "hi" },
        "finish_reason": "stop"
    }])
}

#[test]
fn llama_and_vllm_bodies_parse_valid_sections_and_ignore_absent_or_null() {
    // 1. Full llama.cpp timings with draft counters
    let llama_full = response_metadata(&json!({
        "model": "qwen3-30b",
        "choices": reply_choice(),
        "timings": {
            "prompt_n": 7, "prompt_ms": 12.5, "prompt_per_token_ms": 1.75, "prompt_per_second": 560.0,
            "predicted_n": 3, "predicted_ms": 30.5, "predicted_per_token_ms": 10.25, "predicted_per_second": 98.5,
            "draft_n": 4, "draft_n_accepted": 2
        }
    }));
    assert!(llama_full.diagnostics.is_empty());
    assert_eq!(
        llama_full.metrics.llama,
        Some(
            LlamaTimings::new(7, 12.5, 560.0, 3, 30.5, 98.5)
                .with_draft_n(4)
                .with_draft_n_accepted(2)
        )
    );
    assert_eq!(llama_full.metrics.vllm, None);

    // 2. llama.cpp timings without draft counters default to zero
    let llama_no_draft = response_metadata(&json!({
        "model": "qwen3-30b",
        "choices": reply_choice(),
        "timings": {
            "prompt_n": 7, "prompt_ms": 12.5, "prompt_per_second": 560.0,
            "predicted_n": 3, "predicted_ms": 30.5, "predicted_per_second": 98.5
        }
    }));
    assert!(llama_no_draft.diagnostics.is_empty());
    let timings = llama_no_draft.metrics.llama.unwrap();
    assert_eq!((timings.draft_n, timings.draft_n_accepted), (0, 0));

    // 3. Full and partial vLLM metrics
    let vllm_full = response_metadata(&json!({
        "model": "meta-llama/Llama-3.1-8B-Instruct",
        "choices": reply_choice(),
        "metrics": {
            "time_to_first_token_ms": 8.5, "generation_time_ms": 22.5,
            "queue_time_ms": 1.5, "mean_itl_ms": 7.5, "tokens_per_second": 133.5
        }
    }));
    assert!(vllm_full.diagnostics.is_empty());
    assert_eq!(
        vllm_full.metrics.vllm,
        Some(
            VllmMetrics::new()
                .with_time_to_first_token_ms(Some(8.5))
                .with_generation_time_ms(Some(22.5))
                .with_queue_time_ms(Some(1.5))
                .with_mean_itl_ms(Some(7.5))
                .with_tokens_per_second(Some(133.5))
        )
    );

    let vllm_partial = response_metadata(&json!({
        "model": "m",
        "choices": reply_choice(),
        "metrics": { "time_to_first_token_ms": 8.5 }
    }));
    assert!(vllm_partial.diagnostics.is_empty());
    assert_eq!(
        vllm_partial.metrics.vllm,
        Some(VllmMetrics::new().with_time_to_first_token_ms(Some(8.5)))
    );

    // 4. Absent and null sections produce no warning
    for body in [
        json!({ "model": "m", "choices": reply_choice() }),
        json!({ "model": "m", "choices": reply_choice(), "timings": null, "metrics": null }),
    ] {
        let meta = response_metadata(&body);
        assert!(meta.diagnostics.is_empty());
        assert_eq!((meta.metrics.llama, meta.metrics.vllm), (None, None));
    }
}

#[test]
fn malformed_timings_and_metrics_degrade_independently_with_bounded_escaped_diagnostics() {
    // 1. Incomplete timings object degrades while preserving valid vLLM sibling
    let partial = response_metadata(&json!({
        "model": "m",
        "choices": reply_choice(),
        "timings": { "prompt_n": 7 },
        "metrics": { "time_to_first_token_ms": 8.5 }
    }));
    assert_eq!(partial.diagnostics.len(), 1);
    assert!(
        partial.diagnostics[0].starts_with("malformed `timings` in completion response ignored")
    );
    assert!(partial.metrics.llama.is_none() && partial.metrics.vllm.is_some());

    // 2. Non-numeric string values inside `metrics` degrade while preserving valid llama sibling
    let bad_vllm = response_metadata(&json!({
        "model": "m",
        "choices": reply_choice(),
        "timings": {
            "prompt_n": 7, "prompt_ms": 12.5, "prompt_per_second": 560.0,
            "predicted_n": 3, "predicted_ms": 30.5, "predicted_per_second": 98.5
        },
        "metrics": { "time_to_first_token_ms": "NaN" }
    }));
    assert_eq!(bad_vllm.diagnostics.len(), 1);
    assert!(
        bad_vllm.diagnostics[0].starts_with("malformed `metrics` in completion response ignored")
    );
    assert!(bad_vllm.metrics.llama.is_some() && bad_vllm.metrics.vllm.is_none());

    // 3. Array payloads for both sections degrade rather than positional-deserializing
    let arrays = response_metadata(&json!({
        "model": "m",
        "choices": reply_choice(),
        "timings": [7, 12.5, 560.0, 3, 30.5, 98.5],
        "metrics": [8.5, 22.5, 1.5, 7.5, 133.5]
    }));
    assert_eq!(arrays.diagnostics.len(), 2);
    assert_eq!((arrays.metrics.llama, arrays.metrics.vllm), (None, None));

    // 4. Huge and control-char payloads in BOTH `timings` and `metrics` are bounded and escaped
    for section in ["timings", "metrics"] {
        for payload in ["x".repeat(100_000), "\u{0007}".repeat(10_000)] {
            let mut body = json!({ "model": "m", "choices": reply_choice() });
            body[section] = Value::String(payload);
            let meta = response_metadata(&body);
            assert_eq!(meta.diagnostics.len(), 1, "{section}");
            assert_bounded_clean_diagnostic(&meta.diagnostics[0]);
        }
    }
}
