//! The main chain's inbox through `RunControl::send`: each send while the
//! run waits on its inbox resumes it, a send before the run starts is
//! delivered before its first step, and a send returns false once the run
//! ends, once `run` returns a refusal, and once the Harness or its
//! unpolled `run` future is dropped; the recorder holds a sent message's
//! `InboxMessage` event after the events of the answers that landed
//! before it and ahead of the records of the step that applies it; a
//! cancel ends a run that waits for input; a stop never reaches a
//! message, whether it was sent before the stop, after it, or as the loop
//! records it, so the next `tasks.receive()` returns it; a stop first seen
//! right after the step that reissued a round drops the reissue unstarted
//! and still starts the rounds that step issued for other tasks; a send
//! while a round is out aborts it and asks again with the message, and one
//! sent once a round's answer has landed leaves that answer standing and
//! asks again; and every message a run never read comes back on its
//! report, the ones the loop never delivered last.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use harness_runner::recorder::{MemoryRecorder, Record, RecordKind};
use runvil_engine::ErrorCode;
use serde_json::json;
use tokio::sync::Notify;

use super::{
    FIRST_RUN, answers_to, bare_host, hooked_recorder, is_event, is_store_write, launch,
    main_waits, plain_harness, run_beside, setup, until,
};
use crate::scripted::{Held, ScriptedBroker, calls_hold_once, held_broker, hold_host, reply};
use crate::support::{FailingRecorder, assert_canceled};

/// A prompt that returns the first message its main chain reads.
const RECEIVES: &str = "---\nname: receives\ndescription: d\nrunvil: 0\n---\n\n\
    ## Only\n\n```lua\nreturn 'got ' .. tasks.receive()\n```\n";

/// A prompt that returns the first two messages its main chain reads.
const RECEIVES_TWICE: &str = "---\nname: receives-twice\ndescription: d\nrunvil: 0\n---\n\n\
    ## Only\n\n```lua\n\
    local first = tasks.receive()\n\
    local second = tasks.receive()\n\
    return first .. '|' .. second\n```\n";

/// A prompt that reads one message, logs that it did, writes the message
/// to the store, and returns it.
const RECEIVES_THEN_WRITES: &str = "---\nname: receives-writes\ndescription: d\nrunvil: 0\n\
    ---\n\n\
    ## Only\n\n```lua\n\
    local text = tasks.receive()\n\
    log('read')\n\
    store.write('note.md', text)\n\
    return text\n```\n";

/// A model loop under a `pcall` with the held tool advertised, then the
/// next message the main chain reads, beside how the loop ended.
const LOOPS_THEN_RECEIVES: &str = "---\nname: loops-receives\ndescription: d\nrunvil: 0\n\
    uses:\n  - tests/harness\n---\n\n\
    ## Only\n\n```lua\n\
    tools.offer('harness/hold')\n\
    messages:user('hold')\n\
    local ok, err = pcall(models.loop)\n\
    return tostring(ok) .. ':' .. err.kind .. '|' .. tasks.receive()\n```\n";

/// A model loop over one user message that returns the loop's final
/// reply.
const LOOPS: &str = "---\nname: loops\ndescription: d\nrunvil: 0\n---\n\n\
    ## Only\n\n```lua\n\
    messages:user('hi')\n\
    models.loop()\n\
    return messages[#messages].content\n```\n";

/// A model loop under a `pcall`, then the next two messages the main chain
/// reads, beside how the loop ended.
const LOOPS_THEN_RECEIVES_TWICE: &str = "---\nname: loops-receives-twice\ndescription: d\n\
    runvil: 0\n---\n\n\
    ## Only\n\n```lua\n\
    messages:user('hold')\n\
    local ok, err = pcall(models.loop)\n\
    local first = tasks.receive()\n\
    local second = tasks.receive()\n\
    return tostring(ok) .. ':' .. err.kind .. '|' .. first .. '|' .. second\n```\n";

/// A main section that spawns a child looping under a `pcall`, sends the
/// child the first message the main chain reads, and returns the child's
/// report of how its loop ended.
const STEERS_A_CHILD: &str = "---\nname: steers-child\ndescription: d\nrunvil: 0\n---\n\n\
    ## Main\n\n```lua\n\
    local child = tasks.spawn('../Child')\n\
    tasks.send(child, (tasks.receive()))\n\
    local _t, _ok, report = tasks.join_any({ child })\n\
    return report\n```\n\n\
    ## Child\n\n```lua\n\
    messages:user('hold')\n\
    local ok, err = pcall(models.loop)\n\
    return tostring(ok) .. ':' .. err.kind\n```\n";

/// A main section that spawns a child looping under a `pcall`, sends the
/// child the first message the main chain reads, runs its own model loop,
/// and returns its final reply beside the child's report of how its loop
/// ended.
const STEERS_A_CHILD_THEN_LOOPS: &str = "---\nname: steers-child-loops\ndescription: d\n\
    runvil: 0\n---\n\n\
    ## Main\n\n```lua\n\
    local child = tasks.spawn('../Child')\n\
    tasks.send(child, (tasks.receive()))\n\
    messages:user('mine')\n\
    models.loop()\n\
    local _t, _ok, report = tasks.join_any({ child })\n\
    return messages[#messages].content .. '|' .. report\n```\n\n\
    ## Child\n\n```lua\n\
    messages:user('hold')\n\
    local ok, err = pcall(models.loop)\n\
    return tostring(ok) .. ':' .. err.kind\n```\n";

