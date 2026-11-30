//! What a block returns, the read-only `sys` table, and the guarded `var`
//! table.

use std::cell::Cell;

use super::*;
use crate::var::PATHS_BUILT;

#[test]
fn returns_an_args_field_verbatim() {
    assert_eq!(
        run("return args.text", &json!({ "text": "hello" }))
            .unwrap()
            .returned
            .as_deref(),
        Some("hello")
    );
}

#[test]
fn an_expression_only_block_does_not_compile() {
    // A block is a chunk of statements: it gives a value with `return`,
    // and a bare expression is a syntax error.
    let error = LuaProgram::compile("42", "prompt", "test program", NonZeroU32::MIN)
        .expect_err("a bare expression is no chunk of statements");
    assert_eq!(error.code, ErrorCode::LuaCompile, "{error:?}");
    assert!(
        error.message.contains("unexpected symbol near '42'"),
        "the failure holds the Lua diagnostic: {error:?}"
    );
}

#[test]
fn no_return_is_none() {
    assert_eq!(run("local x = 1", &json!({})).unwrap().returned, None);
}

#[test]
fn reads_sys() {
    assert_eq!(
        run("return sys.id", &json!({}))
            .unwrap()
            .returned
            .as_deref(),
        Some("1")
    );
    assert_eq!(
        run("return sys.when", &json!({}))
            .unwrap()
            .returned
            .as_deref(),
        Some("t")
    );
}

#[test]
fn unknown_sys_field_is_a_lua_error() {
    let error = run("return sys.bogus", &json!({})).expect_err("missing sys field must fail");
    assert!(
        error.to_string().contains("unknown sys field 'bogus'"),
        "error was {error}"
    );
}

#[test]
fn writing_sys_field_is_a_lua_error() {
    let existing =
        run("sys.when = 'x'", &json!({})).expect_err("writing an existing sys field must fail");
    assert!(
        existing
            .to_string()
            .contains("sys is read-only; cannot set 'when'"),
        "error was {existing}"
    );

    let created = run("sys.extra = 1", &json!({})).expect_err("creating a sys field must fail");
    assert!(
        created
            .to_string()
            .contains("sys is read-only; cannot set 'extra'"),
        "error was {created}"
    );
}

#[test]
fn a_sys_write_raises_the_whole_refusal_for_a_string_integer_or_other_key() {
    // The block's `pcall` catches the refusal as an error table, whose
    // text places it on the line of the write.
    for (target, refusal) in [
        (
            "sys.extra",
            "prompt:1: sys is read-only; cannot set 'extra'",
        ),
        ("sys[1]", "prompt:1: sys is read-only; cannot set '1'"),
        (
            "sys[true]",
            "prompt:1: sys is read-only; cannot set 'boolean'",
        ),
    ] {
        let source =
            format!("local ok, err = pcall(function() {target} = 1 end)\nreturn tostring(err)");
        let out = run(&source, &json!({})).expect("the pcall catches the refusal");
        let caught = out.returned.expect("the chunk returns the caught error");
        assert_eq!(refusal_line(&caught), Some(refusal), "writing {target}");
    }
    let label = run("return getmetatable(sys)", &json!({})).unwrap();
    assert_eq!(label.returned.as_deref(), Some("sys is sealed"));
}

#[test]
fn var_is_read_back() {
    let out = run(
        "var.greeting = 'hi ' .. args.text",
        &json!({ "text": "bob" }),
    )
    .unwrap();
    assert_eq!(
        out.var.get("greeting").and_then(|v| v.as_str()),
        Some("hi bob")
    );
}

#[test]
fn var_guard_allows_json_data_and_reads_back() {
    let out = run(
        "var.n = 1\nvar.s = 'x'\nvar.t = { a = {1, 2} }\nvar.b = true",
        &json!({}),
    )
    .expect("JSON data writes must pass the guard");
    assert_eq!(
        out.var,
        json!({ "n": 1, "s": "x", "t": { "a": [1, 2] }, "b": true })
    );
}

