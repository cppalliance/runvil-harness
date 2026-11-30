//! How `run` ends a run that never reaches the Engine, and what it
//! returns when the recorder refuses: a model list the broker cannot
//! fetch ends the recorded run with the broker's failure, a list without
//! the selection with a `RequirementsUnmet` failure, and a cancel before
//! `run` or while the broker holds its list with the cancel, each before
//! the run starts; a recorder that refuses a write is a `RecorderFailed`
//! failure naming the run id it issued; a broker that panics answers
//! its round `Dropped`, and so does a streaming callback that panics;
//! and a run over the stock offline broker binds no
//! model, so a round its prompt asks for fails as `model_required` and
//! never reaches the broker.

use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::task::Poll;

use harness_runner::performers::{Delta, OfflineBroker};
use harness_runner::recorder::{MemoryRecorder, RunId};
use harness_runner::{Harness, RunReport, RunSetup};
use runvil_engine::model::{Completion, phrase};
use runvil_engine::{Error, ErrorCode, ErrorFact};

use super::{PendingTimer, answers_to, bare_host, launch, plain_harness, run_beside, setup, until};
use crate::scripted::{Listing, ScriptedBroker};
use crate::support::FailingRecorder;

/// A Pack-free prompt whose one section returns a constant.
const PLAIN: &str = "---\nname: plain\ndescription: d\nrunvil: 0\n---\n\n\
    ## Only\n\n```lua\nreturn 'plain'\n```\n";

/// The run a recorder failure names in its `Run` fact, if any.
fn run_of(error: &Error) -> Option<RunId> {
    error
        .facts
        .get(&ErrorFact::Run)
        .and_then(serde_json::Value::as_i64)
        .map(RunId::from_raw)
}

/// A prompt of one store write and one read.
const STORES: &str = "---\nname: stores\ndescription: d\nrunvil: 0\n---\n\n\
    ## Only\n\n```lua\nstore.write('a.md', '1')\nreturn store.read('a.md')\n```\n";

/// A prompt whose one round sits under a `pcall` that reports how it
/// ended.
const CATCHES_A_ROUND: &str = "---\nname: catches\ndescription: d\nrunvil: 0\n\
    ---\n\n\
    ## Only\n\n```lua\n\
    local ok, err = pcall(models.infer, 'asked')\n\
    return tostring(ok) .. ':' .. err.kind\n```\n";

/// A prompt whose one section round, a `models.loop` of the section's
/// own, sits under a `pcall` that reports how it ended.
const CATCHES_A_LOOP: &str = "---\nname: catches-loop\ndescription: d\nrunvil: 0\n\
    ---\n\n\
    ## Only\n\n```lua\n\
    messages:user('asked')\n\
    local ok, err = pcall(models.loop)\n\
    return tostring(ok) .. ':' .. err.kind\n```\n";

/// A Harness running `source` with `setup` and no Packs.
fn harness_with(source: &str, setup: RunSetup) -> Harness {
    launch(bare_host(), source, setup)
}

/// A Harness running `source` over `recorder` and `broker` with no Packs.
fn harness_over(recorder: &Arc<FailingRecorder>, broker: ScriptedBroker, source: &str) -> Harness {
    harness_with(source, setup(recorder.clone(), broker))
}

/// Asserts that `report` is of a run that ended before it started: the
/// recorder began it, ended it with the reported result, and holds no
/// record between.
#[track_caller]
fn assert_ended_before_it_started(recorder: &FailingRecorder, report: &RunReport) {
    assert_eq!(recorder.begun(), [report.run_id], "the run began");
    assert_eq!(
        recorder.inner().result(report.run_id),
        Some(report.result.clone()),
        "the recorder ends the run with the reported result"
    );
    assert!(
        recorder.inner().records(report.run_id).is_empty(),
        "the run ended before it started"
    );
    assert_eq!(recorder.calls(), 2, "the run's begin and its end");
}

#[tokio::test]
async fn a_model_list_the_broker_cannot_fetch_ends_the_recorded_run_with_the_brokers_failure() {
    let recorder = Arc::new(FailingRecorder::never_failing());
    let code = ErrorCode::Transport;
    let broker = ScriptedBroker::replying().listing(Listing::Fails(code));

    let report = harness_over(&recorder, broker, PLAIN)
        .run()
        .await
        .expect("a failed listing is the run's result");
    let error = report.result.as_ref().expect_err("the lookup failed");
    assert_eq!(error.code, code, "the code is the broker's");
    assert_eq!(
        error.located_message(),
        format!("the model catalog could not be fetched: {}", phrase(code)),
        "the message is the lookup's, the broker's message included"
    );
    assert_ended_before_it_started(&recorder, &report);
}

