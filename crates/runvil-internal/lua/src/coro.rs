//! The coroutine-protocol shim layer: per-VM Lua yield wrappers for the
//! suspending Engine calls.
//!
//! Yield cannot cross the C boundary, so `models.infer`, `call`,
//! `execute`, `tools.call`, the `tasks` namespace, and `tasks.fanout` are
//! Lua shims (source in the `__impl_*.lua` files beside this one) that
//! `coroutine.yield` a request table. The driver validates the yield into a
//! `Request`, dispatches it, and resumes the coroutine with an `(ok, result)`
//! envelope rendered from a `Result` over an `Answer`: a success renders the
//! answer, and a failure, a refused argument included, renders the error's
//! table. Coroutine driving itself
//! (`Thread::create`/`resume`) is pure Rust in the scheduler. Every shim
//! yields through one wrapper, which first records the author's line as the
//! VM's call line. Each chunk compiles through
//! [`LuaProgram::compile_internal`], whose doc states the embed, `@`-name,
//! and compile-once rules.
//!
//! An adhoc tool call is a two-yield handshake inside the calling block
//! coroutine. The `tools.call` shim yields `tool_call`; for an adhoc tool
//! the driver resumes it with the handler instead of a result. The shim
//! calls the handler under a yield-safe `pcall` with `jump` refused, so
//! the handler's own suspending calls are ordinary yields of the same
//! coroutine, then yields `adhoc_tool_done` with the outcome for the
//! driver to report, and finally returns the text or raises.

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, LazyLock, Mutex};

use mlua::{Function, Lua, StdLib, Table, Value};
use runvil_model_client::model::ModelBinding;

use crate::error::{self, Error, Result, TRACEBACK_HEADING, make_lua_error as map_lua};
use crate::error_value::{install_error_value, normalized, raised_from, retained_error};
use crate::hardening::CancelHook;
use crate::meta_names::MetaNames;
use crate::models::{LuaModelHandle, selection_poisoned};
use crate::program::LuaProgram;
use crate::proxy::view_data;
use crate::var::var_snapshot_table;
use crate::weak::field_weakness;

/// The shim chunk's name.
const SHIM_CHUNK_NAME: &str = "@crates/runvil-internal/lua/src/__impl_coro.lua";

/// The shim chunk's source.
const SHIM_SOURCE: &str = include_str!("__impl_coro.lua");

/// The `tasks` namespace chunk's name.
const TASKS_CHUNK_NAME: &str = "@crates/runvil-internal/lua/src/__impl_tasks.lua";

/// The `tasks` namespace source, in a chunk of its own beside the shim
/// chunk, and running over the shim chunk's failure helpers. Its header
/// lists what it defines.
const TASKS_SOURCE: &str = include_str!("__impl_tasks.lua");

/// The `fanout` chunk's name.
const FANOUT_CHUNK_NAME: &str = "@crates/runvil-internal/lua/src/__impl_fanout.lua";

/// The `fanout` shim source: Lua over the task protocol (`spawn`,
/// `join_any`, `cancel`), in a chunk of its own beside the shim chunk. It
/// runs over the shim chunk's failure helpers plus
/// the collection enumerator and the item renderer; the scheduler's
/// admission limit, not a captured cap, bounds how many arms run at once.
const FANOUT_SOURCE: &str = include_str!("__impl_fanout.lua");

/// The name of the chunk that builds the shims' recording `yield`.
const YIELD_CHUNK_NAME: &str = "@crates/runvil-internal/lua/src/coro.rs";

/// The source of the shims' recording `yield`, over the `record` capture
/// and the coroutine library's own `yield`.
const YIELD_SOURCE: &str =
    "local record, raw_yield = ...\nreturn function(...) record() return raw_yield(...) end";

/// The registry key for the shim's model-issued `tool_call` form, which
/// test builds stash for `install_model_tool_call_shim` to install as
/// `tools.call_as_model`, so a fixture section can drive the driver's
/// `call_id` path.
#[cfg(any(test, feature = "test-support"))]
pub(crate) const MODEL_TOOL_CALL_REGISTRY: &str = "runvil.impl_coro.model_tool_call";

/// The registry key for the shim's block guard, stashed by the shim
/// install so [`block_guard`] can wrap every block coroutine the VM starts.
const GUARD_REGISTRY: &str = "runvil.impl_coro.guard";

/// The registry key of the last value a guarded block raised, written by
/// the guard's `stash_failure` capture from the message handler at the
/// raise point and taken by [`take_failure`] when the failure reaches the
/// Engine.
const FAILURE_REGISTRY: &str = "runvil.impl_coro.failure";

/// The registry key of the traceback recorded beside the stashed failure:
/// the coroutine's stack at the raise point, before the guard's `xpcall`
/// unwinds the block's frames. The guard's re-raise happens after that
/// unwinding, so the traceback mlua appends to the re-raised error shows
/// only the guard's own frame; this one holds the author's.
const FAILURE_TRACEBACK_REGISTRY: &str = "runvil.impl_coro.failure_traceback";

/// The shim program.
static SHIM_PROGRAM: LazyLock<Result<LuaProgram>> =
    LazyLock::new(|| LuaProgram::compile_internal(SHIM_SOURCE, SHIM_CHUNK_NAME));

/// The `tasks` namespace program, loaded after the shim chunk.
static TASKS_PROGRAM: LazyLock<Result<LuaProgram>> =
    LazyLock::new(|| LuaProgram::compile_internal(TASKS_SOURCE, TASKS_CHUNK_NAME));

/// The `fanout` program, loaded after the shim chunk.
static FANOUT_PROGRAM: LazyLock<Result<LuaProgram>> =
    LazyLock::new(|| LuaProgram::compile_internal(FANOUT_SOURCE, FANOUT_CHUNK_NAME));

/// What the guard stashed for the last failure of a guarded block.
#[derive(Debug, Default)]
pub(crate) struct StashedFailure {
    /// The raised value read back as the universal error it stands for
    /// when it is a structured error table built on this VM: the error a
    /// table was rendered from, or the one its fields hold; `None` when it
    /// was a plain string, an author's own table, or a Rust callback's
    /// wrapped failure.
    pub(crate) raised: Option<Error>,
    /// The raised value itself when it was a table, which identifies the
    /// raise of one particular table.
    table: Option<Table>,
    /// The coroutine's traceback at the raise point, `stack traceback:`
    /// heading included, when the handler recorded one.
    traceback: Option<String>,
}

impl StashedFailure {
    /// Whether the block raised `table` itself, not merely a table with
    /// the same contents.
    pub(crate) fn raised_table_is(&self, table: &Table) -> bool {
        self.table
            .as_ref()
            .is_some_and(|raised| raised.to_pointer() == table.to_pointer())
    }

    /// Restores the raise as the line mapper should read it onto a
    /// Lua-raised failure.
    ///
    /// mlua appends the coroutine's traceback to a runtime error when the
    /// coroutine dies, but the guard's re-raise is what kills it, so that
    /// traceback shows the guard's frame and nothing of the block's. When
    /// this stash recorded the real one, the appended tail is replaced with
    /// it, so the line mapper sees the author's frames. A raised error
    /// table renders as its prose, so the text before the tail becomes the
    /// message of the error the table stands for. A Rust callback's
    /// wrapped failure has its own traceback and is left untouched.
    pub(crate) fn restore_traceback<'e>(
        &self,
        error: &'e mlua::Error,
    ) -> std::borrow::Cow<'e, mlua::Error> {
        let mlua::Error::RuntimeError(message) = error else {
            return std::borrow::Cow::Borrowed(error);
        };
        if self.traceback.is_none() && self.raised.is_none() {
            return std::borrow::Cow::Borrowed(error);
        }
        let (head, tail) = message
            .rfind(TRACEBACK_HEADING)
            .map_or((message.as_str(), ""), |at| message.split_at(at));
        let head = self
            .raised
            .as_ref()
            .map_or(head, |raised| raised.message.as_str());
        let restored = match &self.traceback {
            Some(traceback) => format!("{head}\n{traceback}"),
            None => format!("{head}{tail}"),
        };
        std::borrow::Cow::Owned(mlua::Error::RuntimeError(restored))
    }
}