#[test]
fn var_rejects_a_function_at_the_assigning_line() {
    let error = run("var.f = function() end", &json!({}))
        .expect_err("a function assigned into var must fail at the assigning line");
    assert!(
        error
            .to_string()
            .contains("var.f must be JSON data, got function"),
        "error was {error}"
    );
}

#[test]
fn var_rejects_a_nested_function_at_the_assigning_line() {
    let error = run("var.t = { f = function() end }", &json!({}))
        .expect_err("a nested function must fail the deep check at the assigning line");
    assert!(
        error.to_string().contains("function"),
        "the bridge error must name the offending type: {error}"
    );
}

#[test]
fn var_guard_error_is_catchable_at_the_assigning_line() {
    // A pcall around the write catches the guard's error, proving the failure
    // is raised by that statement rather than later at serialization. The
    // caught value is an error table, so stringify before matching.
    let out = run(
        "local ok, err = pcall(function() var.f = function() end end)\n\
         assert(not ok, 'the write must fail')\n\
         assert(tostring(err):match('must be JSON data'), tostring(err))\n\
         var.kept = 'yes'\n\
         return var.kept",
        &json!({}),
    )
    .expect("the caught guard error must not fail the chunk");
    assert_eq!(out.returned.as_deref(), Some("yes"));
    assert_eq!(out.var.get("kept").and_then(|v| v.as_str()), Some("yes"));
}

#[test]
fn var_guard_rejects_incremental_nested_function_writes_at_the_assigning_line() {
    let out = run(
        "var.t = {}\n\
         local ok, err = pcall(function() var.t.f = function() end end)\n\
         assert(not ok, 'the nested write must fail')\n\
         assert(tostring(err):match('var.t.f must be JSON data'), tostring(err))\n\
         var.t.kept = 'yes'\n\
         return var.t.kept",
        &json!({}),
    )
    .expect("the nested guard error must remain catchable");
    assert_eq!(out.returned.as_deref(), Some("yes"));
    assert_eq!(out.var, json!({ "t": { "kept": "yes" } }));
}

#[test]
fn assigning_nil_to_a_var_field_removes_it_from_var_and_its_snapshot() {
    let lua = Lua::new();
    let var = guarded_var(&lua, Some(&json!({ "k": 1, "kept": "yes" })))
        .expect("the guarded var builds from a JSON object");
    lua.globals()
        .raw_set("var", var)
        .expect("a fresh VM's globals take the var table");
    let reads_nil: bool = lua
        .load("var.k = nil\nreturn var.k == nil")
        .eval()
        .expect("assigning nil passes the guard");
    assert!(reads_nil, "var.k must read as nil after `var.k = nil`");
    let snapshot = var_snapshot_table(&lua).expect("the snapshot reads back");
    let keys = snapshot
        .pairs::<String, Value>()
        .map(|pair| pair.map(|(key, _)| key))
        .collect::<mlua::Result<Vec<_>>>()
        .expect("the snapshot iterates");
    assert_eq!(keys, ["kept"], "the snapshot must drop the removed key");
    assert_eq!(
        var_to_json(&lua).expect("var reads back"),
        json!({ "kept": "yes" })
    );
}

#[test]
fn an_empty_marked_list_in_var_reads_back_as_an_empty_array() {
    for source in ["var.items = json.array()", "var.items = json.decode('[]')"] {
        let out = run(source, &json!({})).expect("a marked list passes the guard");
        assert_eq!(out.var, json!({ "items": [] }), "after {source}");
    }
}

#[test]
fn a_nested_marked_list_reads_back_as_an_array_and_a_plain_empty_table_as_an_object() {
    let nested =
        run("var.t = { list = json.array() }", &json!({})).expect("the nested list passes");
    assert_eq!(nested.var, json!({ "t": { "list": [] } }));
    let plain = run("var.items = {}", &json!({})).expect("an empty table passes the guard");
    assert_eq!(plain.var, json!({ "items": {} }));
}

#[test]
fn an_empty_list_seeded_from_rust_reads_back_as_an_empty_array() {
    let seed = json!({ "items": [] });
    let vm = TestVm::new().var(&seed).build();
    assert_eq!(vm.var().expect("var reads back"), json!({ "items": [] }));
}

