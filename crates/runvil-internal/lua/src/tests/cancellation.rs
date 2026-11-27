//! Cooperative cancellation: the cancellation hook aborts a canceled block,
//! and the coroutine shim's `pcall` and `xpcall` neither swallow
//! cancellation nor change an uncanceled failure.

use std::sync::atomic::AtomicBool;

use mlua::{HookTriggers, MultiValue, VmState};
use runvil_types::ids::TaskId;

use super::*;
use crate::error::{make_tool_loop_exhausted_error, root_text};
use crate::meta_names::MetaNames;
use crate::protocol::{Answer, TaskDelivery, YieldParse};
use crate::test_vm::offer_set;

#[test]
fn long_running_lua_block_cancels_cooperatively() {
    use runvil_types::cancel::CancelHandle;

    // An unbounded loop that, without cooperative cancellation, would run
    // forever: no instruction ceiling ends it. With the cancel flag set, the
    // very first instruction-hook firing aborts it; the hook's error is the
    // raw cancellation message, which the VM classifies as a
    // `Canceled` failure once the flag is observed set.
    let program = LuaProgram::compile(
        "local n = 0\nwhile true do n = n + 1 end",
        "prompt",
        "cancel loop",
        NonZeroU32::MIN,
    )
    .expect("an infinite loop still compiles");

    let handle = CancelHandle::new();
    handle.cancel();

    let lua = Lua::new();
    let hook = install_cancel_hook(&lua).expect("hook installs on a fresh VM");
    hook.set_cancel(handle);
    let func = program
        .load(&lua)
        .expect("compiled bytecode loads into a fresh VM");
    let outcome = func.call::<()>(());

    assert!(
        hook.is_canceled(),
        "the hook reports the installed flag as set"
    );
    let raw = outcome
        .expect_err("a canceled loop cannot finish")
        .to_string();
    assert!(
        raw.contains("lua execution canceled"),
        "the hook aborts the chunk under the cancel flag, got {raw}"
    );
}

#[test]
fn a_pre_canceled_run_aborts_a_tight_loop_promptly() {
    use runvil_types::cancel::CancelHandle;

    // No instruction ceiling aborts a runaway block; the cancel flag,
    // polled by the instruction hook, is the kill switch. With the flag set
    // before the chunk starts, the first hook firing inside a tight
    // `while true do end` aborts it.
    let handle = CancelHandle::new();
    handle.cancel();

    let vm = TestVm::new().build();
    vm.set_cancel(handle);
    let outcome = run_scalar(&vm, &program("while true do end"), &null_emitter(), "Loop");

    vm.teardown();
    assert!(
        outcome.as_ref().err() == Some(&Error::canceled()),
        "expected Canceled, got {outcome:?}"
    );
}

/// Starts `source` as a block coroutine on a shim VM whose run is already
/// canceled.
#[track_caller]
fn start_canceled_block(source: &str) -> Result<CoroStep> {
    let handle = runvil_types::cancel::CancelHandle::new();
    handle.cancel();
    let vm = TestVm::new().shims().build();
    vm.set_cancel(handle);
    vm.start_block_coro(&program(source))
}

#[test]
fn a_canceled_run_unwinds_through_an_author_pcall_loop() {
    let outcome = start_canceled_block("while true do pcall(function() while true do end end) end");
    assert!(
        outcome.as_ref().err() == Some(&Error::canceled()),
        "an author pcall must not swallow cancellation, got {outcome:?}"
    );

    // A loop suspended inside its pcall when the run is canceled: the
    // failed answer the pcall raises again is the answer's own error table,
    // and the block still ends canceled.
    let handle = runvil_types::cancel::CancelHandle::new();
    let vm = TestVm::new().shims().build();
    vm.set_cancel(handle.clone());
    let waiting = program("while true do pcall(models.infer, 'hi') end");
    let CoroStep::Yielded(thread, _) = vm
        .start_block_coro(&waiting)
        .expect("the block suspends on its infer")
    else {
        panic!("the infer shim must suspend the block");
    };
    handle.cancel();
    let timeout =
        runvil_types::error::make_failure_error(ErrorCode::Timeout, "the model timed out");
    let outcome = vm.resume_block_coro_answer(&waiting, &thread, Err(timeout));
    assert!(
        outcome.as_ref().err() == Some(&Error::canceled()),
        "a failed answer must not replace cancellation, got {outcome:?}"
    );
}

#[test]
fn a_canceled_run_unwinds_through_an_author_xpcall_loop() {
    let outcome = start_canceled_block(
        "while true do xpcall(function() while true do end end, function(e) return e end) end",
    );
    assert!(
        outcome.as_ref().err() == Some(&Error::canceled()),
        "an author xpcall with a message handler must not swallow cancellation, got {outcome:?}"
    );
}

