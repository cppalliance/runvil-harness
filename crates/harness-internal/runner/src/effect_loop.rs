//! The effect loop: the Harness steps an Engine `Run` and performs its effects.
//!
//! The loop is `step -> record -> perform -> await an answer -> record ->
//! resume`. Every step's events are handed to the run's recorder before any
//! of the step's effects is issued, so an effect's record never precedes the
//! events its step reported. The recorder is handed each event as its
//! record and as the event itself. Each effect is appended as its
//! [`record`](runvil_engine::effect::Effect::record) and then handled by
//! kind. A chat, render, tool-call, or timer effect's performer future
//! joins the effects in flight, which the loop polls inside the run's own
//! future: the loop starts no task, so a run is one future that any
//! executor can drive. When an effect's future lands, the loop appends the
//! answer's record and resumes the run with it, then steps again. A Vfs
//! effect has no future: it is one file operation, and file operations
//! are synchronous by design, so the loop performs the operation inline
//! through the effect's access, appends the answer's record, and resumes
//! the run at once. It resumes every Vfs effect of a step this way and
//! then steps once, so the loop awaits an answer only when it answered
//! nothing inline. Vfs operations run one at a time in issue order,
//! whichever chain or tool call asked for each.
//!
//! The prompt's Lua asks for a Vfs effect with a `store` call, and the
//! operation works on a store of the run. A run has the store it starts
//! with and one more for each prompt an `execute` runs, and the effect's
//! record names its store, so the loop reads the view and never which
//! store it reaches. The loop answers with the operation's whole outcome.
//!
//! A tool call asks through its files, the desk the loop lends it. Each
//! request joins the run's queue of the calls that asked, which the loop
//! reads beside the effects in flight, before and after it polls them.
//! For a request from a call still in flight, the loop reports the
//! operation to the run with `Run::request_file` and steps, and the run
//! issues it as a Vfs effect whose asker is the call. The loop performs
//! it on the run's filesystem through the call's own access, inside a
//! guard that turns a panic of the Host's policy or backend into a
//! backend failure, appends the answer's record, resumes the run with
//! the receipt of the outcome, and hands the whole outcome to the call's
//! desk, which wakes the call. The tool call stays in flight throughout.
//! A request from a call that has landed or was aborted is dropped, and a
//! Vfs effect whose call has gone since it asked is answered `Dropped`
//! unperformed.
//!
//! While the recorder answers at once, the loop performs a request and
//! wakes its call without returning to its executor, so it makes that
//! return itself. After a set number of requests, and before it reports
//! the next one, the run's future wakes itself and returns pending once.
//! Which task the executor polls next is the executor's choice, so the
//! return is one more chance for its other tasks, one that raises a
//! cancel or a stop among them, and no promise.
//! An executor that takes its tasks in turn runs them then, however long
//! a tool call keeps asking. No Vfs effect is outstanding at that point,
//! and the request is still at its desk.
//!
//! An effect the step withdraws is answered `Dropped` without being
//! performed, and a withdrawn effect an earlier step issued is aborted
//! and answered `Dropped`, so the step that decides the run leaves the
//! loop nothing to perform.
//!
//! The loop waits on five things at once: the run's cancel flag, the stop
//! a Host raises through [`RunControl::stop_round`](crate::RunControl::stop_round),
//! the messages a Host sends through
//! [`RunControl::send`](crate::RunControl::send), the next file request
//! of a tool call, and the next effect to
//! land. A cancel aborts every effect in flight,
//! answers each `Dropped`, and steps the run, which reads the same flag,
//! to `Done`. A stop aborts every effect in flight except tool calls that
//! survive stops and answers each `Dropped`, leaving the cancel flag
//! clear, so the run decides what a dropped call means: a `pcall` catches
//! it, and an uncaught one ends the run canceled. The loop also looks for
//! a stop before each step and before it starts a step's effects, and
//! lowers each stop it sees once it has dropped what the stop reached,
//! none included, so a stop never reaches an effect started after the
//! loop saw it. A stop seen before a step drops the round in flight
//! before the step applies a message delivered meanwhile, so the run
//! applies the drop first and the message stays queued. A stop first seen
//! after a step that withdrew a model round for a message also drops,
//! unstarted, each model round that step issued for the same task: that
//! reissue is the request the Host stopped. A drop made before a step's
//! effects start resumes the run as an inline answer does, so once the
//! step's effects start the loop steps again instead of awaiting an
//! answer. A Vfs effect is never in flight at a cancel or a stop: it is
//! answered before the loop waits again. A drop is an answer, recorded
//! like any other, so every effect record has exactly one answer record.
//! Tool calls beyond the setup's cap wait unstarted, oldest first, so none
//! starves, and a cancel, a stop, or a withdrawal reaches them by the same
//! reach as the effects in flight. Chat, render, and timer effects never
//! wait and never count toward the cap.
//!
//! A performer that panics is caught where its future is polled: its
//! effect is answered `Dropped` and the panic is logged, so a lost
//! performer can never leave the run waiting forever.
//!
//! The loop delivers each message a Host sends to the run's main chain
//! through `Run::deliver`, and records the events that return before the
//! step that applies the message: those of the answers resumed since the
//! last step, so a reply that landed first is recorded first, then the
//! message's `InboxMessage` event. A message sent before the run starts
//! is delivered before its first step, and a later one the next time the
//! loop waits, and then the loop steps again. A stop
//! raised before a send is handled first, and so is every answer that
//! landed beside it, so a round whose answer arrived is not withdrawn for
//! the message. A message the loop never delivers before the run ends
//! comes back after the run's own unread ones, and the queue refuses every
//! send after that.
//!
//! The run's `Done` ends the run at the recorder with its result. A run
//! that is pending with nothing issued and nothing in flight ends there
//! with an `Internal` error: the run reports a stall itself, so reaching
//! this means the loop lost an effect. The one exception is a run whose
//! main chain waits for input, which the loop leaves waiting for a send
//! or a cancel.

