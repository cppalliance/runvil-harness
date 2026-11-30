//! Section VM setup after Engine injection: the persistent Engine globals,
//! the control globals and yield shims, `require`, and the `sys` and
//! `prose` globals.

use std::num::NonZeroU32;
use std::sync::Arc;
use std::sync::atomic::Ordering;

use mlua::Value;
use runvil_types::emitter::Emitter;
use serde_json::Value as Json;

use super::{JUMP_SLOT_POISONED, SectionVm};
use crate::coro::install_shims;
use crate::engine_globals::install_log;
#[cfg(test)]
use crate::error::Error;
use crate::error::{self, Result};
use crate::hardening::set_global_function;
use crate::prose::ProseState;
use crate::section::{Library, LibraryKey, SectionRead, resolve_section_target};
use crate::sys::{SYS_LIVE_POISONED, seal_sys};
#[cfg(test)]
use crate::var::var_to_json;

impl SectionVm {
    /// Installs `log`, `json`, and `markdown` as persistent globals for the
    /// section's whole lifecycle.
    ///
    /// Called once after Engine injection.
    /// The `log` closure captures an owned section name, a clone of the
    /// emitter, and Arc clones of the log budget counters, so it stays
    /// valid across every chunk this VM runs.
    ///
    /// # Errors
    /// Returns a `LuaRuntime` failure if the globals cannot be installed.
    pub fn install_engine_globals(&self, emitter: &Emitter, section: &str) -> Result<()> {
        install_log(
            &self.lua,
            emitter,
            section,
            &self.log_budget,
            &self.log_byte_budget,
        )?;
        crate::json::install(&self.lua)?;
        crate::markdown::install(&self.lua)
    }

    /// Installs `call`, `jump`, and the `prompt` reads (`prompt.section`
    /// and `prompt.section_or`) as persistent globals for the section's
    /// whole lifecycle.
    ///
    /// Test-only: production installs `jump` and the `prompt` reads through
    /// [`install_control_globals`](Self::install_control_globals)
    /// and `call` as a yield shim. The
    /// callbacks own their run context, so the closures stay valid across
    /// every chunk this VM runs. The `jump`
    /// closure captures a clone of the VM's jump slot; the slot is reset
    /// before each chunk and read after it by the control-run path. The
    /// `call` closure snapshots this VM's `var` at call time (reading the
    /// hidden data table through the in-scope `&Lua`) and hands the JSON to
    /// its callback beside the target and the `args` value as the author
    /// wrote them, so a contained chain seeds from a clone and its writes
    /// never reach this VM.
    ///
    /// # Errors
    /// Returns a `LuaRuntime` failure if any global cannot be installed.
    #[cfg(test)]
    pub(crate) fn install_test_control_globals<E, R>(&self, call_callback: E, read: R) -> Result<()>
    where
        E: Fn(Value, Value, Json) -> std::result::Result<String, Error> + Send + 'static,
        R: Fn(String, Option<LibraryKey>) -> std::result::Result<SectionRead, Error>
            + Send
            + Sync
            + 'static,
    {
        let globals = self.lua.globals();
        let call_fn = self
            .lua
            .create_function(move |lua, (target, args): (Value, Value)| {
                let var = var_to_json(lua).map_err(mlua::Error::external)?;
                call_callback(target, args, var).map_err(mlua::Error::external)
            })
            .map_err(error::make_lua_error)?;
        set_global_function(&self.lua, "call", &call_fn).map_err(error::make_lua_error)?;
        self.install_jump_global()?;
        self.install_prompt_table(&globals, read)
    }

    /// Installs the control surface: `jump` and the `prompt` reads as Rust
    /// callbacks (none suspends). `read` looks up the section a path
    /// names, starting from the library whose code made the read or, when
    /// a section's own code did, from that section. A path it refuses is
    /// its error, raised at the call.
    ///
    /// The suspending calls are the yield shims
    /// [`install_coro_shims`](Self::install_coro_shims) installs, the
    /// `store` calls among them.
    ///
    /// # Errors
    /// Returns a `LuaRuntime` failure if any global cannot be installed.
    pub fn install_control_globals<R, E>(&self, read: R) -> Result<()>
    where
        R: Fn(String, Option<LibraryKey>) -> std::result::Result<SectionRead, E>
            + Send
            + Sync
            + 'static,
        E: std::error::Error + Send + Sync + 'static,
    {
        self.install_jump_global()?;
        self.install_prompt_table(&self.lua.globals(), read)
    }

    /// Installs the coroutine yield shims (`models.infer`, `models.loop`,
    /// `models.compact`, `call`, `execute`, `tasks.fanout`, `tools.call`,
    /// the `tasks` namespace, and the `store` table) through
    /// `install_shims`, which also puts `models.loop` and `models.compact`
    /// on the `models` table.
    /// `max_tool_iterations` is the run's resolved round cap, which every
    /// `models.loop` call on this VM spends. The `tasks.fanout` shim reads
    /// and writes the chain's current model through captures over the
    /// selection injection received.
    ///
    /// # Errors
    /// Returns a `LuaRuntime` failure if the shim install fails.
    pub fn install_coro_shims(&mut self, max_tool_iterations: usize) -> Result<()> {
        install_shims(
            &self.lua,
            max_tool_iterations,
            &self.state.selection,
            &self.adhoc_handler_depth,
            &self.loop_running,
            &self.cancel_hook,
        )
    }