/// Installs the yield shims on a VM whose Engine globals already exist.
///
/// The coroutine standard library loads for the shim's `yield` capture (a
/// test VM that never installs the shims keeps exactly
/// `STRING | TABLE | MATH | UTF8`); the `coroutine` global is stripped again
/// before returning, so author code cannot yield directly and a hand-rolled
/// yield fails the driver's strict validation. All three chunks receive the
/// [`recording_yield`] over it, so every yield records its call line. The
/// `models` and `tools` tables are passed to the shim chunk as arguments, so
/// the chunk reads neither as a global; the chunk shims `models.infer` and
/// installs `tools.call`, and the `call` and `execute` shims come back for the
/// Engine to install as globals. So does the chunk's `store` table, whose eight
/// functions each yield one store request: it is installed as the `store`
/// global here, ahead of the Pack preludes, so no store function ever runs
/// outside a block coroutine. The `tasks` namespace is a second chunk, run
/// over the same `yield` and `var_snapshot` captures plus the shim chunk's
/// returned failure helpers and the capture that says what a table or a
/// read by key is refused for, and installed as the `tasks` global; `fanout`
/// is a third, run over the same captures plus the collection enumerator
/// and the item renderer, and installed on the `tasks` table as
/// `tasks.fanout`. The `models.loop` and `models.compact` shims are
/// installed on the `models` table.
/// `selection`, the chain's current model, is what the `fanout` chunk's
/// `get_selection` and `set_selection` captures read and write.
/// `max_tool_iterations`, the run's resolved round cap, the `compactors`
/// table, and `loop_running`, the VM's flag that refuses a loop started
/// while one runs, go to [`loop_begin`](crate::models_loop::loop_begin),
/// which runs the loop's rules behind the shim's trampoline, and the flag
/// also goes to [`compact_begin`](crate::models_loop::compact_begin).
///
/// Three further captures give the chunk the structured error shape:
/// `error_value(kind, fields)` builds the `{ kind, message, ... }` table
/// every failure takes on its way to author code, `stash_failure` lets
/// the block guard record a raised value for [`take_failure`] before mlua
/// stringifies it, and `normalize_failure` rewrites a Rust callback's
/// raised failure into the same table. The chunk's `pcall` and `xpcall`
/// replacements, which run every caught value through that capture, are
/// installed over the base library's globals here, so an Engine function that
/// fails directly from Rust reaches author code in the one shape. The next
/// two captures, `enter_adhoc_handler` and `leave_adhoc_handler`, count up
/// and down on `adhoc_handler_depth`, the counter the VM's `jump` reads, so
/// `jump` refuses while an adhoc tool's handler runs, whatever reference
/// the handler calls it through. Then `cancel_requested` reads the
/// cancel flag of `cancel_hook`, so the chunk's protected calls
/// raise a failure caught under cancellation again instead of returning
/// it, and the hook's abort always reaches the block guard. Next,
/// `is_model_handle` reports whether a value is a model handle, so the
/// `infer` and `loop` entries read a leading handle before any yield, and
/// the next
/// two, `loop_begin` and `compact_begin`, start each loop and compaction
/// call for the trampoline. The last two,
/// [`mistyped`](crate::stdlib::mistyped) and
/// [`argument_error`](crate::stdlib::argument_error), name the type of an
/// argument that `xpcall` refuses and give the text that `pcall` and
/// `xpcall` refuse an argument with.
///
/// # Errors
/// Returns a `LuaRuntime` failure if the coroutine library, the shim chunk, or any
/// install step fails.
pub(crate) fn install_shims(
    lua: &Lua,
    max_tool_iterations: usize,
    selection: &Arc<Mutex<Option<ModelBinding>>>,
    adhoc_handler_depth: &Arc<AtomicU32>,
    loop_running: &Arc<AtomicBool>,
    cancel_hook: &CancelHook,
) -> Result<()> {
    lua.load_std_libs(StdLib::COROUTINE).map_err(map_lua)?;
    let globals = lua.globals();
    let coroutine: Table = globals.raw_get("coroutine").map_err(map_lua)?;
    let yield_fn = recording_yield(lua, coroutine.raw_get("yield").map_err(map_lua)?)?;
    let var_snapshot = lua
        .create_function(|lua, ()| var_snapshot_table(lua).map_err(mlua::Error::external))
        .map_err(map_lua)?;
    let models: Table = globals.raw_get("models").map_err(map_lua)?;
    let tools: Table = globals.raw_get("tools").map_err(map_lua)?;
    let compactors: Table = globals.raw_get("compactors").map_err(map_lua)?;
    let error_value = install_error_value(lua).map_err(map_lua)?;
    let stash_failure = stash_failure_capture(lua)?;
    let normalize_failure = lua.create_function(normalized).map_err(map_lua)?;
    let (enter_adhoc_handler, leave_adhoc_handler) =
        adhoc_handler_captures(lua, adhoc_handler_depth)?;
    let hook = cancel_hook.clone();
    let cancel_requested = lua
        .create_function(move |_, ()| Ok(hook.is_canceled()))
        .map_err(map_lua)?;
    let is_model_handle = lua
        .create_function(|_, value: Value| Ok(crate::models::is_handle(&value)))
        .map_err(map_lua)?;
    let loop_begin = crate::models_loop::loop_begin(
        lua,
        max_tool_iterations,
        compactors,
        loop_running,
        cancel_hook,
    )?;
    let compact_begin = crate::models_loop::compact_begin(lua, loop_running, cancel_hook)?;
    let mistyped = crate::stdlib::mistyped(lua).map_err(map_lua)?;
    let argument_error = crate::stdlib::argument_error(lua).map_err(map_lua)?;
    let program = SHIM_PROGRAM.as_ref().map_err(Clone::clone)?;
    let shims: Table = program
        .load(lua)?
        .call((
            yield_fn.clone(),
            var_snapshot.clone(),
            models.clone(),
            tools,
            error_value,
            stash_failure,
            normalize_failure,
            enter_adhoc_handler,
            leave_adhoc_handler,
            cancel_requested,
            is_model_handle.clone(),
            loop_begin,
            compact_begin,
            mistyped,
            argument_error,
        ))
        .map_err(map_lua)?;
    let guard: Function = shims.raw_get("guard").map_err(map_lua)?;
    lua.set_named_registry_value(GUARD_REGISTRY, guard)
        .map_err(map_lua)?;
    for name in ["pcall", "xpcall"] {
        let protected: Function = shims.raw_get(name).map_err(map_lua)?;
        globals.raw_set(name, protected).map_err(map_lua)?;
    }
    for name in ["call", "execute"] {
        let shim: Function = shims.raw_get(name).map_err(map_lua)?;
        globals.raw_set(name, shim).map_err(map_lua)?;
    }
    let helpers: Table = shims.raw_get("helpers").map_err(map_lua)?;
    let (tasks, spawn_from) = tasks_shim(lua, &yield_fn, &var_snapshot, &helpers)?;
    globals.raw_set("tasks", &tasks).map_err(map_lua)?;
    let (fanout, fanout_from) = fanout_shim(
        lua,
        yield_fn,
        var_snapshot,
        helpers,
        selection,
        is_model_handle,
    )?;
    tasks.raw_set("fanout", fanout).map_err(map_lua)?;
    // What `require` makes a library's own `call` and `tasks` with.
    let call_from: Function = shims.raw_get("call_from").map_err(map_lua)?;
    crate::library_env::register_shims(lua, call_from, spawn_from, fanout_from, &tasks)
        .map_err(map_lua)?;
    #[cfg(any(test, feature = "test-support"))]
    stash_model_tool_call(lua, &shims)?;
    let store: Table = shims.raw_get("store").map_err(map_lua)?;
    globals.raw_set("store", store).map_err(map_lua)?;
    for name in ["loop", "compact"] {
        let entry: Function = shims.raw_get(name).map_err(map_lua)?;
        models.raw_set(name, entry).map_err(map_lua)?;
    }
    globals.raw_set("coroutine", Value::Nil).map_err(map_lua)?;
    Ok(())
}