#[tokio::test]
async fn a_selection_absent_from_the_model_list_ends_the_recorded_run_as_an_unmet_requirement() {
    let recorder = Arc::new(FailingRecorder::never_failing());
    let absent = runvil_engine::model::ModelId::gateway("absent").expect("valid model id");
    let setup = setup(recorder.clone(), ScriptedBroker::replying()).selected_model(absent);

    let report = harness_with(PLAIN, setup)
        .run()
        .await
        .expect("a selection the list lacks is the run's result");
    let error = report.result.as_ref().expect_err("the lookup failed");
    assert_eq!(error.code, ErrorCode::RequirementsUnmet);
    assert_eq!(
        error.located_message(),
        "the selected model `gateway/absent` is absent from the fetched catalog"
    );
    assert_ended_before_it_started(&recorder, &report);
}

#[tokio::test]
async fn a_cancel_while_the_broker_holds_its_list_ends_the_recorded_run_canceled() {
    let recorder = Arc::new(FailingRecorder::never_failing());
    let broker = ScriptedBroker::replying().listing(Listing::Holds);
    let listings = broker.listings();

    let report = run_beside(
        harness_over(&recorder, broker, PLAIN),
        |control| async move {
            until("the run asks for the model list", || {
                listings.load(Ordering::SeqCst) == 1
            })
            .await;
            control.cancel();
        },
    )
    .await
    .expect("a cancel during the model lookup is the run's result");
    assert_eq!(report.result, Err(Error::canceled()));
    assert_ended_before_it_started(&recorder, &report);
}

#[tokio::test]
async fn a_cancel_before_run_ends_the_recorded_run_canceled_against_a_ready_listing() {
    let recorder = Arc::new(FailingRecorder::never_failing());
    let harness = harness_over(&recorder, ScriptedBroker::replying(), PLAIN);
    harness.control().cancel();

    let report = harness
        .run()
        .await
        .expect("a cancel before the run begins is the run's result");
    assert_eq!(report.result, Err(Error::canceled()));
    assert_ended_before_it_started(&recorder, &report);
}

#[tokio::test]
async fn a_recorder_failure_returns_the_recorder_error_holding_the_issued_run_id() {
    let refuses_begin = Arc::new(FailingRecorder::failing_on(1));
    let error = harness_over(&refuses_begin, ScriptedBroker::replying(), STORES)
        .run()
        .await
        .expect_err("a refused begin is the run's error");
    assert_eq!(
        error.code,
        ErrorCode::RecorderFailed,
        "the refusal is the recorder's"
    );
    assert_eq!(run_of(&error), None, "a refused begin issued no run");
    assert!(
        error
            .message
            .starts_with("the run could not be recorded: the run recorder failed: "),
        "{error:?}"
    );

    // A run that ends before it starts has one write after its begin: its
    // end.
    let refuses_end = Arc::new(FailingRecorder::failing_on(2));
    let harness = harness_over(&refuses_end, ScriptedBroker::replying(), STORES);
    harness.control().cancel();
    let error = harness
        .run()
        .await
        .expect_err("a refused end is the run's error");
    assert_eq!(error.code, ErrorCode::RecorderFailed);
    assert_eq!(
        run_of(&error),
        Some(refuses_end.begun()[0]),
        "the error holds the issued run id"
    );
    assert_eq!(refuses_end.inner().result(refuses_end.begun()[0]), None);

    // Every later call names the run the recorder issued: the loop's
    // records and the run's end.
    let baseline = Arc::new(FailingRecorder::never_failing());
    let report = harness_over(&baseline, ScriptedBroker::replying(), STORES)
        .run()
        .await
        .expect("the baseline run is reported");
    assert_eq!(
        report.result,
        Ok("1".to_owned()),
        "the baseline run completes, so its call count is that of a whole run"
    );
    let total = baseline.calls();
    assert!(
        total >= 6,
        "begin, events, two effects, two answers, and the end"
    );
    for call in 2..=total {
        let recorder = Arc::new(FailingRecorder::failing_on(call));
        let error = harness_over(&recorder, ScriptedBroker::replying(), STORES)
            .run()
            .await
            .expect_err("a refused write is the run's error");
        assert_eq!(
            error.code,
            ErrorCode::RecorderFailed,
            "call {call} of {total}: the refusal is the recorder's"
        );
        let issued = recorder.begun();
        assert_eq!(issued.len(), 1, "call {call} of {total}: one run began");
        assert_eq!(
            run_of(&error),
            Some(issued[0]),
            "call {call} of {total}: the error holds the issued run id"
        );
        assert!(
            error.to_string().contains(&format!("refuses call {call}")),
            "call {call} of {total}: {error}"
        );
        assert_eq!(recorder.calls(), call, "nothing is sent after the refusal");
    }
}