/// The text of each message whose `InboxMessage` event `records` hold, in
/// record order.
fn messages(records: &[Record]) -> Vec<String> {
    records
        .iter()
        .filter(|record| is_event(record, "inbox_message"))
        .filter_map(|record| record.payload["text"].as_str().map(str::to_owned))
        .collect()
}

/// Where the first record of `records` that `wanted` takes sits, failing
/// naming `what` when there is none.
#[track_caller]
fn position(records: &[Record], what: &str, wanted: impl Fn(&Record) -> bool) -> usize {
    records
        .iter()
        .position(wanted)
        .unwrap_or_else(|| panic!("the record holds {what}: {records:?}"))
}

/// A broker whose first round replies `first` once `gate` opens, and whose
/// every later round replies `re: <last message>` at once.
fn gated_broker(gate: &Arc<Notify>) -> ScriptedBroker {
    let gate = Arc::clone(gate);
    let calls = AtomicUsize::new(0);
    ScriptedBroker::new(move |_round, messages| {
        if calls.fetch_add(1, Ordering::SeqCst) > 0 {
            let asked = messages
                .last()
                .map(|message| message.content().to_owned())
                .unwrap_or_default();
            return Box::pin(async move { reply(format!("re: {asked}")) });
        }
        let gate = Arc::clone(&gate);
        Box::pin(async move {
            gate.notified().await;
            reply("first")
        })
    })
}

#[tokio::test]
async fn each_send_while_the_run_waits_on_its_inbox_resumes_it() {
    let recorder = Arc::new(MemoryRecorder::new());
    let harness = plain_harness(&recorder, ScriptedBroker::replying(), RECEIVES_TWICE);
    let watched = Arc::clone(&recorder);

    let report = run_beside(harness, |control| async move {
        until("the main chain waits on its inbox", || {
            main_waits(&watched.records(FIRST_RUN)) == 1
        })
        .await;
        assert!(
            control.send("one".to_owned()),
            "the live run accepts the message"
        );
        until("the main chain waits on its inbox again", || {
            main_waits(&watched.records(FIRST_RUN)) == 2
        })
        .await;
        assert!(
            control.send("two".to_owned()),
            "the live run accepts the message"
        );
    })
    .await
    .expect("the run is reported");

    assert_eq!(report.result, Ok("one|two".to_owned()));
    assert!(
        report.unread.is_empty(),
        "both messages were read: {:?}",
        report.unread
    );
}

#[tokio::test]
async fn a_send_before_the_run_starts_is_delivered_before_its_first_step() {
    let recorder = Arc::new(MemoryRecorder::new());
    let harness = plain_harness(&recorder, ScriptedBroker::replying(), RECEIVES);
    assert!(
        harness.control().send("early".to_owned()),
        "a run that has not started accepts the message"
    );

    let report = harness.run().await.expect("the run is reported");

    assert_eq!(report.result, Ok("got early".to_owned()));
    let records = recorder.records(report.run_id);
    assert!(
        is_event(&records[0], "inbox_message") && records[0].payload["text"] == "early",
        "the message leads the record: {records:?}"
    );
    assert!(
        is_event(&records[1], "run_started"),
        "the run's first step comes after the message: {records:?}"
    );
    assert_eq!(
        main_waits(&records),
        0,
        "the first read found the message and never waited"
    );
}

#[tokio::test]
async fn a_send_after_the_run_ends_returns_false_and_drops_the_text() {
    let recorder = Arc::new(MemoryRecorder::new());
    let harness = plain_harness(&recorder, ScriptedBroker::replying(), RECEIVES);
    let control = harness.control();
    assert!(control.send("only".to_owned()));

    let report = harness.run().await.expect("the run is reported");

    assert_eq!(report.result, Ok("got only".to_owned()));
    assert!(
        !control.send("late".to_owned()),
        "the ended run refuses the message"
    );
    assert!(report.unread.is_empty(), "{:?}", report.unread);
    assert_eq!(
        messages(&recorder.records(report.run_id)),
        ["only"],
        "the refused text reached no record"
    );
}

#[tokio::test]
async fn a_send_returns_false_once_run_returns_a_recorder_refusal() {
    let harness = launch(
        bare_host(),
        RECEIVES,
        setup(
            Arc::new(FailingRecorder::failing_on(2)),
            ScriptedBroker::replying(),
        ),
    );
    let control = harness.control();

    let refusal = harness
        .run()
        .await
        .expect_err("the recorder refused the run's first write");

    assert_eq!(refusal.code, ErrorCode::RecorderFailed);
    assert!(
        !control.send("late".to_owned()),
        "the refused run accepts no message"
    );
}

#[test]
fn a_send_returns_false_once_the_harness_or_its_unpolled_run_future_is_dropped() {
    let recorder = Arc::new(MemoryRecorder::new());
    let harness = plain_harness(&recorder, ScriptedBroker::replying(), RECEIVES);
    let control = harness.control();
    drop(harness);
    assert!(
        !control.send("late".to_owned()),
        "the dropped Harness accepts no message"
    );

    let harness = plain_harness(&recorder, ScriptedBroker::replying(), RECEIVES);
    let control = harness.control();
    drop(harness.run());
    assert!(
        !control.send("late".to_owned()),
        "the dropped run future accepts no message"
    );
}

