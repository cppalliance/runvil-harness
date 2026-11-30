//! The run-level step: `resume -> match request -> dispatch -> resume with
//! answer`, run until no chain can proceed without an answer or a message
//! from the caller. The step applies the messages `Run::deliver` queued,
//! checks that the run can start and starts its first chain on its first
//! call, drains the ready queue, and returns the effects issued since the
//! last step, those `Run::request_file` issued for a tool's file requests
//! and those a render's answer started when `Run::resume` took it, and then
//! those the drain issued, with the events it reported.
//! An empty ready queue with no parked effect and no queued chain that can
//! be admitted is a stall, which ends the run rather than hangs, unless the
//! main chain waits on its inbox: then the step reports `waiting_for_input`,
//! since the caller's next message can move it. A stall ends the run as
//! `stalled`, naming the tasks that wait on their inboxes, or, when none
//! does, with an internal error, since only a scheduler bug gets there.
//! The run's `Done` is withheld until
//! every issued effect has its answer, so every effect the caller was
//! handed has exactly one answer, and it hands back the main chain's
//! unread messages.

use runvil_types::error::{ErrorCode, make_failure_error, place};
use runvil_types::event_lifecycle;
use runvil_types::ids::AbandonReason;
use runvil_vfs::VfsOp;

use crate::execute::run::{Effect, EffectAnswer, EffectId, Step, VfsAsker};
use crate::prompt::Prompt;
use crate::{Error, Result, error};

use super::chain::ChainStep;
use super::effects::{Arrival, Asking};
use super::inbox::main_task;
use super::{Continuation, Phase, Scheduler};

impl Scheduler {
    /// Drains the ready queue and returns the step's outcome: the effects
    /// issued and the events reported while chains ran, or the run's
    /// result once it is over and every issued effect is answered. Every
    /// call first applies the messages `Run::deliver` queued since the last
    /// one. The first call checks that the run can start, then starts the
    /// root chain over the prompt's top-level sections. A run that cannot
    /// start ends with that failure,
    /// or as canceled when its cancel flag is already set, and reports no
    /// run events.
    pub(crate) fn step(&mut self) -> Step {
        if let Err(error) = self.apply_deliveries() {
            self.end(Err(error));
        }
        if matches!(self.phase, Phase::Fresh) {
            if let Err(error) = self.check_start() {
                let error = if self.ctx.cancel().is_canceled() {
                    Error::canceled()
                } else {
                    error
                };
                self.phase = Phase::Ending(Err(error));
            } else {
                self.phase = Phase::Running;
                // The run's boundaries are events like every other report:
                // pushed into the buffer under the root task, so the caller
                // sees them in order with the sections between them.
                self.ctx.emitter().report(
                    self.ctx.prompt().frontmatter().name(),
                    event_lifecycle::RUN_STARTED,
                );
                if let Err(error) = self.start_root_walk() {
                    self.end(Err(error));
                }
            }
        }
        if matches!(self.phase, Phase::Running) {
            self.drain();
        }
        // Every unfinished chain is ready, parked on an effect, blocked on
        // a child, waiting on a task or an inbox, or queued for admission.
        // The main chain's inbox is the one wait the caller can end,
        // through `Run::deliver`, so a main chain waiting there leaves the
        // run waiting for input, not stalled. Otherwise an empty ready
        // queue with no parked effect and no admissible queued chain means
        // nothing can move (nothing ready, nothing parked, no slot that
        // will ever free, and whatever is waiting can never be woken, a
        // task's inbox included, which only its owner fills) - the run
        // ends rather than hangs. With tasks waiting on their inboxes it
        // ends as stalled, naming them. With none, every wait bottoms out
        // in a ready or parked chain, so only a scheduler bug gets here,
        // and the run ends with an internal error. A running drain returns
        // only after `admit` left the ready queue empty, so no queued
        // chain is admissible here. Those conditions are the whole guard;
        // the admission queue needs no other, because a chain that can be
        // admitted is a queued chain the drain already offered.
        let waiting_for_input = self.chains.inbox_reader(&main_task()).is_some();
        if matches!(self.phase, Phase::Running)
            && self.ready.is_empty()
            && !self.effects.has_awaited()
            && !waiting_for_input
        {
            let waiting = self.chains.inbox_waiters();
            let error = if waiting.is_empty() {
                error::make_internal_error(
                    "the scheduler stalled with no ready chain, no in-flight request, \
                     and no queued chain that can be admitted",
                )
            } else {
                error::make_stalled_error(&waiting)
            };
            self.end(Err(error));
        }
        let (effects, withdrawn) = self.effects.take_step();
        let events = self.ctx.take_events();
        let answered = self.effects.all_answered();
        match std::mem::replace(&mut self.phase, Phase::Done) {
            Phase::Ending(result) if answered => {
                // Only here, with every issued effect answered, so an
                // orphan's store effect still runs in the live scope.
                self.end_scope();
                Step::Done {
                    result: finished(result),
                    events,
                    unread: self.inboxes.take_unread(),
                }
            }
            Phase::Done => Step::Done {
                result: Err(error::make_internal_error(
                    "a finished run cannot be stepped again",
                )),
                events,
                unread: self.inboxes.take_unread(),
            },
            phase @ (Phase::Fresh | Phase::Running | Phase::Ending(_)) => {
                self.phase = phase;
                Step::Pending {
                    effects,
                    events,
                    withdrawn,
                    waiting_for_input,
                }
            }
        }
    }

