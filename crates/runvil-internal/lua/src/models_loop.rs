//! The rules of `models.loop` and `models.compact`, run in Rust behind the
//! loop shim.
//!
//! `models.loop` is a one-line entry over a
//! Lua trampoline in `__impl_coro.lua` over `loop_begin`, which this
//! module builds, and the step closure each call returns, which owns that
//! call's machine. `models.loop` takes an optional leading model handle,
//! which runs every round on that handle's frozen binding, and an optional
//! compactor. `models.compact` is a second entry over the same
//! trampoline and `compact_begin`, whose step settles one compactor call
//! the way an overflowed round's is settled. A Rust function called from
//! Lua cannot yield, and cannot call a Lua function that may yield, so
//! each step returns to the trampoline with one action, named by its tag:
//! `"yield"` a request and
//! pass every resume value back; call a `"handler"` between
//! `enter_adhoc_handler()` and `leave_adhoc_handler()`, or the
//! `"compactor"`, under the raw `pcall` and pass `ok` and the first
//! result back; `"raise"` a value with `error(value, 0)`; or `"return"`
//! nil. This adapter reads the values the trampoline passes into the
//! machine's typed input, steps the machine, and turns its next step into
//! that action.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use mlua::{
    AnyUserData, Function, Lua, MetaMethod, MultiValue, Table, UserData, UserDataMethods, Value,
};
use runvil_model_client::client::Role;
use runvil_model_client::model::{make_completion_error, make_empty_reply_error};
use runvil_types::error::{ErrorCode, ErrorFact};
use runvil_types::metrics::ToolCallEvent;

use crate::compactors::{OverflowReason, estimate_tokens};
use crate::error::{
    self, Error, Result, authored, make_context_exhausted_error, make_lua_runtime_error,
    make_tool_loop_exhausted_error,
};
use crate::error_value::{error_table, lua_error_table, normalized};
use crate::hardening::CancelHook;
use crate::messages::{MessageList, Snapshot};
use crate::protocol::{ChatOutcome, ChatResult, MessageContent, MessageRecord, ToolCallRecord};

/// The invariant an input the machine's phase does not await breaks.
const UNEXPECTED_INPUT: &str = "the models.loop step received an input its phase does not await";

/// The line a message appended on the main chain starts with.
const MAIN_ARRIVAL: &str = "This message arrived while you were working:";

/// The line a message appended on a task starts with: its owner sent it.
const TASK_ARRIVAL: &str = "The task that started you sent this message while you were working:";

/// To-be-closed guard returned by `loop_begin` and `compact_begin` ahead of
/// the step closure. Clears `loop_running` and `list.compacting` when `drive`
/// exits via return, Lua error, or C-boundary yield error (such as inside
/// `string.gsub`), and also on Rust `Drop`.
struct LoopGuard {
    running: Option<Arc<AtomicBool>>,
    list: MessageList,
    active: AtomicBool,
}

impl LoopGuard {
    fn clear(&self) {
        if self.active.swap(false, Ordering::Relaxed) {
            if let Some(running) = &self.running {
                running.store(false, Ordering::Relaxed);
            }
            self.list.set_compacting(false);
        }
    }
}

impl Drop for LoopGuard {
    fn drop(&mut self) {
        self.clear();
    }
}

impl UserData for LoopGuard {
    fn add_methods<M: UserDataMethods<Self>>(methods: &mut M) {
        methods.add_meta_method(MetaMethod::Close, |_, this, _: MultiValue| {
            this.clear();
            Ok(())
        });
    }
}

/// `models.loop`'s refusal past its two argument shapes.
const LOOP_ARITY: &str = "models.loop takes (compactor?) or (model, compactor?)";

/// `models.loop` called while a loop or a compactor runs in the same
/// section.
const LOOP_RUNNING: &str = "a loop or a compactor is already running in this section; \
                            ask a side question with models.infer(prompt)";