/// Builds the `yield` every shim chunk receives: a Lua function that
/// records the author's line as the VM's call line, the line of the
/// innermost author frame or `None`, and then yields through `raw_yield`.
/// A Rust callback cannot yield, so only the recording runs in Rust.
fn recording_yield(lua: &Lua, raw_yield: Function) -> Result<Function> {
    let record = lua
        .create_function(|lua, ()| {
            error::set_call_line(lua, error::author_line(lua));
            Ok(())
        })
        .map_err(map_lua)?;
    lua.load(YIELD_SOURCE)
        .set_name(YIELD_CHUNK_NAME)
        .call((record, raw_yield))
        .map_err(map_lua)
}

/// Runs the `tasks` chunk over the shim chunk's `yield` and `var_snapshot`
/// captures and failure `helpers`, plus the `weakness` capture, and returns
/// the `tasks` table and the function that makes a library's `tasks.spawn`.
///
/// `weakness(table)` gives the words a refusal says of a table that a read
/// must not look into, as [`view_data`] tells them, or nil: a weak table,
/// a view that leads to one, or a table whose metatable has weak values.
/// `weakness(table, key)` gives the words for a `table` that is weak or
/// has a metatable with weak values, and for every table that the read of
/// `table[key]` looks into past it, as [`field_weakness`] tells them. The
/// chunk reads a set of tasks, a Task handle, and a table of options in
/// Lua, by index and by key, and asks this of each first.
fn tasks_shim(
    lua: &Lua,
    yield_fn: &Function,
    var_snapshot: &Function,
    helpers: &Table,
) -> Result<(Table, Function)> {
    let names = MetaNames::default();
    let weakness = lua
        .create_function(move |lua, (table, key): (Table, Value)| {
            if key.is_nil() {
                return Ok(view_data(lua, &names, &table)?.err());
            }
            field_weakness(lua, &names, &table, &key)
        })
        .map_err(map_lua)?;
    TASKS_PROGRAM
        .as_ref()
        .map_err(Clone::clone)?
        .load(lua)?
        .call((
            yield_fn.clone(),
            var_snapshot.clone(),
            helpers.clone(),
            weakness,
        ))
        .map_err(map_lua)
}

/// Runs the `fanout` chunk over the shim chunk's `yield` and `var_snapshot`
/// captures and failure `helpers`, plus the collection enumerator, the item
/// renderer, the two captures over the chain's current model `selection`,
/// and the shim chunk's `is_model_handle`, and returns the shim installed as
/// `tasks.fanout` and the function that makes a library's.
fn fanout_shim(
    lua: &Lua,
    yield_fn: Function,
    var_snapshot: Function,
    helpers: Table,
    selection: &Arc<Mutex<Option<ModelBinding>>>,
    is_model_handle: Function,
) -> Result<(Function, Function)> {
    // The enumerator answers `(members)` or `(nil, message)` so the shim
    // raises the message as its own call error, exactly as the other
    // author-argument failures surface at the call site.
    let collection_members = lua
        .create_function(|lua, collection: Value| {
            match crate::collection::collection_members(lua, &collection) {
                Ok(members) => Ok((Value::Table(members), Value::Nil)),
                Err(error) => Ok((
                    Value::Nil,
                    Value::String(lua.create_string(error.to_string())?),
                )),
            }
        })
        .map_err(map_lua)?;
    let render_item = lua
        .create_function(|lua, item: Value| {
            crate::collection::render_item_value(lua, item).map_err(mlua::Error::external)
        })
        .map_err(map_lua)?;
    let (get_selection, set_selection) = selection_captures(lua, selection)?;
    FANOUT_PROGRAM
        .as_ref()
        .map_err(Clone::clone)?
        .load(lua)?
        .call((
            yield_fn,
            var_snapshot,
            helpers,
            collection_members,
            render_item,
            get_selection,
            set_selection,
            is_model_handle,
        ))
        .map_err(map_lua)
}

/// Builds the `fanout` chunk's `get_selection()` and `set_selection(value)`
/// captures over the chain's current model `selection`.
///
/// `get_selection` returns the current model's handle, or nil when the
/// caller supplied no model. `set_selection` stores the binding of a model
/// handle, clears the selection on nil, and refuses any other value. Both
/// are passed to the chunk and are not reachable from author code.
fn selection_captures(
    lua: &Lua,
    selection: &Arc<Mutex<Option<ModelBinding>>>,
) -> Result<(Function, Function)> {
    let read = Arc::clone(selection);
    let get = lua
        .create_function(move |lua, ()| -> mlua::Result<Value> {
            let held = read.lock().map_err(|_| selection_poisoned())?.clone();
            match held {
                Some(binding) => lua
                    .create_userdata(LuaModelHandle::from_binding(binding))
                    .map(Value::UserData),
                None => Ok(Value::Nil),
            }
        })
        .map_err(map_lua)?;
    let write = Arc::clone(selection);
    let set = lua
        .create_function(move |_, value: Value| -> mlua::Result<()> {
            let binding = match &value {
                Value::Nil => None,
                Value::UserData(userdata) if userdata.is::<LuaModelHandle>() => {
                    Some(userdata.borrow::<LuaModelHandle>()?.binding().clone())
                }
                other => {
                    return Err(mlua::Error::external(format!(
                        "set_selection takes a model handle or nil, got {}",
                        crate::models::lua_type_name(other)
                    )));
                }
            };
            *write.lock().map_err(|_| selection_poisoned())? = binding;
            Ok(())
        })
        .map_err(map_lua)?;
    Ok((get, set))
}

/// Stashes the shim chunk's model-issued `tool_call` form under
/// `MODEL_TOOL_CALL_REGISTRY`.
#[cfg(any(test, feature = "test-support"))]
fn stash_model_tool_call(lua: &Lua, shims: &Table) -> Result<()> {
    let model_tool_call: Function = shims.raw_get("model_tool_call").map_err(map_lua)?;
    lua.set_named_registry_value(MODEL_TOOL_CALL_REGISTRY, model_tool_call)
        .map_err(map_lua)
}

/// Builds the shim chunk's `enter_adhoc_handler()` and `leave_adhoc_handler()`
/// captures over `depth`: one step up and one step down, so nested
/// handlers balance.
fn adhoc_handler_captures(lua: &Lua, depth: &Arc<AtomicU32>) -> Result<(Function, Function)> {
    let entered = Arc::clone(depth);
    let enter = lua
        .create_function(move |_, ()| {
            entered.fetch_add(1, Ordering::Relaxed);
            Ok(())
        })
        .map_err(map_lua)?;
    let left = Arc::clone(depth);
    let leave = lua
        .create_function(move |_, ()| {
            left.fetch_sub(1, Ordering::Relaxed);
            Ok(())
        })
        .map_err(map_lua)?;
    Ok((enter, leave))
}

