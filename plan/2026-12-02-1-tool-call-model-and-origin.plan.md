---
name: Model and Origin on Tool Calls
overview: Pass the call's origin (caller, section, entry) and the requesting round's full ModelInfo to every tool call across the Engine, Harness, and C Plugin contract (version 0.8), and update the documentation and downstream pins across all repositories.
todos:
  - id: harness-engine-model
    content: "runvil-harness commits 1-2: testable commits for plan record, ModelInfo in MessageList::last_model, Effect::ToolCall.model, ToolContext::model, tests, public-api.txt, rust-rulebook pass"
    status: pending
  - id: harness-loader-0-8
    content: "runvil-harness commit 3: testable commit pinning contract 0.8, EntryPack/Steps lending caller, section, entry, and model JSON, test-plugin and e2e tests, decisions/tools-and-packs.md and harness-and-host.md, rust-rulebook pass"
    status: pending
isProject: false
---

# Pass the Model and Origin to Tool Calls (Contract 0.8)

## The idea in plain terms

Today a render (`RV_PACK_RENDER` and `RenderContext`) learns the section entry (`sys.id`) and the full `ModelInfo` (`server`, `name`, `description`, `context`, `thinking`, and `provider`) of the section's first model round, while a tool call learns less:

- In the Engine and Harness (`Effect::ToolCall` and `ToolContext`), a tool call receives `ToolCallOrigin` (`section`, `caller`, `entry`, and `model` as a bare model-name string), without the rest of the round's `ModelInfo`.
- Across the C Plugin contract (`RvToolCallArgs` and `runvil_plugin_sdk::ToolCall`), a tool call receives only `tool`, `arguments`, `resources`, the file functions, and `waker`. A contract Plugin cannot tell whether a script or a model called it, which section or entry made the call, or which model requested the call.

This change gives every tool call both the call's origin and, when a model round requested the call, that round's full model facts:

- **In the Engine (`runvil-lua` and `runvil-runtime`):** `MessageList::commit` records the round's `ModelInfo` (`binding.render_info()`) instead of only `binding.id().name()`. When a model round requests a tool call (`CallSite::Model` or `CallSite::Batch`), `prepare_catalog_call` attaches `Some(ModelInfo)` to `Effect::ToolCall` and sets `origin.model` to the model's name as before. When Lua calls `tools.call` directly (`CallSite::Script`), `model` is `None`.
- **In the Harness (`runvil-plugin` and `harness-runner`):** `ToolContext<'a>` gains `model: Option<&'a ModelInfo>` and `ToolContext::model(&self) -> Option<&'a ModelInfo>`, populated by `RunPacks::call`.
- **In the C contract (`runvil-plugin-sys` v0.8):** `RvToolCallArgs` gains `caller: RvCaller` (`RV_CALLER_MODEL = 0`, `RV_CALLER_SCRIPT = 1`, placed in the 4-byte `reserved` slot after `size`) and three `RvStr` fields at the end: `section`, `entry` (empty when unset), and `model` (the same JSON object shape as `RvPackRenderArgs.model` when a model round asked for the call, and empty for a script call). Every step of one call gets the same values.
- **In the SDK (`runvil-plugin-sdk` v0.8):** `ToolCall<'a>` gains `caller(&self) -> Caller`, `section(&self) -> &'a str`, `entry(&self) -> Option<&'a str>`, and `model(&self) -> Option<&'a str>`, backed by copies in `CallState` taken on the first step. The fake Host (`testing`) defaults a call to `Caller::Model`, `section: "Test"`, `entry: Some("0.0")`, and `model: None`, and adds builder setters on `testing::Call` so existing Plugin test suites compile unchanged while new tests can exercise every field.

```mermaid
flowchart LR
  Chat[prepare_chat] -->|"ModelInfo"| MsgList[MessageList]
  MsgList -->|"last_model"| EffectTC[Effect ToolCall]
  EffectTC -->|"origin + model"| ToolCtx[ToolContext]
  ToolCtx -->|"JSON + RvCaller"| Loader[EntryPack call]
  Loader -->|"RvToolCallArgs"| SdkCall[SDK ToolCall]
```

