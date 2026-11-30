//! The rendering half of the protocol: an answer becomes the `(ok, result)`
//! resume envelope.

use mlua::{Lua, LuaSerdeExt, MultiValue, Table, Value};
use runvil_types::error::Error;
use runvil_vfs::VfsOutcome;

use super::answer::{Answer, TaskDelivery, TaskPhase, TaskStatus, ToolCallOutcome};
use crate::error::authored;
use crate::error_value::error_table;
use crate::tools::adhoc_handler;

/// An answer's typed error and the error table rendered from it.
/// [`SectionVm::resume_block_coro_answer`](crate::SectionVm::resume_block_coro_answer)
/// states when the block's raise of that table reports the error.
#[derive(Debug)]
pub(crate) struct Retained {
    /// The typed error the answer owned.
    pub(crate) error: Error,
    /// The error table the envelope holds.
    pub(crate) table: Table,
}

/// Renders one [`TaskStatus`] as the plain Lua status table. Absent
/// optional fields are never set, so they resume as nil; `ok` is absent
/// while the task runs, the outcome once it is done, and `false` for a
/// canceled or abandoned task; `tasks` is always a sequence of id
/// strings, empty when the task owns nothing live.
fn task_status_table(lua: &Lua, status: TaskStatus) -> mlua::Result<mlua::Table> {
    let table = lua.create_table()?;
    table.raw_set("target", status.target)?;
    table.raw_set("state", status.state.tag())?;
    match status.state {
        TaskPhase::Running { section, blocked } => {
            if let Some(section) = section {
                table.raw_set("section", section)?;
            }
            if let Some(blocked) = blocked {
                table.raw_set("blocked", blocked.tag())?;
            }
        }
        TaskPhase::Done { ok } => table.raw_set("ok", ok)?,
        TaskPhase::Canceled | TaskPhase::Abandoned => table.raw_set("ok", false)?,
    }
    table.raw_set("turns", status.turns)?;
    table.raw_set("tasks", task_id_sequence(lua, &status.tasks)?)?;
    table.raw_set("depth", status.depth)?;
    if let Some(note) = status.note {
        table.raw_set("note", note)?;
    }
    Ok(table)
}

/// Renders `items` as a 1-based sequence marked with Lua's array metatable
/// so `json.encode` serializes even an empty sequence as `[]`.
fn marked_sequence<T: mlua::IntoLua>(
    lua: &Lua,
    items: impl IntoIterator<Item = T>,
) -> mlua::Result<Table> {
    let sequence = lua.create_sequence_from(items)?;
    sequence.set_metatable(Some(lua.array_metatable()))?;
    Ok(sequence)
}

/// Renders task ids as a 1-based sequence of their path strings, marked as a
/// JSON array.
fn task_id_sequence(lua: &Lua, tasks: &[runvil_types::ids::TaskId]) -> mlua::Result<Table> {
    let sequence = lua.create_table_with_capacity(tasks.len(), 0)?;
    for (position, task) in tasks.iter().enumerate() {
        sequence.raw_set(position + 1, task.to_string())?;
    }
    sequence.set_metatable(Some(lua.array_metatable()))?;
    Ok(sequence)
}

/// Renders a store op's return value: the text for reads, a sequence
/// table for glob, a boolean for exists, and nil for the mutating ops. No
/// `store` function returns a stat, a listing, or bytes, so an outcome of
/// those kinds renders as nil too.
fn store_value(lua: &Lua, outcome: VfsOutcome) -> mlua::Result<Value> {
    Ok(match outcome {
        VfsOutcome::Text(text) => Value::String(lua.create_string(&text)?),
        VfsOutcome::Paths(paths) => Value::Table(marked_sequence(lua, paths)?),
        VfsOutcome::Bool(exists) => Value::Boolean(exists),
        VfsOutcome::Unit | VfsOutcome::Stat(_) | VfsOutcome::Entries(_) | VfsOutcome::Bytes(_) => {
            Value::Nil
        }
    })
}

/// Renders a `join_any` delivery's resume values after the `ok` flag: the
/// member's id as its path text (the shim wraps it in a `Task` handle),
/// then the member's own `(ok, result)` pair - its final text, or its
/// failure rendered as the error table the shim hands back unraised, so
/// `join` reports it without raising. The failure is also returned as
/// the typed error to retain: a shim that re-raises the member's failure at
/// once (`tasks.fanout` on a fatal arm) surfaces the member's own typed
/// error.
fn delivery_values(
    lua: &Lua,
    delivery: TaskDelivery,
) -> mlua::Result<(Vec<Value>, Option<Retained>)> {
    let id = Value::String(lua.create_string(delivery.task.to_string())?);
    let (ok, result, retained) = match delivery.outcome {
        Ok(text) => (true, Value::String(lua.create_string(&text)?), None),
        Err(error) => {
            let error = authored(lua, error);
            let table = error_table(lua, &error)?;
            (
                false,
                Value::Table(table.clone()),
                Some(Retained { error, table }),
            )
        }
    };
    Ok((vec![id, Value::Boolean(ok), result], retained))
}