use std::any::Any;
use std::collections::{BTreeMap, HashMap};
use std::future::{Future, poll_fn};
use std::num::NonZeroUsize;
use std::panic::AssertUnwindSafe;
use std::pin::Pin;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::task::{Context, Poll, Wake, Waker};

use futures_util::future::{AbortHandle, Abortable, Aborted, FutureExt as _};
use futures_util::stream::{FuturesUnordered, StreamExt as _};
use runvil_engine::cancel::CancelHandle;
use runvil_engine::effect::{Effect, EffectAnswer, EffectId, IssuedEffect, VfsAsker, VfsReceipt};
use runvil_engine::event::{Event, ReplyOrigin};
use runvil_engine::ids::{ChainId, Provenance, TaskId};
use runvil_engine::vfs::{Access, VfsError, VfsOp, VfsOutcome, perform_vfs_op};
use runvil_engine::{BoxFuture, Error, ErrorCode};
use runvil_engine::{Run, Step};
use runvil_plugin::ToolFiles;
use tracing::Instrument as _;

use crate::display_chain::display_chain;
use crate::harness::{RunControl, SendQueue, StopSignal};
use crate::performers::{InferenceBroker, PieceSink, Timer, ToolPerformer};
use crate::recorder::{Record, RecordKind, RunId, RunRecorder, make_recorder_error, refused};
use crate::setup::{HostSink, RunSetup};
use crate::tool_files::{Asked, CallDesk};

/// The message of the failure a stalled run ends with.
const STALLED: &str = "the effect loop has nothing to await for a pending run";

/// Drives `run` to its end: chat effects go to
/// `setup.broker`, renders and tool calls to `tool`
/// with at most `setup.max_tool_calls_in_flight`
/// calls in flight, and timers to `setup.timer`. Every
/// event, effect, and answer is recorded at
/// `setup.recorder` under `run_id`. `cancel` must be
/// the flag `run` was built with.
///
/// Every effect in flight is dropped when `cancel` fires, and the run
/// sees the same cancel. Ends the run at the recorder with its result,
/// the final text or the error that ended it, and returns it.
///
/// A run that is pending with nothing to await ends with an `Internal`
/// error, once every future the loop still holds is torn down, unless its
/// main chain waits for input: nothing can send to a run this function
/// drives, so only `cancel` ends that wait.
///
/// When `setup.streaming` holds the Host's callback, each model round of a
/// section's own `models.loop` is handed a callback that adds the round
/// to each piece and passes both on to the Host's callback, which the
/// setup keeps for the whole drive. The loop passes every piece on, and
/// it neither buffers nor skips one. The Host's callback returns at once
/// and never calls into the Harness, `RunControl` included: the loop is
/// not reentrant and handles a stop, a message, or a cancel only when it
/// waits. A Host's callback that panics ends its round `Dropped`, as a
/// broker that panics does.
///
/// The future is boxed internally: the step machinery is large, and the
/// caller's own future stays small. It is `Send`, and it needs no runtime
/// of its own: every performer future is polled inside it.
///
/// # Errors
/// Returns the error that ended the run, or a `RecorderFailed` refusal
/// with the run's `Run` fact when the recorder refuses a write, a code no
/// result of the run has. A refusal ends nothing: every effect still in
/// flight is torn down with the future, the run is abandoned mid-flight,
/// and the recorder is not told it ended.
pub async fn drive_run(
    run: Run,
    setup: &RunSetup,
    tool: Arc<dyn ToolPerformer>,
    run_id: RunId,
    cancel: CancelHandle,
) -> Result<String, Error> {
    let control = RunControl::new(cancel);
    let (result, _unread) = drive(run, setup, tool, run_id, &control).await;
    result
}

/// As `drive_run` under `control`'s cancel flag, and
/// drops the effects in flight but stop survivors
/// each time `control` raises a stop, and delivers
/// each message it sends. Returns the result beside
/// the messages the run never read, oldest first.
pub(crate) async fn drive(
    run: Run,
    setup: &RunSetup,
    tool: Arc<dyn ToolPerformer>,
    run_id: RunId,
    control: &RunControl,
) -> (Result<String, Error>, Vec<String>) {
    let mut driver = Driver {
        run,
        broker: Arc::clone(&setup.broker),
        tool,
        timer: Arc::clone(&setup.timer),
        recorder: Arc::clone(&setup.recorder),
        run_id,
        flights: Flights::new(setup.max_tool_calls_in_flight),
        asked: Arc::new(Asked::default()),
        cancel: control.cancel_handle().clone(),
        stop: Arc::clone(control.stop_signal()),
        inbox: InboxState {
            sends: Arc::clone(control.send_queue()),
            unread: Vec::new(),
            pending_sends: Vec::new(),
            rendered_tasks: Vec::new(),
        },
    };
    let result = Box::pin(driver.drive(setup.streaming.as_ref())).await;
    (result, driver.inbox.unread)
}

/// Host message queue, deferred sends, unread messages, and tasks whose
/// `Render` answer synchronously queued a `Chat` round inside `Run`.
struct InboxState {
    /// The messages the Host sent that the loop has not delivered yet.
    sends: Arc<SendQueue>,
    /// The messages the run never read, once it ends: `Done`'s, then any
    /// deferred sends, then the ones the loop never popped.
    unread: Vec<String>,
    /// Messages popped from `sends` waiting on one `step()` (when a main
    /// `Render` landed beside `Woken::Sent`) or saved for `unread` on cancel.
    pending_sends: Vec<String>,
    /// Tasks whose `EffectAnswer::Render(Ok(_))` resumed `Run` since the
    /// previous step completed.
    rendered_tasks: Vec<TaskId>,
}

