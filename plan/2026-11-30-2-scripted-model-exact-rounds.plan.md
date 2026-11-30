---
name: Make the scripted model fail a wrong round count
overview: "The tests of runvil-runtime answer the run's model requests from a script, and today a test passes when its run asks for more or fewer rounds than the script holds. The change makes both cases fail the test, gives the one benchmark that needs a repeating reply a named way to ask for it, and updates the 43 existing tests that fail under the stricter model. Two new tests, one for each check, fail when that check is removed. It changes test code and docs only, and it fixes cppalliance/runvil-harness issue #46."
todos:
  - id: plan-copy
    content: "Commit this plan alone on branch scripted-chat-rounds, cut from upstream master"
    status: completed
  - id: support
    content: "Make ScriptedChat strict, add ScriptedChat::repeating, check unused replies in Driving::end, update the docs, and update the 43 tests, in one commit"
    status: completed
  - id: checks
    content: "Apply each script edit of the Testing Plan, confirm its test fails, revert it, and record the results here"
    status: completed
  - id: verify
    content: "Run every verification command and vibelight"
    status: completed
  - id: pr
    content: "Push the branch to the fork and open one PR against cppalliance/runvil-harness"
    status: completed
  - id: review-tests
    content: "Add one test for each check, as the review of the PR asked, turn each check off in turn to confirm that only its test fails, rerun the verification, and record the results here"
    status: completed
---

# Make the scripted model fail a wrong round count

<product-contract>

## Product Requirements