#[tokio::test]
async fn a_run_that_ends_before_it_starts_reports_every_message_sent_to_it_unread() {
    let recorder = Arc::new(MemoryRecorder::new());
    let harness = plain_harness(&recorder, ScriptedBroker::replying(), RECEIVES);
    let control = harness.control();
    control.cancel();
    for text in ["one", "two"] {
        assert!(control.send(text.to_owned()));
    }

    let report = harness.run().await.expect("the run is reported");

    assert_canceled(&report.result);
    assert_eq!(
        report.unread,
        ["one", "two"],
        "the run never started, so it read neither, oldest first"
    );
    assert!(
        recorder.records(report.run_id).is_empty(),
        "nothing was delivered, so nothing was recorded"
    );
    assert!(
        !control.send("late".to_owned()),
        "the ended run refuses the message"
    );
}

#[tokio::test]
async fn the_recorder_holds_a_sent_messages_event_ahead_of_the_records_of_the_step_that_applies_it()
{
    let recorder = Arc::new(MemoryRecorder::new());
    let harness = plain_harness(&recorder, ScriptedBroker::replying(), RECEIVES_THEN_WRITES);
    let watched = Arc::clone(&recorder);

    let report = run_beside(harness, |control| async move {
        until("the main chain waits on its inbox", || {
            main_waits(&watched.records(FIRST_RUN)) == 1
        })
        .await;
        assert!(control.send("hello".to_owned()));
    })
    .await
    .expect("the run is reported");

    assert_eq!(report.result, Ok("hello".to_owned()));
    let records = recorder.records(report.run_id);
    let waited = position(&records, "the wait", |record| {
        is_event(record, "inbox_waiting")
    });
    let sent = position(&records, "the message", |record| {
        is_event(record, "inbox_message")
    });
    let logged = position(&records, "the read's log", |record| is_event(record, "lua"));
    let written = position(&records, "the write", |record| {
        record.kind == RecordKind::Effect
    });
    assert_eq!(
        sent,
        waited + 1,
        "the loop recorded the message as it delivered it: {records:?}"
    );
    assert!(
        sent < logged && logged < written,
        "the step that applied the message reported its log and issued its write after it: \
         {records:?}"
    );
    let message = &records[sent];
    assert_eq!(message.task_id, "0", "the message is the main chain's");
    assert_eq!(message.payload["text"], json!("hello"));
    assert!(
        message.task_seq < records[logged].task_seq,
        "the message's stamp comes before the step's own: {records:?}"
    );
}

#[tokio::test]
async fn a_cancel_while_the_run_waits_for_input_ends_it_canceled() {
    let recorder = Arc::new(MemoryRecorder::new());
    let harness = plain_harness(&recorder, ScriptedBroker::replying(), RECEIVES);
    let watched = Arc::clone(&recorder);

    let report = run_beside(harness, |control| async move {
        until("the main chain waits on its inbox", || {
            main_waits(&watched.records(FIRST_RUN)) == 1
        })
        .await;
        for _ in 0..16 {
            tokio::task::yield_now().await;
        }
        assert_eq!(
            watched.result(FIRST_RUN),
            None,
            "the run waits for input with nothing in flight and is still open"
        );
        control.cancel();
    })
    .await
    .expect("the run is reported");

    assert_canceled(&report.result);
    assert_eq!(recorder.result(report.run_id), Some(report.result.clone()));
    assert!(report.unread.is_empty(), "{:?}", report.unread);
}

#[tokio::test]
async fn a_stop_during_a_tool_call_leaves_a_message_sent_before_it_queued_for_the_next_receive() {
    let tool = Arc::new(Held::default());
    let broker = calls_hold_once();
    let rounds = broker.rounds();
    let recorder = Arc::new(MemoryRecorder::new());
    let harness = launch(
        hold_host(&tool),
        LOOPS_THEN_RECEIVES,
        setup(recorder.clone(), broker),
    );
    let (watched, delivered) = (Arc::clone(&tool), Arc::clone(&recorder));

    let report = run_beside(harness, |control| async move {
        until("the model's tool call is in flight", || {
            watched.started() == 1
        })
        .await;
        assert!(control.send("queued".to_owned()));
        until("the loop delivers the message", || {
            messages(&delivered.records(FIRST_RUN)) == ["queued"]
        })
        .await;
        control.stop_round();
    })
    .await
    .expect("the run is reported");

    assert_eq!(
        report.result,
        Ok("false:canceled|queued".to_owned()),
        "the stop raised canceled at the loop, and the message waited for the next read"
    );
    assert_eq!(tool.dropped(), 1, "the stop tore the tool call down");
    assert_eq!(
        rounds.lock().unwrap().len(),
        1,
        "the message reached no model round"
    );
    assert_eq!(
        answers_to(&recorder.records(report.run_id), "ToolCall"),
        [json!("Dropped")]
    );
}

