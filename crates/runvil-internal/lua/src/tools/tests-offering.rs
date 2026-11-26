//! Tests for the offer verbs, `tools.offer` and `tools.offer_dynamic`:
//! every accepted form, the string-shape rule, each refusal, the
//! rendered-list refusal first, and the `tools` table they sit on.

use runvil_types::packs::{PackId, Prelude};

use crate::error::root_text;
use crate::test_vm::{TestVm, catalog_set, lua_over, offer_set, offers, raised, scoped, tool_at};
use crate::vm::DEFAULT_LUA_LOG_EVENTS;
use crate::weak::{WEAK_METATABLE, WEAK_TABLE};
use crate::{RenderedTools, install_preludes};

/// The adhoc tool `grab` the forms below offer as an object.
const GRAB: &str =
    "local grab = tools.adhoc({ name = 'grab', description = 'Grab a value' }, function() end)\n";

/// Every accepted form, each line through `verb`.
fn forms(verb: &str) -> String {
    format!(
        "{GRAB}\
         assert(select('#', {verb}('web/search')) == 0, 'the verb returns nothing')\n\
         {verb}('web')\n\
         {verb}(grab)\n\
         {verb}(tools.packs.get('web'))\n\
         {verb}(tools.get('web/search').pack)\n\
         {verb}({{ 'web/search', grab, 'subagents', tools.packs.get('user-input') }})\n\
         {verb}(tools.packs.get('web').tools)\n\
         {verb}(tools.packs.get('adhoc'))\n\
         {verb}(tools.packs.extras())\n\
         {verb}(tools.packs)\n\
         {verb}()\n\
         {verb}({{}})"
    )
}

#[test]
fn every_accepted_form_records_each_target_once_in_call_order_under_its_verbs_mode() {
    for (verb, mode) in [
        ("tools.offer", "static"),
        ("tools.offer_dynamic", "dynamic"),
    ] {
        let vm = lua_over(offer_set());
        vm.exec(&forms(verb));
        let expected: Vec<String> = [
            "web/search",
            "web",
            "adhoc/grab",
            "subagents",
            "user-input",
            "web/fetch",
            "adhoc",
            "gh",
        ]
        .iter()
        .map(|target| format!("{mode}:{target}"))
        .collect();
        assert_eq!(
            offers(&vm),
            expected,
            "{verb}: ids, Packs, objects, and arrays record their targets, an equal \
             offer is skipped, and no argument or an empty array records nothing"
        );
    }
}

#[test]
fn the_two_verbs_record_separately_so_the_same_target_takes_both_modes() {
    let vm = lua_over(offer_set());
    vm.exec(
        "tools.offer('web')\n\
         tools.offer_dynamic('web')\n\
         tools.offer('web')",
    );
    assert_eq!(offers(&vm), ["static:web", "dynamic:web"]);
}

#[test]
fn a_string_with_a_slash_is_a_tool_id_and_one_without_is_a_pack_id() {
    let vm = lua_over(offer_set());
    vm.exec(
        "tools.adhoc({ name = 'Shout', description = 'Uppercase text' }, function() end)\n\
         tools.offer('web/search')\n\
         tools.offer('gh')\n\
         tools.offer('adhoc/shout')\n\
         tools.offer('adhoc')",
    );
    assert_eq!(
        offers(&vm),
        [
            "static:web/search",
            "static:gh",
            "static:adhoc/shout",
            "static:adhoc"
        ]
    );
    let pack = |name: &str| {
        format!(
            "tools.offer: no Pack named \"{name}\" in this run; declare it under uses: to \
             require it, or offer it only when tools.packs.get(\"{name}\") returns it"
        )
    };
    for (call, expected) in [
        ("tools.offer('Web')", pack("Web")),
        (
            "tools.offer('Shout')",
            format!("{} (did you mean 'adhoc/shout'?)", pack("Shout")),
        ),
        (
            "tools.offer('web//x')",
            "tools.offer: \"web//x\" is not a tool in this run".to_owned(),
        ),
        (
            "tools.offer('adhoc/other')",
            "tools.offer: \"adhoc/other\" is not a tool in this run".to_owned(),
        ),
    ] {
        let error = raised(&vm, call);
        assert!(
            error.contains(&expected),
            "an invalid id takes the message of an unknown one of its shape: {call}: {error}"
        );
    }
}