#[tokio::test]
async fn a_panicking_broker_answers_its_round_dropped() {
    let in_the_call = ScriptedBroker::new(|_round, _messages| {
        panic!("the broker panics in its call");
    });
    let in_the_round = ScriptedBroker::new(|_round, _messages| {
        Box::pin(std::future::poll_fn(
            |_cx| -> Poll<Result<Box<Completion>, Error>> {
                panic!("the broker panics in its round")
            },
        ))
    });
    for (what, broker) in [("call", in_the_call), ("round", in_the_round)] {
        let recorder = Arc::new(MemoryRecorder::new());
        let report = plain_harness(&recorder, broker, CATCHES_A_ROUND)
            .run()
            .await
            .expect("a panicking broker does not end the run with an error");
        assert_eq!(
            report.result,
            Ok("false:canceled".to_owned()),
            "a panic in the {what}: the pcall caught the dropped round"
        );
        let records = recorder.records(report.run_id);
        assert_eq!(
            answers_to(&records, "Chat"),
            [serde_json::json!("Dropped")],
            "a panic in the {what}: the round is answered Dropped"
        );
    }
}

#[tokio::test]
async fn a_streaming_callback_that_panics_answers_its_round_dropped() {
    let recorder = Arc::new(MemoryRecorder::new());
    let broker = ScriptedBroker::replying().emitting([Delta::Text("one".to_owned())]);
    // The setup owns one handle to the recorder, and the test keeps this
    // second one to read the run's records.
    let setup = setup(recorder.clone(), broker).streaming(|_round, _piece| {
        panic!("the Host's callback panics");
    });

    let report = harness_with(CATCHES_A_LOOP, setup)
        .run()
        .await
        .expect("a panicking callback does not end the run with an error");
    let records = recorder.records(report.run_id);
    assert_eq!(
        answers_to(&records, "Chat"),
        [serde_json::json!("Dropped")],
        "the round whose callback panicked is answered Dropped"
    );
}

#[tokio::test]
async fn a_run_over_the_offline_broker_binds_no_model_and_fails_a_round_where_the_prompt_asks() {
    let recorder = Arc::new(MemoryRecorder::new());
    let setup = RunSetup::new(recorder.clone(), OfflineBroker, PendingTimer::default());

    let report = harness_with(CATCHES_A_ROUND, setup)
        .run()
        .await
        .expect("a run that binds no model is still reported");
    assert_eq!(
        report.result,
        Ok("false:model_required".to_owned()),
        "the pcall caught the round that found no model"
    );
    let records = recorder.records(report.run_id);
    assert!(
        answers_to(&records, "Chat").is_empty(),
        "no round reaches the broker"
    );
}

struct PanickingCatalogBroker {
    in_future: bool,
}

impl harness_runner::performers::InferenceBroker for PanickingCatalogBroker {
    fn models(
        &self,
    ) -> runvil_engine::BoxFuture<'static, Result<runvil_engine::model::ModelCatalog, Error>> {
        assert!(self.in_future, "models panicked synchronously");
        Box::pin(async {
            panic!("models panicked while polled");
        })
    }

    fn supports_streaming(&self) -> bool {
        false
    }

    fn chat(
        &self,
        binding: runvil_engine::model::ModelBinding,
        messages: Vec<runvil_engine::model::Message>,
        tools: Vec<runvil_engine::model::ToolSchema>,
        options: runvil_engine::model::CompletionOptions,
        round: runvil_engine::effect::Round,
        on_piece: Option<harness_runner::performers::PieceSink>,
    ) -> runvil_engine::BoxFuture<'static, Result<Box<Completion>, Error>> {
        OfflineBroker.chat(binding, messages, tools, options, round, on_piece)
    }
}

#[tokio::test]
async fn a_panicking_broker_models_closes_the_begun_run_and_returns_unread() {
    for in_future in [false, true] {
        let recorder = Arc::new(MemoryRecorder::new());
        let setup = RunSetup::new(
            recorder.clone(),
            PanickingCatalogBroker { in_future },
            PendingTimer::default(),
        );
        let harness = harness_with(PLAIN, setup);
        let control = harness.control();
        assert!(control.send("early".to_owned()));

        let report = harness
            .run()
            .await
            .expect("a panicking broker::models is reported, not unwound");
        assert_eq!(
            report.result.as_ref().map_err(|error| error.code),
            Err(ErrorCode::Internal),
            "in_future={in_future}"
        );
        assert_eq!(
            recorder.result(report.run_id),
            Some(report.result),
            "the recorder closes the begun run"
        );
        assert_eq!(report.unread, ["early"]);
    }
}