    /// Applies one effect's answer. An answer for an orphaned effect (its
    /// chain stopped waiting) is discarded; an answer for an id the run
    /// never issued, or a second answer for one effect, ends the run with
    /// an internal error, as does a fatal outcome of the answer itself (a
    /// claims-model conflict). A run that has returned `Done` ignores
    /// every answer.
    pub(crate) fn resume(&mut self, id: EffectId, answer: EffectAnswer) {
        if matches!(self.phase, Phase::Done) {
            return;
        }
        let parked = match self.effects.arrive(id) {
            Arrival::Awaited(parked) => parked,
            Arrival::Orphaned => return,
            Arrival::Unknown => {
                self.end(Err(error::make_internal_error(
                    "an answer arrived for an effect the run did not issue or already answered",
                )));
                return;
            }
        };
        // Every answer is applied here, on the caller's thread: the
        // round's events fire against the parked chain's own reporting
        // handles, a chat round's tool calls are checked against its
        // section's frozen sets, a timer's firing wakes its waiter, and a
        // fatal store conflict ends the run.
        if let Err(error) = self.apply_answer(parked, answer) {
            self.end(Err(error));
        }
    }

    /// Applies one file request of the open tool call `call`: issues `op`
    /// as a `Vfs` effect whose asker is the call, under the chain that
    /// awaits the call and with the call's own access, for the next step
    /// to return. No chain parks on the effect.
    ///
    /// A request for an effect whose chain stopped waiting is discarded,
    /// whatever kind the effect is. A request that names no outstanding
    /// tool call, because the run never issued the id, its answer already
    /// arrived, or a chain awaits it as an effect of another kind, ends
    /// the run with an internal error, as an answer for an unknown id
    /// does. A run whose result is decided keeps that result, and a run
    /// that has returned `Done` ignores every request.
    pub(crate) fn request_file(&mut self, call: EffectId, op: VfsOp) {
        if matches!(self.phase, Phase::Done) {
            return;
        }
        match self.effects.asking(call) {
            Asking::Awaited(chain, access) => {
                let effect = Effect::Vfs {
                    asker: VfsAsker::Tool { call },
                    access,
                    op,
                };
                self.with_chain(chain, |ops| {
                    ops.issue(effect, Continuation::ToolVfs);
                });
            }
            Asking::Orphaned => {}
            Asking::NotACall => self.end(Err(error::make_internal_error(
                "a file request named an effect that is no outstanding tool call of the run",
            ))),
        }
    }

    /// Checks that the run can start: the version gate of the run's prompt
    /// and then of each prompt it links, in the order of their names, then
    /// the caller's arguments, then what those prompts require of the
    /// params.
    ///
    /// # Errors
    /// Returns an `UnsupportedVersion` failure on the `runvil:` line, or a
    /// structural parse failure for a prompt with no `runvil:` key, either
    /// naming the prompt that fails the gate; an `ArgsInvalid` failure
    /// with no location when the arguments are not a JSON object or do not
    /// match the `args` declaration of the run's prompt; or
    /// `RequirementsUnmet` with the refusal notice when the params lack a
    /// declared Pack or a model a prompt's roles require, or names a Pack
    /// id the Engine reserves, placed in the first prompt that caused a
    /// gap, on the frontmatter key of its first gap.
    fn check_start(&self) -> Result<()> {
        let prompt = self.ctx.prompt();
        for prompt in std::iter::once(prompt).chain(prompt.linked()) {
            check_version(prompt)?;
        }
        // The arguments are the caller's to fix, so their refusal points
        // at no line of the prompt.
        if let Some(refusal) = self.ctx.args_refusal() {
            return Err(refusal.clone());
        }
        if let Some(refusal) = self.ctx.refusal() {
            return Err(refusal.clone());
        }
        Ok(())
    }

    /// Runs every ready chain to its next suspension point. Cancellation
    /// is polled before each chain step: the instruction hook covers
    /// running Lua, and a cancel that arrives while every chain is
    /// suspended is observed on the next `step`. When the queue empties,
    /// the queued tasks that now fit are admitted and drained in turn:
    /// admission is the one place a queued chain's Lua VM comes to be, and
    /// deferring it to the drain's edge lets a woken owner cancel its
    /// queued siblings before they start.
    fn drain(&mut self) {
        loop {
            if self.ctx.cancel().is_canceled() {
                self.end(Err(Error::canceled()));
                return;
            }
            let Some(id) = self.ready.pop_front() else {
                if let Err(error) = self.admit() {
                    self.end(Err(error));
                    return;
                }
                if self.ready.is_empty() {
                    return;
                }
                continue;
            };
            let step = match self.step_chain(id) {
                Ok(step) => step,
                Err(error) => {
                    // A flag set while the step ran makes the run canceled,
                    // as it does at the top of the round: the failure may
                    // have come from the hook that the flag aborts, and
                    // `finish` files the failing chain's tasks as failed
                    // where a cancel files them as run-terminated.
                    if self.ctx.cancel().is_canceled() {
                        self.end(Err(Error::canceled()));
                        return;
                    }
                    self.finish(id, Err(error))
                }
            };
            if let ChainStep::RunEnded(result) = step {
                self.end(result);
                return;
            }
        }
    }

