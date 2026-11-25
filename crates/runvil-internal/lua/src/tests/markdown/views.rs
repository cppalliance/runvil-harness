//! The `markdown` functions over blocks read back from `var`, and the
//! lists they refuse: one that cannot be read, one on its own path, one
//! nested too deep, and one too large to walk.

use super::*;

/// A VM whose `var.doc` holds the parse of [`GUIDE`], stored and read
/// back as guarded views.
#[track_caller]
fn stored_vm() -> BuiltVm {
    let seed = json!({});
    let vm = TestVm::new().var(&seed).shims().build();
    bind_samples(&vm);
    vm.exec("var.doc = md");
    vm
}

#[test]
fn every_function_reads_through_blocks_kept_in_var() {
    let vm = stored_vm();
    assert_values(
        &vm,
        &[
            // The stored copy is a view, not the parse result.
            ("var.doc == md", "false"),
            ("markdown.section(var.doc, '/Guide').title", r#""Guide""#),
            ("markdown.section(var.doc, '/Guide/Templates').line", "16"),
            (
                "markdown.section(var.doc, '//Extras', 'fence').text",
                r#""return 2""#,
            ),
            (
                "markdown.section(var.doc, '/Guide/Templates', 'fence', -1).lang",
                r#""json""#,
            ),
            ("markdown.section_or(var.doc, '/Guide/Nope')", "nil"),
            (
                "markdown.section_or(var.doc, '/Guide/Templates', 'list')",
                "nil",
            ),
            ("#markdown.select(var.doc, 'fence lua')", "2"),
            ("markdown.select(var.doc, 'list')[2].ordered", "true"),
            (
                "markdown.render(markdown.section(var.doc, '/Guide/Usage').blocks)",
                r#""1. first\n2. second\n""#,
            ),
            // The stored copy keeps every source, so it is still written
            // back as the text.
            ("markdown.render(var.doc) == guide_text", "true"),
            ("#markdown.select(var.doc, '*')", "16"),
            (
                "markdown.select(var.doc, '*')[4].source",
                r#""Intro text\non two lines.\n\n""#,
            ),
            // So does a copy that went through JSON text.
            (
                "markdown.render(json.decode(json.encode(md))) == guide_text",
                "true",
            ),
            // A section's `blocks` read through the view narrows a lookup.
            (
                "markdown.section(var.doc[3].blocks, '/Usage', 'list').items[2]",
                r#""second""#,
            ),
        ],
    );
}

#[test]
fn a_lookup_over_a_view_returns_the_views_own_members() {
    let vm = stored_vm();
    assert_values(
        &vm,
        &[
            ("markdown.section(var.doc, '/Guide') == var.doc[3]", "true"),
            (
                "markdown.select(var.doc, 'section')[1] == var.doc[3]",
                "true",
            ),
        ],
    );
    // What comes back is still guarded, so a write through it is checked.
    assert_raises(
        &vm,
        &[(
            "(function() markdown.section(var.doc, '/Guide').title = function() end end)()",
            "var.doc[3].title must be JSON data, got function",
        )],
    );
}

#[test]
fn a_section_given_through_a_view_is_still_not_a_list() {
    let vm = stored_vm();
    assert_raises(
        &vm,
        &[(
            "markdown.section(var.doc[3], '/Usage')",
            "markdown.section: blocks must be a list of blocks, got a section; pass its blocks \
             field",
        )],
    );
}

#[test]
fn a_list_whose_data_only_a_function_can_read_is_refused() {
    let vm = markdown_vm();
    assert_raises(
        &vm,
        &[(
            "markdown.select(sys, 'fence')",
            "markdown.select: blocks cannot be read (sys is sealed); copy the fields you need \
             into a plain table",
        )],
    );
}

#[test]
fn a_weak_list_and_a_weak_block_are_refused() {
    let vm = markdown_vm();
    vm.exec(
        "local block = { kind = 'section', title = 'A', source = '# A\\n', blocks = {} }\n\
         weak_list = setmetatable({ block }, { __mode = 'v' })\n\
         weak_block = { setmetatable(block, { __mode = 'k' }) }\n\
         weak_view = setmetatable({}, { __mode = 'v', __metatable = false, __index = {} })\n\
         local above = setmetatable({}, { __mode = 'v' })\n\
         local other = { kind = 'section', title = 'B', source = '# B\\n', blocks = {} }\n\
         under_list = setmetatable({ other }, above)\n\
         under_block = { setmetatable({ kind = 'paragraph', source = 'C\\n' }, above) }",
    );
    assert_raises(
        &vm,
        &[
            (
                "markdown.render(weak_list)",
                "markdown.render: blocks is a weak table, one whose metatable sets __mode: the \
                 entries the collector leaves in it are not the same in two runs",
            ),
            (
                "markdown.select(weak_block, '*')",
                "markdown.select: blocks[1] is a weak table, one whose metatable sets __mode: \
                 the entries the collector leaves in it are not the same in two runs",
            ),
            (
                "markdown.render(weak_view)",
                "markdown.render: blocks is a weak table, one whose metatable sets __mode: the \
                 entries the collector leaves in it are not the same in two runs",
            ),
            // A metatable with weak values has its fields or not as the
            // collector leaves them, so its table is refused too.
            (
                "markdown.render(under_list)",
                "markdown.render: blocks is a table whose metatable is a weak table: the \
                 fields the collector leaves in that metatable are not the same in two runs",
            ),
            (
                "markdown.select(under_block, '*')",
                "markdown.select: blocks[1] is a table whose metatable is a weak table: the \
                 fields the collector leaves in that metatable are not the same in two runs",
            ),
        ],
    );
}

#[test]
fn a_list_that_contains_itself_is_refused() {
    let vm = markdown_vm();
    vm.exec(
        "loop = { { kind = 'section', title = 'A', source = '# A\\n' } }\n\
         loop[1].blocks = loop",
    );
    assert_raises(
        &vm,
        &[
            (
                "markdown.select(loop, 'fence')",
                "markdown.select: blocks[1].blocks contains itself",
            ),
            (
                "markdown.select(loop, '*')",
                "markdown.select: blocks[1].blocks contains itself",
            ),
            (
                "markdown.section(loop, '//A[2]')",
                "markdown.section: blocks[1].blocks contains itself",
            ),
            (
                "markdown.render(loop)",
                "markdown.render: blocks[1].blocks contains itself",
            ),
        ],
    );
}

#[test]
fn a_list_nested_past_the_depth_limit_is_refused() {
    let vm = markdown_vm();
    // `deep(n)` is a list nested `n` lists deep, the list given being
    // level 1.
    vm.exec(
        "function deep(levels)\n\
           local list = {}\n\
           for _ = 2, levels do\n\
             list = { { kind = 'section', level = 1, title = 'A', source = '# A\\n', blocks = list } }\n\
           end\n\
           return list\n\
         end",
    );
    assert_values(
        &vm,
        &[
            ("#markdown.select(deep(127), 'section')", "126"),
            ("#markdown.select(deep(127), '*')", "126"),
            ("#markdown.render(deep(127))", "504"),
        ],
    );
    let name = format!("blocks{}", "[1].blocks".repeat(127));
    assert_raises(
        &vm,
        &[
            (
                "markdown.select(deep(128), 'section')",
                &format!("markdown.select: {name} is nested more than 127 levels deep"),
            ),
            (
                "markdown.section(deep(128), '//A[1]')",
                &format!("markdown.section: {name} is nested more than 127 levels deep"),
            ),
            (
                "markdown.render(deep(128))",
                &format!("markdown.render: {name} is nested more than 127 levels deep"),
            ),
        ],
    );
}

#[test]
fn a_shared_mode_scanned_past_the_budget_is_refused() {
    // Three blocks share a metatable whose `__mode` of 512 KiB makes none
    // of them weak. The walk scans it for each: 1.5 MiB against the 1 MiB
    // of text a 1 MiB heap allows. One block is within it.
    let vm = TestVm::new()
        .limits(1024 * 1024, DEFAULT_LUA_LOG_EVENTS)
        .shims()
        .build();
    vm.exec(
        "local meta = { __mode = string.rep('x', 2^19) }\n\
         local function prose() return setmetatable({ kind = 'prose', source = 'a\\n' }, meta) end\n\
         one = { prose() }\n\
         three = { prose(), prose(), prose() }",
    );
    assert_eq!(encoded(&vm, "markdown.render(one)"), "a\n");
    assert_raises(
        &vm,
        &[(
            "markdown.render(three)",
            "markdown.render: blocks are too large to walk",
        )],
    );
}

#[test]
fn a_shared_list_walked_past_the_budget_is_refused() {
    // 17 levels of a section that holds the level below twice: 35 tables
    // in memory and about 260,000 blocks in the walk, more than the
    // 131,072 a 1 MiB heap allows.
    let vm = TestVm::new()
        .limits(1024 * 1024, DEFAULT_LUA_LOG_EVENTS)
        .shims()
        .build();
    vm.exec(
        "shared = {}\n\
         for _ = 1, 17 do\n\
           local section = { kind = 'section', level = 1, title = 'A', source = '# A\\n', blocks = shared }\n\
           shared = { section, section }\n\
         end",
    );
    assert_raises(
        &vm,
        &[
            (
                "markdown.select(shared, 'fence')",
                "markdown.select: blocks are too large to walk",
            ),
            (
                "markdown.section(shared, '//B')",
                "markdown.section: blocks are too large to walk",
            ),
            (
                "markdown.render(shared)",
                "markdown.render: blocks are too large to walk",
            ),
        ],
    );
}

#[test]
fn a_shared_chain_of_views_walked_past_the_budget_is_refused() {
    // `chain` is 100 views over one block, so the read of it passes 100
    // views. A list that holds it 2,000 times has 2,000 blocks and 200,000
    // views in the walk, more than the 131,072 values a 1 MiB heap allows.
    // The same count of the block itself is within it.
    let vm = TestVm::new()
        .limits(1024 * 1024, DEFAULT_LUA_LOG_EVENTS)
        .shims()
        .build();
    vm.exec(
        "local block = { kind = 'prose', source = 'a\\n' }\n\
         local chain = block\n\
         for _ = 1, 100 do\n\
           chain = setmetatable({}, { __index = chain, __metatable = 'view' })\n\
         end\n\
         plain, viewed = {}, {}\n\
         for i = 1, 2000 do plain[i], viewed[i] = block, chain end",
    );
    assert_values(&vm, &[("#markdown.render(plain)", "5999")]);
    assert_raises(
        &vm,
        &[(
            "markdown.render(viewed)",
            "markdown.render: blocks are too large to walk",
        )],
    );
}