/// Builds the shim chunk's `stash_failure(failure)` capture: records the
/// block's raised value and its raise-point traceback for [`take_failure`].
fn stash_failure_capture(lua: &Lua) -> Result<Function> {
    lua.create_function(|lua, failure: Value| {
        // Called from the guard's message handler, so the failing
        // frames are still on this coroutine's stack: level 1 starts
        // the traceback at the handler, above this capture's own frame.
        let traceback = lua.traceback(None, 1)?;
        lua.set_named_registry_value(FAILURE_TRACEBACK_REGISTRY, traceback)?;
        lua.set_named_registry_value(FAILURE_REGISTRY, failure)
    })
    .map_err(map_lua)
}

/// Returns the shim's block guard for a VM whose shim install already ran.
///
/// The Engine creates every block coroutine from the guard and resumes it
/// first with the block function and the ran-off marker, which the guard
/// passes to the block: the guard runs the block under `xpcall`
/// (yields pass through), stashes a raised value and the raise-point
/// traceback for [`take_failure`] from the message handler, and re-raises
/// the same value, so a shim's structured error table reaches the Engine
/// intact instead of only as mlua's stringification.
///
/// # Errors
/// Returns a `LuaRuntime` failure if the shim install never ran on this VM.
pub(crate) fn block_guard(lua: &Lua) -> Result<Function> {
    lua.named_registry_value(GUARD_REGISTRY).map_err(map_lua)
}

/// Takes what the guard stashed for the last failure of a guarded block.
/// When a failure was stashed, both slots are cleared, so a later failure
/// never sees a stale value; when none was, the result is the default
/// (nothing raised, no traceback). The traceback tells the two apart: a
/// block can raise nil, and the handler records a traceback for every
/// raise.
///
/// # Errors
/// Returns a `LuaRuntime` failure if a registry slot cannot be read or
/// cleared.
pub(crate) fn take_failure(lua: &Lua) -> Result<StashedFailure> {
    let failure: Value = lua
        .named_registry_value(FAILURE_REGISTRY)
        .map_err(map_lua)?;
    let traceback: Value = lua
        .named_registry_value(FAILURE_TRACEBACK_REGISTRY)
        .map_err(map_lua)?;
    if traceback.is_nil() {
        return Ok(StashedFailure::default());
    }
    lua.set_named_registry_value(FAILURE_REGISTRY, Value::Nil)
        .map_err(map_lua)?;
    lua.set_named_registry_value(FAILURE_TRACEBACK_REGISTRY, Value::Nil)
        .map_err(map_lua)?;
    let traceback = match traceback {
        Value::String(text) => Some(text.to_string_lossy()),
        _ => None,
    };
    let raised = match retained_error(lua, &failure).map_err(map_lua)? {
        Some(retained) => Some(retained),
        None => raised_from(lua, &failure).map_err(map_lua)?,
    };
    let table = match failure {
        Value::Table(table) => Some(table),
        _ => None,
    };
    Ok(StashedFailure {
        raised,
        table,
        traceback,
    })
}

#[cfg(test)]
mod tests {
    //! Tests that the shim chunk names stay pointed at the shim files, that
    //! the one shim install puts `models.loop` and `models.compact` on
    //! `models`, that the `tasks` functions refuse a weak table and a read
    //! that looks into one, and that the functions of the shim chunks call
    //! no global that a block replaced.

    use std::sync::{Arc, Mutex};

    use mlua::{Lua, Value};
    use runvil_model_client::model::{ModelBinding, ModelId, ModelInvocation};

    use super::{
        FANOUT_CHUNK_NAME, FANOUT_SOURCE, SHIM_CHUNK_NAME, SHIM_SOURCE, TASKS_CHUNK_NAME,
        TASKS_SOURCE, YIELD_CHUNK_NAME, selection_captures,
    };
    use crate::models::LuaModelHandle;
    use crate::test_vm::{BuiltVm, TestVm, block};
    use crate::tests::{assert_chunk_name_resolves, assert_engine_chunk_name};
    use crate::weak::{WEAK_METATABLE, WEAK_TABLE};
    use crate::{CoroStep, LuaBlockResult};

    #[test]
    fn the_shim_chunk_name_resolves_to_the_shim_file() {
        assert_chunk_name_resolves("SHIM_CHUNK_NAME", SHIM_CHUNK_NAME, SHIM_SOURCE);
    }

    #[test]
    fn the_tasks_chunk_name_resolves_to_the_tasks_file() {
        assert_chunk_name_resolves("TASKS_CHUNK_NAME", TASKS_CHUNK_NAME, TASKS_SOURCE);
    }

    #[test]
    fn the_fanout_chunk_name_resolves_to_the_fanout_file() {
        assert_chunk_name_resolves("FANOUT_CHUNK_NAME", FANOUT_CHUNK_NAME, FANOUT_SOURCE);
    }

    #[test]
    fn the_yield_chunk_name_is_that_of_an_engine_chunk() {
        assert_engine_chunk_name("YIELD_CHUNK_NAME", YIELD_CHUNK_NAME);
    }

    #[test]
    fn the_yield_shim_install_puts_models_loop_and_models_compact_on_models() {
        let vm = TestVm::new().shims().build();
        let (looped, compacted): (String, String) =
            vm.eval("return type(models.loop), type(models.compact)");
        assert_eq!(
            (looped.as_str(), compacted.as_str()),
            ("function", "function"),
            "the coroutine shim install alone leaves both shims on `models`"
        );
    }