#[test]
fn a_canceled_run_ends_an_engine_function_at_its_read_of_a_metatable() {
    // Each block is far short of the instructions between two runs of the
    // hook, so the hook does not run in it: the Engine function polls the
    // flag itself, before it reads the metatable.
    for source in [
        "return json.encode(setmetatable({}, {}))",
        "return json.encode(1, setmetatable({}, {}))",
        "return json.encode(setmetatable({}, { __mode = 'k' }), { debug = true })",
        "return json.encode_lines(setmetatable({}, {}))",
        "return json.encode_lines({}, setmetatable({}, {}))",
        "for _ in pairs(setmetatable({}, {})) do end",
        "tasks.join(setmetatable({ 'a' }, {}))",
        "tasks.fanout(function() end, setmetatable({ 'a' }, {}))",
        "tools.offer(setmetatable({}, {}))",
        "next(setmetatable({}, {}))",
        "local walk = { __pairs = function() return function() end end }\n\
         for _ in pairs(setmetatable({}, setmetatable(walk, {}))) do end",
        "tools.adhoc(setmetatable({ name = 'n', description = 'd' }, {}), function() end)",
        "local parameters = { p = setmetatable({ 'string' }, {}) }\n\
         tools.adhoc({ name = 'n', description = 'd', parameters = parameters }, function() end)",
        "local parameters = setmetatable({ p = 'string' }, {})\n\
         tools.adhoc({ name = 'n', description = 'd', parameters = parameters }, function() end)",
        "markdown.render(setmetatable({}, {}))",
        "markdown.render({ setmetatable({ kind = 'prose', source = 'x' }, {}) })",
        "markdown.select(setmetatable({}, {}), '*')",
        "markdown.section_or(setmetatable({}, {}), '/t')",
        "markdown.section({ setmetatable({ kind = 'section', title = 't', source = 's' }, {}) }, '/t')",
        "local parameters = { type = 'object', properties = setmetatable({}, {}) }\n\
         tools.adhoc({ name = 'n', description = 'd', parameters = parameters }, function() end)",
        "var.x = setmetatable({}, {})",
        "messages:append({ role = 'user', content = 'u', meta = setmetatable({}, {}) })",
        "messages:user('u', setmetatable({}, {}))",
        "local record = setmetatable({ role = 'user', content = 'c' }, {})\n\
         messages:user('u')\n\
         models.compact(function() messages:replace(1, 1, record) end, 'r')",
        "local walk = function(opts) setmetatable(opts, nil) return function() end end\n\
         tasks.spawn('a', setmetatable({}, { __pairs = walk }))",
        "messages:user('u')\n\
         models.loop(function() end)",
        "sys = { taskid = '0' }\n\
         setmetatable(compactors, {})\n\
         messages:user('u')\n\
         models.loop()",
        "return json.encode({ setmetatable({}, {}) })",
        "return json.encode({ [true] = setmetatable({}, {}) }, { debug = true })",
        "local section = { kind = 'section', title = 't', source = 's' }\n\
         section.blocks = setmetatable({}, {})\n\
         return markdown.render({ section })",
        "local section = { kind = 'section', title = 't', source = 's' }\n\
         section.blocks = setmetatable({}, {})\n\
         markdown.section_or({ section }, '/u')",
        "local section = { kind = 'section', title = 't', source = 's' }\n\
         section.blocks = setmetatable({}, {})\n\
         markdown.select({ section }, '*')",
    ] {
        let finished = TestVm::new()
            .shims()
            .build()
            .start_block_coro(&program(source));
        assert!(
            finished.is_ok(),
            "{source} must not fail with no cancel, got {finished:?}"
        );
        let outcome = start_canceled_block(source);
        assert_eq!(outcome.as_ref().err(), Some(&Error::canceled()), "{source}");
    }
    // Each of the three fields is read after a poll of its own.
    let handle = runvil_types::cancel::CancelHandle::new();
    handle.cancel();
    let lua = Lua::new();
    install_cancel_hook(&lua)
        .expect("hook installs on a fresh VM")
        .set_cancel(handle);
    let metatable = lua.create_table().expect("the metatable builds");
    let names = MetaNames::default();
    for (field, read) in [
        ("__mode", names.mode(&lua, &metatable)),
        ("__metatable", names.label(&lua, &metatable)),
        ("__index", names.index(&lua, &metatable)),
    ] {
        assert_eq!(
            read.map_err(|error| root_text(&error)),
            Err("lua execution canceled".to_owned()),
            "{field}"
        );
    }
}