/// One run being driven.
struct Driver {
    run: Run,
    /// Performs `Chat` effects.
    broker: Arc<dyn InferenceBroker>,
    /// Performs `ToolCall` and `Render` effects.
    tool: Arc<dyn ToolPerformer>,
    /// Performs `Timer` effects.
    timer: Arc<dyn Timer>,
    recorder: Arc<dyn RunRecorder>,
    run_id: RunId,
    /// The chat, render, tool-call, and timer effects in flight and the
    /// tool calls waiting for a slot. Dropping the driver drops their futures, so
    /// nothing a performer holds outlives the drive however it ends.
    flights: Flights,
    /// The tool calls that asked for a file operation, one entry for each
    /// request the loop has not taken off its call's desk.
    asked: Arc<Asked>,
    cancel: CancelHandle,
    stop: Arc<StopSignal>,
    inbox: InboxState,
}

/// What the loop does after processing a `Step::Pending`.
enum StepFlow {
    /// Step the run again without waiting.
    Continue,
    /// Await the next control signal or effect answer.
    Wait,
    /// End the run immediately with this result.
    Finish(Result<String, Error>),
}

/// What ended the loop's wait.
enum Woken {
    /// The run's cancel flag fired.
    Cancel,
    /// The Host raised a stop.
    Stop,
    /// The Host sent these messages, oldest first.
    Sent(Vec<String>),
    /// This tool call asked for a file operation.
    Asked(EffectId),
    /// An effect's future landed with its answer.
    Landed(EffectId, Provenance, EffectAnswer),
}

/// A Vfs effect, which the loop answers inline: who asked for it, the
/// access it runs on, and the operation.
struct InlineVfs {
    asker: VfsAsker,
    access: Arc<Access>,
    op: VfsOp,
}

impl Driver {
    /// Drives the run to its end. `streaming` is the setup's callback for
    /// live pieces, which the setup owns for the whole drive.
    async fn drive(&mut self, streaming: Option<&HostSink>) -> Result<String, Error> {
        let early = self.inbox.sends.take();
        if self.cancel.is_canceled() {
            self.inbox.pending_sends = early;
        } else {
            self.deliver(early).await?;
        }
        loop {
            // Reconcile control signals in `cancel > stop` order before
            // stepping, so a cancel never lets `act_on_stop` launch waiting
            // stop-surviving tool calls, and a stop raised after a `Render`
            // landed still reaches the `Chat` round queued inside `Run`.
            let pre_step_stopped = if self.cancel.is_canceled() {
                self.inbox.rendered_tasks.clear();
                Vec::new()
            } else if self.stop.is_raised() {
                self.act_on_stop(Reach::AllButSurvivors).await?;
                std::mem::take(&mut self.inbox.rendered_tasks)
            } else {
                Vec::new()
            };
            match self.run.step() {
                Step::Done {
                    result,
                    events,
                    unread,
                } => {
                    self.inbox.unread = unread;
                    self.inbox
                        .unread
                        .extend(std::mem::take(&mut self.inbox.pending_sends));
                    self.inbox.unread.extend(self.inbox.sends.end());
                    self.commit_events(events).await?;
                    // `Done` is returned only once every effect is
                    // answered, so nothing is in flight.
                    return self.end(result).await;
                }
                Step::Pending {
                    effects,
                    events,
                    withdrawn,
                    waiting_for_input,
                } => {
                    match self
                        .handle_pending(
                            effects,
                            events,
                            withdrawn,
                            waiting_for_input,
                            pre_step_stopped,
                            streaming,
                        )
                        .await?
                    {
                        StepFlow::Continue => {}
                        StepFlow::Wait => self.await_answer().await?,
                        StepFlow::Finish(result) => return result,
                    }
                }
            }
        }
    }

    /// Commits a pending step's events, reconciles `cancel > withdrawn > stop`,
    /// starts or drops each issued effect, and flushes any deferred sends.
    async fn handle_pending(
        &mut self,
        effects: Vec<IssuedEffect>,
        events: Vec<Event>,
        withdrawn: Vec<EffectId>,
        waiting_for_input: bool,
        mut stopped: Vec<TaskId>,
        streaming: Option<&HostSink>,
    ) -> Result<StepFlow, Error> {
        self.commit_events(events).await?;
        if self.cancel.is_canceled() {
            self.drop_step_effects(effects).await?;
            return Ok(StepFlow::Continue);
        }
        let mut answered = self
            .reconcile_step(&effects, &withdrawn, &mut stopped)
            .await?;
        if self.cancel.is_canceled() {
            self.drop_step_effects(effects).await?;
            return Ok(StepFlow::Continue);
        }
        for issued in effects {
            self.commit_effect(&issued).await?;
            let (id, provenance) = (issued.id, &issued.provenance);
            let reissued = matches!(issued.effect, Effect::Chat { round, .. } if round.origin == ReplyOrigin::Chat)
                && stopped.contains(&provenance.task);
            if reissued || withdrawn.binary_search(&id).is_ok() {
                self.drop_effect(id, provenance).await?;
                answered = true;
                continue;
            }
            if let Some(vfs) = self.perform(id, provenance, issued.effect, streaming) {
                self.answer_vfs(id, provenance, vfs).await?;
                answered = true;
            }
        }
        if !self.inbox.pending_sends.is_empty() {
            if self.cancel.is_canceled() {
                self.drop_in_flight(Reach::All).await?;
                return Ok(StepFlow::Continue);
            }
            if self.stop.is_raised() {
                self.act_on_stop(Reach::AllButSurvivors).await?;
            }
            let texts = std::mem::take(&mut self.inbox.pending_sends);
            self.deliver(texts).await?;
            return Ok(StepFlow::Continue);
        }
        if answered {
            return Ok(StepFlow::Continue);
        }
        if self.flights.is_empty() && !waiting_for_input {
            self.flights.clear();
            self.inbox
                .unread
                .extend(std::mem::take(&mut self.inbox.pending_sends));
            self.inbox.unread.extend(self.inbox.sends.end());
            let result = self
                .end(Err(Error::new(
                    ErrorCode::Internal,
                    STALLED,
                    ErrorCode::Internal.prose(),
                )))
                .await;
            return Ok(StepFlow::Finish(result));
        }
        Ok(StepFlow::Wait)
    }

