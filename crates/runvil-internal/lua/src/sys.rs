//! The sealed `sys` table that sandboxed author code reads.

use std::sync::{Arc, Mutex};

use mlua::{Lua, LuaSerdeExt, Value};
use serde_json::Value as Json;

use crate::error::{self, Result};
use crate::proxy::{key_text, read_only_proxy};

/// The failure of a poisoned live `sys` slot.
pub(crate) const SYS_LIVE_POISONED: &str = "sys live slot was poisoned";

/// Checks that `sys` is a JSON object, failing with an `Internal` error
/// otherwise.
pub(crate) fn check_sys_object(sys: &Json) -> Result<()> {
    match sys {
        Json::Object(_) => Ok(()),
        other => Err(error::make_internal_error(format!(
            "sys must be a table, got {other}"
        ))),
    }
}

/// Builds a sealed Lua `sys` table backed directly by `sys_live`.
///
/// A [`read_only_proxy`] over the live JSON object: a read of an absent field
/// raises, a present `null` reads as nil, and later in-place updates to
/// `sys_live` (such as `re_seal_sys` or `models.use` updating `sys.model`)
/// are visible through the same table reference without swapping `_G.sys`.
pub(crate) fn seal_sys(lua: &Lua, sys_live: &Arc<Mutex<Json>>) -> Result<mlua::Table> {
    {
        let guard = sys_live
            .lock()
            .map_err(|_| error::make_internal_error(SYS_LIVE_POISONED))?;
        check_sys_object(&guard)?;
    }

    let live = Arc::clone(sys_live);
    let index = lua
        .create_function(move |lua, (_table, key): (Value, Value)| {
            let Value::String(name) = key else {
                return Err(mlua::Error::runtime(
                    "sys fields must be accessed by string key".to_owned(),
                ));
            };
            let guard = live.lock().map_err(|_| {
                mlua::Error::external(error::make_internal_error(SYS_LIVE_POISONED))
            })?;
            let Some(map) = guard.as_object() else {
                return Err(mlua::Error::external(error::make_internal_error(format!(
                    "sys must be a table, got {}",
                    *guard
                ))));
            };
            let entry = match name.to_str() {
                Ok(field) => map.get(&*field),
                Err(_) => None,
            };
            match entry {
                None => Err(mlua::Error::runtime(format!(
                    "unknown sys field '{}'",
                    name.to_string_lossy()
                ))),
                Some(Json::Null) => Ok(Value::Nil),
                Some(value) => lua.to_value(value),
            }
        })
        .map_err(error::make_lua_error)?;

    read_only_proxy(
        lua,
        Value::Function(index),
        |key| format!("sys is read-only; cannot set '{}'", key_text(key)),
        "sys is sealed",
    )
    .map_err(error::make_lua_error)
}