#[test]
fn a_canceled_run_ends_the_render_of_prose_at_the_metatable_of_the_globals() {
    // The prose names a global. In the first block the global is not set,
    // so the render polls at the metatable of the globals, which is the
    // only one that the block has it read. In the second block the global
    // is a table with a metatable, and the render polls where it converts
    // that table to data.
    let rendered = |source: &str, cancel: Option<runvil_types::cancel::CancelHandle>| {
        let vm = TestVm::new().shims().build();
        if let Some(handle) = cancel {
            vm.set_cancel(handle);
        }
        vm.install_lazy_prose(|state| {
            let given = (state.globals)("given").map_err(mlua::Error::external)?;
            Ok(format!("{given:?}"))
        })
        .expect("the prose guard installs");
        vm.start_block_coro(&program(source))
    };
    for source in [
        "return prose",
        "given = setmetatable({ x = 1 }, {})\n\
         return prose",
    ] {
        let finished = rendered(source, None);
        assert!(
            finished.is_ok(),
            "{source} must not fail with no cancel, got {finished:?}"
        );
        let handle = runvil_types::cancel::CancelHandle::new();
        handle.cancel();
        let outcome = rendered(source, Some(handle));
        assert_eq!(outcome.as_ref().err(), Some(&Error::canceled()), "{source}");
    }
}

#[test]
fn a_canceled_run_refuses_a_request_at_the_conversion_of_its_arguments() {
    // The block yields its request with no read of the table in it. The
    // Engine converts that table when it parses the request, and the
    // conversion polls the flag at the metatable.
    //
    // The table of the last block holds itself in front of a table with a
    // metatable. The first walk of the conversion ends at the table that
    // holds itself, so the walk that names the fault is the first to come
    // to the metatable and to read the flag.
    //
    // Only the model loop yields a batch of a model's calls, so that
    // request is made here and no block yields it.
    const BATCH: &str = "local call = { alias = 'p/t', call_id = 'c', args = setmetatable({}, {}) }\n\
                         return { op = 'tool_calls', turn = 1, calls = { call } }";
    for (source, refused_with_no_cancel, refusal) in [
        (
            "tools.call('p/t', setmetatable({}, {}))",
            None,
            "args must be a JSON-representable table: runtime error: lua execution canceled",
        ),
        (
            "tasks.spawn('a', { item = setmetatable({}, {}) })",
            None,
            "item must be a JSON-representable value: runtime error: lua execution canceled",
        ),
        (
            "call('a', { x = setmetatable({}, {}) })",
            None,
            "runtime error: lua execution canceled",
        ),
        (
            "execute('a', { x = setmetatable({}, {}) })",
            None,
            "runtime error: lua execution canceled",
        ),
        (
            "tasks.spawn('a', { args = { x = setmetatable({}, {}) } })",
            None,
            "runtime error: lua execution canceled",
        ),
        (
            BATCH,
            None,
            "args must be a JSON-representable table: runtime error: lua execution canceled",
        ),
        (
            "local args = {}\n\
             args[1] = args\n\
             args[2] = setmetatable({}, {})\n\
             tools.call('p/t', args)",
            Some(
                "args must be a JSON-representable table: deserialize error: recursive table detected",
            ),
            "args must be a JSON-representable table: runtime error: lua execution canceled",
        ),
    ] {
        for cancels in [false, true] {
            let handle = runvil_types::cancel::CancelHandle::new();
            let vm = TestVm::new().shims().build();
            vm.set_cancel(handle.clone());
            let values = if source == BATCH {
                vm.eval::<MultiValue>(BATCH)
            } else {
                let Ok(CoroStep::Yielded(_, values)) = vm.start_block_coro(&program(source)) else {
                    panic!("{source} must yield its request");
                };
                values
            };
            if cancels {
                handle.cancel();
            }
            let refused = match vm.request_from_yield(&values) {
                YieldParse::Refused(refused) => Some(refused.message),
                YieldParse::Request(_) => None,
                YieldParse::Malformed(failure) => panic!("{source} is malformed: {failure:?}"),
            };
            let expected = if cancels {
                Some(refusal)
            } else {
                refused_with_no_cancel
            };
            assert_eq!(refused.as_deref(), expected, "{source}");
        }
    }
}