/// `models.compact`'s refusal past two arguments.
const COMPACT_ARITY: &str = "models.compact takes (compactor, reason)";

/// `models.compact` called while a loop or a compactor runs in the same
/// section.
const COMPACT_RUNNING: &str =
    "models.compact cannot start while a loop or a compactor is running in this section";

/// Builds `loop_begin`, the shim chunk's argument before `compact_begin`.
pub(crate) fn loop_begin(
    lua: &Lua,
    max_tool_iterations: usize,
    compactors: Table,
    loop_running: &Arc<AtomicBool>,
    hook: &CancelHook,
) -> Result<Function> {
    let running = Arc::clone(loop_running);
    let hook = hook.clone();
    lua.create_function(move |lua, args: MultiValue| {
        begin(lua, args, max_tool_iterations, &compactors, &running, &hook)
    })
    .map_err(error::make_lua_error)
}

/// `loop_begin`'s body.
fn begin(
    lua: &Lua,
    mut args: MultiValue,
    max_rounds: usize,
    compactors: &Table,
    running: &Arc<AtomicBool>,
    hook: &CancelHook,
) -> mlua::Result<MultiValue> {
    let handle = if args.front().is_some_and(crate::models::is_handle) {
        args.pop_front()
    } else {
        None
    };
    if args.len() > 1 {
        return refuse(lua, LOOP_ARITY);
    }
    let compactor = args.pop_front().unwrap_or(Value::Nil);
    let compactor = match compactor {
        Value::Nil => compactors.get::<Value>("fail")?,
        function @ Value::Function(_) => function,
        other => {
            let message = format!(
                "compactor must be a function, got {}",
                engine_type_name(&other)
            );
            return refuse(lua, &message);
        }
    };
    let messages = crate::globals::messages(lua).map_err(mlua::Error::external)?;
    let list = MessageList::clone(&*messages.borrow::<MessageList>()?);
    if running.load(Ordering::Relaxed) || list.compacting() {
        return refuse(lua, LOOP_RUNNING);
    }
    let on_task = lua
        .globals()
        .raw_get::<Value>("sys")
        .ok()
        .and_then(|v| match v {
            Value::Table(sys) => sys.get::<String>("taskid").ok(),
            _ => None,
        })
        .is_some_and(|task| task != "0");
    let messages = Value::UserData(messages);
    let (mut machine, first) = Machine::begin(
        max_rounds,
        list,
        messages,
        handle,
        compactor,
        on_task,
        hook.clone(),
        Arc::clone(running),
    );
    let started = !matches!(machine.phase, Phase::Done);
    let guard = if started {
        let guard = lua.create_userdata(LoopGuard {
            running: Some(Arc::clone(&machine.running)),
            list: machine.list.clone(),
            active: AtomicBool::new(true),
        })?;
        Value::UserData(guard)
    } else {
        Value::Nil
    };
    let step = lua.create_function_mut(move |lua, values: MultiValue| {
        let then = machine.step_values(lua, values);
        if matches!(machine.phase, Phase::Done) {
            machine.running.store(false, Ordering::Relaxed);
        }
        let action = then.and_then(|then| act(lua, then));
        if action.is_err() {
            machine.running.store(false, Ordering::Relaxed);
            machine.list.set_compacting(false);
        }
        action
    })?;
    let mut action = act(lua, first)?;
    action.push_front(Value::Function(step));
    action.push_front(guard);
    if started {
        running.store(true, Ordering::Relaxed);
    }
    Ok(action)
}

/// Builds `compact_begin`, the shim chunk's argument after `loop_begin`.
pub(crate) fn compact_begin(
    lua: &Lua,
    loop_running: &Arc<AtomicBool>,
    hook: &CancelHook,
) -> Result<Function> {
    let running = Arc::clone(loop_running);
    let hook = hook.clone();
    lua.create_function(move |lua, args: MultiValue| compact(lua, args, &running, &hook))
        .map_err(error::make_lua_error)
}