    /// Decides the run: settles every live task exactly once (each
    /// reports `TaskAbandoned` - with `RunTerminated` for a task the run's
    /// end stranded directly, `OwnerAborted` for one nested under it and
    /// ended through `abort_subtree` - so a task stranded by a run cancel
    /// or a fatal answer keeps the one-terminal contract; a run that ended
    /// well has none left, its root chain having settled its own), tears
    /// every chain down (the suspended chains' frames
    /// drop unarmed - no `SECTION_FINISHED` - and every effect still out
    /// with the caller becomes an orphan the caller still answers, listed
    /// as withdrawn), reports the run's end boundary after every task
    /// terminal, and holds `result` until the orphans are answered. A
    /// second decision keeps the first: the result that ended the run is
    /// the record. A run that has not started ends like one that could not
    /// start: it holds `result` and reports nothing.
    fn end(&mut self, result: Result<String>) {
        match self.phase {
            Phase::Ending(_) | Phase::Done => return,
            Phase::Fresh => {
                self.phase = Phase::Ending(result);
                return;
            }
            Phase::Running => {}
        }
        self.settle_all_tasks(AbandonReason::RunTerminated);
        self.teardown();
        self.ctx.emitter().report(
            self.ctx.prompt().frontmatter().name(),
            if result.is_ok() {
                event_lifecycle::RUN_SUCCEEDED
            } else {
                event_lifecycle::RUN_FAILED
            },
        );
        self.phase = Phase::Ending(result);
    }

    /// Drops every chain's live state in the teardown order (the suspended
    /// coroutine, then the frame unarmed, then the access capability),
    /// orphans every awaited effect, and withdraws every outstanding
    /// effect. The task entries keep their terminal state for inspection;
    /// every entry is terminal by now, `end` having
    /// settled the live ones, so nothing here reports. Each chain joins
    /// the tasks it owns before its access drops, closing the run's
    /// happens-before record. The messages a woken reader never resumed
    /// with go back first in their inbox, unread.
    fn teardown(&mut self) {
        self.ready.clear();
        self.admission.clear();
        for (owner, chain) in self.chains.iter() {
            let Some(access) = chain.access.as_ref() else {
                continue;
            };
            self.join_owned_tasks(owner, access);
        }
        for chain in self.chains.iter_mut() {
            let unread = chain.take_unread_messages();
            self.inboxes.put_back(&chain.task, unread);
            chain.entered = None;
            chain.access = None;
            chain.clear_ended();
        }
        self.effects.orphan_all();
    }
}

/// The version gate: checks that `prompt` declares the one `runvil:`
/// version this build runs.
///
/// # Errors
/// Returns an `UnsupportedVersion` failure on the `runvil:` line for any
/// other version, or a structural parse failure for a prompt with no
/// `runvil:` key. Either names `prompt` and is placed in its file.
fn check_version(prompt: &Prompt) -> Result<()> {
    let frontmatter = prompt.frontmatter();
    let declined = match frontmatter.runvil() {
        Some(0) => return Ok(()),
        Some(other) => place(
            error::make_unsupported_version_error(other),
            prompt.file(),
            crate::prompt::detail::key_line(prompt, "runvil"),
        ),
        None => {
            let mut error = crate::prompt::detail::with_prompt_context(
                make_failure_error(
                    ErrorCode::StructureInvalid,
                    "not a runvil prompt: no runvil version",
                ),
                frontmatter.name(),
                prompt.file(),
            );
            error.prose = format!(
                "{}: {}. Add `runvil: 0` to the frontmatter.",
                prompt.file(),
                error.message,
            );
            return Err(error);
        }
    };
    Err(crate::prompt::detail::with_prompt_context(
        declined,
        frontmatter.name(),
        prompt.file(),
    ))
}

/// The result `Done` reports for a run that ended with `result`: `result`
/// as it is, except that an error with a caller code, one in the 8xx
/// family, becomes an `Internal` error with the same message, location,
/// and facts, and with the `Internal` prose. A caller code names a failure
/// of the caller's own machinery, never of the run, yet a run can end with
/// one: a raised error table's `code` field names any valid tag, and a
/// model error from the caller keeps its code.
fn finished(result: Result<String>) -> Result<String> {
    result.map_err(|error| {
        if error.code.number() / 100 != 8 {
            return error;
        }
        Error {
            code: ErrorCode::Internal,
            prose: ErrorCode::Internal.prose().to_owned(),
            ..error
        }
    })
}
