//! Timeouts on the wait shims: `opts.timeout` on `tasks.join_any` returns
//! `nil` when the internal timer wins and the members keep running (no
//! the `tasks_live` code at chain end); on `tasks.join` it returns `results,
//! timed_out` with the unfinished members absent. When a member wins the
//! shim cancels the timer and its leaf work is dropped. The timer is an
//! effect-backed entry the author never sees: `tasks.pending` and a status
//! table's `tasks` list omit it, it reports no task observations, and it
//! has no inbox, so a send to it is refused.
//!
//! A slow member parks on a model round the rig holds while it answers the
//! timer, then releases; a timer that must not win is held instead.

use std::num::NonZeroUsize;

use super::context::task;
use super::scheduler::{asks, is_timer, scheduler_scenario};
use super::tasks::TaskRecorder;
use super::waits::tasks_prompt;
use super::*;
use crate::execute::scheduler::test_hooks::TaskState;
use crate::test_support::rig::Rig;

#[test]
fn join_any_returns_nil_when_the_timer_wins_and_the_member_keeps_running() {
    // The child parks on a held model round; a 50ms wait times out and
    // returns nil, the child is still running, and a second untimed wait
    // delivers it once the round is released - so nothing leaks at chain
    // end.
    let gateway = ScriptedChat::new(vec![text("slow answer")]);
    let md = tasks_prompt(
        "local t = tasks.spawn('../Child')\n\
         local first, ok, result = tasks.join_any({ t }, { timeout = 0.05 })\n\
         log('timed out first=' .. tostring(first) .. ' ok=' .. tostring(ok) .. ' result=' .. tostring(result))\n\
         local s = tasks.status(t)\n\
         log('after state=' .. s.state .. ' blocked=' .. tostring(s.blocked))\n\
         assert(#tasks.pending() == 1, 'the child is the only pending task')\n\
         local second, ok2, result2 = tasks.join_any({ t })\n\
         assert(second.task == t.task and ok2 and result2 == 'slow answer', tostring(result2))\n\
         return 'done'",
        &[("Child", "return models.infer('slow please')")],
    );
    let mut rig = Rig::start(
        scheduler_scenario(md)
            .chat(&gateway)
            .hold(asks("slow please")),
    );
    rig.settle();
    rig.release(asks("slow please"));
    let mut rig = rig.finish();
    assert_eq!(rig.trace().text(), "done", "a timed-out wait leaks nothing");
    let recorder = TaskRecorder::replayed(rig.trace());
    assert_eq!(
        recorder.logs("Main"),
        vec![
            "timed out first=nil ok=nil result=nil".to_owned(),
            "after state=running blocked=chat".to_owned(),
        ],
        "the timed-out wait returns nil and the member keeps running"
    );
    // The timer took the owner's next child index after the child, and
    // its firing was delivered to the wait.
    assert_eq!(
        rig.task_state_for_test(&task("0.1")),
        Some(TaskState::Delivered { ok: true }),
        "the fired timer's entry was delivered to the wait"
    );
    assert!(
        recorder.observations_of(&task("0.1")).is_empty(),
        "the internal timer reports no task observations: {:?}",
        recorder.records()
    );
}

#[test]
fn join_any_cancels_the_timer_when_a_member_wins() {
    // The child returns at once; the wait's 30s timer is held and never
    // fires: the shim cancels it, its entry is `Canceled`, and the run
    // ends without waiting on it or leaking it.
    let md = tasks_prompt(
        "local t = tasks.spawn('../Child')\n\
         local first, ok, result = tasks.join_any({ t }, { timeout = 30 })\n\
         assert(first.task == t.task and ok and result == 'quick', tostring(result))\n\
         assert(#tasks.pending() == 0, 'nothing is pending')\n\
         return 'done'",
        &[("Child", "return 'quick'")],
    );
    let mut rig = Rig::run(scheduler_scenario(md).hold(is_timer));
    assert_eq!(
        rig.trace().text(),
        "done",
        "a canceled timer is not a leaked task"
    );
    assert_eq!(
        rig.task_state_for_test(&task("0.1")),
        Some(TaskState::Canceled),
        "the member's win canceled the timer"
    );
    let recorder = TaskRecorder::replayed(rig.trace());
    assert!(
        recorder.observations_of(&task("0.1")).is_empty(),
        "the internal timer reports no task observations: {:?}",
        recorder.records()
    );
}