/// `compact_begin`'s body.
fn compact(
    lua: &Lua,
    mut args: MultiValue,
    running: &AtomicBool,
    hook: &CancelHook,
) -> mlua::Result<MultiValue> {
    if args.len() > 2 {
        return refuse(lua, COMPACT_ARITY);
    }
    let compactor = args.pop_front().unwrap_or(Value::Nil);
    let reason = args.pop_front().unwrap_or(Value::Nil);
    for (name, value, wanted) in [
        ("compactor", &compactor, "function"),
        ("reason", &reason, "string"),
    ] {
        if value.type_name() != wanted {
            let message = format!("{name} must be a {wanted}, got {}", engine_type_name(value));
            return refuse(lua, &message);
        }
    }
    let messages = crate::globals::messages(lua).map_err(mlua::Error::external)?;
    let list = MessageList::clone(&*messages.borrow::<MessageList>()?);
    if running.load(Ordering::Relaxed) || list.compacting() {
        return refuse(lua, COMPACT_RUNNING);
    }
    let mut snapshot = Some(list.snapshot());
    let hook = hook.clone();
    let compacted = list.clone();
    let step = lua.create_function_mut(move |lua, (ok, value): (Value, Value)| {
        let Some(snapshot) = snapshot.take() else {
            return Err(malformed(
                "the models.compact step ran after its compaction ended",
            ));
        };
        let outcome = if truthy(&ok) { Ok(value) } else { Err(value) };
        let then = settle(&compacted, snapshot, outcome, hook.is_canceled(), None)
            .map_or_else(|refusal| refusal, |_| Then::Return);
        act(lua, then)
    })?;
    let guard = lua.create_userdata(LoopGuard {
        running: None,
        list: list.clone(),
        active: AtomicBool::new(true),
    })?;
    let tag = Value::String(lua.create_string("compactor")?);
    let action = MultiValue::from_vec(vec![
        Value::UserData(guard),
        Value::Function(step),
        tag,
        compactor,
        reason,
    ]);
    list.set_compacting(true);
    Ok(action)
}

/// The answer of `loop_begin` or `compact_begin` to a refused call.
fn refuse(lua: &Lua, message: &str) -> mlua::Result<MultiValue> {
    let mut action = act(lua, Then::RaiseNew(make_lua_runtime_error(message)))?;
    action.push_front(Value::Nil);
    action.push_front(Value::Nil);
    Ok(action)
}

/// One `(ok, value)` envelope as the machine reads it.
fn answer<T>(
    lua: &Lua,
    ok: bool,
    value: Value,
    read: impl FnOnce(Value) -> mlua::Result<T>,
) -> mlua::Result<std::result::Result<T, Value>> {
    if ok {
        read(value).map(Ok)
    } else {
        envelope_failure(lua, value).map(Err)
    }
}