    #[test]
    fn the_tasks_functions_refuse_a_weak_set_a_weak_handle_and_weak_options() {
        // Each call fails before its first yield, so a `pcall` outside a
        // block catches it. Weak options are refused in the name of the
        // call, where the `pairs` of the key check would refuse them in
        // its own name.
        let vm = TestVm::new().shims().build();
        let (weak, under_weak) = (WEAK_TABLE, WEAK_METATABLE);
        // A `__pairs` that makes the options weak, after the key check has
        // passed them. The read of the first option is refused: it would
        // run the `__index`, which takes the weakness off again.
        let made_weak = "__pairs = function(opts) \
                         local index = function(read) setmetatable(read, nil) end \
                         setmetatable(opts, { __mode = 'k', __index = index }) \
                         return function() end end";
        // Options that the read of one option makes weak, with an
        // `__index` that takes the weakness off again: the read of the
        // next option is refused.
        let weak_at = |read: usize| {
            format!(
                "(function() local reads = 0 \
                 local undo = function(opts) setmetatable(opts, nil) end \
                 return tasks.spawn('a', setmetatable({{}}, {{ __index = function(opts) \
                 reads = reads + 1 \
                 if reads == {read} then setmetatable(opts, {{ __mode = 'k', __index = undo }}) end \
                 end }})) end)()"
            )
        };
        // 65 views that share one `__mode` of 1 MiB, which makes none of
        // them weak: one more scan than the 64 MiB of the heap allow.
        let long_mode = "(function() local mode = string.rep('x', 2^20) \
                         local set = { 't1' } \
                         for _ = 1, 65 do \
                         set = setmetatable({}, { __index = set, __metatable = false, __mode = mode }) \
                         end \
                         return tasks.join(set) end)()";
        for (call, refusal) in [
            // An empty set is refused as a weak table, before the read of
            // its first member finds none.
            (
                "tasks.join(setmetatable({}, { __mode = 'v' }))".to_owned(),
                format!("tasks.join expects a set of tasks, got {weak}"),
            ),
            (
                "tasks.join_any(setmetatable({ 't1' }, { __mode = 'k' }))".to_owned(),
                format!("tasks.join_any expects a set of tasks, got {weak}"),
            ),
            // A metatable with weak values loses its fields. One with
            // weak keys alone keeps them, since their keys are strings.
            (
                "tasks.join(setmetatable({ 't1' }, setmetatable({}, { __mode = 'v' })))".to_owned(),
                format!("tasks.join expects a set of tasks, got {under_weak}"),
            ),
            (
                "tasks.cancel(setmetatable({ task = 5 }, setmetatable({}, { __mode = 'k' })))"
                    .to_owned(),
                "tasks.cancel expects a Task handle or task id, got integer".to_owned(),
            ),
            // The table given is refused under such a metatable although
            // it holds the field, and before the way of the read is asked.
            (
                "tasks.cancel(setmetatable({ task = 5 }, setmetatable({}, { __mode = 'v' })))"
                    .to_owned(),
                format!("tasks.cancel expects a Task handle or task id, got {under_weak}"),
            ),
            (
                "tasks.cancel(setmetatable({}, setmetatable({ \
                 __index = setmetatable({}, { __mode = 'v' }) }, { __mode = 'v' })))"
                    .to_owned(),
                format!("tasks.cancel expects a Task handle or task id, got {under_weak}"),
            ),
            (
                "tasks.join({ setmetatable({ task = 't1' }, { __mode = 'v' }) })".to_owned(),
                format!("tasks.join expects a Task handle or task id, got {weak}"),
            ),
            (
                "tasks.cancel(setmetatable({ task = 't1' }, { __mode = 'v' }))".to_owned(),
                format!("tasks.cancel expects a Task handle or task id, got {weak}"),
            ),
            (
                "tasks.spawn('a', setmetatable({}, { __mode = 'v' }))".to_owned(),
                format!("tasks.spawn opts must not be {weak}"),
            ),
            // The options are read through a view, as their keys are.
            (
                format!(
                    "tasks.spawn('a', {})",
                    viewed("setmetatable({}, { __mode = 'v' })", 1)
                ),
                format!("tasks.spawn opts must not be {weak}"),
            ),
            (
                format!("tasks.spawn('a', setmetatable({{}}, {{ {made_weak} }}))"),
                format!("tasks.spawn opts must not be {weak}"),
            ),
            (
                format!("tasks.join({{ 't1' }}, setmetatable({{}}, {{ {made_weak} }}))"),
                format!("tasks.join opts must not be {weak}"),
            ),
            // The read of the first member, of the first option, and of
            // the second option, makes the table weak before the read of
            // the next.
            (
                "(function() local set = {} \
                 set[1] = setmetatable({}, { __index = function() \
                 setmetatable(set, { __mode = 'v' }) return 't1' end }) \
                 set[2] = 't2' return tasks.join(set) end)()"
                    .to_owned(),
                format!("tasks.join expects a set of tasks, got {weak}"),
            ),
            (weak_at(1), format!("tasks.spawn opts must not be {weak}")),
            (weak_at(2), format!("tasks.spawn opts must not be {weak}")),
            (
                long_mode.to_owned(),
                "tasks.join expects a set of tasks, got a table with 68157440 bytes of __mode to \
                 scan: one call scans at most 67108864 bytes"
                    .to_owned(),
            ),
        ] {
            let message = vm.eval::<String>(&format!(
                "local _, failure = pcall(function() return {call} end) return tostring(failure)"
            ));
            assert_eq!(message, refusal, "{call}");
        }
    }

    #[test]
    fn the_tasks_functions_refuse_a_read_that_looks_into_a_weak_table() {
        // A table that lacks a field hands the read of it to the `__index`
        // of its metatable, so the read looks into the table that gives.
        // Options, a handle, and a set that are not weak, and that Lua
        // reads from a weak table: the collector would decide what the
        // call takes.
        let vm = TestVm::new().shims().build();
        let behind = |weakness: &str| format!("a table whose __index leads to {weakness}");
        let weak = behind(WEAK_TABLE);
        let weak_strings = behind(WEAK_STRINGS);
        let cases = [
            (
                format!("tasks.spawn('a', {})", inherits("item = {}", "v")),
                format!("tasks.spawn opts must not be {weak}"),
            ),
            (
                format!("tasks.cancel({})", inherits("task = 't1'", "kv")),
                format!("tasks.cancel expects a Task handle or task id, got {weak}"),
            ),
            (
                format!("tasks.join({})", inherits("'t1'", "v")),
                format!("tasks.join expects a set of tasks, got {weak}"),
            ),
            // The check comes before the read: the `__index` function of
            // the weak table, which the read would call, has not run.
            (
                unread("tasks.cancel"),
                format!("false tasks.cancel expects a Task handle or task id, got {weak}"),
            ),
            (
                unread("tasks.join"),
                format!("false tasks.join expects a set of tasks, got {weak}"),
            ),
            // A set is asked about the read of each member, by the index
            // of that member: the set holds the first itself.
            (
                "tasks.join(setmetatable({ 't1' }, { \
                 __index = setmetatable({ [2] = 't2' }, { __mode = 'v' }) }))"
                    .to_owned(),
                format!("tasks.join expects a set of tasks, got {weak}"),
            ),
            // A table past the one given is read for one field, by a key
            // that is a string or a number, and the collector takes no
            // such entry out of a table with weak keys alone.
            (
                format!("tasks.cancel({})", inherits("task = 5", "k")),
                "tasks.cancel expects a Task handle or task id, got integer".to_owned(),
            ),
            // A table on the way that lacks the field hands the read to
            // its metatable: one with weak values is refused, and one
            // with weak keys alone is read.
            (
                format!(
                    "tasks.cancel({})",
                    under("{}", "__index = { task = 5 }", "v")
                ),
                format!(
                    "tasks.cancel expects a Task handle or task id, got {}",
                    behind(WEAK_METATABLE)
                ),
            ),
            (
                format!(
                    "tasks.cancel({})",
                    under("{}", "__index = { task = 5 }", "k")
                ),
                "tasks.cancel expects a Task handle or task id, got integer".to_owned(),
            ),
            // A table on the way that holds the field ends the read, and
            // Lua asks its metatable for nothing.
            (
                format!(
                    "tasks.cancel({})",
                    under("{ task = 5 }", "__index = {}", "v")
                ),
                "tasks.cancel expects a Task handle or task id, got integer".to_owned(),
            ),
            (
                through_a_string(
                    "strings.__index = setmetatable({}, { __mode = 'v' })",
                    "strings.__index = kept",
                    0,
                ),
                format!("tasks.spawn opts must not be {weak}"),
            ),
            (
                through_a_string(
                    "setmetatable(strings, { __mode = 'v' })",
                    "setmetatable(strings, nil)",
                    0,
                ),
                format!("tasks.spawn opts must not be {weak_strings}"),
            ),
            (
                "(function() local strings = getmetatable('') \
                 setmetatable(strings, { __mode = 'k' }) \
                 local _, failure = pcall(tasks.cancel, setmetatable({}, { __index = 'text' })) \
                 setmetatable(strings, nil) \
                 error(failure, 0) end)()"
                    .to_owned(),
                "tasks.cancel expects a Task handle or task id, got nil".to_owned(),
            ),
            // A table that holds the field ends the read, so the weak
            // table past it is not looked into: the table given, and one
            // on the way.
            (
                "tasks.cancel(setmetatable({ task = 5 }, { \
                 __index = setmetatable({}, { __mode = 'v' }) }))"
                    .to_owned(),
                "tasks.cancel expects a Task handle or task id, got integer".to_owned(),
            ),
            (
                "tasks.cancel(setmetatable({}, { __index = setmetatable({ task = 5 }, { \
                 __index = setmetatable({}, { __mode = 'v' }) }) }))"
                    .to_owned(),
                "tasks.cancel expects a Task handle or task id, got integer".to_owned(),
            ),
        ];
        assert_refused(&vm, cases);
    }