#[test]
fn a_send_to_the_internal_timer_of_a_timed_join_any_raises_task_not_owned() {
    // The timer has no inbox, whether the member won and the shim
    // canceled it or it fired first and the wait returned nil.
    let send = "local ok, err = pcall(tasks.send, '0.1', 'x')\n";
    let md = tasks_prompt(
        &format!(
            "local t = tasks.spawn('../Child')\n\
             tasks.join_any({{ t }}, {{ timeout = 30 }})\n\
             {send}\
             return tostring(ok) .. ' ' .. err.kind"
        ),
        &[("Child", "return 'quick'")],
    );
    let mut rig = Rig::run(scheduler_scenario(md).hold(is_timer));
    assert_eq!(
        rig.trace().text(),
        "false task_not_owned",
        "the canceled timer refuses the send"
    );
    assert_eq!(
        rig.task_state_for_test(&task("0.1")),
        Some(TaskState::Canceled)
    );

    let gateway = ScriptedChat::new(vec![text("slow answer")]);
    let md = tasks_prompt(
        &format!(
            "local t = tasks.spawn('../Child')\n\
             tasks.join_any({{ t }}, {{ timeout = 0.05 }})\n\
             {send}\
             tasks.join_any({{ t }})\n\
             return tostring(ok) .. ' ' .. err.kind"
        ),
        &[("Child", "return models.infer('slow please')")],
    );
    let mut rig = Rig::start(
        scheduler_scenario(md)
            .chat(&gateway)
            .hold(asks("slow please")),
    );
    rig.settle();
    rig.release(asks("slow please"));
    let mut rig = rig.finish();
    assert_eq!(
        rig.trace().text(),
        "false task_not_owned",
        "the fired timer refuses the send"
    );
    assert_eq!(
        rig.task_state_for_test(&task("0.1")),
        Some(TaskState::Delivered { ok: true })
    );
}

#[test]
fn join_returns_timed_out_with_the_unfinished_members_absent() {
    // Quick returns at once; Slow parks on a held model round. A 50ms
    // `join` returns Quick's entry, no entry for Slow, and
    // `timed_out = true`; Slow keeps running and, once its round is
    // released, a second untimed `join` delivers it with
    // `timed_out = false`.
    let gateway = ScriptedChat::new(vec![text("slow answer")]);
    let md = tasks_prompt(
        "local q = tasks.spawn('../Quick')\n\
         local s = tasks.spawn('../Slow')\n\
         local results, timed_out = tasks.join({ q, s }, { timeout = 0.05 })\n\
         log('timed_out=' .. tostring(timed_out) .. ' n=' .. #results\n\
           .. ' quick=' .. tostring(results[1] and results[1].result)\n\
           .. ' slow=' .. tostring(results[2]))\n\
         assert(tasks.status(s).state == 'running', 'slow keeps running')\n\
         local rest, timed_out2 = tasks.join({ s })\n\
         log('rest timed_out=' .. tostring(timed_out2) .. ' slow=' .. tostring(rest[1].result))\n\
         return 'done'",
        &[
            ("Quick", "return 'quick'"),
            ("Slow", "return models.infer('slow please')"),
        ],
    );
    let mut rig = Rig::start(
        scheduler_scenario(md)
            .chat(&gateway)
            .hold(asks("slow please")),
    );
    rig.settle();
    rig.release(asks("slow please"));
    let rig = rig.finish();
    assert_eq!(rig.trace().text(), "done", "a timed-out join leaks nothing");
    assert_eq!(
        TaskRecorder::replayed(rig.trace()).logs("Main"),
        vec![
            "timed_out=true n=1 quick=quick slow=nil".to_owned(),
            "rest timed_out=false slow=slow answer".to_owned(),
        ]
    );
}

