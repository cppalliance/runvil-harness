//! The persistent `log` and `untrusted` Engine globals every section VM
//! gets. Each is installed once per section and stays valid across every
//! chunk the VM runs; the other Engine globals, `store` among them,
//! install from their own modules.

use std::sync::Arc;
use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering};

use mlua::{Lua, MultiValue, Value};
use runvil_types::emitter::Emitter;
use runvil_types::untrusted::GuardNonce;

use crate::error::{self, QuotaResource, Result, make_lua_quota_error};
use crate::hardening::set_global_function;

/// Maximum number of Unicode scalar values accepted by `log`.
pub(crate) const LUA_LOG_CHARACTER_LIMIT: usize = 256;

/// Runs the persistent per-section `log(message)` Engine function.
fn log_checkpoint(
    emitter: &Emitter,
    section: &str,
    log_budget: &AtomicU32,
    log_byte_budget: &AtomicUsize,
    arguments: MultiValue,
) -> mlua::Result<()> {
    if arguments.len() != 1 {
        return Err(mlua::Error::external("log expects exactly one argument"));
    }
    // Spend one unit of the per-VM log budget before doing any work; an
    // exhausted budget refuses further checkpoints.
    if log_budget
        .try_update(Ordering::Relaxed, Ordering::Relaxed, |n| n.checked_sub(1))
        .is_err()
    {
        return Err(mlua::Error::external(make_lua_quota_error(
            QuotaResource::LogEvent,
        )));
    }
    let Some(Value::String(message)) = arguments.into_iter().next() else {
        return Err(mlua::Error::external("log message must be a UTF-8 string"));
    };
    let message = message
        .to_str()
        .map_err(|_| mlua::Error::external("log message must be a UTF-8 string"))?;
    if message.chars().count() > LUA_LOG_CHARACTER_LIMIT {
        return Err(mlua::Error::external(format!(
            "log message must be at most {LUA_LOG_CHARACTER_LIMIT} characters"
        )));
    }
    if message.chars().any(is_log_line_break_or_control) {
        return Err(mlua::Error::external(
            "log message must not contain newline or control characters",
        ));
    }
    // The per-message ceiling counts characters and a character can take
    // four bytes, so the total bytes are bounded too: 256 for each budgeted
    // event.
    if log_byte_budget
        .try_update(Ordering::Relaxed, Ordering::Relaxed, |remaining| {
            remaining.checked_sub(message.len())
        })
        .is_err()
    {
        return Err(mlua::Error::external(make_lua_quota_error(
            QuotaResource::LogByte,
        )));
    }
    emitter.lua(section, &message);
    Ok(())
}

/// Installs `log`. The closure captures owned strings and Arc clones, so it
/// outlives any single chunk.
pub(crate) fn install_log(
    lua: &Lua,
    emitter: &Emitter,
    section: &str,
    log_budget: &Arc<AtomicU32>,
    log_byte_budget: &Arc<AtomicUsize>,
) -> Result<()> {
    let section = section.to_owned();
    let emitter = emitter.clone();
    let log_budget = Arc::clone(log_budget);
    let log_byte_budget = Arc::clone(log_byte_budget);
    let log = lua
        .create_function(move |_, arguments: MultiValue| {
            log_checkpoint(&emitter, &section, &log_budget, &log_byte_budget, arguments)
        })
        .map_err(error::make_lua_error)?;
    set_global_function(lua, "log", &log).map_err(error::make_lua_error)
}

fn is_log_line_break_or_control(character: char) -> bool {
    character.is_control() || matches!(character, '\u{2028}' | '\u{2029}')
}

/// Installs `untrusted(s)`. Every wrap the VM performs shares one owned
/// clone of the run's nonce, a string that is not UTF-8 is refused in the
/// Engine's words, and a value that is neither a string nor a number
/// fails with the argument error that mlua gives a `String` parameter.
pub(crate) fn install_untrusted(lua: &Lua, nonce: &GuardNonce) -> Result<()> {
    let nonce = nonce.clone();
    let untrusted = lua
        .create_function(move |lua, text: Value| {
            Ok(nonce.wrap(&error::text_argument(lua, text, "untrusted text")?))
        })
        .map_err(error::make_lua_error)?;
    set_global_function(lua, "untrusted", &untrusted).map_err(error::make_lua_error)
}
