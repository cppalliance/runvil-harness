//! Tests for the catalog rules against an axum mock gateway: the entry
//! filter, and failure prose that holds no Gateway-supplied text.

use gateway_client::{SecretString, fetch_models};
use runvil::ErrorCode;
use runvil::model::{ModelCatalog, ThinkingMode};
use serde_json::json;

use super::*;
use crate::convert::MAX_CATALOG_ERROR_BODY;
use crate::test_support::{TEST_KEY, models_app, serve};

fn appended(err: &Error) -> &str {
    err.message
        .strip_prefix(err.prose.as_str())
        .and_then(|rest| rest.strip_prefix(": "))
        .unwrap_or_else(|| panic!("the message extends the prose: {err:?}"))
}

async fn fetch_model_catalog(data: &serde_json::Value) -> Result<ModelCatalog, Error> {
    let base_url = serve(models_app(data)).await;
    let key = SecretString::new(TEST_KEY).expect("a key");
    let models = fetch_models(&base_url, &key).await.map_err(into_error)?;
    catalog_from(models)
}

#[tokio::test]
async fn fetch_model_catalog_skips_entries_without_context_and_reads_optional_provider() {
    let catalog = fetch_model_catalog(&json!([
        { "id": "chat-model", "object": "model", "kind": "chat",
          "description": "a chat model", "context": 1_000_000, "thinking": "never", "provider": "xai" },
        { "id": "local-model", "object": "model", "kind": "chat",
          "description": "local", "context": 4096, "thinking": "never" },
        { "id": "whisper-base-en", "object": "model", "kind": "transcription" },
        { "id": "whisper-small-en", "object": "model", "kind": "transcription" }
    ]))
    .await
    .expect("transcription entries must not fail the inference catalog");
    assert_eq!(catalog.models().len(), 2);
    let chat = catalog
        .get(&ModelId::gateway("chat-model").expect("valid id"))
        .expect("the inference model survives the filter");
    assert_eq!(
        chat.context(),
        NonZeroU32::new(1_000_000).expect("non-zero")
    );
    assert_eq!(chat.thinking(), ThinkingMode::Never);
    assert_eq!(chat.provider(), Some("xai"));
    let local = catalog
        .get(&ModelId::gateway("local-model").expect("valid id"))
        .expect("local model");
    assert_eq!(local.provider(), None);

    // A catalog containing only transcription/embedding models without `context` succeeds as empty.
    let only_transcription = fetch_model_catalog(&json!([
        { "id": "whisper-base-en", "object": "model", "kind": "transcription" },
        { "id": "bge-large", "object": "model", "kind": "embedding" }
    ]))
    .await
    .expect("all-non-inference catalog succeeds as empty");
    assert!(only_transcription.models().is_empty());
}

#[tokio::test]
async fn fetch_model_catalog_rejects_malformed_entries_and_bounds_detail_outside_prose() {
    // 1. Zero context window, missing thinking mode, and duplicate ID keep model name out of prose
    for (label, data, expected_detail) in [
        (
            "zero context",
            json!([{ "id": "broken", "object": "model", "kind": "chat", "description": "d", "context": 0, "thinking": "never" }]),
            "broken",
        ),
        (
            "missing thinking",
            json!([{ "id": "thoughtless", "object": "model", "kind": "chat", "description": "d", "context": 4096 }]),
            "thoughtless",
        ),
        (
            "duplicate id",
            json!([
                { "id": "twin", "object": "model", "kind": "chat", "description": "d", "context": 4096, "thinking": "never" },
                { "id": "twin", "object": "model", "kind": "chat", "description": "d", "context": 4096, "thinking": "never" }
            ]),
            "gateway/twin",
        ),
    ] {
        let err = fetch_model_catalog(&data).await.expect_err(label);
        assert_eq!(err.code, ErrorCode::MalformedResponse, "{label}");
        assert!(!err.prose.contains(expected_detail), "{label}: {err:?}");
        assert!(appended(&err).contains(expected_detail), "{label}: {err:?}");
    }

    // 2. Oversized gateway detail is bounded to MAX_CATALOG_ERROR_BODY
    let long = "n".repeat(MAX_CATALOG_ERROR_BODY * 4);
    let entry = |context: u32, thinking: Option<&str>| json!({ "id": long, "object": "model", "kind": "chat", "description": "d", "context": context, "thinking": thinking });
    for data in [
        json!([entry(0, Some("never"))]),
        json!([entry(4096, None)]),
        json!([entry(4096, Some("never")), entry(4096, Some("never"))]),
    ] {
        let err = fetch_model_catalog(&data).await.expect_err("malformed");
        assert_eq!(err.code, ErrorCode::MalformedResponse);
        assert!(appended(&err).chars().count() <= MAX_CATALOG_ERROR_BODY);
    }

    // 3. Invalid model ID with control character is kept out of message
    let err = fetch_model_catalog(&json!([
        { "id": "smuggled\u{7}id", "object": "model", "kind": "chat", "description": "d", "context": 4096, "thinking": "never" }
    ]))
    .await
    .expect_err("invalid id");
    assert_eq!(err.code, ErrorCode::MalformedResponse);
    let message = err.to_string();
    assert!(!message.contains("smuggled") && !message.contains('\u{7}'));
}

#[test]
fn catalog_from_builds_a_large_catalog_in_linear_time() {
    use std::time::{Duration, Instant};

    use gateway_client::{Model, Thinking};

    let count = 25_000_usize;
    let models: Vec<Model> = (0..count)
        .map(|i| Model {
            id: format!("model-{i:06}"),
            description: "d".to_owned(),
            context: Some(4096),
            thinking: Some(Thinking::Never),
            provider: None,
        })
        .collect();
    let started = Instant::now();
    let catalog = catalog_from(models).expect("distinct models build catalog");
    let elapsed = started.elapsed();
    assert_eq!(catalog.models().len(), count);
    assert!(elapsed < Duration::from_secs(2), "took {elapsed:?}");
}
