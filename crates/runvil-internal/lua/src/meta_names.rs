//! The names of the metatable fields a read asks for, as strings of the
//! VM.
//!
//! `mlua` puts a name given as Rust text on Lua's stack under a protected
//! call when the VM has a memory limit, and a string the VM already holds
//! with none. A read through views asks every table that has a metatable
//! for the same three fields, so [`MetaNames`] makes each name once, at
//! the first metatable asked for it: a walk keeps one for all its tables,
//! and a function installed in a VM keeps one for all its calls.

use std::cell::OnceCell;

use mlua::{Lua, LuaString, Table, Value};

use crate::hardening::{CancelHook, installed};

/// The names one walk, or one installed function, reads metatables by.
/// Every table it reads is of one VM, the `lua` each read is given.
#[derive(Default)]
pub(crate) struct MetaNames {
    mode: OnceCell<LuaString>,
    label: OnceCell<LuaString>,
    index: OnceCell<LuaString>,
    cancel: OnceCell<CancelHook>,
}

impl MetaNames {
    /// The raw `__mode` of `metatable`.
    ///
    /// # Errors
    /// Returns the cancellation error of the instruction hook when the run
    /// is canceled, or the `mlua` error of making the name or of the read.
    pub(crate) fn mode(&self, lua: &Lua, metatable: &Table) -> mlua::Result<Value> {
        self.field(lua, metatable, &self.mode, "__mode")
    }

    /// The raw `__metatable` of `metatable`.
    ///
    /// # Errors
    /// Returns the cancellation error of the instruction hook when the run
    /// is canceled, or the `mlua` error of making the name or of the read.
    pub(crate) fn label(&self, lua: &Lua, metatable: &Table) -> mlua::Result<Value> {
        self.field(lua, metatable, &self.label, "__metatable")
    }

    /// The raw `__index` of `metatable`.
    ///
    /// # Errors
    /// Returns the cancellation error of the instruction hook when the run
    /// is canceled, or the `mlua` error of making the name or of the read.
    pub(crate) fn index(&self, lua: &Lua, metatable: &Table) -> mlua::Result<Value> {
        self.field(lua, metatable, &self.index, "__index")
    }

    /// The raw field `name` of `metatable`, read by the string in `held`,
    /// which is made of `name` when it is not there yet, after a poll of
    /// the cancel flag.
    fn field(
        &self,
        lua: &Lua,
        metatable: &Table,
        held: &OnceCell<LuaString>,
        name: &str,
    ) -> mlua::Result<Value> {
        self.poll(lua)?;
        let name = if let Some(name) = held.get() {
            name
        } else {
            let made = lua.create_string(name)?;
            held.get_or_init(|| made)
        };
        metatable.raw_get(name)
    }

    /// Fails with the error of the instruction hook when the run of `lua`
    /// is canceled.
    ///
    /// The hook runs between two instructions of Lua, so it does not run
    /// inside a Rust callback, and one callback reads many metatables: a
    /// walk one for each table of its value, and a read by key one for
    /// each table on its way. A read of a field that a table lacks takes
    /// time in proportion to the table where a block built the table for
    /// that. So each such read polls the flag first, and a cancel ends
    /// the callback at its next read of a metatable.
    fn poll(&self, lua: &Lua) -> mlua::Result<()> {
        let hook = match self.cancel.get() {
            Some(hook) => hook,
            None => match installed(lua) {
                Some(hook) => self.cancel.get_or_init(|| hook),
                None => return Ok(()),
            },
        };
        hook.poll()
    }
}
