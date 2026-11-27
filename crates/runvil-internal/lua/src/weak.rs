//! The tables a read refuses because they are weak.
//!
//! Lua's collector takes an entry out of a weak table once nothing else
//! uses the entry's key or value, and when it runs follows no input of
//! the run. So what a read finds in a weak table, or in a table whose
//! metatable has weak values, differs from one run to the next, and each
//! read that must give the same result in two runs refuses both.
//! [`is_weak`] and [`weakness_of`] tell such a table, [`refuse_weak`]
//! refuses one, and the constants are the words a refusal says of it.
//! [`ModeBudget`] counts the bytes of `__mode` that one call scans and
//! the tables that it follows its reads through, and gives the words for
//! a table that is refused for the number of either.
//!
//! A read of one field by its key looks into more tables than the one it
//! is written for: Lua asks the `__index` of the metatable for a field
//! that the table lacks, and that of the next table for one that it lacks
//! too. [`fallback_weakness`] tells a table on that way that loses the
//! field, which is one with weak values, and [`field_weakness`] asks the
//! table that the read is written for too.

use std::collections::HashSet;
use std::ffi::c_void;
use std::ops::ControlFlow;

use mlua::{Lua, Table, Value};

use crate::globals::{AuthorIndex, author_index, is_globals};
use crate::meta_names::MetaNames;
use crate::stdlib::strings_metatable;
use crate::walk_budget::{TooLarge, WalkBudget};

/// What a refusal says of a weak table, after the words that name the
/// table.
pub(crate) const WEAK_TABLE: &str = "a weak table, one whose metatable sets __mode: the entries the \
                                     collector leaves in it are not the same in two runs";

/// Whether `table` is weak: its metatable has a `__mode` that is a string
/// with `k` or `v` in it before its first zero byte, which is how Lua reads
/// the field. Lua reads it each time it collects, so a table can become
/// weak after it has its metatable.
///
/// A walk that keeps no reference to each entry refuses a weak table.
/// Lua's collector takes an entry out of one once nothing else uses the
/// entry's key or value, whichever the mode names. Such a walk writes to
/// Lua's heap as it reads, and the collector can run at each write: it
/// then takes the entries the walk has not read yet, and keeps the one
/// Rust holds. Which entries those are follows Lua's own order, which
/// differs from one VM to the next, so what the walk found would too.
///
/// # Errors
/// Returns the `mlua` error of the metatable read, which is the
/// cancellation error under a set cancel flag.
pub(crate) fn is_weak(lua: &Lua, table: &Table) -> mlua::Result<bool> {
    match table.metatable() {
        Some(metatable) => Ok(scan(&MetaNames::default().mode(lua, &metatable)?, true).0),
        None => Ok(false),
    }
}

/// What a refusal says of a table whose metatable is a table with weak
/// values, after the words that name the table.
pub(crate) const WEAK_METATABLE: &str = "a table whose metatable is a weak table: the fields the \
                                         collector leaves in that metatable are not the same in \
                                         two runs";

/// Why a read must look at neither the entries of a table with the
/// metatable `metatable` nor the fields of `metatable`, as a refusal
/// words it, or `None` when it can read both: [`WEAK_TABLE`] for a
/// metatable that makes its table weak, and [`WEAK_METATABLE`] for one
/// that loses fields itself, as [`loses_fields`] tells.
///
/// The fields of a metatable are its entries, so the collector takes them
/// out of one with weak values: an `__index` or a `__len` is there in one
/// run and gone in the next. A read that asks a metatable what its table
/// is, a view or a list with a length of its own, asks this first.
///
/// The answer is the same in every run, whatever else is weak: it comes
/// from a `__mode`, which counts only when it is a string, and the
/// collector takes no string out of a weak table.
///
/// `scanned` runs once for each metatable the answer asks for a
/// `__mode`, with the bytes [`scan`] looked at. A caller that asks
/// about many tables in one Rust call, or about one table many times,
/// counts them against a budget: a `__mode` can be as long as the Lua
/// heap allows, and every table can share one. Such a caller asks every
/// metatable by the one name `names` keeps, where [`is_weak`] makes the
/// name anew for its one table.
///
/// # Errors
/// Returns the failure of `scanned`, or the `mlua` error of a metatable
/// read.
pub(crate) fn weakness_of(
    lua: &Lua,
    names: &MetaNames,
    metatable: &Table,
    mut scanned: impl FnMut(usize) -> mlua::Result<()>,
) -> mlua::Result<Option<&'static str>> {
    let (weak, bytes) = scan(&names.mode(lua, metatable)?, true);
    scanned(bytes)?;
    if weak {
        return Ok(Some(WEAK_TABLE));
    }
    let Some(above) = metatable.metatable() else {
        return Ok(None);
    };
    Ok(loses_fields(lua, names, &above, &mut scanned)?.then_some(WEAK_METATABLE))
}