/// Turns the machine's next step into the trampoline's tag and values:
/// each request table in the shape its [`Then`] variant documents, a
/// call's arguments converted with `to_value`, the overflow reason as its
/// `tag()`, a normalized failure through `error_value::normalized`, and a
/// new failure as its error table, with author prose when the prompt's Lua
/// caused it.
fn act(lua: &Lua, then: Then<Value>) -> mlua::Result<MultiValue> {
    let (tag, values) = match then {
        Then::Chat { messages, handle } => {
            let handle = handle.unwrap_or(Value::Nil);
            let fields = [("messages", messages), ("handle", handle)];
            ("yield", vec![request(lua, "chat", fields)?])
        }
        Then::ToolCalls { calls, turn } => {
            let entries = lua.create_table_with_capacity(calls.len(), 0)?;
            for (position, call) in calls.into_iter().enumerate() {
                let entry = lua.create_table()?;
                for (name, value) in call_fields(lua, call)? {
                    entry.raw_set(name, value)?;
                }
                entries.raw_set(position + 1, entry)?;
            }
            let fields = [
                ("calls", Value::Table(entries)),
                ("turn", Value::Integer(i64::from(turn))),
            ];
            ("yield", vec![request(lua, "tool_calls", fields)?])
        }
        Then::ToolCall { call, turn } => {
            let [alias, args, call_id] = call_fields(lua, *call)?;
            let fields = [
                alias,
                args,
                call_id,
                ("turn", Value::Integer(i64::from(turn))),
            ];
            ("yield", vec![request(lua, "tool_call", fields)?])
        }
        Then::Compact { compactor, reason } => {
            let reason = Value::String(lua.create_string(reason.tag())?);
            ("compactor", vec![compactor, reason])
        }
        Then::Handle { handler, args } => ("handler", vec![handler, args]),
        Then::Report(returned) => {
            let ok = Value::Boolean(returned.is_some());
            let fields = [("ok", ok), ("value", returned.unwrap_or(Value::Nil))];
            ("yield", vec![request(lua, "adhoc_tool_done", fields)?])
        }
        Then::Arrivals => ("yield", vec![request(lua, "arrivals", [])?]),
        Then::Return => ("return", Vec::new()),
        Then::Raise(value) => ("raise", vec![value]),
        Then::RaiseNormalized(failure) => ("raise", vec![normalized(lua, failure)?]),
        Then::RaiseNew(failure) => {
            let table = error_table(lua, &authored(lua, failure))?;
            ("raise", vec![Value::Table(table)])
        }
    };
    let mut action = MultiValue::from_vec(values);
    action.push_front(Value::String(lua.create_string(tag)?));
    Ok(action)
}

/// Opaque wrapper carrying a model tool call's raw JSON arguments across the
/// Lua trampoline without round-tripping through Lua values (preserving `u64`
/// values above `i64::MAX` and non-object JSON arguments for Rust tool
/// validation).
pub(crate) struct ModelToolArgs(pub(crate) serde_json::Value);

impl UserData for ModelToolArgs {}

/// A requested call's `alias`, `args`, and `call_id` fields, as both the
/// `tool_calls` entries and the `tool_call` request carry them. Takes `call`
/// by value so `call.arguments` moves into [`ModelToolArgs`] without cloning.
fn call_fields(lua: &Lua, call: ToolCallEvent) -> mlua::Result<[(&'static str, Value); 3]> {
    Ok([
        ("alias", Value::String(lua.create_string(&call.name)?)),
        (
            "args",
            Value::UserData(lua.create_userdata(ModelToolArgs(call.arguments))?),
        ),
        ("call_id", Value::String(lua.create_string(&call.id)?)),
    ])
}

/// A request table: `op` and the given fields, each nil field left unset.
fn request<const N: usize>(lua: &Lua, op: &str, fields: [(&str, Value); N]) -> mlua::Result<Value> {
    let table = lua.create_table()?;
    table.raw_set("op", op)?;
    for (name, value) in fields {
        table.raw_set(name, value)?;
    }
    Ok(Value::Table(table))
}

/// The value the loop raises for an envelope's failure: an error table
/// unchanged; anything else a new `lua`-kind table whose message is what
/// the `tostring` global returns for it. The Engine renders every failure
/// as an error table, so only a hand-built envelope reaches the second
/// branch.
fn envelope_failure(lua: &Lua, value: Value) -> mlua::Result<Value> {
    if let Value::Table(_) = value {
        return Ok(value);
    }
    let tostring: Function = lua.globals().get("tostring")?;
    let message: mlua::LuaString = tostring.call(value)?;
    let table = lua_error_table(lua, &message.to_string_lossy())?;
    Ok(Value::Table(table))
}

/// A Lua string's text; any other value is a malformed answer.
fn text(value: Value) -> mlua::Result<String> {
    match value {
        Value::String(text) => Ok(text.to_str()?.to_owned()),
        _ => Err(malformed("a loop answer's text is not a string")),
    }
}

/// A sequence of Lua strings' texts; any other value is a malformed
/// answer.
fn texts(value: Value) -> mlua::Result<Vec<String>> {
    let Value::Table(sequence) = value else {
        return Err(malformed("a batch answer is not a sequence"));
    };
    (1..=sequence.raw_len())
        .map(|index| text(sequence.raw_get(index)?))
        .collect()
}

/// Lua's truth test: everything but nil and false.
fn truthy(value: &Value) -> bool {
    !matches!(value, Value::Nil | Value::Boolean(false))
}

/// The adapter failure for a value the shim chunk or the renderer never
/// produces: a crate bug, raised as an mlua callback error.
#[track_caller]
fn malformed(what: &'static str) -> mlua::Error {
    mlua::Error::external(error::make_internal_error(what))
}

/// Lua's `type()` name for `value`, with an integer named `integer`.
fn engine_type_name(value: &Value) -> &'static str {
    match value {
        Value::LightUserData(_) | Value::Error(_) => "userdata",
        other => other.type_name(),
    }
}