/// Renders one answered request's resume values for the shim, with the
/// typed error to retain when they hold one.
///
/// On success the envelope is `(true, value...)`. On failure it is
/// `(false, table)`: the error, placed by [`authored`], as [`error_table`]
/// renders it, which the shim raises with `error(result, 0)`. A successful
/// `join_any` whose member failed retains the member's error too, since a
/// shim may re-raise it at once.
///
/// # Errors
/// Returns an `mlua` error if a Lua string, userdata, or table cannot be
/// created on `lua`.
pub(crate) fn render_envelope(
    lua: &Lua,
    answer: std::result::Result<Answer, Error>,
) -> mlua::Result<(MultiValue, Option<Retained>)> {
    let answer = match answer {
        Ok(answer) => answer,
        Err(error) => {
            let error = authored(lua, error);
            let table = error_table(lua, &error)?;
            return Ok((
                MultiValue::from_vec(vec![Value::Boolean(false), Value::Table(table.clone())]),
                Some(Retained { error, table }),
            ));
        }
    };
    let mut retained = None;
    let envelope = match answer {
        Answer::Infer(text)
        | Answer::Call(Some(text))
        | Answer::Receive(text)
        | Answer::Reply(text)
        | Answer::ToolCallResult(ToolCallOutcome::Plain(text)) => {
            vec![
                Value::Boolean(true),
                Value::String(lua.create_string(&text)?),
            ]
        }
        // The task id resumes as its path text; the shim builds the
        // `{ task = id }` table around it, so no Engine handle crosses.
        Answer::Spawn(task) | Answer::Timer(task) => {
            vec![
                Value::Boolean(true),
                Value::String(lua.create_string(task.to_string())?),
            ]
        }
        Answer::JoinAny(delivery) => {
            let (values, member_error) = delivery_values(lua, delivery)?;
            retained = member_error;
            let mut envelope = Vec::with_capacity(values.len() + 1);
            envelope.push(Value::Boolean(true));
            envelope.extend(values);
            envelope
        }
        Answer::Ready(ready) => vec![Value::Boolean(true), Value::Boolean(ready)],
        Answer::Send(queued) => vec![Value::Boolean(true), Value::Boolean(queued)],
        Answer::Arrivals(texts) | Answer::ToolCallsResult(texts) => {
            vec![
                Value::Boolean(true),
                Value::Table(marked_sequence(lua, texts)?),
            ]
        }
        Answer::Status(status) => vec![
            Value::Boolean(true),
            Value::Table(task_status_table(lua, *status)?),
        ],
        Answer::Pending(tasks) => vec![
            Value::Boolean(true),
            Value::Table(task_id_sequence(lua, &tasks)?),
        ],
        // The effective limit resumes as a plain number, so the shim
        // returns it as the call's value.
        Answer::Concurrency(limit) => vec![
            Value::Boolean(true),
            Value::Integer(i64::try_from(limit).unwrap_or(i64::MAX)),
        ],
        // A chain that ended with no text has nothing for its `call` to
        // return, so the call's value is nil and never the empty string,
        // which a chain can return on purpose.
        Answer::Call(None) | Answer::Note | Answer::Cancel => {
            vec![Value::Boolean(true), Value::Nil]
        }
        // The parsed JSON output resumes through `lua.to_value`, the same
        // conversion `json.decode` uses, so a structured result and a
        // decoded text have the same shape.
        Answer::ToolCallResult(ToolCallOutcome::Structured(json)) => {
            vec![Value::Boolean(true), lua.to_value(&json)?]
        }
        // The result slot stays nil: the handler and its arguments ride
        // after it, so the shim tells an adhoc answer from a bound
        // result by the handler's presence.
        Answer::ToolCallResult(ToolCallOutcome::Adhoc { alias, args }) => vec![
            Value::Boolean(true),
            Value::Nil,
            Value::Function(adhoc_handler(lua, &alias)?),
            lua.to_value(&args)?,
        ],
        // Opaque to Lua: only the loop's step reads it, by taking it
        // back out whole.
        Answer::Chat(result) => vec![
            Value::Boolean(true),
            Value::UserData(lua.create_userdata(*result)?),
        ],
        Answer::Store(outcome) => vec![Value::Boolean(true), store_value(lua, outcome)?],
    };
    Ok((MultiValue::from_vec(envelope), retained))
}