/// Whether the collector takes fields out of a table whose metatable is
/// `metatable`: `metatable` has a `__mode` that is a string with a `v` in
/// it before its first zero byte. A field is an entry that a read finds
/// by a key that is a string or a number.
///
/// A `k` alone takes none: the collector takes no entry whose key is a
/// string or a number out of a table with weak keys, and keeps the value
/// of each such entry. So a read of one field finds the same in every run
/// in a table that is weak by its keys alone, where a read of all the
/// entries, which [`is_weak`] is for, does not. Lua and the Engine read a
/// metatable by the names of its fields, and the Engine follows a read by
/// key past the table it is given for a key that is a string or a whole
/// number.
///
/// `scanned` runs once, with the bytes of the `__mode` that the answer
/// took, and the `__mode` is asked by the one name `names` keeps.
///
/// # Errors
/// Returns the failure of `scanned`, or the `mlua` error of the read.
pub(crate) fn loses_fields(
    lua: &Lua,
    names: &MetaNames,
    metatable: &Table,
    mut scanned: impl FnMut(usize) -> mlua::Result<()>,
) -> mlua::Result<bool> {
    let (weak, bytes) = scan(&names.mode(lua, metatable)?, false);
    scanned(bytes)?;
    Ok(weak)
}

/// What a refusal says of `table`, after the words that name it, when the
/// read of `table[key]` looks into a table past `table` that it must not
/// look into, or `None` when it meets none: the way to that table, and
/// the words for it, [`WEAK_TABLE`] for a table that loses fields, as
/// [`loses_fields`] tells, and [`WEAK_METATABLE`] for a table that lacks
/// the field under a metatable that loses them. Past `budget`, the words
/// are those `budget` gives. `key` is a string or a number.
///
/// The read is the one Lua makes for `table[key]` (`luaV_finishget` in
/// `lvm.c`), followed here with no call into Lua. A table that holds the
/// field ends it. A table that lacks the field hands the read to the
/// `__index` of its metatable: a table is asked next, a function is
/// called, and with no `__index` the read ends with nil. A string hands
/// it to the `__index` of the one metatable all strings share. Any other
/// value is a userdata, whose `__index` is the Engine's own, or a value
/// that Lua refuses to index.
///
/// A function ends the way, since what it reads is the author's own
/// read, with one exception. The `__index` of the globals is the
/// Engine's guard, which reads a global that the globals lack from the
/// `__index` of the metatable the author gave them, as Lua reads a
/// field. So the way goes on there, as [`author_index`] tells: `table`
/// can be the globals, and any table can have them as its `__index`.
/// The guard makes a read of its own, so Lua follows it as far again.
///
/// The way ends where it comes to a value a second time: from there it
/// goes round through values that it has asked, as Lua's read does
/// until Lua gives it up. So each value is asked once, where Lua goes
/// round a loop [`INDEX_CHAIN`] times: a look for a field that a table
/// lacks can take time in proportion to the table.
///
/// The caller has asked [`weakness_of`] about `table` itself, and makes
/// the read next, with no code of the author between the two. Each table
/// past it is asked whether it loses fields before the read looks for
/// the field in it: one with weak values can hold the field in one run
/// and lack it in the next, and one with weak keys alone holds it in
/// both. The check does not look at what the field holds, so it refuses
/// a table with weak values for a field that is a string, a number, or
/// a boolean too, which the collector leaves.
/// A table that holds the field ends the read, and Lua asks its
/// metatable for nothing. A table that lacks the field is asked whether
/// its metatable loses fields before the read takes the `__index` of
/// that metatable. So the way up to a refusal is through tables and
/// fields that the collector leaves alone, and it is the same in every
/// run.
///
/// Lua gives up the read [`INDEX_CHAIN`] values past the table it is
/// written for. It looks for the field in the last of them and asks that
/// one for no `__index`, so the way ends there, whatever the value is.
///
/// A view past `table` is a table as any other on the way: it lacks the
/// field and hands the read to its `__index`, and it is one of those
/// values. A read of one field asks no table past the first whether it
/// is a view.
///
/// Each table on the way costs `budget` what [`Spent::Table`] does. A
/// caller that reads many fields in one Rust call asks this for each, and
/// every read can go the same way, so it counts them all against one
/// budget.
///
/// # Errors
/// Returns the `mlua` error of a read of a table, of a metatable, or of
/// the registry.
pub(crate) fn fallback_weakness(
    lua: &Lua,
    names: &MetaNames,
    table: &Table,
    key: &Value,
    budget: &mut ModeBudget<'_>,
) -> mlua::Result<Option<String>> {
    if !table.raw_get::<Value>(key)?.is_nil() {
        return Ok(None);
    }
    absent_weakness(lua, names, table, key, budget)
}