#[test]
fn a_run_canceled_while_a_fanout_waits_ends_at_the_stub_of_an_exhausted_arm() {
    // The stub of an arm that ended as `tool_loop_exhausted` shows the
    // item of the arm, which the Engine converts to data: the conversion
    // polls the flag at the metatable of the item. The flag is set while
    // the block waits on its join, and that poll is the first to read it.
    for cancels in [false, true] {
        let handle = runvil_types::cancel::CancelHandle::new();
        let vm = TestVm::new().shims().build();
        vm.set_cancel(handle.clone());
        let block = program(
            "local results = tasks.fanout('W', { setmetatable({ a = 1 }, {}) })\n\
             return results[1].text",
        );
        let task = "0.1".parse::<TaskId>().expect("a task id parses");
        let Ok(CoroStep::Yielded(thread, _)) = vm.start_block_coro(&block) else {
            panic!("the fanout must yield its spawn");
        };
        let Ok(CoroStep::Yielded(thread, _)) =
            vm.resume_block_coro_answer(&block, &thread, Ok(Answer::Spawn(task.clone())))
        else {
            panic!("the fanout must yield its join");
        };
        if cancels {
            handle.cancel();
        }
        let delivery = TaskDelivery {
            task,
            outcome: Err(make_tool_loop_exhausted_error()),
        };
        let ended = vm
            .resume_block_coro_answer(&block, &thread, Ok(Answer::JoinAny(delivery)))
            .map(|step| match step {
                CoroStep::Done(LuaBlockResult::Returned(text)) => text,
                other => panic!("the block must return, got {other:?}"),
            });
        let stub = "## {\"a\":1}\n\nUNKNOWN\n\n(section incomplete: tool loop exhausted)";
        let expected = if cancels {
            Err(Error::canceled())
        } else {
            Ok(Some(stub.to_owned()))
        };
        assert_eq!(ended, expected);
    }
}

#[test]
fn a_run_canceled_inside_the_code_of_an_offered_array_ends_at_the_check_after_that_code() {
    // `tools.offer` tests its array again after the call of its `__len`
    // and after each read through its `__index`, and that test polls the
    // flag. The run has the Pack that the second array names, so each
    // offer is taken where the code of its array sets no flag.
    for source in [
        "tools.offer(setmetatable({}, { __len = function() cancel_now() return 0 end }))",
        "tools.offer(setmetatable({}, {\n\
           __len = function() return 1 end,\n\
           __index = function() cancel_now() return 'web' end,\n\
         }))",
    ] {
        for cancels in [false, true] {
            let handle = runvil_types::cancel::CancelHandle::new();
            let vm = TestVm::new().tools(offer_set()).shims().build();
            vm.set_cancel(handle.clone());
            let cancel_now = vm
                .lua()
                .create_function(move |_, ()| {
                    if cancels {
                        handle.cancel();
                    }
                    Ok(())
                })
                .expect("the function builds");
            vm.lua()
                .globals()
                .raw_set("cancel_now", cancel_now)
                .expect("the global is set");
            let outcome = vm.start_block_coro(&program(source));
            assert_eq!(
                outcome.as_ref().err(),
                cancels.then(Error::canceled).as_ref(),
                "{source}, with a cancel: {cancels}"
            );
        }
    }
}

#[test]
fn a_pcall_failure_without_a_cancel_flag_still_returns_false_and_the_error() {
    let step = TestVm::new()
        .shims()
        .build()
        .start_block_coro(&program(
            "local ok, err = pcall(error, 'boom')\nreturn tostring(ok) .. '|' .. tostring(err)",
        ))
        .expect("a caught failure must not fail the block");
    let CoroStep::Done(LuaBlockResult::Returned(returned)) = step else {
        panic!("the block must return, got {step:?}");
    };
    assert_eq!(returned.as_deref(), Some("false|boom"));
}

#[test]
fn a_canceled_run_skips_a_looping_xpcall_message_handler() {
    let outcome = start_canceled_block(
        "xpcall(function() while true do end end, function() while true do end end)",
    );
    assert!(
        outcome.as_ref().err() == Some(&Error::canceled()),
        "a message handler must not run under cancellation, got {outcome:?}"
    );
}

#[test]
fn an_xpcall_message_handler_without_a_cancel_flag_still_receives_the_failure() {
    let step = TestVm::new()
        .shims()
        .build()
        .start_block_coro(&program(
            "local ok, handled = xpcall(error, function(e) return 'handled ' .. tostring(e) end, 'boom')\n\
             return tostring(ok) .. '|' .. tostring(handled)",
        ))
        .expect("a handled failure must not fail the block");
    let CoroStep::Done(LuaBlockResult::Returned(returned)) = step else {
        panic!("the block must return, got {step:?}");
    };
    assert_eq!(returned.as_deref(), Some("false|handled boom"));
}