#[test]
fn join_cancels_the_timer_when_every_member_finishes() {
    // Both members return at once under a held 30s timer: every entry is
    // present, `timed_out` is false, and the timer (the owner's third
    // child) is canceled rather than waited out or leaked.
    let md = tasks_prompt(
        "local a = tasks.spawn('../Alpha')\n\
         local b = tasks.spawn('../Beta')\n\
         local results, timed_out = tasks.join({ a, b }, { timeout = 30 })\n\
         assert(timed_out == false, 'no timeout')\n\
         assert(#results == 2 and results[1].result == 'alpha' and results[2].result == 'beta')\n\
         assert(#tasks.pending() == 0, 'nothing is pending')\n\
         return 'done'",
        &[("Alpha", "return 'alpha'"), ("Beta", "return 'beta'")],
    );
    let mut rig = Rig::run(scheduler_scenario(md).hold(is_timer));
    assert_eq!(
        rig.trace().text(),
        "done",
        "a canceled timer is not a leaked task"
    );
    assert_eq!(
        rig.task_state_for_test(&task("0.2")),
        Some(TaskState::Canceled)
    );
}

#[test]
fn the_timer_is_invisible_to_pending_and_to_a_status_tasks_list() {
    // The child waits on its grandchild under a held 30s timer while the
    // grandchild's model round is held too: the parent reads the child's
    // status mid-wait and sees one owned task (the grandchild), never the
    // timer; the child's own `pending` mid-wait cannot be read, so the
    // parent's view is the proof. Releasing the round lets the grandchild
    // win.
    let gateway = ScriptedChat::new(vec![text("slow answer")]);
    let md = tasks_prompt(
        "local c = tasks.spawn('../Child')\n\
         store.write('park', 'x')\n\
         local s = tasks.status(c)\n\
         log('child blocked=' .. tostring(s.blocked) .. ' tasks=' .. #s.tasks .. ' first=' .. tostring(s.tasks[1]))\n\
         local _, ok, result = tasks.join_any({ c })\n\
         assert(ok, tostring(result))\n\
         return result",
        &[
            (
                "Child",
                "local g = tasks.spawn('../Grandchild')\n\
                 local first = tasks.join_any({ g }, { timeout = 30 })\n\
                 assert(first.task == g.task, 'the grandchild wins')\n\
                 return 'child done'",
            ),
            ("Grandchild", "return models.infer('slow please')"),
        ],
    );
    let slow = asks("slow please");
    let mut rig = Rig::start(
        scheduler_scenario(md)
            .chat(&gateway)
            .hold(move |effect| is_timer(effect) || slow(effect)),
    );
    rig.settle();
    rig.release(asks("slow please"));
    let rig = rig.finish();
    assert_eq!(rig.trace().text(), "child done");
    assert_eq!(
        TaskRecorder::replayed(rig.trace()).logs("Main"),
        vec!["child blocked=tasks tasks=1 first=0.0.0".to_owned()],
        "the child's status lists the grandchild alone, not its timer"
    );
}

#[test]
fn the_timeout_option_is_validated_at_the_call_site() {
    let md = tasks_prompt(
        "local t = tasks.spawn('../Child')\n\
         local ok1, e1 = pcall(tasks.join_any, { t }, { timeout = 'soon' })\n\
         assert(not ok1 and e1.kind == 'lua', tostring(e1))\n\
         local ok2, e2 = pcall(tasks.join, { t }, { timeout = -1 })\n\
         assert(not ok2 and e2.kind == 'lua', tostring(e2))\n\
         local ok3, e3 = pcall(tasks.join_any, { t }, 'opts')\n\
         assert(not ok3 and e3.kind == 'lua', tostring(e3))\n\
         local ok4, e4 = pcall(tasks.join_any, { t }, { timeout = 0/0 })\n\
         assert(not ok4 and e4.kind == 'lua', tostring(e4))\n\
         local _, ok, result = tasks.join_any({ t })\n\
         assert(ok and result == 'quick', tostring(result))\n\
         return tostring(e1) .. '|' .. tostring(e2) .. '|' .. tostring(e3) .. '|' .. tostring(e4)",
        &[("Child", "return 'quick'")],
    );
    let mut rig = Rig::run(scheduler_scenario(md));
    let out = rig.trace().text();
    let parts: Vec<&str> = out.split('|').collect();
    assert_eq!(parts.len(), 4, "{out}");
    assert!(parts[0].contains("timeout must be a number"), "{out}");
    assert!(parts[1].contains("-1"), "{out}");
    assert!(parts[2].contains("opts must be a table"), "{out}");
    assert!(parts[3].contains("timeout"), "{out}");
    // A rejected option starts no timer: the child is the run's only task.
    assert_eq!(rig.task_state_for_test(&task("0.1")), None);
}