    #[test]
    fn the_tasks_functions_count_every_scan_of_a_read_by_key() {
        // The scans of the tables that a read looks into count as those
        // of the views do: 65 scans of one `__mode` of 1 MiB, which makes
        // no table weak, are one more than the 64 MiB of the heap allow.
        // The read scans the `__mode` of each table on its way and the
        // one above the metatable of each, which all 65 can share.
        let vm = TestVm::new().shims().build();
        let behind = |metatable: &str| {
            format!(
                "(function() local mode = string.rep('x', 2^20) \
                 local above = {{ __mode = mode }} \
                 local opts = {{ task = 5 }} \
                 for _ = 1, 65 do opts = setmetatable({{}}, {metatable}) end \
                 return tasks.cancel(opts) end)()"
            )
        };
        let scans = [
            behind("{ __index = opts, __mode = mode }"),
            behind("setmetatable({ __index = opts }, { __mode = mode })"),
            behind("setmetatable({ __index = opts }, above)"),
        ];
        let past_the_scan = "tasks.cancel expects a Task handle or task id, got a table with \
                             68157440 bytes of __mode to scan: one call scans at most 67108864 \
                             bytes";
        assert_refused(&vm, scans.map(|call| (call, past_the_scan.to_owned())));
        // The two scans of the table given count too, of its `__mode` and
        // of the one above its metatable, and so does the scan above the
        // metatable of strings: 33 MiB each.
        vm.exec("local half = string.rep('x', 2^24 + 2^19) long = half .. half");
        let given = "tasks.cancel(setmetatable({ task = 't1' }, \
                     setmetatable({ __mode = long }, { __mode = long })))";
        let strings = "(function() local strings = getmetatable('') \
                       setmetatable(strings, { __mode = long }) \
                       local _, failure = pcall(tasks.cancel, \
                       setmetatable({}, { __index = 'text', __mode = long })) \
                       setmetatable(strings, nil) \
                       error(failure, 0) end)()";
        let past_both = "tasks.cancel expects a Task handle or task id, got a table with 69206016 \
                         bytes of __mode to scan: one call scans at most 67108864 bytes";
        assert_refused(
            &vm,
            [given, strings].map(|call| (call.to_owned(), past_both.to_owned())),
        );
        // A way that comes back to a value ends there, so the scan above
        // the metatable of strings counts once, where Lua's own read goes
        // round until it gives up: through a table and back to the
        // string, and from one string to the next with no table between.
        // The table given is such a value: one that is its own `__index`
        // is scanned once, with its 33 MiB.
        let round = through_a_string(
            "strings.__index = setmetatable({}, { __index = 'text' }) \
             setmetatable(strings, { __mode = string.rep('x', 2^20) })",
            "setmetatable(strings, nil) strings.__index = kept",
            0,
        );
        let strings_alone = through_a_string(
            "strings.__index = 'text' \
             setmetatable(strings, { __mode = string.rep('x', 2^20) })",
            "setmetatable(strings, nil) strings.__index = kept",
            0,
        );
        let own = "(function() local own = {} \
                   return tasks.cancel(setmetatable(own, { __index = own, __mode = long })) \
                   end)()";
        let gives_up = "'__index' chain too long; possible loop";
        assert_refused(
            &vm,
            [round.as_str(), strings_alone.as_str(), own]
                .map(|call| (call.to_owned(), gives_up.to_owned())),
        );
    }

    #[test]
    fn the_tasks_functions_follow_a_read_as_far_as_lua_does() {
        let vm = TestVm::new().shims().build();
        let behind = |weakness: &str| format!("a table whose __index leads to {weakness}");
        let weak = behind(WEAK_TABLE);
        let chain_too_long = "'__index' chain too long; possible loop".to_owned();
        let weak_handle = "setmetatable({ task = 't1' }, { __mode = 'v' })";
        let under_weak_values =
            "setmetatable({}, setmetatable({ __index = { task = 5 } }, { __mode = 'v' }))";
        let weak_keys = "setmetatable({ task = 5 }, { __mode = 'k' })";
        let holds_the_field = "setmetatable({ task = 5 }, setmetatable({}, { __mode = 'v' }))";
        let cases = [
            // The read is followed as far as Lua follows it: to a weak
            // table 2000 values on, and not to one that Lua refuses the
            // read before. A view on the way is one of those values.
            (far(0, 2000), format!("tasks.spawn opts must not be {weak}")),
            (far(0, 2001), chain_too_long.clone()),
            (far(3, 1997), format!("tasks.spawn opts must not be {weak}")),
            (far(3, 1998), chain_too_long.clone()),
            // A handle behind 2000 views is the last value that Lua looks
            // for the field in: it is read, and one with weak values is
            // refused.
            // Behind one view more Lua refuses the read before it comes
            // to the handle, so the check does not go on to it either.
            (
                format!("tasks.cancel({})", viewed("{ task = 5 }", 2000)),
                "tasks.cancel expects a Task handle or task id, got integer".to_owned(),
            ),
            (
                format!("tasks.cancel({})", viewed(weak_handle, 2000)),
                format!("tasks.cancel expects a Task handle or task id, got {weak}"),
            ),
            (
                format!("tasks.cancel({})", viewed(weak_handle, 2001)),
                chain_too_long.clone(),
            ),
            // A handle behind 2000 views that lacks the field is that last
            // value too, so its metatable is asked for nothing.
            (
                format!("tasks.cancel({})", viewed(under_weak_values, 2000)),
                chain_too_long.clone(),
            ),
            // A view is a table as any other on the way, and so is the
            // table behind it: one with weak keys alone is read, and so is
            // one that holds the field, whatever its metatable.
            (
                format!("tasks.cancel({})", viewed(weak_keys, 1)),
                "tasks.cancel expects a Task handle or task id, got integer".to_owned(),
            ),
            (
                format!("tasks.cancel({})", viewed(holds_the_field, 1)),
                "tasks.cancel expects a Task handle or task id, got integer".to_owned(),
            ),
            // Lua looks for the field in the last of those values and asks
            // it for no `__index`. So a metatable that loses fields is
            // refused 1999 values on, and is not asked 2000 values on,
            // where Lua refuses the read. The same holds for a string,
            // which is the value after the table whose `__index` it is.
            (
                format!(
                    "tasks.cancel({})",
                    wrapped(&under("{}", "__index = { task = 5 }", "v"), 1998)
                ),
                format!(
                    "tasks.cancel expects a Task handle or task id, got {}",
                    behind(WEAK_METATABLE)
                ),
            ),
            (
                format!(
                    "tasks.cancel({})",
                    wrapped(&under("{}", "__index = { task = 5 }", "v"), 1999)
                ),
                chain_too_long.clone(),
            ),
            (
                through_a_string(
                    "setmetatable(strings, { __mode = 'v' })",
                    "setmetatable(strings, nil)",
                    1998,
                ),
                format!("tasks.spawn opts must not be {}", behind(WEAK_STRINGS)),
            ),
            (
                through_a_string(
                    "setmetatable(strings, { __mode = 'v' })",
                    "setmetatable(strings, nil)",
                    1999,
                ),
                chain_too_long.clone(),
            ),
            (
                "(function() local handle = {} \
                 return tasks.cancel(setmetatable(handle, { __index = handle })) end)()"
                    .to_owned(),
                chain_too_long,
            ),
        ];
        assert_refused(&vm, cases);
    }