    /// Reconciles `withdrawn` and any raised `stop` in one pass before
    /// `Flights::fill` launches waiting calls or new step effects start.
    async fn reconcile_step(
        &mut self,
        effects: &[IssuedEffect],
        withdrawn: &[EffectId],
        stopped: &mut Vec<TaskId>,
    ) -> Result<bool, Error> {
        if self.stop.is_raised() {
            stopped.extend(self.flights.round_tasks(withdrawn));
            for issued in effects {
                if matches!(issued.effect, Effect::Chat { round, .. } if round.origin == ReplyOrigin::Chat)
                    && withdrawn.binary_search(&issued.id).is_ok()
                {
                    stopped.push(issued.provenance.task.clone());
                }
            }
            stopped.append(&mut self.inbox.rendered_tasks);
            let reach = if withdrawn.is_empty() {
                Reach::AllButSurvivors
            } else {
                Reach::StopOrWithdrawn(withdrawn)
            };
            return self.act_on_stop(reach).await;
        }
        self.inbox.rendered_tasks.clear();
        if !withdrawn.is_empty() {
            self.drop_in_flight(Reach::Withdrawn(withdrawn)).await?;
            return Ok(true);
        }
        Ok(false)
    }

    /// Commits and answers `Dropped` for every effect of a canceled step,
    /// then drops everything still in flight.
    async fn drop_step_effects(&mut self, effects: Vec<IssuedEffect>) -> Result<(), Error> {
        self.inbox.rendered_tasks.clear();
        for issued in effects {
            self.commit_effect(&issued).await?;
            self.drop_effect(issued.id, &issued.provenance).await?;
        }
        self.drop_in_flight(Reach::All).await
    }

    /// Ends the run at the recorder with `result` and returns it.
    async fn end(&mut self, result: Result<String, Error>) -> Result<String, Error> {
        self.recorder
            .end_run(self.run_id, result.clone())
            .await
            .map_err(|error| refused(self.run_id, error))?;
        result
    }

    /// Waits for the next answer, then answers every effect already
    /// landed behind it, or acts on a cancel or a stop as soon as one is
    /// raised, or delivers what the Host sent, or reports a tool call's
    /// file request to the run, after a turn of the executor when the
    /// run's queue of requests says one is due.
    ///
    /// Before a delivery, a stop raised before the messages were sent is
    /// handled, so a Host that stops and then sends gets the stop, and
    /// every effect already landed is answered, so the next step finds a
    /// round whose answer arrived answered and does not withdraw it for the
    /// message.
    async fn await_answer(&mut self) -> Result<(), Error> {
        match self.wake().await {
            Woken::Cancel => self.drop_in_flight(Reach::All).await,
            Woken::Stop => {
                if self.cancel.is_canceled() {
                    self.drop_in_flight(Reach::All).await
                } else {
                    self.act_on_stop(Reach::AllButSurvivors).await.map(drop)
                }
            }
            Woken::Sent(texts) => {
                if self.cancel.is_canceled() {
                    self.inbox.pending_sends.extend(texts);
                    return self.drop_in_flight(Reach::All).await;
                }
                if self.stop.is_raised() {
                    self.act_on_stop(Reach::AllButSurvivors).await?;
                }
                if self.cancel.is_canceled() {
                    self.inbox.pending_sends.extend(texts);
                    return self.drop_in_flight(Reach::All).await;
                }
                self.answer_landed().await?;
                if self.cancel.is_canceled() {
                    self.inbox.pending_sends.extend(texts);
                    return self.drop_in_flight(Reach::All).await;
                }
                let root = TaskId::from(ChainId::root());
                if self.inbox.rendered_tasks.contains(&root) {
                    self.inbox.pending_sends.extend(texts);
                    return Ok(());
                }
                self.deliver(texts).await
            }
            Woken::Asked(call) => {
                // Every Vfs effect is answered before the loop waits, so
                // none is outstanding during the turn, and the request
                // stays at its desk. A stop or a cancel raised during the
                // turn is handled as one raised while a call asks.
                if self.asked.turn_due() {
                    give_a_turn().await;
                }
                self.report_request(call);
                Ok(())
            }
            Woken::Landed(id, provenance, answer) => {
                self.answer(id, &provenance, answer).await?;
                self.answer_landed().await
            }
        }
    }

    /// Reports the oldest file request of tool call `call` to the run,
    /// which issues it as a Vfs effect at the next step. A call that has
    /// landed or was aborted has no desk, and a request whose future was
    /// dropped has left its desk, so neither is reported.
    fn report_request(&mut self, call: EffectId) {
        let Some(op) = self.flights.desk(call).and_then(|desk| desk.next_request()) else {
            return;
        };
        self.run.request_file(call, op);
    }

