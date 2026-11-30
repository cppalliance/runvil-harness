---
name: Fix Runvil Engine Review Bugs
overview: Rewrite the code-review report under a trusted-prompts security model, copy the plan into runvil-harness/plan/, prune the worst wrong-threat-model code already in the Engine, and fix all worthwhile open bugs as one red-green test-first atomic commit per logical fix.
todos:
  - id: wave-0-rewrite-report
    content: "Wave 0: Overwrite cabinet/_output/code-review-runvil-engine.md removing fixed items, duplicates, S01-V1, hostile-prompt-author items, and low-value noise"
    status: completed
  - id: plan-copy
    content: "Commit 1: Copy this plan to runvil-harness/plan/2026-11-30-1-engine-review-fixes.plan.md on master"
    status: in_progress
  - id: w1-call-id-collision
    content: "Wave 1: Disambiguate colliding model tool-call IDs across rounds in models_loop/machine.rs and strip provider ID text from normalize.rs prose (E01-4/S04-2/C03-1)"
    status: pending
  - id: w1-whitespace-replies
    content: "Wave 1: Trim whitespace replies in Machine::judge and use make_empty_reply_error(false) fallback (S04-1/F197-1/S04-4)"
    status: pending
  - id: w1-usage-anchor
    content: "Wave 1: Clamp UsageAnchor reasoning subtraction to completion only and verify the anchored assistant Message (F064-1/F064-2)"
    status: pending
  - id: w1-lua-panic-catch
    content: "Wave 1: Wrap Lua coroutine resume calls and install_preludes in catch_unwind returning Internal (E01-2)"
    status: pending
  - id: w1-discovery-regex-limit
    content: "Wave 1: Enforce RegexBuilder size_limit and dfa_size_limit on GetDynamicTools patterns (F006-1)"
    status: pending
  - id: w1-overlapping-nonce
    content: "Wave 1: Advance by ch.len_utf8() in untrusted::neutralize to break overlapping nonces (F107-1)"
    status: pending
  - id: w1-markdown-frontmatter-cap
    content: "Wave 1: Replace frontmatter YAML decode with bounded custom DeserializeSeed/Visitor (alias cap + u128/i128) and add 1 MiB markdown.parse cap (C02-1/F138-2/S03-2)"
    status: pending
  - id: w1-markdown-list-crlf
    content: "Wave 1: Preserve leading escapes/link defs in Markdown list items and handle CR in render::is_blank (F062-1/F055-1/F157-1)"
    status: pending
  - id: w2-conflict-ordinals
    content: "Wave 2: Replace ExecId counters and HashMap conflict order with per-scope deterministic ordinals in VFS claims (S02-2/F063-2)"
    status: pending
  - id: w2-reply-clock-snapshot
    content: "Wave 2: Advance child.own in ScopeInner::merge and snapshot/join task clocks on tasks.reply/deliver via runvil_vfs::detail (M17-1/F092-1/F092-2)"
    status: pending
  - id: w2-symmetric-glob-claims
    content: "Wave 2: Make claim_glob symmetric with check_write, fix pattern_overlaps_subtree/subtree_covers/parent_of, and add symmetry matrix tests (M17-2/F158-1/F158-2/F063-4)"
    status: pending
  - id: w3-atomic-write
    content: "Wave 3: Switch RealBackend atomic_write to create_new retry with short temp names and Unix permission preservation (F142-6/M18-8/F142-1/F142-9)"
    status: pending
  - id: w3-real-glob
    content: "Wave 3: Replace recursive walk with iterative segment-pruned RealAccess::walk_glob + glob_kind following in-root symlinks (M18-1/F142-2/M19-1/C08-6/F142-8)"
    status: pending
  - id: w3-real-error-parity
    content: "Wave 3: Pre-validate RealBackend rename destinations, report NotADirectory on file ancestors, roll back empty parent dirs, and align copy checks (M18-3/F032-2/F142-4)"
    status: pending
  - id: w3-policy-case-docs
    content: "Wave 3: Document case-preserving canonical-path Policy::check contract on Windows/macOS rooted mounts (C08-4/F144-1)"
    status: pending
  - id: w3-lines-crlf-memory-str-replace
    content: "Wave 3: Preserve CRLF in bounded VFS line reads and make MemoryAccess::str_replace atomic under one lock (F124-2/C08-11)"
    status: pending
  - id: w4-var-weak-registry
    content: "Wave 4: Make VAR_GUARDED_DATA_REGISTRY weak-keyed (__mode = k) so replaced var tables collect on GC (F056-1)"
    status: pending
  - id: w4-chain-clear-ended
    content: "Wave 4: Clear var, anchor, seed, selection, walk.below, parked, and ctx.args when a chain ends (M15a-1/F001-1/C06-2)"
    status: pending
  - id: w4-arc-fanout-var
    content: "Wave 4: Share Arc<Value> var snapshots across fanout spawns via opaque VarSnapshot userdata (F066-1)"
    status: pending
  - id: w4-nested-fanout-admission
    content: "Wave 4: Admit Admission::spawned deepest-first with FIFO tie-break among equal-depth siblings (C06-3/F035-2)"
    status: pending
  - id: w4-timer-wakeup-and-cancel
    content: "Wave 4: Bypass admission limit on timer wakeups and return Canceled for canceled internal timers in dispatch_join_any (F035-1/F054-1)"
    status: pending
  - id: w4-zero-clone-require
    content: "Wave 4: Split install_require into resolve and load with Arc-backed LuaProgram for zero-clone cache hits (F081-2/F109-1)"
    status: pending
  - id: w4-failed-round-debug-events
    content: "Wave 4: Stash debug_request on Chat/Infer continuations and emit Request/Response on failed and EmptyReply rounds (C06-5/F052-1)"
    status: pending
  - id: w5-ban-mode-drop-weak
    content: "Wave 5: Ban __mode in setmetatable, git rm weak.rs and meta_names.rs, drop CancelHook::poll/ModeBudget/read_weakness, and sync decisions/"
    status: pending
  - id: w5-identity-unseal
    content: "Wave 5: Replace duck-typed proxy::unseal with weak-keyed VIEW_BACKING_REGISTRY O(1) identity lookup"
    status: pending
  - id: w5-log-and-notfound-ux
    content: "Wave 5: Remove hostile-author log() caps and RunLimits::lua_log_events (updating public-api.txt + decisions/), list available sections, and distinguish nonexistent task IDs"
    status: pending
  - id: w6-array-metatables
    content: "Wave 6: Attach lua.array_metatable() to Engine-built Lua list sequences in render.rs and __impl_tasks.lua (M04-1)"
    status: pending
  - id: w6-dotted-prose-globals
    content: "Wave 6: Traverse dotted bare-global paths hop-by-hop in Lua via GlobalLookup before converting only the leaf (F058-3)"
    status: pending
  - id: w6-views-options-prelude-var
    content: "Wave 6: Unseal view options in json.encode and models.use, and mirror read-only ro_data in var.rs for Pack prelude var views (F028-5/F044-1/F080-2)"
    status: pending
  - id: w6-live-sys-in-place
    content: "Wave 6: Back seal_sys with live sys_live mutex so re_seal_sys updates in place and models.use updates sys.model after first call (F084-1/F084-2/F185-1)"
    status: pending
  - id: w6-close-cleanup-guards
    content: "Wave 6: Add Lua 5.5 <close> guards to models_loop drive and __impl_fanout.lua model switch (C01-3/F012-2)"
    status: pending
  - id: w6-adhoc-extra-keys
    content: "Wave 6: Reject extra keys or indices in tools.adhoc parameter arrays (F093-3)"
    status: pending
  - id: w6-messages-userdata-err
    content: "Wave 6: Classify UserDataTypeMismatch as LuaRuntime and stop wrapping non-DeserializeError failures in messages.rs (F014-4)"
    status: pending
  - id: w6-tools-stats-seeding
    content: "Wave 6: Seed offered tools into ToolCallCounts after first-call install so tools.stats.tools reflects offered tools (F087-1)"
    status: pending
  - id: w6-model-tool-args
    content: "Wave 6: Pass model tool-call arguments across the trampoline as opaque ModelToolArgs userdata (F029-2)"
    status: pending
  - id: w6-block-error-placement
    content: "Wave 6: Place block_result failures on block source line, track started section blocks for line mapping, and require trailing colon in chunk_line.rs (S05-2/F008-1/M07-3)"
    status: pending
  - id: w6-retained-error-codes
    content: "Wave 6: Preserve retained and typed ErrorCodes across re-raises and fanout cancel_live/stop_timer, and fix ErrorKind::ModelRequired (F068-1/F112-1)"
    status: pending
  - id: w6-frontmatter-and-error-prose
    content: "Wave 6: Fix off-by-1 frontmatter YAML lines, linked-prompt filenames in located_message, 4 inaccurate ErrorCode prose strings, and bare CR normalization (F116-1/F005-2/C07-1/C05-1/F041-1)"
    status: pending
  - id: w6-pack-causes-and-structured
    content: "Wave 6: Return Internal for unusable-Pack tool calls, preserve causes and Canceled/Internal in lua::error::tool, and validate structured tool output before ToolCallSucceeded (M16-1/C04-2/F070-1)"
    status: pending
  - id: wave-7-verify-and-sync
    content: "Wave 7: Run full runvil-harness verification suite and finalize cabinet/_output/code-review-runvil-engine.md"
    status: pending