/// What [`fallback_weakness`] gives, for a caller that has looked for the
/// field in `table` itself and found none, with no code of the author
/// since: the way starts at the metatable of `table`, and `table` is not
/// asked for the field a second time.
///
/// # Errors
/// Returns what [`fallback_weakness`] does.
pub(crate) fn absent_weakness(
    lua: &Lua,
    names: &MetaNames,
    table: &Table,
    key: &Value,
    budget: &mut ModeBudget<'_>,
) -> mlua::Result<Option<String>> {
    let met = budget.counting(|spend| {
        let mut read = FieldRead {
            lua,
            names,
            key,
            spend,
            left: INDEX_CHAIN,
            met: HashSet::from([table.to_pointer()]),
        };
        let Some(metatable) = table.metatable() else {
            return Ok(None);
        };
        Ok(match read.index_of(table, &metatable)? {
            ControlFlow::Break(weakness) => weakness.map(str::to_owned),
            ControlFlow::Continue(index) => read
                .weak_behind(index)?
                .map(|weakness| format!("a table whose __index leads to {weakness}")),
        })
    })?;
    Ok(met.unwrap_or_else(Some))
}

/// What a refusal says of `table`, after the words that name it, when the
/// read of `table[key]` that Lua makes, metamethods included, is one the
/// Engine must not make, or `None` when it can: the words of
/// [`weakness_of`] for `table` itself, and those of [`fallback_weakness`]
/// for a table that the read looks into past it. One [`ModeBudget`]
/// counts the scans of both and the tables past `table`.
///
/// `table` is asked what a table handed to the Engine is asked: a weak
/// one is refused whichever its mode names, and so is one whose
/// metatable has weak values, whether it holds the field or not. Past
/// it the read is followed as Lua makes it.
///
/// The caller makes the read next, with no code of the author between
/// the two.
///
/// # Errors
/// Returns the failure of reading a table, a metatable, or the registry.
pub(crate) fn field_weakness(
    lua: &Lua,
    names: &MetaNames,
    table: &Table,
    key: &Value,
) -> mlua::Result<Option<String>> {
    let mut budget = ModeBudget::new(lua);
    if let Some(metatable) = table.metatable() {
        let weakness = budget.counting(|spend| {
            weakness_of(lua, names, &metatable, |bytes| spend(Spent::Mode(bytes)))
        })?;
        match weakness {
            Ok(None) => {}
            Ok(Some(weakness)) => return Ok(Some(weakness.to_owned())),
            Err(refusal) => return Ok(Some(refusal)),
        }
    }
    fallback_weakness(lua, names, table, key, &mut budget)
}

/// What one Rust call may spend to tell the weak tables that its reads
/// would look into, as much as one walk of a value on the VM: as many
/// bytes of `__mode` scanned as the byte budget, which is the memory
/// limit, and as many tables followed on the way of a read by key as the
/// budget has values.
///
/// The instruction hook runs inside one Rust call only in a Lua function
/// that the call runs, and the work of the call can be far more than the
/// Lua heap holds: many tables can share one `__mode`, and a call that
/// reads many fields follows the way of each anew, through tables that
/// all of them can share.
///
/// The budget is made at the first table followed or `__mode` that has
/// bytes, so a call that meets neither pays for no budget.
pub(crate) struct ModeBudget<'lua> {
    lua: &'lua Lua,
    left: Option<WalkBudget>,
}

impl<'lua> ModeBudget<'lua> {
    /// The budget of one call in `lua`.
    pub(crate) fn new(lua: &'lua Lua) -> Self {
        Self { lua, left: None }
    }