#[test]
fn a_catalog_tool_object_under_the_adhoc_pack_is_refused_as_an_unknown_tool() {
    let vm = lua_over(catalog_set([tool_at("adhoc/x")]));
    let error: String = vm.eval(
        "local ok, err = pcall(tools.offer, tools.get('adhoc/x'))\n\
         assert(not ok, 'offering the catalog adhoc/x object raises')\n\
         return tostring(err)",
    );
    assert!(
        error.contains("tools.offer: \"adhoc/x\" is not a tool in this run"),
        "the object takes the string form's message: {error}"
    );
    assert!(offers(&vm).is_empty(), "the refused offer records nothing");
    assert!(
        scoped(&vm).is_empty(),
        "the scope resolves without an adhoc/x binding"
    );
}

#[test]
fn each_refusal_names_its_verb_and_a_refused_call_records_nothing() {
    for verb in ["tools.offer", "tools.offer_dynamic"] {
        let vm = lua_over(offer_set());
        let unknown_pack = |name: &str| {
            format!(
                "{verb}: no Pack named \"{name}\" in this run; declare it under uses: to \
                 require it, or offer it only when tools.packs.get(\"{name}\") returns it"
            )
        };
        let shape = format!(
            "{verb} takes tool ids, Pack ids, tool objects, Pack objects, or an array of them, got"
        );
        let entry = format!(
            "{verb} takes tool ids, Pack ids, tool objects, or Pack objects in an array, got"
        );
        let unavailable =
            format!("{verb}: the mcp Pack is unavailable in this run: the mcp server is down");
        for (call, expected) in [
            ("'wbe'", unknown_pack("wbe")),
            (
                "'web_search'",
                format!(
                    "{} (did you mean 'web/search'?)",
                    unknown_pack("web_search")
                ),
            ),
            (
                "'web/serch'",
                format!("{verb}: \"web/serch\" is not a tool in this run"),
            ),
            ("'mcp'", unavailable.clone()),
            (
                "'web/search', 'web/fetch'",
                format!("{verb} takes one tool or Pack, or an array of them, got extra string"),
            ),
            ("42", format!("{shape} integer")),
            ("nil", format!("{shape} nil")),
            ("tools.get('web/serch')", format!("{shape} nil")),
            ("messages", format!("{shape} userdata")),
            (
                "{ 'web', nil, 'mcp' }",
                format!("{verb} takes an array, got a table with the key 3"),
            ),
            (
                "setmetatable({ 'web' }, { __len = function() return 2 end })",
                format!("{entry} nil at index 2"),
            ),
            ("{ { 'web' } }", format!("{entry} table at index 1")),
            ("{ 'web', 42 }", format!("{entry} integer at index 2")),
            (
                "{ name = 'web' }",
                format!("{verb} takes an array, got a table with the key name"),
            ),
            (
                "setmetatable({ 'web' }, { __len = function() return 0 end })",
                format!("{verb} takes an array, got a table with the key 1"),
            ),
            (
                "setmetatable({ 'web' }, { __len = setmetatable({}, { __call = function() return 1 end }) })",
                format!(
                    "{verb} takes an array, got a table whose __len is of type table, not a function"
                ),
            ),
            (
                "setmetatable({ 'web' }, { __len = 'x' })",
                format!(
                    "{verb} takes an array, got a table whose __len is of type string, not a function"
                ),
            ),
            // The checks come in turn: a table among the entries, a key
            // outside the array, an entry that the `__len` counts and no
            // read gives, and an entry that names no tool.
            (
                "{ { 'web' }, name = 'web' }",
                format!("{entry} table at index 1"),
            ),
            (
                "setmetatable({ 'web', name = 'web' }, { __len = function() return 2 end })",
                format!("{verb} takes an array, got a table with the key name"),
            ),
            (
                "setmetatable({ 'web/serch' }, { __len = function() return 2 end })",
                format!("{entry} nil at index 2"),
            ),
            (
                "{ [0] = 'web', 'web' }",
                format!("{verb} takes an array, got a table with the key 0"),
            ),
            ("{ 'web', 'mcp' }", unavailable.clone()),
            ("{ 'web/search', 'wbe' }", unknown_pack("wbe")),
        ] {
            let error = raised(&vm, &format!("{verb}({call})"));
            assert!(error.contains(&expected), "{verb}({call}): {error}");
        }
        assert!(
            offers(&vm).is_empty(),
            "{verb}: a refused call records no entry, its valid ones included"
        );
    }
}