isProject: false
---

# Fix Worthwhile Runvil Engine Review Bugs

## Threat Model and Scope

- **Prompts are trusted**: prompt files and prompt Lua are authored by trusted users, so hostile-author OOM loops, forged `err.code` mutations, `__gc` metatable tricks, crafted prompt frontmatter bombs, and `F133-1` (rewriting Lua 5.5's C pattern engine) are removed from scope and dropped from the findings file.
- **Outside inputs stay untrusted**: model replies, tool outputs, external Markdown passed to `markdown.parse`, and files/symlinks inside mounted real directories remain untrusted.
- **Core guarantees stay strict**: `Run::step` never panics, `Store` determinism and replay records match across runs in one process, and normal prompt/Host/debugging bugs are fixed cleanly.

## Commit and Testing Discipline

- **Branch and plan copy**: Stay on `master` (no topical branches). Commit 1 adds a copy of this plan at `[runvil-harness/plan/2026-11-30-1-engine-review-fixes.plan.md](runvil-harness/plan/2026-11-30-1-engine-review-fixes.plan.md)` so every subsequent commit in `runvil-harness` ends with `Plan: /plan/2026-11-30-1-engine-review-fixes.plan.md`.
- **One atomic commit per logical fix**: Each todo in Waves 1 through 6 maps to one focused commit (~38 code commits total). Whenever a commit changes behavior seen by a prompt author, Host, or Engine caller, update the matching `decisions/` page in the same commit (`runvil-harness/AGENTS.md:38-39`).
- **Commit message rules**: Generate every commit message strictly from the staged diff following `[.cursor/rules/commit.mdc](.cursor/rules/commit.mdc)` (subject <= 60 chars, imperative, one short paragraph, decisions/behavior/absences bullets, ASD-STE100 prose, backticked code symbols, `Plan: /plan/2026-11-30-1-engine-review-fixes.plan.md` last line). Commit without asking after each verified todo.
- **Red-green test-first on every behavior fix**:
  - Step 1 (Red): Write the regression test(s) (and control/boundary test where helpful) BEFORE editing production code. Run `cargo nextest run -p <crate> <test_filter>` and confirm the new test fails for the exact bug being fixed.
  - Step 2 (Green): Implement the fix (plus same-commit `decisions/` update if needed) and re-run the new test(s) plus the full affected crate test suite via `cargo nextest run -p <crate>`.
  - Exceptions: Doc-only commit (`w3-policy-case-docs`) verifies via `cargo doc` (`RUSTDOCFLAGS="-D warnings"`) and `node --test tools/docs-claims.mjs`; internal refactors/deletions (`w5-identity-unseal`, and the deletion half of `w5-ban-mode-drop-weak` after red-green testing the `__mode` ban) verify all remaining suites pass.
- **Per-commit gate**: Affected crate `cargo nextest run`, `cargo clippy --workspace --all-targets --all-features` with `CARGO_BUILD_WARNINGS=deny`, and `cargo fmt --all --check` (plus `cargo doc`, `cargo +<nightly> xtask api --check`, `cargo test -p build-xtask`, and `node --test tools/docs-claims.mjs` on commits touching docs, public API, module layout, or `decisions/`).
- **Per-wave gate and report sync**: At the end of each wave, run the full workspace `cargo nextest run --locked --workspace --all-features` plus all `AGENTS.md` checks, and prune the completed wave's entries from `[cabinet/_output/code-review-runvil-engine.md](cabinet/_output/code-review-runvil-engine.md)`.

```mermaid
flowchart LR
  S0[0. Clean Report] --> P0[Plan Copy]
  P0 --> W1[1. Model & Input]
  W1 --> W2[2. Store Claims]
  W2 --> W3[3. RealBackend]
  W3 --> W4[4. Leaks & Sched]
  W4 --> W5[5. Prune Defense]
  W5 --> W6[6. Lua & Errors]
  W6 --> V[7. Full Verify]
```

## Wave 0: Rewrite Findings Report

- Overwrite `[cabinet/_output/code-review-runvil-engine.md](cabinet/_output/code-review-runvil-engine.md)` in place (outside `runvil-harness` git, no YAML frontmatter, timestamp and model in italics at bottom, no staging paths in prose).
- Remove all 31 findings already fixed at `HEAD` (`79515462`), the 1 false finding (`S01-V1`), all cross-layer duplicates (folding duplicate IDs into one canonical entry each), all hostile-prompt-author items, and low-value doc/style/micro-allocation noise.
- Keep only the canonical worthwhile bugs scheduled in Waves 1 through 6 (plus a short appendix of narrow/deferred items explicitly set aside unless hit in production).

## Plan Copy Commit

- Copy this plan to `[runvil-harness/plan/2026-11-30-1-engine-review-fixes.plan.md](runvil-harness/plan/2026-11-30-1-engine-review-fixes.plan.md)` and commit it as the first commit on `master`.

## Wave 1: Model Loop, Panic Containment, and Untrusted Inputs

- **`w1-call-id-collision` (`E01-4`/`S04-2`/`S05-3`/`C01c-3`/`F030-1` + `C03-1`/`F153-1`)**:
  - Red test: multi-round `models.loop` scripted chat where rounds 1 and 2 both return `call_0` (must succeed with disambiguated stored IDs, not fail `lua_runtime`), plus `normalize-tests.rs` asserting duplicate-ID `InvalidParts` prose omits the raw provider ID string.
  - Fix: Add a zero-copy tool-call ID lookup helper on `MessageList` in `[runvil-harness/crates/runvil-internal/lua/src/messages.rs](runvil-harness/crates/runvil-internal/lua/src/messages.rs)`. In `[runvil-harness/crates/runvil-internal/lua/src/models_loop/machine.rs](runvil-harness/crates/runvil-internal/lua/src/models_loop/machine.rs)` (`Machine::next_call`), deterministically suffix colliding call IDs (`call_0_2`, `call_0_3`, ...) on both the assistant `ToolCallRecord` and matching `RecordRole::Tool` record while keeping raw provider IDs on events. In `[runvil-harness/crates/runvil-internal/model-client/src/normalize.rs](runvil-harness/crates/runvil-internal/model-client/src/normalize.rs)` (`check_unique_call_id`), replace `{id:?}` with call indices.
- **`w1-whitespace-replies` (`S04-1`/`F197-1`/`S04-4`)**:
  - Red test: `machine-tests.rs` and runtime scripted-chat test sending `ChatOutcome::Reply("  \n")` expecting `EmptyReply` with the standard `make_empty_reply_error(false)` phrase.
  - Fix: In `[runvil-harness/crates/runvil-internal/lua/src/models_loop/machine.rs](runvil-harness/crates/runvil-internal/lua/src/models_loop/machine.rs)` (`judge`), check `!reply.trim().is_empty()` and use `make_empty_reply_error(false)` for the fallback; update pinned tests in `machine-tests.rs` and `models_loop_contract.rs`.
- **`w1-usage-anchor` (`F064-1`/`F064-2`)**:
  - Red test: `compactors-tests.rs` asserting `usage(1000, 50, Some(5000))` anchors at `1000` (not `0`), and asserting coalesced/replaced assistant messages at index `sent` invalidate the anchor instead of skipping token estimation.
  - Fix: In `[runvil-harness/crates/runvil-internal/lua/src/compactors.rs](runvil-harness/crates/runvil-internal/lua/src/compactors.rs)`, clamp reasoning subtraction to completion only (`prompt + completion.saturating_sub(reasoning)`) and store/compare the actual anchored assistant reply `Message` in `UsageAnchor::count` (passed from `accept_chat` in `[runvil-harness/crates/runvil-internal/runtime/src/execute/scheduler/chat.rs](runvil-harness/crates/runvil-internal/runtime/src/execute/scheduler/chat.rs)` through `ChatAnchor::settle`).
- **`w1-lua-panic-catch` (`E01-2`)**:
  - Red test: Lua VM test forcing a panic inside a Rust callback during `start_block_coro`, `resume_block_coro_answer`, and `install_preludes` (or near-OOM ref-stack panic), asserting `Err` with `ErrorCode::Internal` rather than unwinding.
  - Fix: Wrap `start_block_coro`, `resume_block_coro`, `resume_block_coro_answer` in `[runvil-harness/crates/runvil-internal/lua/src/vm/run.rs](runvil-harness/crates/runvil-internal/lua/src/vm/run.rs)` and `install_preludes` in `[runvil-harness/crates/runvil-internal/lua/src/prelude.rs](runvil-harness/crates/runvil-internal/lua/src/prelude.rs)` in `std::panic::catch_unwind(AssertUnwindSafe(...))` returning `error::make_internal_error`.
- **`w1-discovery-regex-limit` (`F006-1`)**:
  - Red test: `discovery-refusals.rs` sending a nested repetition pattern (e.g., `a{100}{100}` / `\p{L}{100}{100}`) to `GetDynamicTools` and asserting compiled-size refusal, with `(?i)LOOK` as a passing control.
  - Fix: Switch `Regex::new` in `[runvil-harness/crates/runvil-internal/runtime/src/execute/scheduler/tool_call.rs](runvil-harness/crates/runvil-internal/runtime/src/execute/scheduler/tool_call.rs)` (`compiled`) to `RegexBuilder::new(pattern).size_limit(...).dfa_size_limit(...).build()`.
- **`w1-overlapping-nonce` (`F107-1`)**:
  - Red test: `untrusted-tests.rs` wrapping overlapping nonce text (`format!("{nonce}{}", &nonce[1..])` with `nonce[0] == nonce[31]` and `"a".repeat(32)`) and asserting zero surviving occurrences of `nonce` plus idempotence.
  - Fix: In `[runvil-harness/crates/runvil-internal/types/src/untrusted.rs](runvil-harness/crates/runvil-internal/types/src/untrusted.rs)` (`neutralize`), advance `rest` by `ch.len_utf8()` instead of `nonce.len()` (and delimiter length).
- **`w1-markdown-frontmatter-cap` (`C02-1`/`F138-2`/`S03-2`)**:
  - Red tests: `frontmatter.rs` tests for a 3.5 KB YAML alias bomb (must return `None` quickly without expanding 250k nodes) and a 21-digit `u128` integer (`id: 108176814619778619437`, must preserve frontmatter), plus `lua/src/tests/markdown/parse.rs` asserting `markdown.parse` refuses input over 1 MiB.
  - Fix: Add `serde.workspace = true` to `[runvil-harness/crates/runvil-internal/markdown/Cargo.toml](runvil-harness/crates/runvil-internal/markdown/Cargo.toml)`, replace `serde_yaml_ng::from_str::<Json>` in `[runvil-harness/crates/runvil-internal/markdown/src/parse/frontmatter.rs](runvil-harness/crates/runvil-internal/markdown/src/parse/frontmatter.rs)` with a custom bounded `DeserializeSeed`/`Visitor` (node/string-byte/depth caps, `deserialize_str` key coercion, non-finite float -> `null`, `u128`/`i128` -> `f64`), and give `markdown.parse` in `[runvil-harness/crates/runvil-internal/lua/src/markdown.rs](runvil-harness/crates/runvil-internal/lua/src/markdown.rs)` a dedicated 1 MiB cap (keeping `json.decode` at 8 MiB; update `decisions/prompt-language.md`).
- **`w1-markdown-list-crlf` (`F062-1`/`F055-1`/`F157-1`)**:
  - Red tests: `parse-tests.rs` asserting `- \# x` preserves `\# x` and `- [1]: http://x` preserves `[1]: http://x`; `render-tests.rs` asserting CRLF prose blocks `"one\r\n\r\n"` + `"two"` do not gain an extra `\n`.
  - Fix: Fix list-item slicing in `[runvil-harness/crates/runvil-internal/markdown/src/parse/events.rs](runvil-harness/crates/runvil-internal/markdown/src/parse/events.rs)` and `[runvil-harness/crates/runvil-internal/markdown/src/parse/flat.rs](runvil-harness/crates/runvil-internal/markdown/src/parse/flat.rs)`, and include `'\r'` in `BLANK` / `is_blank` in `[runvil-harness/crates/runvil-internal/markdown/src/render.rs](runvil-harness/crates/runvil-internal/markdown/src/render.rs)` (guarding `parted` behind `prose && self.after_prose`).

## Wave 2: Store Determinism and Replay

- **`w2-conflict-ordinals` (`S02-2`/`F063-2`)**:
  - Red test: run the same two-task store conflict twice in one process and assert identical `Error::message` and identical `EffectAnswer::record()`, plus multi-claim conflict ordering test.
  - Fix: Assign deterministic per-scope `ordinal: u64` counters in fork/attach order inside `[runvil-harness/crates/runvil-internal/vfs/src/handle/scope.rs](runvil-harness/crates/runvil-internal/vfs/src/handle/scope.rs)`, store `ordinal` on claims, pick minimum conflicts by `(cross_scope, other_ordinal, other_clock, other_kind)` across `[runvil-harness/crates/runvil-internal/vfs/src/handle/claims.rs](runvil-harness/crates/runvil-internal/vfs/src/handle/claims.rs)`, `[runvil-harness/crates/runvil-internal/vfs/src/handle/claims_tree.rs](runvil-harness/crates/runvil-internal/vfs/src/handle/claims_tree.rs)`, and `[runvil-harness/crates/runvil-internal/vfs/src/handle/prune.rs](runvil-harness/crates/runvil-internal/vfs/src/handle/prune.rs)`, and format with `identity #{ordinal}` (or `from another scope`). Update the 5 existing `ExecId` test assertions (2 VFS, 3 runtime).
- **`w2-reply-clock-snapshot` (`M17-1`/`F146-1`/`F092-1`/`F092-2`)**:
  - Red tests: VFS test asserting a child's post-join write conflicts with its owner until joined again; runtime test asserting a task's post-`tasks.reply` write conflicts with its owner regardless of whether `deliver` runs before or after the post-reply write.
  - Fix: Advance `child_identity.own = child_identity.own.next()` in `ScopeInner::merge` (`scope.rs:355-392`). Expose Engine-only `ClockSnapshot` plus `snapshot_scope`/`join_snapshot` free functions in non-facade `pub mod detail` of `[runvil-harness/crates/runvil-internal/vfs/src/lib.rs](runvil-harness/crates/runvil-internal/vfs/src/lib.rs)` (keeping `public-api.txt` untouched). Snapshot on `dispatch_reply` (`inbox.rs`), join snapshot on `deliver` (`waits.rs`), and clear snapshot on `close`/`complete` (`tasks.rs`).
- **`w2-symmetric-glob-claims` (`M17-2`/`F158-1`/`F158-2`/`F063-4`)**:
  - Red tests: order-independence matrix testing both `(op_a, op_b)` and `(op_b, op_a)` for `glob("*/")` vs `write("d/x.md")`, `glob("work/2/*.md")` vs `write("work/1/a.md")`, partial-segment `glob("/a/foo*")` vs `remove("/a/foobar", true)`, and `list("/")` vs `write("/a")`.
  - Fix: In `[runvil-harness/crates/runvil-internal/vfs/src/handle/claims_tree.rs](runvil-harness/crates/runvil-internal/vfs/src/handle/claims_tree.rs)` (`claim_glob`), compile the glob once and scan `tables.ancestors` with `matches_tokens`. In `[runvil-harness/crates/runvil-internal/vfs/src/handle/region.rs](runvil-harness/crates/runvil-internal/vfs/src/handle/region.rs)`, fix `pattern_overlaps_subtree` with segment-level matching, fix `subtree_covers("/", ...)`, and fix `parent_of("/a")` + root `claim_list("/")`.

## Wave 3: `RealBackend` Containment, Permissions, and VFS Correctness

- **`w3-atomic-write` (`F142-6`/`M18-8`/`F142-1`/`F142-9`)**:
  - Red tests: pre-planted temp-name symlink test (must not overwrite target outside root), Unix `0755`/`0600` permission preservation test on overwrite, and 245-byte filename write test.
  - Fix: In `[runvil-harness/crates/runvil-internal/vfs/src/real/files.rs](runvil-harness/crates/runvil-internal/vfs/src/real/files.rs)`, use `OpenOptions::new().write(true).create_new(true)` with bounded retry and `.vfs-tmp-{pid}-{seq}`, removing temp only if `create_new` succeeded; add `copy_permissions(dest, &file)` in `real/unix.rs` (`mode & 0o777` via `file.set_permissions` before `write_all`) with no-ops on Windows/fallback.
- **`w3-real-glob` (`M18-1`/`F142-2`/`M19-1`/`C08-6`/`F142-8`)**:
  - Red tests: `glob("/README.md")` and `glob("/d/*.txt")` succeeding despite an unrelated unreadable/non-UTF-8 nested subdir; `glob("*")` / `glob("*/")` including in-root symlinked files/dirs while skipping dangling/escaping symlinks and avoiding symlink loops.
  - Fix: Replace recursive `walk` in `[runvil-harness/crates/runvil-internal/vfs/src/real/files.rs](runvil-harness/crates/runvil-internal/vfs/src/real/files.rs)` and `[runvil-harness/crates/runvil-internal/vfs/src/real.rs](runvil-harness/crates/runvil-internal/vfs/src/real.rs)` with an iterative segment-pruned `walk_glob` backing both `RealAccess::glob` and an overridden `RealAccess::glob_kind`, using `entry.file_type()` and deterministic ancestor-chain cycle detection.
- **`w3-real-error-parity` (`M18-3`/`F032-2`/`F142-4`)**:
  - Red tests: `rename("/a.txt", "/docs")` reporting `IsADirectory { path: "/docs" }`, `rename("/dir1", "/nonempty")` reporting `DirectoryNotEmpty { path: "/nonempty" }`, `write("/f.txt/g.txt", ...)` returning `NotADirectory { path: "/f.txt" }`, and failed writes rolling back newly created empty parent dirs.
  - Fix: Pre-validate `rename` destinations via `symlink_metadata` (mapping dest errors to `to` and handling Windows empty-dir replacement), walk virtual ancestors in `create_parent`/`mkdir` for `NotADirectory`, roll back newly created empty parent dirs on failure, and align `copy` checks with `MemoryBackend` in `[runvil-harness/crates/runvil-internal/vfs/src/real.rs](runvil-harness/crates/runvil-internal/vfs/src/real.rs)` and `[runvil-harness/crates/runvil-internal/vfs/src/real/files.rs](runvil-harness/crates/runvil-internal/vfs/src/real/files.rs)`.
- **`w3-policy-case-docs` (`C08-4`/`F144-1`)**:
  - Fix (doc-only): Keep `Policy::check` receiving canonical paths (preserving `ModePolicy`'s strict `.md` rule and uppercase allowlists), and document the case-sensitivity requirement for custom denylist policies on Windows/macOS rooted mounts in `[runvil-harness/crates/runvil-internal/vfs/src/traits/policy.rs](runvil-harness/crates/runvil-internal/vfs/src/traits/policy.rs)` and `[runvil-harness/decisions/files-and-the-vfs.md](runvil-harness/decisions/files-and-the-vfs.md)`. Verify with `cargo doc` and `node --test tools/docs-claims.mjs`.
- **`w3-lines-crlf-memory-str-replace` (`F124-2`/`C08-11`)**:
  - Red tests: bounded `Read` on `"a\r\nb\r\nc\r\n"` preserving `"b\r\nc"` so a follow-up `str_replace` succeeds; concurrent-thread `MemoryAccess::str_replace` test verifying atomic non-lost edits.
  - Fix: Switch `[runvil-harness/crates/runvil-internal/vfs/src/handle/lines.rs](runvil-harness/crates/runvil-internal/vfs/src/handle/lines.rs)` from `.lines()` to `.split_inclusive('\n')`, and override `str_replace` in `[runvil-harness/crates/runvil-internal/vfs/src/memory.rs](runvil-harness/crates/runvil-internal/vfs/src/memory.rs)` under a single `self.tree()` lock.

## Wave 4: Runtime Scheduler, Timeouts, Memory Leaks, and Debug Events

- **`w4-var-weak-registry` (`F056-1`)**:
  - Red test: small-heap `sys_and_var.rs` test replacing `var.q = { ... }` / draining a table thousands of times under a tight `lua_memory_bytes` cap (fails with OOM today, passes once collected).
  - Fix: Give `guarded_data` in `[runvil-harness/crates/runvil-internal/lua/src/var.rs](runvil-harness/crates/runvil-internal/lua/src/var.rs)` a metatable with `__mode = "k"`.
- **`w4-chain-clear-ended` (`M15a-1`/`F001-1`/`C06-2`)**:
  - Red test: unit/scheduler test checking that an ended/aborted chain drops its `Arc` strong reference to `ctx.args` and clears `var`, `anchor`, and `seed`.
  - Fix: Add `Chain::clear_ended()` in `[runvil-harness/crates/runvil-internal/runtime/src/execute/scheduler/chain_record.rs](runvil-harness/crates/runvil-internal/runtime/src/execute/scheduler/chain_record.rs)` (clearing `var`, `anchor`, `seed`, `selection`, `walk.below`, `parked`, and resetting `ctx.args` to a shared empty `Arc` in `[runvil-harness/crates/runvil-internal/runtime/src/execute/context.rs](runvil-harness/crates/runvil-internal/runtime/src/execute/context.rs)`), invoked at `finish`, `abort_subtree`, and `teardown`.
- **`w4-arc-fanout-var` (`F066-1`)**:
  - Red test: assert two fanout spawn requests share pointer identity (`Arc::ptr_eq`) for their `var` snapshot.
  - Fix: Return opaque `VarSnapshot(Arc<serde_json::Value>)` userdata from `var_snapshot` in `[runvil-harness/crates/runvil-internal/lua/src/coro.rs](runvil-harness/crates/runvil-internal/lua/src/coro.rs)` (keeping table fallback in `shim_var`), and switch `Request::Spawn.var`, `Request::Call.var`, `ChainStart.var`, and `Chain.var` to `Arc<serde_json::Value>`.
- **`w4-nested-fanout-admission` (`C06-3`/`F035-2`)**:
  - Red test: nested fanout test (`N` outer arms x `M` inner arms under `max_concurrency = 1`) asserting `section_vm_peak() <= 3` instead of growing with `N`.
  - Fix: In `[runvil-harness/crates/runvil-internal/runtime/src/execute/scheduler/admission.rs](runvil-harness/crates/runvil-internal/runtime/src/execute/scheduler/admission.rs)` (`plan`), visit `self.spawned` sorted by `(Reverse(tree.ancestors(id).count()), queue_index)`; update `admission-tests.rs:142-160` and `[runvil-harness/decisions/tasks-and-fanout.md](runvil-harness/decisions/tasks-and-fanout.md)`.
- **`w4-timer-wakeup-and-cancel` (`F035-1`/`F054-1`)**:
  - Red tests: task under `max_concurrency = 1` waiting with `{ timeout = 0.05 }` on a slow child wakes when timer fires and cancels the child; graceful stop dropping a timer while owner is `Parked::Queued` between `tasks.join` rounds raises `canceled` instead of returning `timed_out = true`.
  - Fix: Add `Admission::reclaim_for_timer` in `[runvil-harness/crates/runvil-internal/runtime/src/execute/scheduler/admission.rs](runvil-harness/crates/runvil-internal/runtime/src/execute/scheduler/admission.rs)` for `fire_timer` (`timer.rs`) and `drop_timer` (`apply.rs`); return `Err(Error::canceled())` in `[runvil-harness/crates/runvil-internal/runtime/src/execute/scheduler/waits.rs](runvil-harness/crates/runvil-internal/runtime/src/execute/scheduler/waits.rs)` (`dispatch_join_any`) for canceled internal timers, plus `not task_ok` guard in `[runvil-harness/crates/runvil-internal/lua/src/__impl_tasks.lua](runvil-harness/crates/runvil-internal/lua/src/__impl_tasks.lua)`.
- **`w4-zero-clone-require` (`F081-2`/`F109-1`)**:
  - Red test: `require` test counting `load` invocations across repeated `require '/lib'` (and `require ' / lib '`) calls, asserting `load` runs exactly once while `resolve` still runs per call.
  - Fix: Split `install_require` across `[runvil-harness/crates/runvil-internal/lua/src/require.rs](runvil-harness/crates/runvil-internal/lua/src/require.rs)`, `[runvil-harness/crates/runvil-internal/lua/src/__impl_require.lua](runvil-harness/crates/runvil-internal/lua/src/__impl_require.lua)`, and `[runvil-harness/crates/runvil-internal/runtime/src/execute/walk_target.rs](runvil-harness/crates/runvil-internal/runtime/src/execute/walk_target.rs)` into `resolve(path) -> (LibraryKey, String)` and `load(&LibraryKey) -> Library`, and back `LuaProgram` with `Arc`.
- **`w4-failed-round-debug-events` (`C06-5`/`F052-1`)**:
  - Red test: `debug_and_counts.rs` running a `models.loop` / `models.infer` round that returns `EmptyReply` (with `FinishReason`) and a failed round under `with_report_debug(true)`, asserting `Event::Request` and `Event::Response` both fire while `Completion::raw() == None` success tests remain unchanged.
  - Fix: Stash optional `debug_request` on `Continuation::Chat`/`Infer` in `[runvil-harness/crates/runvil-internal/runtime/src/execute/scheduler/effects.rs](runvil-harness/crates/runvil-internal/runtime/src/execute/scheduler/effects.rs)` when `emitter.captures_debug()` is true, and emit `Event::Request` + `Event::Response` in `ArrivedRound::failed` (`chat.rs`) and `accept_infer` (`infer.rs`).

## Wave 5: Targeted Wrong-Threat-Model Cleanup

- **`w5-ban-mode-drop-weak`**:
  - Red test: `setmetatable({}, { __mode = "k" })` and `setmetatable({}, { __mode = "v" })` raise a sandbox refusal error (matching `__gc`).
  - Fix: Refuse `rawget(metatable, "__mode") ~= nil` for all tables in `[runvil-harness/crates/runvil-internal/lua/src/__impl_globals.lua](runvil-harness/crates/runvil-internal/lua/src/__impl_globals.lua)` (`replace_metatable`). Remove `[runvil-harness/crates/runvil-internal/lua/src/weak.rs](runvil-harness/crates/runvil-internal/lua/src/weak.rs)` and `[runvil-harness/crates/runvil-internal/lua/src/meta_names.rs](runvil-harness/crates/runvil-internal/lua/src/meta_names.rs)` via `git rm` (never the Delete tool). Remove `CancelHook::poll`/`installed` (`hardening.rs`), `author_index`/`read_weakness` (`globals.rs`), `ReadCost::Mode`/`NODES_PER_VIEW`/`charge_view` (`walk_budget.rs`), and all `refuse_weak`/`ModeBudget`/`MetaNames` calls and adversarial weak-table tests across `runvil-lua`. Sync `[runvil-harness/decisions/prompt-language.md](runvil-harness/decisions/prompt-language.md)` and `[runvil-harness/decisions/engine.md](runvil-harness/decisions/engine.md)`.
- **`w5-identity-unseal`**:
  - Fix (internal refactor): Register every Engine view in weak-keyed `VIEW_BACKING_REGISTRY` (`__mode = "k"`) inside `[runvil-harness/crates/runvil-internal/lua/src/proxy.rs](runvil-harness/crates/runvil-internal/lua/src/proxy.rs)` (`proxy -> data_table` for table-backed views, `proxy -> label_string` for function-backed views like `sys`) and replace duck-typed metatable walking + lazy `Unsealed::Unreadable(Option<LuaString>)` with one `raw_get` lookup. Add test confirming a hand-built author proxy with `__metatable` is not duck-typed as an Engine view while `args`/`var`/`sys` keep unsealing cleanly.
- **`w5-log-and-notfound-ux`**:
  - Red tests: `log()` accepts multiline strings, >256-char strings, and >1,024 calls without `LuaQuota`; `section_path::make_not_found_error` lists available section names; `TaskArena` distinguishes nonexistent task IDs from tasks owned by another chain.
  - Fix: Lift artificial caps/control-char bans in `[runvil-harness/crates/runvil-internal/lua/src/engine_globals.rs](runvil-harness/crates/runvil-internal/lua/src/engine_globals.rs)` and `vm.rs`; remove `RunLimits::lua_log_events` in `[runvil-harness/crates/runvil-internal/runtime/src/execute/params.rs](runvil-harness/crates/runvil-internal/runtime/src/execute/params.rs)` and `section_context.rs` (updating `crates/runvil-engine/public-api.txt` and `crates/runvil/public-api.txt` via `cargo +<nightly> xtask api --update`); list available sections in `[runvil-harness/crates/runvil-internal/runtime/src/section_path.rs](runvil-harness/crates/runvil-internal/runtime/src/section_path.rs)`; distinguish nonexistent task IDs in `[runvil-harness/crates/runvil-internal/runtime/src/execute/scheduler/tasks.rs](runvil-harness/crates/runvil-internal/runtime/src/execute/scheduler/tasks.rs)`; sync `[runvil-harness/decisions/engine.md](runvil-harness/decisions/engine.md)` and `[runvil-harness/decisions/prompt-language.md](runvil-harness/decisions/prompt-language.md)`.

## Wave 6: Lua Ergonomics, Views, `sys`, and Diagnostics

- **`w6-array-metatables` (`M04-1`)**:
  - Red test: empty `store.glob()`, empty `tasks.pending()`, and empty `tasks.status(t).tasks` encode to `"[]"` via `json.encode`.
  - Fix: Attach `lua.array_metatable()` to sequences in `[runvil-harness/crates/runvil-internal/lua/src/protocol/render.rs](runvil-harness/crates/runvil-internal/lua/src/protocol/render.rs)` and via a `new_array` capture in `[runvil-harness/crates/runvil-internal/lua/src/coro.rs](runvil-harness/crates/runvil-internal/lua/src/coro.rs)` + `[runvil-harness/crates/runvil-internal/lua/src/__impl_tasks.lua](runvil-harness/crates/runvil-internal/lua/src/__impl_tasks.lua)`.
- **`w6-dotted-prose-globals` (`F058-3`)**:
  - Red test: `{{ cfg.name }}` succeeds when `cfg = { name = "ok", helper = function() end }` (and `{{ math.pi }}` succeeds), while `{{ ghost.x }}` keeps `unknown_namespace` and `{{ str.upper }}` returns `missing_key` without indexing Lua's string metatable.
  - Fix: Introduce `GlobalLookup::{MissingGlobal, MissingKey, Found(Json)}` in `[runvil-harness/crates/runvil-internal/lua/src/prose.rs](runvil-harness/crates/runvil-internal/lua/src/prose.rs)` taking `&[&str]` path segments from `[runvil-harness/crates/runvil-internal/runtime/src/subst.rs](runvil-harness/crates/runvil-internal/runtime/src/subst.rs)`, traversing tables hop-by-hop and converting only the leaf with `data_of`.
- **`w6-views-options-prelude-var` (`F028-5`/`F044-1`/`F080-2`)**:
  - Red tests: `json.encode(x, var.opts)` honors `{ debug = true }`, `models.use('strong', var.opts)` honors `{ temperature = ... }`, and a Pack prelude sees `#var.items`, `pairs(var)`, `next(var)`, and `json.encode(var)` live while nested tables remain strictly read-only.
  - Fix: Unseal options via Wave 5's O(1) `proxy::view_data` in `[runvil-harness/crates/runvil-internal/lua/src/json/encode.rs](runvil-harness/crates/runvil-internal/lua/src/json/encode.rs)` and `[runvil-harness/crates/runvil-internal/lua/src/models.rs](runvil-harness/crates/runvil-internal/lua/src/models.rs)`. Mirror a read-only `ro_data` table alongside `data` in `[runvil-harness/crates/runvil-internal/lua/src/var.rs](runvil-harness/crates/runvil-internal/lua/src/var.rs)` wrapped in `read_only_proxy` for `[runvil-harness/crates/runvil-internal/lua/src/prelude.rs](runvil-harness/crates/runvil-internal/lua/src/prelude.rs)` (updating `prelude-tests.rs:226` and `decisions/prompt-language.md`).
- **`w6-live-sys-in-place` (`F084-1`/`F084-2`/`F185-1`)**:
  - Red tests: `local s = sys; tools.call(...); assert(s.model == sys.model)` passes (`s == sys`), and calling `models.use('strong')` after a tool call updates both `sys.model` and `{{ sys.model }}` (keeping `unknown sys field 'model'` before the first tool call).
  - Fix: Back `seal_sys` in `[runvil-harness/crates/runvil-internal/lua/src/sys.rs](runvil-harness/crates/runvil-internal/lua/src/sys.rs)` directly with `Arc<Mutex<Json>>` (`sys_live`) so `re_seal_sys` (`vm/install.rs`) updates in place without touching `_G.sys`, and have `models.use` (`models.rs`) update `sys_live["model"]` when `"model"` is already present.
- **`w6-close-cleanup-guards` (`C01-3`/`F012-2`)**:
  - Red tests: catching a C-boundary yield error inside `string.gsub` around `models.loop()` leaves `loop_running` clear for a subsequent `models.loop()`; catching a C-boundary yield error in model-first `tasks.fanout(model, ...)` restores the chain's previous model selection.
  - Fix: Add `LoopGuard` userdata (`MetaMethod::Close` + `Drop`) in `models_loop.rs` / `__impl_coro.lua::drive`, and install a `<close>` table guard in `__impl_fanout.lua` ahead of `set_selection`.
- **`w6-adhoc-extra-keys` (`F093-3`)**:
  - Red test: `tools.adhoc` rejects `{ "string", description = "x" }` and `{ "integer", "desc", 10 }` instead of silently dropping descriptions.
  - Fix: Reject any key other than integer `1` or `2` in `[runvil-harness/crates/runvil-internal/lua/src/tools/decode.rs](runvil-harness/crates/runvil-internal/lua/src/tools/decode.rs)` (`declared`).
- **`w6-messages-userdata-err` (`F014-4`)**:
  - Red test: `messages.append(messages[1])` (dot instead of colon) raises `kind == "lua"` instead of `internal`, and a cancel/memory error during `messages:append` is not wrapped as a JSON validation error.
  - Fix: Classify `mlua::Error::UserDataTypeMismatch` as `LuaRuntime` in `[runvil-harness/crates/runvil-internal/lua/src/error_value.rs](runvil-harness/crates/runvil-internal/lua/src/error_value.rs)` and propagate non-`DeserializeError` failures unwrapped in `[runvil-harness/crates/runvil-internal/lua/src/messages.rs](runvil-harness/crates/runvil-internal/lua/src/messages.rs)`.
- **`w6-tools-stats-seeding` (`F087-1`)**:
  - Red test: calling `tools.call('tools/a', {})`, then `tools.offer('tools/b')`, then reading `tools.stats.tools['tools/b']` returns `0` instead of falsely claiming `'tools/b'` was neither offered nor called.
  - Fix: Seed newly offered tool IDs into `ToolCallCounts` once `counts` is installed (on `tools.offer` / Static Set freeze).
- **`w6-model-tool-args` (`F029-2`)**:
  - Red test: model tool call passing `u64` `9223372036854775809` (above `i64::MAX`) reaches the bound Rust tool with its exact integer value intact.
  - Fix: Pass model tool-call arguments through the trampoline as opaque `ModelToolArgs(serde_json::Value)` userdata (`models_loop.rs` + `protocol/parse/tools.rs`), keeping the Lua table fallback for script `tools.call` and `tools.call_as_model`.
- **`w6-block-error-placement` (`S05-2`/`F008-1`/`M07-3`)**:
  - Red tests: `return {}` has `at == Some(block_first_line)` on top-level runs and in `call`/`execute` children (not caller's line); raising inside a helper defined in block 1 and called from block 2 maps to block 1's prompt line; `<[string "line N"]:K>` function-definition markers do not hijack `at`.
  - Fix: Place `block_result` failures on `program.source_line()` via `authored_at` in `[runvil-harness/crates/runvil-internal/lua/src/vm/run.rs](runvil-harness/crates/runvil-internal/lua/src/vm/run.rs)`, track started `block_programs` on `SectionVm` (`vm.rs` + `vm/run.rs`), and require trailing `:` in `[runvil-harness/crates/runvil-internal/lua/src/chunk_line.rs](runvil-harness/crates/runvil-internal/lua/src/chunk_line.rs)` (`map_chunk_line_to_absolute`).
- **`w6-retained-error-codes` (`F068-1`/`F112-1`)**:
  - Red tests: re-raising a caught `CallDepthExceeded`/`ArgsInvalid`/`Substitution`/`LuaQuota` error table after another yield preserves its `ErrorCode`; a fanout arm failing with one of those codes while live siblings are canceled preserves its code and child location.
  - Fix: Track `retained: bool` on `StashedFailure` (`coro.rs`), keep `placed_like(raised, &mapped)` whenever `stashed.retained || raised.code != ErrorCode::LuaRuntime` in `vm/run.rs::kept_failure`, and fix `ErrorKind::ModelRequired` in `error_value.rs:874`.
- **`w6-frontmatter-and-error-prose` (`F116-1`/`F005-2`/`C07-1`/`C05-1`/`F041-1`)**:
  - Red tests: frontmatter YAML error prints matching file line in both `message` and `at`; linked-prompt frontmatter error includes filename in `located_message()`; missing `runvil:` prose tells reader to add `runvil: 0` (and `InvalidRange`/`InvalidPath`/`ModelRequired` prose is accurate); closing fence followed by bare `\r` parses without `Internal`.
  - Fix: Shift `serde_yaml_ng`'s relative `at line X` to `X + 1` in `[runvil-harness/crates/runvil-internal/prompt/src/error.rs](runvil-harness/crates/runvil-internal/prompt/src/error.rs)`, include `at.file` for linked-prompt parser errors in `[runvil-harness/crates/runvil-internal/types/src/error.rs](runvil-harness/crates/runvil-internal/types/src/error.rs)`, set specific prose for missing `runvil:` in `drive.rs:363`, fix default prose on `InvalidRange`/`InvalidPath`/`ModelRequired`, and normalize `\r\n` and bare `\r` to `\n` in `[runvil-harness/crates/runvil-internal/prompt/src/frontmatter.rs](runvil-harness/crates/runvil-internal/prompt/src/frontmatter.rs)`.
- **`w6-pack-causes-and-structured` (`M16-1`/`C04-2`/`F070-1`)**:
  - Red tests: unusable-Pack tool call returns `ErrorCode::Internal`; `Error::with_cause` on a Pack error survives in `Error::message` while `Canceled`/`Internal` stay unrecoded in `lua::error::tool()`; invalid JSON from a `ToolOutputKind::Structured` tool does not emit `TOOL_CALL_SUCCEEDED`.
  - Fix: Return `ErrorCode::Internal` in `[runvil-harness/crates/harness-internal/runner/src/packs.rs](runvil-harness/crates/harness-internal/runner/src/packs.rs)`, preserve `error.message` causes and pass through `Canceled`/`Internal` in `[runvil-harness/crates/runvil-internal/lua/src/error.rs](runvil-harness/crates/runvil-internal/lua/src/error.rs)` (`tool`), and parse/validate `ToolOutputKind::Structured` before emitting `TOOL_CALL_SUCCEEDED` in `[runvil-harness/crates/runvil-internal/lua/src/dispatch.rs](runvil-harness/crates/runvil-internal/lua/src/dispatch.rs)` / `apply.rs`.

## Wave 7: Final Verification and Report Sync

- Run the full verification gate from `[runvil-harness/AGENTS.md](runvil-harness/AGENTS.md)`:
  - `cargo nextest run --locked --workspace --all-features`
  - `cargo clippy --workspace --all-targets --all-features` with `CARGO_BUILD_WARNINGS=deny`
  - `cargo fmt --all --check`
  - `cargo doc --workspace --no-deps --all-features` and `cargo doc -p runvil-engine --no-deps` with `RUSTDOCFLAGS="-D warnings"`
  - `cargo +<nightly> xtask api --check` (verifying only the intentional `RunLimits::lua_log_events` removal changed the facade listings)
  - `cargo test -p build-xtask`
  - `node --test tools/docs-claims.mjs`
- Finalize `[cabinet/_output/code-review-runvil-engine.md](cabinet/_output/code-review-runvil-engine.md)` so every fixed entry is removed and only the short deferred/production-watch appendix remains.