    /// Counts what a read spent.
    ///
    /// # Errors
    /// Past the budget, returns what a refusal says of the table, after
    /// the words that name the table: for a scan, the bytes the call
    /// came to with it and the most that one call scans, and for a table
    /// followed, the most of them that one call follows.
    pub(crate) fn spend(&mut self, spent: Spent) -> Result<(), String> {
        if spent == Spent::Mode(0) {
            return Ok(());
        }
        let left = self
            .left
            .get_or_insert_with(|| WalkBudget::for_vm(self.lua));
        match spent {
            Spent::Table => left.charge_node().map_err(|TooLarge| {
                let limit = WalkBudget::for_vm(self.lua).values();
                format!(
                    "a table whose __index chain is followed through more than {limit} tables: \
                     one call follows at most {limit}"
                )
            }),
            Spent::Mode(bytes) => left.charge_bytes(bytes).map_err(|TooLarge| {
                let limit = WalkBudget::for_vm(self.lua).bytes();
                let scanned = limit.saturating_sub(left.bytes()).saturating_add(bytes);
                format!(
                    "a table with {scanned} bytes of __mode to scan: one call scans at most \
                     {limit} bytes"
                )
            }),
        }
    }

    /// Runs `read`, which reports what it spends to the function it is
    /// given, and counts that. Past the budget, the inner `Err` holds the
    /// words of [`spend`](Self::spend), and `read` has ended there.
    ///
    /// # Errors
    /// Returns the failure of `read` that is nothing spent past the
    /// budget.
    pub(crate) fn counting<T>(
        &mut self,
        read: impl FnOnce(&mut dyn FnMut(Spent) -> mlua::Result<()>) -> mlua::Result<T>,
    ) -> mlua::Result<Result<T, String>> {
        let mut past_budget = None;
        let read = read(&mut |spent| {
            self.spend(spent).map_err(|refusal| {
                past_budget = Some(refusal.clone());
                mlua::Error::external(refusal)
            })
        });
        match past_budget {
            Some(refusal) => Ok(Err(refusal)),
            None => read.map(Ok),
        }
    }
}

/// What a read spends of the [`ModeBudget`] of its call.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Spent {
    /// One table that the read of a field goes on to, past the table it
    /// is written for.
    Table,
    /// This many bytes of a `__mode`, which the read looked at to tell
    /// whether a table is weak, as [`weakness_of`] reports them.
    Mode(usize),
}

/// Refuses a weak `table`, which the words `what` name, as in
/// `models.use options must not be`.
///
/// # Errors
/// Returns that refusal, or the `mlua` error of the metatable read.
pub(crate) fn refuse_weak(lua: &Lua, table: &Table, what: &str) -> mlua::Result<()> {
    if is_weak(lua, table)? {
        return Err(mlua::Error::external(format!("{what} {WEAK_TABLE}")));
    }
    Ok(())
}

/// How many times Lua goes on from one value to its `__index` in the read
/// of one field, before it refuses the read with `'__index' chain too long;
/// possible loop`: `MAXTAGLOOP` in Lua's `lvm.c`.
const INDEX_CHAIN: usize = 2000;

/// What a refusal says of a string that a read asks for a field, after the
/// words that name the way to it, when the metatable of strings is a weak
/// table.
const WEAK_STRINGS: &str = "a string, whose metatable is a weak table: the fields the collector \
                            leaves in that metatable are not the same in two runs";

/// The read of one field by its key that [`fallback_weakness`] follows.
struct FieldRead<'a> {
    lua: &'a Lua,
    names: &'a MetaNames,
    key: &'a Value,
    /// Counts each table the read goes on to and each scan of a `__mode`.
    spend: &'a mut dyn FnMut(Spent) -> mlua::Result<()>,
    /// How many more values Lua asks before it gives the read up. At 0
    /// the value in hand is the last: Lua looks for the field in it and
    /// asks it for no `__index`.
    left: usize,
    /// The values the read has asked, by their addresses: the table it
    /// is written for, and each table and string past it.
    met: HashSet<*const c_void>,
}