#[tokio::test]
async fn a_stop_then_a_send_while_a_round_is_in_flight_raise_canceled_and_the_next_receive_returns_the_message()
 {
    let chat = Arc::new(Held::default());
    let recorder = Arc::new(MemoryRecorder::new());
    let harness = launch(
        hold_host(&Arc::default()),
        LOOPS_THEN_RECEIVES,
        setup(recorder.clone(), held_broker(&chat)),
    );
    let watched = Arc::clone(&chat);

    let report = run_beside(harness, |control| async move {
        until("the model round is in flight", || watched.started() == 1).await;
        control.stop_round();
        assert!(control.send("after".to_owned()));
    })
    .await
    .expect("the run is reported");

    assert_eq!(
        report.result,
        Ok("false:canceled|after".to_owned()),
        "the stop raised canceled at the loop, and the message waited for the next read"
    );
    assert_eq!(
        chat.started(),
        1,
        "the message withdrew no round and asked for none"
    );
    assert_eq!(chat.dropped(), 1, "the stop tore the round down");
    assert_eq!(
        answers_to(&recorder.records(report.run_id), "Chat"),
        [json!("Dropped")],
        "one round, answered Dropped by the stop"
    );
}

#[tokio::test]
async fn a_stop_and_a_send_raised_as_the_loop_records_a_message_raise_canceled_and_the_reads_take_both()
 {
    let chat = Arc::new(Held::default());
    let records = Arc::new(MemoryRecorder::new());
    let (recorder, slot) = hooked_recorder(&records, |record, control| {
        if is_event(record, "inbox_message") && record.payload["text"] == "A" {
            control.stop_round();
            assert!(control.send("B".to_owned()), "the live run accepts B");
        }
    });
    let harness = launch(
        bare_host(),
        LOOPS_THEN_RECEIVES_TWICE,
        setup(recorder, held_broker(&chat)),
    );
    slot.set(harness.control()).unwrap();
    let watched = Arc::clone(&chat);

    // The loop delivers A while the round is held, and recording A's event
    // raises the stop and sends B before the step that applies A.
    let report = run_beside(harness, |control| async move {
        until("the model round is in flight", || watched.started() == 1).await;
        assert!(control.send("A".to_owned()));
    })
    .await
    .expect("the run is reported");

    assert_eq!(
        report.result,
        Ok("false:canceled|A|B".to_owned()),
        "the stop raised canceled at the loop, and the next reads took A and then B"
    );
    assert_eq!(chat.started(), 1, "no reissued round started");
    assert_eq!(chat.dropped(), 1, "the stop tore the round down");
    assert_eq!(
        answers_to(&records.records(report.run_id), "Chat"),
        [json!("Dropped")],
        "one round, answered Dropped by the stop"
    );
}

#[tokio::test]
async fn a_stop_first_seen_right_after_the_step_that_reissued_a_round_drops_the_reissue_unstarted()
{
    let chat = Arc::new(Held::default());
    let records = Arc::new(MemoryRecorder::new());
    // The step that applies the main chain's send to the child withdraws
    // the child's round, reissues it, and reports the child's message,
    // whose record raises the stop.
    let (recorder, slot) = hooked_recorder(&records, |record, control| {
        if is_event(record, "inbox_message") && record.task_id == "0.0" {
            control.stop_round();
        }
    });
    let harness = launch(
        bare_host(),
        STEERS_A_CHILD,
        setup(recorder, held_broker(&chat)),
    );
    slot.set(harness.control()).unwrap();
    let watched = Arc::clone(&chat);

    let report = run_beside(harness, |control| async move {
        until("the child's round is in flight", || watched.started() == 1).await;
        assert!(control.send("steer".to_owned()));
    })
    .await
    .expect("the run is reported");

    assert_eq!(
        report.result,
        Ok("false:canceled".to_owned()),
        "the dropped reissue raised canceled at the child's loop"
    );
    assert_eq!(chat.started(), 1, "the reissued round never started");
    assert_eq!(chat.dropped(), 1, "the stop tore the withdrawn round down");
    assert_eq!(
        answers_to(&records.records(report.run_id), "Chat"),
        [json!("Dropped"), json!("Dropped")],
        "the withdrawn round and its reissue, each answered Dropped"
    );
}

#[tokio::test]
async fn a_stop_first_seen_right_after_the_step_that_reissued_a_round_still_starts_another_tasks_round()
 {
    // The gate never opens, so the child's first round is held until the
    // stop tears it down, and every later round replies at once. The step
    // that applies the main chain's send to the child withdraws the child's
    // round, reissues it, issues the main chain's own round, and reports
    // the child's message, whose record raises the stop.
    let gate = Arc::new(Notify::new());
    let broker = gated_broker(&gate);
    let rounds = broker.rounds();
    let records = Arc::new(MemoryRecorder::new());
    let (recorder, slot) = hooked_recorder(&records, |record, control| {
        if is_event(record, "inbox_message") && record.task_id == "0.0" {
            control.stop_round();
        }
    });
    let harness = launch(
        bare_host(),
        STEERS_A_CHILD_THEN_LOOPS,
        setup(recorder, broker),
    );
    slot.set(harness.control()).unwrap();
    let watched = Arc::clone(&rounds);

    let report = run_beside(harness, |control| async move {
        until("the child's round is in flight", || {
            watched.lock().unwrap().len() == 1
        })
        .await;
        assert!(control.send("steer".to_owned()));
    })
    .await
    .expect("the run is reported");

    assert_eq!(
        report.result,
        Ok("re: mine|false:canceled".to_owned()),
        "the main chain's round ran to its reply, and the dropped reissue raised canceled at \
         the child's loop"
    );
    assert_eq!(
        rounds.lock().unwrap().len(),
        2,
        "only the child's first round and the main chain's round reached the broker"
    );
    assert_eq!(
        answers_to(&records.records(report.run_id), "Chat")
            .iter()
            .filter(|answer| **answer == json!("Dropped"))
            .count(),
        2,
        "the child's withdrawn round and its reissue, each answered Dropped"
    );
}

