//! Tests for [`RunSetup`], [`IntoShared`], and [`current_model`].

use std::sync::Arc;
use std::time::Duration;

use runvil_engine::effect::Round;
use runvil_engine::model::{
    Completion, CompletionOptions, Message, ModelBinding, ModelCatalog, ModelId, ModelInfo,
    ThinkingMode, ToolSchema, make_completion_error, phrase,
};
use runvil_engine::{BoxFuture, Error, ErrorCode, ErrorFact, Timestamp};
use serde_json::json;

use super::*;
use crate::performers::{OfflineBroker, PieceSink};
use crate::recorder::MemoryRecorder;

/// The instant every clock here reads, far from the time of any test run.
const INSTANT: Timestamp = Timestamp::from_unix_millis(1_700_000_000_000);

/// A clock pinned at one instant. No test here issues a `Timer` effect.
struct Pinned(Timestamp);

impl Timer for Pinned {
    fn sleep(&self, _duration: Duration) -> BoxFuture<'static, ()> {
        unreachable!("no test here issues a Timer effect")
    }

    fn now(&self) -> Timestamp {
        self.0
    }
}

#[test]
fn a_setup_takes_a_service_as_itself_inside_an_arc_and_as_an_erased_arc() {
    let itself = RunSetup::new(MemoryRecorder::new(), OfflineBroker, Pinned(INSTANT));
    let inside_an_arc = RunSetup::new(
        Arc::new(MemoryRecorder::new()),
        Arc::new(OfflineBroker),
        Arc::new(Pinned(INSTANT)),
    );
    let recorder: Arc<dyn RunRecorder> = Arc::new(MemoryRecorder::new());
    let broker: Arc<dyn InferenceBroker> = Arc::new(OfflineBroker);
    let timer: Arc<dyn Timer> = Arc::new(Pinned(INSTANT));
    let erased = RunSetup::new(recorder, broker, timer);

    // The trait's default `now` reads the system clock, so a setup
    // that reads the pinned instant holds the clock it was handed.
    for (form, setup) in [
        ("itself", itself),
        ("inside an `Arc`", inside_an_arc),
        ("as an `Arc<dyn Timer>`", erased),
    ] {
        assert_eq!(
            setup.timer.now(),
            INSTANT,
            "a clock handed over {form} reads its own time"
        );
    }
}

#[test]
fn a_handle_handed_to_a_setup_stays_the_one_arc() {
    let recorder = Arc::new(MemoryRecorder::new());
    let setup = RunSetup::new(Arc::clone(&recorder), OfflineBroker, Pinned(INSTANT));
    assert_eq!(
        Arc::strong_count(&recorder),
        2,
        "the setup holds one share of the handle's `Arc`"
    );
    assert!(
        std::ptr::addr_eq(Arc::as_ptr(&setup.recorder), Arc::as_ptr(&recorder)),
        "the setup's `Arc` points at the recorder itself, with no second `Arc` around it"
    );

    let erased: Arc<dyn RunRecorder> = recorder;
    let setup = RunSetup::new(Arc::clone(&erased), OfflineBroker, Pinned(INSTANT));
    assert!(
        Arc::ptr_eq(&setup.recorder, &erased),
        "an `Arc<dyn RunRecorder>` is kept as it is too"
    );
}

#[test]
fn a_setup_starts_without_streaming_and_the_setter_turns_it_on() {
    let setup = RunSetup::new(MemoryRecorder::new(), OfflineBroker, Pinned(INSTANT));
    assert!(
        setup.streaming.is_none(),
        "a setup starts without streaming"
    );
    assert!(
        format!("{setup:?}").contains("streaming: false"),
        "`Debug` shows that streaming is off: {setup:?}"
    );

    let setup = setup.streaming(|_round, _piece| {});
    assert!(setup.streaming.is_some(), "the setter stores the callback");
    assert!(
        format!("{setup:?}").contains("streaming: true"),
        "`Debug` shows that streaming is on: {setup:?}"
    );
}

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
        ThinkingMode::Never,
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