    #[test]
    fn the_tasks_functions_follow_a_read_through_the_guard_of_the_globals() {
        let vm = TestVm::new().shims().build();
        let behind = |weakness: &str| format!("a table whose __index leads to {weakness}");
        let weak = behind(WEAK_TABLE);
        let cases = [
            // The `__index` of the globals is the Engine's guard, which
            // reads the field from the `__index` the author gave them. So
            // the read goes on there: from options that inherit the
            // globals, and from the globals as a handle.
            (
                through_the_globals(
                    "{ __index = setmetatable({ item = {} }, { __mode = 'v' }) }",
                    "tasks.spawn('a', setmetatable({}, { __index = _G }))",
                ),
                format!("tasks.spawn opts must not be {weak}"),
            ),
            // The metatable the author gave the globals loses its fields
            // when it has weak values, and keeps them with weak keys alone.
            (
                through_the_globals(
                    "setmetatable({ __index = { task = 't1' } }, { __mode = 'v' })",
                    "tasks.cancel(_G)",
                ),
                format!("tasks.cancel expects a Task handle or task id, got {WEAK_METATABLE}"),
            ),
            (
                through_the_globals(
                    "setmetatable({ __index = { task = 't1' } }, { __mode = 'v' })",
                    "tasks.cancel(setmetatable({}, { __index = _G }))",
                ),
                format!(
                    "tasks.cancel expects a Task handle or task id, got {}",
                    behind(WEAK_METATABLE)
                ),
            ),
            (
                through_the_globals(
                    "setmetatable({ __index = { task = 5 } }, { __mode = 'k' })",
                    "tasks.cancel(_G)",
                ),
                "tasks.cancel expects a Task handle or task id, got integer".to_owned(),
            ),
            // A function of the author's is called, so the read ends at
            // it: the `__index` of the author's metatable, and that of a
            // table that is not the globals.
            (
                through_the_globals(
                    "{ __index = function(_, key) return key == 'task' and 7 or nil end }",
                    "tasks.cancel(setmetatable({}, { __index = _G }))",
                ),
                "tasks.cancel expects a Task handle or task id, got integer".to_owned(),
            ),
            (
                through_the_globals(
                    "{ __index = setmetatable({ task = 't1' }, { __mode = 'v' }) }",
                    "tasks.cancel(setmetatable({}, { __index = function() return 5 end }))",
                ),
                "tasks.cancel expects a Task handle or task id, got integer".to_owned(),
            ),
            // An `__index` of the author's that is a string leads to the
            // `__index` of the metatable of strings.
            (
                "(function() local strings = getmetatable('') \
                 local kept = strings.__index \
                 strings.__index = setmetatable({ task = 5 }, { __mode = 'v' }) \
                 setmetatable(_G, { __index = 'text' }) \
                 local _, failure = pcall(tasks.cancel, _G) \
                 setmetatable(_G, nil) \
                 strings.__index = kept \
                 error(failure, 0) end)()"
                    .to_owned(),
                format!("tasks.cancel expects a Task handle or task id, got {weak}"),
            ),
            // A way that comes back to the globals goes round through
            // tables that are not weak, and Lua ends the read.
            (
                through_the_globals(
                    "{ __index = setmetatable({}, { __index = _G }) }",
                    "tasks.cancel(_G)",
                ),
                "C stack overflow".to_owned(),
            ),
        ];
        assert_refused(&vm, cases);
    }

    #[test]
    fn the_tasks_functions_follow_the_guard_as_far_as_lua_does() {
        let vm = TestVm::new().shims().build();
        let weak = format!("a table whose __index leads to {WEAK_TABLE}");
        let cases = [
            // Lua calls the guard for the globals 1999 values on, and
            // refuses the read where they are the last value it asks.
            (
                through_the_globals(
                    "{ __index = setmetatable({ task = 't1' }, { __mode = 'v' }) }",
                    &format!("tasks.cancel({})", wrapped("_G", 1999)),
                ),
                format!("tasks.cancel expects a Task handle or task id, got {weak}"),
            ),
            (
                through_the_globals(
                    "{ __index = setmetatable({ task = 't1' }, { __mode = 'v' }) }",
                    &format!("tasks.cancel({})", wrapped("_G", 2000)),
                ),
                "'__index' chain too long; possible loop".to_owned(),
            ),
            // The guard makes a read of its own, which Lua follows 2000
            // values past the `__index` of the author's.
            (
                through_the_globals(
                    &format!("{{ __index = {} }}", chain("{ task = 't1' }", "v", 2000)),
                    "tasks.cancel(setmetatable({}, { __index = _G }))",
                ),
                format!("tasks.cancel expects a Task handle or task id, got {weak}"),
            ),
            (
                through_the_globals(
                    &format!("{{ __index = {} }}", chain("{ task = 't1' }", "v", 2001)),
                    "tasks.cancel(setmetatable({}, { __index = _G }))",
                ),
                "'__index' chain too long; possible loop".to_owned(),
            ),
            // Views that end at globals with no entry are tables on the
            // way as any other: the read goes on through every view to
            // the guard.
            (
                "(function() \
                 local setmetatable, pairs, pcall, error, tasks = setmetatable, pairs, pcall, error, tasks \
                 local globals, saved = _G, {} \
                 for name, value in pairs(globals) do saved[name] = value end \
                 setmetatable(globals, { __index = setmetatable({ task = {} }, { __mode = 'v' }) }) \
                 for name in pairs(saved) do globals[name] = nil end \
                 local handle = globals \
                 for _ = 1, 1000 do \
                 handle = setmetatable({}, { __index = handle, __metatable = false }) \
                 end \
                 local _, failure = pcall(tasks.cancel, handle) \
                 setmetatable(globals, nil) \
                 for name, value in pairs(saved) do globals[name] = value end \
                 error(failure, 0) end)()"
                    .to_owned(),
                format!("tasks.cancel expects a Task handle or task id, got {weak}"),
            ),
        ];
        assert_refused(&vm, cases);
    }