impl FieldRead<'_> {
    /// What a refusal says of the first table the read must not look
    /// into, among the values Lua asks from `asked` on.
    fn weak_behind(&mut self, mut asked: Value) -> mlua::Result<Option<&'static str>> {
        while self.left > 0 {
            self.left -= 1;
            if !self.met.insert(asked.to_pointer()) {
                return Ok(None);
            }
            let lua = self.lua;
            let names = self.names;
            asked = match &asked {
                Value::Table(table) => {
                    (self.spend)(Spent::Table)?;
                    let metatable = table.metatable();
                    let scanned = |bytes| (self.spend)(Spent::Mode(bytes));
                    if let Some(metatable) = &metatable
                        && loses_fields(lua, names, metatable, scanned)?
                    {
                        return Ok(Some(WEAK_TABLE));
                    }
                    let Some(metatable) = self.asked_after(table, metatable)? else {
                        return Ok(None);
                    };
                    let scanned = |bytes| (self.spend)(Spent::Mode(bytes));
                    if let Some(above) = metatable.metatable()
                        && loses_fields(lua, names, &above, scanned)?
                    {
                        return Ok(Some(WEAK_METATABLE));
                    }
                    match self.index_of(table, &metatable)? {
                        ControlFlow::Break(weakness) => return Ok(weakness),
                        ControlFlow::Continue(index) => index,
                    }
                }
                Value::String(_) => {
                    if self.left == 0 {
                        return Ok(None);
                    }
                    let Some(strings) = strings_metatable(lua)? else {
                        return Ok(None);
                    };
                    let scanned = |bytes| (self.spend)(Spent::Mode(bytes));
                    if let Some(above) = strings.metatable()
                        && loses_fields(lua, names, &above, scanned)?
                    {
                        return Ok(Some(WEAK_STRINGS));
                    }
                    names.index(lua, &strings)?
                }
                _ => return Ok(None),
            };
        }
        Ok(None)
    }

    /// The metatable that Lua asks for an `__index` after it has looked
    /// for the field in `table`, whose metatable is `metatable` and which
    /// the read may look into, or `None` where the read ends at `table`:
    /// `table` holds the field, has no metatable, or is the last value
    /// that Lua asks.
    fn asked_after(&self, table: &Table, metatable: Option<Table>) -> mlua::Result<Option<Table>> {
        if self.left == 0 || !table.raw_get::<Value>(self.key)?.is_nil() {
            return Ok(None);
        }
        Ok(metatable)
    }

    /// Where the read goes from `table`, which lacks the field, by the
    /// `__index` of its metatable `metatable`, which the read may ask: on
    /// to the value it asks next, or to its end, with what a refusal says
    /// of `table` when the read must not be made.
    ///
    /// Only the globals end the way with such words: the metatable the
    /// author gave them can lose fields, and the guard that stands in
    /// front of it does not.
    fn index_of(
        &mut self,
        table: &Table,
        metatable: &Table,
    ) -> mlua::Result<ControlFlow<Option<&'static str>, Value>> {
        let index = self.names.index(self.lua, metatable)?;
        if !index.is_function() || !is_globals(self.lua, table) {
            return Ok(ControlFlow::Continue(index));
        }
        let scanned = |bytes| (self.spend)(Spent::Mode(bytes));
        Ok(
            match author_index(self.lua, self.names, self.key, scanned)? {
                AuthorIndex::Ends => ControlFlow::Break(None),
                AuthorIndex::Weak => ControlFlow::Break(Some(WEAK_METATABLE)),
                AuthorIndex::Reads(index) => {
                    // The guard reads the field from `index`, which is one
                    // value, and Lua follows that read as far as any.
                    self.left = INDEX_CHAIN + 1;
                    ControlFlow::Continue(index)
                }
            },
        )
    }
}

/// Whether the `__mode` field `mode` is a string with a `v` in it before
/// its first zero byte, or with `keys` a `k` or a `v`, which is how Lua
/// reads the field, and how many bytes of a string `mode` the answer
/// took: those up to the first such letter or zero byte, with that byte,
/// or all of them. With `keys` the answer tells a weak table, as
/// [`is_weak`] does, and without one with weak values.
///
/// The loop compares each byte in place: a `__mode` can be as long as the
/// Lua heap allows, and no cancel interrupts the scan of one.
fn scan(mode: &Value, keys: bool) -> (bool, usize) {
    let Value::String(mode) = mode else {
        return (false, 0);
    };
    let bytes = mode.as_bytes();
    let end = bytes
        .iter()
        .position(|&byte| byte == 0 || byte == b'v' || (keys && byte == b'k'));
    match end {
        Some(end) => (bytes[end] != 0, end + 1),
        None => (false, bytes.len()),
    }
}