    /// Installs Runvil's `require` as a persistent global.
    ///
    /// `resolver` finds a library from the section path as written. A
    /// path that is malformed, or that names no section, is the
    /// resolver's error, raised at the call. Each first load reports
    /// through a clone of `emitter` under `section`, and `jump` refuses
    /// while any library loads.
    ///
    /// While a library block runs, its `prose` is its own: a lazy read of
    /// the block's prose template, rendered at most once through `render`
    /// with the template, the prompt line it starts on, and the same
    /// [`ProseState`] snapshot that
    /// [`install_lazy_prose`](Self::install_lazy_prose)'s render takes, read
    /// from the caller's environment. The caller's `prose`, memo included,
    /// comes back when the block ends, however it ends. A failure anywhere
    /// in library code maps to the library block's location and prompt
    /// line.
    ///
    /// # Errors
    /// Returns a `LuaRuntime` failure if the loader cannot install.
    pub fn install_require<R, L, E, P>(
        &self,
        resolver: R,
        loader: L,
        render: P,
        emitter: &Emitter,
        section: &str,
    ) -> Result<()>
    where
        R: Fn(String) -> std::result::Result<(LibraryKey, String), E> + Send + Sync + 'static,
        L: Fn(&LibraryKey) -> std::result::Result<Library, E> + Send + Sync + 'static,
        E: std::error::Error + Send + Sync + 'static,
        P: Fn(&str, Option<NonZeroU32>, ProseState<'_>) -> mlua::Result<String>
            + Send
            + Sync
            + 'static,
    {
        crate::require::install(
            &self.lua,
            resolver,
            loader,
            render,
            emitter,
            section,
            &crate::require::VmShare {
                depth: &self.library_load_depth,
                sys_live: &self.state.sys_live,
                programs: &self.library_programs,
            },
        )
    }

    fn install_jump_global(&self) -> Result<()> {
        let jump_slot = Arc::clone(&self.jump_slot);
        let adhoc_handler_depth = Arc::clone(&self.adhoc_handler_depth);
        let library_load_depth = Arc::clone(&self.library_load_depth);
        let jump_fn = self
            .lua
            .create_function(move |lua, target: Value| -> mlua::Result<()> {
                if adhoc_handler_depth.load(Ordering::Relaxed) > 0 {
                    return Err(mlua::Error::external(
                        "jump is unavailable inside an adhoc tool handler: return a value from \
                         the handler and call jump from the block after the tool call returns",
                    ));
                }
                if library_load_depth.load(Ordering::Relaxed) > 0 {
                    return Err(mlua::Error::external(
                        "jump is unavailable while a library loads: return a value from the \
                         library and call jump from the section after require returns",
                    ));
                }
                let path = resolve_section_target(target)?;
                let line = error::author_line(lua);
                let mut slot = jump_slot.lock().map_err(|_| {
                    mlua::Error::external(error::make_internal_error(JUMP_SLOT_POISONED))
                })?;
                *slot = Some((path, line));
                Err(mlua::Error::external("jump transfer"))
            })
            .map_err(error::make_lua_error)?;
        set_global_function(&self.lua, "jump", &jump_fn).map_err(error::make_lua_error)
    }

    /// Installs the `prompt` table over `read` (see
    /// [`prompt_reads`](crate::prompt_reads)).
    fn install_prompt_table<R, E>(&self, globals: &mlua::Table, read: R) -> Result<()>
    where
        R: Fn(String, Option<LibraryKey>) -> std::result::Result<SectionRead, E>
            + Send
            + Sync
            + 'static,
        E: std::error::Error + Send + Sync + 'static,
    {
        crate::prompt_reads::install(&self.lua, globals, read)
    }
    /// Replaces the sealed Lua `sys` global at the section entry's first
    /// tool call, to expose `sys.model` once the section's current model is
    /// fixed.
    ///
    /// # Errors
    /// Returns an `Internal` failure if the live slot is poisoned, or the
    /// install failure if the sealed table cannot be installed.
    pub fn re_seal_sys(&self, sys: &Json) -> Result<()> {
        let globals = self.lua.globals();
        let sys_table = seal_sys(&self.lua, sys)?;
        globals
            .raw_set("sys", sys_table)
            .map_err(error::make_lua_error)?;
        let mut live = self
            .state
            .sys_live
            .lock()
            .map_err(|_| error::make_internal_error(SYS_LIVE_POISONED))?;
        *live = sys.clone();
        Ok(())
    }

    /// Installs the pending Markdown buffer as this VM's fresh read-only
    /// lazy `prose` global, replacing any previous pair's render.
    ///
    /// The executor calls this before each Lua coroutine starts. `render`
    /// runs at most once, on the first runtime read of `prose`, with the
    /// section state snapshot ([`ProseState`]); its result is memoized for
    /// later reads. Assigning to `prose` raises, and `{{ prose }}` inside
    /// the template is rejected as recursive.
    ///
    /// # Errors
    /// Returns a `LuaRuntime` failure if the read cannot be built or the `_G` guard
    /// cannot record it.
    pub fn install_lazy_prose<F>(&self, render: F) -> Result<()>
    where
        F: Fn(ProseState<'_>) -> mlua::Result<String> + Send + Sync + 'static,
    {
        crate::prose::swap(&self.lua, &self.state.sys_live, render).map(drop)
    }
}