#[tokio::test]
async fn a_send_while_a_held_round_streams_aborts_it_and_the_loop_asks_again_with_the_message() {
    let chat = Arc::new(Held::default());
    let recorder = Arc::new(MemoryRecorder::new());
    let harness = launch(
        bare_host(),
        LOOPS,
        setup(recorder.clone(), held_broker(&chat)),
    );
    let watched = Arc::clone(&chat);

    let report = run_beside(harness, |control| async move {
        until("the model round is in flight", || watched.started() == 1).await;
        assert!(control.send("steer".to_owned()));
        until("the loop asks again", || watched.started() == 2).await;
        assert_eq!(watched.dropped(), 1, "the message aborted the first round");
        control.cancel();
    })
    .await
    .expect("the run is reported");

    assert_canceled(&report.result);
    let records = recorder.records(report.run_id);
    assert_eq!(
        answers_to(&records, "Chat").first(),
        Some(&json!("Dropped")),
        "the withdrawn round is answered Dropped"
    );
    let requests: Vec<_> = records
        .iter()
        .filter(|record| record.kind == RecordKind::Effect)
        .filter_map(|record| record.payload.get("Chat"))
        .collect();
    assert_eq!(requests.len(), 2, "two rounds: {requests:?}");
    let last = requests[1]["messages"]
        .as_array()
        .and_then(|messages| messages.last())
        .and_then(|message| message["content"].as_str())
        .unwrap_or_default();
    assert!(
        last.ends_with("This message arrived while you were working:\n\nsteer"),
        "the model client merges the message into the user message before it: {last:?}"
    );
}

#[tokio::test]
async fn a_send_once_a_rounds_answer_has_landed_keeps_that_answer_and_asks_again_with_the_message()
{
    let gate = Arc::new(Notify::new());
    let broker = gated_broker(&gate);
    let rounds = broker.rounds();
    let recorder = Arc::new(MemoryRecorder::new());
    let harness = plain_harness(&recorder, broker, LOOPS);

    let report = run_beside(harness, |control| async move {
        until("the model round is in flight", || {
            rounds.lock().unwrap().len() == 1
        })
        .await;
        // The reply lands and the message arrives with no poll of the run
        // between them, so the loop wakes for the message with the reply
        // already landed.
        gate.notify_one();
        assert!(control.send("more".to_owned()));
    })
    .await
    .expect("the run is reported");

    let chats = answers_to(&recorder.records(report.run_id), "Chat");
    assert_eq!(chats.len(), 2, "the landed round, then one more: {chats:?}");
    assert_eq!(
        chats[0]["Chat"]["Ok"]["reply"], "first",
        "the round whose answer landed was answered, not withdrawn: {chats:?}"
    );
    assert_eq!(
        report.result,
        Ok("re: This message arrived while you were working:\n\nmore".to_owned()),
        "the loop asked again with the message after the first reply"
    );
    assert!(report.unread.is_empty(), "{:?}", report.unread);
}

#[tokio::test]
async fn a_send_as_the_final_reply_lands_is_recorded_after_that_replys_assistant_reply() {
    let gate = Arc::new(Notify::new());
    let broker = gated_broker(&gate);
    let rounds = broker.rounds();
    let recorder = Arc::new(MemoryRecorder::new());
    let harness = plain_harness(&recorder, broker, LOOPS);

    let report = run_beside(harness, |control| async move {
        until("the model round is in flight", || {
            rounds.lock().unwrap().len() == 1
        })
        .await;
        gate.notify_one();
        assert!(control.send("more".to_owned()));
    })
    .await
    .expect("the run is reported");

    assert!(report.result.is_ok(), "{:?}", report.result);
    let records = recorder.records(report.run_id);
    let replied = position(&records, "the first reply", |record| {
        is_event(record, "assistant_reply") && record.payload["text"] == "first"
    });
    let sent = position(&records, "the message", |record| {
        is_event(record, "inbox_message")
    });
    assert!(
        replied < sent,
        "the reply that landed before the message is recorded before it: {records:?}"
    );
    let seqs: Vec<u32> = records
        .iter()
        .filter(|record| record.kind == RecordKind::Event && record.task_id == "0")
        .map(|record| record.task_seq)
        .collect();
    assert!(
        seqs.windows(2).all(|pair| pair[0] < pair[1]),
        "the main chain's events are recorded in stamp order: {seqs:?}"
    );
}