#[test]
fn json_null_in_var_reads_back_as_null_and_equals_json_null_in_lua() {
    let out = run(
        "var.x = json.null\nreturn tostring(var.x == json.null)",
        &json!({}),
    )
    .expect("json.null passes the guard");
    assert_eq!(out.returned.as_deref(), Some("true"));
    assert_eq!(out.var, json!({ "x": null }));
}

#[test]
fn reassigning_the_var_global_fails_read_back() {
    // `var = 5` drops the guarded proxy from reach; read-back must reject it
    // rather than silently roll the pre-reassignment data forward. Another
    // table in its place is not the proxy either.
    // An `__index` of the block's on the globals does not answer for a
    // `var` that the block took out of them.
    let hidden = "local kept = var\n\
                  var = nil\n\
                  setmetatable(_G, { __index = function(_, name)\n\
                    if name == 'var' then return kept end\n\
                  end })";
    // The table in its place is the proxy or it is not: an `__eq` of the
    // block's does not run, so its failure is not the one reported, and
    // its `true` does not pass the table for the proxy.
    let raising = "var = setmetatable({}, { __eq = function() error('the __eq ran') end })";
    let equal = "var = setmetatable({}, { __eq = function() return true end })";
    for source in ["var = 5", "var = {}", hidden, raising, equal] {
        let error =
            run(source, &json!({})).expect_err("reassigning the var global must fail at read-back");
        assert!(
            error.to_string().contains("`var` global was reassigned"),
            "the error must name the reassignment after {source}: {error}"
        );
    }
}

/// Runs `write` on a fresh VM under `pcall`, after `var.t = {}` and
/// `var.list = { 'a' }`, and returns whether it raised, the error's kind,
/// its refusal line, and `var` as JSON text after it.
fn var_write(write: &str) -> (bool, String, String, String) {
    let vm = TestVm::new().shims().build();
    let (raised, kind, message, var): (bool, String, String, String) = vm.eval(&format!(
        "var.t = {{}}\n\
         var.list = {{ 'a' }}\n\
         local ok, err = pcall(function() {write} end)\n\
         if ok then return false, '', '', json.encode(var) end\n\
         return true, tostring(err.kind), tostring(err), json.encode(var)"
    ));
    let line = refusal_line(&message).unwrap_or(&message).to_owned();
    (raised, kind, line, var)
}