/// One loop call: its rules' state and the values it passes along.
#[derive(Debug)]
pub(super) struct Machine<V> {
    max_rounds: usize,
    rounds: usize,
    answered: usize,
    list: MessageList,
    messages: V,
    handle: Option<V>,
    compactor: V,
    turn: u32,
    calls: Vec<ToolCallEvent>,
    results: Vec<String>,
    arrival: &'static str,
    hook: CancelHook,
    running: Arc<AtomicBool>,
    phase: Phase<V>,
}

/// What the machine waits on, which names the values the adapter reads
/// next.
#[derive(Debug)]
pub(super) enum Phase<V> {
    Chatting(Option<Snapshot>),
    Compacting(OverflowReason, Snapshot),
    Batching,
    Calling,
    Handling,
    Reporting(Option<V>),
    Checking,
    Done,
}

/// What runs next, after the records the step pushed.
#[derive(Debug)]
pub(super) enum Then<V> {
    Chat {
        messages: V,
        handle: Option<V>,
    },
    ToolCalls {
        calls: Vec<ToolCallEvent>,
        turn: u32,
    },
    ToolCall {
        call: Box<ToolCallEvent>,
        turn: u32,
    },
    Compact {
        compactor: V,
        reason: OverflowReason,
    },
    Handle {
        handler: V,
        args: V,
    },
    Report(Option<V>),
    Arrivals,
    Return,
    Raise(V),
    RaiseNormalized(V),
    RaiseNew(Error),
}

impl Machine<Value> {
    /// Reads the trampoline's resume values directly for the current phase
    /// and advances the machine.
    fn step_values(&mut self, lua: &Lua, values: MultiValue) -> mlua::Result<Then<Value>> {
        let mut values = values.into_iter();
        let mut next = || values.next().unwrap_or(Value::Nil);
        let ok = truthy(&next());
        let value = next();
        match std::mem::replace(&mut self.phase, Phase::Done) {
            Phase::Chatting(compacted) if ok && matches!(value, Value::Table(_)) => {
                Ok(self.on_chat_arrived(compacted, texts(value)?))
            }
            Phase::Chatting(compacted) => {
                let round = answer(lua, ok, value, |round| {
                    lua.unpack::<AnyUserData>(round)?
                        .take::<ChatResult>()
                        .map(Box::new)
                })?;
                Ok(match round {
                    Ok(round) => self.judge(*round, compacted),
                    Err(failure) => Then::Raise(failure),
                })
            }
            Phase::Checking if ok => Ok(self.on_checked(texts(value)?)),
            Phase::Checking => Err(malformed("the loop's inbox read failed")),
            Phase::Compacting(reason, snapshot) => {
                let outcome = if ok { Ok(value) } else { Err(value) };
                Ok(self.on_compacted(reason, snapshot, outcome, self.hook.is_canceled()))
            }
            Phase::Batching => Ok(match answer(lua, ok, value, texts)? {
                Ok(texts) => self.take_batch(texts),
                Err(failure) => Then::Raise(failure),
            }),
            Phase::Calling => {
                let handler = next();
                if ok && !handler.is_nil() {
                    self.phase = Phase::Handling;
                    return Ok(Then::Handle {
                        handler,
                        args: next(),
                    });
                }
                Ok(match answer(lua, ok, value, text)? {
                    Ok(text) => {
                        self.results.push(text);
                        self.next_call()
                    }
                    Err(failure) => Then::Raise(failure),
                })
            }
            Phase::Handling => {
                let outcome = if ok { Ok(value) } else { Err(value) };
                Ok(self.on_handled(outcome, self.hook.is_canceled()))
            }
            Phase::Reporting(failed) => Ok(self.on_reported(failed, answer(lua, ok, value, text)?)),
            Phase::Done => Err(malformed("the models.loop step ran after its loop ended")),
        }
    }
}