#[test]
fn a_wait_with_an_option_it_does_not_take_is_refused_and_starts_no_timer() {
    let md = tasks_prompt(
        "local t = tasks.spawn('../Child')\n\
         local ok1, e1 = pcall(tasks.join_any, { t }, { timout = 5 })\n\
         assert(not ok1 and e1.kind == 'lua', tostring(e1))\n\
         local ok2, e2 = pcall(tasks.join, { t }, { timeout = 5, mode = 'all' })\n\
         assert(not ok2 and e2.kind == 'lua', tostring(e2))\n\
         local _, ok, result = tasks.join_any({ t })\n\
         assert(ok and result == 'quick', tostring(result))\n\
         return tostring(e1) .. '|' .. tostring(e2)",
        &[("Child", "return 'quick'")],
    );
    let mut rig = Rig::run(scheduler_scenario(md));
    let out = rig.trace().text();
    let parts: Vec<&str> = out.split('|').collect();
    assert_eq!(parts.len(), 2, "{out}");
    assert!(
        parts[0].contains("tasks.join_any: unknown key \"timout\"; the accepted key is timeout"),
        "{out}"
    );
    assert!(
        parts[1].contains("tasks.join: unknown key \"mode\"; the accepted key is timeout"),
        "{out}"
    );
    // A refused option starts no timer: the child is the run's only task.
    assert_eq!(rig.task_state_for_test(&task("0.1")), None);
}

#[test]
fn timed_wait_inside_a_task_under_concurrency_one_wakes_and_cancels_slow_child() {
    // Under max_concurrency = 1, Outer (`0.0`) holds the single slot, spawns
    // Slow (`0.0.0`), and waits with `{ timeout = 0.05 }`. Outer releases its
    // slot while parked so Slow can take it and block on `models.infer`. When
    // the timer fires, Outer must reclaim its slot bypassing `can_admit` so it
    // wakes immediately and cancels Slow instead of deadlocking behind Slow.
    let gateway = ScriptedChat::new(vec![text("never used")]);
    let md = tasks_prompt(
        "local outer = tasks.spawn('../Outer')\n\
         local _, ok, result = tasks.join_any({ outer })\n\
         assert(ok, tostring(result))\n\
         return result",
        &[
            (
                "Outer",
                "local slow = tasks.spawn('../Slow')\n\
                 local winner = tasks.join_any({ slow }, { timeout = 0.05 })\n\
                 assert(winner == nil, 'timer must win over blocked child')\n\
                 tasks.cancel(slow)\n\
                 local _, ok, err = tasks.join_any({ slow })\n\
                 assert(not ok and err.kind == 'canceled', tostring(err))\n\
                 return 'timed-out-and-canceled'",
            ),
            ("Slow", "return models.infer('slow child')"),
        ],
    );
    let limits = RunLimits {
        max_concurrency: NonZeroUsize::MIN,
        ..RunLimits::default()
    };
    let mut rig = Rig::start(
        scheduler_scenario(md)
            .limits(limits)
            .chat(&gateway)
            .hold(|effect| asks("slow child")(effect) || is_timer(effect)),
    );
    rig.settle();
    assert_eq!(
        rig.scheduler_for_test().task_state_for_test(&task("0.0.0")),
        Some(TaskState::Running),
        "Slow holds the single admission slot while blocked on its model round"
    );
    rig.release(is_timer);
    rig.settle();
    assert_eq!(
        rig.scheduler_for_test().task_state_for_test(&task("0.0.0")),
        Some(TaskState::Canceled),
        "firing the timer must wake Outer past max_concurrency = 1 so Outer cancels Slow"
    );
    assert_eq!(rig.finish().trace().text(), "timed-out-and-canceled");
}

