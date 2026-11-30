//! The recorder seam: where the Harness writes a run's history, and the
//! values it writes.
//!
//! The Harness hands a [`RunRecorder`] each run's start, then every
//! effect, answer, and event in effect-loop order, then its end. The
//! Host supplies the recorder, so the Harness holds no database and no
//! storage path. [`MemoryRecorder`] keeps runs in memory for tests and
//! simple Hosts.
//!
//! An effect and an answer each reach the recorder as a [`Record`],
//! through [`RunRecorder::append`]. An event reaches it through
//! [`RunRecorder::append_event`], as its record and as the event itself,
//! so a Host that shows a run's progress reads the value and parses
//! nothing. The default of that method stores the record through
//! `append`.
//!
//! The Harness awaits each call before it goes on, so a step's events
//! reach the recorder before the step's effects start. Calls within one
//! run never overlap. Calls from different runs may, so an implementation
//! serializes its own state. A recorder that fails stops its run: the
//! Harness never skips a record. A Host that prefers to keep running logs
//! the failure inside its recorder and returns `Ok`.
//!
//! A run ends with its result: the final text, or the error that ended
//! it, where a cancel is the error whose code is `canceled`. A run the
//! Engine runs ends with the result its last step returned. A run that
//! ends before the Engine runs it ends with an error of its own: the
//! cancel, when a cancel comes before or during the model lookup, or the
//! lookup's failure. A run the effect loop loses track of ends with an
//! `Internal` error.

use std::fmt;

use runvil_engine::event::Event;
use runvil_engine::{BoxFuture, Error, ErrorCode, ErrorFact};
use runvil_engine::{RunSeed, Timestamp};

pub use crate::recorder_memory::MemoryRecorder;

/// Builds the `RecorderFailed` error a recorder returns when it fails to
/// store a write, from the error or the message that made it fail.
///
/// The Harness stops the run that received it. Its message is `the run
/// recorder failed: ` followed by the cause chain, and its prose is the
/// code's default.
#[must_use]
pub fn make_recorder_error(cause: impl Into<Box<dyn std::error::Error + Send + Sync>>) -> Error {
    let cause = cause.into();
    let code = ErrorCode::RecorderFailed;
    Error::new(code, "the run recorder failed", code.prose()).with_cause(&*cause)
}

/// Whether `error` is a recorder's refusal, which ends no run, rather than
/// the result a run ended with: its code is `RecorderFailed`.
///
/// It tells the two apart in what the effect loop returns. The loop
/// passes every recorder error through [`refused`], and no result of its
/// own has that code: the Engine turns a caller code into `Internal`, and
/// the one failure the loop makes itself is an `Internal` failure.
pub(crate) fn is_refusal(error: &Error) -> bool {
    error.code == ErrorCode::RecorderFailed
}

/// A recorder's refusal of a write for run `run`: `RecorderFailed` with
/// the run's `Run` fact, the refusal built with [`make_recorder_error`] when
/// the recorder returned another code.
pub(crate) fn refused(run: RunId, mut error: Error) -> Error {
    let mut error = if is_refusal(&error) {
        error
    } else {
        let facts = std::mem::take(&mut error.facts);
        let mut wrapped = make_recorder_error(error);
        wrapped.facts = facts;
        wrapped
    };
    error.facts.insert(ErrorFact::Run, run.get().into());
    error
}

/// The storage that the Harness writes each run's history to.
///
/// For each run, the Harness calls [`begin_run`](Self::begin_run) once,
/// then [`append`](Self::append) for the record of every effect and
/// answer and [`append_event`](Self::append_event) for every event, then
/// [`end_run`](Self::end_run) once. The recorder issues each run's
/// [`RunId`]. If a write returns an error, the Harness stops the run it
/// belongs to and hands the error on as a `RecorderFailed` refusal,
/// whatever code the recorder gave it.
///
/// Each method returns a [`BoxFuture`] that can be sent between threads
/// and borrows the recorder.
pub trait RunRecorder: Send + Sync {
    /// Opens a run's history and returns its id.
    ///
    /// # Errors
    ///
    /// Returns the recorder's own failure, built with [`make_recorder_error`].
    fn begin_run(&self, meta: RunMeta) -> BoxFuture<'_, Result<RunId, Error>>;