#[tokio::test]
async fn a_run_that_ends_with_messages_it_never_read_reports_them_unread_oldest_first() {
    let records = Arc::new(MemoryRecorder::new());
    let (recorder, slot) = hooked_recorder(&records, |record, control| {
        if is_store_write(record) {
            assert!(
                control.send("three".to_owned()),
                "the live run accepts three"
            );
        }
    });
    let harness = launch(
        bare_host(),
        RECEIVES_THEN_WRITES,
        setup(recorder, ScriptedBroker::replying()),
    );
    let control = harness.control();
    slot.set(control.clone()).unwrap();
    for text in ["one", "two"] {
        assert!(control.send(text.to_owned()));
    }

    // The two messages are delivered before the first step, which reads
    // the first. The write's effect record sends the third before the loop
    // performs the write, and the run ends before the loop waits again, so
    // it never delivers the third.
    let report = harness.run().await.expect("the run is reported");

    assert_eq!(report.result, Ok("one".to_owned()));
    assert_eq!(
        report.unread,
        ["two", "three"],
        "the message left in the inbox, then the one the loop never delivered"
    );
    assert_eq!(
        messages(&records.records(report.run_id)),
        ["one", "two"],
        "only the delivered messages are recorded"
    );
}

/// A Pack whose `render` waits on `gate` before passing offered tools through.
struct GatedRenderPack {
    id: runvil_plugin::PackId,
    gate: Arc<Notify>,
    entered: Arc<Notify>,
}

impl runvil_plugin::Pack for GatedRenderPack {
    fn tools(&self) -> Vec<runvil_plugin::ToolInfo> {
        let tool_id = runvil_plugin::ToolId::parse(&format!("{}/ping", self.id)).unwrap();
        vec![runvil_plugin::ToolInfo::new(
            tool_id,
            "ping",
            json!({"type": "object"}),
        )]
    }

    fn render<'a>(
        &'a self,
        _cx: runvil_plugin::RenderContext<'a>,
        offered: Vec<runvil_plugin::ToolInfo>,
    ) -> runvil_engine::BoxFuture<'a, Result<Vec<runvil_plugin::ToolInfo>, runvil_engine::Error>>
    {
        let gate = Arc::clone(&self.gate);
        let entered = Arc::clone(&self.entered);
        Box::pin(async move {
            entered.notify_one();
            gate.notified().await;
            Ok(offered)
        })
    }

    fn call<'a>(
        &'a self,
        _cx: runvil_plugin::ToolContext<'a>,
        _args: serde_json::Value,
    ) -> runvil_engine::BoxFuture<'a, Result<runvil_plugin::ToolOutput, runvil_engine::Error>> {
        Box::pin(async { Ok(runvil_plugin::ToolOutput::trusted("ok")) })
    }
}

fn gated_render_host(gate: &Arc<Notify>, entered: &Arc<Notify>) -> Arc<harness_runner::Host> {
    let gate = Arc::clone(gate);
    let entered = Arc::clone(entered);
    harness_runner::Host::builder(harness_runner::FindTextPrompt::new("unused", ""))
        .with_rust_plugin(move |packs| {
            packs.insert(
                runvil_plugin::PackInfo::new("tests/render"),
                move |id: &runvil_plugin::PackId| {
                    Ok(Arc::new(GatedRenderPack {
                        id: id.clone(),
                        gate: Arc::clone(&gate),
                        entered: Arc::clone(&entered),
                    }) as Arc<dyn runvil_plugin::Pack>)
                },
            )
        })
        .build()
}

#[tokio::test]
async fn a_stop_after_same_step_chat_issue_and_withdraw_drops_the_reissue() {
    let prompt = "---\nname: same-step-reissue\ndescription: d\nrunvil: 0\n---\n\n\
        ## Main\n\n```lua\n\
        local child = tasks.spawn('../Child')\n\
        models.infer('main_gate')\n\
        tasks.send(child, 'steer')\n\
        local _t, _ok, res = tasks.join_any({ child })\n\
        return res\n```\n\n\
        ## Child\n\n```lua\n\
        models.infer('child_gate')\n\
        messages:user('go')\n\
        local ok, err = pcall(models.loop)\n\
        return ok and 'ok' or ('false:' .. err.kind)\n```\n";

    let child_gate = Arc::new(Notify::new());
    let main_gate = Arc::new(Notify::new());
    let arrived = Arc::new(AtomicUsize::new(0));
    let loop_calls = Arc::new(AtomicUsize::new(0));
    let (cg_b, mg_b, arrived_b, loop_b) = (
        Arc::clone(&child_gate),
        Arc::clone(&main_gate),
        Arc::clone(&arrived),
        Arc::clone(&loop_calls),
    );
    let broker = ScriptedBroker::new(move |round, messages| {
        if round.origin == runvil_engine::event::ReplyOrigin::Chat {
            loop_b.fetch_add(1, Ordering::SeqCst);
            return Box::pin(async { reply("unwanted") });
        }
        let is_child = messages
            .last()
            .is_some_and(|message| message.content().contains("child_gate"));
        let gate = if is_child {
            Arc::clone(&cg_b)
        } else {
            Arc::clone(&mg_b)
        };
        let arrived = Arc::clone(&arrived_b);
        Box::pin(async move {
            arrived.fetch_add(1, Ordering::SeqCst);
            gate.notified().await;
            reply(if is_child { "child-ok" } else { "main-ok" })
        })
    });

    let records = Arc::new(MemoryRecorder::new());
    let mg_hook = Arc::clone(&main_gate);
    let (recorder, slot) = hooked_recorder(&records, move |record, control| {
        if record.kind == RecordKind::Answer && record.payload["Chat"]["Ok"]["reply"] == "child-ok"
        {
            mg_hook.notify_one();
        }
        if is_event(record, "inbox_message") && record.task_id == "0.0" {
            control.stop_round();
        }
    });
    let harness = launch(bare_host(), prompt, setup(recorder, broker));
    slot.set(harness.control()).unwrap();

    let report = run_beside(harness, |_control| async move {
        until("both infer gates are in flight", || {
            arrived.load(Ordering::SeqCst) == 2
        })
        .await;
        child_gate.notify_one();
    })
    .await
    .expect("the run is reported");

    assert_eq!(report.result, Ok("false:canceled".to_owned()));
    assert_eq!(
        loop_calls.load(Ordering::SeqCst),
        0,
        "reissued Chat round withdrawn in the same step must be dropped unstarted"
    );
}