#[test]
fn a_var_write_under_a_key_with_no_json_form_is_refused_at_the_assigning_line() {
    // Each key would break the read-back of `var` long after the write, so
    // the guard refuses it where it is written and stores nothing.
    for (write, refusal) in [
        (
            "var[true] = 1",
            "a key of var must be a string, got boolean",
        ),
        ("var[2.5] = 1", "a key of var must be a string, got number"),
        ("var[{}] = 1", "a key of var must be a string, got table"),
        // The root holds named fields alone.
        ("var[1] = 'x'", "a key of var must be a string, got integer"),
        ("var['\\xff'] = 1", "var.\u{fffd} is not valid UTF-8"),
        ("var.t['\\xff'] = 1", "var.t.\u{fffd} is not valid UTF-8"),
        (
            "var.t[true] = 1",
            "a key of var.t must be a string or a list index, got boolean",
        ),
        (
            "var.t[2.5] = 1",
            "a key of var.t must be a string or a list index, got number",
        ),
        (
            "var.t[0] = 'x'",
            "a list index of var.t must be 1 or more, got 0",
        ),
        (
            "var.t[5] = 'x'",
            "var.t[5] is past the end of the list, whose length is 0",
        ),
        (
            "var.list[3] = 'c'",
            "var.list[3] is past the end of the list, whose length is 1",
        ),
    ] {
        let (raised, kind, line, var) = var_write(write);
        assert!(raised, "{write} must raise");
        assert_eq!(kind, "lua", "{write}");
        assert_eq!(line, refusal, "{write}");
        assert_eq!(var, r#"{"list":["a"],"t":{}}"#, "{write} stores nothing");
    }
}

#[test]
fn a_var_list_takes_its_next_item_and_a_new_value_for_an_item_it_holds() {
    for (write, held) in [
        ("var.list[2] = 'b'", r#"{"list":["a","b"],"t":{}}"#),
        ("var.list[1] = 'z'", r#"{"list":["z"],"t":{}}"#),
        // A float with no fraction is the integer it equals.
        ("var.list[2.0] = 'b'", r#"{"list":["a","b"],"t":{}}"#),
        ("var.t[1] = 'first'", r#"{"list":["a"],"t":["first"]}"#),
        // A nil removes a key of any kind without a refusal.
        ("var[true] = nil", r#"{"list":["a"],"t":{}}"#),
        ("var['\\xff'] = nil", r#"{"list":["a"],"t":{}}"#),
        ("var.list.name = nil", r#"{"list":["a"],"t":{}}"#),
    ] {
        let (raised, _kind, line, var) = var_write(write);
        assert!(!raised, "{write} must pass, got {line}");
        assert_eq!(var, held, "{write}");
    }
}

#[test]
fn a_var_write_that_would_mix_list_items_and_named_fields_is_refused() {
    // A table of JSON data is a list or an object. A write that would
    // make one both is refused, where the read-back would drop a part.
    for (write, refusal, held) in [
        (
            "var.list.name = 'x'",
            "var.list.name is a named field, and var.list is a list",
            r#"{"list":["a"],"t":{}}"#,
        ),
        (
            "var.t.a = 1 var.t[1] = 'x'",
            "var.t[1] is a list item, and var.t holds named fields",
            r#"{"list":["a"],"t":{"a":1}}"#,
        ),
        (
            "var.empty = json.array() var.empty.name = 'x'",
            "var.empty.name is a named field, and var.empty is a list",
            r#"{"empty":[],"list":["a"],"t":{}}"#,
        ),
    ] {
        let (raised, kind, line, var) = var_write(write);
        assert!(raised, "{write} must raise");
        assert_eq!(kind, "lua", "{write}");
        assert_eq!(line, refusal, "{write}");
        assert_eq!(var, held, "{write}");
    }
}

#[test]
fn a_var_path_shows_64_bytes_of_a_key_wherever_the_key_was_written() {
    // The key is the key of the write, and then a key inside the value
    // written.
    let long = "k".repeat(100);
    let shown = format!("{}... (100 bytes)", "k".repeat(64));
    for write in [
        format!("var.t['{long}'] = {{ 'a' }} var.t['{long}'].name = 'x'"),
        format!("var.t = {{ ['{long}'] = {{ 'a' }} }} var.t['{long}'].name = 'x'"),
    ] {
        let (raised, _kind, line, _var) = var_write(&write);
        assert!(raised, "{write} must raise");
        assert_eq!(
            line,
            format!("var.t.{shown}.name is a named field, and var.t.{shown} is a list"),
            "{write}"
        );
    }
}

#[test]
fn var_nests_as_deep_as_data_may_whether_written_whole_or_one_table_at_a_time() {
    // `var` itself is level 1, so 126 tables under it make 127 levels.
    let one_at_a_time =
        |tables: usize| format!("local t = var for _ = 1, {tables} do t.n = {{}} t = t.n end");
    let whole = |tables: usize| {
        format!("local v = {{}} for _ = 2, {tables} do v = {{ n = v }} end var.n = v")
    };
    for write in [one_at_a_time(126), whole(126)] {
        let (raised, line, stored) = nested_var_write(&write);
        assert_eq!((raised, line.as_str()), (false, ""), "{write}");
        let read_back = serde_json::from_str::<Json>(&stored)
            .expect("the text of the whole of `var` at the limit reads back");
        assert_eq!(tables_under_n(&read_back), 127, "{write}");
    }
    let deepest = format!("var{}", ".n".repeat(127));
    for write in [one_at_a_time(127), whole(127)] {
        let (raised, line, _stored) = nested_var_write(&write);
        assert!(raised, "{write} must raise");
        assert_eq!(
            line,
            format!("{deepest} is nested more than 127 levels deep"),
            "{write}"
        );
    }
}

#[test]
fn a_key_that_serde_json_keeps_for_itself_reads_back_from_var_as_a_name() {
    // `serde_json::Value` reads a map whose first key is this name as the
    // JSON text under the key, with its `raw_value` feature on.
    let out = run(
        "var.t = { ['$serde_json::private::RawValue'] = '[1,2]' }",
        &json!({}),
    )
    .expect("the write passes the guard");
    assert_eq!(
        out.var,
        json!({ "t": { "$serde_json::private::RawValue": "[1,2]" } })
    );
}

#[test]
fn a_var_list_gives_up_its_last_item_alone() {
    // Removing an item that is not the last would leave a gap.
    let (raised, kind, line, var) = var_write("var.list[2] = 'b' var.list[1] = nil");
    assert!(raised, "the removal must raise");
    assert_eq!(kind, "lua");
    assert_eq!(
        line,
        "var.list[1] is not the last item of the list, whose length is 2; remove it with \
         table.remove"
    );
    assert_eq!(var, r#"{"list":["a","b"],"t":{}}"#);
    for (write, held) in [
        ("var.list[1] = nil", r#"{"list":[],"t":{}}"#),
        (
            "var.list[2] = 'b' var.list[2] = nil",
            r#"{"list":["a"],"t":{}}"#,
        ),
        (
            "var.list[2] = 'b' table.remove(var.list, 1)",
            r#"{"list":["b"],"t":{}}"#,
        ),
        // An index the list does not hold has nothing to remove.
        ("var.list[7] = nil", r#"{"list":["a"],"t":{}}"#),
    ] {
        let (raised, _kind, line, var) = var_write(write);
        assert!(!raised, "{write} must pass, got {line}");
        assert_eq!(var, held, "{write}");
    }
}

#[test]
fn a_var_write_past_the_depth_limit_is_refused_at_the_assigning_line() {
    // Each write is an empty table one level deeper than the last, so every
    // write passes the depth check of the value written and only the levels
    // above it grow. Without a check that counts those levels the whole
    // chain is stored, and the read-back recurses once per level until the
    // thread stack runs out.
    let (raised, kind, line) = var_nest(200);
    assert!(raised, "a write past the depth limit must raise");
    assert_eq!(kind, "lua", "the refusal is the author's to catch");
    assert!(
        line.ends_with("is nested more than 127 levels deep"),
        "the refusal names the depth limit, got `{line}`"
    );
}

#[test]
fn a_var_write_at_the_depth_limit_is_stored() {
    // The root `var` is level 1 and `var.t` is level 2, so 125 nested
    // tables reach level 127 and pass.
    let (raised, _kind, line) = var_nest(125);
    assert!(!raised, "a write at the depth limit must pass, got {line}");
}

/// Runs `depth` nested `var.t.n = {}` writes on a fresh VM under `pcall`
/// and returns whether a write raised, the error's kind, and its refusal
/// line.
///
/// The writes run one `pcall` each, so the answer names the first depth
/// that was refused rather than the last. Nothing encodes `var` afterwards:
/// `json.encode` has its own 127-level limit, and its refusal would hide
/// whether the guard refused the write.
fn var_nest(depth: usize) -> (bool, String, String) {
    let vm = TestVm::new().shims().build();
    let (raised, kind, message): (bool, String, String) = vm.eval(&format!(
        "var.t = {{}}\n\
         local t = var.t\n\
         for i = 1, {depth} do\n\
             local ok, err = pcall(function() t.n = {{}} end)\n\
             if not ok then return true, tostring(err.kind), tostring(err) end\n\
             t = t.n\n\
         end\n\
         return false, '', ''"
    ));
    let line = refusal_line(&message).unwrap_or(&message).to_owned();
    (raised, kind, line)
}

#[test]
fn a_var_write_of_a_value_with_no_json_form_names_the_failing_part() {
    for (write, refusal) in [
        (
            "var.t = { [true] = 1 }",
            "var.t has a boolean key; object keys must be strings",
        ),
        (
            "var.t = { 'a', name = 'x' }",
            "var.t mixes list items and named keys",
        ),
        (
            "var.t = { [1] = 'a', [3] = 'c' }",
            "var.t is missing list item [2]",
        ),
        (
            "var.t = { inner = { f = function() end } }",
            "var.t.inner.f must be JSON data, got function",
        ),
        (
            "var.list[2] = { 'b', k = 1 }",
            "var.list[2] mixes list items and named keys",
        ),
        ("var.n = 0/0", "var.n is not a finite number"),
        // A weak table, a view that leads to one, and a table under a
        // weak metatable.
        (
            "var.t = setmetatable({ a = 1 }, { __mode = 'k' })",
            "var.t is a weak table, one whose metatable sets __mode: the entries the collector \
             leaves in it are not the same in two runs",
        ),
        (
            "var.t = { inner = setmetatable({}, { __metatable = false, \
             __index = setmetatable({ a = 1 }, { __mode = 'v' }) }) }",
            "var.t.inner is a weak table, one whose metatable sets __mode: the entries the \
             collector leaves in it are not the same in two runs",
        ),
        (
            "var.t = setmetatable({}, setmetatable({ __metatable = false, __index = { a = 1 } }, \
             { __mode = 'v' }))",
            "var.t is a table whose metatable is a weak table: the fields the collector leaves \
             in that metatable are not the same in two runs",
        ),
    ] {
        let (raised, kind, line, var) = var_write(write);
        assert!(raised, "{write} must raise");
        assert_eq!(kind, "lua", "{write}");
        assert_eq!(line, refusal, "{write}");
        assert_eq!(var, r#"{"list":["a"],"t":{}}"#, "{write} stores nothing");
    }
}

#[test]
fn a_float_with_no_fraction_stays_a_float_in_var() {
    let vm = TestVm::new().shims().build();
    let kinds: String = vm.eval(
        "var.whole = 2.0\n\
         var.count = 2\n\
         var.t = { ratio = 1.0 }\n\
         return math.type(var.whole) .. ' ' .. math.type(var.count) .. ' ' .. math.type(var.t.ratio)",
    );
    assert_eq!(kinds, "float integer float");
}

#[test]
fn a_var_write_writes_the_path_of_its_target_only_to_refuse() {
    // The path of a target under many tables is long, and a write that
    // is taken does not pay for it.
    let vm = TestVm::new().shims().build();
    let before = PATHS_BUILT.with(Cell::get);
    vm.exec(
        "var.a = { b = { list = {} } }\n\
         for i = 1, 3 do var.a.b.list[i] = { n = i } end\n\
         var.a.b.list[3] = nil",
    );
    assert_eq!(PATHS_BUILT.with(Cell::get) - before, 0);
    let taken = vm.eval::<bool>("return (pcall(function() var.a.b.list[9] = 1 end))");
    assert_eq!((taken, PATHS_BUILT.with(Cell::get) - before), (false, 1));
}

/// A VM whose Lua heap is 4 MiB, so a write may read at most 524,288 values
/// and 4 MiB of text.
fn small_heap_vm() -> BuiltVm {
    TestVm::new()
        .limits(4 * 1024 * 1024, DEFAULT_LUA_LOG_EVENTS)
        .shims()
        .build()
}

/// Runs `var.x = t` on `vm` under `pcall` and returns whether it raised, the
/// error's kind, and its message.
fn var_write_of_t(vm: &BuiltVm) -> (bool, String, String) {
    vm.eval(
        "local ok, err = pcall(function() var.x = t end)\n\
         if ok then return false, '', '' end\n\
         return true, tostring(err.kind), tostring(err)",
    )
}

#[test]
fn a_var_write_of_a_shared_table_past_the_budget_is_refused() {
    // `t` is 19 levels of `{ t, t }` over one empty table: 20 tables in
    // memory, but about 1 million values in a walk that reads a shared table
    // once per reference, against the 524,288 that a 4 MiB heap allows.
    // Without the check the conversion builds the whole tree on the Rust
    // heap first and then fails differently, on a Lua memory error from
    // rebuilding it.
    let vm = small_heap_vm();
    vm.eval::<()>("t = {} for i = 1, 19 do t = { t, t } end");
    let (raised, kind, message) = var_write_of_t(&vm);
    assert!(raised, "the oversized write must raise, not store");
    assert_eq!(kind, "lua");
    assert_eq!(refusal_line(&message), Some("var.x is too large to store"));
}

#[test]
fn a_var_write_of_a_repeated_string_past_the_byte_budget_is_refused() {
    // 32 references to one 512 KiB string are 16 MiB of text against a 4 MiB
    // budget, though only one copy sits in the Lua heap and the walk has
    // about 63 values. Only the charge for string values refuses this.
    let vm = small_heap_vm();
    vm.eval::<()>("s = string.rep('x', 2^19) t = { s } for i = 1, 5 do t = { t, t } end");
    let (raised, kind, message) = var_write_of_t(&vm);
    assert!(raised, "the oversized write must raise, not store");
    assert_eq!(kind, "lua");
    assert_eq!(refusal_line(&message), Some("var.x is too large to store"));
}

#[test]
fn a_var_write_of_a_repeated_string_key_past_the_byte_budget_is_refused() {
    // 32 references to one table whose only key is 512 KiB are 16 MiB of key
    // text against a 4 MiB budget, and the value under the key is a number.
    // Only the charge for string keys refuses this.
    let vm = small_heap_vm();
    vm.eval::<()>(
        "local key = string.rep('x', 2^19)\n\
         t = { { [key] = 1 } } for i = 1, 5 do t = { t, t } end",
    );
    let (raised, kind, message) = var_write_of_t(&vm);
    assert!(raised, "the oversized write must raise, not store");
    assert_eq!(kind, "lua");
    assert_eq!(refusal_line(&message), Some("var.x is too large to store"));
}

#[test]
fn a_var_write_of_a_table_that_contains_itself_is_refused_as_a_cycle() {
    // `t` holds itself twice, so a walk that followed the cycle would branch
    // two ways at each level and run out of budget, reporting the write as
    // too large. The walk stops at the table already on its path.
    let vm = small_heap_vm();
    vm.eval::<()>("t = {} t.a = t t.b = t");
    let (raised, _kind, message) = var_write_of_t(&vm);
    assert!(raised, "a cyclic write must raise, not store");
    assert_eq!(
        refusal_line(&message),
        Some("var.x.a contains itself"),
        "a cycle is not oversized"
    );
}

#[test]
fn replacing_guarded_var_tables_collects_dropped_proxies_under_a_tight_heap() {
    let vm = TestVm::new()
        .limits(2 * 1024 * 1024, DEFAULT_LUA_LOG_EVENTS)
        .shims()
        .build();
    let (restored, final_count) = vm.eval::<(i64, i64)>(
        "var.keep = { v = 7 }\n\
         local held = var.keep\n\
         var.keep = nil\n\
         local pad = string.rep('x', 2000)\n\
         for i = 1, 2000 do\n\
             var.scratch = { payload = pad .. tostring(i), n = i }\n\
         end\n\
         var.scratch = nil\n\
         var.restored = held\n\
         return var.restored.v, 2000",
    );
    assert_eq!(restored, 7);
    assert_eq!(final_count, 2000);
    let stored = vm.var().expect("var reads back cleanly after GC cycles");
    assert_eq!(stored, json!({ "restored": { "v": 7 } }));
}

/// Runs `write` on a fresh VM under `pcall`, and returns whether it
/// raised, its refusal line, and the read-back of `var` as JSON text
/// after it when it did not raise.
fn nested_var_write(write: &str) -> (bool, String, String) {
    let vm = TestVm::new().shims().build();
    let (raised, message) = vm.eval::<(bool, String)>(&format!(
        "local ok, err = pcall(function() {write} end)\n\
         return not ok, ok and '' or tostring(err)"
    ));
    let line = refusal_line(&message).unwrap_or(&message).to_owned();
    let stored = if raised {
        String::new()
    } else {
        let var = vm.var().expect("`var` reads back");
        serde_json::to_string(&var).expect("`var` is JSON data")
    };
    (raised, line, stored)
}

/// The count of tables from `value` down its chain of `n` fields, `value`
/// included.
fn tables_under_n(value: &Json) -> usize {
    std::iter::successors(Some(value), |table| table.get("n")).count()
}