#[test]
fn a_weak_array_is_refused_before_its_first_read_and_after_each_metamethod() {
    // A `__len` and an `__index` run before the last read of the table,
    // and either can make it weak: no entry is read after the `__len` of
    // the second array, and one is after the `__index` of the third. A
    // weak metatable has its `__len` or not as the collector leaves it.
    // An `__index` that is a table gives the entries the array lacks, so
    // the read of the last array looks into a weak table.
    let vm = TestVm::new().tools(offer_set()).build();
    for verb in ["tools.offer", "tools.offer_dynamic"] {
        for (array, weakness) in [
            (
                "setmetatable({ 'web' }, { __mode = 'v' })",
                WEAK_TABLE.to_owned(),
            ),
            (
                "setmetatable({}, { __len = function(t) \
                   getmetatable(t).__mode = 'v' t.p = {} return 0 end })",
                WEAK_TABLE.to_owned(),
            ),
            (
                "setmetatable({}, { __len = function() return 1 end, __index = function(t) \
                   getmetatable(t).__mode = 'k' return 'web' end })",
                WEAK_TABLE.to_owned(),
            ),
            (
                "setmetatable({ 'web' }, setmetatable({ __len = function() return 1 end }, \
                   { __mode = 'v' }))",
                WEAK_METATABLE.to_owned(),
            ),
            (
                "setmetatable({ 'web' }, setmetatable({}, { __mode = 'v' }))",
                WEAK_METATABLE.to_owned(),
            ),
            // Either can give the metatable weak values too, which then
            // has its `__index` or not as the collector leaves it.
            (
                "setmetatable({}, { __len = function(t) \
                   setmetatable(getmetatable(t), { __mode = 'v' }) return 0 end })",
                WEAK_METATABLE.to_owned(),
            ),
            (
                "setmetatable({}, { __len = function() return 2 end, __index = function(t) \
                   setmetatable(getmetatable(t), { __mode = 'v' }) return 'web' end })",
                WEAK_METATABLE.to_owned(),
            ),
            (
                "setmetatable({}, { __len = function() return 1 end, \
                   __index = setmetatable({ 'web' }, { __mode = 'v' }) })",
                format!("a table whose __index leads to {WEAK_TABLE}"),
            ),
            // Each entry that the array lacks is asked about by its own
            // key: the way of the second goes on to a weak table that the
            // way of the first ends before.
            (
                "setmetatable({}, { __len = function() return 2 end, \
                   __index = setmetatable({ 'web' }, { \
                   __index = setmetatable({ [2] = 'gh' }, { __mode = 'v' }) }) })",
                format!("a table whose __index leads to {WEAK_TABLE}"),
            ),
            // The guard of the globals calls an `__index` of the author's
            // that is a function, which makes the array weak here.
            (
                "(function() \
                   local array = setmetatable({}, \
                     { __len = function() return 1 end, __index = _G }) \
                   setmetatable(_G, { __index = function(_, key) \
                     if key ~= 1 then return nil end \
                     getmetatable(array).__mode = 'k' \
                     setmetatable(_G, nil) \
                     return 'web' end }) \
                   return array end)()",
                WEAK_TABLE.to_owned(),
            ),
            // A view of a weak table is refused as that table, and its
            // `__len` is not asked.
            (
                "setmetatable({}, { __metatable = false, __len = function() return 0 end, \
                   __index = setmetatable({ 'web' }, { __mode = 'v' }) })",
                WEAK_TABLE.to_owned(),
            ),
        ] {
            assert_eq!(
                root_text(&vm.eval_err(&format!("{verb}({array})"))),
                format!("{verb} takes an array, got {weakness}"),
                "{verb}({array})"
            );
        }
    }
    // The check of an entry comes before its read: the `__index` of the
    // weak table on the way, a function, does not run.
    let unread = "ran = false \
                  local way = { __mode = 'v', __index = function() ran = true end } \
                  tools.offer(setmetatable({}, \
                    { __len = function() return 1 end, __index = setmetatable({}, way) }))";
    assert_eq!(
        root_text(&vm.eval_err(unread)),
        format!("tools.offer takes an array, got a table whose __index leads to {WEAK_TABLE}")
    );
    assert!(!vm.eval::<bool>("return ran"));
    assert_eq!(offers(&vm), Vec::<String>::new());
}