`ScriptedChat` is the scripted model in the test support of the `runvil-runtime` crate. A test hands it a list of replies, called its script, and it answers each round of the run with the next reply. A round is one request the run sends to the model, the `Chat` effect. Once the script is spent, `ScriptedChat` answers every further round with the last reply again, and a run that ends with replies unused passes as well, so a test passes when its run asks for one round more or one round fewer than the test scripted, unless the test counts the rounds itself. The change makes both cases fail the test and updates the 43 existing tests that fail once they do. It fixes [issue #46](https://github.com/cppalliance/runvil-harness/issues/46) of `cppalliance/runvil-harness`.

- Problem and users:
  - `ScriptedChat::complete_now` answers round `index` with `self.replies[index.min(self.replies.len() - 1)]` (`crates/runvil-internal/runtime/src/test_support/scripted_chat.rs:305`). Its doc comment (`scripted_chat.rs:215-219`) and `decisions/testing-and-debugging.md:19` state the repeat.
  - The facade suite, the tests of the `runvil-engine` crate in `crates/runvil-engine/tests/suite/`, answers rounds with a test driver of its own, which already fails a test in both cases, with "the run asked for a model reply after the chat script ran out" and "the run ended with {left} scripted replies left" (`crates/runvil-engine/tests/suite/support/scenario.rs:361` and `:250`).
  - Two tests show the gap. `join_any_joins_the_task_it_returns_and_only_that_task` (`crates/runvil-internal/runtime/src/execute/tests/happens_before.rs`) hands one script of two replies to every run it makes. The three seeded runs of its first half alone ask that script for six rounds. `a_batch_names_the_tool_behind_each_wire_name_an_adhoc_one_included` (`execute/tests/chat_arm.rs`) asserts results that also hold for a loop that returns after its first round or asks for a third.
  - The users are the engineers who change the Engine and rely on these tests to notice when a run asks the model a different number of times.
- Goals:
  - A round past the end of a script fails the test, with a message that gives the round and the length of the script.
  - A run that ends through `Driving::end`, as every run that `Scenario::run`, `Driving::finish`, or `Rig::finish` ends does, fails the test when its script has replies unused, with a message that gives how many are left.
  - The benchmark that answers every round with one reply asks for that by name.
  - A test of each check fails when that check is removed, so CI catches the removal.
- Non-goals:
  - Any change to production code.
  - The facade suite's driver, which makes both checks already.
- Success criteria:
  - With the strict model in place and the tests unchanged, the tests of `runvil-runtime` fail in the 43 tests listed in the Functional Specification and pass in the rest. Measured on 2026-11-30 at commit `79515462e`: 1,325 tests ran, 1,282 passed, and 43 failed: `join_any_joins_the_task_it_returns_and_only_that_task` and `an_arms_concurrency_limit_gates_its_fanout_and_the_whole_run`, which share one script among several runs, at the round check, and 41 at the unused-reply check. If a rebase adds tests to the crate, the commit that records the results states the new counts.
  - After the 43 tests are updated, all 1,325 pass.
  - Each script edit in the Testing Plan fails its test.
  - With either check turned off, its new test fails and every other test of the crate passes.
  - Every verification command passes.
- Constraints:
  - Every assertion the 43 tests make today stays, including each check of `ScriptedChat::call_count()`, the number of rounds a script has answered. The concurrency test's assertion of 30 rounds keeps its value and sums the count over the scripts its closure builds.
- Open questions: None

## Functional Specification

A test author sees two new failures, an accepted empty script, and a repeat mode for the benchmark. Each of the 43 tests that fail under the strict model changes in one of four ways, chosen by why its script and its run disagree.

- Actors and workflows:
  - A developer changes the Engine so that a run asks the model once more or once less. Every test whose run takes that path and answers from a script now fails, and its message says which way the count moved.
- Inputs and outputs:
  - A round past the end of a script panics with `the run asked for model round {n}, and the chat script holds {len} replies`, where the first round is round 1.
  - A run that ends through `Driving::end` with replies unused panics with `the run ended with {left} scripted replies left`, the wording of the facade suite's driver.
  - `ScriptedChat::new(vec![])` is accepted and means no round may reach the script. Today `new` panics on an empty list.
  - `ScriptedChat::repeating(reply)` answers every round with `reply`, and neither check applies to it.
  - A test of each check expects its panic. `a_round_after_a_nonempty_script_is_spent_panics`, at the bottom of `scripted_chat.rs`, asks a script of one reply for two rounds and expects "the run asked for model round 2, and the chat script holds 1 replies". `a_run_that_ends_with_a_scripted_reply_unused_panics`, at the bottom of `scenario.rs`, runs a prompt that asks the model once, through `Scenario::run` with a script of two replies, and expects "the run ended with 1 scripted replies left". The script of the first test holds one reply because the repeat of the last reply needs a reply to repeat: over an empty script, a round panics even with the repeat restored, so that test would keep passing.
- States and validation: None
- Errors and recovery: None
- Security and privacy behavior: None
- Acceptance criteria:
  - The 43 tests change as follows, and each passes under the strict model. A held round is a `Chat` effect that the test's `Scenario::hold` leaves unanswered so that a cancel can arrive while it waits, and the script never sees it.

    | Why the script and the run disagree | Tests | Change |
    |---|---|---|
    | A run sends its script no round: it fails or is refused first, or its one round is held or canceled | 30 | An empty script for that run |
    | The run never asks for the last of two replies, usually `text("unreachable")` | 9 | Drop that reply |
    | The script holds more replies than the tool-loop cap allows rounds | 2 | Cut it to the cap |
    | One script serves several seeded runs | 2 | A fresh script for each run |

  - The 30 that take an empty script, by file under `crates/runvil-internal/runtime/src/execute/tests/`:
    - `batch_turn.rs`: `an_overflow_compactors_loop_raises_loop_running`
    - `chat_arm.rs`: `a_context_overflow_resumes_with_its_reason_for_the_compactor`
    - `compaction.rs`: `a_compactor_that_raises_after_editing_restores_the_records_and_raises_its_failure`, `a_loop_inside_a_compactor_raises_loop_running`, `a_retry_that_fails_another_way_keeps_the_compacted_records`
    - `compaction-rules.rs`: `each_broken_rule_raises_its_error_and_restores_the_records`
    - `live_infer.rs`: `canceled_nested_infer_does_not_report_model_turn_failed`
    - `models_compact.rs`: `models_compact_applies_the_structural_rules_but_not_the_size_rules`, `models_compact_checks_the_compactor_then_the_reason`
    - `models_loop-arguments.rs`: `the_arity_error_counts_trailing_nils_in_both_shapes`, `the_compactor_is_checked_after_the_arity`
    - `models_loop-author-shapes.rs`: `the_chat_agent_shape_fails_an_overflowing_first_turn`
    - `models_loop_compactors.rs`: `a_non_function_compactor_is_the_calls_error_in_the_engines_type_names`, `an_omitted_compactor_defaults_to_fail_with_typed_precheck_exhaustion`, `an_uncaught_compactors_fail_with_a_callers_reason_ends_the_run_as_context_exhausted`, `an_uncaught_direct_compactors_fail_ends_the_run_as_context_exhausted`, `models_loop_raises_context_exhaustion_at_the_call_site`
    - `models_loop_contract.rs`: `a_light_userdata_compactor_is_named_userdata_as_lua_names_it`, `an_empty_list_raises_before_any_round`, `an_uncaught_loop_arity_error_fails_the_run_naming_the_authors_prompt_line`, `the_arity_error_still_raises_when_the_author_has_rebound_error`
    - `precheck_anchor.rs`: `a_bindings_max_tokens_is_the_room_kept_for_the_reply`, `a_max_tokens_above_the_window_still_admits_a_small_request`
    - `scheduler/failures.rs`: `aborting_an_effect_that_is_not_outstanding_records_no_orphan`, `an_answer_for_an_unknown_request_id_fails_loudly`
    - `scheduler/walk/driving.rs`: `cancellation_while_suspended_on_infer_cancels_the_run`
    - `section_messages.rs`: `a_jump_target_a_task_a_fanout_arm_and_a_called_section_each_start_empty`, `a_required_library_reads_and_extends_the_requiring_sections_list`, `a_section_reads_one_list_that_starts_empty_and_lua_reaches_no_other`, `assigning_the_global_by_index_or_through_a_view_raises_its_own_refusal`
  - The two in `models_loop-arguments.rs` build their script in the helper `refusals`, whose only callers are those two, so the helper passes an empty script.
  - The two in `precheck_anchor.rs` each call the helper `run_with_max_tokens` twice, once with a request that fits and sends one round, and once with a request that the size check refuses before any round. The helper always scripts `text("ok")`, so it takes the script from its caller: `text("ok")` for the call that sends a round and an empty script for the refused one.
  - The 9 that drop their last reply: `adhoc_tools.rs`: `a_handler_returning_a_table_raises_and_is_observed_as_a_failure`, `a_handler_that_calls_jump_fails_the_run`, `a_saved_jump_reference_is_refused_in_a_handler_the_model_calls`, `adhoc_tool_handler_error_surfaces_as_a_tool_failure`, `cancel_during_a_looping_adhoc_tool_handler_returns_promptly`; `models_loop-author-shapes.rs`: `the_chat_agent_shape_fails_an_overflowing_second_turn`; `models_loop_compactors.rs`: `cancel_during_a_looping_compactor_returns_promptly`; `models_loop_contract-rounds.rs`: `an_adhoc_tool_canceled_mid_handler_reports_no_failed_tool_call`; `tool_loop.rs`: `cancel_during_in_flight_tool_call_returns_promptly`.
  - The 2 tool-loop tests are in `tool_loop.rs`. `the_ceiling_caps_a_larger_declared_cap` scripts 50 replies under a cap of 10 rounds, and its script is cut to 10. `tool_loop_uses_the_default_cap_when_unspecified` scripts 25 replies under the default cap of 24 rounds, and its script is cut to 24.
  - The 2 shared-script tests hand their helpers in `happens_before.rs` a closure that builds the scenario. The helpers call it once for each of three serial runs and once for each of the three seeds in `SEEDS`. A serial run is built with `Scenario::into_run` and answers rounds with canned replies, so its script stays unused and the run never reaches `Driving::end`, and neither check applies to it. The seeded runs answer from the script and end through `Driving::end`. The closure now builds a new `ScriptedChat` on each call, so each run has a script of its own:
    - `join_any_joins_the_task_it_returns_and_only_that_task` (`happens_before.rs`) has two halves. The first runs a prompt whose two tasks each ask one round, and checks each run's result. The second runs a prompt that reads a file written by the task the wait did not return, and each run must end with the Engine's determinism error, `make_determinism_error`. Each run of both halves gets a script of two replies.
    - `an_arms_concurrency_limit_gates_its_fanout_and_the_whole_run` (`happens_before-concurrency.rs`) scripts 10 replies today and makes 10 rounds in each seeded run, one for each sub-task, and asserts 30 in total. Its closure keeps a copy of each script it builds, and the test keeps its assertion of 30 as the sum of their `call_count()`.

</product-contract>
<implementation-contract>

## Technical Design

The change is in the test support of `runvil-runtime`, its one benchmark, one design page, and the 43 tests. Production code and the two facade crates, `runvil-engine` and `runvil`, which re-export the public items of the Engine and the Harness, stay as they are.

- Architecture: None
- Modules and interfaces:
  - `ScriptedChat` keeps a flag for the repeat mode. `new` builds a strict script and accepts an empty list. `repeating(reply)` builds a one-reply script with the flag set. `complete_now` panics on a round past a strict script.
  - `ScriptedChat` gains a crate-private method that counts the replies still waiting for a round. A repeating script always reports 0, since its one reply answers every round.
  - `Driving::end` in `crates/runvil-internal/runtime/src/test_support/scenario.rs` asserts, before it builds the trace, that the run asked for every reply of the script. `Scenario::run`, `Driving::finish`, and `Rig::finish` (`crates/runvil-internal/runtime/src/test_support/rig.rs:148`) all end through it. All four are `#[track_caller]` already, so the failure gives the test's own line.
  - Only `Scenario`'s answer to a `Chat` effect (`scenario.rs:167-169`) and the benchmark (`crates/runvil-internal/runtime/benches/models_loop.rs:96`) call `complete_now`, so these two are the only places that answer rounds from a script.
- File and public API changes:
  - Changed: `scripted_chat.rs`, `scenario.rs`, and `test_support.rs` in `crates/runvil-internal/runtime/src/`. In `scripted_chat.rs`, the module doc, the doc of `ScriptedChat` (`scripted_chat.rs:215-219`), and the doc of `new` describe the strict script, the empty script, and `repeating`, in place of the repeat. `scripted_chat.rs` and `scenario.rs` each end in a `#[cfg(test)] mod tests` block that holds the test of the check in that file. In `test_support.rs:50`, an `#[expect(dead_code)]` attribute gives a `reason` string that lists the names the benchmark uses; `new` in that list is replaced with `repeating`.
  - Changed: `crates/runvil-internal/runtime/benches/models_loop.rs`, whose `bench_chat` builds its script with `repeating`.
  - Changed: `decisions/testing-and-debugging.md:19`, which states the new rule in place of the repeat.
  - Changed: the 19 test files under `crates/runvil-internal/runtime/src/execute/tests/` that hold the 43 tests: `adhoc_tools.rs`, `batch_turn.rs`, `chat_arm.rs`, `compaction.rs`, `compaction-rules.rs`, `happens_before.rs`, `happens_before-concurrency.rs`, `live_infer.rs`, `models_compact.rs`, `models_loop-arguments.rs`, `models_loop-author-shapes.rs`, `models_loop_compactors.rs`, `models_loop_contract.rs`, `models_loop_contract-rounds.rs`, `precheck_anchor.rs`, `scheduler/failures.rs`, `scheduler/walk/driving.rs`, `section_messages.rs`, and `tool_loop.rs`.
  - New: `plan/2026-11-30-2-scripted-model-exact-rounds.plan.md`, this plan.
  - Public API: `ScriptedChat::repeating` is a new public function of `runvil-runtime` under its `test-support` feature, which exists so that the benchmark, a separate build target, can use the test support. `ScriptedChat::new` changes to `pub(crate)`, because the benchmark now calls `repeating` in its place, and the module doc of `test_support.rs` keeps `pub` for the items the benchmark names. Neither facade re-exports either function, so the facade listings `crates/runvil-engine/public-api.txt` and `crates/runvil/public-api.txt` stay as they are.
- Data, persistence, failure, security, and privacy constraints: None

</implementation-contract>
<verification-contract>

## Testing Plan

Both checks fired in the measurement: each of the 43 tests failed at one of them before its update. Each script edit makes one test's script one reply longer or shorter than its run needs, and that test must then fail at the matching check.

- Unit:
  - `a_round_after_a_nonempty_script_is_spent_panics` and `a_run_that_ends_with_a_scripted_reply_unused_panics`, described in the Functional Specification.
  - Check removals, each applied, run with `cargo nextest run --locked -p runvil-runtime --all-features`, and reverted:

    | Edit | Expected failure |
    |---|---|
    | Answer a round past a nonempty script with its last reply, as the old code did | `a_round_after_a_nonempty_script_is_spent_panics` alone |
    | Delete the unused-reply assertion from `Driving::end` | `a_run_that_ends_with_a_scripted_reply_unused_panics` alone |
    | Both edits together | Those two tests alone |

- Integration and end-to-end:
  - Script edits, each applied alone, run with `cargo nextest run --locked -p runvil-runtime --all-features`, and reverted:

    | Edit | Expected failure |
    |---|---|
    | Drop the last reply of `a_batch_names_the_tool_behind_each_wire_name_an_adhoc_one_included` (`chat_arm.rs`) | A round past the script |
    | Add `text("again")` to the end of the same script | One reply left |
    | Put `text("unreachable")` back into `an_empty_list_raises_before_any_round` (`models_loop_contract.rs`) | One reply left |
    | Script 9 replies in `the_ceiling_caps_a_larger_declared_cap` (`tool_loop.rs`), one fewer than its cap of 10 rounds | A round past the script |

- Regression, security, and performance:
  - `cargo nextest run --locked --workspace --all-features`, on `master` before the change and on the branch after it, to compare the counts of tests
  - `cargo clippy --workspace --all-targets --all-features` with `CARGO_BUILD_WARNINGS=deny`
  - `cargo fmt --all --check`
  - `cargo doc --workspace --no-deps --all-features` and `cargo doc -p runvil-engine --no-deps`, both with `RUSTDOCFLAGS="-D warnings"`; the second builds `runvil-engine`'s docs with its default features. The change touches neither facade, so both doc runs confirm that the docs of the test support still build
  - `cargo +<nightly> xtask api --check`, with the nightly named in `crates/build-xtask/src/api/toolchain.rs` and `CARGO_BUILD_WARNINGS` unset; it compares each facade's public items with its listing
  - `cargo dylint --all -- --locked --workspace --all-targets --all-features`
  - `cargo test -p build-xtask`
  - `node --test tools/docs-claims.mjs`
  - `vibelight -o <scratch folder> <file>` on each changed Rust file, at `master` and on the branch, since a run over the whole repository reads only library code and skips test files and benchmarks. Vibelight reports leads, spots in the code it flags as possibly low-quality.
- Exit criteria:
  - Each script edit and each check removal fails the tests listed beside it, and every edit is reverted afterwards.
  - Every command above passes. For `vibelight`, a pass means each lead it reports for a changed file on the branch has the same message, in the same function, as a lead it reports for that file at `master`, or is fixed.
  - The workspace has two more tests on the branch than on `master`.

</verification-contract>
<decision-record>

## Decision Record

- Decisions:
  - A wrong round count panics in the test support. `Driving::end` already panics when a run waits on held effects, and a panic fails the test whatever the run's result. Confidence high: in the measurement, the panics failed tests whose runs end through each of `Scenario::run`, `Driving::finish`, and `Rig::finish`.
  - Each run of the two shared-script tests gets a fresh strict script, which pins that run's round count, and the benchmark is the one user of the repeat mode. The issue proposed the repeat mode "for the bench and for a script that several runs share". Confidence high: measured on 2026-11-30 at `79515462e`, both tests pass under the strict model with a fresh script for each run, and the concurrency test's closure built 6 scripts, 3 for serial runs and 3 for seeded runs, whose rounds summed to 30.
  - An empty script is allowed, and it replaces the single reply that 30 tests write for a run whose script must answer no round. With an empty script, a round that reaches the script fails the test at once, where the single reply would have answered it.
  - Every `call_count()` assertion stays, including each `call_count() == 0` that an empty script now also enforces, so that the 43 tests keep every assertion they make today.
  - Add one test for each check, at the bottom of the file that holds the check. Each script edit made one test fail at one check, but the edits were applied by hand and reverted. With both checks turned off, all 1,325 tests of `runvil-runtime` still pass, so CI would stay green if a later change removed either check. Confidence high: on 2026-11-30, with each check turned off in turn, `cargo nextest` failed the new test of that check and passed every other test of the crate.
- Rejected alternatives:
  - Answer a round past the script with a model failure. A test that expects the run to fail could accept that failure and pass. Revisit if a test needs to see the run's own response to a spent script.
  - Check for unused replies when the last copy of a `ScriptedChat` drops. A panic inside `drop` during another panic aborts the whole test process, and the copy a test keeps outlives the run. Revisit together with the deferred check for hand-stepped runs.
  - A repeating script for the two shared-script tests. It answers any number of rounds, so their round counts would stay unchecked. Revisit for a test whose runs ask different numbers of rounds under different seeds.
- Assumptions, risks, and notes:
  - Upstream can add tests with a spare reply before this merges. A rebase reruns the crate's tests, and any new failure is fixed the same way.
  - The measurement used a throwaway change at `79515462e`. Its two messages differ from the final ones only in a prefix that marked them as an experiment.
  - The script edits on 2026-11-30, at the change commit on `79515462e`, each run with `cargo nextest run --locked -p runvil-runtime --all-features` and reverted. Each failed only its own test, and 1,324 of 1,325 passed:
    - Dropping the last reply of `a_batch_names_the_tool_behind_each_wire_name_an_adhoc_one_included`: "the run asked for model round 2, and the chat script holds 1 replies".
    - Adding `text("again")` to the same script: "the run ended with 1 scripted replies left", at the test's own line, `chat_arm.rs:167`.
    - Putting `text("unreachable")` back into `an_empty_list_raises_before_any_round`: "the run ended with 1 scripted replies left", at `models_loop_contract.rs:138`.
    - Scripting 9 replies in `the_ceiling_caps_a_larger_declared_cap`: "the run asked for model round 10, and the chat script holds 9 replies".
  - Verification on 2026-11-30: `runvil-runtime` runs 1,325 tests and all pass. The workspace runs 4,101 tests, all passing, with 24 skipped, and `cargo nextest list` counts 4,101 tests on both the branch and `master`. Clippy, the format check, both doc builds, the facade surface check (both facades match their listings), `cargo test -p build-xtask` (204 passed, 21 ignored), and `node --test tools/docs-claims.mjs` (3 passed) pass. `cargo dylint` ran only in CI, because `cargo-dylint` is not installed on the machine that ran the rest.
  - Vibelight on the 23 changed Rust files, at a checkout of `79515462e` and on the branch, reported the same kinds of lead in the same functions. Four `repeated-literal` leads on `"unreachable"` are gone. The parameter clump of `precheck_anchor.rs` now lists `run_with_max_tokens`, which takes a script from its caller. The `repeated-literal` leads on `"final answer"` in `tool_loop.rs` and on `"no round runs"` in `section_messages.rs` list one body or one literal fewer, and the `repeated-doc-text` lead on the panic docs of `Driving::finish` and `Driving::end` quotes their new wording.

### Deferred and Out of Scope

- Deferred: the unused-reply check for a run that a test steps by hand and never ends through `Driving::end`. Such a run gets the round check only. Revisit when such a test is found to hide a wrong count.
- Out of scope: the facade suite's driver and the tests of other crates.

</decision-record>
<project-survey>

## Project Survey

- `ScriptedChat`, its reply builders `text`, `text_finish`, `calls`, and `fail`, and `ScriptedReply` are in `crates/runvil-internal/runtime/src/test_support/scripted_chat.rs`.
- `Scenario`, `Driving`, and `Trace` are in `crates/runvil-internal/runtime/src/test_support/scenario.rs`. `Scenario::chat` hands a run a copy of a `ScriptedChat`, and the copies share one script and one record of rounds. `Scenario::hold` chooses the effects a run's driver leaves unanswered.
- `Rig` in `crates/runvil-internal/runtime/src/test_support/rig.rs` steps a run, with or without a seeded shuffle, and ends it through `Driving::end`.
- The seeded runs of the shared-script tests come from `shuffled_results`, `assert_every_interleaving_reads`, and `assert_every_interleaving_conflicts` in `execute/tests/happens_before.rs`. `serial_results` there builds each run with `Scenario::into_run` and drives it with `drive_batched` (`crates/runvil-internal/runtime/src/test_support/scenario_serial.rs`), which answers each round with a canned reply, so those runs leave the scenario's script untouched.
- The benchmark `models_loop` (`crates/runvil-internal/runtime/benches/models_loop.rs`) answers every round of every iteration from `bench_chat`, a one-reply script, and reads `call_count()`.

</project-survey>
<execution-plan>

## Execution Instructions

- Work items:
  1. Fetch upstream and confirm that the number `2026-11-30-2` is still free in `plan/`; if it is taken, use the next free number of that date in the file name and in every reference to it. Cut branch `scripted-chat-rounds` from upstream `master` and commit this plan alone.
  2. Change the test support, the benchmark, and the design page as the Technical Design says, and update the 43 tests as the Functional Specification says, in one commit, so that every commit passes the tests.
  3. Apply each script edit in turn, run the crate's tests, record which test fails and how, and revert. Add the results to the assumptions, risks, and notes of the Decision Record, in a record commit.
  4. Run every command of the Testing Plan.
  5. Push the branch to Andrew Rogers's fork, `rogers-andrew/runvil-harness`, and open one pull request against `cppalliance/runvil-harness` `master`. Andrew tags the human reviewers and posts the link in the team's Slack channel.
- Dependencies and verification:
  - The script edits come after the support change, and the working tree is checked clean of them before the verification commands run.
  - Commits use Andrew's GitHub no-reply address, which `gh api user -q '"\(.id)+\(.login)@users.noreply.github.com"'` prints, and the branch is pushed only to the fork.

</execution-plan>

## After the pull request opened

- **The pull request is [#86](https://github.com/cppalliance/runvil-harness/pull/86), which makes `ScriptedChat` fail a wrong round count.**
- **Vinnie Falco's review asked for one test of each check.** He restored the repeat of the last reply for a script of at least one reply, turned off the unused-reply check by deleting its assertion in `Driving::end`, and found that all 1,325 tests of `runvil-runtime` still passed. The script edits had shown both checks at work, but they were applied by hand and reverted, so CI would stay green if a later change removed either check.
- **The branch is rebased onto `master` at `e3c1e641c`, and the plan file is renamed `2026-11-30-2-scripted-model-exact-rounds.plan.md`.** `master` had gained 48 commits, among them `plan/2026-11-30-1-engine-review-fixes.plan.md`, so this plan takes the next free number of the date, as the first of its work items says, in its file name and in the `Plan:` line of each commit. On the rebased branch, the strict model failed two tests that `master` had added. `a_coalesced_author_assistant_message_invalidates_the_anchor` (`precheck_anchor.rs`) scripted a second reply while asserting that its run asks for one round, and it drops that reply. `timed_wait_inside_a_task_under_concurrency_one_wakes_and_cancels_slow_child` (`timeouts.rs`) scripted a reply for its one round, which it holds, and it takes an empty script. That makes 45 changed tests, 31 of them with an empty script and 10 that drop a last reply, and the change commit `74f4d537c` holds all 45.
- **The new test of each check fails when that check is turned off.** The round test, `a_round_after_a_nonempty_script_is_spent_panics`, asks a one-reply script for two rounds. The unused-reply test, `a_run_that_ends_with_a_scripted_reply_unused_panics`, ends a one-round run whose script holds two replies. On the rebased branch the crate has 1,350 tests, the two new ones included. Measured on 2026-11-30 by turning the checks off, one edit at a time, and running `cargo nextest run --locked -p runvil-runtime --all-features`:
  - With the repeat of the last reply restored, the round test failed and the other 1,349 passed.
  - With the unused-reply check turned off, the unused-reply test failed and the other 1,349 passed.
  - With both turned off, the two tests failed and the other 1,348 passed.
  - With the code unchanged, all 1,350 passed.
  - Before the rebase, on `79515462e`, the same edits failed the same tests out of 1,327.
- **`ScriptedChat::new` is now `pub(crate)`.** It was `pub` because the benchmark called it. Since the change commit, the benchmark calls `repeating` instead, so only code inside the crate calls `new`, and the module doc of `test_support.rs` says that only the items the benchmark names stay `pub`. Vibelight reads one file at a time, so it saw a call of `new` only once the round test called it inside `scripted_chat.rs`, and it then reported `new` as `pub` with every call inside the crate.
- **Every verification command of the Testing Plan passes on the rebased branch, and `cargo dylint` runs in CI.** The workspace runs 4,118 tests, the 4,116 that `cargo nextest list` counts on `master` at `e3c1e641c` and the two new ones, and all pass; nextest skips 24 others, as on `master`. Clippy, `cargo fmt --check`, `cargo doc` for the workspace and for `runvil-engine`, `cargo xtask api --check`, `cargo test -p build-xtask` (204 passed, 21 ignored), and `node --test tools/docs-claims.mjs` (3 passed) pass. `cargo-dylint` is not installed on the machine that ran the rest. With `new` made `pub(crate)`, vibelight lists the same leads for `scripted_chat.rs` and `scenario.rs` as at the record commit `e5af8cfa2`, 3 and 12. For `precheck_anchor.rs` and `timeouts.rs` it lists the same leads as at `master`, apart from the parameter clump of `precheck_anchor.rs`, which has listed `run_with_max_tokens` since the change commit.