## Wave 2: `runvil-harness` and the three Plugin repositories

- **`runvil-harness` Commit 1: `Add the plan for the tool call model and origin`**
  - Commit the plan copy to `plan/2026-12-02-1-tool-call-model-and-origin.plan.md`.

- **`runvil-harness` Commit 2: `Carry the requesting round's ModelInfo on Effect::ToolCall and ToolContext`**
  - In `crates/runvil-internal/lua/src/messages.rs`:
    - Change `last_send` from `Option<(RoundId, String, Vec<Message>)>` to `Option<(RoundId, ModelInfo, Vec<Message>)>`.
    - Update `MessageList::commit` to accept `model: ModelInfo` and `MessageList::last_model(&self) -> Option<ModelInfo>` to return `Option<ModelInfo>`.
  - In `crates/runvil-internal/runtime/src/execute/scheduler/chat.rs`:
    - Pass `binding.render_info()` into `list.commit(round.id, binding.render_info(), &conversation)`.
  - In `crates/runvil-internal/runtime/src/execute/run.rs` and `crates/runvil-internal/runtime/src/execute/scheduler/tool_call.rs`:
    - Add `model: Option<ModelInfo>` to `Effect::ToolCall`.
    - In `prepare_catalog_call`, set `origin.model = model.as_ref().map(|info| info.id().name().to_owned())` and pass `model` into `Effect::ToolCall`.
  - In `crates/runvil-plugin/src/context.rs` and `crates/runvil-plugin/src/testing.rs`:
    - Add `model: Option<&'a ModelInfo>` to `ToolContext<'a>`, `ToolContext::with_model(mut self, model: &'a ModelInfo) -> Self`, and `ToolContext::model(&self) -> Option<&'a ModelInfo>`.
    - Add `TestCall::with_model(mut self, model: ModelInfo) -> Self` in `runvil-plugin/src/testing.rs`.
  - In `crates/harness-internal/runner/src/effect_loop.rs` and `crates/harness-internal/runner/src/packs.rs`:
    - Forward `model: Option<ModelInfo>` from `Effect::ToolCall` into `RunPacks::call` and attach it to `ToolContext`.
  - Bless `crates/runvil-engine/public-api.txt` and `crates/runvil/public-api.txt`, and add tests in `tool_call_origins.rs`, `runvil-plugin`, and `harness-runner` proving `cx.model()` carries the requesting round's full `ModelInfo` on model calls and `None` on script calls.

- **`runvil-harness` Commit 3: `Pin contract 0.8 and lend origin and model in RV_TOOL_CALL`**
  - Update the root `Cargo.toml` and `Cargo.lock` to pin `runvil-plugin-sys = "0.8.0"` at the `api-v0.8.0` commit.
  - In `crates/harness-internal/plugin-loader/src/pack.rs` and `crates/harness-internal/plugin-loader/src/call.rs`:
    - Make `model_text(model: &ModelInfo) -> String` `pub(crate)`.
    - Pass `cx.origin()` and `cx.model()` into `Steps::new`.
    - In `Steps`, store `caller: RvCaller` (`RV_CALLER_MODEL` or `RV_CALLER_SCRIPT`), `section: String`, `entry: String` (`origin.entry.as_deref().unwrap_or_default().to_owned()`), and `model: String` (`model.map(model_text).unwrap_or_default()`), and lend them in `RvToolCallArgs` on every step.
  - Update `crates/harness-internal/test-plugin/src/lib.rs`, its unit tests, the loader's `call-tests.rs` and `plugin-tests-host.rs`, and the end-to-end tests in `crates/harness-internal/test-plugin/tests/it/` to verify that a library Plugin receives `caller`, `section`, `entry`, and `model` on both model calls and script calls.
  - Update `decisions/tools-and-packs.md` and `decisions/harness-and-host.md` to reflect contract 0.8, `ToolContext::model`, and `RvToolCallArgs` carrying `caller`, `section`, `entry`, and `model`.