#[test]
fn an_array_with_several_keys_outside_it_is_refused_for_the_same_one_in_every_vm() {
    // Each VM walks the table under its own hash seed. The refusal names
    // the first key in the shared order, where a number comes before a
    // string.
    for state in 0..16 {
        let vm = lua_over(offer_set());
        for (array, key) in [
            (
                "{ 'web', zulu = 1, mike = 1, alpha = 1, oscar = 1, [7] = 1 }",
                "7",
            ),
            (
                "{ 'web', zulu = 1, mike = 1, alpha = 1, oscar = 1 }",
                "alpha",
            ),
            // `#t` is 3 in one VM and 5 in another. The array ends at the
            // first index the table lacks, whatever `#t` is, and an
            // `__index` that gives a value there does not move the end.
            (
                "{ [1] = 'web', [2] = 'web', [3] = 'web', [5] = 'web' }",
                "5",
            ),
            (
                "setmetatable({ [1] = 'web', [2] = 'web', [3] = 'web', [5] = 'web' }, \
                 { __index = { [4] = 'web' } })",
                "5",
            ),
            (
                "setmetatable({ [1] = 'web', [2] = 'web', [3] = 'web', [5] = 'web', [7] = 'web' }, \
                 { __index = { [4] = 'web', [6] = 'web' } })",
                "5",
            ),
            // A view is read as the table behind it, whose `#t` has no
            // part either: the `__len` of the view is not asked.
            (
                "(function() \
                 local data = { [1] = 'web', [2] = 'web', [3] = 'web', [5] = 'web' } \
                 return setmetatable({}, { __index = data, __metatable = false, \
                 __len = function() return #data end }) end)()",
                "5",
            ),
        ] {
            assert_eq!(
                root_text(&vm.eval_err(&format!("tools.offer({array})"))),
                format!("tools.offer takes an array, got a table with the key {key}"),
                "state {state}"
            );
        }
    }
}

#[test]
fn a_sealed_global_of_a_pack_prelude_is_read_as_the_table_behind_it() {
    // The Engine seals a table global of a Pack prelude behind a view
    // whose `__len` is `#t` of that table. The array is the entries the
    // table holds, counted from the table, so a gap and a weak table are
    // refused in every VM as they are with no seal.
    let kit = PackId::parse("kit").expect("a valid Pack id");
    let source = "LIST = { 'gh', 'web/fetch' } \
                  GAP = { [1] = 'web', [2] = 'web', [3] = 'web', [5] = 'web' } \
                  WEAK = setmetatable({ 'web' }, { __mode = 'v' })";
    for state in 0..16 {
        let vm = lua_over(offer_set());
        install_preludes(vm.lua(), &[Prelude::new(kit.clone(), source)])
            .expect("the prelude installs");
        assert_eq!(
            root_text(&vm.eval_err("tools.offer(GAP)")),
            "tools.offer takes an array, got a table with the key 5",
            "state {state}"
        );
        assert_eq!(
            root_text(&vm.eval_err("tools.offer(WEAK)")),
            format!("tools.offer takes an array, got {WEAK_TABLE}"),
            "state {state}"
        );
        vm.exec("tools.offer(LIST)");
        assert_eq!(offers(&vm), ["static:gh", "static:web/fetch"]);
    }
}