    /// Answers one Vfs effect inline: performs the operation through the
    /// effect's access, records the answer, and resumes the run with it.
    ///
    /// The prompt's Lua that asked takes the whole outcome as the answer
    /// of its `store` call. A tool call that asked gets the whole outcome
    /// at its desk, which wakes it, once the run has the outcome's
    /// receipt. When that call has landed or was aborted since it asked,
    /// the effect is answered `Dropped` unperformed.
    ///
    /// The access is this function's own, so it drops when the function
    /// returns, and the Harness holds no way to a store between effects.
    /// The drop is hygiene only: claims follow happens-before within the
    /// run's scope, and the run ends that scope at `Done` however long
    /// any access is held.
    async fn answer_vfs(
        &mut self,
        id: EffectId,
        provenance: &Provenance,
        vfs: InlineVfs,
    ) -> Result<(), Error> {
        let InlineVfs { asker, access, op } = vfs;
        let call = match asker {
            VfsAsker::Lua { .. } => {
                let answer = EffectAnswer::Vfs(perform_vfs_op(&access, &op));
                return self.answer(id, provenance, answer).await;
            }
            VfsAsker::Tool { call } => call,
        };
        let Some(desk) = self.flights.desk(call).cloned() else {
            return self.drop_effect(id, provenance).await;
        };
        let outcome = perform_contained(&access, &op);
        let receipt = match &outcome {
            Ok(outcome) => Ok(VfsReceipt::of(outcome)),
            Err(error) => Err(error.clone()),
        };
        self.answer(id, provenance, EffectAnswer::VfsReceipt(receipt))
            .await?;
        desk.deliver(outcome);
        Ok(())
    }

    /// Acts on a raised stop: drops whatever is in flight that `reach` takes,
    /// which may be nothing, then lowers the stop. Returns whether it answered
    /// any effect, since each answer resumes a chain the run must step.
    async fn act_on_stop(&mut self, reach: Reach<'_>) -> Result<bool, Error> {
        let owed = self.flights.len();
        self.drop_in_flight(reach).await?;
        self.stop.lower();
        Ok(self.flights.len() < owed)
    }

    /// Waits for the cancel flag, a raised stop, a sent message, a tool
    /// call's file request, or the next effect to land, checked in that
    /// order, so a stop drops a round whose answer or message arrived
    /// beside it. The requests are checked a second time once the effects
    /// in flight are polled, because a tool call asks while it is polled.
    /// Every arm is event-driven: the cancel, the stop, a send, and a
    /// request wake the loop as they are raised and a future wakes it as
    /// it lands, so a fully suspended run costs no wakeups while it waits.
    async fn wake(&mut self) -> Woken {
        let mut canceled = self.cancel.canceled();
        let stop = &self.stop;
        let sends = &self.inbox.sends;
        let asked = &self.asked;
        let flights = &mut self.flights;
        poll_fn(|cx| {
            if Pin::new(&mut canceled).poll(cx).is_ready() {
                return Poll::Ready(Woken::Cancel);
            }
            if stop.poll_raised(cx).is_ready() {
                return Poll::Ready(Woken::Stop);
            }
            if let Poll::Ready(texts) = sends.poll_sent(cx) {
                return Poll::Ready(Woken::Sent(texts));
            }
            if let Poll::Ready(call) = asked.poll_next(cx) {
                return Poll::Ready(Woken::Asked(call));
            }
            if let Poll::Ready((id, provenance, answer)) = flights.poll_landed(cx) {
                return Poll::Ready(Woken::Landed(id, provenance, answer));
            }
            asked.poll_next(cx).map(Woken::Asked)
        })
        .await
    }

    /// Answers every effect that has already landed, without waiting.
    async fn answer_landed(&mut self) -> Result<(), Error> {
        while let Some((id, provenance, answer)) = self.flights.landed_now() {
            self.answer(id, &provenance, answer).await?;
        }
        Ok(())
    }

    /// Answers `Dropped`, in effect order, each effect waiting or in
    /// flight that `reach` takes. The aborted futures are then torn down,
    /// so whatever a dropped performer held is gone before the run steps
    /// on; an effect `reach` spared that landed meanwhile is answered too.
    async fn drop_in_flight(&mut self, reach: Reach<'_>) -> Result<(), Error> {
        for (id, provenance) in self.flights.abort(reach) {
            self.drop_effect(id, &provenance).await?;
        }
        self.answer_landed().await
    }

    /// Records the `Dropped` answer for one effect and resumes the run
    /// with it.
    async fn drop_effect(&mut self, id: EffectId, provenance: &Provenance) -> Result<(), Error> {
        self.answer(id, provenance, EffectAnswer::Dropped).await
    }

    /// Records one answer and resumes the run with it.
    async fn answer(
        &mut self,
        id: EffectId,
        provenance: &Provenance,
        answer: EffectAnswer,
    ) -> Result<(), Error> {
        let rendered = matches!(answer, EffectAnswer::Render(_));
        self.commit_answer(id, provenance, &answer).await?;
        self.run.resume(id, answer);
        if rendered {
            self.inbox.rendered_tasks.push(provenance.task.clone());
        }
        Ok(())
    }