impl<V: Clone> Machine<V> {
    /// A loop over `list`, capped at `max_rounds` rounds, and its first
    /// step.
    #[expect(clippy::too_many_arguments, reason = "constructs the state machine")]
    pub(super) fn begin(
        max_rounds: usize,
        list: MessageList,
        messages: V,
        handle: Option<V>,
        compactor: V,
        on_task: bool,
        hook: CancelHook,
        running: Arc<AtomicBool>,
    ) -> (Self, Then<V>) {
        let mut machine = Machine {
            max_rounds,
            rounds: 0,
            answered: 0,
            list,
            messages,
            handle,
            compactor,
            turn: 0,
            calls: Vec::new(),
            results: Vec::new(),
            arrival: if on_task { TASK_ARRIVAL } else { MAIN_ARRIVAL },
            hook,
            running,
            phase: Phase::Done,
        };
        let first = machine.next_round();
        (machine, first)
    }

    fn on_chat_arrived(&mut self, mut compacted: Option<Snapshot>, texts: Vec<String>) -> Then<V> {
        let records: Vec<Arc<MessageRecord>> =
            self.arrivals(texts).into_iter().map(Arc::new).collect();
        if let Some(snapshot) = compacted.as_mut() {
            snapshot.extend_shared(records.iter().cloned());
        }
        self.push_shared(records, |machine| machine.chat(compacted))
    }

    fn on_checked(&mut self, texts: Vec<String>) -> Then<V> {
        if texts.is_empty() {
            Then::Return
        } else {
            let records = self.arrivals(texts);
            self.push(records, Self::next_round)
        }
    }

    fn on_compacted(
        &mut self,
        reason: OverflowReason,
        snapshot: Snapshot,
        outcome: std::result::Result<V, V>,
        canceled: bool,
    ) -> Then<V> {
        match settle(&self.list, snapshot, outcome, canceled, Some(reason)) {
            Ok(snapshot) => self.chat(Some(snapshot)),
            Err(refusal) => refusal,
        }
    }

    fn on_handled(&mut self, outcome: std::result::Result<V, V>, canceled: bool) -> Then<V> {
        match outcome {
            Err(failure) if canceled => Then::Raise(failure),
            Ok(value) => {
                self.phase = Phase::Reporting(None);
                Then::Report(Some(value))
            }
            Err(failure) => {
                self.phase = Phase::Reporting(Some(failure));
                Then::Report(None)
            }
        }
    }

    fn on_reported(
        &mut self,
        failed: Option<V>,
        reported: std::result::Result<String, V>,
    ) -> Then<V> {
        match (failed, reported) {
            (Some(failure), _) | (None, Err(failure)) => Then::Raise(failure),
            (None, Ok(text)) => {
                self.results.push(text);
                self.next_call()
            }
        }
    }