    /// Adds one record to an open run: the record of an effect or of an
    /// answer, and the record of an event when
    /// [`append_event`](Self::append_event) keeps its default.
    ///
    /// # Errors
    ///
    /// Returns the recorder's own failure, built with [`make_recorder_error`].
    fn append(&self, run: RunId, record: Record) -> BoxFuture<'_, Result<(), Error>>;

    /// Adds the record of one event to an open run, with the event
    /// itself.
    ///
    /// The Harness calls it in place of [`append`](Self::append) for an
    /// event. `record` is the record that `append` would take: its kind
    /// is [`RecordKind::Event`], and its payload is `event`, serialized.
    /// The default stores the record through `append`, so a recorder that
    /// only stores a run leaves this method as it is.
    ///
    /// A recorder that shows a run's progress, or that stores a part of
    /// an event in a place of its own, overrides it and reads `event`.
    /// It has the record and the event in one call, so it decides in
    /// which order it stores and shows, and an error from it stops the
    /// run as an error from `append` does. A recorder that wraps another
    /// recorder passes the call on to the `append_event` of that
    /// recorder, so that recorder is handed the event too.
    ///
    /// # Errors
    ///
    /// Returns the recorder's own failure, built with [`make_recorder_error`].
    fn append_event<'a>(
        &'a self,
        run: RunId,
        record: Record,
        _event: &'a Event,
    ) -> BoxFuture<'a, Result<(), Error>> {
        self.append(run, record)
    }

    /// Closes a run with its result: the run's final text, or the error
    /// that ended it, where a cancel is the error whose code is
    /// `canceled`. The Harness calls it once for each run it began.
    ///
    /// # Errors
    ///
    /// Returns the recorder's own failure, built with [`make_recorder_error`].
    fn end_run(
        &self,
        run: RunId,
        result: Result<String, Error>,
    ) -> BoxFuture<'_, Result<(), Error>>;
}

/// The id a recorder assigns to a run.
///
/// [`RunRecorder::begin_run`] returns it. It means something only to the
/// recorder that issued it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct RunId(i64);

impl RunId {
    /// Wraps a raw id, for callers that stored one.
    #[must_use]
    pub const fn from_raw(raw: i64) -> Self {
        Self(raw)
    }

    /// The raw id.
    #[must_use]
    pub const fn get(self) -> i64 {
        self.0
    }
}

impl fmt::Display for RunId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// What the Harness knows about a run when it begins.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunMeta {
    /// The seed the Harness drew and passed to the Engine. A replay passes
    /// it back, and the run's id derives from it.
    pub seed: RunSeed,
    /// Reserved. No flag is defined, and the Harness records 0.
    pub flags: u32,
    /// When the run started, as the timer of its setup read it. The Engine
    /// receives the same value as `started_at`, so the record and the
    /// run agree.
    pub started_at: Timestamp,
}

/// Which side of the effect loop a record came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RecordKind {
    /// An effect the Engine issued. The record's payload is the JSON
    /// `Effect::record` returns.
    Effect,
    /// The answer to an effect. The record's payload is the JSON
    /// `EffectAnswer::record` returns.
    Answer,
    /// An event the Engine emitted. The record's payload is an `Event`.
    Event,
}

impl RecordKind {
    /// The text that stores this kind: `effect`, `answer`, or `event`.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Effect => "effect",
            Self::Answer => "answer",
            Self::Event => "event",
        }
    }

    /// Parses the stored text of a kind. Returns `None` for any other
    /// text.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "effect" => Some(Self::Effect),
            "answer" => Some(Self::Answer),
            "event" => Some(Self::Event),
            _ => None,
        }
    }
}

/// One entry in a run's history, as the Harness appends it.
///
/// The recorder decides each record's position and time.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Record {
    /// The id of the nearest enclosing task, in the text form of the
    /// Engine's `TaskId`.
    ///
    /// The id is a dot-separated path of child indices. The run's root
    /// task is `0`, and its second child task is `0.1`.
    pub task_id: String,
    /// The record's position within its task.
    pub task_seq: u32,
    /// Which side of the effect loop the record came from.
    pub kind: RecordKind,
    /// The in-flight effect handle, for effects and their answers.
    pub effect_id: Option<u64>,
    /// The effect's or answer's record, or the serialized `Event`.
    pub payload: serde_json::Value,
}