#[test]
fn table_concat_raises_an_abort_inside_its_stock_call_as_it_is() {
    // The strings of a list go to the stock `table.concat` under `pcall`,
    // in a list of the replacement's own. The hook aborts once, inside
    // that call. The abort is no string, and a replacement that read it
    // as the text of the stock function's refusal would fail with other
    // words.
    let vm = TestVm::new().build();
    let aborted = Arc::new(AtomicBool::new(false));
    vm.lua()
        .set_hook(
            HookTriggers::new().every_nth_instruction(1),
            move |_lua, debug| {
                let in_stock_chunk = debug
                    .source()
                    .source
                    .is_some_and(|source| source.ends_with("__impl_stdlib_stock.lua"));
                if in_stock_chunk && !aborted.swap(true, Ordering::Relaxed) {
                    return Err(mlua::Error::runtime("aborted"));
                }
                Ok(VmState::Continue)
            },
        )
        .expect("the hook installs");
    let raised = vm.eval_err("return table.concat({ 'a', 'b' })");
    assert_eq!(root_text(&raised), "aborted");
}

#[test]
fn a_canceled_run_ends_a_sort_inside_the_copy_of_its_list() {
    // The list is made by one call, so the block reaches the sort before
    // the hook runs. The sort copies the list one item at a time, which
    // is more instructions than lie between two runs of the hook, so it
    // ends in the copy and makes no comparison. A copy in one call of
    // `table.move` runs no instruction, and the sort would go on to its
    // first comparison.
    let handle = runvil_types::cancel::CancelHandle::new();
    handle.cancel();
    let vm = TestVm::new().shims().build();
    vm.set_cancel(handle);
    let compared = Arc::new(AtomicBool::new(false));
    let compare = vm
        .lua()
        .create_function({
            let compared = compared.clone();
            move |_, ()| {
                compared.store(true, Ordering::Relaxed);
                Ok(false)
            }
        })
        .expect("the function builds");
    vm.lua()
        .globals()
        .raw_set("compare", compare)
        .expect("the global is set");
    let outcome = vm.start_block_coro(&program(
        "local list = { string.byte(string.rep('x', 20000), 1, -1) }\n\
         table.sort(list, compare)",
    ));
    assert_eq!(outcome.as_ref().err(), Some(&Error::canceled()));
    assert!(
        !compared.load(Ordering::Relaxed),
        "the copy of the list of a sort must not hold a cancel"
    );
}

#[test]
fn table_sort_writes_its_result_back_one_item_at_a_time() {
    // The hook counts the instructions of one sort of numbers alone and
    // aborts a second sort of an equal list that many instructions in,
    // less one for each item. The write of the result is the last work
    // of a sort and takes more instructions than the list has items, so
    // the abort leaves a list that is written in part. A write in one
    // call of `table.move` is one instruction: the abort would come
    // before it and leave the list as it was.
    const ITEMS: usize = 64;
    let vm = TestVm::new().build();
    let run = Arc::new(AtomicUsize::new(0));
    let stop = Arc::new(AtomicUsize::new(usize::MAX));
    vm.lua()
        .set_hook(HookTriggers::new().every_nth_instruction(1), {
            let (run, stop) = (run.clone(), stop.clone());
            move |_lua, _debug| {
                if run.fetch_add(1, Ordering::Relaxed) == stop.load(Ordering::Relaxed) {
                    return Err(mlua::Error::runtime("aborted"));
                }
                Ok(VmState::Continue)
            }
        })
        .expect("the hook installs");
    vm.exec(&format!(
        "whole, part = {{}}, {{}}\n\
         for k = 1, {ITEMS} do whole[k], part[k] = {ITEMS} + 1 - k, {ITEMS} + 1 - k end"
    ));
    run.store(0, Ordering::Relaxed);
    vm.exec("table.sort(whole)");
    let instructions = run.swap(0, Ordering::Relaxed);
    stop.store(instructions - ITEMS, Ordering::Relaxed);
    let raised = vm.eval_err("table.sort(part)");
    assert_eq!(root_text(&raised), "aborted");
    stop.store(usize::MAX, Ordering::Relaxed);
    let part = vm.eval::<Vec<usize>>("return part");
    let written = part
        .iter()
        .zip(1..)
        .take_while(|(item, place)| *item == place)
        .count();
    let unwritten = (written + 1..=ITEMS)
        .map(|place| ITEMS + 1 - place)
        .collect::<Vec<_>>();
    assert_eq!(part[written..], unwritten);
    assert_ne!(written, 0, "the abort came before the first write");
    assert_ne!(written, ITEMS, "the abort came after the last write");
}