    /// Starts the next round with its `chat`, or raises
    /// `make_tool_loop_exhausted_error` once the cap's rounds have all started.
    fn next_round(&mut self) -> Then<V> {
        if self.rounds >= self.max_rounds {
            return Then::RaiseNew(make_tool_loop_exhausted_error());
        }
        self.rounds += 1;
        self.chat(None)
    }

    /// Sends the list in a `chat` without counting a round.
    fn chat(&mut self, compacted: Option<Snapshot>) -> Then<V> {
        self.phase = Phase::Chatting(compacted);
        Then::Chat {
            messages: self.messages.clone(),
            handle: self.handle.clone(),
        }
    }

    /// Judges a round's answer.
    fn judge(&mut self, round: ChatResult, compacted: Option<Snapshot>) -> Then<V> {
        let detail = match round.outcome {
            ChatOutcome::Overflow(reason) => return self.overflow(reason, compacted),
            ChatOutcome::ToolCalls(calls) => {
                self.turn = round.turn;
                self.calls = calls;
                self.results.clear();
                return self.next_call();
            }
            ChatOutcome::Reply(reply) if !reply.trim().is_empty() => {
                let record = text_record(Role::Assistant, reply);
                return self.push(vec![record], Self::check);
            }
            ChatOutcome::Reply(_) => None,
            ChatOutcome::Empty(detail) => detail,
        };
        if round.finish_reason.as_deref() == Some("stop") && self.answered > 0 {
            let record = text_record(Role::Assistant, String::new());
            return self.push(vec![record], Self::check);
        }
        let mut empty = match detail {
            Some(detail) => make_completion_error(ErrorCode::EmptyReply, detail),
            None => make_empty_reply_error(false),
        };
        if let Some(reason) = round.finish_reason {
            empty.facts.insert(ErrorFact::FinishReason, reason.into());
        }
        Then::RaiseNew(empty)
    }

    /// Reads the chain's inbox once more after the final reply.
    fn check(&mut self) -> Then<V> {
        if self.rounds >= self.max_rounds {
            return Then::Return;
        }
        self.phase = Phase::Checking;
        Then::Arrivals
    }

    /// The user records for messages `texts` took from the chain's inbox.
    fn arrivals(&self, texts: Vec<String>) -> Vec<MessageRecord> {
        texts
            .into_iter()
            .map(|text| text_record(Role::User, format!("{}\n\n{text}", self.arrival)))
            .collect()
    }

    /// Starts the round's compaction.
    fn overflow(&mut self, reason: OverflowReason, compacted: Option<Snapshot>) -> Then<V> {
        if let Some(snapshot) = compacted {
            self.list.restore(snapshot);
            return Then::RaiseNew(make_context_exhausted_error(reason.tag()));
        }
        let snapshot = self.list.snapshot();
        self.list.set_compacting(true);
        self.phase = Phase::Compacting(reason, snapshot);
        Then::Compact {
            compactor: self.compactor.clone(),
            reason,
        }
    }

    /// Takes a batch answer's texts, one per call the scheduler issued.
    fn take_batch(&mut self, texts: Vec<String>) -> Then<V> {
        let unanswered = self.calls.len() - self.results.len();
        if texts.len() > unanswered {
            return Then::RaiseNew(error::make_internal_error(UNEXPECTED_INPUT));
        }
        let short = texts.len() < unanswered;
        self.results.extend(texts);
        match self.calls.get(self.results.len()) {
            Some(call) if short => {
                self.phase = Phase::Calling;
                Then::ToolCall {
                    call: Box::new(call.clone()),
                    turn: self.turn,
                }
            }
            _ => self.next_call(),
        }
    }