    /// Puts the future of a chat, render, tool-call, or timer effect in
    /// flight, where a tool call may wait for a slot, and returns `None`.
    /// The performer is called inside its future, so a performer that
    /// panics as it is called is caught like one that panics as it runs.
    /// A tool call gets a desk of its own, through which its tool asks
    /// for file operations while the call is in flight.
    ///
    /// A Vfs effect goes nowhere and is handed back as it is, for the
    /// caller to answer inline.
    ///
    /// A section's own `Chat` round is handed a callback that adds the
    /// round to each piece and passes it to `streaming`, the Host's
    /// callback, when the setup has one. Every other round gets none.
    fn perform(
        &mut self,
        id: EffectId,
        provenance: &Provenance,
        effect: Effect,
        streaming: Option<&HostSink>,
    ) -> Option<InlineVfs> {
        let (kind, answer): (Kind, BoxFuture<'static, EffectAnswer>) = match effect {
            Effect::Chat {
                binding,
                messages,
                tools,
                round,
                ..
            } => {
                let broker = Arc::clone(&self.broker);
                let options = binding.completion_options();
                // An Infer round uses only the finished reply, so it gets None.
                let on_piece: Option<PieceSink> = match (streaming, round.origin) {
                    (Some(host), ReplyOrigin::Chat) => {
                        // The round's future is `'static`, so its callback owns a handle
                        // to the Host's callback: one count for each round that streams.
                        let host = Arc::clone(host);
                        Some(Arc::new(move |piece| host(round, piece)))
                    }
                    _ => None,
                };
                let round = async move {
                    let completion = broker
                        .chat(binding, messages, tools, options, round, on_piece)
                        .await;
                    EffectAnswer::Chat(completion)
                };
                (Kind::Round, Box::pin(round))
            }
            Effect::Render {
                entry,
                binding,
                offered,
            } => {
                let performer = Arc::clone(&self.tool);
                let model = binding.render_info();
                let render = async move {
                    match performer.render(entry, model, offered).await {
                        Ok(rendered) => EffectAnswer::Render(rendered),
                        Err(error) => {
                            tracing::error!(
                                error = %display_chain(&error),
                                "a render failed; its effect is dropped"
                            );
                            EffectAnswer::Dropped
                        }
                    }
                };
                (Kind::Other, Box::pin(render))
            }
            Effect::ToolCall {
                tool,
                alias,
                args,
                origin,
                survives_stop,
            } => {
                let performer = Arc::clone(&self.tool);
                let desk = CallDesk::open(id, &self.asked);
                let files: Arc<dyn ToolFiles> = Arc::clone(&desk) as _;
                let call = async move {
                    let output = performer.call(tool, alias, origin, args, files).await;
                    EffectAnswer::ToolCall(output)
                };
                self.flights
                    .queue(id, provenance.clone(), survives_stop, desk, Box::pin(call));
                return None;
            }
            Effect::Vfs { asker, access, op } => return Some(InlineVfs { asker, access, op }),
            Effect::Timer { duration } => {
                let timer = Arc::clone(&self.timer);
                let sleep = async move {
                    timer.sleep(duration).await;
                    EffectAnswer::Timer
                };
                (Kind::Other, Box::pin(sleep))
            }
        };
        self.flights.start(id, provenance.clone(), kind, answer);
        None
    }

    /// Delivers each of `texts`, oldest first, to the run's main chain
    /// for the next step to apply, and records the events each delivery
    /// returns, in order, as it is made: those of the answers resumed
    /// since the last step, then the message's `InboxMessage` event.
    async fn deliver(&mut self, texts: Vec<String>) -> Result<(), Error> {
        for text in texts {
            let events = self.run.deliver(text);
            self.commit_events(events).await?;
        }
        Ok(())
    }

    /// Appends one step's events to the recorder.
    async fn commit_events(&mut self, events: Vec<Event>) -> Result<(), Error> {
        for event in events {
            self.commit_event(&event).await?;
        }
        Ok(())
    }

    /// Hands one event to the recorder: its record, and the event itself.
    async fn commit_event(&mut self, event: &Event) -> Result<(), Error> {
        let payload = serde_json::to_value(event)
            .map_err(|error| refused(self.run_id, make_recorder_error(error)))?;
        let event_record = record(event.provenance(), RecordKind::Event, None, payload);
        self.recorder
            .append_event(self.run_id, event_record, event)
            .await
            .map_err(|error| refused(self.run_id, error))
    }

    /// Appends one issued effect's record.
    async fn commit_effect(&mut self, issued: &IssuedEffect) -> Result<(), Error> {
        self.append(record(
            &issued.provenance,
            RecordKind::Effect,
            Some(issued.id.get()),
            issued.effect.record(),
        ))
        .await
    }

    /// Appends one answer's record under its effect's provenance.
    async fn commit_answer(
        &mut self,
        id: EffectId,
        provenance: &Provenance,
        answer: &EffectAnswer,
    ) -> Result<(), Error> {
        self.append(record(
            provenance,
            RecordKind::Answer,
            Some(id.get()),
            answer.record(),
        ))
        .await
    }

    async fn append(&mut self, record: Record) -> Result<(), Error> {
        self.recorder
            .append(self.run_id, record)
            .await
            .map_err(|error| refused(self.run_id, error))
    }
}

/// How one future in flight ended: its answer or its panic's payload, or
/// the abort the loop applied.
type Landing = (EffectId, Result<std::thread::Result<EffectAnswer>, Aborted>);

/// Which held effects an abort reaches.
#[derive(Clone, Copy, Debug)]
enum Reach<'a> {
    /// Every effect, waiting or in flight: a cancel.
    All,
    /// Every effect but the tool calls that survive stops: a stop.
    AllButSurvivors,
    /// The listed effects, waiting or in flight: the effects a step
    /// withdrew, in effect order.
    Withdrawn(&'a [EffectId]),
    /// Every effect a stop drops plus every effect a step withdrew, taken
    /// together before `Flights::fill` frees slots for waiting calls.
    StopOrWithdrawn(&'a [EffectId]),
}

impl Reach<'_> {
    /// Whether this reach takes effect `id`, which survives stops when
    /// `survives_stop` is set.
    fn takes(self, id: EffectId, survives_stop: bool) -> bool {
        match self {
            Reach::All => true,
            Reach::AllButSurvivors => !survives_stop,
            Reach::Withdrawn(ids) => ids.binary_search(&id).is_ok(),
            Reach::StopOrWithdrawn(ids) => !survives_stop || ids.binary_search(&id).is_ok(),
        }
    }
}

/// What kind of effect one in flight is, where the loop treats kinds
/// apart.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    /// A model round, which a message can withdraw for the run to reissue.
    Round,
    /// A tool call, which counts toward the cap.
    ToolCall,
    /// A render or a timer.
    Other,
}

