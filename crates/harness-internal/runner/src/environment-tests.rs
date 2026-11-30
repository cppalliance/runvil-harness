//! Tests for model resolution: nothing to resolve, a model list the broker
//! cannot fetch, and a selection the list lacks.

use runvil_engine::BoxFuture;
use runvil_engine::effect::Round;
use runvil_engine::model::{
    Completion, CompletionOptions, Message, ModelBinding, ModelCatalog, ToolSchema,
    make_completion_error, phrase,
};
use serde_json::json;

use super::*;
use crate::performers::{OfflineBroker, PieceSink};

#[tokio::test]
async fn no_selection_and_an_empty_broker_catalog_bind_no_model() {
    // No selection and a broker that lists nothing: nothing to resolve,
    // so the roles stay unbound rather than the run failing.
    let model = current_model(None, &OfflineBroker)
        .await
        .expect("an empty list is not a failure");
    assert!(model.is_none());
}

/// Fails its model list as `Transport`; a round is never made.
struct UnlistedBroker;

impl InferenceBroker for UnlistedBroker {
    fn models(&self) -> BoxFuture<'static, Result<ModelCatalog, Error>> {
        let code = ErrorCode::Transport;
        Box::pin(async move { Err(make_completion_error(code, phrase(code))) })
    }

    fn supports_streaming(&self) -> bool {
        OfflineBroker.supports_streaming()
    }

    fn chat(
        &self,
        binding: ModelBinding,
        messages: Vec<Message>,
        tools: Vec<ToolSchema>,
        options: CompletionOptions,
        round: Round,
        on_piece: Option<PieceSink>,
    ) -> BoxFuture<'static, Result<Box<Completion>, Error>> {
        OfflineBroker.chat(binding, messages, tools, options, round, on_piece)
    }
}

#[tokio::test]
async fn a_model_list_the_broker_cannot_fetch_keeps_the_brokers_failure() {
    let error = current_model(None, &UnlistedBroker)
        .await
        .expect_err("a failed listing fails the lookup");
    let phrase = phrase(ErrorCode::Transport);
    assert_eq!(error.code, ErrorCode::Transport);
    assert_eq!(
        error.message,
        format!("the model catalog could not be fetched: {phrase}")
    );
    assert_eq!(error.prose, phrase, "the broker's prose stays");
}

#[tokio::test]
async fn a_selection_the_list_lacks_is_an_unmet_requirement_naming_the_selection() {
    let absent = ModelId::gateway("absent").expect("valid model id");
    let error = current_model(Some(&absent), &OfflineBroker)
        .await
        .expect_err("an absent selection fails the lookup");
    assert_eq!(error.code, ErrorCode::RequirementsUnmet);
    assert_eq!(
        error.message,
        "the selected model `gateway/absent` is absent from the fetched catalog"
    );
    assert_eq!(error.prose, ErrorCode::RequirementsUnmet.prose());
    assert_eq!(
        error.facts.get(&ErrorFact::Name),
        Some(&json!("gateway/absent"))
    );
    assert_eq!(
        error.facts.get(&ErrorFact::Reason),
        Some(&json!("model_absent"))
    );
}

#[tokio::test]
async fn a_non_gateway_model_id_selection_resolves_from_catalog() {
    struct LocalBroker(ModelCatalog);
    impl InferenceBroker for LocalBroker {
        fn models(&self) -> BoxFuture<'static, Result<ModelCatalog, Error>> {
            let catalog = self.0.clone();
            Box::pin(async move { Ok(catalog) })
        }
        fn supports_streaming(&self) -> bool {
            false
        }
        fn chat(
            &self,
            binding: ModelBinding,
            messages: Vec<Message>,
            tools: Vec<ToolSchema>,
            options: CompletionOptions,
            round: Round,
            on_piece: Option<PieceSink>,
        ) -> BoxFuture<'static, Result<Box<Completion>, Error>> {
            OfflineBroker.chat(binding, messages, tools, options, round, on_piece)
        }
    }

    let id = ModelId::new("local", "llama").expect("valid non-gateway id");
    let info = ModelInfo::new(
        id.clone(),
        "local model",
        std::num::NonZeroU32::new(8192).expect("non-zero"),
        runvil_engine::model::ThinkingMode::Never,
    );
    let catalog = ModelCatalog::new([info]).expect("valid catalog");
    let resolved = current_model(Some(&id), &LocalBroker(catalog))
        .await
        .expect("lookup succeeds")
        .expect("model selected");
    assert_eq!(resolved.id(), &id);
}

/// Panics either synchronously in `models()` or when the returned future is
/// polled.
struct PanickingModelsBroker {
    in_future: bool,
}

impl InferenceBroker for PanickingModelsBroker {
    fn models(&self) -> BoxFuture<'static, Result<ModelCatalog, Error>> {
        assert!(self.in_future, "broker panicked synchronously in models()");
        Box::pin(async {
            panic!("broker panicked while polling models()");
        })
    }

    fn supports_streaming(&self) -> bool {
        OfflineBroker.supports_streaming()
    }

    fn chat(
        &self,
        binding: ModelBinding,
        messages: Vec<Message>,
        tools: Vec<ToolSchema>,
        options: CompletionOptions,
        round: Round,
        on_piece: Option<PieceSink>,
    ) -> BoxFuture<'static, Result<Box<Completion>, Error>> {
        OfflineBroker.chat(binding, messages, tools, options, round, on_piece)
    }
}

#[tokio::test]
async fn a_panicking_models_call_becomes_an_internal_error() {
    for in_future in [false, true] {
        let error = current_model(None, &PanickingModelsBroker { in_future })
            .await
            .expect_err("a panicking broker returns an Internal error");
        assert_eq!(error.code, ErrorCode::Internal, "in_future={in_future}");
        assert!(
            error
                .message
                .starts_with("the model catalog could not be fetched:"),
            "{error}"
        );
    }
}