#[tokio::test]
async fn a_stop_during_deliver_after_render_lands_drops_the_chat_and_keeps_the_message() {
    let prompt = "---\nname: render-deliver-stop\ndescription: d\nrunvil: 0\n\
        uses:\n  - tests/render\n---\n\n\
        ## Only\n\n```lua\n\
        tools.offer('render/ping')\n\
        messages:user('hi')\n\
        local ok, err = pcall(models.loop)\n\
        local status = ok and 'ok' or ('false:' .. err.kind)\n\
        return status .. '|' .. (ok and 'none' or tasks.receive())\n```\n";

    let gate = Arc::new(Notify::new());
    let entered = Arc::new(Notify::new());
    let broker = ScriptedBroker::replying();
    let rounds = broker.rounds();
    let records = Arc::new(MemoryRecorder::new());
    let (recorder, slot) = hooked_recorder(&records, |record, control| {
        if is_event(record, "inbox_message") {
            control.stop_round();
        }
    });
    let harness = launch(
        gated_render_host(&gate, &entered),
        prompt,
        setup(recorder, broker),
    );
    slot.set(harness.control()).unwrap();

    let report = run_beside(harness, |control| async move {
        entered.notified().await;
        gate.notify_one();
        assert!(control.send("msg".to_owned()));
    })
    .await
    .expect("the run is reported");

    assert_eq!(report.result, Ok("false:canceled|msg".to_owned()));
    assert_eq!(
        rounds.lock().unwrap().len(),
        0,
        "stop raised on InboxMessage after Render landed must drop the Chat round unstarted"
    );
}

#[tokio::test]
async fn a_stop_during_sibling_answer_after_render_lands_drops_the_chat() {
    let prompt = "---\nname: render-sibling-stop\ndescription: d\nrunvil: 0\n\
        uses:\n  - tests/render\n---\n\n\
        ## Main\n\n```lua\n\
        local child = tasks.spawn('../Child')\n\
        models.infer('ping')\n\
        local _t, _ok, res = tasks.join_any({ child })\n\
        return res\n```\n\n\
        ## Child\n\n```lua\n\
        tools.offer('render/ping')\n\
        messages:user('hi')\n\
        local ok, err = pcall(models.loop)\n\
        return ok and 'ok' or ('false:' .. err.kind)\n```\n";

    let render_gate = Arc::new(Notify::new());
    let render_entered = Arc::new(Notify::new());
    let ping_gate = Arc::new(Notify::new());
    let ping_entered = Arc::new(Notify::new());
    let loop_calls = Arc::new(AtomicUsize::new(0));
    let (pg, pe, lc) = (
        Arc::clone(&ping_gate),
        Arc::clone(&ping_entered),
        Arc::clone(&loop_calls),
    );
    let broker = ScriptedBroker::new(move |round, _messages| {
        if round.origin == runvil_engine::event::ReplyOrigin::Chat {
            lc.fetch_add(1, Ordering::SeqCst);
            return Box::pin(async { reply("unwanted") });
        }
        let pg = Arc::clone(&pg);
        let pe = Arc::clone(&pe);
        Box::pin(async move {
            pe.notify_one();
            pg.notified().await;
            reply("pong")
        })
    });

    let records = Arc::new(MemoryRecorder::new());
    let (recorder, slot) = hooked_recorder(&records, |record, control| {
        if record.kind == RecordKind::Answer && record.payload.get("Chat").is_some() {
            control.stop_round();
        }
    });
    let harness = launch(
        gated_render_host(&render_gate, &render_entered),
        prompt,
        setup(recorder, broker),
    );
    slot.set(harness.control()).unwrap();

    let report = run_beside(harness, |_control| async move {
        tokio::join!(render_entered.notified(), ping_entered.notified());
        render_gate.notify_one();
        ping_gate.notify_one();
    })
    .await
    .expect("the run is reported");

    assert_eq!(report.result, Ok("false:canceled".to_owned()));
    assert_eq!(
        loop_calls.load(Ordering::SeqCst),
        0,
        "stop raised while recording sibling answer after Render landed must drop Chat unstarted"
    );
}

/// A Pack whose `hold` tool yields once cooperatively and then parks on
/// `gate`.
struct YieldingHoldPack {
    id: runvil_plugin::PackId,
    gate: Arc<Notify>,
}

impl runvil_plugin::Pack for YieldingHoldPack {
    fn tools(&self) -> Vec<runvil_plugin::ToolInfo> {
        let tool_id = runvil_plugin::ToolId::parse(&format!("{}/hold", self.id)).unwrap();
        vec![runvil_plugin::ToolInfo::new(
            tool_id,
            "hold",
            json!({"type": "object"}),
        )]
    }