#[test]
fn an_array_is_read_through_its_metamethods() {
    let vm = lua_over(offer_set());
    vm.exec(
        "local entries = { 'gh', 'web/fetch' }\n\
         tools.offer(setmetatable({}, {\n\
           __len = function() return #entries end,\n\
           __index = function(_, i) return entries[i] end,\n\
         }))",
    );
    assert_eq!(offers(&vm), ["static:gh", "static:web/fetch"]);
    vm.exec("tools.offer(setmetatable({}, { __len = function() return -1 end }))");
    assert_eq!(
        offers(&vm),
        ["static:gh", "static:web/fetch"],
        "a negative length reads as no entries"
    );
    // A view is read as the table behind it, by the entries that table
    // holds: the `__len` of the view is not asked, and neither is a
    // `__len` or an `__index` of the table behind it.
    let vm = lua_over(offer_set());
    vm.exec(
        "local data = setmetatable({ 'web/fetch', 'gh' }, {\n\
           __len = function() error('the __len of the data was asked') end,\n\
           __index = function() error('the __index of the data was asked') end,\n\
         })\n\
         tools.offer(setmetatable({}, {\n\
           __metatable = false,\n\
           __index = data,\n\
           __len = function() error('the __len of the view was asked') end,\n\
         }))",
    );
    assert_eq!(offers(&vm), ["static:web/fetch", "static:gh"]);
}

#[test]
fn an_array_with_more_mode_than_one_call_scans_is_refused() {
    // The read tests the array for a weak table before its first entry,
    // after the call of its `__len`, and after each read of an entry that
    // the array itself lacks. Each test scans the `__mode` of 1 MiB, which
    // makes the array not weak: two entries are the 4 MiB that a 4 MiB
    // heap gives one call, and three are past it. An array that holds its
    // entries itself and has no `__len` is tested once.
    let vm = TestVm::new()
        .tools(offer_set())
        .limits(4 * 1024 * 1024, DEFAULT_LUA_LOG_EVENTS)
        .build();
    vm.exec(
        "local mode = string.rep('x', 2^20) \
         function array(entries) \
           return setmetatable({}, { \
             __mode = mode, \
             __len = function() return entries end, \
             __index = function() return 'web' end, \
           }) \
         end \
         function held(entries) \
           local t = setmetatable({}, { __mode = mode }) \
           for i = 1, entries do t[i] = 'gh' end \
           return t \
         end",
    );
    let mut taken = Vec::new();
    for (verb, mode) in [
        ("tools.offer", "static"),
        ("tools.offer_dynamic", "dynamic"),
    ] {
        assert_eq!(
            root_text(&vm.eval_err(&format!("{verb}(array(3))"))),
            format!(
                "{verb} takes an array, got a table with 5242880 bytes of __mode to scan: one \
                 call scans at most 4194304 bytes"
            )
        );
        for (array, target) in [("array(2)", "web"), ("held(100)", "gh")] {
            vm.exec(&format!("{verb}({array})"));
            taken.push(format!("{mode}:{target}"));
            assert_eq!(offers(&vm), taken, "{verb}({array})");
        }
    }
}

#[test]
fn an_array_whose_reads_follow_more_tables_than_one_call_follows_is_refused() {
    // The read of each entry that the array lacks goes through the 1024
    // tables behind it, the last of which holds the entries. A 4 MiB heap
    // gives one call 524288 tables to follow: 512 entries are that many,
    // and 513 are past it.
    let vm = TestVm::new()
        .tools(offer_set())
        .limits(4 * 1024 * 1024, DEFAULT_LUA_LOG_EVENTS)
        .build();
    vm.exec(
        "local last = {} \
         for index = 1, 513 do last[index] = 'web' end \
         for _ = 1, 1023 do last = setmetatable({}, { __index = last }) end \
         function array(entries) \
           return setmetatable({}, { __index = last, __len = function() return entries end }) \
         end",
    );
    for (verb, mode) in [
        ("tools.offer", "static"),
        ("tools.offer_dynamic", "dynamic"),
    ] {
        assert_eq!(
            root_text(&vm.eval_err(&format!("{verb}(array(513))"))),
            format!(
                "{verb} takes an array, got a table whose __index chain is followed through \
                 more than 524288 tables: one call follows at most 524288"
            )
        );
        vm.exec(&format!("{verb}(array(512))"));
        assert_eq!(offers(&vm).last(), Some(&format!("{mode}:web")));
    }
}