#[test]
fn dropped_timer_while_owner_is_queued_between_join_rounds_raises_canceled() {
    // Under max_concurrency = 1:
    // 1. Main spawns Watcher (`0.0`) and Outer (`0.1`), then parks on `ready_to_send`.
    // 2. Watcher parks on `tasks.receive()` (releasing the single slot).
    // 3. Outer spawns Fast (`0.1.0`) and Slow (`0.1.1`) and enters `tasks.join`
    //    with a 30s timer (`0.1.2`), releasing the single slot.
    // 4. Fast takes the slot and blocks on `models.infer('fast')`.
    // 5. Main wakes from `ready_to_send`, sends to Watcher (queuing Watcher in
    //    `resuming` ahead of Outer), and waits on Outer + Watcher.
    // 6. Fast completes -> Outer enters `resuming` behind Watcher -> Watcher takes
    //    the single slot and blocks on `models.infer('watcher')`, leaving Outer
    //    `Parked::Queued` between `tasks.join` rounds with its timer still live.
    // 7. Dropping Outer's timer must wake Outer out of `Parked::Queued` and
    //    cause Round 2 of `tasks.join` to raise `canceled`, never `timed_out = true`.
    let gateway = ScriptedChat::new(vec![text("go"), text("fast-done"), text("watcher-done")]);
    let md = tasks_prompt(
        "local watcher = tasks.spawn('../Watcher')\n\
         local outer = tasks.spawn('../Outer')\n\
         models.infer('ready_to_send')\n\
         tasks.send(watcher, 'wake')\n\
         local _, ok, err = tasks.join_any({ outer })\n\
         local _, wok, wres = tasks.join_any({ watcher })\n\
         assert(wok and wres == 'watcher-done', tostring(wres))\n\
         return tostring(ok) .. ':' .. (ok and tostring(err) or err.kind)",
        &[
            ("Watcher", "tasks.receive()\nreturn models.infer('watcher')"),
            (
                "Outer",
                "local fast = tasks.spawn('../Fast')\n\
                 local slow = tasks.spawn('../Slow')\n\
                 local results, timed_out = tasks.join({ fast, slow }, { timeout = 30 })\n\
                 tasks.cancel(slow)\n\
                 tasks.join_any({ slow })\n\
                 return 'returned:' .. tostring(timed_out) .. ':' .. tostring(results[1].result)",
            ),
            ("Fast", "return models.infer('fast')"),
            ("Slow", "return models.infer('slow')"),
        ],
    );
    let limits = RunLimits {
        max_concurrency: NonZeroUsize::MIN,
        ..RunLimits::default()
    };
    let mut rig = Rig::start(
        scheduler_scenario(md)
            .limits(limits)
            .chat(&gateway)
            .hold(|effect| {
                asks("ready_to_send")(effect)
                    || asks("fast")(effect)
                    || asks("watcher")(effect)
                    || is_timer(effect)
            }),
    );
    // Watcher parks on receive, Outer parks on join, Fast blocks, Main parks.
    rig.settle();
    // Step 1: Main sends to Watcher (Watcher enters resuming ahead of Outer).
    rig.release(asks("ready_to_send"));
    rig.settle();
    // Step 2: Fast finishes -> Outer enters resuming behind Watcher -> Watcher takes the 1 slot.
    rig.release(asks("fast"));
    rig.settle();
    // Step 3: Drop Outer's timer while Outer is Parked::Queued and Watcher holds the 1 slot.
    rig.drop_held(is_timer);
    rig.settle();
    // Outer must already have woken past max_concurrency = 1 and ended with canceled (not waiting on Watcher).
    assert_eq!(
        rig.scheduler_for_test().task_state_for_test(&task("0.1")),
        Some(TaskState::Delivered { ok: false }),
        "dropping the timer must wake Outer out of Parked::Queued and fail Outer with canceled"
    );
    // Step 4: Release Watcher so Main finishes and reports Outer's outcome.
    rig.release(asks("watcher"));
    assert_eq!(
        rig.finish().trace().text(),
        "false:canceled",
        "dropping the timer while Outer is Parked::Queued must raise canceled, not return timed_out = true"
    );
}
