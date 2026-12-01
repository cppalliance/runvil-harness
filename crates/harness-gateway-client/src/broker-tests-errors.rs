//! The Engine's `Error` for each way a round fails: the broker runs a real
//! round against a mock gateway, and the test reads the error the broker
//! returns.

use axum::http::StatusCode;
use axum::routing::post;
use gateway_client::Gateway;
use runvil::effect::Round;
use runvil::event::ReplyOrigin;
use runvil::harness::InferenceBroker;
use runvil::ids::RoundId;
use runvil::model::{CompletionOptions, Message};
use runvil::{Error, ErrorCode, ErrorFact};
use serde_json::{Value, json};

use crate::convert::into_error;
use crate::test_support::{binding, broker_for, content_chunk, sse_app, sse_body};

async fn round_error(app: axum::Router) -> Error {
    broker_for(app)
        .await
        .chat(
            binding(),
            vec![Message::user("hi")],
            Vec::new(),
            CompletionOptions::new("m"),
            Round::new(RoundId::new(0), ReplyOrigin::Chat),
            None,
        )
        .await
        .expect_err("the round fails")
}

fn failing_app(status: StatusCode, body: &'static str) -> axum::Router {
    axum::Router::new().route(
        "/v1/chat/completions",
        post(move || async move { (status, body) }),
    )
}

#[tokio::test]
async fn http_status_failures_map_to_engine_codes_without_leaking_body_into_prose() {
    for (status, body, expected_code, expected_prose_substr) in [
        (
            StatusCode::UNAUTHORIZED,
            "bad key",
            ErrorCode::Unavailable,
            "the model backend did not accept the credentials (status 401)",
        ),
        (
            StatusCode::TOO_MANY_REQUESTS,
            "you exceeded your current quota",
            ErrorCode::QuotaExhausted,
            "the model backend says the usage quota is spent (status 429)",
        ),
        (
            StatusCode::BAD_GATEWAY,
            "<html><body>502 Bad Gateway: internal-upstream-host</body></html>",
            ErrorCode::ServerError,
            "status 502",
        ),
        (
            StatusCode::SERVICE_UNAVAILABLE,
            "<html><body>503 Service Temporarily Unavailable</body></html>",
            ErrorCode::Overloaded,
            "status 503",
        ),
    ] {
        let error = round_error(failing_app(status, body)).await;
        assert_eq!(error.code, expected_code, "{status}: {error:?}");
        assert!(
            error.prose.contains(expected_prose_substr),
            "{status}: {error:?}"
        );
        assert!(
            !error.prose.contains(body),
            "{status}: raw body must never appear in model-visible prose: {error:?}"
        );
        assert!(error.message.contains(body), "{status}: {error:?}");
    }
}

#[tokio::test]
async fn a_context_overflow_names_its_counts_as_engine_facts() {
    let error = round_error(failing_app(
        StatusCode::BAD_REQUEST,
        "This model's maximum context length is 4096 tokens. However, your messages \
         resulted in 5120 tokens. Please reduce the length of the messages.",
    ))
    .await;
    assert_eq!(error.code, ErrorCode::ContextOverflow, "{error:?}");
    assert_eq!(
        error.facts.get(&ErrorFact::Count),
        Some(&Value::from(5120_u32)),
        "{error:?}"
    );
    assert_eq!(
        error.facts.get(&ErrorFact::Limit),
        Some(&Value::from(4096_u32)),
        "{error:?}"
    );
}

#[tokio::test]
async fn stream_truncation_empty_reply_and_duplicate_tool_call_ids_map_cleanly() {
    // 1. Stream without [DONE] sentinel
    let mut truncated = sse_body(&[content_chunk("partial")]);
    truncated.truncate(truncated.len() - "data: [DONE]\n\n".len());
    let error = round_error(sse_app(truncated)).await;
    assert_eq!(error.code, ErrorCode::MalformedResponse);
    assert_eq!(
        error.prose,
        "the model backend sent a reply that could not be understood: \
         completion stream ended without the [DONE] sentinel"
    );

    // 2. Empty reply keeps FinishReason fact
    let error = round_error(sse_app(sse_body(&[json!({
        "choices": [{ "index": 0, "delta": {}, "finish_reason": "stop" }]
    })])))
    .await;
    assert_eq!(error.code, ErrorCode::EmptyReply);
    assert_eq!(
        error.facts.get(&ErrorFact::FinishReason),
        Some(&Value::from("stop"))
    );

    // 3. Duplicate provider tool call IDs never leak into prose or message
    let dup = sse_body(&[json!({
        "choices": [{
            "index": 0,
            "delta": {
                "tool_calls": [
                    { "index": 0, "id": "provider_secret_call_99", "type": "function", "function": { "name": "a", "arguments": "{}" } },
                    { "index": 1, "id": "provider_secret_call_99", "type": "function", "function": { "name": "b", "arguments": "{}" } }
                ]
            },
            "finish_reason": "tool_calls"
        }]
    })]);
    let error = round_error(sse_app(dup)).await;
    assert_eq!(error.code, ErrorCode::MalformedResponse);
    assert!(!error.prose.contains("provider_secret_call_99"));
    assert!(!error.message.contains("provider_secret_call_99"));
}

#[test]
fn a_missing_gateway_url_maps_to_the_reason_and_name_facts() {
    let wire = Gateway::find_env_named(
        "HARNESS_TEST_UNSET_GATEWAY_URL",
        "HARNESS_TEST_UNSET_GATEWAY_KEY",
    )
    .expect_err("the variable is not set");
    let error = into_error(wire);
    assert_eq!(error.code, ErrorCode::InvalidValue);
    assert_eq!(
        error.facts.get(&ErrorFact::Reason),
        Some(&Value::from("missing_env"))
    );
    assert_eq!(
        error.facts.get(&ErrorFact::Name),
        Some(&Value::from("HARNESS_TEST_UNSET_GATEWAY_URL"))
    );
}