    fn call<'a>(
        &'a self,
        _cx: runvil_plugin::ToolContext<'a>,
        _args: serde_json::Value,
    ) -> runvil_engine::BoxFuture<'a, Result<runvil_plugin::ToolOutput, runvil_engine::Error>> {
        let gate = Arc::clone(&self.gate);
        Box::pin(async move {
            let mut yielded = false;
            std::future::poll_fn(|cx| {
                if !yielded {
                    yielded = true;
                    cx.waker().wake_by_ref();
                    return std::task::Poll::Pending;
                }
                std::task::Poll::Ready(())
            })
            .await;
            gate.notified().await;
            Ok(runvil_plugin::ToolOutput::trusted("held"))
        })
    }
}

fn yielding_hold_host(tool_gate: &Arc<Notify>) -> Arc<harness_runner::Host> {
    let tg = Arc::clone(tool_gate);
    harness_runner::Host::builder(harness_runner::FindTextPrompt::new("unused", ""))
        .with_rust_plugin(move |packs| {
            packs.insert(
                runvil_plugin::PackInfo::new("tests/yield"),
                move |id: &runvil_plugin::PackId| {
                    Ok(Arc::new(YieldingHoldPack {
                        id: id.clone(),
                        gate: Arc::clone(&tg),
                    }) as Arc<dyn runvil_plugin::Pack>)
                },
            )
        })
        .build()
}

fn yielding_landed_broker(
    round_gate: &Arc<Notify>,
    child_round_gate: &Arc<Notify>,
    main_started: &Arc<AtomicUsize>,
) -> ScriptedBroker {
    let (rg_b, crg_b, ms_b) = (
        Arc::clone(round_gate),
        Arc::clone(child_round_gate),
        Arc::clone(main_started),
    );
    ScriptedBroker::new(move |_round, messages| {
        let last = messages
            .last()
            .map(|message| message.content().to_owned())
            .unwrap_or_default();
        if last == "tools" {
            let crg = Arc::clone(&crg_b);
            return Box::pin(async move {
                crg.notified().await;
                let calls = (1..=3)
                    .map(|i| {
                        runvil_engine::model::ToolCall::from_parts(
                            format!("c{i}"),
                            "yield_hold",
                            json!({}),
                        )
                    })
                    .collect::<Result<Vec<_>, _>>()?;
                runvil_engine::model::Completion::from_result(
                    runvil_engine::model::CompletionResult::ToolCalls(calls),
                    crate::scripted::MODEL,
                )
                .map(Box::new)
            });
        }
        if last == "hi" {
            let rg = Arc::clone(&rg_b);
            let ms = Arc::clone(&ms_b);
            return Box::pin(async move {
                ms.fetch_add(1, Ordering::SeqCst);
                rg.notified().await;
                reply("first")
            });
        }
        Box::pin(async move { reply(format!("re: {last}")) })
    })
}

#[tokio::test]
async fn a_send_behind_two_yielding_effects_does_not_drop_a_ready_chat_completion() {
    let prompt = "---\nname: yielding-landed\ndescription: d\nrunvil: 0\n\
        uses:\n  - tests/yield\n---\n\n\
        ## Main\n\n```lua\n\
        local child = tasks.spawn('../Child')\n\
        messages:user('hi')\n\
        models.loop()\n\
        tasks.cancel(child)\n\
        return messages[#messages].content\n```\n\n\
        ## Child\n\n```lua\n\
        tools.offer('yield/hold')\n\
        messages:user('tools')\n\
        models.loop()\n\
        return 'child'\n```\n";

    let tool_gate = Arc::new(Notify::new());
    let round_gate = Arc::new(Notify::new());
    let child_round_gate = Arc::new(Notify::new());
    let main_started = Arc::new(AtomicUsize::new(0));
    let host = yielding_hold_host(&tool_gate);
    let broker = yielding_landed_broker(&round_gate, &child_round_gate, &main_started);

    let records = Arc::new(MemoryRecorder::new());
    let tool_effects = Arc::new(AtomicUsize::new(0));
    let rg_hook = Arc::clone(&round_gate);
    let (recorder, slot) = hooked_recorder(&records, move |record, control| {
        if record.kind == RecordKind::Effect
            && record.payload.get("ToolCall").is_some()
            && tool_effects.fetch_add(1, Ordering::SeqCst) == 2
        {
            rg_hook.notify_one();
            assert!(control.send("more".to_owned()));
        }
    });
    let harness = launch(host, prompt, setup(recorder, broker));
    slot.set(harness.control()).unwrap();

    let report = run_beside(harness, |_control| async move {
        until("main round is in flight", || {
            main_started.load(Ordering::SeqCst) == 1
        })
        .await;
        child_round_gate.notify_one();
    })
    .await
    .expect("the run is reported");
    tool_gate.notify_waiters();

    let main_chats: Vec<serde_json::Value> = records
        .records(report.run_id)
        .into_iter()
        .filter(|record| record.kind == RecordKind::Answer && record.task_id == "0")
        .map(|record| record.payload)
        .collect();
    assert_eq!(
        main_chats.len(),
        2,
        "the landed main round, then one more: {main_chats:?}"
    );
    assert_eq!(
        main_chats[0]["Chat"]["Ok"]["reply"], "first",
        "ready Chat completion behind two yielding futures must land, not be Dropped: {main_chats:?}"
    );
}