/// One effect in flight: what the loop needs to answer or drop it.
struct InFlight {
    /// The provenance the effect was issued under, for its answer record.
    provenance: Provenance,
    /// Aborts the effect's future.
    abort: AbortHandle,
    /// What kind of effect it is.
    kind: Kind,
    /// Whether the effect is a tool call that survives stops, which a
    /// stop leaves alone.
    survives_stop: bool,
    /// The desk of a tool call, through which its tool asks for file
    /// operations. It goes when the call lands or is aborted.
    desk: Option<Arc<CallDesk>>,
}

/// A tool call waiting for a slot: its performer future, not yet polled,
/// and its desk.
struct Waiting {
    provenance: Provenance,
    survives_stop: bool,
    desk: Arc<CallDesk>,
    answer: BoxFuture<'static, EffectAnswer>,
}

/// Records whether `FuturesUnordered` self-woke during a non-blocking
/// `landed_now` poll (e.g. after cooperative yielding or `Dequeue::Inconsistent`).
#[derive(Default)]
struct WakeFlag(AtomicBool);

impl Wake for WakeFlag {
    fn wake(self: Arc<Self>) {
        self.0.store(true, Ordering::Release);
    }

    fn wake_by_ref(self: &Arc<Self>) {
        self.0.store(true, Ordering::Release);
    }
}

/// The effects in flight and their futures, and the tool calls waiting
/// for a slot.
///
/// Every future in flight sits in one `FuturesUnordered` as an `Abortable`
/// future under `catch_unwind`. An aborted future leaves the keyed set at
/// once, since the loop answers its effect as it aborts it, and is torn
/// down the next time the set is polled; whatever it yields then is
/// discarded, so the run never sees two answers for one effect.
struct Flights {
    futures: FuturesUnordered<BoxFuture<'static, Landing>>,
    /// The effects in flight still owed an answer. A landing for an id not
    /// here is an aborted future's late end and is discarded.
    effects: HashMap<EffectId, InFlight>,
    /// Tool calls waiting for a slot; the lowest id starts first.
    waiting: BTreeMap<EffectId, Waiting>,
    /// The most tool calls in flight at once.
    cap: NonZeroUsize,
    probe_flag: Arc<WakeFlag>,
    probe_waker: Waker,
}

impl Flights {
    fn new(cap: NonZeroUsize) -> Self {
        let probe_flag = Arc::new(WakeFlag::default());
        let probe_waker = Waker::from(Arc::clone(&probe_flag));
        Self {
            futures: FuturesUnordered::new(),
            effects: HashMap::new(),
            waiting: BTreeMap::new(),
            cap,
            probe_flag,
            probe_waker,
        }
    }

    /// Whether no effect is owed an answer.
    fn is_empty(&self) -> bool {
        self.effects.is_empty() && self.waiting.is_empty()
    }

    /// How many effects are owed an answer, waiting calls included.
    fn len(&self) -> usize {
        self.effects.len() + self.waiting.len()
    }

    /// Tears down every future the set holds, aborted ones not yet polled
    /// included, and every waiting call, with no answer for any of them.
    fn clear(&mut self) {
        self.futures.clear();
        self.effects.clear();
        self.waiting.clear();
    }

    /// Puts `answer`, the future of chat, render, or timer effect `id`, in
    /// flight under `provenance` as `kind`. It never waits and never
    /// counts toward the cap.
    fn start(
        &mut self,
        id: EffectId,
        provenance: Provenance,
        kind: Kind,
        answer: BoxFuture<'static, EffectAnswer>,
    ) {
        self.launch(id, provenance, kind, false, None, answer);
    }

    /// Queues `answer`, the performer future of tool call `id`, under
    /// `provenance`, then starts waiting calls, lowest id first, while
    /// fewer than `cap` tool calls are in flight. `survives_stop` marks a
    /// call that survives stops, and `desk` is the call's desk.
    fn queue(
        &mut self,
        id: EffectId,
        provenance: Provenance,
        survives_stop: bool,
        desk: Arc<CallDesk>,
        answer: BoxFuture<'static, EffectAnswer>,
    ) {
        self.waiting.insert(
            id,
            Waiting {
                provenance,
                survives_stop,
                desk,
                answer,
            },
        );
        self.fill();
    }

    /// The desk of tool call `call`, while the call is in flight. A call
    /// that waits for a slot has not started, so it has asked for nothing.
    fn desk(&self, call: EffectId) -> Option<&Arc<CallDesk>> {
        self.effects.get(&call)?.desk.as_ref()
    }

    /// Starts waiting calls, lowest id first, while fewer than `cap` tool
    /// calls are in flight.
    fn fill(&mut self) {
        let mut running = self
            .effects
            .values()
            .filter(|in_flight| in_flight.kind == Kind::ToolCall)
            .count();
        while running < self.cap.get() {
            let Some((id, call)) = self.waiting.pop_first() else {
                return;
            };
            self.launch(
                id,
                call.provenance,
                Kind::ToolCall,
                call.survives_stop,
                Some(call.desk),
                call.answer,
            );
            running += 1;
        }
    }

    /// Puts `answer`, the performer future of effect `id`, in flight under
    /// `provenance` as `kind`, inside a span that records the effect id,
    /// the task path, and the task-local sequence, so a run's effects
    /// trace as a group. `survives_stop` marks a tool call that survives
    /// stops, and `desk` is a tool call's desk.
    fn launch(
        &mut self,
        id: EffectId,
        provenance: Provenance,
        kind: Kind,
        survives_stop: bool,
        desk: Option<Arc<CallDesk>>,
        answer: BoxFuture<'static, EffectAnswer>,
    ) {
        let span = tracing::info_span!(
            "effect",
            effect = %id,
            task = %provenance.task,
            seq = provenance.seq
        );
        let (abort, registration) = AbortHandle::new_pair();
        let caught = AssertUnwindSafe(answer.instrument(span)).catch_unwind();
        let landing = Abortable::new(caught, registration).map(move |landed| (id, landed));
        self.futures.push(Box::pin(landing));
        self.effects.insert(
            id,
            InFlight {
                provenance,
                abort,
                kind,
                survives_stop,
                desk,
            },
        );
    }