    /// The batch's unanswered calls as one `tool_calls`, or the batch's
    /// records and the next round once every call has its result.
    fn next_call(&mut self) -> Then<V> {
        let unanswered = self.calls.get(self.results.len()..).unwrap_or_default();
        if !unanswered.is_empty() {
            self.phase = Phase::Batching;
            return Then::ToolCalls {
                calls: unanswered.to_vec(),
                turn: self.turn,
            };
        }
        let calls = std::mem::take(&mut self.calls);
        let results = std::mem::take(&mut self.results);
        self.answered += calls.len();
        let stored_ids = self
            .list
            .unique_tool_call_ids(calls.iter().map(|call| call.id.as_str()));
        let mut tool_calls = Vec::with_capacity(calls.len());
        let mut tool_records = Vec::with_capacity(calls.len());
        for ((call, tool_call_id), result) in calls.into_iter().zip(stored_ids).zip(results) {
            tool_calls.push(ToolCallRecord {
                id: tool_call_id.clone(),
                name: call.name,
                arguments: call.arguments,
            });
            tool_records.push(Arc::new(MessageRecord {
                role: Role::Tool,
                content: MessageContent::Text(result),
                tool_calls: Vec::new(),
                tool_call_id: Some(tool_call_id),
                meta: None,
            }));
        }
        let mut records = Vec::with_capacity(1 + tool_records.len());
        records.push(Arc::new(MessageRecord {
            role: Role::Assistant,
            content: MessageContent::Text(String::new()),
            tool_calls,
            tool_call_id: None,
            meta: None,
        }));
        records.extend(tool_records);
        self.push_shared(records, Self::next_round)
    }

    /// Pushes `records` onto the list in order, then runs `next`.
    fn push(
        &mut self,
        records: Vec<MessageRecord>,
        next: impl FnOnce(&mut Self) -> Then<V>,
    ) -> Then<V> {
        self.push_shared(records.into_iter().map(Arc::new).collect(), next)
    }

    /// Pushes already-shared `records` onto the list without cloning each
    /// [`MessageRecord`], then runs `next`.
    fn push_shared(
        &mut self,
        records: Vec<Arc<MessageRecord>>,
        next: impl FnOnce(&mut Self) -> Then<V>,
    ) -> Then<V> {
        for record in records {
            if let Err(refused) = self.list.push_shared(record) {
                self.phase = Phase::Done;
                return Then::RaiseNew(error::make_internal_error(refused.message));
            }
        }
        next(self)
    }
}

/// Settles a compactor's raw `pcall` outcome over `list`.
fn settle<V>(
    list: &MessageList,
    snapshot: Snapshot,
    outcome: std::result::Result<V, V>,
    canceled: bool,
    overflow: Option<OverflowReason>,
) -> std::result::Result<Snapshot, Then<V>> {
    list.set_compacting(false);
    let refusal = match outcome {
        Err(failure) if canceled => Then::Raise(failure),
        Err(failure) => Then::RaiseNormalized(failure),
        Ok(_) => match check(list, &snapshot, overflow) {
            Ok(()) => return Ok(snapshot),
            Err(refused) => Then::RaiseNew(refused),
        },
    };
    list.restore(snapshot);
    Err(refusal)
}

/// Checks a compacted `list` against the rules [`settle`] names.
fn check(
    list: &MessageList,
    snapshot: &Snapshot,
    overflow: Option<OverflowReason>,
) -> std::result::Result<(), Error> {
    let projected = list.project()?;
    let Some(reason) = overflow else {
        return Ok(());
    };
    let before = snapshot
        .project()
        .map_or(u64::MAX, |sent| estimate_tokens(&sent));
    if estimate_tokens(&projected) < before {
        Ok(())
    } else {
        Err(make_context_exhausted_error(reason.tag()))
    }
}

/// A record of `role` holding the plain text `content` and no `meta`.
fn text_record(role: Role, content: String) -> MessageRecord {
    MessageRecord {
        role,
        content: MessageContent::Text(content),
        tool_calls: Vec::new(),
        tool_call_id: None,
        meta: None,
    }
}

#[cfg(test)]
#[path = "models_loop-tests.rs"]
mod tests;