struct SendsInEndRunRecorder {
    inner: Arc<MemoryRecorder>,
    control: std::sync::OnceLock<harness_runner::RunControl>,
    late_accepted: std::sync::atomic::AtomicBool,
}

impl harness_runner::recorder::RunRecorder for SendsInEndRunRecorder {
    fn begin_run(
        &self,
        meta: harness_runner::recorder::RunMeta,
    ) -> runvil_engine::BoxFuture<'_, Result<RunId, Error>> {
        self.inner.begin_run(meta)
    }

    fn append(
        &self,
        run: RunId,
        record: harness_runner::recorder::Record,
    ) -> runvil_engine::BoxFuture<'_, Result<(), Error>> {
        self.inner.append(run, record)
    }

    fn end_run(
        &self,
        run: RunId,
        result: Result<String, Error>,
    ) -> runvil_engine::BoxFuture<'_, Result<(), Error>> {
        if let Some(control) = self.control.get() {
            let accepted = control.send("late".to_owned());
            self.late_accepted.store(accepted, Ordering::SeqCst);
        }
        self.inner.end_run(run, result)
    }
}

#[tokio::test]
async fn early_end_run_closes_the_send_queue_before_recording_the_end() {
    let recorder = Arc::new(SendsInEndRunRecorder {
        inner: Arc::new(MemoryRecorder::new()),
        control: std::sync::OnceLock::new(),
        late_accepted: std::sync::atomic::AtomicBool::new(true),
    });
    let setup = RunSetup::new(
        recorder.clone(),
        ScriptedBroker::replying(),
        PendingTimer::default(),
    );
    let harness = harness_with(PLAIN, setup);
    let control = harness.control();
    let _ = recorder.control.set(control.clone());
    control.cancel();

    let report = harness.run().await.expect("canceled run is reported");
    assert!(report.result.as_ref().is_err_and(Error::is_canceled));
    assert!(
        !recorder.late_accepted.load(Ordering::SeqCst),
        "send queue must close before end_run runs"
    );
    assert!(report.unread.is_empty());
}

struct FactRecorder {
    fail_begin: bool,
}

impl harness_runner::recorder::RunRecorder for FactRecorder {
    fn begin_run(
        &self,
        _meta: harness_runner::recorder::RunMeta,
    ) -> runvil_engine::BoxFuture<'_, Result<RunId, Error>> {
        let fail_begin = self.fail_begin;
        Box::pin(async move {
            if fail_begin {
                let mut error = Error::new(
                    ErrorCode::RecorderFailed,
                    "begin refused",
                    ErrorCode::RecorderFailed.prose(),
                );
                error.facts.insert(ErrorFact::Run, 99.into());
                return Err(error);
            }
            Ok(RunId::from_raw(7))
        })
    }

    fn append(
        &self,
        _run: RunId,
        _record: harness_runner::recorder::Record,
    ) -> runvil_engine::BoxFuture<'_, Result<(), Error>> {
        Box::pin(async {
            let mut error = Error::new(ErrorCode::Io, "disk full", ErrorCode::Io.prose());
            error.facts.insert(ErrorFact::Path, "/var/runs.db".into());
            Err(error)
        })
    }

    fn end_run(
        &self,
        _run: RunId,
        _result: Result<String, Error>,
    ) -> runvil_engine::BoxFuture<'_, Result<(), Error>> {
        Box::pin(async { Ok(()) })
    }
}

#[tokio::test]
async fn recorder_refusals_keep_non_recorder_facts_and_strip_stray_run_on_begin() {
    let append_err = harness_with(
        STORES,
        RunSetup::new(
            Arc::new(FactRecorder { fail_begin: false }),
            ScriptedBroker::replying(),
            PendingTimer::default(),
        ),
    )
    .run()
    .await
    .expect_err("append refusal is returned");
    assert_eq!(append_err.code, ErrorCode::RecorderFailed);
    assert_eq!(run_of(&append_err), Some(RunId::from_raw(7)));
    assert_eq!(
        append_err.facts.get(&ErrorFact::Path),
        Some(&serde_json::json!("/var/runs.db")),
        "facts from non-RecorderFailed errors survive wrapping"
    );

    let begin_err = harness_with(
        STORES,
        RunSetup::new(
            Arc::new(FactRecorder { fail_begin: true }),
            ScriptedBroker::replying(),
            PendingTimer::default(),
        ),
    )
    .run()
    .await
    .expect_err("begin_run refusal is returned");
    assert_eq!(begin_err.code, ErrorCode::RecorderFailed);
    assert_eq!(
        run_of(&begin_err),
        None,
        "begin_run refusal must not carry a stray Run fact"
    );
}