    /// The task of each model round in flight among `ids`, the effects a
    /// step withdrew.
    fn round_tasks(&self, ids: &[EffectId]) -> Vec<TaskId> {
        ids.iter()
            .filter_map(|id| self.effects.get(id))
            .filter(|in_flight| in_flight.kind == Kind::Round)
            .map(|in_flight| in_flight.provenance.task.clone())
            .collect()
    }

    /// Polls for the next effect whose future landed, with its provenance
    /// and answer. A future that panicked lands as `Dropped`, and the
    /// panic is logged against its effect. A tool call that lands frees
    /// its slot for the next waiting call.
    fn poll_landed(&mut self, cx: &mut Context<'_>) -> Poll<(EffectId, Provenance, EffectAnswer)> {
        loop {
            let Poll::Ready(Some((id, landed))) = self.futures.poll_next_unpin(cx) else {
                return Poll::Pending;
            };
            let Some(in_flight) = self.effects.remove(&id) else {
                continue;
            };
            if in_flight.kind == Kind::ToolCall {
                self.fill();
            }
            let answer = match landed {
                Ok(Ok(answer)) => answer,
                Ok(Err(panic)) => {
                    tracing::error!(
                        effect = %id,
                        task = %in_flight.provenance.task,
                        panic = panic_message(&*panic),
                        "a performer panicked; its effect is dropped"
                    );
                    EffectAnswer::Dropped
                }
                // Only an aborted effect's future yields `Aborted`, and an
                // aborted effect left `effects` as it was aborted.
                Err(Aborted) => EffectAnswer::Dropped,
            };
            return Poll::Ready((id, in_flight.provenance, answer));
        }
    }

    /// The next effect that has already landed, without waiting. Polling
    /// also tears down every aborted future the set still holds. Uses a
    /// wake-detecting `Waker` so `FuturesUnordered` early cooperative yields
    /// do not hide ready answers behind yielding futures.
    fn landed_now(&mut self) -> Option<(EffectId, Provenance, EffectAnswer)> {
        let max_passes = self.futures.len().div_ceil(2).saturating_add(4);
        let probe_flag = Arc::clone(&self.probe_flag);
        let probe_waker = self.probe_waker.clone();
        let mut cx = Context::from_waker(&probe_waker);
        for _ in 0..max_passes {
            probe_flag.0.store(false, Ordering::Relaxed);
            match self.poll_landed(&mut cx) {
                Poll::Ready(landed) => return Some(landed),
                Poll::Pending => {
                    if !probe_flag.0.swap(false, Ordering::Acquire) {
                        return None;
                    }
                }
            }
        }
        None
    }

    /// Takes every effect waiting or in flight that `reach` takes:
    /// drops each waiting call's future unstarted, aborts each effect in
    /// flight, and returns each one's id and provenance in effect order,
    /// for the loop to answer `Dropped`. Then starts waiting calls in the
    /// slots it freed, so it never starts a call the same reach takes.
    fn abort(&mut self, reach: Reach<'_>) -> Vec<(EffectId, Provenance)> {
        let in_flight = self
            .effects
            .iter()
            .filter(|(id, in_flight)| reach.takes(**id, in_flight.survives_stop))
            .map(|(id, _)| *id);
        let waiting = self
            .waiting
            .iter()
            .filter(|(id, call)| reach.takes(**id, call.survives_stop))
            .map(|(id, _)| *id);
        let mut chosen: Vec<EffectId> = in_flight.chain(waiting).collect();
        chosen.sort_unstable();
        let mut aborted = Vec::with_capacity(chosen.len());
        for id in chosen {
            if let Some(in_flight) = self.effects.remove(&id) {
                in_flight.abort.abort();
                aborted.push((id, in_flight.provenance));
            } else if let Some(call) = self.waiting.remove(&id) {
                aborted.push((id, call.provenance));
            }
        }
        self.fill();
        aborted
    }
}

/// Returns to the executor once. The future wakes itself before it
/// returns pending, so the executor polls the run again, and the future
/// needs no runtime of its own. Which task the executor polls next is
/// the executor's choice: the return is a chance for its other tasks to
/// run, and no promise that one does before the run is polled again.
async fn give_a_turn() {
    let mut given = false;
    poll_fn(|cx| {
        if given {
            return Poll::Ready(());
        }
        given = true;
        cx.waker().wake_by_ref();
        Poll::Pending
    })
    .await;
}

/// Performs `op`, an operation a tool call asked for, on `access`, and
/// turns a panic inside it into a backend failure. The policy and the
/// backends behind the access of a tool call are the Host's own code, and
/// a panic there must reach the tool as a failed operation, where it
/// would otherwise unwind through the run's future.
fn perform_contained(access: &Access, op: &VfsOp) -> Result<VfsOutcome, VfsError> {
    std::panic::catch_unwind(AssertUnwindSafe(|| access.perform(op))).unwrap_or_else(|_| {
        Err(VfsError::Backend {
            message: "the file operation panicked".to_owned(),
        })
    })
}

/// A panic payload's message, when it carries one.
pub(crate) fn panic_message(payload: &(dyn Any + Send)) -> &str {
    payload
        .downcast_ref::<&str>()
        .copied()
        .or_else(|| payload.downcast_ref::<String>().map(String::as_str))
        .unwrap_or("a panic with no message")
}

/// One record under `provenance`.
fn record(
    provenance: &Provenance,
    kind: RecordKind,
    effect_id: Option<u64>,
    payload: serde_json::Value,
) -> Record {
    Record {
        task_id: provenance.task.to_string(),
        task_seq: provenance.seq,
        kind,
        effect_id,
        payload,
    }
}

#[cfg(test)]
#[path = "effect_loop-tests.rs"]
mod tests;
