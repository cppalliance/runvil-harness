//! The persistent `log` and `untrusted` Engine globals every section VM
//! gets. Each is installed once per section and stays valid across every
//! chunk the VM runs; the other Engine globals, `store` among them,
//! install from their own modules.

use mlua::{Lua, MultiValue, Value};
use runvil_types::emitter::Emitter;
use runvil_types::untrusted::GuardNonce;

use crate::error::{self, Result};
use crate::hardening::set_global_function;

/// Runs the persistent per-section `log(message)` Engine function.
fn log_checkpoint(emitter: &Emitter, section: &str, arguments: MultiValue) -> mlua::Result<()> {
    if arguments.len() != 1 {
        return Err(mlua::Error::external("log expects exactly one argument"));
    }
    let Some(Value::String(message)) = arguments.into_iter().next() else {
        return Err(mlua::Error::external("log message must be a UTF-8 string"));
    };
    let message = message
        .to_str()
        .map_err(|_| mlua::Error::external("log message must be a UTF-8 string"))?;
    emitter.lua(section, &message);
    Ok(())
}

/// Installs `log`. The closure captures owned strings and an emitter clone,
/// so it outlives any single chunk.
pub(crate) fn install_log(lua: &Lua, emitter: &Emitter, section: &str) -> Result<()> {
    let section = section.to_owned();
    let emitter = emitter.clone();
    let log = lua
        .create_function(move |_, arguments: MultiValue| {
            log_checkpoint(&emitter, &section, arguments)
        })
        .map_err(error::make_lua_error)?;
    set_global_function(lua, "log", &log).map_err(error::make_lua_error)
}

/// Installs `untrusted(s)`. Every wrap the VM performs shares one owned
/// clone of the run's nonce, and a non-string argument fails through mlua's
/// automatic type error.
pub(crate) fn install_untrusted(lua: &Lua, nonce: &GuardNonce) -> Result<()> {
    let nonce = nonce.clone();
    let untrusted = lua
        .create_function(move |_, s: mlua::BorrowedStr| Ok(nonce.wrap(&s)))
        .map_err(error::make_lua_error)?;
    set_global_function(lua, "untrusted", &untrusted).map_err(error::make_lua_error)
}