#[test]
fn the_render_refusal_comes_before_every_other_check_and_defining_still_works() {
    let vm = lua_over(offer_set());
    vm.exec("tools.offer('web/search')");
    let _ = vm
        .messages()
        .attach_rendered_tools(RenderedTools::default());
    for verb in ["tools.offer", "tools.offer_dynamic"] {
        for args in ["'gh'", "'web/search'", "'wbe'", "42", "", "'web', 'gh'"] {
            let error = raised(&vm, &format!("{verb}({args})"));
            assert!(
                error.contains(&format!(
                    "{verb}: the section's tool list is fixed at its first models.loop \
                     round; make every offer before the first loop, or offer in another section"
                )),
                "{verb}({args}) raises the fixed-list refusal first: {error}"
            );
        }
    }
    let defined: bool = vm.eval(
        "local late = tools.adhoc({ name = 'late', description = 'Late' }, function() end)\n\
         return tools.get('adhoc/late') == late",
    );
    assert!(defined, "defining an adhoc tool works after the render");
    assert_eq!(
        offers(&vm),
        ["static:web/search"],
        "no refused offer records"
    );
}

#[test]
fn offering_every_pack_or_the_extras_offers_their_tools() {
    let every = lua_over(offer_set());
    every.exec(
        "tools.adhoc({ name = 'grab', description = 'Grab a value' }, function() end)\n\
         tools.offer(tools.packs)",
    );
    assert_eq!(
        scoped(&every),
        [
            "grab",
            "gh_issues_list",
            "gh_search",
            "user-input_ask",
            "web_fetch",
            "web_search"
        ],
        "every Pack, the adhoc Pack included, in name order"
    );
    let extras = lua_over(offer_set());
    extras.exec(
        "tools.adhoc({ name = 'grab', description = 'Grab a value' }, function() end)\n\
         tools.offer(tools.packs.extras())",
    );
    assert_eq!(
        scoped(&extras),
        ["gh_issues_list", "gh_search"],
        "only the undeclared Packs, never the adhoc Pack"
    );
}

#[test]
fn a_tool_object_reads_its_id_and_catalog_description_and_refuses_assignment() {
    let vm = lua_over(offer_set());
    let result: (String, String, bool, String) = vm.eval(
        "local tool = tools.get('gh/search')\n\
         tools.offer(tool)\n\
         local ok, err = pcall(function() tool.description = 'x' end)\n\
         return tool.id, tool.description, ok, tostring(err)",
    );
    assert_eq!(result.0, "gh/search");
    assert_eq!(
        result.1, "gh/search tool",
        "description is the catalog text"
    );
    assert!(!result.2, "assigning a field is refused");
    assert!(
        result
            .3
            .contains("Tool objects are frozen: cannot assign field \"description\""),
        "the refusal names the field: {}",
        result.3
    );
}

#[test]
fn tools_get_reads_one_object_by_id_and_nil_for_anything_else() {
    let vm = lua_over(offer_set());
    let result: (String, bool, bool, bool, bool, bool, String) = vm.eval(
        "local helper = tools.adhoc({ name = 'helper', description = 'A helper' }, function() end)\n\
         local ok, err = pcall(tools.get, 42)\n\
         assert(not ok, 'a non-string is refused')\n\
         return tools.get('gh/search').id, tools.get('adhoc/helper') == helper, \
           tools.get('gh/missing') == nil, tools.get('helper') == nil, \
           tools.get('Not An Id') == nil, tools.get('gh_search') == nil, tostring(err)",
    );
    assert_eq!(result.0, "gh/search");
    assert!(result.1, "an adhoc tool reads by its id");
    assert!(
        result.2 && result.3 && result.4 && result.5,
        "a miss, an adhoc tool's wire name, a malformed id, and a catalog wire name \
         all read nil: {result:?}"
    );
    assert!(
        result.6.contains("tools.get takes a tool id, got integer"),
        "the refusal names the type: {}",
        result.6
    );
}

#[test]
fn the_tools_table_holds_exactly_its_api() {
    let vm = lua_over(offer_set());
    let keys: String = vm.eval(
        "local keys = {}\n\
         for key, value in pairs(tools) do keys[#keys + 1] = key .. ':' .. type(value) end\n\
         table.sort(keys)\n\
         return table.concat(keys, ',')",
    );
    assert_eq!(
        keys, "adhoc:function,get:function,offer:function,offer_dynamic:function,packs:table",
        "the tools table holds exactly the namespace's members before the shim installs call"
    );
}