    #[test]
    fn the_shim_functions_call_no_global_that_a_block_replaced() {
        // Each call fails before its first yield, but for the join of one
        // task id, which reads its whole set and fails at the yield. Some
        // name the type of a value through a helper of the chunk that
        // holds `pcall`. A replaced global that a function of either chunk
        // called would run the author's code between the check of a table
        // and the read of it. `pcall`, `xpcall`, and `models.infer` count
        // their arguments.
        let vm = TestVm::new().shims().build();
        let replace = "local called = {}
             for _, name in ipairs({ 'error', 'ipairs', 'pairs', 'select', 'tostring', 'type' }) do
               local real = _G[name]
               _G[name] = function(...) called[#called + 1] = name return real(...) end
             end";
        let called = vm.eval::<String>(&format!(
            "{replace}
             pcall(tasks.join, {{ 't1' }}, {{ timeout = 'soon' }})
             pcall(tasks.join, {{ 't1' }})
             pcall(tasks.spawn, 'a', {{ [5] = 1 }})
             pcall(tasks.cancel, 5)
             pcall(tasks.pending, 1)
             pcall(tasks.receive, 1)
             pcall(tasks.note, 5)
             pcall(tasks.send, 't1', 5)
             pcall(tasks.concurrency, 'x')
             pcall(pcall)
             pcall(xpcall, function() end)
             xpcall(function() end, function() end)
             pcall(models.infer, 'a', 'b')
             return table.concat(called, ' ')"
        ));
        assert_eq!(called, "");
        // An answer that fails with a value that is no error table is made
        // one from the text of the value.
        let asks = block(&format!(
            "{replace}
             local _, failure = pcall(models.infer, 'question')
             return table.concat(called, ' ') .. '|' .. failure.message"
        ));
        let CoroStep::Yielded(thread, _) = vm.start_block_coro(&asks).expect("the block starts")
        else {
            panic!("the block yields its question");
        };
        let ended = vm
            .resume_block_coro(&asks, &thread, (false, "refused by hand"))
            .expect("the block ends");
        let CoroStep::Done(result) = ended else {
            panic!("the block ends at its return");
        };
        assert_eq!(
            result,
            LuaBlockResult::Returned(Some("|refused by hand".to_owned()))
        );
    }

    /// A binding labelled `label`, over the model `model`.
    fn binding(label: &str, model: &str) -> ModelBinding {
        ModelBinding::new(
            label,
            "A general model for tests",
            ModelId::gateway(model).expect("a static model id is valid"),
            ModelInvocation::new(),
            std::num::NonZeroU32::new(8192).expect("8192 is non-zero"),
        )
    }

    /// The label of the handle `value` holds, when it holds one.
    fn handle_label(value: &Value) -> Option<String> {
        match value {
            Value::UserData(userdata) => userdata
                .borrow::<LuaModelHandle>()
                .ok()
                .map(|handle| handle.binding().alias().to_owned()),
            _ => None,
        }
    }

    #[test]
    fn get_selection_returns_the_current_handle_or_nil() {
        let lua = Lua::new();
        let selection = Arc::new(Mutex::new(None));
        let (get, _) = selection_captures(&lua, &selection).expect("the captures build");

        let empty: Value = get.call(()).expect("a read of an empty selection succeeds");
        assert!(matches!(empty, Value::Nil), "no model reads as nil");

        *selection.lock().expect("the selection is not poisoned") = Some(binding("strong", "m2"));
        let current: Value = get.call(()).expect("a read of a held selection succeeds");
        assert_eq!(handle_label(&current).as_deref(), Some("strong"));
    }

    #[test]
    fn set_selection_stores_a_handle_clears_on_nil_and_refuses_anything_else() {
        let lua = Lua::new();
        let selection = Arc::new(Mutex::new(Some(binding("default", "m1"))));
        let (_, set) = selection_captures(&lua, &selection).expect("the captures build");
        let label = || {
            selection
                .lock()
                .expect("the selection is not poisoned")
                .as_ref()
                .map(|held| held.alias().to_owned())
        };

        let handle = lua
            .create_userdata(LuaModelHandle::from_binding(binding("fast", "m3")))
            .expect("a handle builds");
        set.call::<()>(handle).expect("a handle is stored");
        assert_eq!(label().as_deref(), Some("fast"));

        set.call::<()>(Value::Nil)
            .expect("nil clears the selection");
        assert_eq!(label(), None);

        let error = set
            .call::<()>(5)
            .expect_err("a number is neither a handle nor nil");
        assert!(
            error
                .to_string()
                .contains("set_selection takes a model handle or nil, got number"),
            "the refusal names the Lua type: {error}"
        );
        let stranger = lua
            .create_any_userdata(())
            .expect("a userdata that is no handle builds");
        let error = set
            .call::<()>(stranger)
            .expect_err("a userdata that is no handle is refused too");
        assert!(
            error
                .to_string()
                .contains("set_selection takes a model handle or nil, got userdata"),
            "the refusal names the Lua type: {error}"
        );
        assert_eq!(label(), None, "a refused write leaves the selection alone");
    }

    /// What a refusal says of a string that a read asks for a field while
    /// the metatable of strings has weak values.
    const WEAK_STRINGS: &str = "a string, whose metatable is a weak table: the fields the \
                                collector leaves in that metatable are not the same in two runs";

    /// A Lua table with no field of its own, whose `__index` is a weak
    /// table of the mode `mode` that holds `fields`.
    fn inherits(fields: &str, mode: &str) -> String {
        format!(
            "setmetatable({{}}, {{ __index = \
             setmetatable({{ {fields} }}, {{ __mode = '{mode}' }}) }})"
        )
    }

    /// Asserts that each call fails with its refusal, as a `pcall` around
    /// the call catches it.
    fn assert_refused(vm: &BuiltVm, cases: impl IntoIterator<Item = (String, String)>) {
        for (call, refusal) in cases {
            let message = vm.eval::<String>(&format!(
                "local _, failure = pcall(function() return {call} end) return tostring(failure)"
            ));
            assert_eq!(message, refusal, "{call}");
        }
    }

    /// A Lua table with no field of its own, whose `__index` is the table
    /// `table` under a metatable that holds `fields` and whose own
    /// metatable has the mode `mode`.
    fn under(table: &str, fields: &str, mode: &str) -> String {
        format!(
            "setmetatable({{}}, {{ __index = setmetatable({table}, \
             setmetatable({{ {fields} }}, {{ __mode = '{mode}' }})) }})"
        )
    }

    /// A Lua table that reads its fields from the table `inner`, `hops`
    /// tables on.
    fn wrapped(inner: &str, hops: usize) -> String {
        format!(
            "(function() local last = {inner} \
             for _ = 1, {hops} do last = setmetatable({{}}, {{ __index = last }}) end \
             return last end)()"
        )
    }

    /// A `tasks.spawn` with options that read their fields from a table
    /// `hops` tables on whose `__index` is a string, which hands the read
    /// of a field to the `__index` of the metatable of strings. `change`
    /// makes that read look into a weak table, and `undo` puts the
    /// metatable back before the failure is raised again.
    fn through_a_string(change: &str, undo: &str, hops: usize) -> String {
        let opts = wrapped("setmetatable({}, { __index = 'text' })", hops);
        format!(
            "(function() local strings = getmetatable('') \
             local kept = strings.__index \
             {change} \
             local _, failure = pcall(tasks.spawn, 'a', {opts}) \
             {undo} \
             error(failure, 0) end)()"
        )
    }

    /// The call `call` while the globals have the metatable `metatable`,
    /// which is taken off again before the failure is raised again.
    fn through_the_globals(metatable: &str, call: &str) -> String {
        format!(
            "(function() setmetatable(_G, {metatable}) \
             local _, failure = pcall(function() return {call} end) \
             setmetatable(_G, nil) \
             error(failure, 0) end)()"
        )
    }

    /// A Lua table that reads its fields from the table `fields`, a weak
    /// table of the mode `mode`, `hops` tables on.
    fn chain(fields: &str, mode: &str, hops: usize) -> String {
        wrapped(
            &format!("setmetatable({fields}, {{ __mode = '{mode}' }})"),
            hops,
        )
    }

    /// The Lua table `inner` behind `views` views of it, each the view of
    /// the one before.
    fn viewed(inner: &str, views: usize) -> String {
        format!(
            "(function() local last = {inner} \
             for _ = 1, {views} do \
             last = setmetatable({{}}, {{ __index = last, __metatable = false }}) \
             end \
             return last end)()"
        )
    }

    /// A call of `function` with a table whose field comes from a table
    /// with weak values that lacks it, and whether the `__index` function
    /// of that table has run, in front of the failure of the call.
    fn unread(function: &str) -> String {
        format!(
            "(function() local ran = false \
             local way = setmetatable({{}}, {{ __mode = 'v', __index = function() ran = true end }}) \
             local _, failure = pcall({function}, setmetatable({{}}, {{ __index = way }})) \
             error(tostring(ran) .. ' ' .. tostring(failure), 0) end)()"
        )
    }

    /// A `tasks.spawn` with options that are `views` views of a table
    /// whose field comes from a weak table `hops` tables on.
    fn far(views: usize, hops: usize) -> String {
        format!(
            "(function() local opts = setmetatable({{ item = 1 }}, {{ __mode = 'v' }}) \
             for _ = 1, {hops} do opts = setmetatable({{}}, {{ __index = opts }}) end \
             for _ = 1, {views} do \
             opts = setmetatable({{}}, {{ __index = opts, __metatable = false }}) \
             end \
             return tasks.spawn('a', opts) end)()"
        )
    }
}
