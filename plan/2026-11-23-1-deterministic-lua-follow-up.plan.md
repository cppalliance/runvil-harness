---
name: Deterministic Lua, the follow-up
overview: "A table that the Engine converts to data has no gap in its list, is not weak, nests at most 127 deep, and holds no more text than the VM's memory limit, with every string key a name; `tostring`, `string.format`, `table.concat`, and `table.sort` are one frame with no position to the author's code, as the stock functions are; an argument error names a function that the Engine wrote in place of a stock one as the author's call is written; `tasks.fanout` lists the keyed members of a collection in the order of `pairs`; every Engine function that reads the entries of a table refuses a weak one; a failure text loses the position of an Engine chunk; and the whole of `var` nests at most 127 deep, however many writes made it. A read of one field that the Engine makes of the author's table refuses a weak table that an `__index` leads to, a record holds no more text than one conversion spends, and the Engine tells its own `var` and a library that still loads by identity, which the review of the pull request asked for. The check of a read by key goes on through the guard of the globals, `tools.offer` reads an array that is a view as the table behind it, and `next` refuses a NaN as the key to go on from, which a review of the whole change found. Closes issues #63, #66, and #69, which the plan `2026-11-19-1-deterministic-lua.plan.md` left open."
todos:
  - id: plan-copy
    content: "runvil-harness: this plan goes to `plan/2026-11-23-1-deterministic-lua-follow-up.plan.md` in the first commit of the change, before any other change"
    status: completed
  - id: replacement-frame
    content: "runvil-lua: `tostring`, `string.format`, `table.concat`, and `table.sort` call a metamethod or a comparison function from their own body, with no protected call around it and no debug info, and take the list that the stock function takes"
    status: completed
  - id: failure-label
    content: "runvil-lua: the rule on an address reads what follows the `runtime error: ` that `mlua` wrote, and takes the same words anywhere else as text"
    status: completed
  - id: weak-readers
    content: "runvil-lua: `json.encode`, `tools.offer`, `tools.adhoc`, `models.use`, and the conversion of a table to data refuse a weak table"
    status: completed
  - id: weak-metatable
    content: "runvil-lua: every read through a view refuses a weak table and a table under a weak metatable before it reads an entry or asks the metatable for a field"
    status: completed
  - id: mode-budget
    content: "runvil-lua: the bytes of a `__mode` that the test of a weak table reads count against the budget of the conversion, and against the VM's memory limit for one call of `pairs`, `next`, `tasks.fanout`, or `tools.offer`"
    status: completed
  - id: fanout-order
    content: "runvil-lua: `tasks.fanout` lists the keyed members of a collection in the order `pairs` visits their keys"
    status: completed
  - id: offer
    content: "runvil-lua: `tools.offer` measures an array with no `__len` by the entries the table itself holds from 1 to the first it lacks, and refuses the key outside the array that comes first"
    status: completed
  - id: adhoc-keys
    content: "runvil-lua: of several unknown keys of the attributes of `tools.adhoc`, the refusal names the one that comes first in the shared order of keys"
    status: completed
  - id: data
    content: "runvil-lua: `data_of` in the new `data.rs` makes every conversion of a Lua value to data, refuses a list with a gap, a weak table, and a value nested more than 127 deep, and names the fault of the entry whose key comes first"
    status: completed
  - id: record-limits
    content: "runvil-lua: the parse of a record refuses one whose JSON form nests more than 127 deep or holds more values than one conversion may spend"
    status: completed
  - id: data-text
    content: "runvil-lua: the conversion of a value to data counts the bytes of every string that it visits, keys included, and a path of `var` quotes at most 64 bytes of a key"
    status: completed
  - id: quoting
    content: "runvil-lua: a path and a refusal of `tools.adhoc` quote at most 64 bytes of a key, a name, or a type"
    status: completed
  - id: raised-fields
    content: "runvil-lua: the read of a raised error table asks for the fields of its code by name, so it passes over an entry that is no field, where it failed at the first one Lua's own walk met, and copies no other entry"
    status: completed
  - id: plain-json
    content: "runvil-lua: `plain_json.rs` reads a Lua value and JSON text as data with every key a name, where `serde_json` reads the key `$serde_json::private::RawValue` as JSON text in a build with its `raw_value` feature on"
    status: completed
  - id: engine-position
    content: "runvil-lua: a failure text loses the position of a chunk of the Engine, or `?:?:`, in front of it, where the text leaves the crate and where the Engine's `pcall` hands it to the author's code"
    status: completed
  - id: concat-abort
    content: "runvil-lua: `table.concat` reads each element between the bounds in its own loop, hands the stock function a list of its own in one call, and raises a failure of a stock call that is not the stock function's own as it is"
    status: completed
  - id: var-depth
    content: "runvil-lua: a write to `var` counts the levels of the table it writes to, so the whole of `var` nests at most 127 deep, a guarded table keeps one step of its path, and a write builds a path only to refuse"
    status: completed
  - id: var-key
    content: "runvil-lua: a write to `var` refuses a string key that is not UTF-8"
    status: completed
  - id: string-metatable
    content: "runvil-lua: `install` takes the metatable of strings from the VM once, keeps it with the names of the events that the captures read, and hands it to the chunk of the replacements, so no call reads it through a push that has no protected call around it"
    status: completed
  - id: chunk-names
    content: "runvil-lua: the chunk of the `__concat` of an error value has the name of an Engine chunk and is built when the VM is made, and a test holds each of the ten chunk names of the Engine to a name whose positions the position rule reads and to 59 bytes"
    status: completed
  - id: weak-tasks
    content: "runvil-lua: the `tasks` functions refuse a weak set of tasks, a weak Task handle, and weak options before each read of the table, and call no global that a block can replace"
    status: completed
  - id: weak-field-reads
    content: "runvil-lua: a read of one field of the author's table, by a `tasks` function, `tools.offer`, the lazy `prose`, and `models.loop`, refuses a weak table that the `__index` of the table leads to, as far as Lua follows the read, and one call counts the tables that its reads follow against the budget of the call"
    status: completed
  - id: record-bytes
    content: "runvil-lua: the parse of a record refuses one whose JSON form holds more bytes of text than one conversion may spend"
    status: completed
  - id: identity
    content: "runvil-lua: the read that tells whether a block reassigned `var` compares the global by identity, and `require` marks a load under way with a function, so neither runs an `__eq`"
    status: completed
  - id: engine-reads
    content: "runvil-lua: the read that tells whether a block reassigned `var` is a raw read of the globals, and the chunk of `require` takes no function of a library, since a Pack prelude can set a field of each library table that it shares with the VM"
    status: completed
  - id: pcall-arguments
    content: "runvil-lua: the Engine's `pcall` and `xpcall` refuse their own arguments in stock Lua's words, on the line of the call"
    status: completed
  - id: argument-names
    content: "runvil-lua: an argument error of `tostring`, `string.format`, `table.concat`, `table.sort`, `math.randomseed`, `pcall`, `xpcall`, `setmetatable`, and `getmetatable` names the function as the author's call is written, by one capture that reads the call from Lua's stack"
    status: completed
  - id: guard-debug-info
    content: "runvil-lua: the chunk of the guard of the globals has no debug info, so a failure that Lua raises in it names no variable of the chunk"
    status: completed
  - id: capture-calls
    content: "runvil-lua: a capture of the replacements reads a metamethod by a name made once, so it makes no protected call and no Lua string for a table, and a metamethod that calls the replacement again fails with Lua's own `C stack overflow`"
    status: completed
  - id: meta-names
    content: "runvil-lua: a read through views asks a metatable for `__mode`, `__metatable`, and `__index` by a name that its walk, or the installed function it serves, makes once, so the test of a weak table adds no protected call to the read of a table"
    status: completed
  - id: caller-names
    content: "runvil-lua: an argument error names a replacement that another replacement runs as a metamethod by the library, as under the C function, and one that the guard of the globals runs for a handler that is a table by the event"
    status: completed
  - id: failure-text
    content: "runvil-lua: a failure whose message or traceback holds bytes that are not UTF-8 fails the block with its own text, and the quote of a long key or name ends within three bytes of its 64th, with the length of the author's bytes"
    status: completed
  - id: build-under-limit
    content: "runvil-lua: a new VM grows the stack that `mlua` keeps the Lua values of Rust in before the run's memory limit is set, and `install` makes the one function that names the type of a refused argument, so the build of a VM that does not fit its limit fails with `not enough memory` while what it holds fits the 68 slots of that stack, as 36 tables inside `args` and `var` with no Pack prelude do, where the 34 slots of `22a0992f` take 10"
    status: completed
  - id: guard-read
    content: "runvil-lua: the check of a read by key goes on through the guard of the globals into the `__index` that the author gave them, and the scan that tells whether the author's metatable has weak values counts against the budget of the call"
    status: completed
  - id: offer-view
    content: "runvil-lua: `tools.offer` reads an array that is a view as the table behind it, and asks neither the `__len` nor the `__index` of the view"
    status: completed
  - id: next-nan
    content: "runvil-lua: `next` refuses a NaN as the key to go on from"
    status: completed
  - id: list-captures
    content: "runvil-lua: `table.concat` and `table.sort` ask the Engine about their list once, and `table.sort` does not look at the list a second time before its writes"
    status: completed
  - id: weak-values
    content: "runvil-lua: a metatable counts as weak for a read of its fields where its own metatable gives it weak values, a `v` in the `__mode`, since the collector takes no entry with a string key out of a table whose keys alone are weak"
    status: completed
  - id: asked-as-lua-asks
    content: "runvil-lua: the check of a read by key asks the metatable of a table on the way only where Lua asks it, so a table that holds the field is read whatever its metatable, and the last value that Lua reads is asked for no `__index`"
    status: completed
  - id: no-read-through-views
    content: "runvil-lua: the check of a read by key asks the table given what a table handed to the Engine is asked and reads through no view, so a view past it and the table behind that view are tables on the way of the read"
    status: completed
  - id: null-address
    content: "runvil-lua: the texts `userdata: (nil)` and `userdata: 0` are a raised value where the machine is not Windows, so a raised `json.null` fails with the same text on macOS and on Linux with glibc or with musl"
    status: completed
  - id: repeated-looks
    content: "runvil-lua: the way of a read by key ends where it comes to a table or a string a second time, and `tools.offer` looks once for an entry that its array lacks"
    status: completed
  - id: raised-nil
    content: "runvil-lua: the Engine tells a failure of a block by the traceback that the guard recorded for it, so a nil that a block raises fails on the line of its raise"
    status: completed
  - id: failed-read
    content: "runvil-lua: the conversion of a table to data returns a read that fails as it is, and makes its second walk only of a value that the first refused"
    status: completed
  - id: stock-names
    content: "runvil-lua: the search that names a function which no Lua code calls by name reads copies of the globals and of the libraries made when the VM is hardened, with each global function of the Engine written in where it is installed, so an argument error and a traceback name a stock function by its stock name, and a global function of the Engine by its global, in every run"
    status: completed
  - id: cancel-at-a-metatable
    content: "runvil-lua: an Engine function reads the cancel flag before each read of a `__mode`, a `__metatable`, or an `__index` of a metatable, so a cancel ends a call that reads many tables at the next table with a metatable"
    status: completed
  - id: weak-test-polls
    content: "runvil-lua: the test of a weak table that `json.encode` and `models.use` make of their options, `require` of the `tasks` table, and a prelude install of its environment reads the cancel flag before its read of the `__mode`"
    status: completed
  - id: pairs-words
    content: "runvil-lua: `pairs` refuses a weak table under a metatable with weak values in the words that `next` and every other reader have for it"
    status: completed
  - id: key-refusal
    content: "runvil-lua: the walk that names the fault of a conversion takes what `from_value` says of a refused key from the Lua binding's reader of a key, and makes no table to ask for it"
    status: completed
  - id: require-tasks
    content: "runvil-lua: `require` refuses a weak `tasks` table before it copies the fields of that table for a library"
    status: completed
  - id: sort-orders
    content: "runvil-lua: `table.sort` merges two runs in a loop of its own for each of its three orders, so a sort by a comparison function takes the time that it takes on `master`"
    status: completed
  - id: copies-after-the-walk
    content: "runvil-lua: the conversion of a table to data makes no copy of a view before it has passed or refused the whole value, so a copy that the memory limit ends hides no refusal of the walk"
    status: completed
  - id: cancel-tests
    content: "runvil-lua: tests set the cancel flag under `tools.offer`, `tasks.fanout`, `require`, a prelude install, `next`, a `pairs` that asks for a `__pairs`, `models.use`, `tools.adhoc`, `markdown.render`, a conversion to data, the options of `tasks.spawn`, `models.loop`, a render of prose, and the copy of the list of a `table.sort`"
    status: completed
  - id: offer-len-function
    content: "runvil-lua: `tools.offer` refuses a `__len` that is no function, since Lua would look for the `__call` of such a value in a metatable that no check asks about"
    status: completed
  - id: sort-copy
    content: "runvil-lua: `table.sort` reads and writes its list one item at a time in its own body, so a cancel ends the copy of a list at the next run of the hook, as on `master`"
    status: completed
  - id: format-walk
    content: "runvil-lua: `string.format` walks a format once, and refuses a `%p` before a `__tostring` runs, by one look through the conversions that follow the first `%s` of fewer than 23 bytes whose argument has a `__tostring`, which for a string is that of the metatable of strings, and makes the text of a `__name` with a zero byte in it when the stock function reaches the conversion"
    status: completed
  - id: pages
    content: "decisions: `prompt-language.md`, `models-and-conversations.md`, `tasks-and-fanout.md`, `tools-and-packs.md`, and `engine.md` state the new rules and their reasons"
    status: completed
  - id: guide
    content: "runvil-docs: chapters 3, 4, 5, 6, 7, 8, 10, 11, 12, 14, 15, 16, and 17 of the language part state the same rules"
    status: completed
  - id: verify
    content: "runvil-harness: run the checks in AGENTS.md on the final tree, all but `cargo dylint`, which the machine of the run does not have"
    status: completed
isProject: false
---

# A table as data, the replacements as one frame, and one order of keys in a section's Lua

Basis: `runvil-harness` `22a0992f`, which is `master` one commit after the thirteen commits of the first plan, `22693b33` to `9ba47f6e`; that commit changes the lock file alone.
The first plan is `plan/2026-11-19-1-deterministic-lua.plan.md`, and this plan states only what changes after those commits.
`bdcadfbb` below is the commit that [pull request #56](https://github.com/cppalliance/runvil-harness/pull/56) put those thirteen commits on; `master` was 46 commits past it when they landed.
A part of the change was built on the head of that pull request, and was moved to `22a0992f` with no conflict and no line of it altered.
Every number below was measured on one of those two trees, on macOS on Apple silicon, in a debug build where no build is named.
The Lua in the build is 5.5.0, which the lock file pins through `lua-src` 550.1.1.
The commits of the change were made on `5d9c7bf8`, which is `master` eleven commits after `22a0992f`, and [pull request #78](https://github.com/cppalliance/runvil-harness/pull/78) had them at `4fdbe940`.
None of the eleven changes a file of `runvil-lua`, and the two decision pages that they and this change both edit merged with no conflict.
The commits now go on `92abc305`, which is `master` twelve commits after `5d9c7bf8`.
None of the twelve changes a file of `runvil-lua`, and no line of a commit of the code was altered in the move.
Three decision pages that the twelve and this change both edit conflicted, in the commit of the pages, and the words of this change on those pages that give a count of things in the code were written again without one, by a rule that the twelve bring.
The review of that pull request found three faults in `4fdbe940`, and the three commits that end them were made on `92abc305`.
The commits now go on `cc55a351`, which is `master` five commits after `92abc305`.
Two of the five change `runvil-lua`, and three commits of the code were altered in the move for them: the levels of a write to `var`, a weak table in every reader, and the unknown keys of `tools.adhoc`.
`c235fcd6` holds `var` to 127 levels: it gives each table of `var` its level, and a write counts the levels of the converted value a second time and adds them to that level.
The commit on the levels of a write takes that second count out, since the conversion counts from the level of the table written to, and the two tests of `c235fcd6` pass on it.
`cc55a351` reads the attributes and the parameters of `tools.adhoc` through a view, such as a table read from `var` or `args`.
The commit on a weak table in every reader makes that read with the refusal of a weak table on its way, and the commit on the unknown keys walks the table that the view stands for.
The commits now go on `50fd7841`, which is `master` 28 commits after `cc55a351`.
Seven of the 28 change `runvil-lua`, each in doc comments alone, and one commit of the code was altered in the move for them: the order of the keyed members, whose words in the module doc of `order.rs` were written again on the new ones.
None of the 28 changes a decision page or a plan.
The commits now go on `af336702`, which is `master` five commits after `50fd7841`.
One of the five changes `runvil-lua`, in two comments alone, and no line of a commit of the code was altered in the move.
Four of the five change three decision pages, of which this change edits one, and that page merged with no conflict.
A review of the whole change, the diff against `master`, found the faults of the last list under "The problem".
Each fix is in the commit of the code that it corrects, and two are commits of their own: an array of `tools.offer` that is a view, and the key that `next` goes on from.
A second review of the whole change read the change on `50fd7841` and found more, and so did a third, a fourth, a fifth, a sixth, a seventh, an eighth, a ninth, a tenth, an eleventh, a twelfth, a thirteenth, a fourteenth, a fifteenth, a sixteenth, a seventeenth, an eighteenth, a nineteenth, a twentieth, a twenty-fourth, a twenty-fifth, a twenty-sixth, a twenty-seventh, and a twenty-eighth, whose findings end that list; the three between the twentieth and the twenty-fourth read a setting of the collector that is not in this change.
Each of those fixes is in the commit of the code that it corrects, but for one of the fifth review, two of the sixth, and one of the ninth, which are commits of their own: the address of a raised `json.null`, the way of a read by key that goes round, the names of the stock functions, and the read of the cancel flag at a metatable.
The sixth review's commit on the way of a read by key also held a set of the tables that a call found with no `__mode`.
The seventh, the eighth, and the ninth review each found faults in that set, and it is out of the change, as "Decisions" tells.

## The problem

Three issues stayed open when the commits of the first plan went to `master`:

- **A table with a gap converts to two values.** `mlua`'s conversion of a table to data takes the length of a table as the count of its items.
  `{ [1] = 1, [2] = 2, [3] = 3, [5] = 5 }` became `[1,2,3,null,5]` in 12 of 24 fresh VMs and `[1,2,3]` in the other 12.
  The arguments of `tools.call`, the `item` of a spawn, a field of a message, and a global in prose all go through it.
  [Issue #63](https://github.com/cppalliance/runvil-harness/issues/63) reports it.
- **The author's code under a replacement counts levels that the stock function does not have.** `error(text, level)` puts the position of the function at `level` in front of the text, and a C function has no position.
  So `error('boom', level)` in a metamethod or a comparison function, for the levels 1 to 4, gives under a stock function the line of that code, `boom`, the line of the author's call, and `boom`.
  The replacements of `22a0992f` are Lua functions with debug info, and each calls the author's code through functions of its own.
  There the comparison function of a sort gave `crates/runvil-internal/lua/src/__impl_stdlib.lua:315: boom` at level 2 and `crates/runvil-internal/lua/src/__impl_stdlib.lua:376: boom` at level 3, as [issue #66](https://github.com/cppalliance/runvil-harness/issues/66) reports.
  A `__len` and an `__index` under `table.concat`, and a `__len`, an `__index`, and a `__newindex` under `table.sort`, gave the line of the author's call at level 2, `boom` at level 3, and the line of the call at level 4.
  A `__lt` gave the line of the call at the levels 2 and 3.
  A `__tostring` under `tostring`, under `%s`, and as an element of `table.concat` gave what the stock function gives at all four levels: it ran under a `pcall` of the replacement, which the first of the decisions below takes out.
- **One table walks in two orders.** With the walk by key, `pairs` and `next` visit every whole-number key from 1 up first, and `tasks.fanout` still sorted an index past the end of its list among the other numbers, after the booleans.
  `{ [1] = 'a', [2] = 'b', [3] = 'c', [5] = 'e', [false] = 'f' }` gave `pairs` the keys `1, 2, 3, 5, false`, and the fanout the members `a`, `b`, `c`, the pair of `false`, and the pair of `5`, as [issue #69](https://github.com/cppalliance/runvil-harness/issues/69) reports.

The work on those found more, in the code of `22a0992f` or in a first form of a fix:

- **The conversion names a different fault in each run.** It reads a table that has no list in Lua's own order and stops at the first entry it cannot convert.
  `{ a = function() end, b = coroutine.create(...) }` was refused for the function in 12 of 24 VMs and for the thread in the other 12.
  Its text for one bad key also depends on whether that key came first: a table of six keys gave `expected a string` in 14 VMs and `expected a string key` in 10.
- **The conversion words a key table by what it holds.** `mlua` says `invalid type: map` of a key that is a table without a list, and `invalid type: sequence` of one with a list.
  Two such keys have no order that every run agrees on: a table with 16 keys of each kind gave the `map` text in 32 of 256 runs with the same inputs and the `sequence` text in 224, on `bdcadfbb` too.
- **A deeply nested value ends the process.** `mlua`'s conversion follows a value to any depth.
  A table nested 1000 deep overflowed the stack of a test thread in a debug build, which aborts the process.
  The code of `bdcadfbb` hands the same value to the same conversion and was not run.
- **The walk that names a fault wrote the path of every fault it found.** `FirstRefusal` keeps one refusal of a table and drops the rest, and each refusal was built with its whole path, a copy of the path so far for each step.
  1,000,000 references to one table with a key table, under 125 tables that each hold the next under a key of 64 bytes, took 29.1 s in a release build, and 0.73 s without the 125 tables.
  A review measured 27.4 s for the same value against 0.19 s on its base, in one Rust call that no cancel interrupts, with 2,000,126 values visited of the 8,388,608 that the default budget has.
- **A value that converts copies text without a count.** Only the walk that names a fault counted the bytes of strings, so a table of 64 tables with one key of 1 MiB each became 64 MiB of data outside the VM's memory limit.
- **One key of a table is JSON text.** `serde_json::Value` reads a map whose first key is `$serde_json::private::RawValue` as the JSON text under that key, in a build that has `serde_json`'s `raw_value` feature on.
  A test build of the workspace has it on: `axum`, a dev-dependency of `harness-gateway-client` and of `plugin-mcp`, asks for the feature, and `cargo tree` shows no crate of the workspace that asks for it outside its tests.
  A Host that depends on `axum` with its default features has it on in every build, by `axum`'s manifest and Cargo's union of features; no Host was built to show it.
  A table with that key alone converted to the data of the text.
  Lua's own walk says which key of a table is first: a table with that key and one more converted to an object in 20 of 32 VMs and failed with `invalid length 2, expected fewer elements in the table` in 12.
  The text is parsed with a nesting limit of its own, so a table inside the limit of 127 converted to data 220 deep.
  `json.decode` and the parse of a tool's structured output read the key the same way.
  A text of 836 bytes with the key twice inside itself decoded 378 deep, and one of 1454 bytes with the key four times overflowed the stack of a test thread in a debug build, which aborts the process.
  The code of `22a0992f` for `json.decode` reads JSON text into `serde_json::Value` too, and was not run.
- **A raised error table fails in two texts.** The read of the fields of a raised error table failed at the first entry with a key that is no string, in `mlua`'s words for that entry, so two such entries gave two texts.
- **A failure with text that is not UTF-8 fails in `mlua`'s words.** The read of a failure took the `message` and the `kind` of a raised error table, and the traceback of any failure, as UTF-8, and failed the block with `mlua`'s text where one was not.
  `tasks.spawn('S', { ['\xff'] = 1 })` failed with `error converting Lua string to &str (invalid utf-8 sequence of 1 bytes from index 26)`, since the Engine's refusal quotes the key, and so did any failure under a function that a table holds under such a key, since the traceback names the field; both are so on `22a0992f`, and a review found the first.
- **A raised error table is copied whole.** The same read copied every string entry of the table to the Rust heap, outside the VM's memory limit, and then kept the few that are facts of the table's code.
  A review measured 1215 MiB in the process for a table inside a limit of 64 MiB, and the measure was not repeated.
- **A table under a weak metatable is a view in one run and a table in the next.** The read through views asks a metatable for `__index` and `__metatable`, which are entries of that metatable, and the collector takes them out of a weak one.
  An empty table under such a metatable converted to the data of its `__index` table while the field was there, and to an empty object after.
  `tools.offer` asks the metatable of its array for a `__len` the same way.
- **`json.encode` names an option of a weak table.** Of several unknown options it names the first, and it read the keys of a weak options table as the collector left them.
- **A metamethod makes the array of an offer weak.** `tools.offer` tested its array for a weak table once, then called the `__len` and the `__index` of the array, and then walked the array.
  A `__len` that sets `__mode` and fills the table made the walk one of a weak table.
- **The test of a weak table scans a `__mode` of any length, once for each table.** Lua reads a `__mode` up to its first zero byte, so the test does, and a `__mode` with no `k`, `v`, or zero byte in it is read whole.
  One table with a `__mode` of 1 MiB, in a list 128 times under a 4 MiB limit, made `json.encode` scan 128 MiB and count 129 values and no text: a review measured 1.43 s in a debug build, against 5.6 ms on its base.
  The review built 65,536 references under that limit, which is 64 GiB to scan in one Rust call that no cancel interrupts, and did not run the scan.
  A chain of views that share the `__mode` did the same to one call of `pairs`, `next`, or `tasks.fanout`, and the test after each entry did it to `tools.offer`.
- **A builder takes a record that no `append` takes again.** A builder converts each field by itself, each within the budget of one conversion, and a view of the record spends that budget once for the whole record.
  With a memory limit of 512 KiB, a content of 65,533 values and a `meta` of two made a record of 65,537, one more than the budget.
- **A stack overflow names a line of the Engine.** Lua raises a stack overflow in the function that makes the call there is no room for, and puts that function's position on it.
  One recursion with 48 sizes of frame failed with `?:?: stack overflow` in 24, with a line of `__impl_coro.lua` in 2, with a line of `__impl_stdlib_stock.lua` in 1, and with no position of the Engine in 21.
- **`table.concat` takes an abort for a refusal.** It joined a plain list through the stock function under `pcall` and started again on any failure, so an abort that a hook raised inside that call was caught and the join ran again.
- **A path of `var` holds every key whole.** The guard of a table in `var` keeps the path of the table as text, with each key in full, so a refusal printed a key of any length and each table under a long key held a copy of it.
- **`var` nests to any depth by one write for each level.** A write to `var` counts the levels of the value written from that value, and not from the table it writes to.
  A loop of `t.n = {}`, `t = t.n` from `var` made a value 200 deep, and one 2,000 deep overflowed the stack and aborted the test process in a debug build, on `22a0992f` too.
  One write of a value 127 deep makes a `var` of 128 levels, its own object counted, and the JSON text of that `var` failed to read back with `recursion limit exceeded`.
  `master` refuses both writes since `c235fcd6`, by a second count of the levels of the converted value, and its refusal names the key written and not the table that is too deep.
  A called chain and a task get `var` whole, and the event `TaskStarted` reports it to the caller of the Engine.
- **Every table of `var` holds its whole path.** The path of a table is text on the Rust heap, outside the VM's memory limit, and each table under it holds a longer one.
  The read-only view of `var` that a Pack prelude gets held a path for each table read through it, and a refusal text with that path in it; that was read and not run.
- **A key of `var` that is not UTF-8 passes the write.** `var['\xff'] = 1` was taken, and the read-back of `var` at the end of the section failed with `invalid type: byte array, expected a string key`, on `22a0992f` too.
  The same key inside a value written whole was refused at the write.
- **A memory error under a replacement ends the process.** A first form of the replacements asked `mlua` for the metatable of strings at each call, and `Lua::type_metatable` pushes an empty string with no protected call around the push.
  Inside a callback a memory error of that push leaves through the Rust frames of the callback.
  A block that filled its heap in a loop of `tostring(label)` aborted the test process with `Assertion failed` in `lapi.c` at some sizes of a filler, where `22a0992f` returns `not enough memory` to the `pcall` of the block; a review found it.
- **A VM that does not fit its memory limit can fail to build with a panic.** `mlua` keeps each Lua value that Rust holds in a slot of a stack of its own, and panics when that stack must grow and the memory limit refuses the growth, which is [#64](https://github.com/cppalliance/runvil-harness/issues/64).
  On `22a0992f` the stack has 34 slots when the VM is built, the build holds 24 values at once, and each table inside `args` and `var` holds one more for the life of the VM, as does each table that a Pack prelude makes a global.
  So from 11 tables inside `args` and `var`, or from 19 with those of one prelude, the stack grows under the run's limit: with 11 tables inside `args`, about 640 of the limits from 8,192 bytes below the heap after the Engine values are injected to the heap of the built VM end the build with the panic, and with 10 none does.
  A first form of this change held 8 values more at once, so the build panicked from 3 tables.
  It also made the names of the events and took the metatable of strings a second time, for the handler check of `xpcall`, after the run's limit was set.
  With no table inside `args`, the stack then grew under the limit and the build panicked at some limits, and at others the push of `Lua::type_metatable` had no memory and the process ended with `SIGABRT`: a review's pass over the limits by one byte met the panic in 127 stretches of limits and the abort at 24 limits, and neither on `22a0992f`.
- **A metamethod that calls the replacement again fails as an Engine function does.** Lua takes 200 nested C calls and counts a protected call among them, and `mlua` makes a Lua string from Rust text under a protected call when the VM has a memory limit.
  A capture of the replacements read each metamethod by Rust text, so in a nest of `__len` or `__lt` metamethods that each call the replacement again, that read was the call that met the limit.
  The failure was then a Rust callback's: a `pcall` around the nest caught an error value that reads `prompt:1: C stack overflow. The Lua code failed at runtime. Fix the code at this location.`, where `22a0992f` and stock Lua give the string `C stack overflow`; a review found it.
- **A replacement that another replacement runs as a metamethod is named by the event.** With `string.format` as the `__index` of the list of `table.concat`, the argument error read `bad argument #1 to 'index'`, where stock Lua, whose `table.concat` is a C function, reads `'string.format'`, and `22a0992f` read `'format'`; a review found it.
- **The `__concat` of an error value is a chunk with no name.** `mlua` names such a chunk by the Rust line that loads it, so its position has that line and the line of the chunk after the name, which the rule on the position of an Engine chunk does not read.
  `refused .. value`, with a `__tostring` of `value` that calls `error('boom', 3)`, read `crates/runvil-internal/lua/src/error_value.rs:594:1: boom` on `22a0992f`, and a stack overflow that Lua raised in that chunk had the position in the prose of the failure at 5 of 48 sizes of frame.
- **The `__concat` of an error value calls a `tostring` that a block replaced.** The chunk of the `__concat` was loaded at the first failure of the VM, on `22a0992f` too, by its code, and took the `tostring` global of that moment.
  A block that put its own function there first, then caught a refusal of `tools.offer` and joined it with `'!'`, got `replacedreplaced`; a review found it.
  The same block with the two statements the other way round got the message of the refusal with `!` after it.
- **A chunk name of 60 bytes is cut.** Lua writes a chunk name of more than 59 bytes as `...` and its end, which the rule does not read either.
  The longest name of an Engine chunk is 54 bytes, and nothing held a new one to the limit.
- **A wait reads a weak set.** `tasks.join` and `tasks.join_any` read their set with `ipairs` and write to the heap between two reads, so the collector can take a handle that only a weak set holds.
  `tasks.join(setmetatable({ 5 }, { __mode = 'v' }))` failed for the type of the member, so the set was read.
  A weak table of options with a `__pairs` of its own passes the key check, which walks with `pairs`, and a weak Task handle is read by key; both were read in the code and not run.
- **A `tasks` function calls a global that a block can replace.** The chunk of the `tasks` functions read `ipairs`, `select`, `tostring`, and `type` from the globals at each call, so a replacement of one runs the author's code between the check of a table and the read of it.
  A review replaced `ipairs` with a function that gives the set a `__mode` and makes garbage, and `tasks.join` read the set as the collector left it: it failed with `tasks.join requires at least one task`.
  The functions of `__impl_coro.lua` read `select`, `tostring`, and `type` the same way, among them the helpers that a `tasks` function calls to name a type and to raise a failure, and `tasks.fanout` in `__impl_fanout.lua` read `error` and `ipairs`, on `22a0992f` too, by the listing of `luac`.
  Each of the two chunks already took other globals as locals, with a comment that says a block's replacement must not move it.
- **`require` lists a cycle through a `table.concat` that a Pack prelude replaced.** The chunk of `require` loads after the Pack preludes, and a prelude shares the `table` library with the section, among seven library tables, so it can set a field of it.
  A review ran a prelude that sets `table.concat`, and a cycle of two libraries read `require cycle: HIJACKED</a -> /b -> /a>`; the chunk of `22a0992f` takes `table.concat` at the same moment, by its code.
- **The read-back of `var` asks an `__index` of the author's for the `var` global.** The read that tells whether a block reassigned `var` went through the metatable of the globals, on `22a0992f` too, by its code.
  With `var` set to nil, an `__index` that a block gave the globals ran inside `call`, `tasks.spawn`, `tasks.fanout`, and the read-back at the end of a section, and what it returned was taken for the global.
- **The Engine's `xpcall` names an internal variable in its argument error.** `xpcall(f, 5)` raised `crates/runvil-internal/lua/src/__impl_coro.lua:106: bad argument #2 to 'raw_xpcall' (function expected, got number)` on `22a0992f`, and the rule on the position of an Engine chunk leaves the name.
  `xpcall(f)` said `got nil`, where stock Lua says `got no value`, and `pcall()` returned `false` and `attempt to call a nil value`, where stock Lua raises `bad argument #1 to 'pcall' (value expected)`; a review found the first, and a probe the other two.
  With that position taken off by the rule, the text that a `pcall` around the `xpcall` catches has none, where stock Lua puts the line of the call in front.
- **An argument error names a replacement by one name.** Stock Lua names the function of an argument error as the call is written (`luaL_argerror` in `lauxlib.c`): by the variable or the field of the call, and by the name in the library where no Lua code makes the call.
  A replacement is a Lua function, and it raised the text itself, or took it from the stock function, under one name.
  `pcall(table.sort, 5)` read `bad argument #1 to 'sort'`, where stock Lua reads `'table.sort'`, and a call through a local `order` read `'sort'`, where stock Lua reads `'order'`, on `22a0992f` too, by its code; a review found it.
  A call written `('%d'):format('x')` named argument 2, where stock Lua leaves the string out of the count and names argument 1, as the first plan states.
- **A failure in the guard of the globals names a variable of the guard.** The guard reads the `__index` and the `__newindex` that the author gave the globals, and Lua refuses one that it cannot index in the guard's own function.
  `setmetatable(_G, { __index = 5 }) return undefined_name` failed with `crates/runvil-internal/lua/src/__impl_globals.lua:55: attempt to index a number value (local 'handler')` on `22a0992f`, by a review's run.
  The rule on the position of an Engine chunk takes the position off and leaves `(local 'handler')`, where stock Lua says `attempt to index a number value` and no more; a review found it.
- **A write to `var` pays for the path of its target.** On `22a0992f` each table of `var` holds its path as text, and a write builds the path of its target from it, for the conversion.
  A block that wrote 1,000,000 integers to a list took 0.50 s to 0.52 s at the top of `var`, and 1.14 s to 1.17 s under 120 tables with keys of 64 bytes, over three runs in a release build.
  A first form of the fix here kept one step for each table and walked the places above it at each write, and a review measured 0.56 s and 2.03 s for the same writes.

The review of pull request #78 found three more in `4fdbe940`, and each was run on that code before its fix:

- **A `tasks` function takes an option from a weak table.** The check of the options asks about the table given and the views it is read through, and Lua's read of a field goes on from there: a table that lacks the field hands the read to the `__index` of its metatable, and that table to the `__index` of its own.
  `tasks.spawn('a', setmetatable({}, { __index = setmetatable({ item = {} }, { __mode = 'v' }) }))` went on to its yield, with an `item` that the collector takes once nothing else holds it.
  A Task handle and a set of tasks are read the same way.
  So are four more reads of one field that the Engine makes of a table of the author's: an entry that the array of `tools.offer` lacks and its `__len` counts, the global of `{{ name }}` in prose through the `__index` that the author gave the globals, and the `compactors.fail` and the `sys.taskid` that `models.loop` reads.
  A search of the crate for a read of a table that is not a raw one found the four, and each was run: the offer was recorded, the prose had the global, and the loop started.
- **A builder takes a record with more text than one conversion spends.** The parse of a record counted the values of the record against the budget of one conversion, and not its bytes of text.
  With a memory limit of 1 MiB, a content of 524,262 bytes and a tool call whose arguments hold the same string made a record of 1,048,577 bytes, one more than the budget, and the builder took it.
  The review ran it with a limit of 256 KiB, where `messages:append(messages[1])` then refused the record.
- **The read-back of `var` runs an `__eq` of the author's.** The read of the global is a raw one, and the comparison after it was `Table::equals` of `mlua`, which calls `__eq`.
  `var = setmetatable({}, { __eq = function() return true end })` passed for the Engine's table, and the snapshot was of the `var` that the block had replaced.
  `require` compared a saved value with its mark of a load under way by `==`, and the mark was a table.
  A library that returned a table with such an `__eq` raised `require cycle: /a` at its second `require`; a search for a comparison of that kind found it, and no other.

A review of the whole change, the diff against `master`, found more, and each was run on the change before its fix:

- **`tools.offer` counts an array that is a view by `#t`.** A table global of a Pack prelude is behind a view of the Engine's, whose `__len` gives `#t` of the table, and `tools.offer` took an array with a `__len` for as many entries as that gives.
  A prelude's `{ [1] = 'web', [2] = 'web', [3] = 'web', [5] = 'web' }` was recorded in 32 of 64 VMs and refused for the nil at index 4 in the other 32, where the same table with no view is refused for the key 5 in all 64; `a590ed58` recorded it in 36 and refused it in 28.
  A prelude's weak table that holds one table was refused with the collector stopped, and after a collection the call offered nothing.
- **The check of a read by key ends at the guard of the globals.** The check ended at a function, and the `__index` of the globals is a function of the Engine's, the guard, which reads a global that the globals lack from the `__index` that the author gave them, as Lua reads a field.
  So a read that came to the globals went on into the author's tables with no check.
  After `setmetatable(_G, { __index = setmetatable({ item = { 'payload' } }, { __mode = 'v' }) })`, `tasks.spawn('Worker', setmetatable({}, { __index = _G }))` yielded a spawn with the `item` while the collector was stopped, and with none after a collection.
  A handle, a set, the options of a wait, and the array of an offer whose `__index` is the globals were read the same way.
- **One `prose` scans a `__mode` once for each placeholder, with no count.** The check of a placeholder's global asked whether the metatable that the author gave the globals is a weak table, by a scan of a `__mode` that counted nothing.
  With a `__mode` of 32 MiB that makes no table weak, a render that reads 1,000 globals took 25.5 s of processor time in a release build, 62 s by the clock, in one Rust call that no cancel interrupts, and no read was refused.
- **`next` goes on from a NaN.** No table holds a NaN key, and the order of keys gave a NaN the place of its sign.
  `next({ a = 1, [1.5] = 2, [true] = 3, [-1] = 4, [0] = 5 }, 0/0)` returned `a`, and with `-(0/0)` it returned `1.5`, on `a590ed58` too.
  The sign of the NaN that a division gives is the processor's; the run was on Apple silicon alone.
- **A join or a sort of a short list asks the Engine more often than `master` does.** `table.concat` made three calls of a Rust capture before it read an item of a list that has a metatable, and `table.sort` four for any list, where the functions of `a590ed58` make none.
  A table read from `var`, from `args`, or from `json.decode` has a metatable.
  A review measured, in a release build and by the least of its runs, 1.76 times the time of `a590ed58` for a join of five strings in such a list, 1.25 times for a sort of two numbers, and 1.27 times for a sort of seven numbers with a comparison function.
- **The comparison with stock Lua reads no position.** The test that runs a case in a section VM and in a stock `Lua::new()` cut the position off both texts before it compared them.
  With every refusal of a replacement raised with no position, 905 tests of the crate passed and none failed, in a run that left out two tests for their time.

A second review of the whole change found more, and each was run on the change before its fix:

- **A metatable with weak keys is refused.** The test of a metatable that a read asks for a field took a `k` or a `v` in the `__mode` of the metatable above it.
  Lua and the Engine read a metatable by the names of its fields, which are strings, and the collector takes no entry with a string key out of a table whose keys alone are weak, and keeps the value of each (`iscleared` and `traverseephemeron` in `lgc.c`).
  `tasks.cancel(setmetatable({ task = 5 }, setmetatable({}, { __mode = 'k' })))` was refused as a table whose metatable is a weak table, where no collection changes what that table is.
- **The check of a read by key asks a metatable that Lua does not ask.** Lua looks for the field in each value on the way, asks the metatable of a table for its `__index` only when the table lacks the field, and asks the last of the 2000 values past the table of the read for nothing.
  The check tested the metatable of every table on the way.
  A handle whose `__index` is a table that holds `task`, under a metatable with weak values, was refused, where `handle.task` is the same value before and after a collection.
  At the last value the check went on: through the guard into the tables of the author's `__index` when the globals were that value, and into the metatable of strings when a string was.
  With the globals 2000 tables past a handle and a weak table as the author's `__index`, `tasks.cancel` refused the handle for the weak table, where Lua's read of `handle.task` raises `'__index' chain too long; possible loop`.
- **`require` copies a weak `tasks` table.** The load of a library copies the fields of the `tasks` table for the library by a walk, and that table is the `tasks` global, which a block can give a metatable.
  After `setmetatable(tasks, { __mode = 'v' })` a library read a function for each of `tasks.join`, `tasks.spawn`, `tasks.fanout`, and `tasks.cancel` with the collector stopped, and nil for `tasks.join` and `tasks.cancel` after two collections.
  The lines are those of `master`.
- **A sort by a comparison function takes longer than on `master`.** The merge tested at each element which of its three orders the sort has, and read the element that it moved a second time.
  50 sorts of 1,000 tables by a comparison function took 35.4 ms against 29.1 ms on `master`, 1.22 times, by the least of five runs in a release build.

A third review of the whole change found four more, and each was run on the change before its fix:

- **A read by key behind 1,000 views or more is not followed through the guard.** The read through views hands back the table given where its views end in one that only a function reads, and the check then took the views that the read had passed for values of the way and passed them a second time.
  The globals with no entry are such a view, so behind 1,000 to 1,999 views that end at them the check had no value left at the globals and asked nothing of what the guard reads.
  With a table with weak values as the `__index` that the author gave the globals, `tasks.cancel` of such a handle failed with `got table` while the collector was stopped and with `got nil` after a collection.
  A block must take every global out of the globals to make that shape.
- **`pairs` asks a metatable with weak values for a `__pairs`.** `pairs` read the `__pairs` of the metatable before it tested the table, as on `master`.
  A table under a metatable with weak values and a `__pairs` was walked by that function while the collector was stopped, and refused as a table whose metatable is a weak table after a collection, where `next` refused it in both.
- **A table with weak keys alone on the way of a read by key is refused.** The check refused a table past the table given whose `__mode` has a `k` or a `v`.
  The read looks for one field there, by a key that is a string or a number, and the collector takes no such entry out of a table whose keys alone are weak, as with a metatable.
  A handle whose `__index` is `setmetatable({ task = {} }, { __mode = 'k' })` was refused, where `handle.task` is the same table before and after a collection.
- **`tostring` copies a `__name` outside the memory limit.** The capture that prints a value with a `__name` and no `__tostring` copied the name to the Rust heap to look for a zero byte, at each `tostring`, each `%s`, and each element of a join.
  Three `tostring` calls of a table with a `__name` of 48 MiB ran with 110.5 MB of resident memory at the peak, against 60.2 MB with a short name.

A fourth review of the whole change found one more, which was run on the change before its fix:

- **The check of a read by key reads through every view.** The check read its table through any number of views before it followed the read, and Lua's own read gives up 2000 values past the table, of which a view is one.
  So the check took time for views that the read never reaches, with no count of them.
  A handle behind 400,000 views fits the default memory limit: one check of it took 93 ms in a release build, and 300 calls of `tasks.cancel` took 27.9 s with one run of the hook among them, where each call fails with Lua's `'__index' chain too long; possible loop`.
  On `master` the read is Lua's own, of at most 2000 values.

A fifth review of the whole change found three more:

- **The check of a read by key asks a table behind views what Lua's read does not ask.** The check read the table given through its views, asked the table behind them what a table handed to the Engine is asked, and followed the read from there.
  To Lua's read a view is a table that lacks the field, and the table behind it is the next table on the way.
  So a table behind a view was refused for weak keys alone, and under a metatable with weak values where it holds the field or is the last value of the way, and the check takes each of the three behind a table that is no view.
  `tasks.cancel` of a view of `setmetatable({ task = 5 }, { __mode = 'k' })` was refused as a weak table, where `handle.task` is 5 before and after a collection.
  A table that lacks `task` under a metatable with weak values, behind 2000 views, was refused as a table whose metatable is a weak table, where Lua's read raises `'__index' chain too long; possible loop` in every run.
  Both were run on the change before the fix.
- **The scan of a `__mode` calls a function for each byte.** Since the third review the scan took the letters to look for as a list, and asked the list about each byte.
  128 MiB of `__mode` with no `k` or `v` took about 2.5 s in a debug build and about 0.11 s in a release build by the review's run, against the 0.41 s and the 75 ms that "Known" gave for the scan before it.
- **A raised `json.null` keeps its address on Linux.** `json.null` is the userdata of the null pointer, which glibc prints as `(nil)` and macOS as `0x0`, and the Engine took `0x` and hex digits alone for an address there.
  So `error(json.null)` fails with `error object is a userdata value` on macOS and with `userdata: (nil)` on Linux, as on `master`.
  The review ran `%p` of a null pointer under glibc, and the Engine on macOS with the text `userdata: (nil)`; the Engine was not run on Linux.

A sixth review of the whole change found three more, and the work on the second of them a fourth; each was run on the change before its fix:

- **The name of a function in a failure follows the order of a hash.** Where C code or an Engine chunk calls a function, Lua has no name for it from the code, and an argument error and a traceback look for one among the globals and the libraries that the registry holds, in the order of `lua_next`, and take the first name that holds the function (`pushglobalfuncname` in `lauxlib.c`).
  That order follows the seed of the string hash, which differs from one VM to the next, and a block writes those tables.
  After `rep = string.rep`, `pcall(table.sort, { 'a', 'b' }, string.rep)` returned `bad argument #2 to 'rep' (number expected, got string)` in 6 of 10 runs and the same with `'string.rep'` in 4, and after `up = string.upper` a `tostring` of a value whose `__tostring` is `string.upper` failed with `'up'` in 6 of 10 runs, by the review's runs.
  `master` has the walk too, for a function that `pcall`, `xpcall`, or `string.gsub` calls, but it named the comparison function of a sort and a `__tostring` under `string.format` by a variable of the Engine's chunk, the same in every run, and this change took that name out.
  The traceback of a failure that ends a block is in its message, and it names a Lua function that two globals hold by either: after `again = boom`, a sort by `boom` that fails named `'again'` in one of three VMs and `'boom'` in two.
- **The check of a read by key goes round a loop of `__index` tables as Lua does.** The check followed a way that comes back to a table it has asked for 2000 values, as Lua's read does, and looked for the field in the table each time.
  A look for a field that a table lacks walks one chain of the table's hash part, and a block can put half of a table on one chain: Lua hashes a whole number by the key modulo the count of nodes less one, with no seed.
  A table of 2^19 such keys, 25 MB, that is its own `__index` took one check 0.78 s to 1.78 s in a release build, by the review's run, and Lua's read of the field takes as long again after it, as on `master`.
- **A raised `json.null` keeps its address under musl.** musl prints the null pointer as `0`, so on a Linux machine with that C library `error(json.null)` fails with `userdata: 0`.
  The review built Lua 5.5.0 with `musl-gcc` and read that text there; the Engine was not run on musl.
- **The checks of one call look for a `__mode` that is not there again and again.** The test of a weak table looks for `__mode` in the metatable of each table that it reads and in the table above that metatable, and one metatable can stand over every table of a value, and one table above every metatable.
  With a table of one chain in either place, each look that finds nothing walks the chain.
  `json.encode` of 50,000 views under one such metatable took 25.6 s to 39.5 s in three of six VMs in a release build, against 0.03 s in each of six on `master`, and of 50,000 tables under one metatable with such a table above it 20.7 s and 27.0 s in two of six VMs against 0.03 s in each.
  A view has an `__index` and a `__metatable`, which Lua finds at once, and no `__mode`, and the seed of a VM's string hash decides whether the look for `__mode` falls on the chain.

A seventh review of the whole change found four more; each was run on the change before its fix:

- **A stock function as the message handler of an `xpcall` names itself by a variable of the Engine.** The Engine's `xpcall` called the handler as `handler(...)` in a chunk that keeps its debug info, and Lua names a C function by the call that runs it.
  `xpcall(error, string.lower, {})` returned `false` and `bad argument #1 to 'handler' (string expected, got table)`, where stock Lua names `'string.lower'`; `master` has the same name behind a position of the Engine's chunk, by the review's runs.
- **One `messages:replace` and one `prose` look for a `__mode` once for each record and for each placeholder.** A conversion made a set of its own, `replace` converts each record that it is given in one Rust call, and a `prose` checks and converts the global of each placeholder in one.
  In a debug build, with 32,766 keys on one chain of the metatable that 50,000 views share, one `replace` of the views took 1.33 s to 3.48 s in six VMs against 0.65 s to 0.93 s on `master`, and one `prose` of 50,000 placeholders that name such a view 1.68 s to 4.28 s against 0.72 s to 1.23 s, by the review's runs.
  In a release build, one `prose` that reads a global 100,000 times through a table under a metatable of one chain, 25 MB, took 81.9 s, where Lua's own reads of that global took 19 ms.
- **An offer whose entries a function gives looks for each `__mode` again at each entry.** The read of such an entry runs code of the author, so the set of the sixth review is emptied before it, and the check of the next entry looks again into each metatable on its way and into the table above each.
  In a release build an offer of 100,000 entries whose function is in a metatable of one chain took 61.7 s in one of four VMs, against 0.046 s to 0.151 s on `master`, by the review's runs.
  No check was found that is sound and reads less, and "Known" states the case and its bound.
- **A traceback gave five of the Engine's global functions by a line of an Engine file.** The copies that the search for a name reads were made before the Engine installs its own global functions.
  So `xpcall` given to `string.gsub` read `function <crates/runvil-internal/lua/src/__impl_coro.lua:125>`, where `master` reads `function 'xpcall'`, and `jump` given to `table.sort` read `?`; the page and this plan said `?` for all eight.

An eighth review of the whole change found five more; each was run on the change before its fix:

- **A wait looks for a `__mode` once for each member of its set.** A `tasks` function checks each member of a set in a Rust call of its own, and each check made a set of its own.
  In a release build, `tasks.join` of 20,000 members of a set under a metatable of one chain, 25 MB, took 2.40 s to 23.0 s in four VMs, and of 20,000 handles under such a metatable 2.41 s to 35.8 s, against 0.007 s to 0.022 s under a plain metatable, by the review's runs.
- **`pairs` looks twice for one call, and `tools.adhoc` three times.** `pairs` made one set for the table above the metatable and its walk made another, and `tools.adhoc` made one for its attributes, one for its parameters, and one for the array of each parameter.
  5,000 calls of `pairs` over tables whose metatables share one table of one chain above them took 6.8 s in one VM where `next` took 3.4 s, by the review's run.
- **A `prose` keeps its set over a read of a global that fails.** `mlua` reads a global in a protected call whose message handler makes a string of the failure, and so calls a `__tostring` that a block put in the metatable of strings.
  That is code of the author, and the set of the `prose` was not emptied for it.
  A render that goes on after a failed read then gave `a={"x":[1]}` for a global whose metatable that `__tostring` had made weak, and `a={}` after two collections, by the review's runs.
  The render of the Engine ends at the first failed read, so no run gave either.
- **A `prose` whose globals a function gives looks for each `__mode` again at each placeholder, and this plan gave the time of another shape.** The read of such a global runs code of the author, as the read of an entry of an offer does, and "Known" gave the time of a `prose` whose globals a table holds.
  In a release build, one `prose` of 100,000 placeholders took 84.2 s and 19.2 s in two of four VMs with the function in a metatable of the globals under a table of one chain, 25 MB, and 59.2 s, 99.9 s, and 13.1 s in three VMs with a function that gives a view under such a metatable, where Lua's own reads of the globals took 0.014 s to 0.023 s, by the review's runs.
- **The bound of the checks of one offer was too small, and two texts said that no cancel ends such a call.** This plan reckoned at most about 10 minutes from 1 ns to 2 ns for a node, which holds for a chain that lies in the order of memory, and from the looks for a `__mode` alone.
  A block can put a chain out of that order, where a node took 15 ns to 45 ns by the review's runs, and the check of an entry looks for the entry too.
  A cancel ends an offer whose entries a Lua function gives, and a `prose` whose globals the globals lack, at the next run of the hook, where the page and this plan said that none does.

A ninth review of the whole change found four more; each was run on the change before its fix:

- **A nil that a block raises under a replacement fails with no line.** The Engine told a failure of a block by the value that the guard kept for it, and took a nil for no failure, so it read no traceback.
  `error()` and `error(nil, 2)` in a metamethod that a replacement calls failed with no line in 18 of 18 blocks, where `master` fails on the line of the call, by the review's runs.
- **The conversion of a table to data walks a value a second time after a read that fails.** The second walk names the fault of a value that the first refused, and it was made after any failure of the first, one that the memory limit ends among them.
  A value nested 499,981 deep with a table key in it was refused as `value.a has a table key; object keys must be strings` with the collector stopped and as `runtime error: stack overflow` after a collector that ran, by the review's runs.
- **`tools.offer` looks twice for an entry that its array lacks.** The call looked for the entry in the array, and the check of the read looked for it there again before it went on to the `__index`.
  2,000 entries that the array lacks, over a chain of 65,536 keys in the array, took 2.98 to 3.17 times Lua's own reads of them, where `master` took 1.00 to 1.01 times, by the review's runs.
- **A set that is emptied keeps its places.** The set of the eighth review was emptied before each run of the author's code, and the emptying of a hash set takes time for every place that the set has had.
  `tasks.join_any` of 200,000 handles and a million members that a function gives took 3.61 s to 3.85 s, against 0.59 s on the tree before the eighth review's fixes and 0.14 s on `master`, by the review's runs.

The seventh, the eighth, and the ninth review each found faults in the set of the tables with no `__mode`, which the sixth review's fix brought in.
The set is out of the change: a call looks for a `__mode` at each table that it reads, as it did before the sixth review, and the Engine reads the cancel flag before each such look, as "The rule" and "Decisions" tell.

A tenth review of the whole change found two more in the code; each was run on the change before its fix:

- **Four tests of a weak table read no cancel flag.** `json.encode` and `models.use` test their options, `require` the `tasks` table, and a prelude install its environment, each by a read of the `__mode` that did not go through `MetaNames`.
  A loop of `json.encode(1, opts)` over a `__mode` of 1 MiB held a canceled run 0.71 s to 0.75 s in a release build, since the hook runs once in 10,000 instructions and each call scans the `__mode`, and `pcall(json.encode, {}, setmetatable({}, {}))` returned `true` under a set flag, by the review's runs.
- **`pairs` refused a weak table under a metatable with weak values in words of its own.** `pairs` asked the table above the metatable alone and said `a table whose metatable is a weak table`, where `next`, `pairs` of a view of the table, and `json.encode` say `a weak table`.

That review also found statements of this plan, of the pages, and of doc comments that the code does not hold, and five changes of the conversion that no test failed for:

- The pass of the Lua binding that makes the data of a walked value reads no cancel flag, where the page and "Known" said that a cancel ends a conversion at the next table with a metatable.
- A failed read of the flag inside the parse of a yielded request is worded as a refusal and answered to the chain, and the scheduler's read of the flag before the next step ends the run, where "Decisions" named the failure boundary of a block and the failed step alone.
- The Engine reads `var` at a `jump`, at a `return`, and at the end of a section, where the page said the end of a block.
- One refusal reads the key of a refused entry four times whole, as far again as it equals the least refused key so far, and 64 bytes of it, where a doc comment and the page counted five reads.
- A table with weak values on the way of a read by key is refused for a field that is a string, a number, or a boolean too, which is a third refusal of a read that no collection changes.
- Neither walk of the conversion was held to leave an unread table unwalked past the depth limit or on the path, or to count a view that the conversion does not read.

An eleventh review of the whole change found two more in the code; each was run on the change before its fix:

- **A join that the stock function refuses left the garbage of that pass to the next.** `table.concat` handed a list with no metatable to the stock function first, and joined the list in its own loop when the stock function refused a value.
  The stock function makes a string of each number that it joins, so a pass that ends at a value with `__tostring` leaves those strings as garbage, and the buffer of the pass after it grows with no collection.
  A list of integers that ends in a value with `__tostring` failed with `not enough memory` for 1,820,000 to 2,050,000 integers under the default limit of 64 MiB, and for 70,000 to 130,000 under 4 MiB, where `50fd7841` joins each, by the review's runs.
- **The walk that names a fault made a table for each key that it refuses.** To word the refusal of a key that is a boolean, a number, or a string that is not UTF-8, the walk put the key in a new table and asked `from_value` about that table.
  Each such table is garbage at once, and near the memory limit each one costs a full collection, inside one Rust call.
  A list of 64 references to a table of 1,000 float keys was refused in 60 ms with the heap not filled and in 8.32 s with 6,298 bytes free, and one reference to it in 2.93 s with 460 bytes free, by the review's runs.

That review also found statements of this plan, of the pages, of two commit messages, and of doc comments that the code does not hold, and two tests to correct:

- `string.format` holds the text in front of an argument with `__tostring` once more than `50fd7841` does, so it fails with `not enough memory` for a smaller result, which no text stated.
- A `__close` handler of the author's receives the worded text of a failed read of the cancel flag, where "Decisions" said that the review before found nothing that takes it.
- A `pairs` that refuses scanned the `__mode` above the metatable a second time for its words, where "Decisions" and the message of a commit counted one scan outside the budget.
- The doc comments of the install of the preludes, of the read of a prelude's globals, and of the build of a library's environment named no failure of the read of the cancel flag.
- The walk that names a fault read the 64 bytes that a path quotes twice by that review's count, which gave at most eight times the budget's bytes, where a doc comment said seven; the twelfth review counted a third read.
- `decisions/engine.md` said that an Engine function which reads the author's tables polls the cancel flag before each read of a metatable, where the four replacements read a `__tostring`, a `__name`, a `__len`, a `__lt`, and a `__call` with no read of the flag.
- `decisions/tools-and-packs.md` gave the array that a `__len` counts as ending at the first entry that no read gives, where such an entry raises an error; one entry of `decisions/prompt-language.md` had the same words, which the review did not name.
- One Rust call of a replacement looks for a metamethod at most 19 times, where "Known" said 16.
- The read-back of `var` was at the end of a block in three places of this plan and in the message of a commit, and "Code" had the sentence on `pairs` in the item of another commit.
- The test of a canceled Engine function compared with `assert!`, and a test of the conversion held a case that a newer test holds.

A twelfth review of the whole change found two more in the code; each was run on the change before its fix:

- **A join of numbers that holds a value with `__tostring` still failed where `50fd7841` joins it.** After the eleventh review's fix, `table.concat` read the type of each element first, and copied the elements in front of the first that is no string and no number with `table.move`.
  `table.move` has no point where Lua's collector takes a step, so the cycle that was due ended with both lists marked, and the next one was due past the memory limit.
  The stock function makes a string of each number that it joins, and its buffer grows with no collection, so the join failed with `not enough memory`.
  In the VM of a block, a list of integers that ends in a value with `__tostring` failed for 70,000 to 130,000 integers under 4 MiB and for 1,825,000 to 2,075,000 under the default limit of 64 MiB, where `50fd7841` joins each, by the review's runs.
  The eleventh review's test of that join ran in a VM without the coroutine shims, whose heap holds about 50 KB less, and the join failed there too with a string of 16,000 bytes held beside the list.
- **The conversion of a table to data refused a value in one run and failed with `not enough memory` in the next.** The first walk made the copy of a view's data as it went, and ended at the first table that it refuses.
  So a value that holds a table to refuse beside a view too large to copy was refused where Lua's own order gave the table first, and failed with `not enough memory` where it gave the view first.
  Of 32 VMs, a list with a gap beside such a view was refused in 15 and failed in 17, where `50fd7841` fails in all 32, and a weak table, a table that holds itself, and a table nested too deep were refused in 18, 19, and 17, by the review's runs.

That review also found statements of this plan, of the pages, of a commit message, and of a doc comment that the code does not hold, and code that no test failed for:

- A list with no metatable that is too large to join reached the stock function, which is one C call: it took 0.36 s to 1.18 s to fail for 2,500,000 to 6,000,000 floats, where `50fd7841` fails in its own loop after 0.03 s to 0.10 s, and no text stated it.
- `tools.offer` tests its array again after a read through an `__index` that is a table, which calls nothing, where "Decisions" and "Code" called that read a call of the author's code.
- No test set the cancel flag under `tools.offer`, `tasks.fanout`, `require`, or a prelude install, and a failed read of the flag that was swallowed in any of them failed no test.
- The walk that names a fault reads the 64 bytes that a path quotes three times, so it reads at most nine times the budget's bytes, where a doc comment and this plan said eight.
- The pages gave the array that a `__len` counts as every entry of the count, where the array ends at the first entry that no read gives, and a key that the table holds past that end is a key outside the array.
- `decisions/prompt-language.md` said that `models.loop` raises the error for a weak `compactors`, where a call with a compactor reads nothing of `compactors`.
- It did not say which error a table gets that is weak itself under a metatable with weak values, and its sentence on `pairs` was false for such a table.
- Its sentence on the memory of `string.format` stood between the two on `table.concat`, so the second of them read as one on `string.format`.
- Three sentences of the pages said of every Engine function that reads many tables in one call that it reads the cancel flag at each table with a metatable, where the four replacements are Engine functions and read no flag.
- "What this changes for an author" and "What the build found" gave the nest through `table.concat` and three rows of a join as they were before the eleventh review.
- The message of the commit of the replacements no longer said that a failure of a stock call which is not the stock function's own is raised as it is, and "Verification" named the tests that two changes of the code fail loosely.

A thirteenth review of the whole change found one more in the code; it was run on the change before its fix:

- **`tools.offer` gave one result or another for a `__len` that Lua calls through a `__call`.** `tools.offer` took any `__len` that is not nil and had Lua call it.
  For a `__len` that is a table, Lua looks up the `__call` of that table in its metatable, which no check of `tools.offer` asked about.
  With that `__call` in a metatable with weak values, the offer was taken with the collector stopped and failed with `attempt to call a table value` after two collections, by the review's run.

That review also found statements of this plan, of the pages, of a commit message, and of four doc comments that the code does not hold, two costs that no text stated, and code that no test failed for:

- Near the memory limit this change fails joins that `50fd7841` makes and makes joins that it fails, since the heap of a VM at the start of a block is larger here, which moves the place where Lua's collector stands at the stock call; "Known" gave the two counts of failures, which read as if the joins that fail here were among those that fail there.
- The doc comment of `plain` and "Decisions" said that a copy which the memory limit ends fails a value in every order, where a value with two views converts, or is refused by the Lua binding, in one order and fails with `not enough memory` in the other, on `50fd7841` too.
- The doc comment of `PlainWalk::value` did not say that the walk which makes no copies gives no plain form.
- Two doc comments of `tools/offer.rs` and the message of the commit on a weak table in every reader still said that `tools.offer` tests its array after each call of its `__index`.
- `table.sort` copied a list with no metatable by `table.move`, which is one C call that a cancel waits for, where `50fd7841` copies in a Lua loop, and no text stated it.
- The second case of the new test of a cancel inside the code of an offered array could not fail: its VM had no Pack of the name that the `__index` gives, so the offer failed, and any failure of a block under a set flag is a cancel.
- A failed read of the cancel flag that was swallowed failed no test in `next`, in the look of `pairs` above a metatable, in `models.use`, in two reads of `tools.adhoc`, or in `markdown.render`.
- The pages and this plan gave six times the limit as the most bytes of `__mode` that one conversion reads, where a walk reads more than the limit only when it ends the conversion, so the most is under four times, as before the twelfth review.
- The size at which `tools.offer` refuses an array for its `__mode` was stated as the bytes times the entries, without the two tests before the first entry and without the entries that the array itself holds.
- The new sentence of `decisions/prompt-language.md` on a table that is weak itself under a metatable with weak values was false for a table on the way of a read by key that is weak by its keys alone, which raises the error of the metatable.
- "Known" gave the passes of a conversion over the empty slots of a table as they were with one walk.
- "What this changes for an author" left out three changes of `table.concat` against `50fd7841`, and gave the nest through `table.concat` on `22a0992f` as one that failed at 97 or 98 levels, where it failed at 65.
- Two numbers under "What the build found" did not follow from the rows beside them, one line counted eleven reviews, and one gave eight times the budget's bytes in the present tense.

A fourteenth review of the whole change found one more in the code; it was run on the change before its fix:

- **`table.sort` held a cancel for the whole copy of a list with no metatable.** The sort read such a list into a list of its own by one call of the stock `table.move`, and wrote a sort of numbers alone or of strings alone back by one more, where the sort on `50fd7841` copies in two Lua loops.
  The hook that reads the cancel flag does not run inside a C function, so a cancel waited for every read of that call, and a block sets the time of a read: a look for a key that a table lacks walks a chain of its hash part.
  With a table of 196,608 bytes whose hash part is one chain and whose border is 1,000,000, a cancel set 500 ms after the block began ended it 5.33 s to 9.11 s later in five runs, where `50fd7841` ended it 8.5 ms to 22.7 ms later in three, by the review's runs in a release build.

That review also found statements of this plan, of the pages, and of three comments that the code does not hold, and code that no test failed for:

- "Known" gave the wait of a cancel for that copy as 14 ms to 20 ms, for the longest list that sorts at the default limit, where the copy was also made of a list that the sort then failed for and of a table of few keys with a long border.
- The doc comment of `plain` said that a value that holds a view is walked twice, where a value whose views the walk does not read through is walked once, and the errors of `plain` and of `data_of` left out a view of a record whose JSON form nests too deep under the tables above it.
- A comment of the offer tests still said that `tools.offer` tests its array after each call of its `__index`.
- The refusal of a `__len` that is no function was tested for a table alone: with a string taken as a `__len`, no test failed.
- A failed read of the cancel flag that was swallowed failed no test in the read of the parameters of `tools.adhoc` or in the first walk of a conversion to data.
- `decisions/prompt-language.md` said that a table which the `__index` of a member or of an option makes weak raises the error, where the check is made before each read, so nothing raises it for a table that the last read of a call makes weak.
- The page and this plan gave six times the limit as the most bytes of `__mode` that one `tools.adhoc` reads, where a read that passes its limit ends the call, so the most is under four times.
- The page and "Known" listed the keys of a list whose values the conversion leaves out, and the list lacked a table, a function, a userdata, a name that is not UTF-8, an infinity, and a whole number of 2^63 or more.
- "Known" and the page named the four replacements as the calls whose result follows a metamethod that Lua looks up in a metatable with weak values, where three more places do, on `50fd7841` too: the call of what `compactors.fail` holds, the walk of the options of a `tasks` function by their `__pairs`, and the text of a raised value that is a table.
- "Known" gave the band of a conversion with two copies as 300 KiB wide, where it is 384 KiB, and gave a reason against sizing each copy from a count that holds only for a view that the conversion does not read.
- "Known" said that a sort and a conversion near the memory limit follow the state of the heap as a join does, where each has one size of other live data below which it fits, and that each repeated run gave the same outcome, where a VM of `50fd7841` starts a block with one of two heaps.
- "What this changes for an author" left out four changes of the replacements against `50fd7841`.
- "Documents" named the wrong entry of the page for the sentence on a `__len` that is no function, "What the build found" gave the heap of a built VM 148 bytes too large and the runs of one review to three, one row of the sorts did not hold "within the spread of the runs", and "Known" gave a `__mode` of one or two letters as never refused without naming the default limit.

A fifteenth review of the whole change found one cost in the code; it was run on the change before its fix:

- **`string.format` walked a format twice for a `p` anywhere in it.** To refuse a `%p` before a `__tostring` runs, the replacement looked for the byte `p` in a format that may hold a `%s`, and where it found one it walked every conversion for a `%p`, before the walk that makes the stand-ins.
  A `p` in the text of the format was enough, as in `'%d:%s p'`: such a format took 1.50 to 1.52 times the time of `50fd7841`, and one of nine conversions 1.57 to 1.60 times, where the same two formats with a `q` took 1.15 to 1.17 times, by the review's runs in a release build.

That review also found statements of this plan, of the pages, and of two doc comments that the code does not hold, and code that no test failed for:

- The errors of `plain` left out a table under a metatable with weak values and a view that leads to a weak table, and those of `data_of` left out the failure of a copy.
- A failed read of the cancel flag that was swallowed failed no test in the check of the options of a `tasks` function before the walk of their keys, in the two reads of `models.loop`, or in the read of a global by a render of prose.
- The write of a sorted list back to the author's list had no test: with one call of `table.move` for a list of numbers alone, no test failed.
- The fault that the commit on `var` ends, an `__eq` that returns true, had no test: a comparison that calls the `__eq` and drops its failure passed every test.
- "Known" and the page counted three more places whose result follows a metamethod that Lua looks up in a metatable with weak values, where the `..` of an error value and the text of a raised string are two more, on `50fd7841` too.
- "Known" reckoned the wait of a cancel for the stock call of a join as less than 0.25 s, where it is seconds for a list of floats, on `50fd7841` too.
- "Known" said that garbage made first does not move the size from which a sort or a conversion fits, where short strings made first move it, by the buckets of Lua's table of strings.
- "Known" reckoned the band of a conversion with two or more copies as at most half the size of the largest copy, where two measured bands are wider, and gave one cause of the band where there are two; a report of the fourteenth review that came after its fixes found it.
- "What the build found" and "Known" gave the heap of a VM as it was before the fourteenth review's fix, "Decisions" still gave `unmeasured` two answers and the ratios of an earlier table of the sorts, and the plan and the page still said that a value which holds a view is walked twice.
- "What this changes for an author" left out four changes of the replacements against `50fd7841`: the failing line of a block, the levels of `error` in a metamethod, the position in a caught refusal of a comparison, and where the handler of an `xpcall` runs.
- "Known" gave the distance between the edges of a band of failures on the two trees as 12,000 to 36,000 bytes, where a list made before the held string has edges 0 to 14,000 bytes apart, and "What the build found" gave the cost of a sort of seven numbers from a table of an earlier tree as that of the last.

A sixteenth review of the whole change found one fault in the code, statements of this plan, of a page, of a doc comment, and of a comment that the code does not hold, and code that no test failed for:

- `string.format` asked about the argument of a `%s` before it refused a `%p` behind it, since the fifteenth review's fix: the Engine makes a string of a `__name` that holds a zero byte, so at the memory limit `string.format('%s %p', value, {})` failed with `not enough memory` where `50fd7841` refuses the `%p`.
- The comment of the walk of `string.format`, a todo, and two sentences of this plan said that the rest of a format is walked a second time only where a `__tostring` runs, where the look is made at a `%s` whose argument has one, whether or not it then runs.
- The look of `string.format` through the conversions behind a `%s` was tested for a `%p` that is the next conversion, with a space between the two: a look that starts one byte late, and a look that ends at the first conversion it reads, passed every test.
- No test formatted a `%%p`, and none held the look to one for a call: a look that refuses by its pattern alone, with no walk of the conversions behind it, and a look made again at each argument that has a `__tostring`, passed every test.
- A failed read of the cancel flag that was swallowed failed no test in the read of the list of `json.encode_lines` or in that of its options, in the read of a block of `markdown.render`, or at the guard of the globals in a render of prose, and no test failed with no read of the flag in the check of a table that a read through views refuses.
- `decisions/prompt-language.md` said that `setmetatable(_G, mt)` gives the globals the fields that an `mt` with weak values holds at that moment, and "Known" that the guard copies them, where a read and a write of a global take the `__index` and the `__newindex` from `mt` at each use, and `getmetatable` and `setmetatable` its `__metatable`, on `50fd7841` too.
- "Documents" named the wrong entry of the page for the sentence on the second walk of a conversion, two sentences still said "a value that holds a view" for the value that is walked twice, one size of "Known" was that of the tree before the fifteenth review's fixes, and "Known" gave a measured value of two views as a list beside a view.
- The doc comment of `data_of`, the page, the guide, and two lines of this plan said that a value whose strings hold more bytes than the limit is too large whatever else is wrong with it, with no word that the walks do not go into a weak table, a table under a metatable with weak values, a view that leads to either, or a table nested more than 127 deep, so the strings inside one are not counted.
- The page and this plan said that `table.concat` joins a value that has a `__tostring` as `tostring` gives it, where a string joins as itself under a `__tostring` of the metatable of strings, and "Known" said that a cancel set 150 ms into a join of floats ended the block, where the block of that run ends by itself.
- "Known" said that each run of this change that was repeated gave one outcome near the memory limit, where a block that keeps a list in a global has two outcomes in about one VM of twenty, and that a join of strings alone has one size below which it fits, where it has a band wherever the block left garbage.
- "What this changes for an author" gave the lost position of a caught text for a refused comparison alone, where a read and a write that Lua refuses under a join or a sort lose it too.

A seventeenth review of the whole change found one fault in the code, statements of this plan, of a page, of the guide, and of two doc comments that the code does not hold, and code that no test failed for:

- The Engine made the text of a value whose `__name` holds a zero byte, or that is a failure of a Rust callback, where it asked about the value, in the walk of `string.format` and in `table.concat`: so at the memory limit `string.format('%d %s', 'x', value)` and `table.concat({ 'a', value })` failed with `not enough memory`, where `50fd7841` refuses the `%d` and the table of the join in stock Lua's words, and the sixteenth review's fix had ended that for a `%p` behind the `%s` alone.
- The look of `string.format` for a `%p` was held by tests for a table alone: with no look at a string under a `__tostring` of the metatable of strings, and with the two searches for a `p` made again at each argument, every test passed.
- A failed read of the cancel flag that was swallowed failed no test in a write to `var`, in `markdown.select`, `markdown.section`, or `markdown.section_or`, in the schema form of `tools.adhoc`, in the conversion of a global for a render of prose, in a builder of `messages` or in `messages:replace`, in the parse of a yielded `tools.call`, spawn, or `call`, or in the stub of an exhausted arm of `tasks.fanout`, and the second block of the test of a render of prose failed for nothing that its first block does not.
- Two doc comments of the conversion said that the binding words its refusal of a key with no place by what the key holds, where it does so for a table and a userdata alone, and that the walk counts the bytes of every string, where it counts those that it visits; three lines of this plan said the same, and the page said that the Engine reads every string of a value that cannot convert.
- The page, the guide, and two lines of this plan named four kinds of table that the conversion does not look into, where a key that is a table or a view of a record is a fifth.
- `decisions/prompt-language.md` said that `setmetatable(_G, mt)` gives the globals the fields that an `mt` with weak values holds at that moment, where the call raises for a `__gc` or a `__mode` that the `mt` holds then, on `50fd7841` too, and "Known" named the `__gc` of `setmetatable(t, mt)` alone and two of the three fields that the guard does not copy.
- "Known" gave the two outcomes of a block that keeps a list in a global as this change's and their cause as not found, where the cause is the seed of Lua's string hash, which differs from VM to VM and sets the order in which the collector marks the globals, and `50fd7841` has the two outcomes among VMs that start alike.
- "Decisions", a todo, and "What the build found" said where the look for a `%p` is made with no word of a `%s` of 23 bytes or more, which is left to the stock function, or of a string under a `__tostring` of the metatable of strings.
- "Known" gave one join two outcomes, with no word that its second measure is of a list and a string in locals, and two of its sentences pointed at another join and another review than theirs; "Verification" dated the heap of a VM and the times of the formats to the fifteenth review's fixes, "Tests" had the test of `var` under the sixteenth review, and "Documents" had no line for the three sentences that the sixteenth review's fixes changed in the page.

An eighteenth review of the whole change found a result that differs from that of `50fd7841` and that no document stated, statements of this plan, of a page, of the guide, and of two comments that the code does not hold, and code that no test failed for:

- The page said that `string.format` meets Lua's limit of nested C calls in a call of its own before it reads a value whose text the Engine makes, and so fails with Lua's string.
  Since the seventeenth review's fix a stand-in makes that text when the stock function asks for it, and inside a nest of metamethods at the limit the capture's protected call is the call that meets it: `string.format('%s', value)` of a table whose `__name` holds a zero byte, or of a failure that a `__close` handler received, then fails with an error value, as `tostring` of such a value does, where `50fd7841` and the tree before that fix fail with Lua's string; of `50fd7841` the nineteenth review found another reason than the depth, as below.
  "Known" gave the probe of that limit for `tostring` of such a value and not for a `%s` of it.
- A comment of the chunk of the replacements and the doc comment of their Rust module counted four captures that read a metamethod as Lua finds it, where the capture that makes a text is a fifth.
- A failed read of the cancel flag that was swallowed failed no test in the walk that names the fault of a conversion, which is the first to read the flag where the first walk ends at a table that holds itself, at one nested too deep, or at a list with a gap, in front of a table with a metatable.
- A look for a `%p` made at each argument of a `%s` that has no `__tostring`, which the seventeenth review's fix took away, failed no test: each argument of the test of the look has a `__tostring`.
- The page said "`tools.offer` raises that error too" behind the new sentences on `setmetatable(_G, mt)`, where the error is that of a metatable that is a weak table.
- The page, the guide, and "What this changes for an author" said that the conversion does not look into a key that is a view of a message record, where the binding copies the record of such a key before it refuses the key, and the page said that the Engine reads every string that the binding would read of a value that cannot convert, where it reads none in a table that the conversion does not look into and none past the limit.
- The page and "Known" named five fields that the replacements read as Lua does in a metatable with weak values, where `table.concat` and `table.sort` ask the metatable of a list that is no table for an `__index` and a `__newindex` too, and "Known" named a table and a function as the `__mode` that the collector decides for `setmetatable(_G, mt)`, where a userdata is a third.
- The page said that a join pays for one question to the Engine about each item that is a table or a userdata, where it asks two about a failure of an Engine function that a `__close` handler received.
- "Code" said that the capture which answers about an argument makes no string, where it makes one to read the metatable of a userdata; "Tests" named no test for three of the thirty-nine places of "Verification"; "Decisions" said that the look for a `%p` is back where a `__tostring` is about to run, where it is made at a `%s` whose argument has one; and this section gave the refusal of a table in a join as the stock function's, where it is the replacement's, in stock Lua's words, on both trees.
- "Known" gave the VMs whose heap after a block that keeps a list in a global "was not the commonest", where it counted those a step of the collector from the commonest: this change has VMs a few bytes from the commonest too, where `50fd7841` had none in that review's runs.

A nineteenth review of the whole change found one fault in the code, a false sentence in two comments of it, statements of a page and of this plan that the code does not hold, and code that no test failed for:

- A block near its memory limit ran in one VM and failed with `not enough memory` in the next, in more blocks than "Known" said, and, at the block of that review, over more bytes of the limit than on `50fd7841`.
  "Known" gave a join that has less than about 150 bytes to spare as the one that is made in one run and fails in the next.
  The block of that entry, which keeps a list of 25,000 floats in a global and makes 25,000 strings, with a local table of 1,800 slots in front of it and a join of the list at its end, ran in most VMs from a limit of 1,238,386 bytes, which is the upper edge of one band of limits under which the block fails, and not the least limit that runs it: at nine limits from 1 to 200 bytes below that, 12 to 23 of 300 VMs made the join, at four limits from 400 to 3,200 bytes below it 8 to 13 of 200, at six limits from 6,400 to 25,600 bytes below it none, and at 51,200 bytes below it all 200, so the window at that edge is about 4,000 bytes.
  On `50fd7841` none of 200 VMs made the join at eight limits from 1 to 6,400 bytes below the edge of one of its own bands, 1,333,718 bytes, and 18 and 21 of 200 failed at that edge and 30 bytes above it.
  The twenty-fourth review found two more such windows of that block on this change, and two more edges with both outcomes on `50fd7841`, as its entry tells, and the twenty-fifth review three more such edges on `af336702` and a block at which `af336702` has the wider window, as its entry tells.
  The join of a list of 30,000 strings in a global beside a held string under 4 MiB had two outcomes among 16 VMs at 8 of 141 sizes of that string, and at none on `50fd7841`.
  The two spreads of "Known" have one cause: Lua's collector marks in steps while a block runs, and what a step marked and the block then dropped stays marked for that cycle, so the bytes that the cycle counts as live, and with them the start of the next cycle, go by where the steps fall, which differed from one VM to the next.
  After the second cycle of that block the collector counted 341,337 bytes as live in 567 of 600 VMs and 341,307 in 33, each VM having started the block with one heap and one state of the collector, by that review's runs.
  This change leaves the collector as stock Lua has it, and "Known" states that window with these runs; the entry of the twentieth review, below, tells why.
- The doc comments of `program.rs` said that a chunk with no debug info has `?:` in the place of its lines in a traceback, and that a traceback names no line of it, and "Decisions" said the second too.
  Lua keeps the line that defines each function of such a chunk, and a traceback prints that line for a function that it finds no name for, which that review's run printed as `?: in function <?:273>`, by its reading of `ldump.c` and `lauxlib.c`.
- "Decisions" and the entry of the eighteenth review above gave the depth of the capture's protected call as the reason why a `%s` of `string.format` fails with an error value at Lua's limit of nested C calls where `50fd7841` fails with Lua's string.
  `50fd7841` makes that text at the same depth, and the two trees differ by the length of the traceback that `mlua` makes of the failure.
- The page said that a `%s` of `string.format` gives an error value at Lua's limit of nested C calls for a table whose `__name` holds a zero byte and for a failure that a `__close` handler received, with no word of the bound that "Known" has: the failure is an error value while the traceback that `mlua` makes of it fits 1,024 bytes, and Lua's string past that.
  In the probe of "Known" that is a block which starts in the first 99 lines of its file for the table and in the first 9 for the failure, and the three sentences of the page on an Engine function, on a userdata, and on `tostring` at that limit had no word of the bound either.
- The page named `tostring` and a `%s` as the calls that make the text of a failure that a `__close` handler received at that limit, where a join of such a failure is a third, and "Known" had no probe of that join.
- The page said that one conversion copies at most as much text as the limit, and one record more for a key that is a view of a message record, where the binding copies the text of a view of a record twice, of a value and of a refused key, as that of `50fd7841` does; the entry on the limits gave the memory of the data of a conversion with no word of such a view.
- A look for a `%p` made at each argument whose text the Engine makes, and a walk of the rest of a format with no search in front of it made at each argument that has no `__tostring`, failed no test: the assertion of the eighteenth review's fix held a format with `%%p` to the count of one with `%%q`, which such a walk reads as it reads the first, and its argument was a table with no metatable alone.
- With every value walked twice by the conversion, and with the depth asked in front of the path in the walk that names a fault, every test passed.
- A failed read of the cancel flag that was dropped failed no test at eight places of the walks of `json.encode` and of `markdown`, and at three of the parse of a request: an item of a list and a value of the debug form of `json.encode`, the visit of a block, the list of a section in a render, in a lookup, and in `markdown.select`, a block of the list of a lookup and of `markdown.select`, the `args` of `execute` and of a spawn, and a call of the batch that `models.loop` yields.
- "Known" said "by the same runs" of the seventeenth review's numbers behind four sentences on the eighteenth review's runs, "Decisions" said "for that reason" five sentences behind the reason, and it gave the 145 bytes for "a format of such values", where they hold for a format whose `%s` arguments are all such values.
- "What the build found" had no time of a format of strings under a `__tostring` of the metatable of strings, or of the text that the Engine makes of a long `__name` with a zero byte in it.

A twentieth review of the whole change read a fix of that fault which is not in this change, and found a chunk that the build of a VM loaded twice and a finalizer that a block can give the Engine's error values:

- The fix set Lua's collector to run each of its cycles in one step, so that no step falls between two instructions of a block.
  With it a block still ended with another heap in one VM than in the next at some of the tables that had lost keys and taken new ones, as on `50fd7841`, and the blocks that did were others than with stock Lua's steps, in both directions, by the runs of that review and of the two that read the setting after it.
  A cycle then held a block, and a cancel of the run, for one collection of the whole heap: 1.3 ms to 46.1 ms for a full heap at the default limit in a release build, and more at a larger limit.
  Three of the changes that came with the setting or after it each brought a fault that the next review found: a collection at the start of each block, with which 10,000 short blocks in a VM that held 60 MB took 104.1 s against 28 ms on `50fd7841`; a `__gc` taken out of the metatable of an error value at each new one, which left the place of a lost key in that table where a block had written one; and a copy of the Engine's table of kept failures after each cycle, with which a block that kept 10,000 to 100,000 error values took 1.3 to 3.7 times as long.
  So the setting and the changes that followed it are not in this change: the collector is stock Lua's, as on `50fd7841`, and "Known" gives the window of a block near its memory limit as the nineteenth review and the reviews from the twenty-fourth on measured it.
- The chunk of the `__concat` of an error value was loaded twice: the binding's `eval` loads a text as an expression first and as a block when that fails, and Lua finds the string of a chunk's name again or makes a second one by the address of the name that the binding hands it.
  So the build of a VM made 79 bytes more or fewer by that address, the fewer in 118 to 200 of 12,000 VMs by that review's runs.
  The chunk is now loaded once, by a call of the loaded chunk, which returns the function.
- A block can write a `__gc` into the metatable of an error value, which `getmetatable` hands out, and each error value that the Engine makes after that write has the finalizer, which Lua runs inside a cycle of the collector with hooks disabled: under a set cancel flag five such finalizers each ran a loop of 300,000 rounds to its end, by that review's runs.
  Lua runs such a finalizer at a step of the collector, so what it has done by one instruction of a block goes by the collector, away from the memory limit too: a block that counts the calls of its finalizer over 4,000 failures returned 25 different counts in 200 VMs of the last tree, from 3,436 to 3,877, and 38 in 200 VMs of `50fd7841`, from 3,476 to 3,907, by the twenty-fourth review's runs.
  It is also code of the author's that Lua can run at an allocation inside an Engine call, so where a comment of this change says that no code of the author runs between a check of a table and the read of it, that holds but for such a finalizer, by that review's reading; the twenty-fifth review's runs found it so, in three of six Engine calls under a collector that was set to collect at each of its checks, and in 21 of 20,000 reads of `tasks.cancel` under the stock collector, where the finalizer gave a table on the way weak values between the check and the read.
  Lua also runs the finalizer of each error value that is left when the VM is dropped, inside the drop and with hooks disabled, by no state of the collector: there a loop of the author's holds the drop, 376.6 ms for a loop of 30,000,000 rounds against 0.27 ms without the finalizer, in a debug build and under a set cancel flag, by the twenty-fifth review's runs.
  An Engine function that the finalizer calls there runs to its end, fails with an error that Lua drops, panics in the binding, whose handle of the VM is dead by then, or ends the process, by what it reads: of 73 finalizers of one line in a release build, by the twenty-sixth and the twenty-seventh review's runs, 31 had no panic on this change and 36 on `af336702`, of which 25 and 30 ran to their end and 6 on each tree failed with such an error, 29 and 21 had one panic that the binding caught, after which the drop returned, `json.decode` among them, and 13 and 16 did not return from the drop, by a panic that left it or by a signal, `SIGSEGV`, `SIGBUS`, or `SIGILL`, `json.encode(1)` and `tasks.cancel('t')` among them on both trees.
  Which of the two ends such a drop goes by the run and by the build for a finalizer that panics after the binding has closed the state a second time: `json.encode({})` left the drop by a panic in ten of twelve runs of a release build and ended the process with a signal in two, on each tree.
  A function that takes app data of the VM gets a counted handle of the binding inside the drop, and the end of that handle closes the state that is being closed, by the twenty-sixth review's reading of the binding and by the stack in a debugger.
  Five finalizers that ran to their end on `af336702` have a caught panic on this change, two each of `table.concat` and of `table.sort` and `pcall(error, 'x')`, whose replacements read a handle of the binding, and three that ended the process on `af336702` have a caught panic on this change, two forms of `tasks.cancel` and one of `tasks.join`.
  Inside a block the same finalizers did no such harm: seven of them, run by a cycle of the collector, each let the block end and the VM drop.
  A finalizer with no loop can stop a block for good too: the read of `prose` holds the lock of its memo while it makes the string of its answer, and a finalizer that reads `prose`, run by Lua at that allocation, waits for the same lock on the same thread, so a block that made failures and read `prose` in a loop did not end in 40 s on this change and in 45 s on `af336702`, with no CPU time spent, by the twenty-sixth review's runs on macOS.
  No run at the drop of a VM is of `50fd7841`, whose Lua code differs from that of `af336702` in two comments; `af336702` gave 253.2 ms and five panics of five for `json.decode` in the twenty-fifth review's runs, and this change leaves all of it, as "Out of scope" tells.

The three reviews after the twentieth read that setting and the changes that followed it, which are not in this change.
A twenty-fourth review of the whole change, the first of the tree without the setting, found no fault in the code, a false clause in one comment of it, statements of a page and of this plan that said less than its runs, and code that no test failed for:

- The limits under which a block near its memory limit has both outcomes are more, on both trees, than the nineteenth review's runs gave.
  The block of that review has both outcomes in three windows of the limit on this change, of about 4,000, 9,000, and 8,500 bytes, and within less than 500 bytes of three of its edges on `50fd7841`, and on both trees a larger limit fails a block that a smaller one runs.
  The page gave "a block that needs nearly all of its memory limit" and one window of about 4,000 bytes, where the join of that list with nothing beside it fails in every VM under a limit 1.43 times one from which every VM ran it, and 1.45 times on `50fd7841`.
  "Known" and the page then gave the calls that have such bands, the bands, and the windows, and the twenty-fifth review found that list of bands short, as its entry tells.
- The doc comment of the function that compiles a chunk said that a traceback has `?` in the place of each thing that a stripped chunk lacks, where it has `?` for the name of the chunk and of an upvalue, and nothing for the line of an instruction.
- The test of the single load of the chunk of the `__concat` passed with the chunk loaded twice in about one run of a hundred, by that review's runs: it told the second load by where the allocator put the second name.
  It now holds the bytes of the build to those of a metatable that it makes by one load of the chunk, as "Tests" tells.
- No test failed with the metatable of the error values built in front of the replacements, where the chunk of its `__concat` takes the stock `tostring`, which prints the address of a table.
- No test failed with a view of a message record taken for one level deeper in the walk that names the fault of a conversion.
- The page bounded the text that one conversion copies by the limit, where a refusal copies the key of each entry that it refuses twice more: 81 MiB for 40 keys of 1 MiB with a function under each, by that review's count of what one conversion allocates.
  Where the error names a place, a refusal copies up to 64 bytes of the key twice again, as the twenty-fifth review found.
- This plan gave the wait of a cancel as the one consequence of a finalizer that a block gives the error values, where the collector also decides what such a finalizer has done when the block reads it, as the entry of the twentieth review now tells.
- This plan and the page said that the heap of a block differs between two runs wherever a table lost a key, where it did in one of five such blocks of that review's runs, the one whose new keys pass the free places of the table.
- "Verification" did not tell of a first run of the tests on that tree that failed under the load of the machine, and the message of the commit on the `__concat` gave the 79 bytes of the second load as bytes that the build of a VM makes.
  "Tests" gave the time of the test of a VM that does not fit its limit as 6.2 s, where it took 8.7 s to 9.1 s in the author's runs on the tree of that review; no report of that review has that time.
- A table written to `var` stays in the heap for the life of the VM, on `50fd7841` too, as "Out of scope" tells.

A twenty-fifth review of the whole change, the first of the change on `af336702`, found no fault in the code, statements of a page and of this plan that said less than its runs or more, and code that no test failed for:

- The list of bands that "Known" gave for a block near its memory limit was short, and one row of it was false.
  It gave no VM from 1,068,000 to 1,117,021 bytes for the block of the nineteenth review, where every VM runs that block from 1,089,250 to 1,094,750: the scan of the twenty-fourth review had 12 VMs every 8,000 bytes between two edges, where "Known" said 40 to 200, and stepped over that band, and `af336702` has both outcomes within less than 500 bytes of three more edges of that block.
  It gave 991,933 and 987,492 bytes as the least limits from which every VM ran the join of the list alone, where each is the lower edge of one band and every VM ran the block under smaller limits, so the 1.43 and the 1.45 times were of no least limit.
  That block has both outcomes in eight windows on this change and at ten places on `af336702`, where "Known" gave one of each and the page one window of this change, and it fails in every VM in three bands above 1,000,000 bytes, where the page read as one.
  "Known" then listed no bands and gave the windows that the runs found as the widest, which the twenty-sixth review found false, as its entry tells, and the page gives the three bands of that block.
- "Known" said that a block has both outcomes over more bytes of the limit on this change than on `50fd7841`, which holds at the blocks that were measured then and not at the next: with a table of 1,000 slots in the place of the 1,800, the join has both outcomes over 34,000 bytes of the limit on this change and over 66,000 on `af336702`.
  The widest window of the page was about 13,000 bytes.
  "Known" and the page now give the 34,000, and "Known" says that which tree has the wider window goes by the block and by the call.
- The page said that Lua tries each refused allocation of its own again after a full collection, where it does not for the growth of its stack: a deep recursion and `table.unpack` of a long list have the two outcomes too, on both trees, and `table.unpack` fails with `too many results to unpack`.
  It named the functions of the string library, where `string.sub` builds no buffer and has one outcome.
- The page did not say that the block of that review has one outcome with its list in a local.
  It gave "numbers" for a list of floats, where a list of integers fails under other limits, it said that the heap "differs" between two runs, where it can differ, and it said that a marked value stays until its cycle ends, where it stays until the next cycle sweeps it.
  The entry now gives the rule in front of the reason.
- This plan told of the finalizer of the error values inside a cycle of the collector alone, where Lua also runs it at the drop of the VM, as the entry of the twentieth review now tells.
- The page said that a refusal copies the key of each entry that it refuses twice more, where it copies up to 64 bytes of the key twice again if the error names a place, and it did not say that each sealed table that a conversion reads through counts as one value.
- "Documents" had no word of the clause on the copies of a refused key, "Verification" gave a load average for the first run on the tree of the twenty-fourth review that no log holds, and the entry of that review listed a time among its findings that no report of it has.
- No test failed with no value counted for a view that a walk of `markdown` passes, with a float key, a string that is not UTF-8, or a thread taken for no fault in the walk that names one, with the views kept on the path of a walk in the place of their data, with the key of an entry counted only in a table that the conversion reads, or with six values spent for a view in a conversion.
  "Tests" tells of the test and of the cases that now fail for each.
- Each rewrite of the series added a newline to the end of each commit message, and the count of walks that a test build keeps stood in front of the `pub(crate)` functions of its file, where private items come last.

A twenty-sixth review of the whole change found no fault in the code, statements of the page and of this plan on a block near its memory limit that left out a kind of block and a kind of call, and seven places of the code that no test failed for in every run:

- The page and "Known" gave the table of the globals as the cause of the two heaps and the list in a local as what ends them, where the seed sets the order of the names of every table: a block with no global of its own has the two heaps and both outcomes where a local table holds its list under a name, and where `var` holds it, on both trees, and has one heap with the list in a local variable of its own, under an integer key, or as an item of a list.
  The page now gives the cause as the order of the names in a table, and says that no rule holds a block that keeps its data in a global, in `var`, or under a name of a table to one outcome.
- The page and "Known" named a deep recursion and `table.unpack` as the calls that grow the stack, and `not enough memory` and `too many results to unpack` as the failures, where `string.byte`, `utf8.codepoint`, and `string.unpack` ask for the stack of their results too and fail with `stack overflow (string slice too long)` and `stack overflow (too many results)`, on both trees.
  The page now gives the calls and the failures as examples and names those texts.
- The page said that a block has both outcomes near an edge of a band, where a block with one heap has one outcome on each side of an edge: `string.rep('x', 400000)` alone had one outcome in 100 VMs at each limit, by one byte, on both sides of two edges.
  The page now says that it can have both.
- The bullet under "What this changes for an author" and "Documents" gave 34,000 bytes as the widest window that was measured on this change, where that is the window of the join of one block, and "Known" has 36,000 for the recursion and 38,000 for `table.unpack` at the same block.
  That review's runs then gave 40,000 bytes for the join of another block on this change and 140,000 for `table.unpack` on `af336702` in a VM with no tools and no models, so the bullet and "Known" now give the windows that were measured and call none the widest.
- The entry of the twenty-fifth review did not tell of the three more edges on `af336702` that the block of the nineteenth review sends a reader to it for, and it said that the page had given a window of `af336702`, which no page did.
  The entry of the twenty-fourth review said that the time of one test was measured after that review, where the runs were made on its tree before its reports.
- This plan said that the binding catches the panic of an Engine function that a finalizer of the error values calls at the drop of the VM, which holds for `json.decode`, the one function that the twenty-fifth review ran: other functions run to their end, panic out of the drop, or end the process with a signal, on `af336702` too, and a finalizer that reads `prose` can stop a block on a lock, with no loop, as the entry of the twentieth review now tells.
- No test failed with each of six places of the code changed, and for a seventh one test failed in about six runs of ten, by the order that the seed of a VM gives a table: a userdata alone taken for no fault in the walk that names one; a view that leads back to itself refused; nothing spent for the views and the modes of a table that the conversion does not read, in each of the two walks; a value at the top that is no table, a view of a record, taken for one that the conversion does not read; one byte less spent for a view of a record than its form holds; and, the seventh, whether a value holds a view taken from the table that a walk reads last.
  "Tests" tells of the cases that now fail for them, each in every run.

A twenty-seventh review of the whole change found no fault in what the code does, one doc comment of the code that gave a false reason, counts and sentences of this plan that its own runs and the logs do not bear out, and ten places of the code that no test failed for:

- The doc comment of the function that reads a metamethod for the replacements said that a value which is no table, userdata, or string has no metatable in a section VM, where the failure of a Rust callback has one, with a `__tostring`.
  No result goes by it, since the one caller that asks for a `__tostring` takes a failure first, and the comment now says so.
- No test failed with a sort that asks a list which is no table for no `__index` or for no `__newindex`, or with a join that asks it for no `__index`.
- No test failed with nothing spent for a view of a record that nests too deep in the walk that names a fault, with a userdata or a thread that is a key refused in the words of the binding, with the names of a list that the conversion reads left out of the bytes that a walk counts, in each of the two walks, or with the whole of a name written into the place of a refused value; with the first of those changes, and with the second for a userdata, one value had two results among VMs.
- No test failed with a userdata that the conversion does not read named as the fault: the case of the twenty-sixth review holds a userdata that it reads.
  "Tests" tells of the cases that now fail for those ten places.
- The case of the twenty-sixth review for the bytes of a view of a record was in the commit of the bytes of a record, two commits after the code that it holds, since that commit brought the limit of a test into its file; it is in the commit of the conversion now, with that import.
- The entry of the twentieth review gave 31 and 36 finalizers as run to their end at the drop of the VM, where the logs tell only that the drop returned with no panic: 25 and 30 ran to their end, and 6 on each tree failed with an error that Lua drops.
  It gave 3 on each tree as left by a panic and 10 and 13 as ended by a signal, and "Out of scope" the 10 and 13, where that split goes by the run and by the build, and what every run has is that the drop does not return for 13 and for 16.
- "Known" gave `string.rep('x', 400000)` alone as run in each of 100 VMs at each limit from 522,265 to 522,312, where the logs have 100 VMs at 19 of those 48 limits and 40 at three more; that review's own run of the block in a VM with no tools and no models, whose edges lie 4,226 bytes lower, has each of 100 VMs at each of the 48 limits of that band.
- "Known" gave the windows of `string.byte`, of the table of six names, and of the list in `var` with no word of their VM, which has no tools and no models, between sentences of a VM that has them.
- The entry of the twenty-fifth review still said that "Known" gives the widest windows, and the entry of the twentieth named the reviews that measured the window short of one.
- The page and this plan had the clause on a block that keeps its data under names behind the words that it does not belong to; it stands behind "a block" now.
- The last bullet of the message of the commit of the pages named `not enough memory` alone as the failure of a block near its limit; it names the words of a function of Lua's library too now.
- That review's runs on this change gave a window for [#64](https://github.com/cppalliance/runvil-harness/issues/64), where this plan had named none, and more functions, as "Out of scope" now tells.

A twenty-eighth review of the whole change, which read it after pull request #78 was merged as `79515462`, found no fault in the code, six places of the conversion that no test failed for, and comments of two tests and sentences of this plan that were not exact:

- No test failed with the values of a view of a record that the conversion does not read left out of the count, in each of the two walks; with the largest item of a list taken for the item that the walk met last; with an integer key below 0 counted as an item of a list; with a table that holds a view under a name copied with no list marker; with no item of a marked table read; or with a gap of a table named before its entries are walked.
  With the first and with the second of those changes one value had two results among VMs.
- The case of the twenty-seventh review for a view that nests too deep held the bytes of such a view and not its values.
  "Tests" tells of the cases that now fail for those places.
- The comment of the three cases of a list that is no table gave the print of a string as the reason why they put the `__index` of strings back, where the reason is a method call of the comparison, and said of three cases what two do.
- The comment of the case of a view that nests too deep, and "Tests", gave 126 tables above the view, where the view is in a list under 126 tables, and "Tests" gave the record 4,096 bytes of text, where the conversion counts 4,111.
- "Known" gave the limits of `string.rep('x', 400000)` alone, and two counts of heaps in front of them, with no word of their VM, behind two sentences of a VM with no tools and no models: they are of the twenty-sixth review's probe VM, which has tools and models.
- "Verification" left the commit of the bytes of a record out of the commits that the twenty-seventh review's fixes change.
- The entry of the twenty-seventh review said that "Out of scope" gave 3 finalizers on each tree as left by a panic, which the entry of the twentieth review alone gave, and that this plan had a window for [#64](https://github.com/cppalliance/runvil-harness/issues/64), where it had named none; the entry of the twentieth review said "that review" twice behind a sentence that names two.
- "The rule" left the `markdown` functions out of its list of the Engine functions that refuse a weak table, which "What this changes for an author" and the page name.

## The rule

- **The author's code under a replacement.** `tostring`, `string.format`, `table.concat`, and `table.sort` run a metamethod or a comparison function with no protected call of their own around it.
  A failure of that code reaches the handler of the author's `xpcall`, and the Engine's own, where it is raised, with the frames of that code in place and its variables open.
  What Lua itself refuses, a `__tostring` that cannot be called, a list that cannot be read or written, two values with no order, Lua refuses in the replacement, in stock Lua's text with `?:?: ` in front, which the rule on the position of an Engine chunk takes off.
  A `__len` or a `__lt` that cannot be called is the one refusal that the Engine raises itself, in stock Lua's text with no position, after it has asked whether Lua can call the metamethod.
  A stock function runs under `pcall` only over values whose metamethods it does not use.
  Of the failures of such a call, a replacement takes only the one that Lua raised in the stock function for its own refusal, and raises any other, such as the abort of a cancelled run, as it is.
  To the author's code a replacement is one frame with no position, as the stock function is: `error(text, 2)` there puts nothing in front of the text, and `error(text, 3)` the position of the author's call.
- **The position of an Engine chunk.** A failure text that starts with the position of a chunk of the Engine, `crates/runvil-internal/lua/src/<file>:<line>: `, or with `?:?: `, which Lua writes for a function with no debug info, loses that start.
  The rule applies where a failure leaves the crate, in the failure of a block and of a Pack prelude, and where the Engine's `pcall` or `xpcall` hands a caught string to the author's code.
  So a stack overflow reads `stack overflow` wherever Lua raises it, with the author's position in front when Lua raises it in the author's function.
  Where Lua raises it inside a protected call that a capture makes, the caught failure is an error value, which "Known" states.
  The Engine's `pcall` and `xpcall` are Lua functions around the stock ones, and a refusal that the stock one raised would name a line of their chunk, which the rule takes off, and the variable of that chunk the stock one is called through.
  So each refuses its own arguments before it calls the stock one, in stock Lua's text and at the author's call, as the replacement of `tostring` does: no argument to `pcall`, and a handler of `xpcall` that is no function, with `no value` for one that is missing.
  Every chunk of the Engine that is loaded as text has a name under that opening, of at most 59 bytes after its `@`, which is the longest name that Lua writes whole.
- **The name in an argument error.** An argument error of `tostring`, `string.format`, `table.concat`, `table.sort`, `math.randomseed`, `pcall`, `xpcall`, `setmetatable`, and `getmetatable` names the function as the author's call is written, as stock Lua does.
  That is the variable or the field of the call, `for iterator` in a generic `for`, and the name in the library, as in `table.sort`, or the global, as in `pcall`, where no Lua code makes the call.
  A call written `value:name(...)` leaves the value out of the count, and a refusal of the value itself reads `calling 'name' on bad self`.
  One capture, `argument_error`, makes the text for all nine, from what Lua's stack has of the call.
  A replacement that runs a metamethod is no Lua code to that rule, as the C function it stands in for is none: a replacement that is that metamethod is named by the library, as in `string.format`.
  The guard of the globals stands in for no stock function, so a replacement that it runs for a handler that is a table is named by the event, `index` or `newindex`, as the author's read or write names it in stock Lua.
  A function of Lua's library that the Engine did not replace writes its own argument error, and reads the name of its call from the code that called it.
  Where a replacement runs one as the `__index`, the `__newindex`, the `__len`, or the `__lt` of a value, that code is the replacement, a Lua function at an operator, so the name is the event, as in `'index'`, where stock Lua has a C function there and names the library, as in `'string.rep'`; "Known" states it.
  A tail call and a call through a `__call` metamethod read otherwise than in stock Lua, and "Known" states each call that does.
- **The name of a function that no Lua code calls by name.** Where C code or an Engine chunk makes a call, the argument error of a stock function and a traceback take the name of the called function from a search of the globals and the libraries, and the Engine gives that search copies of them, made when the VM is hardened, with each global function that the Engine installs after that under its name.
  So a stock function has its stock name there in every run, whatever other global or field a block holds it under, as in `bad argument #1 to 'string.upper' (string expected, got no value)` for `pcall(up)` after `up = string.upper`, and `jump` given to `table.sort` reads `function 'jump'` in a traceback.
  A function that a block or a Pack prelude makes a global has no name in that search: an argument error names it `?`, and a traceback gives a Lua function as `function <file:line>`, with the line that defines it, and a C function as `?`.
  A call that Lua code makes is named by that code, as in stock Lua.
  The code has no name for a Lua function that a `return` calls as its whole, or for a function that it calls as a value with no name, so a traceback takes the name of each from the search too.
- **A failure that Lua raises in the guard of the globals.** The chunk of the guard has no debug info, as the chunk of the replacements has none.
  So a handler of the author's that Lua cannot index fails in Lua's words, with no variable of the guard after them and `?:?: ` in front, which the rule on the position of an Engine chunk takes off.
- **A memory error under a replacement.** `install` takes the metatable of strings from the VM once, while the VM is new and far below its limit, keeps it with the names of the events that the captures read, and hands it to the chunk of the replacements.
  A Rust capture reads a field of it by a name that is a Lua string already, a raw read that makes no Lua value, so Lua has no memory error to raise in it.
  The function that names the type of a refused argument is made there too, once, and the chunk of `pcall` and `xpcall`, which is installed under the run's limit, takes that one from the registry, so nothing takes that metatable or makes those names again.
- **A VM that does not fit its memory limit.** A new VM holds 64 Lua values at once and lets go of them while it is far below its limit, which takes the stack that `mlua` keeps such values in to 68 slots.
  The build of a VM holds 32 values at once, and one more for each table inside `args` and `var`.
  So with 36 such tables or fewer and no Pack prelude the stack does not grow under the run's limit, and a build that the limit refuses fails with `not enough memory`.
  A Pack prelude is code, and what it holds counts too.
  The install of the preludes holds 22 values at once, one more for each table that a prelude has made a global, one more for each Pack before the one that loads, until the collector frees its environment, and what the Engine functions hold that a prelude calls while it loads.
  With one Pack whose prelude defines functions and tables alone, that is 46 tables or fewer inside `args`, inside `var`, and among the globals of the prelude.
  Past those counts the stack grows under the limit, as it does on `22a0992f` from 11 tables and from 19, and "Known" states every holder of a slot and what follows.
- **A capture under a nest of metamethods.** A capture of the replacements makes no protected call and no Lua string while it takes a value and refuses nothing, as the C function it stands in for makes none.
  So a `__len`, a `__lt`, an `__index`, or a `__newindex` that calls the replacement again fails with Lua's own `C stack overflow`, a string with no position, at 195 or 196 levels, as in stock Lua, which has 194 to 196 by the calls around the nest.
  On `22a0992f` that nest fails at 97 or 98 levels, with the author's position in front of the text or with none.
  A capture still makes a string to refuse, to read the metatable of a userdata, and to print a Rust callback's failure or a value whose `__name` has a zero byte in it; "Known" states what follows.
  `tostring` and `%s` read the `__tostring` of a string from the table in Lua, by a raw read, which makes no value and calls nothing of the Engine.
  No code of a section VM can put another metatable in its place, and a field that a block sets in it is a field of the same table.
- **A weak table in every reader.** Since the first plan, `pairs`, `next`, `tasks.fanout`, and the install of a Pack prelude refuse a table whose metatable has a `__mode` string with `k` or `v` in it.
  So does every other Engine function that reads the entries of a table: `json.encode`, for its value with the placeholder `"[weak table]"` in debug mode and for its options, a write to `var`, `tools.offer` for its array, `tools.adhoc` for its attributes and its parameters, `models.use` for its options, the `markdown` functions for a list of blocks and for a block, and the conversion of a table to data.
  The other `tasks` functions refuse a weak set of tasks, a weak Task handle, and a weak table of options, in their own name and before each read of the table, and a view that leads to a weak table and a table under a weak metatable with them.
  No function of a chunk of the Engine reads a global when it is called: each chunk takes the globals it uses as locals when it loads, before any block runs.
  The chunk of `require` loads after the Pack preludes.
  `require` refuses a weak `tasks` table at the load of a library, before it copies the fields of that table for the library, as in `require gives a library a copy of the tasks table, which must not be a weak table, ...`.
  A prelude can set a field of each library table it shares with the VM, `string`, `table`, `math`, `utf8`, `tools`, `store`, and `json`, and no global that the Engine has set, so the chunk takes no function of a library.
  The read that tells whether a block reassigned `var` is a raw read of the globals, so no `__index` of the author's answers for it.
  The chunk of the `__concat` of an error value loads when the VM is made, where it loaded at the VM's first failure.
  So a global that a block replaces puts none of the author's code inside a `tasks` function, between the check of a table and the read of it, or inside the join of an error value.
  `ipairs` and the functions of `table` read a table by its indices, as `t[i]` in a block does, and take a weak one.
- **A table under a weak metatable.** Every read through a view refuses a table whose metatable is a weak table, with words of its own, before it asks that metatable for a field, and `tools.offer` refuses one as its array.
  A metatable is a weak table here when its own metatable gives it weak values: a `__mode` that is a string with a `v` in it before its first zero byte.
  Weak keys alone do not count: a metatable is read by the names of its fields, which are strings, and the collector takes no entry with a string key out of a table whose keys alone are weak, so such a metatable holds the same fields in every run.
  `json.encode` writes the placeholder `"[weak metatable]"` for one in debug mode.
- **A read by key that looks into a weak table.** Lua reads `t[k]` from `t`, from the `__index` of the metatable of `t` when `t` lacks the field, from the `__index` of that table's metatable when it lacks the field too, and so on (`luaV_finishget` in `lvm.c`).
  Where the Engine reads one field of a table of the author's that way, or has Lua read it, it refuses a table with weak values that the read looks into past the table given, and a table past it that lacks the field under a weak metatable, which the read then asks for its `__index`, as in `tasks.spawn opts must not be a table whose __index leads to a weak table, ...`.
  A table past the table given with weak keys alone is read: the key of the read is a string or a number, and the collector takes no entry with such a key out of that table.
  The table given is asked what every table handed to the Engine is asked: it is refused for weak keys or weak values, and under a weak metatable.
  A view past it is a table on the way as any other, and so is the table behind the view: the check of one field reads through no view.
  The reads are an option of a `tasks` function, the `task` of a handle, a member of a set, an entry that the array of `tools.offer` lacks and its `__len` counts, the global of `{{ name }}` in prose that the globals lack, and the `compactors.fail` and the `sys.taskid` of `models.loop`.
  The Engine follows the read with no call into Lua: through a table that lacks the field to the `__index` of its metatable, and through an `__index` that is a string to the `__index` of the metatable of strings, which a block can set.
  It ends at a table that holds the field, at a metatable with no `__index`, and at a function, which is the author's code.
  A table past the table given that holds the field is read whatever its metatable is, since Lua asks that metatable for nothing.
  One function is not: the `__index` of the globals is the Engine's guard, which reads a global that the globals lack from the `__index` of the metatable that the author gave them, as Lua reads a field.
  So at the globals the check goes on into that `__index`, for a read that is written for the globals and for one that comes to them on its way.
  There it ends at `args`, `prose`, and `messages`, which the guard answers itself, at globals with no metatable of the author's, and at an `__index` of the author's that is a function or is not set, and it refuses an author's metatable that is a weak table.
  The guard makes a read of its own, so the check goes as far again, the author's `__index` and 2000 values past it, and it ends where it comes to the globals a second time, where Lua's read fails with `C stack overflow`.
  It goes as far as Lua does: Lua looks for the field in at most 2000 values past the table the read is written for, asks the last of them for no `__index`, and raises `'__index' chain too long; possible loop` there.
  So the check tests that last value for a weak table and asks nothing of its metatable: it does not go on through the guard when that value is the globals, or into the metatable of strings when it is a string.
  The way ends too where it comes to a table or a string a second time: every value from there on is one that the check has asked, and Lua's read goes round them until it raises that error.
  The check comes before each such read, with none of the author's code between the two.
  The bytes of `__mode` that it scans, of the scan of the author's metatable of the globals too, count against a budget of the VM's memory limit, with those of the views, and each table on the way of the read counts as one value of the same budget, which has as many values as one eighth of that limit in bytes: the budget of the array of an offer, one for the placeholders of one `prose`, and one for each check of a `tasks` function and of `models.loop`.
  Past the values the read is refused, as in `tools.offer takes an array, got a table whose __index chain is followed through more than 8388608 tables: one call follows at most 8388608`.
- **The Engine compares by identity.** The read that tells whether a block reassigned `var` compares the global with the Engine's table as `rawequal` does, so a table in its place is a reassignment whatever its `__eq` returns.
  `require` marks a load under way with a function, where the mark was a table: Lua calls an `__eq` for two tables or for two userdata alone, so `==` with the mark runs no code of a table that a library returned.
- **The bytes of `__mode` are counted.** The test of a weak table reads a `__mode` up to its first `k`, `v`, or zero byte, and its caller counts the bytes read as text against the budget of the conversion.
  `pairs`, `next`, `tasks.fanout`, and `tools.offer` have a budget for these bytes alone, the VM's memory limit in bytes for one call, and so has the check that a `tasks` function makes of one table.
  Past the budget a conversion is too large, and those refuse the table with the bytes of `__mode` that the call came to and the most that one call scans, as in `'pairs' does not walk a table with 5242880 bytes of __mode to scan: one call scans at most 4194304 bytes`.
  `json.encode`, a write to `var`, and the `markdown` functions stop at the first fault of their walk, so they say too large only when the walk meets no other fault before the budget ends.
  The conversion of a table to data and the short form of `tools.adhoc` say too large whatever else is wrong.
- **A cancel ends an Engine function at a metatable.** The hook that reads the cancel flag runs between two instructions of Lua, so it does not run inside an Engine function that is Rust code.
  The Engine reads the flag itself before each read of a `__mode`, a `__metatable`, or an `__index` of a metatable, and a set flag ends the function with the error of the hook.
  The Engine's `pcall` and `xpcall` raise that error again, as they do for the hook, and the run ends as canceled.
  So a call that reads many tables ends at the next table with a metatable that it comes to: a walk of a value, the checks of one `tools.offer`, of one `prose`, and of a `tasks` function, `pairs`, and `next`.
  A conversion to data hands the value that it walked to the Lua binding, whose own pass makes the data: that pass asks no metatable for a field and reads no flag, so a cancel that comes during it waits for its end.
  A block that builds tables to make those reads slow makes its own run slow, as an endless loop does, and the caller can still end the run.
- **The keyed members of a collection.** `tasks.fanout` lists the keyed members of a collection in the order of `pairs`: whole numbers from 1 up, then booleans, then the other numbers, then strings.
  So the arms of a collection come as a `pairs` loop over it meets its keys.
  The first plan listed them as `json.encode` visits keys: booleans, then every number by its value, then strings.
- **The array of an offer.** A table with a `__len` is an array of as many entries as `__len` gives, each read through `__index`.
  Any other table is an array of the entries it holds itself from 1 to the first it lacks, counted by `listed`, and its `__index` has no part in the read.
  `#t` has no part either way, so a table with a gap is refused for the same key in every run.
  The array is tested for a weak table, and for a weak metatable, before its first read, after the call of its `__len`, and after each read of an entry that the table itself lacks, which goes through its `__index`.
  The first plan ended the array at the first nil that the read met, and left to `#t` a table with no `__len` whose `__index` gives a value at a gap.
  An array that is a view, such as a table global of a Pack prelude, is the table behind the view, as every other reader of a view reads one: its entries are those that table holds itself from 1 to the first it lacks, and neither the `__len` nor the `__index` of the view is asked.
  The `__len` of a view that the Engine made gives `#t` of the table behind it, which is the length that this rule does not take.
- **The key that `next` goes on from.** `next` refuses a NaN as the key to go on from, as it refuses a key that a walk has no place for.
  No table holds a NaN key, so there is no key after one, and the order of keys would place a NaN by its sign, which is the processor's.
- **A table that becomes data.** `data_of` makes every conversion of a Lua value to data: the arguments of `tools.call`, the `item` of a spawn and of a fanout member, a field of a message, and a global in prose.
  It refuses a table that the conversion reads and that has a gap in its list, is weak, or sits more than 127 tables deep.
  A list has a gap when its positive integer keys are not 1 to their largest, so the test needs no length.
  The refusal names the place, as in `value.rows is missing list item [4]`.
  Of several entries of one table to refuse, a second walk finds the one whose key comes first, and gives it `mlua`'s own text for that entry alone.
  The conversion reads the items of a list and no other entry of that table, so what another key of a list holds is left out, as before, and is not checked.
  A key that is a table, a function, a userdata, or a thread is refused in the Engine's own words, which say its type and no more: `value.rows has a table key; object keys must be strings`.
  Both walks count the bytes of every string that they visit before they read one, keys included, so a value that holds more text than the VM's memory limit in the tables that they go into is too large, whether or not anything else is wrong with it.
  They go into no weak table, no table under a metatable with weak values, no view that leads to either, no table nested more than 127 deep, and no key that is a table or a view of a record, so what one of those holds is not counted.
  Every string key is a name: the conversion reads a table through `plain_json.rs`, which has no key of its own.
- **A key of JSON text is a name.** `json.decode`, `json.decode_lines`, and the parse of a tool's structured output read every key of an object as a name, through the same reader.
- **A record nests as data does.** The parse of a record refuses one whose JSON form nests more than 127 deep, with the record's own object and the arrays and objects around a field's value counted.
  A builder checks each field by itself first, so a `meta` 127 deep passed that check and made a record 128 deep, a view of which no `append` took.
- **A record holds what one conversion spends.** The parse of a record refuses one whose JSON form holds more values than the budget of one conversion on the VM, with the record's own object and its `role` counted.
  It refuses one that holds more bytes of text than that budget has, with the keys of its objects counted, as in `messages[3] holds 1048577 bytes of text as JSON; the limit is 1048576 bytes`.
- **A quoted key or name.** A path, and a refusal of `tools.adhoc`, quotes at most the first 64 bytes of a key, a name, or a type, cut at a character boundary, and gives the length of a longer one: `kkk... (1000 bytes)`.
  The quote ends in front of the last byte, among the 62nd to the 65th, that does not continue a character, so it holds 61 to 64 bytes and cuts no character of UTF-8.
  Where each of those four bytes continues a character, which is no UTF-8, it holds 64.
  A byte of the quote that is not UTF-8 reads U+FFFD, and the length is that of the author's bytes.
  A quoted text is then at most 384 bytes and the note of its length, since `tools.adhoc` writes a control byte as up to six characters, and a path has at most 127 of them.
  A path of `var` quotes a key the same way, in a refusal and in the path that the guard of a table keeps.
- **The fields of a raised error table.** A field is an entry whose key is a UTF-8 string and whose value is a UTF-8 string or an integer.
  The read asks the table for the facts of its code, each by its name, and reads no other entry, where it walked the table and failed at the first entry that is no field.
  A code has at most five such facts, so the read makes at most nine copies of strings, each of a field of the table, and holds at most seven of them at once: the message twice, the `code`, a `task` or a `reason`, and the facts.
  That is at most seven times the VM's memory limit on the Rust heap, 448 MiB at the default, by reckoning, for every code but `tasks_live`.
  The fact of that code is one string for each id of the `tasks` field, as on `master`, and Lua code can write `code` and `tasks` on an error table that it caught: an id of one byte and its separator are three bytes of the field and about 48 bytes on the Rust heap, so a field of 60 MiB is about 1 GiB there, by reckoning; "Known" has it.
  Nothing of the read follows the order of Lua's own walk.
- **The text of a failure.** The message of a raised error table and the traceback of a failure read with U+FFFD for each part that is not UTF-8, as the text of a raised string does on `22a0992f`.
  A `kind` that is not UTF-8 is the kind of no error: the table then fails the block as a raised value, which prints as its `message`.
- **The depth of `var`.** A write to `var` counts the levels of the value from the level of the table it writes to, with `var` itself as level 1.
  So the whole of `var` nests at most 127 deep, whether one write made the levels or one write for each, and its JSON text reads back.
  A table of `var` keeps the step to it from the table that holds it, and a path is written only for a refusal, so a write that is taken costs the same at every depth.
- **A key of `var`.** A write to `var` under a string key that is not UTF-8 is refused where it is made, in the words of the conversion for such a key: `var.t.<key> is not valid UTF-8`.

## What this changes for an author

- A waiting call such as `tools.call` works inside a `__tostring`, a `__len`, and a `__lt` that `tostring`, `string.format`, `table.concat`, or `table.sort` runs, inside the `__index` of a list that `table.concat` joins, and inside the `__index` and the `__newindex` of a sorted list.
- `table.sort` takes a table or a value with the `__index`, `__newindex`, and `__len` metamethods, as stock Lua does, so `table.sort(messages)` fails at the comparison of two records or at the write, as on `bdcadfbb`.
  The sort of the first plan took a table only.
- `table.sort` of a table whose `__len` cannot be called fails with `attempt to call a boolean value`, which is stock Lua's text, where the sort of the first plan added `(metamethod 'len')` to it.
  A `__lt` that Lua cannot call fails the sort in stock Lua's text too, and so does such a `__len` under `table.concat`: `table.sort({ setmetatable({}, { __lt = 5 }), {} })` fails with `attempt to call a number value`, where `50fd7841` added `(metamethod 'lt')`, and `table.concat(setmetatable({}, { __len = false }))` with `attempt to call a boolean value`, where it added `(metamethod 'len')`.
- `table.concat` takes a table or a value with `__index` and `__len`, takes integer bounds, and fails on the line of the call in stock Lua's text, where the wrapper on `bdcadfbb` read any value by index and put the position of its own chunk on a failure.
  A userdata with no `__tostring` joins as its name, where it joined with its address.
  It takes the length of the list at every join, as the stock function does, where the wrapper on `50fd7841` took it only with no last bound: with a `__len` that gives a string that is no number, `table.concat(list, '-', 2, 3)` fails with `object length is not an integer`, and with a `__len` that raises, `table.concat(list, '-', 3, 2)` fails, where the wrapper gave `b-c` and the empty string.
  A `__len` that gives a number with a fraction fails a join with no bounds too: `table.concat(setmetatable({ 3, 1, 2 }, { __len = function() return 2.5 end }), ',')` fails with `object length is not an integer`, where the wrapper gave `3,1`.
  An item that is a table or a userdata joins by the `__tostring` that `tostring` prints it by: a table whose metatable has a `__metatable` field joins by its `__tostring`, where the wrapper refused it, and a table whose `__tostring` is only in a table behind the `__index` of its metatable is refused with `invalid value (table) at index 2 in table for 'concat'`, where the wrapper joined it as the word `table`.
- An argument error names a refused argument by the `__name` of its metatable, as stock Lua does, and a light userdata as one: `table.sort({ 2, 1 }, setmetatable({}, { __name = 'Comparator' }))` reads `function expected, got Comparator`, where `50fd7841` reads `got table`, and `table.sort(json.null)` reads `table expected, got light userdata`, where it reads `got userdata`.
- A failure that the author's code raises under a replacement has no position of the replacement in front: a comparison function with `error('boom', 2)` gives `boom`, as under the stock sort, where `50fd7841` gives `crates/runvil-internal/lua/src/__impl_stdlib.lua:315: boom`.
- A failure that a metamethod raises under a replacement with no position in its value fails the block on the line that raised it, as in stock Lua, where `50fd7841` gives the line of the author's call: with `local v = setmetatable({}, { __tostring = function() error('boom', 0) end })` on line 1 and `return (string.format('%d %s', 1, v))` on line 2, the block fails on line 1, where it failed on line 2.
- `error` counts its levels from a metamethod as under the stock function, with the replacement as one level that has no position.
  Under a `pcall`, `error('boom', 2)` in a `__len` or an `__index` of a joined list, or in a `__len`, an `__index`, a `__newindex`, or a `__lt` under a sort, gives `boom`, where `50fd7841` gives the text with the position of the author's call in front.
  `error('boom', 3)` in a `__len`, an `__index`, or a `__newindex` gives the text with the position of the author's call in front, where `50fd7841` gives `boom`.
- A comparison that Lua refuses in a sort has no position in a caught text, as under the stock sort: `pcall(function() table.sort({ 1, 'x' }) end)` gives `attempt to compare string with number`, where `50fd7841` gives `[string "line 1"]:1: attempt to compare string with number`.
- A read or a write that Lua refuses under a join or a sort has no position in a caught text either, as under the stock function: `pcall(function() return (table.concat(setmetatable({}, { __len = function() return 1 end, __index = 5 }))) end)` gives `attempt to index a number value`, where `50fd7841` gives `[string "line 1"]:1: attempt to index a number value`.
- The handler of an author's `xpcall` runs where a metamethod under a replacement raised, before a `<close>` variable of that metamethod is closed, as in stock Lua: a handler that reads whether such a variable of a failing `__tostring` under `tostring`, or of a failing `__lt` under a sort, is closed finds it open, where on `50fd7841` it finds it closed.
- A `__tostring` that prints its own value, or a comparison function that sorts, fails with `stack overflow` at the default memory limit of 64 MiB, where stock Lua fails with `C stack overflow` within its limit of 200 C calls.
  In the runs made on the last tree, at load averages of 4 to 15, the nests through `tostring`, `string.format`, `table.concat`, and `table.sort` took 0.09 s to 0.31 s in a debug build and 0.03 s to 0.05 s in a release build.
  The nest through `table.concat` took 1.7 s to 3.4 s and 1.5 s to 3.5 s until the eleventh review, by the form of the `__tostring` and by up to a second from one run to the next.
  Under a smaller limit the nest can fill the heap before the stack, and it then fails with `not enough memory`: at 16 MiB or less through each of the four, at 24 MiB through all but a `__tostring` that returns the call of `tostring` or of `table.concat`, and at 32 MiB and 48 MiB through `string.format`.
  A `__tostring` that keeps the result of `tostring` or of `table.concat` in a local and returns it fails with `not enough memory` at 24 MiB too.
  The text has the author's position in front or none.
  On `22a0992f` the three nests through a `__tostring` failed with `C stack overflow`, at 98 levels through `tostring`, at 97 through `string.format`, and at 65 through `table.concat`, and the comparison function that sorts with `stack overflow`, as here.
- An error text that starts with `?:?: `, or with `crates/runvil-internal/lua/src/`, a file name, a line number, and `: `, loses that start: `error('?:?: boom', 0)` reads `boom`.
  `pcall(function() error('boom', 3) end)` gives `boom`, where it gave `crates/runvil-internal/lua/src/__impl_coro.lua:91: boom` and stock Lua names the line of the `pcall`.
- `tasks.fanout` over `{ [7] = 'x', [false] = 'y', [2.5] = 'z' }` spawns the arm of the key 7 first, where it spawned it last: a whole-number key from 1 up comes before a boolean and before every other number.
- `tools.offer` of a table with a gap, no `__len`, and an `__index` that gives a value at the gap raises an error for the first key past the gap, where one run accepted the table and another refused it.
- `tools.offer` of a table global of a Pack prelude, or of any other view, takes the entries that the table behind the view holds itself.
  A table with a gap there raises an error for the first key past the gap in every run, where one run recorded the offer and another refused it, and a weak table there raises the error of a weak table, where it was read as the collector had left it.
- `next(t, 0/0)` raises `'next' got NaN as the key to go on from: no table holds a NaN key`, where it returned the key after the place that the sign of the NaN has in the order of keys.
- A list with a gap in the arguments of `tools.call`, the `item` of a spawn, a field of a message, or a global in prose raises an error that names the missing item, where the list became three items in one run and five in another.
  `{ [2] = 'b' }` and `{ a = 1, [5] = 2 }` raise `value is missing list item [1]`, where the conversion refused the integer key in its own words.
- A value nested more than 127 tables deep raises an error in those four places, where a value some thousands deep ended the process.
- A weak table raises an error in `json.encode`, a write to `var`, `tools.offer`, `tools.adhoc`, `models.use`, the `markdown` functions, and those four places, where each read what the collector had left.
  An empty weak table with `__index` and `__metatable` raises it too, where it was read as a view.
  A view that leads to a weak table raises it wherever the Engine reads through a view: in `json.encode` for its value, a write to `var`, the `markdown` functions, `pairs`, `next`, `tasks.fanout`, the options of the other `tasks` functions, and those four places.
  The attributes and the parameters of `tools.adhoc` are read through a view since `cc55a351`, so a view that leads to a weak table raises it there too, as `tools.adhoc: the attributes are` and `tools.adhoc: parameters are` with the reason.
  `models.use` and the options of `json.encode` read the entries of the table itself, so such a view is an empty table to them, as before.
  `tools.offer` reads an array that is a view as the table behind it, so a view that leads to a weak table raises the error there too, where the view was an empty array.
- A table with a key that is a table, a function, a userdata, or a thread raises `value has a table key; object keys must be strings` in those four places, with the key's type in it, where the error was `mlua`'s, which for a table and a userdata follows what the key holds.
- A key or a name longer than 64 bytes appears in a path or in a refusal of `tools.adhoc` as its first 61 to 64 bytes, to the end of a character, and the length of its bytes, where it appeared whole.
- Of several unknown keys of the attributes of `tools.adhoc`, the error names the first in the shared order of keys, where it named the first by its text.
- A raised error table with a key that is no string, or with a field, a `kind`, or a `message` that is not UTF-8, fails the block with its `message`, where the block failed with `mlua`'s text for that entry.
- A failure under a function that a table holds under a key that is not UTF-8 fails the block with its own message and line, where the block failed with `mlua`'s text for the traceback and no line.
  `tasks.spawn('S', { ['\xff'] = 1 })` reads `tasks.spawn: unknown key "\u{fffd}"; accepted keys are args, item, index`, with the character U+FFFD written here as Rust writes it.
- A value whose strings, keys included and each counted every time it occurs, hold more bytes than the VM's memory limit raises `the value is too large to convert`, where a value with a fault named the fault and a value with none converted.
  The strings inside a weak table, a table under a metatable with weak values, a view that leads to either, or a table nested more than 127 deep are not counted, since the conversion does not look into any of those, and nothing of a key that is a table or a view of a record is counted: the binding copies the record of a key that is a view, and copies it twice, to tell that the key is no string, before it refuses the key, one record for a conversion, as the binding of `50fd7841` does by its code, which is the same.
  The text of a view of a record that is a value is counted once and copied twice, by the form that the view gives of its record and by the binding's own copy of that form, as on `50fd7841`: the nineteenth review counted 16.00 MiB allocated for a record of 8 MiB of text, as a value and as a refused key, with an allocator that counts what one conversion allocates.
- A section whose VM does not fit its memory limit fails with `not enough memory` when `args` and `var` hold 36 tables or fewer inside them and no Pack has a prelude, where the build panicked in `mlua` at some limits from 11 tables.
  With one Pack whose prelude defines functions and tables alone, the count is 46 with the table globals of the prelude, where it was 18.
  Each further Pack, and each Engine function that a prelude calls while it loads, takes from that count, as "Known" states.
  A section VM takes 528 bytes more of its limit for that.
- The key `$serde_json::private::RawValue` is a name like any other in a table that becomes data, in `var`, in `json.decode` and `json.decode_lines`, and in a tool's structured output, where the text under it was read as JSON.
- A write that would put a table of `var` more than 127 levels deep, `var` itself counted, raises an error that names the table and ends `is nested more than 127 levels deep`, where a write for each level nested `var` to any depth.
  On `cc55a351` the write is refused too, and the error names the key written, where this change names the table inside the value that is too deep.
  One write of a value 127 tables deep raises it too, where the value was stored and the JSON text of `var` no longer read back: a value under a field of `var` nests at most 126 tables deep, one fewer than `json.encode` takes.
- A write to `var`, or to a table in it, under a string key that is not UTF-8 raises an error that ends `is not valid UTF-8`, where the write passed and the read-back of `var` at the end of the section failed.
- A write to `var` that is taken costs the same under 120 tables as at the top of `var`: a block that writes 1,000,000 integers to a list takes about 0.28 s in a release build, where it took about 0.51 s at the top and about 1.15 s under the tables.
- A block that replaces the global `error`, `ipairs`, `select`, `tostring`, or `type` no longer has its function called by a `tasks` function, by `models.infer`, by `xpcall`, or by the failure of a call that waits.
  `refused .. text`, where `refused` is an error value, gives the message and the text whatever a block put in place of `tostring`, where a `tostring` replaced before the VM's first failure was called for both sides.
- A block that sets the `var` global to nil has reassigned it, whatever an `__index` that the block gave the globals returns for `var`: the next `call`, `tasks.spawn`, `tasks.fanout`, or read-back raises `` the `var` global was reassigned ``, where such an `__index` was called and its answer taken.
- A `require` cycle lists its libraries whatever a Pack prelude put in `table.concat`.
- `xpcall` with a handler that is no function raises `bad argument #2 to 'xpcall' (function expected, got number)`, and `got no value` for a handler that is missing, where it named `raw_xpcall` and said `got nil`.
  `pcall()` raises `bad argument #1 to 'pcall' (value expected)`, where it returned `false`.
  Each is stock Lua's text, and a `pcall` around the call catches it with the line of the call in front, as in stock Lua.
- An argument error names `tostring`, `string.format`, `table.concat`, `table.sort`, `math.randomseed`, `pcall`, `xpcall`, `setmetatable`, and `getmetatable` as the call is written, as stock Lua does.
  `local order = table.sort order(5)` raises `bad argument #1 to 'order' (table expected, got number)`, and `pcall(table.sort, 5)` gives `bad argument #1 to 'table.sort' (table expected, got number)`, where both named `sort`.
  `('%d'):format('x')` names argument 1, where it named argument 2, and `text:format()` on a table `text` reads `calling 'format' on bad self (string expected, got table)`.
- `setmetatable(_G, { __index = 5 })` and then a read of an unset global raises `attempt to index a number value` on the line of the read, where the text had `(local 'handler')` after it.
  A `pcall` around the read catches the text with no position, where stock Lua has the line of the read in front.
- Under a `pcall`, a `__close` handler that runs while a failure passes through `tostring`, `string.format`, `table.concat`, or `table.sort` reads `?:?: ` in front of a refusal that Lua raised in one of them, as in `?:?: attempt to index a number value`; the `pcall` around it gives the text without that start.
  A handler reads the same start on a refusal that Lua raised in the guard of the globals.
- A weak set of tasks raises `tasks.join expects a set of tasks, got a weak table, ...`, and a weak Task handle raises `tasks.cancel expects a Task handle or task id, got a weak table, ...`, in the name of the function called, where each was read.
  A weak table of options raises `tasks.spawn opts must not be a weak table, ...`, where it raised `'pairs' does not walk a weak table, ...`, and where one with a `__pairs` of its own was read.
- Options, a Task handle, or a set of tasks whose `__index` leads to a weak table for the field that the call reads raise an error in the name of the call, as in `tasks.spawn opts must not be a table whose __index leads to a weak table, ...`, where the field was read as the collector had left it.
  A view is such a table: a handle or a set that is a view of a table with weak values raises that error, and one that is a view of a table with weak keys alone is read.
  `tools.offer` raises it for an entry that its array lacks and its `__len` counts, as in `tools.offer takes an array, got a table whose __index leads to a weak table, ...`.
  `models.loop` raises it for its reads of `compactors.fail` and `sys.taskid`, as in `models.loop reads compactors.fail, and compactors must not be a table whose __index leads to a weak table, ...`.
  A placeholder `{{ name }}` raises it for a global that the globals lack, with `` prose reads the unset global `name` through _G, which must not be a table whose __index leads to a weak table, ... `` after the words of a global that is not JSON data.
  A table that holds the field itself, and one whose `__index` is a function, are read as before.
  The globals are the one table whose `__index` function the check goes on past: options, a handle, a set, or an array whose `__index` is the globals, and the globals in the place of one, raise the same error when the `__index` that the author gave the globals leads to a weak table for the field, or when the metatable that the author gave them is a weak table.
- A builder refuses a record that holds more bytes of text than the VM's memory limit, the keys of its objects counted, as in `messages[3] holds 1048577 bytes of text as JSON; the limit is 1048576 bytes`, where the builder took the record and no `append` took a view of it.
- A table in the place of `var` with an `__eq` that returns true raises `` the `var` global was reassigned `` at the next `call`, `tasks.spawn`, `tasks.fanout`, or read-back, where the block went on and the chain it called got the `var` that the block had replaced.
  A library that returns a table with such an `__eq` comes back from its second `require`, where that call raised `require cycle:`.
- `refused .. value`, where `refused` is an error value and the `__tostring` of `value` calls `error('boom', 3)`, reads `boom`, where it read `crates/runvil-internal/lua/src/error_value.rs`, two numbers, and `boom`.
- A table that holds itself through a sealed table raises `recursive table detected` in those four places, where it became data that ended in an empty object, and a sealed table that only a function can read counts as a level of the 127.
- A view of a message record inside a value counts as the record's data in those four places: records that each hold a view of the one before raise an error at the one whose view would end more than 127 deep, where they nested to any depth, and the values and bytes of a record count once for each view of it.
- A builder refuses a record whose data nests more than 127 deep with the record's own object counted, as in `messages[37] is nested 128 levels deep as JSON; the limit is 127 levels`, where the builder took the record.
  A `meta` nests at most 126 deep, and the arguments of a tool call at most 124.
- A value of one large table that holds no string converts at the cost it had: a list of 4,000,000 integers took 290 ms to 293 ms in a release build, against 278 ms to 289 ms on `22a0992f`, over three runs of each.
  A review measured 302 ms to 308 ms against 289 ms to 304 ms.
  Both trees walk the value and then convert it.
  A value of many small tables costs 0.04 µs to 0.09 µs more for each table: over six rounds, `messages:user` of a list of ten lists of two integers took 6.7 µs to 7.1 µs against 6.0 µs to 6.2 µs, and of the same list from `json.decode` 8.4 µs to 8.8 µs against 7.8 µs to 8.1 µs, which is 5% to 16% more.
  At 0.09 µs that is 0.75 s for the 8,388,608 values of one walk at the default limit, by reckoning and not run.
  The cause was read from the code and not measured apart: the walk reads the length and the metatable of each table, to tell which entries the conversion reads, and counts the keys of its list, to tell a gap.
  Both walks also read the length of each string, a key or a value, to count its bytes.
  A review measured a list of 1,000,000 short strings at 244 ms to 267 ms against 214 ms to 229 ms on `a590ed58`, which is about 14% and about 30 ns for each string, and an object of five arguments at 5.5 µs to 5.9 µs against 5.0 µs to 5.1 µs for each call.
- `json.encode`, `pairs`, and `next` take 4% to 17% less time than on `22a0992f` for a table that has a metatable, in the four blocks measured over six rounds: a read through views makes the name of a metatable field once, where it made a Lua string of the name at each table.
  For a table with no metatable, `pairs` and `next` differ from `22a0992f` by less than their runs differ from each other, by the blocks under "What the build found".
  A value that is refused is walked once more, by the walk that names the fault: a table of 300,000 string keys with two functions among its values was refused in 74 ms to 126 ms, over four VMs, and in 144 ms in a review's one VM.
- `tools.offer` counts an array with no `__len` by one read for each entry, where it took `#t`: 78 ms for 4,000,000 integers and 128 ms for 4,000,000 strings in a release build, which are then refused for their count.
- The argument error of a stock function that no Lua code calls by name has the stock name in every run, as in `'string.upper'` after `up = string.upper`, where it had `up` in some runs and `string.upper` in the others.
  A traceback names such a call the same way, and it gives a Lua function of a block that a sort or a Rust function of the Engine calls as `function <file:line>`, where it gave a global that holds the function.
  It gives a Lua function of a block that a `return` calls as its whole, or that the code calls as a value with no name, the same way.
  A C function that is in no library of Lua and that a block holds in a global, such as the iterator that `ipairs` returns, is named `?` in its argument error and in a traceback, where that global named it.
- A stock function that is the message handler of an `xpcall` names itself by its place in the library, as in `'string.lower'`, where it named itself `handler` behind a position of an Engine file.
- An error string that is `userdata: (nil)` or `userdata: 0` and nothing more reads `error object is a userdata value` on Linux and on macOS.
- A nil that a block raises, as `error()` does, fails on the line of its raise, where it failed with no line.
- A block that builds a long string with `table.concat` or with a function of Lua's library that builds it in a buffer, or that grows Lua's stack by a deep recursion or by a call that returns many values, such as `table.unpack` of a long list, can fail under limits above the least limit that runs it, and near an edge of such a band of limits it can run in one run and fail in the next, with `not enough memory` or with the words of the function that asked for the stack, as on `50fd7841`.
  Which tree has the wider window goes by the block, by the call, and by what else the VM holds: the runs gave, among others, windows of 34,000, 38,000, and 40,000 bytes of the limit on this change and of 66,000 and 140,000 on `af336702`.
  A block had one outcome under each limit with its list in a local variable of its own, and two with the list under a name of a local table, as "Known" tells.

## Decided before the build

- An entry of "Left alone" in the first plan is closed here where the fix brings no fault of its own.
- The guide in `runvil-docs` changes with the code.
- Comments are written in this change wherever they help.
- One plan covers the whole change, and it is the first commit.

## Decisions

- **A replacement holds no protected call around the author's code.** A `pcall` in the replacement catches a failure of a metamethod and raises it again.
  The frames of the metamethod are gone by then: a `<close>` variable in it closes before the handler of the author's `xpcall` runs, and the Engine reads the failing line from the raise in the replacement, which is the line of the call.
  `tostring(value)` with a `__tostring` that holds such a variable and fails gave the handler a closed variable, where stock Lua gives it an open one.
  A failure that the metamethod raised with no position in it was placed on the line of the call; a review of the first plan's change reported that, and it was not run again on the code before the fix.
  The `pcall` was there to keep the chunk's position off a failure that Lua raises in the chunk.
  The rule on the position of an Engine chunk now does that: Lua raises its own refusal in the replacement, with `?:?: ` in front, and the rule takes that off wherever the Engine reads the failure.
  A first form of this change asked the Engine before each read, each write, each call of a `__tostring`, and each comparison whether Lua would refuse it, and raised the refusal itself with no position.
  With those asks taken out, the comparison with stock Lua gives the same answers, so they are out, and with them a Rust call for each item of a list with a metatable.
  Two asks stay.
  Of a `__len` or a `__lt` that cannot be called, Lua says in a Lua function which metamethod it was, as in `attempt to call a boolean value (metamethod 'len')`, and in a C function it does not, so no rule on the front of a text gives stock Lua's words.
  The replacement therefore asks the Engine whether Lua can call that metamethod, before it takes a length and before it compares two values that are not both numbers or both strings: the Rust side reads the metamethod raw, as Lua finds it, and follows a `__call` chain as Lua does.
  The ask and the operation are next to each other, with none of the author's code between them.
  The cost of the cut is what a `__close` handler reads, which "Known" states.
- **A replacement has no debug info and calls the author's code from its own body.** A Lua function with no debug info has no line, and `error(text, level)` puts nothing in front of the text for it, as for a C function.
  The chunk of the replacements is compiled that way, so level 2 from a metamethod has no position, as under the stock function.
  Level 3 is the author's call only when the replacement's frame is the one frame between the two, so a replacement calls a metamethod or a comparison function in its own body and never in a function it calls.
  The check of what a `__tostring` returned is a function over the result, and the whole merge sort is the body of `table.sort`.
  A stock C function between the replacement and the metamethod, such as the stock `tostring`, gives level 2 no position and level 3 the replacement, so it is no fix.
  A coroutine around the metamethod has no frame at level 3 and unwinds before the author's handler runs.
  The calls of the stock functions stay in a chunk with debug info, `__impl_stdlib_stock.lua`: the position that Lua puts on a failure there is how `from_here` knows the failure for the stock function's own.
  Lua names a stock function in its argument error by the upvalue of that chunk it was called through, so `raise_from_here` makes such an error again, with the name of the author's call.
  With no debug info Lua also names no variable of the replacement in a refusal: a `__tostring` that is a number fails with `attempt to call a number value`, as under the stock function, where a chunk with debug info adds `(local 'rendering')`.
  The cost is in the Engine's own diagnostics: a traceback names no line of an instruction of the chunk, and gives a function of it that it finds no name for by the line that defines the function, as `function <?:LINE>`, and a failure that Lua raises in a replacement starts with `?:?:`, which the rule on the position of an Engine chunk takes off.
- **`table.sort` reads and writes its list one item at a time.** `table.move` is a C function, so an `__index` or a `__newindex` under it sees the replacement at level 3, where the stock sort has the author's call.
  The sort therefore reads the list into a list of its own, and writes the result back, as plain Lua in its own body, one item at a time, as the sort on `50fd7841` does.
  Until the fourteenth review a list with no metatable, which has no code of the author's to run, went through `table.move`, and so did the writes of a sort of numbers alone or of strings alone.
  The hook that reads the cancel flag does not run inside a C function, and a read of a table with no metatable is slow where the keys of the table share one chain, so that one call held a cancel for seconds, as "The problem" tells.
  A loop of Lua runs the hook between two items.
  By the table of the sorts under "What the build found", the loops cost at most 2.1% of the time of a sort, 1.2 ms for a sort of 100,000 integers, and a sort of 2 numbers takes 4% less.
  The default comparison is a plain `a < b` when the elements are all numbers or all strings, which Lua compares with no metamethod, and for every other pair the sort first asks the Engine whether Lua can call the `__lt`.
  That question is one call of a Rust capture for each comparison, about 0.2 µs in a release build, so a sort of tables by `__lt` takes 1.9 to 3.1 times the time that it takes on `master`, by the least time of each row, and 2.4 to 4.3 times the time of a sort by a comparison function that does the same; "What the build found" has the times.
  For 100,000 tables that is about 0.5 s where `master` takes about 0.17 s.
  The answer is what keeps `(metamethod 'lt')` out of the failure for a `__lt` that Lua cannot call, and nothing in Lua code can give it: Lua code cannot read a metatable that `__metatable` covers.
  One question about the whole list before the merge would cost less, and would be wrong where a `__lt` changes a metatable during the sort, so it was not built.
  A protected call around the comparison would catch the failure of the author's `__lt` too, which the rule on the author's code under a replacement forbids.
- **The merge is written once for each order.** The sort has three orders: a comparison function, a plain `a < b`, and an `a < b` that asks the Engine first.
  One loop that tests the order at each element runs 19 instructions for each element of a sort by a comparison function, where the loop of `master` runs 12, by the listing of `luac` 5.5.1, which was 1.22 times the time of `master` for 1,000 tables.
  With a loop for each order, chosen once for each pair of runs, that loop runs 12 again, the sort takes the time of `master`, and a sort of numbers alone takes less.
  All three loops are in the body of `table.sort`, so each still runs the author's code from the frame of the replacement.
- **A join and a sort ask the Engine about their list once.** A call of a Rust capture takes about 0.14 µs to 0.2 µs in a release build, and a first form made three before a join read an item of a list that has a metatable, and four for a sort.
  So the chunk asks `mistyped` only about a value that `type` does not call a table, and `unmeasured` answers one question: what Lua refuses the length for.
  A join and a sort each make that one call.
- **`table.sort` takes the list the stock function takes.** The stock function takes a value with `__index`, `__newindex`, and `__len` that is no table, and names a refused argument by the `__name` of its metatable.
  The replacement of the first plan took a table only and named a comparison function that is no function by `type`.
- **`table.concat` reads each element itself and makes one stock call.** The replacement reads each element between the bounds in a loop of its own, as plain Lua, and puts the strings and the numbers into a list of its own, with the text of every other element.
  It hands that list to the stock function in one call, which refuses none of its elements.
  That is the loop of the wrapper on `50fd7841`, so a call that waits works inside the `__index` of the list, as there.
  Two forms that hand the author's list to the stock function when it has no metatable were built and cut.
  The first, until the eleventh review, tried the stock function over the list and ran the loop after a refusal.
  A pass of the stock function that ends at a value it refuses leaves the string of every number before that value as garbage, and a failure that a `pcall` catches inside a coroutine sets Lua's count of nested C calls back, as "The problem" and "What the build found" tell.
  The second, until the twelfth, read the type of each element first, and copied the elements in front of the first that is no string and no number with `table.move`.
  That copy has no point where the collector takes a step, and a list too large to join reached the stock function, which is one C call that the hook does not run in, as "The problem" tells.
  The loop has such a point at each element, in its call of `type`, by the twelfth review's reading of `lbaselib.c` and `lapi.c`.
  The buffer of the stock function grows with no collection, so whether a join near the memory limit fits depends on where the collector stands when the stock call starts, and in one VM the loop leaves it where the loop of the wrapper on `50fd7841` does.
  With the loop, eight shapes of list at 17 sizes under 4 MiB and at 11 sizes under 64 MiB join or fail as on `50fd7841`, each of the 224 the same, by the runs under "What the build found".
  Past those the two trees differ in both directions, by the heap that a VM of this change holds when a block starts and not by the loop: a review put the loop of `50fd7841` into the chunk of this change, and of 18,060 joins near the limit the two loops differed in 21, as "Known" tells.
  The cut forms took 0.21 to 0.52 times and 0.72 to 0.86 times the time of `50fd7841` for a join of strings or of numbers alone.
  The loop takes 0.95 times for a list of 1,000 and 1.20 times for one of six strings, about 0.14 µs more for each join, which is the one call of `unmeasured`, by the table of the joins under "What the build found".
- **A failure of a stock call that is not the stock function's own is raised as it is.** The stock call is in a chunk with debug info, so Lua puts that chunk's position on a refusal of the stock function, and `raised_here` tests for it.
  An abort is a value that is no string, and a failure with no position was not raised there, so `raise_from_here` moves neither to the author's line.
- **`table.concat` and `table.sort` still measure by `#list`.** Both are the Engine's own functions and could count the list as `listed` does.
  `table.insert`, `table.remove`, `table.unpack`, and `#list` itself cannot, so a block that mixes them would then see two lengths of one table, and each call would cost one read for each item.
- **`%s` asks for an argument's text when the stock function reaches it.** The replacement walks the conversions in order, and before it runs a `__tostring` it gives the stock function the part of the format in front of that conversion.
  A `__tostring` therefore runs only when every conversion before it is accepted, as under the stock function, and the results of the parts are joined.
  The parts are held beside the result, which costs a format with such an argument memory near the limit, as "Known" tells.
  A `%p` is refused before the stock function gets a part and before a `__tostring` of an argument runs, as on `50fd7841`: the walk refuses one where it meets it, and it looks through the conversions that follow at the first `%s` of fewer than 23 bytes whose argument has a `__tostring`, which for a string is that of the metatable of strings.
  A `%s` of 23 bytes or more is left to the stock function, which refuses it before it looks at the argument.
  So a format is walked once, and the rest of it a second time only behind such a `%s`, and only where that rest holds a `p` behind a `%` and its flags, as `%%p` does too; until the fifteenth review a format that held a `p` anywhere was walked twice.
  The Engine's question about an argument copies nothing whose size the author sets: it reads a field of a metatable by a name that the VM holds, for a userdata under a protected call, since `mlua` reads the metatable of a userdata by a Rust string alone.
  The text of a `__name` that holds a zero byte, which Lua prints up to that byte, and of a failure of a Rust callback, such as the one that a `__close` handler received, is as large as the author made the name or the message: a stand-in makes it when the stock function asks for it, at the conversion, after the stock function has taken every conversion in front, as on `50fd7841`.
  `tostring` makes that text when it has asked, and `table.concat` for a userdata alone, since it refuses a table that has no `__tostring`.
  Until the seventeenth review's fix the question made the text itself, so at the memory limit a format failed with `not enough memory` where the stock function refuses a conversion in front of the `%s`, and a join failed so where it refuses a table.
  Under the stock function the capture that makes the text runs three nested C calls below the replacement: the protected call of the stock function, the stock function's call of the stand-in, and the protected call in which `mlua` makes a string under a memory limit, by the eighteenth review's reading of Lua and of `mlua`.
  Inside a nest of metamethods at Lua's limit of 200 nested C calls, that last call is then the one that meets the limit, and the format fails with an error value, as `tostring` of such a value does and as "Known" tells, where the tree before the seventeenth review's fix fails with Lua's string `C stack overflow`.
  `50fd7841` fails with Lua's string there too, and not by the depth: its stand-in asks the capture in its own `__tostring`, under the stock function, so it makes the text three nested C calls below its replacement as this change does, by the nineteenth review's reading of its chunk.
  The failure of that call is an error value while the traceback that `mlua` makes of it fits 1,024 bytes, and Lua's string past that, as "Known" tells, and a frame of that traceback holds the name of the file of the chunk on `50fd7841`, where a frame of this change's chunk, which has no debug info, has a `?` there.
  So on this change the format fails with an error value where the names of the functions of the nest are short and the block starts early in its file, and with Lua's string otherwise, the same in every run of one block.
  A form that keeps Lua's string was built after the eighteenth review and taken out: it made the text from the replacement's own body, where a `__tostring` runs, after the stock function had taken the part of the format in front.
  That form holds the part in front and the text beside the result, as a format with a `__tostring` does: with a `__name` of 262,144 bytes and a zero byte, `string.format('a%sb', value)` fits from 790,152 bytes of room above the heap, where this form fits from 527,988 and `50fd7841` from 527,985, and a format of three such values from 2,362,229, against 1,148,829 and 1,148,723, by the eighteenth review's cases, run on that form.
  So the text stays with the stand-in: in those cases a format whose `%s` arguments are all such values needs at most 145 bytes more room here than on `50fd7841`, and the failure that differs is one inside a nest of about 194 metamethods, where the block fails with `C stack overflow` in either form.
  The sixteenth review's fix had put the look for a `%p` in front of the question because the question made the text, at the first `%s` of a table, a function, a thread, or a userdata; with no string made by the question, the look is back at a `%s` whose argument has a `__tostring`, and a `%s` of a value that has none costs no second walk.
  A stand-in that holds the text, or that makes it, takes the place of the argument for the stock function, so the stock function asks nothing of the author's value or of the string metatable.
  In the first plan the stand-in asked about its argument and ran the argument's `__tostring` in a `__tostring` of its own, which the stock function called when it reached the conversion.
- **An argument error reads the name of the call from Lua's stack.** Lua finds the name of a function in the code of its caller, and gives it to C code through `lua_getinfo`, which is how a stock function names itself.
  A section VM has no `debug` library, so a replacement asks a Rust capture, which reads the frame of the replacement through `mlua` and returns the text, and nothing else of the stack.
  The capture takes the level of the replacement, its name in the library, the number of the argument, and the reason, so the nine functions share one wording of stock Lua's text.
  A first form of this change kept one name for each function, the field of the library, and stated the difference under "Known"; a review showed that a read of the stack gives stock Lua's name for every call but those below.
  A replacement that is tail-called has a frame with no name: Lua keeps none for a Lua function that it tail-calls (`getfuncname` in `ldebug.c`), where a stock function that is tail-called keeps the frame of its caller.
  The name is then the field of the library, as in `sort`, which is what stock Lua has for `return table.sort(5)`.
  Where no Lua code makes the call, as under `pcall(table.sort, 5)`, the frame has no name and was not tail-called, and the name is the one in the library.
  Stock Lua finds that name in its table of loaded libraries when the call fails, and the capture is given it, so the two differ once a block has moved the function to another field.
  Under a `__call` metamethod Lua puts the called value in front of the arguments and tells C code how many values it put there, `extraargs` of `lua_Debug`.
  `mlua` hands that count on only in `mlua-sys`, where a read of it is unsafe code, and the workspace denies unsafe code in this crate, so the count of the capture has that value in it.
- **The chunk of the guard of the globals has no debug info.** Lua names the variable that holds a value it cannot index, and with no debug info it has no name to give, as in the chunk of the replacements.
  A test of the handler's type in the guard would have to tell every value that Lua can index, a string and a value with an `__index` of its own among them, and would word Lua's refusal a second time.
  The guard raises its own refusals with `error` at the level of the author's call, which reads no debug info of the chunk, and it calls a handler that is a function as a tail call, so a failure of that handler has no frame of the guard under it.
  The cost is in the Engine's own diagnostics, as for the replacements: a traceback names no line of the guard.
  A text that a `pcall` catches has no position, where stock Lua has the line of the read, which "Known" states.
- **The position of an Engine chunk goes by a rule on the text.** A stack overflow has the position of whatever function Lua was in, so no choice of which chunk keeps its debug info ends it.
  The rule is on the text, as the rule on an address is: every chunk of the Engine has a name that starts with `crates/runvil-internal/lua/src/`, a test holds each name to that, and `?:?:` is what Lua writes for the chunk with no debug info.
  It is applied where the address rule is, to a text that leaves the crate, and to a string that the Engine's `pcall` or `xpcall` caught, so the author's handler and the failure of the block read one text.
  A protected call around a replacement would take the position off as well, and would close the variables of the author's code before the author's handler ran.
  The cost is a text of the author that starts the same way, which loses that start and nothing else.
- **The rule on an address starts where Lua's text starts.** The start of the text is the start of what Lua raised: where `mlua` put its `runtime error: ` in front, which the kind of the failure tells, the rule reads what follows it.
  A rule that took those words off any text it was given read the name `runtime error: Thing` as the name `Thing` in a failure's prose, and kept it whole in the failure's message.
  It also read the label itself as a name: the message of `error('0x1f', 0)` was `error object is a runtime error value`.
- **`(nil)` and `0` are an address after `userdata` alone.** `json.null` is the one value that the Engine makes with the null pointer for its address, and it is a userdata with no `__name`, so Lua's text of it is `userdata: ` and what C's `%p` prints for that pointer.
  glibc prints it as `(nil)`, musl as `0`, and macOS as `0x0`.
  The rule takes the two texts `userdata: (nil)` and `userdata: 0` where the shape of an address is not that of Windows, on macOS too, so that a raised `json.null` reads the same on each.
  A rule that took `(nil)` or `0` for an address after any name would change an author's error string that ends in `: (nil)` or in `: 0`, as `count: 0` does, which no value of Lua prints.
  An author's `error('userdata: (nil)', 0)` and `error('userdata: 0', 0)` now read `error object is a userdata value`, as an error string that ends in a name and an address does, and no other string changes by this rule.
  The texts of glibc and of musl were looked up; a C library that prints the null pointer otherwise keeps its text, as "Left alone" tells.
- **The search for the name of a function reads copies.** Lua names a function that no code names by a walk of the registry's `_LOADED` table, which holds the globals and each library, in the order of `lua_next`, and takes the first key that holds the function (`pushglobalfuncname` in `lauxlib.c`).
  The order of a table's keys follows the seed of the string hash, which differs from one VM to the next, and the walk is C code that takes no order from the Engine.
  So `harden` puts a table of copies in the place of `_LOADED`: a shallow copy of the globals and of each library, made after the sandbox took its globals out.
  The Engine installs `untrusted`, `log`, `call`, `execute`, `jump`, `require`, and its `pcall` and `xpcall` after that, and it writes each into the copy of the globals under its name where it makes it a global, so the search names those eight as it names a stock function.
  In the copies each function has one name, which a test holds, and no block reaches them, so the walk finds the same name in every VM.
  `mlua` reads `_LOADED` only where it loads a library.
  The cost is in the text of a failure, for a call that no Lua code names: a function that a block or a Pack prelude makes a global has no name in the search.
  A Lua function of a block that a sort or a Rust function of the Engine calls reads `function <file:line>` in a traceback, where it read `function 'name'` while one global held it, and a C function that is in no library of Lua reads `?` there and in its argument error.
  Lua takes the name of a Lua function that a `return` calls as its whole, and of a function that the code calls as a value with no name, from the same search, so a traceback gives those as `function <file:line>` too.
  The prose and the line of the failure are the same either way, and so is its message but for that argument error.
  A copy of the globals made after the Pack preludes would name their functions too, and was not built: it would hold a function under each name that a prelude gave it.
  The copies take 2,968 bytes of the heap of a built VM, and a pass that makes them took about 0.02 ms in a release build.
- **The Engine calls the message handler of an `xpcall` as a value with no name.** Stock Lua calls the handler from C, so a stock function there takes its name from the search.
  The Engine's `xpcall` calls it from a Lua chunk that keeps its debug info, where a call written `handler(...)` gives a C function the name `handler`.
  So the chunk calls `(select(1, handler))(...)`, still as a tail call: Lua has no name for the result of a call, and takes one from the search.
- **No call keeps what it found in a metatable, and the Engine reads the cancel flag at each one.** The test of a weak table looks for `__mode` in the metatable of each table it reads and in the table above that metatable, and a look for a field that a table lacks walks one chain of the table's hash part.
  A block can put half the keys of a table on one chain, so one look into such a table of 25 MB takes 0.1 ms to 0.9 ms, and one metatable can stand over every table of a value.
  The sixth review's fix kept a set of the addresses of the tables that the checks of one call found with no `__mode`, so that a call looked once into each.
  What such a set holds is true only while no code of the author runs, so every place of a call where that code can run had to empty it.
  The seventh, the eighth, and the ninth review each found a place that did not, a call that kept no set, or a cost of the emptying, and each fix made the next fault.
  The set is out: a call looks at each table that it reads, as `master` looks for a `__metatable` at each table of a walk, and "Known" gives the cost.
  The owner's rule on time is that a block which makes its own run slow is the author's problem while the caller can end the run: "If the user codes an infinite loop that's their problem".
  So the change gives such a call the cancel and no bound of time.
  `MetaNames` reads the three fields of a metatable that the Engine asks for, `__mode`, `__metatable`, and `__index`, and it reads the cancel flag before each read.
  The test of a weak table that a caller makes of one table, `is_weak`, reads the `__mode` through a `MetaNames` of its own since the tenth review, so no read of a `__mode` goes round the flag.
  The VM keeps its cancel hook as app data, a `MetaNames` takes the hook from there at its first read, and a VM with no hook, as a bare one of a test, reads no flag.
  A failure that the read of the flag raises ends the run as canceled wherever the Engine function ran.
  Inside a block, the failure boundary of the block takes any failure under a set flag for a cancel, as it does for the hook, and the Engine's `pcall` and `xpcall` raise a caught one again.
  The step of the scheduler takes a failed step under a set flag for a cancel too.
  Four callers word a failure of the conversion as a refusal of the author's value: the parse of a yielded request, a field of a message, the members of a `tasks.fanout`, and a global of a placeholder.
  Each words the failed read of the flag so too, and the run still ends as canceled: the three inside a block by the failure boundary, and the parse, which answers the chain with the refusal, by the scheduler, which reads the flag before each step of a chain and so before the chain reads the answer.
  The flag stays set once it is set, and no event and no record of the Engine's own takes the worded text.
  A `__close` handler of the author's receives it where a caller inside a block words it, as it receives the failure of the hook, and can hand it to `log` or to `store.write` before the run ends as canceled.
  The eleventh review ran one for a field of a message, which logged `prompt:20: messages[1] must be a JSON-representable message table: runtime error: lua execution canceled. The Lua code failed at runtime. Fix the code at this location.`, and one for a global of a placeholder, whose text has no word of the cancel in it.
  The callers word every failure of the conversion so, as on `master`, and that is left as it is: under a cancel the handler gets the text of a run that ends as canceled either way.
  The read of the flag costs about 2 ns: in a release build at load averages of 9 to 15, by the least of seven VMs in each of two rounds, 2,000 checks of a handle behind 2,000 tables took 0.643 s to 0.645 s with it and 0.617 s to 0.618 s without, five calls of `json.encode` over 200,000 tables under one metatable 0.334 s to 0.337 s and 0.331 s to 0.333 s, and `pairs` of 200,000 tables with a metatable each 0.258 s to 0.261 s and 0.253 s to 0.254 s.
  A read of the flag at each value of a walk, which would end a walk of tables with no metatable too, is not in the change: that walk is `master`'s, and `decisions/engine.md` has it as planned work.
- **The way of a read by key ends at a value it has met.** The check keeps the addresses of the tables and the strings of one way, the table given among them, and ends with no refusal where it comes to one a second time.
  Every value from there on is one that it has asked, with no code of the author between, so Lua's read goes round them to its error for the length of the way, or to `C stack overflow` where the way goes through the guard a second time.
  The flag that ended the way at the globals a second time is that set now.
- **A weak table is never a view.** A table is a view while it is empty, and a weak table is empty or not as the collector leaves it.
  An empty weak table with `__index` and `__metatable` was read as its `__index` table, and was refused as weak while it still held an entry.
  The read through views makes the check, so that each reader gets it and none can read a view without it.
- **A table under a weak metatable is refused, not read as its own data.** Read as its own data, an empty table with an `__index` would convert to an empty object with no word to its author, while `t.x` in the block still read the data.
  The refusal has its own wording, `WEAK_METATABLE`, since the table's own metatable sets no `__mode`.
  One level is enough: whether a metatable is weak comes from a `__mode` that is a string, and the collector takes no string out of a weak table.
- **Weak values make a metatable lose a field, and weak keys do not.** The collector takes an entry out of a table with weak keys when nothing else uses the key, and a string is never such a key (`iscleared` in `lgc.c`); it marks the value of every entry whose key stays (`traverseephemeron`).
  Every field that Lua or the Engine reads from a metatable has a string for its key, so a metatable whose own metatable has a `k` and no `v` in its `__mode` holds the same fields in every run.
  A first form refused it with the others, which refused a read that no collection changes.
  The test of a table that the Engine reads the entries of stays at `k` or `v`: such a table can have keys that are no strings.
  A table on the way of a read by key is not such a table: the Engine looks for one field in it, by a key that is a string or a number, which the collector does not clear, and it marks the value of each entry whose key stays.
  So the check takes a table with weak keys alone past the table given, as it takes a metatable with them; a first form refused it, which refused a read that no collection changes.
  The table given keeps the test at `k` or `v`: it is the table that the author hands to the Engine, and every function refuses a weak table handed to it in the same words, whichever of its entries the function goes on to read.
  The cost is the refusal of a handle or a set with weak keys alone, whose read no collection changes.
- **The check of a read by key asks a metatable where Lua asks it.** A refusal there is for a table that the collector can take a field out of, and Lua reads nothing of the metatable of a table that holds the field, or of the last value of the way.
  So the check takes a table past the table given that holds the field, whatever its metatable, and ends at the last value with no look at its metatable, at the guard, or at the metatable of strings.
  The table given is another matter: it is asked what every table handed to the Engine is asked, so it is refused under a weak metatable when it holds the field too.
  The cost is the refusal of a table that holds the field under such a metatable, whose read no collection changes.
  A third such refusal is of a table with weak values past the table given whose field is a string, a number, or a boolean: the collector leaves such a field, and the check refuses the table before it looks for the field in it.
  The tenth review counted 261 such reads among 9,000 random ways through `tasks.cancel`, `tasks.join`, and a `prose`.
  A check that took such a field would tell the values of a field apart, and the rule as the page states it has no such case: a read that looks into a table with weak values raises the error.
  A first form tested the metatable of every table on the way, and went on from the last value.
- **The check of a read by key reads through no view.** To Lua's read of a field a view is a table that lacks the field and hands the read to its `__index`, and the table behind it is the next table on the way, one of the 2000 values past the table given.
  So the check asks the table given what a table handed to the Engine is asked, and follows the read from it, with a view and the table behind it asked what any table on the way is asked.
  Behind more than 2000 views Lua's own read raises `'__index' chain too long; possible loop`, in every run, whatever is behind them, and the check asks nothing there.
  A first form read the table given through any number of views, at the cost of time for each view, which the fourth review measured, and a second through at most 2000.
  Each asked the table behind the views what a table handed to the Engine is asked, and then followed the read from that table.
  That refused a table behind a view for weak keys alone, and under a metatable with weak values where it holds the field or is the last value of the way, and the check takes each of the three behind a table that is no view.
  The third review, the fourth, and the fifth each found a fault where those two reads of one way meet, so the read through views is out of the check.
  A table with weak values behind views is now refused in the words of a table on the way, `a table whose __index leads to a weak table`, where it was refused as a weak table.
  A read of the entries of a table goes through every view, as on `master`, and the check of the keys of the options of a `tasks` function is such a read.
  That check makes the walk twice, once for the test of a weak table and once in `pairs`, where `master` makes it once: about 0.45 s against 0.23 s in a release build for options behind 400,000 views, reckoned from the 0.226 s that the fourth review measured for one `pairs`, in a call that then fails with Lua's error for the length of the way.
- **`pairs` tests the metatable before it asks for a `__pairs`.** A `__pairs` is a field of the metatable, so the collector takes it out of a metatable with weak values, and the walk then went by the function in one run and was refused in the next.
  `pairs` now refuses a table whose metatable has weak values first, in the words that `next` has for it, at the cost of one read of the metatable above and one scan of its `__mode` for each `pairs` of a table that has a metatable.
  For the words, a `pairs` that refuses asks what `next` asks first, the `__mode` of the table's own metatable, which is a string and so stays in a metatable with weak values: a table that is weak itself under such a metatable is a weak table to both, where the tenth review found the words of `pairs` to differ.
  That is one scan more for a `pairs` that refuses there, of the table's own `__mode`; until the eleventh review it scanned the `__mode` above a second time too.
  Neither scan is counted against the budget of the call, so a `pairs` that refuses there scans at most twice the memory limit, and one that walks at most three times: the scan before the `__pairs`, and what its walk scans.
- **`require` refuses a weak `tasks` table.** The other way to end the fault is a copy of the fields that no block reaches, kept when the `tasks` functions are installed.
  A refusal is what every other reader of a weak table does, and a block that makes `tasks` weak loses the functions in its own reads too.
  `models.use`, the options of `json.encode`, and a prelude's environment ask their table's metatable for nothing, so they keep the test of a weak table alone.
  The attributes and the parameters of `tools.adhoc` are read through a view since `cc55a351`, and that read asks the metatable what the table is, so each is refused under a weak metatable with the readers of a view.
- **`tools.offer` tests its array after the call of its `__len` and after each read of an entry that the table itself lacks.** The test is two reads of a metatable and a scan of each `__mode` they find, and the array has at most 100,000 entries.
  One test before the walk would pass an array that an `__index` made weak for the reads between and plain again before the last.
  A read of an entry that the table itself holds runs none of the author's code, so no test follows it.
  With a test after every read, an array with no `__len` was refused once its `__mode` passed the memory limit divided by the count of its entries, 672 bytes for 100,000 entries at the default limit, by a review's run: a table that Lua does not treat as weak, and whose read runs no code of the author.
  A read of an entry that the table lacks goes through its `__index`, and the test follows that read whether the `__index` is a function or a table.
  A table calls nothing where it holds the entry, and the read goes on from a table that lacks it to the `__index` of that table's metatable, which can be a function.
  The call keeps nothing of what it found on the way of a read, so it does not know which of the two it was, and the test after a read that called nothing is one test too many, never one too few.
  The call scans the `__mode` of the array once in the read through views, once after the `__len`, and once after each entry that the table itself lacks.
  So an array with a `__len` is refused once the bytes of its `__mode`, times two more than the entries that the table itself lacks, pass the memory limit: 672 bytes of `__mode` for 100,000 entries that a table behind its `__index` gives, at the default limit, by the runs of the twelfth and the thirteenth review, in the same words in every run.
- **`tools.offer` refuses a `__len` that is no function.** Lua calls a `__len` that is a table through the `__call` of that table's metatable, which is a lookup that Lua makes in a metatable that no check of the call asks about.
  With that `__call` under weak values the offer was taken in one run and failed in the next, as "The problem" tells.
  A function is called as it is, so the refusal ends that, in the words `tools.offer takes an array, got a table whose __len is of type table, not a function`, with the type of the value.
  `pairs` calls a `__pairs` that is a function alone, and fails with `attempt to call a table value (metamethod '__pairs')` for one that is a table, on `50fd7841` too.
  The four replacements leave such a lookup to Lua, as "Known" tells: each is a stock function to its caller, and the array of `tools.offer` is the Engine's own.
- **The tables on the way of a read by key are counted, not kept.** `tools.offer` reads each entry that its array lacks, and one `prose` each global of a placeholder that the globals lack, in one Rust call, which a cancel ends at the next table with a metatable on the way of a read, and the check follows the way of each read anew: the code of an `__index` at the end of a way can change every table of it.
  Each table followed costs the call one value of its budget, as a view that a walk passes costs it, so one call follows at most 8,388,608 tables at the default limit, and the array or the global past that is refused.
  The entries that one table behind an array holds always fit: each takes 9 bytes of the heap or more, and the budget has a value for every 8 bytes of the limit.
  A check of a `tasks` function or of `models.loop` is one read in a Rust call of its own: it follows at most 2,000 values past the table given, and as many again where the read comes to the globals, past which the guard reads as far again.
  That is about 4,000 tables at the most: 1,999 that end at the globals with no entry, and 2,001 values past the guard.
  A walk that kept the tables of a way from one read to the next was built and measured, and is not in the change.
  It made one read of a kept table where the check makes five, but it had to follow the way anew after each read that a function answers, so 100,000 entries that a function gives behind 1,999 tables took the 21.3 s that they took with no table kept.
  It also had to keep its tables in a Lua list that a Lua function read, since a Rust reference to each of 2,000 tables makes `mlua` panic close to the memory limit ([mlua-rs/mlua#733](https://github.com/mlua-rs/mlua/issues/733)).
  The count holds every shape to one bound with no state between two reads.
- **The scan of a `__mode` is counted, not remembered and not cut short.** Each read that tests a table reports the bytes it scanned, and the walk it is part of spends them as it spends the bytes of a string, so the scans of one call are at most the memory limit and the one scan that passes it.
  A walk that remembered the answer for a `__mode` by the string's address would need the string to stay where it is: `tools.offer` runs the author's code between two tests, which can put another string at that address, and a walk that held each string to keep it there would hold a Lua reference for each.
  A limit on the length of a `__mode` would refuse a table that Lua does not treat as weak, or call a table weak that is not: Lua reads a `__mode` of any length.
  The count changes one result: a value that holds more bytes of `__mode` than the memory limit, counted once for each table that has it, is refused where `bdcadfbb` converts it.
  The answer is the same in every run: what a table costs comes from the table alone, and both walks of the conversion to data count it for every table they meet, read or not.
- **A read asks a metatable by a name made once.** `mlua` puts a name given as Rust text on Lua's stack under a protected call when the VM has a memory limit, and a string that the VM holds with none.
  The test of a weak table is one more read of a metatable, and by Rust text it took 0.09 µs to 0.15 µs for each table that has one: `json.encode` of ten lists from `json.decode` took 11% to 14% more than on `22a0992f`, and `next` on a table of `var` 10% to 12% more.
  So a walk keeps the names `__mode`, `__metatable`, and `__index` as Lua strings, each from the first metatable it asks by it, and `pairs`, `next`, and the check of the `tasks` functions keep theirs for the life of the VM.
  A walk that asks no metatable makes no name, so a value with no table in it pays nothing.
  A name kept in the VM's app data was built and measured first: the lock, the lookup, and the copy of the string at each read left 45 ns to 80 ns of the cost for each table, and it was taken out.
  The reads of `__metatable` and `__index` were by Rust text on `22a0992f`, so with the names a read of a table that has a metatable takes less time than there.
  The other reads of a metatable by Rust text, such as the `__pairs` that `pairs` asks for, are as on `22a0992f`.
- **A weak array of a parameter's type and description is refused whatever it holds.** With a description that is a table, the array was refused while the table was there and taken as a type alone once the collector had removed it.
- **The keyed members of a collection go in the order of `pairs`.** Issue #69 gives three ways to end the two orders: say that they differ, sort the keyed members as `pairs` does, or refuse a collection with a gap.
  The second is the one taken.
  The walks cannot take the order of the fanout: `next` has no state, so the place of a key cannot follow where the list ends.
  The fanout counts its list, so it can take the order of the walks, and `WalkPlace` is then the one place of a key in every walk of a table.
  The cost is that the number keys of a collection are no longer in the order of their values: `7` comes before `2.5`, as it does in `pairs`.
  A refusal of a keyed member still names the one whose key comes first by `FirstRefusal`, the one rule of every function that checks a table, and `json.encode` still visits keys by `SortKey`.
- **A list with a gap is refused, not read by a rule.** A rule that ends the list at the first gap drops the items past it, and a rule that fills the gap with nulls makes items the author did not write.
  `json.encode` and a write to `var` refuse the same table in the same words, so the conversion does too.
- **A table with a gap and no item 1 is named as a list with a gap.** `{ a = 1, [5] = 2 }` has no list by `mlua`'s rule, which refuses its integer key, when its length is 0.
  Lua does not promise that length for a table whose item 1 was removed, so one rule covers every table with a positive integer key: its integer keys are 1 to their largest, or it is refused.
- **The fault is found by a second walk.** `mlua` can sort the keys of a map before it reads them, and that holds a Lua reference to every pair, which is the panic of `models.use` that the first plan describes.
  The second walk runs only for a value that is refused, holds one refusal, and gives a key `mlua`'s text for a table that holds that key alone.
- **The first walk makes no copy, and a value in which it comes to a view whose data it reads is walked again for the copies.** The walk that passes or refuses the tables of a value made the copy of each view's data as it went, and a copy takes memory of the VM.
  Lua's own order of a table says which of a view and a table to refuse the walk meets first, so a value with both was refused in one run and failed with `not enough memory` in the next, as "The problem" tells.
  The walk now counts the whole value and passes or refuses every table of it with no copy, and a value in which it met a view is walked a second time, for the copies.
  So a table that the walk refuses is refused in every order, and a copy that the memory limit ends fails only a value that the walk passed.
  What the walk passes and the Lua binding refuses, such as a function or a key that is no string, is refused after the copies.
  A value with two or more copies to make can still fit in one order and not in another, as on `50fd7841`, and such a value gets the refusal of the Lua binding in the one and `not enough memory` in the other, as "Known" tells.
  A value that holds no view is walked once, as before: a list of 50,000 tables of two fields took 46.0 ms to 47.8 ms on the tree before and 46.1 ms to 47.4 ms after.
  A value that is walked twice takes about 1.35 times the time: 54.7 ms to 55.5 ms against 40.3 ms to 42.0 ms for one view of a list of 200,000 strings, 53.9 ms to 55.2 ms against 40.2 ms to 41.2 ms for 20,000 views of 10 integers each, and 64.9 ms to 68.2 ms against 48.1 ms to 49.9 ms for one view of a list of 50,000 tables of two fields.
  Each number is the least of five conversions in a release build, and a range gives the least and the most of three rounds, each round one tree after the other, at a load average of 3.
  Each of the two walks has a budget of its own, and a walk scans more than the memory limit of `__mode` only when it ends the conversion as too large, which the walk for the copies never does, since the first walk passed the same value.
  So a value that holds a view and converts scans at most twice the limit, one that the Lua binding refuses after both walks at most three times, and a value past the budget less than four times, by its first walk and by the walk that names the fault, as before this fix.
  The other way to end the fault is a look for a refusal after a copy that failed, which costs a value that converts nothing.
  It was not built: the conversion reads nothing after a read that fails, by the ninth review's fix, since a walk made after a failure of Lua's gave one answer or another by where the collector stood.
- **The second walk counts text, read or not.** It reads every string that the conversion reads, each time the string occurs, where the conversion stops at its first fault.
  Without a count, the walk checked each of 4,096 references to one string of 8 MiB that is not UTF-8, and `mlua` checked each again for its text, 64 GiB in all, which took 1.27 s in a release build.
  With the bytes of each string counted before it is read, the same list is refused in 1.7 ms, as too large.
  What the conversion reads under a table with a gap follows `#t`, so a count of the strings it reads would differ between two runs.
  The walk counts every string it visits, and checks for UTF-8 only those the conversion reads.
  The text of `mlua` for a string that is not UTF-8 does not depend on the string, so the walk asks for it with a string of one byte and reads the author's string once.
- **Both walks of the conversion count text.** The data is a copy of the strings outside the VM's memory limit, so the count is on every conversion and not only on the one that names a fault.
  It refuses a value that converted before: one whose strings, each counted every time it occurs, hold more bytes than the limit.
- **Neither walk goes into a weak table, read or not.** A walk that went into a weak table only where the conversion does not read it spent a budget that followed `#t`.
  With a weak table larger than the budget past a gap, one VM answered `the value is too large to convert` and the others named the gap.
- **The first walk passes every table that the conversion reads.** `mlua` converts what the walk hands it, so a table that the walk hands on unwalked is unchecked.
  The walk handed on three: a view only a function can read, a chain of views that leads back to itself, and a table already on the path.
  The first two convert to an empty object, so 127 tables around one made data 128 deep.
  The third is a table that holds itself: where the walk had copied the data of a view above it, `mlua` did not know the table for one it had met, read it a second time, and made data 171 deep from a value whose tables nest 86 deep.
  A view of the first two kinds is now walked as the empty table it is, and a table on the path is refused where the conversion reads it, as `recursive table detected`.
  A table that holds itself through a view converted before, to data that ended in an empty object at the view.
- **A record view counts as the data it converts to.** A view of a message record converts to the record's JSON form, and that form can hold what an earlier conversion made of another view.
  Counted as one value, a view let each record nest four levels deeper than the one before it: 40 such records made a record 161 deep, whose JSON text does not read back, and 3,000 overflowed the stack of the process, on `bdcadfbb` too.
  Both walks take the size of the form from the record, without building the form: its nesting adds to the tables the view sits under, its values are spent from the budget, and the second walk spends its bytes as it does those of a string.
  The second walk does not convert the view, which always converts.
  The record's JSON and its size are made from one description of the form, so the size is that of the JSON.
- **The depth of a record is checked where the record is parsed.** `parse_record` is the one way a record of Lua's enters the list, from a builder, `append`, and `replace`, and it has the whole record.
  A check on each field of a builder with a smaller limit would be three limits for one rule.
- **The size of a record is checked with its depth.** The limit is the budget of the conversion that reads a view, so a record a builder takes is one whose view converts, at any memory limit.
  A view that cost nothing would let 150,000 references to one record convert to 150,000 copies of it.
- **A key with no place is refused by its type alone.** Two keys of one type that are tables, functions, userdata, or threads tie in the shared order, so `FirstRefusal` keeps the one that Lua's own walk met first.
  The refusal of such a key may then say nothing of the key but its type, and `mlua`'s says more of a table and of a userdata.
  The Engine's text for it is the one `json.encode` has for the same key.
- **A fault is handed up as data and worded once.** The second walk visits every value for the count, so it finds every fault, and `FirstRefusal` drops all but one for each table.
  A fault with a place is its reason and the steps to it, and takes one step at each table that hands it up: at most 64 bytes of a key and the note of its length.
  The path is written once, for the fault the conversion reports, so a dropped fault costs one step and not a path.
  The value of the problem above takes 0.65 s, against 0.59 s without the 125 tables.
- **The depth limit is that of `json.encode`.** 127 is the deepest value whose JSON text `serde_json` reads back, and a recorder stores that text.
- **A long key is cut, not refused.** A key of any length is valid data, and only its print in a message has a limit.
- **`serde_json::Value` reads neither a table nor JSON text.** Its rule for the key `$serde_json::private::RawValue` is on in every build where one crate asks for the `raw_value` feature, and `runvil-lua` cannot turn it off.
  `PlainJson` reads what `serde_json::Value` reads, without that rule, and a failure has the same words.
  That holds in a build without `serde_json`'s `arbitrary_precision` feature, which no crate of the workspace asks for, by `cargo tree`; "Left alone" has the other build.
  20,000 texts from a fixed seed, valid and broken, gave the same data or the same failure under both readers.
  Of 4,000 Lua values from a fixed seed, 3,840 gave the same result under both, and 160 a failure for a key that is no string in other words, which the conversion reports in its own words before either.
  The tests of `runvil-lua` ask for `raw_value` themselves, so the rule is on in a build of the crate alone.
- **The fields of a raised error table are read by name.** A walk of the table costs what the table holds, and a read of the facts of its code costs at most five reads.
- **`var` itself is the first level.** The limit is on what a recorder stores: `TaskStarted` carries `var` whole, and `serde_json` reads back 127 levels of JSON text.
  Counted from the value written, as on `22a0992f`, the limit lets one write make a `var` of 128 levels.
  The cost is that `var.x = value` refuses a value 127 deep, which `json.encode(value)` takes.
- **A table of `var` keeps one step, not its path.** A path as text costs each table the length of its path: under 126 tables with keys of 64 bytes a path is about 10 KB, so a list of 100,000 empty tables there would hold about 1 GB of paths outside the VM's memory limit, which was reckoned and not run.
  With one step and the place above it shared, a table holds at most 64 bytes of its key and the note of the key's length.
  A refusal walks the places above its table for the path, at most 127 steps.
  The read-only view of `var` that a Pack prelude gets keeps the same place for each table read through it, and writes the path and the text of a refusal only to refuse.
  A write that is taken walks none: the conversion gets a function that writes the path of the target, and calls it only to refuse.
  A path handed over as text, built at each write, made a write under 120 tables cost more than three times one at the top of `var`.
- **A key that is not UTF-8 is refused in the words of the conversion.** A value written whole with such a key inside is refused by the conversion, as `var.s.<key> is not valid UTF-8`, so the key of the write itself has the same text.
- **The metatable of strings is taken once.** `mlua` gives the metatable of a type only through a push of a value of that type, and it makes that push with no protected call.
  A read through the registry would need a key that the Engine puts there, which is the same one table held another way.
  The table cannot change: `setmetatable` takes a table as its first argument, and a section VM has no `debug` library.
  The chunk of the replacements gets the same table as an argument, and reads the `__tostring` of a string from it with `rawget`, as Lua finds a metamethod.
  The hardening takes `rawget` out of the globals, so it installs the replacements first, and still after the guard of the globals and the walk by key.
  A first form asked the Rust capture about each string, and `tostring('abc')` then took about 0.22 µs a call in a release build, against 0.17 µs on `22a0992f`, as a review found; with the raw read it takes 0.09 µs.
- **A capture reads a metamethod by a name made once.** `mlua` pushes Rust text as a Lua string under a protected call when the VM has a memory limit, and pushes a name that is a Lua string already as it is.
  So the captures share the names of the five events they read, made when the replacements are installed, beside the metatable of strings, and the app data of the VM no longer holds that metatable.
  `tostring`, `%s`, and `table.concat` get the `__name` of a metatable as the string it is, and a nil for a value that prints as its type, so the capture makes no string for either; it made a copy of the name for each call.
  It looks for a zero byte in the bytes that Lua holds, and a second capture makes a string, of the bytes before it, only for a name that has one, when the replacement comes to print it, as Lua prints a name to its first zero byte; a form before it copied every name to the Rust heap for that look.
  `mlua` reads the metatable of a userdata by Rust text alone, so that read keeps its protected call.
  Its walk of the fields of that metatable makes no protected call, and was not built: a sort of userdata values would walk a metatable at each comparison, for a failure that differs inside a nest of about 196 metamethods alone.
  A test of a caught text for `C stack overflow`, to make the string of it again, was not built either: it is a rule on one text, and a Rust function of the Engine that meets that limit, such as `json.encode`, gives an error value on `22a0992f` too.
- **The stack of `mlua` grows before the run's limit, and the names stay held.** The captures hold the names of five events and the metatable of strings, and `pairs`, `next`, and the check of the `tasks` functions hold up to three names each from their first use, so that a read of a metatable makes no string and no protected call.
  Each is a value that Rust holds for the life of the VM, and the install of the coroutine shims holds two values more than on `22a0992f` while it runs.
  A capture that held none of them would make each name at each call, under the protected call that the rule on a capture takes out; a read of each from the registry at each call was not built or measured.
  So a new VM takes the stack to its next size where the growth cannot fail: 68 slots hold the 32 values of a build and 36 tables, where the 34 slots of `22a0992f` hold 24 values and 10 tables.
  The stack doubles, so 68 slots are the least that hold the build of this change with the tables that `22a0992f` takes, and they cost each VM 528 bytes of its heap.
  A larger stack moves the count of tables at which it grows and leaves the fault, which is `mlua`'s: its 0.12.3 has a growth that returns an error, for a call that can return one, and that upgrade is [#64](https://github.com/cppalliance/runvil-harness/issues/64)'s to make.
- **A replacement that runs a metamethod writes no name.** Lua names a function that its code calls for an operator by the event, as in `index`, and a replacement is Lua code.
  Stock Lua has a C function there, which writes no name, so `argument_error` takes a caller with no debug info for one: the chunk of the replacements is compiled so, and no code of an author's or of a Pack's is.
  The guard of the globals is compiled so too, and it runs a handler that is a table for the author's own read or write, which stock Lua names by the event.
  So the capture tells the guard's two functions apart, by a raw read of the metatable of the globals, which no code of a section VM can reach.
  A replacement that the guard tail-calls, as it calls every handler that is a function, has no frame of the guard to be told by, and "Known" states that call.
- **Each chunk name has a test that holds it to the opening and to 59 bytes.** Lua's limit is a constant of its build, `LUA_IDSIZE`, so one test also raises an error under a name of 59 bytes and of 60 and reads what Lua wrote.
  The Engine loads ten chunks as text: eight files, and two Rust strings, the recording `yield` of the shims and the `__concat` of an error value.
  Each name is a constant that a test holds, as the seven names of the files were on `22a0992f`: the names of the two chunks of the replacements share one test, so the ten names have nine, and the one check they share now holds a name to the 59 bytes too.
  A chunk with no name compiles and runs like any other, and no test finds a new one.
  A scan of the crate's code for a load of text with no name was built and taken out: a review passed a load by it in three ways, by a name with no `@`, by an argument spelled as the allowed load spells its own, and by a load called through a variable.
  A lint that refuses `mlua::Lua::load` is set for the whole workspace, where the tests of `runvil-lua` and of `runvil-runtime` call it, or in a `clippy.toml` of the crate, which would take the place of the workspace's; that was not tried.
- **The chunk of the `__concat` loads when the VM is made.** The hardening of a VM builds the error metatable after it installs the replacements, so the chunk takes the Engine's `tostring`.
  Built at the VM's first failure, as on `22a0992f`, it took whatever a block had put there, and the rule that no function of an Engine chunk reads a global when it is called did not hold for it.
  The chunk could take `tostring` as an argument instead, and would still load at a moment that a block chooses.
- **A `tasks` function asks about a table before it reads it, in Lua's own read.** The set, the handle, and the options are read by index and by key in the shim, so that a view of `var` works as a table does, and a Rust capture says whether the read may look into the table: for the entries of the options by the read through views that every other reader uses, and for one field by the check of a read by key.
  The check of the options comes before the walk of their keys, since a `__pairs` of the table would keep the table from the Engine's `pairs`.
  The check comes before each read of the table, with none of the author's code between the two, as in `tools.offer`: the `__index` of a member, of the set, or of the options can make the table weak before the next read.
  That is one Rust call for each member of a set, two for a member that is a handle, and four for the options of a spawn.
  The chunk takes `ipairs`, `select`, `tostring`, and `type` as locals when it loads, before any block runs, as it took `pairs`, so a block that replaces one of those globals has no code of its own between a check and a read.
  `__impl_coro.lua` and `__impl_fanout.lua` take the globals that their functions still read, so the rule is one for the eight chunks that are files, and `luac -l -l` lists a read of a global in the main function of each and in no other.
  The two chunks that are Rust strings are two lines and one line: that of the recording `yield` reads no global, and that of the `__concat` reads `tostring` in its main function alone.
  The rule has no test of its own over every chunk: a test needs the `debug` library or a reader of bytecode to see what a function reads, so two tests call the `tasks` functions and a fanout under replaced globals.
- **A read by key is checked along the way that Lua takes, and stays Lua's read.** The review asked for a check of the tables that the lookup visits.
  A raw read in place of Lua's would end the fault too, and would change what a prompt can pass today: options that take a default through an `__index` table, a set that is a view of `var`, and a `compactors.fail` given through a metatable, as "Left alone" has it.
  A refusal of every `__index` that is a table would refuse the same prompts.
  So the read stays Lua's, and one function of `weak.rs` goes where Lua goes, before the read, with no call into Lua.
  It asks each table before it looks for the field in it, so the way up to a refusal is through tables that the collector takes nothing out of, and the refusal is the same in every run.
  It ends at a function of the author's: what the author's code reads is the author's read, as `t[k]` in a block is.
  It follows a string to the `__index` of the metatable of strings, since a block can set that field to a table, and it refuses a metatable of strings that is a weak table itself, whose `__index` is there or not as the collector leaves it.
  A userdata on the way is the Engine's, since `setmetatable` takes a table alone, and the walk ends at it.
  Its `__index` is a function, or a table that `mlua` made with no metatable, and `getmetatable` gives `false` for a userdata, so no code of the author reaches that table; this was read in the source of `mlua` 0.12.0.
  Its length is Lua's own, 2000 values past the table the read is written for, with a view counted as any other table among them: a shorter way would pass a weak table that Lua reaches, and a longer one would refuse for a weak table a read that Lua gives up first.
  The check costs a `tasks` function no Rust call more, since the capture that asked about the table now takes the key too, and for a field that the table itself holds it adds one raw read.
  The set is read in a loop of the chunk's own, where `ipairs` read it, so that the check before a read knows the index of that read.
- **The check goes on past the guard of the globals, and past no other function.** The guard of the globals is a function to Lua, so a walk that ends at every function ends at it.
  The guard reads `handler[key]` for an `__index` of the author's that is no function, which is a read that Lua makes for the Engine, of tables of the author's.
  A first form asked about that read for the global of a placeholder alone, where the read is written for the globals, and a review came to the globals from the `__index` of options, of a handle, of a set, and of an array.
  So the one walk of `weak.rs` knows the globals by identity and goes on there, in every read: the author's `__index` first, and 2000 values past it, since the guard's read is one that Lua follows from its start.
  It refuses an author's metatable that is a weak table itself, since the guard reads the `__index` out of it, and the scan that tells it counts against the budget of the call.
  It goes through the guard once: a way that comes back to the globals goes round through tables that it has asked, and Lua ends that read with `C stack overflow`, by the calls of the guard inside one another.
  Every other function on a way is the author's code, or a function of a library that the author put there, and what that reads is no read of the Engine's.
- **An array that is a view is the table behind it.** `tools.offer` was the one reader of the entries of an author's table that took the length of a view from its `__len` and its entries from its `__index`, where the others read the table that the view stands for.
  The `__len` of a view that the Engine made is `#t` of that table, so the rule that keeps `#t` out of an array did not hold behind a view, and the test of a weak table asked the view and not the table.
  The read through views gives the table and refuses a weak one on the way, with the bytes of `__mode` counted against the budget of the call.
  A table of the author's in the shape of a view, empty with a `__metatable` and a table as its `__index`, is read the same way, as every reader of a view reads it, so its own `__len` is not asked.
- **`next` refuses a NaN, and gives it no place.** A place for a NaN would be the same in every run on one processor, and no table holds a NaN key, so no walk that the Engine made hands one to `next`.
  The refusal is what stock Lua does for a key that the table does not hold, in the Engine's words.
- **The byte limit of a record is the conversion's.** The limit on values is the budget of the conversion that reads a view, and the bytes of text are the other part of that budget, counted by the same `JsonSize`.
  A record within both, and within the depth, is one whose view converts.
- **The mark of a load under way is a function.** Lua compares two functions by identity, and calls no metamethod for a function and a table, so `==` is a raw comparison once one side is a function.
  A capture of `rawequal` would do the same with one more argument of the chunk, and the mark needs none.
- **`ipairs` and the functions of `table` take a weak table.** A read by index is a read by key, which a weak table allows, and `table.concat` and `table.sort` do what the stock functions do.
  A refusal in those two would leave `t[i]`, `ipairs`, `table.unpack`, `table.insert`, and `table.remove` as they are, as with the length of a table with a gap.

## Code

All in `runvil-harness`, in `crates/runvil-internal/lua/src/` of `runvil-lua` where no other place is named.
Neither `public-api.txt` listing changes.

1. **The replacements as one frame.** New `__impl_stdlib_stock.lua` holds the calls of the stock functions, with its debug info, and `__impl_stdlib.lua` holds the replacements, with none.
   `stdlib.rs`: `install` runs `__impl_stdlib_stock.lua` and hands the table it returns to `__impl_stdlib.lua`.
   `program.rs`: `compile_internal_stripped` compiles an embedded chunk with no debug info, and shares `compile_embedded` and `compile_chunk` with `compile_internal`.
   After the nineteenth review, its two doc comments on a chunk with no debug info say that the line which defines a function stays.
   `__impl_stdlib_stock.lua`: `from_here` moves a failure that Lua raised in the chunk of the stock calls to the author's line and passes every other failure on as it is.
   `__impl_stdlib.lua`: `table.concat` reads each element between the bounds in its own loop, takes the text of an element that is no string and no number, and makes one stock call over a list of its own.
   `__impl_stdlib.lua`: the merge sort is the body of the replacement of `table.sort`, with its reads, its comparisons, and its writes, and the merge of two runs is one loop for each of the three orders.
   `stdlib.rs`: `length_refusal` and `order_refusal` say whether Lua can call the `__len` of a list and the `__lt` of two values, through `call_refusal`, which follows a `__call` chain as Lua does.
   The `unmeasured` capture gives the refusal of the length of a list, and the chunk asks `mistyped` only about a value that `type` does not call a table or a function.
   `stdlib.rs`: `unaddressed` reads the `__name` and `__tostring` of a metatable, as Lua code cannot for a userdata, and copies neither a name nor a message; `made_name` makes the text of a name cut at its first zero byte, and of a Rust callback's failure, when a replacement asks for it.
   `c_end` finds that byte for it and for `c_string`, which cuts the name of a type in a refusal.
   `stdlib.rs`: `Events` holds the names of the five events that the captures read, as Lua strings, and `metamethod` reads the metatable of a table by one; `Shown` is what `unaddressed` answers, the `__name` as the string it is among them.
   `string.format` hands the stock function a stand-in for each argument that can print with an address or has a `__tostring`, one part of the format at a time.
   `tostring`, `string.format`, and `table.concat` each call a `__tostring` in their own body, and `text_of` checks what it returned.
   `type_refusal` names the type of a refused argument as stock Lua does, by the `__name` of its metatable, for the list of `table.concat` and for the list and the comparison function of `table.sort`.
   `coro.rs`: `take_failure` tells that a block failed by the traceback that the guard recorded, where it told by the raised value, so a raised nil is a failure with the line of its raise.
2. **The label of a failure.** `error.rs`: `lua_text` tells by the kind of the failure whether `mlua` wrote the `runtime error: ` in front, and the rule on an address reads what follows that label.
3. **A weak table in every reader.** New `weak.rs` holds the test of a weak table, which is no part of the order of keys: `is_weak`, which `order.rs` held, `WEAK_TABLE`, the one wording of the reason, and `refuse_weak`, which raises the wording for a weak table.
   `models.rs` calls `refuse_weak`, and `json/encode.rs` calls `is_weak` and puts the wording after its own words for the options.
   `tools.rs`: `read_table` reads the attributes and the parameters of `tools.adhoc` through `view_data`, where `cc55a351` read them through a view with no test of a weak table, and puts the words of `tools.adhoc` in front of the reason that `view_data` returns.
   `weak.rs`: `weakness_of` gives the wording for a metatable that makes its table weak, `WEAK_TABLE`, and for one that loses fields itself, `WEAK_METATABLE`; `loses_fields` tells the second by a `v` in the `__mode` of the metatable above.
   `proxy.rs`: `unseal` ends at either with `Unsealed::Weak`, which holds the wording, before it looks for an entry in the table or asks the metatable for a field, and `view_data` and `view_data_within` return the wording for one.
   `tools/offer.rs`: a `refuse_weak` of its own makes the test of `weakness_of` for the array after the call of `__len` and after each read of an entry that the table itself lacks, which goes through its `__index`, a function or a table; the read through views makes the test before the first read, as item 25 tells.
   `json/encode.rs`: `debug_option` refuses weak options.
   Every reader of a view therefore refuses a weak table that is the table given, a view on the way, or the data: `json/encode.rs`, `data.rs`, `iteration.rs`, `collection.rs`, `tools/decode.rs`, and `markdown/walk.rs`, which did not refuse one before.
   `weak.rs`: `scan` reads a `__mode` and says how many bytes it took, and `weakness_of` hands that count to its caller.
   `walk_budget.rs`: `ReadCost` is what `unseal` asks its caller to spend, a view or the bytes of a `__mode`, and `charge_read` spends it.
   `weak.rs`: `ModeBudget` counts the bytes of `__mode` that one call scans against the byte budget of the VM, which it makes at the first `__mode` that has bytes, and past it gives the text of the refusal: the bytes that the call scanned, reckoned from what `bytes` of `walk_budget.rs` says the budget has left, and the limit.
   `proxy.rs`: `view_data` takes the VM, counts the bytes against a `ModeBudget` of its own, and returns the reason for a table that the read must not look into, which past that budget is that text.
   `iteration.rs`, `collection.rs`, and `coro.rs` put their own words in front of that reason, and `refuse_weak` of `tools/offer.rs` counts against a `ModeBudget` for one read of an array and refuses with the same text past it.
   New `meta_names.rs`: `MetaNames` keeps the names `__mode`, `__metatable`, and `__index` as Lua strings of the VM, each made at the first read by it.
   `weakness_of`, `unseal`, `view_data`, and `view_data_within` take the VM and a `MetaNames` from their caller.
   The walks of `data.rs`, `json/encode.rs`, `markdown/walk.rs`, `tools/decode.rs`, and `tools/offer.rs` keep one for the walk, the `next`, `pairs`, and `weakness` functions that `iteration.rs` and `coro.rs` install keep one for the VM, and `collection.rs` makes one for its one read.
   `iteration.rs`: `walked` reads through a view and refuses a weak table, where `refuse_weak` refused the table given.
   `iteration.rs`: `pairs` asks `loses_fields` about the metatable above before it reads `__pairs`, and a `pairs` that refuses there asks `is_weak` about the table for the words of its refusal.
   `tools/decode.rs`: `declared` reads a parameter's value raw and refuses a weak one, where `type_and_description` read it raw.
4. **The keyed members of `tasks.fanout`.** `order.rs` holds `WalkPlace`, which `iteration.rs` held, and `keyed_member` in `collection.rs` gives the place of a key by it.
5. **The array of `tools.offer`.** `tools/offer.rs`: `array` counts an array with no `__len` by `listed`.
6. **The unknown keys of `tools.adhoc`.** `tools.rs`: the unknown keys of the attributes go to `FirstRefusal`, where they went to a sorted list of their texts.
7. **The conversion to data.** New `data.rs`: `data_of`, `plain` with its walk, which moved from `proxy.rs`, and `Faults`, the walk that names the fault.
   `data.rs`: in a test build, `PlainWalk::new` counts the walks it starts in `WALKS_MADE`, for the test of a value that is walked once.
   `messages.rs`: `viewed_size` gives both walks the size of the record a view stands for, a `JsonSize` that `protocol/record.rs` makes from the same description as the record's JSON.
   `protocol/record.rs`: `parse_record` refuses a record whose `JsonSize` is more than `DEPTH_LIMIT` deep, or holds more values than the count its caller gives.
   `messages.rs` gives it `WalkBudget::values`, what one conversion on the VM may spend.
   `Reads` says which entries of a table the conversion reads, and `Items` finds a gap by the count of the positive integer keys and the largest of them.
   `Fault` is what `Faults` hands up: a failure in the words of `from_value`, or a reason and the steps to its place, which `into_error` writes as a path once.
   `plain_json.rs`: `key_refusal` gives what `from_value` says of a key of a map, from the reader of a name that the Lua binding hands such a key to, and `key_fault` of `Faults` asks it about a boolean, a number, and a string that is not UTF-8, with no table made.
   `proxy.rs`: `key_step` gives one step of a path, and `key_path` uses it.
   `prose.rs`, `messages.rs`, `collection.rs`, `protocol/parse/tasks.rs`, and `protocol/parse/tools.rs` call `data_of`.
   `walk_budget.rs` holds `DEPTH_LIMIT`, which `json/encode.rs` held and `markdown/walk.rs` had a copy of, and `json/keys.rs` gives `missing_list_item` and `key_type` to both.
   Both walks spend the bytes of a string or a key through one `charge_text`, and those of a record through `charge_value`.
   `plain` makes the first walk with no copy, and makes it again with the copies for a value in which it met a view.
   `data_of` makes the second walk after a refusal of the first walk or of `from_value`, and returns any other failure as it is.
8. **Quoted keys and names.** `proxy.rs`: `quoted`, and `name_step` and `index_step`, the two steps of a path, which `key_step` is made of.
   `tools.rs` and `tools/decode.rs` quote a name, an unknown key, and an unknown type through `quoted`.
   `quoted` looks for the start of a character among the last four bytes it may take, and `adhoc_info` in `tools.rs` hands it the bytes of the name's Lua string, which `attr_text` now returns.
   `var.rs`: `guarded_json_value` writes the step to a table under a key or an index through the two steps.
9. **The fields of a raised error table.** `error_value.rs`: `raised_from` hands `field_facts` a read of one field by its name, and `field_facts` asks for the facts of the table's code.
   `raised_from` reads the `message` with `to_string_lossy` and takes a `kind` that is not UTF-8 for no kind, and `take_failure` in `coro.rs` reads the traceback with `to_string_lossy`.
10. **A key is a name.** New `plain_json.rs`: `json_of` reads a Lua value, and `json_of_text` and `json_of_each_text` read JSON text.
    `data.rs`, `var.rs`, and `protocol/parse.rs` call the first, and `json/decode.rs` and `protocol/answer.rs` the other two.
    `Cargo.toml` of the crate: the tests ask for `serde_json`'s `raw_value`.
11. **The position of an Engine chunk.** `chunk_line.rs`: `ENGINE_CHUNK_OPENING`, `engine_position_len`, and `without_engine_position`.
    `error.rs`: `raised_text` applies it and then the address rule, and `root_text` and the failure of a Pack prelude in `prelude.rs` go through `raised_text`, so `without_address` is private.
    `rendered` applies the two rules itself, to what follows the label of `mlua`, with the address rule in the shape of the platform it is given.
    `error_value.rs`: `normalized` applies it to a string that `pcall` or `xpcall` caught.
12. **A failure of a stock call that is not the stock function's.** `__impl_stdlib_stock.lua`: `raised_here`, by which `raise_from_here` tells a refusal of the stock function, and it raises any other failure again as it is.
    `__impl_stdlib.lua`: `table.concat` makes each of its stock calls through `from_here`.
13. **The depth and the keys of `var`.** `var.rs`: `Place` is the place of a guarded table, with its step, its level, and the place above it, and `path` writes the path for a refusal.
    `var.rs`: the level that `c235fcd6` gave `guarded_json_value` and `guarded_table`, its `json_depth`, and its test of the two against the limit go, and `json.rs` hands `var.rs` no limit.
    `guarded_json_value` and `guarded_table` take a `Place`, where they took the text of a path, and `__newindex` hands `to_stored_json` the level of the value it writes and a function that writes the path of its target.
    `json/encode.rs`: `to_stored_json` starts at that level, where it started at 1, and `Encoder` calls the function only to refuse, where it held the path as text.
    `var.rs`: `write_refusal` refuses a string key that is not UTF-8 with `NOT_UTF8`, the wording of `json/encode.rs`.
    `prelude.rs`: `read_only_var` keeps a `Place` for each table of the view, where it kept the text of a path and of a refusal.
    `var.rs`: `var_snapshot_table` reads the `var` global raw, where an `__index` of the author's on the globals answered for a `var` that a block had taken out of them.
    `var.rs`: in a test build, `Place::path` counts the paths it writes in `PATHS_BUILT`, for the test of a write that is taken.
14. **The metatable of strings.** `stdlib.rs`: `Events` holds the metatable of strings, which `install` takes once, and `metamethod` reads the metamethod of a string from it.
    `install` hands the same table to `__impl_stdlib.lua`, where `tostring` and `string.format` read the `__tostring` of a string from it with `rawget`.
    `hardening.rs`: `harden` calls `stdlib::install` before it takes `rawget` out of the globals, where it called it after.
15. **The chunk of the `__concat`.** `error_value.rs`: `CONCAT_CHUNK_NAME` and `CONCAT_SOURCE`, and `metatable` loads the `__concat` under that name, once, by a call of the loaded chunk, which returns the function.
    `error_value.rs`: `install_metatable` builds the error metatable, and `harden` in `hardening.rs` calls it after `stdlib::install`.
16. **A weak table in the `tasks` functions.** `coro.rs`: `tasks_shim` runs the `tasks` chunk with a `weakness` capture, which gives the words that `view_data` has for a table it must not look into.
    `__impl_tasks.lua`: `refuse_weak` raises those words after the words of its caller, and `check_keys`, `option`, `task_id`, and `task_set` call it before each read of a table.
    The chunk takes `ipairs`, `select`, `tostring`, and `type` as locals at its start, `__impl_coro.lua` takes `select`, `tostring`, and `type`, and `__impl_fanout.lua` takes `error` and `ipairs`.
    `__impl_require.lua`: `cycle` joins the paths of a cycle with `..`, and the chunk no longer takes `table.concat`.
    `library_env.rs`: `build` refuses a weak `tasks` table with `refuse_weak` before it copies the fields of that table for a library.
17. **The argument errors of `pcall` and `xpcall`.** `__impl_coro.lua`: `protected_call` and `protected_xcall` take their arguments as `...`, and each raises stock Lua's text at level 2 for an argument that the stock function refuses, before it calls that function.
    `stdlib.rs`: `install` makes the Lua function that names the type of a refused argument, gives it to the replacements, and keeps it in the registry under `MISTYPED_REGISTRY`; `mistyped` reads it there, and `coro.rs` hands it to the chunk for the handler of `xpcall`.
18. **The name in an argument error.** `stdlib.rs`: `argument_error` makes the Lua function that writes stock Lua's text for the replacement at a level of the stack.
    `stdlib.rs`: `stands_for_c` says whether the caller of that replacement is a function of an Engine chunk with no debug info and no part of the guard, and `is_guard` in `globals.rs` says whether a function is the guard's `__index` or `__newindex`.
    It reads the name of the call, the kind of that name, and whether the frame was tail-called, through `Lua::inspect_stack` of `mlua`.
    `__impl_stdlib.lua`, `__impl_coro.lua`, and `__impl_globals.lua` call it where they raise an argument error themselves.
    `raise_from_here` in `__impl_stdlib_stock.lua` and `named` in `__impl_globals.lua` call it for an argument error that a stock function raised, with the number and the reason of that error.
    `stdlib.rs`, `coro.rs`, and `globals.rs` hand the capture to their chunks.
19. **The guard of the globals with no debug info.** `globals.rs`: `GLOBALS_PROGRAM` compiles `__impl_globals.lua` through `compile_internal_stripped`.
20. **The stack of `mlua` before the run's limit.** `vm.rs`: `SectionVm::new` holds `HELD_AT_ONCE` handles of the globals at once and drops them, after it sets the default limit and before it hardens the VM.
21. **A read by key that looks into a weak table.** `weak.rs`: `FieldRead` is the read of one field that `fallback_weakness` follows.
    Its `weak_behind` asks `loses_fields` about each table before it looks for the field in it, and ends at a table that holds the field, at a function, and after as many values as Lua asks.
    `fallback_weakness` starts the read at the table given, for `INDEX_CHAIN` values past it, and words what it found; `WEAK_STRINGS` is the wording for a metatable of strings that is weak.
    `loses_fields` is the scan of one `__mode` for a `v` alone, with its bytes reported: `weak_behind` makes it of the metatable of a table on the way, and it and `weakness_of` make it of the metatable above a metatable that they ask for a field.
    `weakness_of` scans the `__mode` of the table given for a `k` or a `v`.
    `FieldRead::asked_after` gives the metatable that Lua asks after a table, and none for a table that holds the field and for the last value of the way; `FieldRead::index_of` takes the `__index` of that metatable, through the guard where the table is the globals.
    `globals.rs`: `is_globals` knows the globals by identity, and `author_index` says what the guard does with the read of a field that the globals lack: the read ends, the author's metatable loses fields, or the guard reads the field from a value.
    `FieldRead` reports each table that it goes on to and each scan as a `Spent`, and `ModeBudget::spend` counts one: a table as one value of the budget, and a scan as its bytes, with the words of the refusal past either.
    `ModeBudget::counting` counts what a read spends against the budget and gives the words of a read that passed it, for `fallback_weakness` and for `view_data`.
    `stdlib.rs`: `install` keeps the metatable of strings in the registry under `STRINGS_REGISTRY`, and `strings_metatable` reads it there.
    `weak.rs`: `field_weakness` asks `weakness_of` about the table given and `fallback_weakness` about the read from it, with one `ModeBudget` for both, and makes no read through views.
    `coro.rs`: the `weakness` capture takes a key, and with one it asks `field_weakness`.
    `__impl_tasks.lua`: `option` and `task_id` hand `refuse_weak` the key they read, and `task_set` reads its members in a loop of its own, with the check before each read, for the index of that read.
    `tools/offer.rs`: `array` asks `fallback_weakness` before the read of an entry that the table lacks, and refuses a `__len` that is no function.
    `globals.rs`: `read_weakness` says what a read of a global looks into, through `fallback_weakness` from the globals, against the budget of its caller, and `prose.rs` makes one budget for a render and asks it before the read of each placeholder's global.
    `models_loop.rs`: `weak_read` asks `field_weakness` before the reads of `compactors.fail` and `sys.taskid`, and `begin` refuses with its words.
22. **The bytes of a record.** `protocol/record.rs`: `parse_record` takes the bytes its caller gives, and `within_limits` refuses a record whose `JsonSize` holds more.
    `messages.rs` gives it `WalkBudget::bytes`.
23. **Comparisons by identity.** `var.rs`: `var_snapshot_table` compares the `var` global with the proxy as two values of `mlua`, which compares two tables with `lua_rawequal`.
    `__impl_require.lua`: `LOADING` is a function.
24. **The key that `next` goes on from.** `iteration.rs`: `previous_place` refuses a NaN.
25. **An array of `tools.offer` that is a view.** `tools/offer.rs`: `array` reads its table through `view_data_within`, counts the bytes of `__mode` that the read scans against the `ModeBudget` of the call, and takes a `__len` only of a table that the read gave back as it is.
26. **The address of a raised `json.null`.** `error.rs`: `reworded` takes the texts that `NULL_TYPE` and `NULL_ADDRESSES` hold, `userdata: (nil)` and `userdata: 0`, for a name and an address where the shape is not that of Windows.
27. **The way of a read by key that goes round.** `weak.rs`: `FieldRead` keeps the addresses of the values of a way in `met`, the table given among them, and `weak_behind` ends the way at a value that `met` holds.
    `absent_weakness` is the check for a caller that has looked for the field in the table given and found none: its way starts at the metatable of that table, and `fallback_weakness` asks it after its own look.
    `tools/offer.rs`: `array` asks `absent_weakness` for an entry that its own look did not find, where it asked `fallback_weakness`.
28. **The names of the stock functions.** `hardening.rs`: `keep_stock_names` puts a table of shallow copies of the tables of the registry's `_LOADED` in its place, at the end of `harden`.
    `set_global_function` makes a function a global and writes it into the copy of the globals, and `engine_globals.rs`, `require.rs`, `vm/install.rs`, and `coro.rs` install the Engine's eight global functions through it.
    `__impl_coro.lua`: `protected_xcall` calls the handler as `(select(1, handler))(...)`.
29. **The cancel flag at a metatable.** `hardening.rs`: `install_cancel_hook` keeps the hook as app data of the VM, `installed` gives it to a callback, and `CancelHook::poll` fails with the error of the hook when the flag is set.
    The hook and `CancelHook::poll` share one `poll`.
    `meta_names.rs`: `MetaNames` reads `__mode`, `__metatable`, and `__index` through `field`, which polls first, and keeps the hook that it took from the VM.
    `weak.rs`: `is_weak` and `refuse_weak` take the VM, and `is_weak` reads the `__mode` through a `MetaNames` of its own, so `json/encode.rs`, `models.rs`, `library_env.rs`, and `prelude.rs` poll before they test their one table.

## Documents

- `decisions/prompt-language.md`: a new entry says that `tostring`, `string.format`, `table.concat`, and `table.sort` run a metamethod as stock Lua does.
  It states what `error(text, 2)` and `error(text, 3)` give in that code, that a stack overflow names the author's line or no position, and what the rule on an Engine position costs.
  It says that Lua raises its own refusal in the Engine's function, that a `__close` handler under a `pcall` reads that start, and under an `xpcall` what the message handler returned, and that the Engine asks only whether Lua can call a `__len` or a `__lt`.
  It says that an argument error names each of the four, `math.randomseed`, `pcall`, `xpcall`, `setmetatable`, and `getmetatable` as the call is written, gives the tail call and the `__call` metamethod that read otherwise than in stock Lua with the reason for each, and says that the Engine's `pcall` and `xpcall` refuse their own arguments in stock Lua's text on the line of the call.
  It says that a nest without end fails with `stack overflow` at the default memory limit, and can fail with `not enough memory` under a smaller one, and where the caught failure of a nest is an error value.
  It says that a C function of Lua's library that one of the four runs as a metamethod is named by the metamethod, where stock Lua names it by the library, and that under a tail call a refusal of the four is on the line that called the function the `return` is in, or has no position, with the reason for each.
  The entry on a call that waits says where a metamethod under a replacement can wait.
  Three more entries are new: the Engine refuses a weak table wherever it reads the entries of one, a path and a refusal of `tools.adhoc` quote at most 64 bytes of a key or a name, and a table that the Engine converts to data has no gap, is not weak, and nests at most 127 deep.
  The second says that the quote leaves out a character that the cut would split and that other errors quote one key whole, and the third that NaN and the infinities convert to null.
  The entry on the length of a table with a gap names the five stock functions that still follow `#t`, and says why `table.concat` and `table.sort` stay among them.
  The conversion entry says that every string key is a name and that the strings of a value count against the memory limit, the `json` entry says the same of the keys of a decoded object, and the 64-byte entry names a path of `var`.
  The conversion entry also says that what another key of a list holds is left out, whatever the key is.
  It says that what is left out counts toward the two limits on the size of a value all the same, with the reason.
  The entry on a weak table gives the most bytes of `__mode` that one walk or one call reads as twice the limit, and four times for a conversion to data that is refused, and says which functions report a value past it whatever else is wrong, and that the others give the bytes that the call came to and the most that one call scans.
  It names the `tasks` functions among the readers, and says that `ipairs` and the functions of `table` take a weak table, with the reason.
  It says which places read through a view, and so refuse a view that leads to a weak table, and which take the entries of the table itself.
  The attributes and the parameters of `tools.adhoc` are among the first, since `cc55a351` reads them through a view.
  The entry on `var` says that a write counts the levels from `var` itself and refuses a key that is not UTF-8, with the reason for each, and the entry on the limits names the 127 levels of `var`.
  The entry on the limits also gives the memory that the data of one conversion takes outside the VM's limit: about 670 bytes for a value, 5.2 GiB at the default.
  The entry on the guard of the globals says that the Engine's own Lua code calls no global that the author's code overwrote, with the reason, and that a `var` global that the author's code replaced or removed raises an error whatever the author's metatable answers for it.
  It says that an `__index` or a `__newindex` of the author's that Lua cannot index fails in Lua's own text on the line of the read or the write, with no position in a text that a `pcall` catches, and gives the reason.
  The entry on a failure that Lua catches says that a failure that ends a block reads U+FFFD for the bytes of its message and of its traceback that are not UTF-8, with the reason.
  The entry on a weak table says that a read of one field raises the error for a weak table that the `__index` of the table leads to, names those reads, and gives the 2000 values and the reason.
  It gives the most tables that one call of `tools.offer` and one read of a `prose` follow for those reads, with the reason, and counts the bytes of `__mode` of a `prose` for one read of it.
  The entry on the guard of the globals says that the Engine tells its own `var` from another table by identity, and the entry on a library that runs once says the same of a library that still loads, with the reason.
  The entry on the order of `pairs` says that a `__pairs` of a collection has no part in the order of a fanout, and the entry on a weak table says that `json.encode` with `debug` writes its placeholder for one; a review comment on pull request #78 asked for each.
  The entry on a key that only its address tells apart says that `next` refuses a NaN as the key to go on from, with the reason.
  The entry on a weak table says that `tools.offer` reads a view as the table that the view stands for, and that the read of one field goes on through the globals into the `__index` that the author gave them, where it ends, and how far it goes.
  The entry on the guard of the globals says that a failure behind a handler that is a table has no position in a caught text, that a C function of Lua's library that is the handler is named by the library with no position, and that a `var` that the author's code replaced raises at the first read of a block's `prose` too.
  The conversion entry says that the error of a table that holds itself names no place.
  After the third review, the entry on the four replacements says that `error` counts one level more under the Engine's `pcall` and `xpcall`, and that a nest which joins a value that is no string and no number at each level runs to the end of Lua's stack.
  The entry on a weak table says that a read of one field raises the error for a table with weak values on its way and reads one with weak keys alone, that `pairs` raises the error before it asks for a `__pairs`, and that a metamethod which Lua looks up in a metatable with weak values is there or not as the collector leaves it.
  It gives three times the limit as the most that one `pairs` scans and four times as the most of one `tools.adhoc`, and names `tools.adhoc` among the calls that give the bytes.
  The entry on the error for one entry of a table gives the three checks that `tools.offer` makes in turn, and the conversion entry says that a key or a string that is not UTF-8 raises an error and that a refusal reads a string a fixed number of times.
  After the fourth review, the entry on a weak table says that a read of the entries of a table goes through every view.
  It says that one read of a block's `prose` converts each global that holds a table once for each placeholder that names it, each within a limit of its own, and that `json.encode` reads the `__mode` of an options table once more.
  The entry on the error for one entry of a table gives four checks of `tools.offer`: an entry that a `__len` counts and no read gives comes before the first entry that names no tool or Pack.
  After the fifth review, the entry on a weak table says that a read by key reads through no view, so that a view past the table of the read and the table behind it are tables on the way, and that the options alone are read through a view by a `tasks` function other than `tasks.fanout`.
  The entry on a value that prints by its name says that `userdata: (nil)` is the text of a raised `json.null` on Linux, and the entry on the length of a table with a gap and that on what `tools.offer` takes say that the array which a `__len` counts ends at the first entry that no read gives.
  After the sixth review, a new entry says that a function which no Lua code calls by name has the same name in every run: the stock name in an argument error and in a traceback, the name of its global for a global function of the Engine, and for every other function `?` in an argument error and `function <file:line>` or `?` in a traceback, with the reason.
  The entry on a value that prints by its name gives the three forms of the null pointer and the two texts that are a raised `json.null`, and says which error strings of an author change with them.
  The entry on a weak table says that `models.loop` raises the error for a weak `compactors` and for a weak table that a block put in the place of `sys`, and that the way of a read by key ends where it comes to a table or a string a second time, where it named the globals alone.
  After the seventh review, that entry gives the two ends of Lua's read of a way that goes round, the length of the way and `C stack overflow` through the globals, and the entry on the bytes of a failure says that a traceback names a function by the name that the calling code reads it by.
  After the eighth review, the entry on the name of a function says that the Engine's own global functions word their refusals themselves.
  After the ninth review, the entry on a weak table says that a cancel ends the reads of one `tools.offer` at the next table on the way of a read, where it said after the eighth that a cancel interrupts those reads only inside a Lua function that gives an entry, and the entry on `pcall` says that an Engine function which reads many tables in one call reads the cancel flag at each table with a metatable.
  After the tenth review, the entry on a replaced `var` says that the Engine reads `var` at a `jump`, at a `return`, and at the end of a section, the entry on the guard of `var` says the read-back at the end of the section, where it said the end of the block on `master`, and the conversion entry gives no count of the reads of one refusal.
  After the eleventh review, the entry on the four replacements says that a list with no metatable goes to the stock function when it holds strings and numbers alone, after one look at the type of each item, and that a format holds the text in front of an argument with `__tostring` until the whole is made, with the sizes that fail for it.
  It no longer has the nest that ran to the end of Lua's stack, and it says that a join of a list which holds the message list fails with an error value at Lua's limit of nested C calls.
  The entry on the length of a table with a gap says that `tools.offer` refuses an entry that a `__len` counts and no read gives, where it gave the array as ending there.
  After the twelfth review, the entry on the four replacements says that `table.concat` reads each item itself and joins a list of its own in one call of the stock function, where it said that a list with no metatable goes to the stock function, and it has the sentence on `string.format` after the two on `table.concat`.
  The entry on the length of a table with a gap and the entry on the error for one entry of a table say that the array which a `__len` counts ends at the first entry that no read gives, that a key which the table holds past that end is a key outside the array, and that the missing entry raises its error when the table holds no such key.
  The entry on a weak table says that `models.loop` raises the error for a weak `compactors` when it is called with no compactor, that a table which is weak itself under a metatable with weak values raises the error of a weak table, from `pairs` too, and that `tools.offer` makes its checks again after the call of its `__len` and after each read of an entry that the array lacks.
  After the thirteenth review, that entry says for which table a place raises the error of a weak table first: a table whose entries the place reads and the table that a read by key is written for, with a `k` or a `v`, and a table past that one on the way of the read, with a `v`.
  It gives the size at which `tools.offer` refuses an array for its `__mode` by the entries that the array itself lacks and two more, and four times the limit as the most bytes of `__mode` that one conversion to data reads, as before the twelfth review, with the reason.
  The entry on the error for one entry of a table says that `tools.offer` refuses a `__len` that is no function.
  The entry on `pcall` says of an Engine function that is Rust code that it reads the cancel flag at each table with a metatable.
  After the fourteenth review, the entry on a weak table gives four times the limit as the most that one `tools.adhoc` reads, says that the check of a `tasks` function raises the error at the next read of a table that a read made weak, and names three more places whose result follows a metamethod that Lua looks up: the call of what `compactors.fail` holds, the walk of the options of a `tasks` function, and the text of a raised table.
  After the fifteenth review, that entry names those places with no count of them and adds the `..` of an error value and the text of a raised string, and says which value the conversion walks a second time.
  The conversion entry says that a list leaves out what any key that is no item holds, and that the errors for a key are those of an object.
  After the sixteenth review, the entry on the author's code under a replacement says that `table.concat` joins a table or a userdata that has `__tostring`, the entry on a weak table names the three fields that `setmetatable(_G, mt)` does not give the globals from an `mt` with weak values, and the conversion entry says what neither of its limits counts.
  After the seventeenth review, the entry on a weak table says that `setmetatable(_G, mt)` raises for a `__gc` or a `__mode` that such an `mt` holds, and the conversion entry names a key that is a table or a view of a message record among what the conversion does not look into, and says that the Engine reads every string that the binding would read of a value that cannot convert.
  After the eighteenth review, the entry on a weak table names the error that `tools.offer` raises, and the `__index` and the `__newindex` that `table.concat` and `table.sort` ask the metatable of a list that is no table for, and the conversion entry says that the conversion counts nothing of a key that is a table or a view of a message record, that the binding copies the record of such a view, and that the Engine reads the strings in the tables that the conversion looks into.
  The entry on the author's code under a replacement says that a join asks two questions about a failure of an Engine function that a `__close` handler received, and that a `%s` of such a failure, or of a table whose `__name` has a zero byte in it, gives an error value at Lua's limit of nested C calls, where `string.format` gives Lua's string for a userdata such as the message list.
  After the nineteenth review, that entry names a join of such a failure among the calls that give an error value at that limit, and says that the caught failure is Lua's string in each of those cases where the traceback of the failure is long, the same in every run of one block.
  The conversion entry says that the binding copies the text of a view of a message record twice, that a refusal copies the key of each entry that it refuses twice more, and up to 64 bytes of it twice again where the error names a place, and that each sealed table that the conversion reads through counts as one value, and the entry on the limits that the data of such a view takes about twice the memory.
  A new entry says that a block near its memory limit can run in one run and fail in the next, with `not enough memory` or with the words of a function of Lua's library that asks for the stack of its results, with the reason, the calls that have the two outcomes, the growth of Lua's stack among them, the bands of limits under which one block fails, the window of one block, that the block has one outcome with its list in a local variable of its own, and that no rule holds a block that keeps its data in a global, in `var`, or under a name of a table to one outcome.
- `decisions/models-and-conversations.md`: the check of a record at the builder call refuses a record nested more than 127 deep, one that holds more values than one conversion may, and one that holds more bytes of text, and a record of the loop is outside that check.
- `decisions/tasks-and-fanout.md`: the keyed members of a collection come in the order of `pairs`, which a `__pairs` of the collection has no part in, the determinism entry names the five stock functions that follow the length of a table with a gap, and the entry on `tasks.spawn` says that a weak handle, set, or `opts` table raises an error, and so does one whose `__index` leads to a weak table.
- `decisions/tools-and-packs.md`: the array of `tools.offer` is stated by the new rule, an array that is a view is the table behind it, an entry that the array lacks raises an error when its read would look into a weak table or when the call follows more tables than its budget has, a weak array of a parameter's type and description raises an error, the bytes of a `__mode` count in the budget of the short form, and an error quotes at most 64 bytes of a key, a name, or a type.
  The entry on `tools.adhoc` says that the attributes and the parameters may each be a view, which `cc55a351` made so and left out of the page.
  After the ninth review, the entry on what `tools.offer` takes and the entry on `tools.adhoc` say where a cancel ends the reads of an array and the conversion of the parameters.
  After the eleventh review, the entry on what `tools.offer` takes says that an entry which a `__len` counts and no read gives raises an error, after the error for a key outside the entries, where it gave the array as ending there.
  After the twelfth review, that entry says that the array which a `__len` counts ends at the first entry that no read gives, that a key which the table holds past that end is a key outside the array, and that the missing entry raises its error when the table holds no such key.
  After the thirteenth review, it says that a `__len` that is no function raises an error.
- `decisions/engine.md`: the planned work on JSON conversion is a read of the cancel flag inside a walk, since every conversion of an author's table now has a budget.
  After the seventh review, that work named the entries of the array of `tools.offer` too, with the time that its checks can take, and after the eighth it said that one `tools.offer` is such a callback where tables or a C function give its entries; the ninth review's fixes took both out.
  After the ninth review, a new paragraph says that an Engine function reads the cancel flag before each read of a metatable, with the reason, and the planned work is a read of the flag at each value of a walk, for a value whose tables have no metatable.
  After the tenth review, that paragraph says of an Engine function that is Rust code what it said of every Engine function, and that the pass of the Lua binding which makes the data of a walked value reads no flag; the planned work names that pass too, and the entry on the `CancelHandle` names the read of the flag in an Engine function.
  After the eleventh review, that entry and the planned work say it of an Engine function that reads many tables of the author's in one call, at each table with a metatable, where they said it of every read of a metatable.
  After the twelfth review, both say it of an Engine function that is Rust code.
- The guide in `runvil-docs` changes on its own branch `kb/lua-fixes`: chapters 3, 4, 5, 6, 7, 8, 10, 11, 12, 14, 15, 16, and 17 of the language part.

## Tests

In `runvil-lua` where no other crate is named.

- `tests/sandbox.rs`:
  - a metamethod that holds a `<close>` variable and fails leaves it open for the handler of an `xpcall`, as in stock Lua, under each of the four replacements, and a failure with no position in it is placed on the metamethod's line;
  - a call that waits works in a `__tostring`, a `__len`, a `__lt`, the `__index` of a joined list, and the `__index` and the `__newindex` of a sorted list;
  - `error('boom', level)` for the levels 1 to 4 gives the metamethod's line, no position, the line of the call, and no position, in a `__tostring` under `tostring`, `%s`, and `table.concat`, in a `__len` and an `__index` under `table.concat`, and in a `__len`, an `__index`, a `__newindex`, a `__lt`, and a comparison function under `table.sort`; a stock `Lua::new()` gives the same for each but the element of `table.concat`, which it does not take;
  - `table.concat` fails on the author's line in stock Lua's words, as the sort does;
  - the cases that give the same answer in a section VM and in a stock `Lua::new()` gain the parts of a format around a `__tostring`, a `__call` chain of 15 and of 16, a `__lt` and a `__len` that Lua cannot call, an `__index` chain that ends in a value, in no value, and in a loop, and the order in which `table.concat` checks its arguments;
  - a raised value whose `__name` reads `runtime error: Thing` fails the block without its address.
- `error-tests.rs`: the label that `mlua` wrote stays in front of a failure of Lua and of a callback's failure, and the same words in a name or in another failure's text are text like any other.
  In that test a failure that reads `?:?: stack overflow` is rendered as `runtime error: stack overflow`; without the rule on the position of an Engine chunk in the rendering, the test fails with the `?:?: ` kept, where no test failed before, as a review found.
- `collection.rs`: over four tables, with a gap, booleans, floats, numbers below 1, and no index 1, the keys of the members are the keys that the Engine's `pairs` visits, in its order.
  That test and the three tests of the order of the keyed members fail with the members sorted by `SortKey`.
- `data-tests.rs`: over 16 fresh VMs a list with a gap is refused for the same missing item, and of several faults the one under the first key is named; a value with one fault is refused in the words of `mlua`'s own conversion, which the test runs beside it; a value 127 deep reads back from its JSON text, and one 128 deep and one 100,000 deep are refused; a value past the budget is too large in 8 VMs, with two gaps in it; a table with a gap that holds, past the gap, a weak table larger than the budget is refused for the gap in every VM; with a memory limit of 4 MiB, a value with a function and 64 references to one string of 1 MiB, as values or as keys, is too large in 8 VMs, and with 3 references it is refused for the function; a table with 32 key tables, half of them with a list, and a table with a table, a function, and a thread as keys, are refused for the type of the key in every VM.
  The test of the text fails without the count, where the walk names the function.
  Of the several faults, one value has a list with a gap under a name of a table that has a list, which the conversion does not read, and a function after it: the function is named.
  With the second walk taken into the entries that the conversion leaves out, the test fails with `value.rows.bad is missing list item [2]`, where no test failed before, as a review found.
  A fault three tables down, with another fault beside it at each table, is named with its path from the value in every VM, and the test fails when the steps are written in the order the walk met them.
  The time of the walk that names a fault was measured by a probe and has no test, because a test of a time is not a yes or no.
- `data-tests.rs`, more: 126 tables around a view that only a function can read convert and 127 are refused; a table that holds itself through a view is refused; and of 256 values built from a fixed seed each, a chain of 100 to 130 tables with views, a last view that only a function can read, and up to two more links, every one that converts reads back from its JSON text.
  All three fail without the change, the last at seed 13.
  `tests/views.rs`: a table that contains itself is refused by `data_of` in the words of `mlua`'s own conversion.
- `messages-tests-view.rs`: records that each hold a view of the one before are refused at the 32nd, where the view would end 128 deep, and the deepest record reads back from its JSON text; a builder takes a record 127 deep, by its arguments or by its `meta`, whose view is appended again and whose JSON text reads back, and refuses one 128 deep, which it took before the change; 65 views of 4,096 bytes beside a function are too large, 10 are refused for the function, and 40 views of 1,009 values are too large; the size of each record shape is the size of its JSON.
  With a budget of 32,768 values, lists of a view of a record and lists of the table of the same data convert at 32,768 values and are too large at 32,769, in the walk before the conversion and in the walk that names a fault.
  The test fails when a view costs one value more than its record, as it did: both walks spent one value for the view and then the values of the record, which count the record's own object.
  With a memory limit of 512 KiB, a builder takes a record of 65,536 values, a view of which is appended again, and refuses one of 65,537 whose content and `meta` each convert.
  The test fails without the check, where the builder takes the record.
- `protocol/tests/parse_tasks.rs`: a spawn `item` with a gap in a list is refused with the whole message.
- `tools/tests-offering.rs`: the table whose `__index` fills a gap, and the same with a second gap, are refused for the key 5 in every VM, and a weak array is refused.
  The test fails on the code before the change.
- `data-tests.rs`: NaN and the infinities become null in a list and in an object, which the pages now state; the conversion did the same before the change.
- `tests/json/errors.rs`, `tools/tests-adhoc.rs`, `models-tests.rs`: a weak table is refused by `json.encode`, with its placeholder in debug mode, by `tools.adhoc` for the attributes and for the parameters, and by `models.use`.
  `tools/tests-adhoc.rs`: `tools.adhoc` refuses attributes that are an empty weak table in the shape of a view, and parameters that are a view under a weak metatable, which passes with no parameter when the parameters are read with the test of a weak table alone.
- `proxy.rs`: the read through views ends at a weak table that is the table given, with an entry and without, a view on the way, or the data.
  `data-tests.rs`: a weak table with an entry, `__index`, and `__metatable` is refused in the same words before and after two collections that take the entry.
  `iteration-tests.rs`, `collection.rs`, `tests/json/errors.rs`, `tests/markdown/views.rs`, `tools/tests-adhoc.rs`: an empty weak table in the shape of a view is refused by `pairs`, `next`, `tasks.fanout`, `json.encode`, `json.encode_lines`, the `markdown` functions, and as a parameter of `tools.adhoc`, and a weak array of a type and a description is refused with a table and with a string as its description.
  All seven tests fail when the read looks for an entry before it tests for a weak table.
- `proxy.rs`, more: the read ends at a table under a weak metatable, empty or not, and at a view of one.
  `data-tests.rs`: an empty table under a weak metatable with `__index` and `__metatable` is refused in the same words before and after two collections that take the `__index`.
  `tests/json/errors.rs`: `json.encode` refuses such a table, writes its placeholder in debug mode, and refuses weak options, as `json.encode_lines` does.
  `tools/tests-offering.rs`: an array that its `__len` makes weak, one that its `__index` makes weak, and one under a weak metatable with a `__len` are refused.
  Without the test of the metatable all four fail, the conversion with the data of the `__index` table.
  Without the test after `__len` the offer is refused for the key `p`, an entry that the collector can take, and without the test after `__index` the offer is recorded.
  Without the test of the options the options are read.
- `tools/tests-offering.rs`, more: under a limit of 4 MiB, with a `__mode` of 1 MiB that makes no table weak, both offer verbs refuse an array of three entries behind a `__len` and an `__index`, and take one of two entries and a table that holds 100 entries itself.
  With the test after every read the table of 100 entries is refused.
- `proxy.rs`, `tests/json/limits.rs`, `tests/markdown/views.rs`, `data-tests.rs`, `tools/tests.rs`, `iteration-tests.rs`, `tools/tests-offering.rs`: the read reports the bytes of each `__mode` up to the first `k`, `v`, or zero byte, and a `__mode` shared past the budget is too large for `json.encode`, `markdown.render`, the conversion to data in every VM with a fault beside it and without, and the short form of `tools.adhoc`, and is refused by `pairs`, `next`, and both offer verbs, while one within the budget is read.
  All seven fail when the read reports no bytes.
  `coro.rs`, `collection.rs`: `tasks.join` refuses 65 views that share a `__mode` of 1 MiB, at the default limit, and `tasks.fanout` refuses five such views under a limit of 4 MiB.
  With each scan counted as one byte at most, four tests fail, those two among them.
  `iteration-tests.rs`, `collection.rs`, `coro.rs`, `tools/tests-offering.rs`: each of those refusals is compared whole, with the bytes scanned and the limit: 5242880 against 4194304 for five scans of 1 MiB under a limit of 4 MiB, and 68157440 against 67108864 for the 65 views.
- `tests/sandbox.rs`, more: `table.sort` names a comparison function with a `__name` as stock Lua does, takes the message list as a list and fails at the comparison of two records and at the write, and refuses a record, which has no `__len`.
  Three cases of the comparison with stock Lua write a sorted list through a `__newindex` that is a chain of tables, a number, and a loop.
  A `__close` handler, which runs before the `pcall` around it returns, reads `boom` for `error('boom', 2)` in a `__tostring` under `tostring`, and `?:?: attempt to index a number value` for a list whose `__index` is a number under `table.concat`, where the `pcall` gives the second text without its start.
  Under an `xpcall` whose message handler returns its argument, the handler reads `boom` and `attempt to index a number value`, the texts that the `xpcall` gives.
  With debug info in the chunk of the replacements that test fails, where the handler reads `crates/runvil-internal/lua/src/__impl_stdlib.lua:200: boom`, and the comparison with stock Lua fails with `attempt to call a number value (local 'rendering')` for a `__tostring` that is a number.
  The test of the levels passes with debug info, since the rule on the position of an Engine chunk takes that position off the text that a `pcall` hands on.
  With the two asks answered with no refusal, the comparison fails with `attempt to call a Named value (metamethod 'len')`, and the test of the caller's line with `(metamethod 'len')` in the text.
  With the asks before a read, a write, a call of a `__tostring`, and a comparison of two values with no `__lt` taken out, as they now are, every test of the crate passes.
- `tests/json/errors.rs`, `tools/tests-adhoc.rs`: a key of 165 bytes with a two-byte character at byte 64, one with a four-byte character at byte 62, a name and a key of 1000 bytes, and a type of 1,048,576 bytes, are quoted by their start and their length.
  With a step back over one byte or two at most, the key with the four-byte character fails with U+FFFD after its 61 letters, where no test failed before, as a review found.
- `error_value-tests-raised.rs`: a raised error table with entries that are no fields gives the same error in every VM.
  The test fails on the code before the change with `mlua`'s text for a boolean key.
- `tests/views.rs`: the case of a list with a gap left the test of a value with no view inside, since `plain` now refuses it.
- `data-tests.rs`, `tests/sys_and_var.rs`, `tests/json/decode.rs`, `protocol/tests/answer.rs`: the key `$serde_json::private::RawValue` is a name in a table that becomes data, alone and beside a second key, in 16 VMs, in `var`, in `json.decode` and `json.decode_lines`, where a text 126 deep around the key decodes 126 deep, and in a tool's structured output.
  All four fail with `serde_json::Value` as the reader, with the data of the text in place of the object.
- `data-tests.rs`, more: under a limit of 4 MiB, three strings of 1 MiB convert and five are too large, in a value with a fault and in one without.
  Without the count in the first walk the five convert.
- `error_value-tests-raised.rs`: the read of a table asks for the fields of its code and for no other, and a string that `pcall` caught loses the position of an Engine chunk in front of it.
  `chunk_line.rs`: the position of an Engine chunk goes, and every other start of a text stays, a name with a line break in it among them.
  With the line break taken out of the rule, that text loses its start and the test fails.
  `tests.rs`: every embedded chunk has a name under which the rule takes a position off.
- `tests/sandbox.rs`, more: over eight sizes of frame, a stack overflow has no position of an Engine chunk in the prose of the failure or in the text that a `pcall` caught.
  Without the rule the test fails with `?:?: stack overflow` in the prose.
- `tests/sys_and_var.rs`, more: a path of `var` shows 64 bytes of a key of 100, whether the key was the key of a write or a key inside the value written.
- `tests/cancellation.rs`: an abort that a hook raises once, inside the stock call of `table.concat`, ends the call with the abort.
  With a failure of any type read as text by `raised_here` the test fails.
- `tests/sandbox.rs`, more: a `__len` that takes the length again, with `string.format('%d', 1)`, `table.concat({ 'a', 'b' })`, or the join of a list that holds a table with `__tostring` at each level, fails with the string `C stack overflow`, and a `pcall` around the nest catches that text with no position.
  The call of the stock function is the C call that meets Lua's limit there, so the failure is none of the stock function's own.
  With that failure raised at level 4 by the stock calls the test fails with the author's position in front, where no test failed before, as a review found.
  With the stock function tried first over a list with no metatable, as it was until the eleventh review, the test failed at the third call, whose nest then went on past 1,000 levels.
- `tests/sys_and_var.rs`, more: 126 tables under `var`, written whole or one table at a time, are stored, and the JSON text of the `var` that the VM reads back is parsed again, 127 deep; 127 tables are refused either way, for the table at level 128.
  With the level of the value counted from 1 the test fails, where the write for each level is taken.
  A probe on that code wrote a value 127 deep whole and one table at a time: both were stored, and the text of `var` failed to read back with `recursion limit exceeded`.
  A write under a key that is not UTF-8, to `var` and to a table in it, is refused; a probe before the change had both taken and the read-back of `var` failed.
- `tests/sandbox.rs`, more: over 16 lengths of a filler string, a block that fills a heap of 4 MiB in a loop of `tostring(hold)`, for a table `hold`, or of `pcall(table.sort, { label, 1 })`, catches `not enough memory` and goes on.
  Each call asks a Rust capture about a value: `tostring` about the `__tostring` and the `__name` of the table, and the sort about the `__lt` of a string, which reads the metatable of strings.
  With the names of the events and that metatable taken anew inside each capture, so that `Lua::type_metatable` runs inside a callback, the test process aborts with `Assertion failed` in `lapi.c` at 14 of the 16 lengths of the `tostring` and at 12 of the 16 of the sort.
  A loop of `tostring(label)`, which the test had first, asks no capture about a string since the raw read in the chunk, and a loop of `string.format('%s', label)`, which it had next, asks none either; a review found each.
- `tests/sandbox.rs`, `tests/diagnostics.rs`: `refused .. value` with a `__tostring` that calls `error('boom', 3)` reads `boom`, and over ten sizes of frame a stack overflow under the `__concat` of an error value has no position of an Engine chunk in the prose.
  A chunk named with 59 bytes loses its position by the rule where one named with 60 keeps a cut name.
  With the `__concat` chunk loaded with no name the first test fails with `crates/runvil-internal/lua/src/error_value.rs:614:1: boom`, where 614 is the Rust line of the load.
  `tests.rs`, `coro.rs`, `error_value-tests.rs`: the check of a chunk name asks the rule itself about a position under the name, so a name in a directory below fails it, and holds the name to 59 bytes after its `@`, and the names of the yield chunk and of the `__concat` chunk have a test each; the eight names of the files have seven, since the two chunks of the replacements share one.
- `tests/sandbox.rs`, more: a block that replaces `tostring` and then joins a caught refusal with `'!'` gets the message of the refusal and the `!`.
  With the error metatable built at the VM's first failure the test fails with `replacedreplaced`.
- `tests/sandbox.rs`, more: the caught value of a stack overflow is the string `stack overflow`, with the line of the author's call in front or nothing, where the test took any text without an Engine position.
- `tests/sandbox.rs`, more: three cases of the comparison with stock Lua nest a sort through its `__len` and through its `__lt`, and a join through its `__len`, and each fails with the string `C stack overflow` in both.
  With the metamethod of a table read by Rust text the comparison fails: the section VM gives `failed table prompt:2: C stack overflow. The Lua code failed at runtime. Fix the code at this location.`.
- `tests/sandbox.rs`, more: two more cases have `string.format` as the `__index` of a joined list and as the `__lt` of two sorted values, and the test of the calls that read otherwise has the guard's tail call of `string.format`, `'format'` where stock Lua reads `'index'`.
  A read of an unset global that a handler table of the globals hands to `string.format` reads `'index'`, as in stock Lua; it is a case of the test of the failures under an Engine function, below, since its position is not stock Lua's.
  With no rule on a caller that is a replacement the first case reads `'index'`, where stock Lua reads `'string.format'`, and with the guard known by its `__newindex` alone that read names `'string.format'`, where stock Lua reads `'index'`.
- `coro.rs`: `tasks.join` and `tasks.join_any` refuse a weak set and a set under a weak metatable, `tasks.join` and `tasks.cancel` a weak Task handle, and `tasks.spawn` weak options, each in its own name; a set that the `__index` of its first member makes weak, and options that their own `__index` makes weak, are refused before the next read.
  With no check of a set the first case fails, where the empty set is refused as empty, and without the check before each read the cases of a table that a read makes weak do.
  Without the refusal in the check of the keys, the options of `tasks.spawn` fail in the name of `pairs`, where no test failed before, as a review found.
  Nine calls of `tasks` functions, eight that fail before their first yield and a join of one task id that fails at it, call none of the globals `error`, `ipairs`, `pairs`, `select`, `tostring`, and `type` that the block replaced; without the locals of the `tasks` chunk they call `type`, `ipairs`, `tostring`, and `select`, and without those of `__impl_coro.lua` they call `type`.
- `runvil-runtime`, `execute/tests/scheduler/fanout/arms.rs`: a fanout of two arms, with a write to a result after it, calls none of the globals `error`, `ipairs`, `select`, `tostring`, and `type` that the block replaced; without the locals of `__impl_fanout.lua` it calls `ipairs` twice and `error` once.
- `tests/sys_and_var.rs`, more: five writes to `var` that are taken write no path, and a refused one writes one, by a count of the paths written that a test build keeps.
  The test fails when a write makes the path of its target before the conversion, with 4 paths for the writes that are taken.
  A `var` global set to nil fails the read-back as reassigned under an `__index` of the globals that returns the table; with the read through the metatable the read-back passes.
- `tools/tests-adhoc.rs`, more: of the unknown keys `zz`, `1`, and `true`, the refusal names `"boolean"`, where the order of their texts names `"1"`, and the two refusals of a weak table are compared whole.
- `data-tests.rs`, more: under a limit of 4 MiB, five tables that each hold the same key of 1 MiB, with no fault, are too large; without the count of a key in the first walk they convert.
- `prelude-tests.rs`, `prelude-tests-environment.rs`: a prelude that raises `?:?: boom` while it loads fails with `boom` in its message, and with `?:?: boom` without the rule there; a refusal of the read-only view of `var` shows 64 bytes of a key of 100 in its path, and the whole key without the cut.
- `protocol/tests/parse_tool_call.rs`, `prose.rs`, `collection.rs`: a list with a gap in the arguments of a tool call, in a global in prose, and in a member of a collection is refused for the missing item.
  With the first walk and the conversion alone in place of `data_of`, each is refused as `the value has no JSON form`.
- `protocol/tests/parse.rs`: the `var` of a request holds the key `$serde_json::private::RawValue` as a name, and with `serde_json::Value` as the reader it holds the data of the text.
- `runvil-runtime`, `execute/tests/suite/require/failures.rs`: a cycle lists its libraries under a Pack prelude that sets `table.concat`; with a call of `table.concat` in the chunk the text is `require cycle: replaced`.
- `tests/sandbox.rs`, more: eight calls of `pcall` and `xpcall` join the cases that give the same answer in a section VM and in a stock `Lua::new()`: no argument to each, `pcall` under `pcall`, and a handler that is missing, nil, a number, a table with a `__call`, and a table whose `__metatable` covers its `__name`.
  With the wrappers of `22a0992f` the test fails at the first, where `pcall()` raises nothing.
  A `pcall` around `pcall()` and around `xpcall(type, 5)` catches the refusal with the line of the call in front, in a section VM and in a stock `Lua::new()`.
  With the stock function called through a local of its stock name, that test fails with no position in the text, and the comparison fails at a call of `xpcall` through a local `guarded`, which then reads `'xpcall'`.
- `tests/sandbox.rs`, more: sixteen calls that fail with an argument error join the comparison with stock Lua.
  They are a call through a local and through a field of a table of the author's; `table.sort`, `table.concat`, `string.format`, `math.randomseed`, `tostring`, and `xpcall` under `pcall(f, ...)`; three method calls, one of them on a bad self; a replacement as the iterator of a generic `for`; a handler of `xpcall` that is a light userdata; and `setmetatable` and `getmetatable` through a local.
  With the name of the call left unread, so that each function has the one name of its field, the comparison fails, and so it does with the value of a method call counted and without the arm that names a light userdata.
  A test of its own holds the calls that differ from stock Lua, each with stock Lua's answer beside it: `local order = table.sort return order(5)`, a read of an unset global after `setmetatable(_G, { __index = string.format })`, `xpcall(function() error({}) end, string.format)`, and `callee(5)` for a table whose `__call` is `table.sort`.
  With the name in the library given under a tail call, that test fails.
  Two cases give the globals an `__index` that is a number and a `__newindex` that is a boolean, in the test of the failures under an Engine function; with debug info in the chunk of the guard both fail with `(local 'handler')` in the text.
  One case gives the metatable of strings a metatable whose `__index` answers for `__tostring`; with a plain read of the field in the chunk it fails, where `tostring('abc')` reads `indexed`.
- `tests/budgets.rs`: a VM is built under every sixteenth limit from 8,192 bytes below the heap after the Engine values are injected to the heap of the built VM, with 8 tables inside `args` and with 36, and each build passes or fails with `memory error: not enough memory`.
  A build that panics or ends the process does not return, so the test fails there.
  It took 8.7 s to 9.1 s in a debug build, in three runs alone on the tree of the twenty-fourth review at a load average of the machine near 25, and 19.1 s in the run of the tests of the whole workspace there.
  Without the growth of the stack in `SectionVm::new` it fails at 8 tables with the panic of `mlua` at 34 slots, with 37 tables in place of 36 it fails with that panic at 68 slots, and with the `mistyped` of the first form, which makes a second `Events`, the test process ends with `SIGABRT`.
  As many limits refuse one allocation as it has bytes, and the smallest that the test is for is the empty string of `Lua::type_metatable`, 25 bytes, so a step of 16 bytes meets it; a pass by one byte is under "What the build found".
- `tests/sandbox.rs`, more: three more cases of the comparison with stock Lua sort a list whose `__len` is behind 15 `__call` metamethods, which is called, compare two values whose `__lt` is behind 16, which is refused as `'__call' chain too long`, and sort a list whose `__len` gives 2,147,483,647, which is refused as `array too big`.
  With `CALL_CHAIN` at 14 the first fails, with 16 the second, and without the check of the length the third fails with `not enough memory`.
- `data-tests.rs`, more: of the several faults, `{ [true] = function() end }` is refused for its key.
  With the fault of the value taken first the test fails with ``unsupported value type `function` ``.
- `error_value-tests-raised.rs`, more: a field of the table's code that is not UTF-8 gives no fact, and the error keeps the table's `message`.
  With the read of the field failing on such text, the test fails with `mlua`'s text for it.
  The same test reads a `message` that is not UTF-8 with U+FFFD in it, and a table with a `kind` that is not UTF-8 as no error table; with either read strict again it fails.
- `tests/sandbox.rs`, more: a block that calls `tasks.cancel(5)` in a function held under the key `'\xff'` fails with the refusal of `tasks.cancel` on line 2, and `tasks.spawn('S', { ['\xff'] = 1 })` with the refusal of the key on line 1.
  With the traceback read as UTF-8 the first fails, and with the message read so the second, each with a prose that has no text of the failure.
  With a traceback that is not UTF-8 left out, the first fails with no line, where no test failed before, as a review found.
- `tools/tests-adhoc.rs`, more: a name of 60 letters and 40 bytes that continue a character is quoted as the letters, four U+FFFD, and `(100 bytes)`.
  With the walk back to the start of the text it fails with 59 letters, and with the name quoted from its lossy copy with `(180 bytes)`.
- `data-tests.rs`, more: a list that holds itself twice under a key that is no item converts to its items.
  Without the test of a table on its own path in the first walk, that walk goes on to the depth limit, and the test fails after 8 s with `the value is too large to convert`, where no test failed before, as a review found.
- More cases, each for a change of one line that a review made and that no test failed for.
  `data-tests.rs`: with a memory limit of 4 MiB, a list of one item that holds five references to one string of 1 MiB under a name is too large in 8 VMs, with a string as its item and with a function.
  With the text that the conversion does not read left uncounted in the first walk the value converts, and in the second walk the function is named.
  A table that `json.array` marked and that holds a list with a gap under a name converts to an empty list, and a list of a function that holds a weak table under `true` is refused for the function.
  With the mark left out of the choice of what a table reads the first fails with the gap, and with the weak table that is not read taken as a fault the second fails with `value[boolean] is a weak table`.
  `messages-tests-view.rs`: a list that holds a view of a record 127 deep under a name converts to its items, and beside a function under index 1 such a view under `true` leaves the function named.
  With the depth of what is not read counted, the first walk refuses the first and the second walk names `value[boolean][1]` as nested too deep in the second.
  The size of the record of `system("be terse")` is one level, 3 values, and 25 bytes; without the bytes of the keys it is 14.
  `iteration-tests.rs`: four views that share a `__mode` of 1 MiB and one byte are refused with 4194308 bytes scanned, the three scans made and the fourth; with the limit and the last scan added it reads 5242881.
  `coro.rs`: `tasks.join` refuses an empty weak set as a weak table; without the check before the first read it fails with `tasks.join requires at least one task`.
  The options of `tasks.spawn` and of `tasks.join` that their `__pairs` makes weak, with an `__index` that takes the weakness off again, are refused in the name of the call; with the first option read unchecked each goes on to its yield.
  `tests/sandbox.rs`: a write to an undefined global that a handler table of `_G` hands to `string.format` names the function `newindex` as stock Lua does, and with the guard known by its `__index` alone it names `string.format`.
  A sort of a table whose `__len` is a table with a `__name` fails with `attempt to call a Named value` as in stock Lua, and with the `__name` of the metatable left unread in the Engine's refusal with `a table value`.
  A list that its comparison function empties and gives a `__newindex` that calls `error('boom', 3)` fails with the line of the author's call in front, here and in stock Lua; with the list looked at once, before the sort, the text is `boom`.
  `tests/json/errors.rs`: a key of 64 letters is quoted whole.
  `tests/sys_and_var.rs`: a write to `var` of a weak table, of a table that holds a view that leads to one, and of a table under a weak metatable is refused with its path and stores nothing; with a weak table read as its own data in a write to `var`, the first is stored.
  `data-tests.rs`, more: with a memory limit of 64 KiB, a list of one item that holds 1,171 references to one table of six numbers under a name is too large in 8 VMs, with a string as its item and with a function.
  With the values that the conversion does not read left uncounted in the first walk the value converts, and in the second walk the function is named.
  A list of a function that holds a thread, or text that is not UTF-8, under `true` is refused for the function; with a value that is not read taken as a fault it is refused for the thread, and with text that is not read tested for UTF-8, in the words of `mlua` for a byte array.
  `coro.rs`, more: options of `tasks.spawn` that the read of `args`, or of `item`, makes weak, with an `__index` that takes the weakness off again, are refused before the next read; with the read of `item` or of `index` unchecked the call goes on to its yield.
- More cases, each for a fault that the review of pull request #78 found.
  `coro.rs`: options, a Task handle, and a set of tasks that are not weak and take `item`, `task`, and a member from a weak table are refused in the name of the call, with `a table whose __index leads to` in front of the words of a weak table.
  A handle whose `__index` is a table that lacks `task`, under a metatable with weak values, is refused in the words of that table, and options whose `__index` is a string are refused when the `__index` of the metatable of strings is a weak table and when that metatable has weak values.
  A handle that takes `task` from a table that holds it is read, whatever lies past that table.
  Options behind 2000 tables that lack the field are refused, and behind 2001 the call raises Lua's `'__index' chain too long; possible loop`; behind three views the two counts are 1997 and 1998, and a handle that is its own `__index` raises Lua's error.
  Options behind 65 tables that share a `__mode` of 1 MiB, which makes none of them weak, are refused with 68157440 bytes of `__mode` to scan.
  Without the walk the test fails at its first case, where the call goes on to its yield.
  `tools/tests-offering.rs`: an array with no entry of its own, a `__len` that gives 1, and a weak table as its `__index` is refused in the name of the verb; without the walk the offer is recorded.
  Under a memory limit of 4 MiB, an array of 512 entries that the last of 1,024 tables behind it holds is taken, and one of 513 is refused with the 524,288 tables that one call follows; without the count both are taken.
  `globals-tests.rs`: the lookup of `prose` refuses a global that `_G` lacks when the `__index` of the author's metatable is a weak table and when that metatable has weak values, and reads a global that `_G` holds, `args`, and a global that a table or a function of the author's gives.
  Without the walk the read under the weak `__index` gives `1`.
  It refuses a global whose weak table is the last of 2,001 tables, the last that Lua asks; with the walk one value shorter the read gives `1`.
  Under a memory limit of 4 MiB, one `prose` reads a global through 1,024 tables 512 times, and the next read is refused; with a budget for each read, and without the count, all 513 are answered.
  `models_loop-tests.rs`: a loop with no compactor is refused when `compactors` takes `fail` from a weak table and when `compactors` is one, a loop is refused when `sys` takes `taskid` from a weak table, and a loop with a compactor of the author's, or with tables that are not weak, starts.
  Without the walk the first five start, and the sixth is refused by the check of the table given.
  `messages-tests-view.rs`: with a memory limit of 1 MiB, a builder takes a record of 1,048,576 bytes of text, whose content and whose argument are one string of 524,262 bytes in the heap, and `append` takes a view of it; the builder refuses the record of 1,048,577 bytes, and the list keeps its two records.
  Without the limit the builder takes that record.
  `tests/sys_and_var.rs`: a `var` global that holds a table whose `__eq` raises fails the read-back as a reassigned `var`; with `Table::equals` the read-back fails with the failure of the `__eq`.
  `tests/require.rs`: a library that returns a table whose `__eq` returns `true` loads once, the second `require` returns the saved table, and the `__eq` does not run; with a table as the mark the second call raises `require cycle: /a`.
- More cases, each for a fault that the review of the whole change found.
  `tests/sandbox.rs`: the comparison with stock Lua keeps the position of a failure: the position of the case's own chunk reads `line N: `, with N the line of the case, so a failure with a position in one Lua and none in the other is a mismatch.
  With every refusal of a replacement raised with no position the comparison fails, where no test failed before.
  The test of the calls that read otherwise has the position of each call beside its name: a replacement that is tail-called refuses with no position, where stock Lua has the line of the `return`.
  A test of its own holds the failures that Lua raises under a replacement or under the guard of the globals and that read otherwise than in stock Lua, each beside stock Lua's text: `string.rep` as the `__index` of a joined list and as the `__lt` of two sorted values, `string.rep` as the `__index` of the globals, a number as that `__index` and a boolean as the `__newindex`, and a handler table of the globals that hands a write to `string.format` and a read to `string.rep` and to `string.format`.
  `coro.rs`: options whose `__index` is the globals are refused when the `__index` that the author gave the globals is a weak table that holds the `item`.
  `tasks.cancel` of the globals, and of a table whose `__index` is the globals, is refused when the metatable that the author gave the globals is a weak table.
  A handle reads `task` through the globals from an `__index` of the author's that is a function.
  A handle is refused for a weak table 2000 tables past the author's `__index`; with 2001 the call raises Lua's `'__index' chain too long; possible loop`, and with a way that comes back to the globals Lua's `C stack overflow`.
  A handle that holds `task` itself is read with a weak table as its `__index`: the refusal names the integer that the field holds.
  `pcall` with no argument, `xpcall` with one, `models.infer` with two, and an answer of `models.infer` that fails with a string, call none of the globals `select`, `tostring`, and `type` that the block replaced; without the locals `select` and `tostring` of `__impl_coro.lua` the test fails.
  `globals-tests.rs`: a global whose weak table is 2,001 tables past the author's `__index` is not refused, and Lua ends the read with `'__index' chain too long; possible loop`.
  With the walk one value longer past the guard, or one shorter, that test and the test of `coro.rs` fail.
  Under a memory limit of 4 MiB, with a `__mode` of 1 MiB on the metatable of the author's metatable of the globals, one `prose` reads a global four times and the fifth read is refused, with 5242880 bytes of `__mode` to scan against 4194304.
  `tools/tests-offering.rs`: a view of a table with a gap is refused for the key 5 in every VM and its `__len` is not asked, and a view of a weak table is refused as a weak table.
  Over 16 VMs, a Pack prelude's table global with a gap is refused for the key 5, its weak table as a weak table, and its list of two tools is offered.
  The test of a `__mode` past the budget compares every offer that the two verbs recorded, where it read the last one, which a call that offered nothing left as it was.
  `iteration-tests.rs`: `next` refuses `0/0` and `-(0/0)` as the key to go on from.
  `tests/json/errors.rs`: a key of 65 letters is quoted by its first 64 and `(65 bytes)`; with the cut one byte later it is quoted whole.
  `tools/tests-adhoc.rs`: a name of 61 letters and 39 bytes that continue a character is quoted as the letters, three U+FFFD, and `(100 bytes)`; with a step back over four bytes it is quoted as 60 letters.
- More cases, each for a fault that the second review of the whole change found.
  `coro.rs`: `tasks.cancel` reads a handle whose metatable has weak keys alone, and a handle that takes `task` from a table that lacks it under such a metatable, and refuses that second handle where the metatable has weak values.
  A handle whose `__index` is a table that holds `task`, under a metatable with weak values, is read.
  With a `k` taken for a metatable that loses fields six tests of the crate fail, and with the metatable of every table on the way tested before the look for the field, two.
  A handle is refused for a metatable with weak values 1,999 tables on, and with 2,000 the call raises Lua's `'__index' chain too long; possible loop`; so it does for options that come to a string 1,999 tables on, where the metatable of strings has weak values.
  With the last value asked for its `__index` two tests fail, and with the last string asked, one.
  `tasks.cancel` of the globals is refused where the author's metatable has weak values, and reads the handle where it has weak keys alone.
  A handle whose `__index` is a function is read, with a weak table as the author's `__index` of the globals; with a function passed wherever the check meets one, the test fails.
  `tasks.cancel` of the globals is refused where the author's `__index` is a string and the `__index` of the metatable of strings is a weak table; with an author's `__index` that is no table taken for the end of the read, the test fails.
  A handle 1,999 tables before the globals is refused for a weak table that is the author's `__index`, and with 2,000 the call raises Lua's error; with the guard entered at the last value the test fails.
  The test of the globals that a block replaced has a join of one task id, which reads its whole set; without `ipairs` among the locals of the `tasks` chunk it fails, where no test failed before.
  `globals-tests.rs`: the lookup of `prose` refuses a global where the author's metatable has weak values, and reads it where that metatable has weak keys alone.
  `proxy.rs`: the read through views takes a table under a metatable with weak keys alone as its own data, and the scan of the `__mode` above a metatable goes past a `k` and ends at the first `v`.
  `tests/require/environment.rs`: after `setmetatable(tasks, { __mode = 'v' })` the load of a library fails with the refusal of a weak `tasks` table; without the refusal the library loads and the test fails.
  `tools/tests-offering.rs`: an array that is a view with a `__len` that raises is offered, so the `__len` of a view is not asked; with the `__len` of the view asked the test fails.
- More cases, each for a fault that the third review of the whole change found, or for code that it found no test for.
  `coro.rs`: a handle behind 1,000 views that end at the globals with no entry is refused for a table with weak values that is the author's `__index` of the globals; the views are tables on the way since the fifth review, and with no table with weak values refused past the table given the test fails.
  A handle that takes `task` from a table with weak keys alone is read, and so is a handle whose `__index` is a string where the metatable above that of strings has weak keys alone; with a `k` taken for weak values in either place a test fails.
  Options that come to a string 1,998 tables on are refused for a metatable of strings under weak values; with the string taken for the last value one table early the test fails.
  One check is refused past 64 MiB of `__mode` in three shapes of 65 scans of 1 MiB: of the tables on the way, of the metatable above each of their metatables, and of the metatable above that of strings; with the scan above a metatable of the way or above that of strings left uncounted the test fails.
  `iteration-tests.rs`: `pairs` refuses a table with a `__pairs` whose metatable has weak values, and walks by the `__pairs` where that metatable has weak keys alone; with the `__pairs` asked first the test fails.
  `tests/sandbox.rs` holds the print of a `__name` to its first zero byte, in two tests of the series; with the name cut one byte later both fail.
  `tools/tests-offering.rs`: the key 0 is a key outside the array; an array that a `__len` or an `__index` puts under a metatable with weak values is refused after that call; and an array that is a view is counted by the entries of the table behind it, whose own `__len` and `__index` raise and are not asked.
  With the key 0 taken into the array, with a weak metatable passed after a call, and with the `__len` of the table behind a view asked, the test of each fails.
  `data-tests.rs`: 1,024 references to one way of 1,000 views are too large by their views alone, with a function beside them and with none; with no charge for a view in the first walk or in the second, the test fails.
  A table on its own path, and one 127 levels deep, that a list leaves out are no faults; with either reported for a table that the conversion does not read, the test fails.
  `messages-tests-view.rs`: `messages:replace` refuses a record of 801 bytes of text under a ceiling of 800; with no limit on a record there the test fails.
  `tests/sandbox.rs`: nine items sorted by a `__lt` of two keys, and `{ 2, 1.0, 1, 1.0, 1 }` sorted by `<`, keep the order of the items that compare equal, beside the list that a comparison function sorts; with a tie taken from the right run in any of the three loops of the merge the test fails, and so it does with a loop that reads one item past the left run.
  The refusal of `%p` under a `pcall` has the line of the call in front; raised at level 0 it has none, and the test fails.
  Five more cases of the comparison with stock Lua sort a number and a table whose `__lt` is `false`, sort a list that its `__lt` empties and gives a `__newindex` that calls `error('boom', 3)`, sort two strings by `string.rep`, sort and walk a weak list, and join a list whose `__index` joins it again, which fails with `C stack overflow` in both.
  With a list taken for plain by its first item, and with the plain loop of the merge for every list, the comparison fails.
  `table.sort({ 1, {}, 'x' })` reads `attempt to compare table with number`, as "Known" tells.
- More cases, each for the fault that the fourth review of the whole change found, or for code that it found no test for.
  `coro.rs`: a handle behind 2,000 views is read, a weak handle behind 2,000 views is refused, and behind 2,001 the call raises Lua's `'__index' chain too long; possible loop`; with the way of the check one value short or one value long, the test fails.
  A set that holds its first member, and takes the second from a table with weak values, is refused; with every member checked for the index 1 the test fails.
  `tools/tests-offering.rs`: a table among the entries is refused before a key outside the array, a key outside the array before an entry that a `__len` counts and no read gives, and that entry before one that names no tool; with the second pair or the third in the other order the test fails.
  An array whose second entry comes from a table with weak values, two tables on, is refused; with every entry that the array lacks asked for the key 1 the test fails.
  `tools/tests-adhoc.rs`: the unknown key of `tools.adhoc` that comes first in the shared order is named in 16 VMs; with the first unknown key that the walk meets named, the test fails.
  `data-tests.rs`: a string key that is not UTF-8 is the fault named where it comes first, and what the key 0 of a list holds is not read and is no fault; with such a key taken for no fault, and with the key 0 read, the test of each fails.
  `tests/sandbox.rs`: the two `__name` cases have two zero bytes; with the name cut at its last zero byte both tests fail.
  `iteration-tests.rs`, `collection.rs`: with no scan counted by the read through views of a walk, the tests of a `__mode` past the budget of `pairs` and of `tasks.fanout` fail.
- More cases, each for a fault that the fifth review of the whole change found, or for code that it found no test for.
  `coro.rs`: `tasks.cancel` reads a handle that is a view of a table with weak keys alone, and one that is a view of a table which holds `task` under a metatable with weak values; both fail on the tree before the fix.
  A weak handle behind 2,000 views is refused in the words of a table on the way, and a table that lacks `task` under a metatable with weak values, behind 2,000 views, raises Lua's `'__index' chain too long; possible loop`; with the metatable of the last value asked the test fails.
  A handle whose metatable and the metatable above it have 33 MiB of `__mode` each is refused past the 64 MiB of one check; with the scans of the table given left uncounted, and with the table given passed where the count refuses it, the test fails.
  `error-tests.rs`: `userdata: (nil)` is a raised value where the machine is not Windows, and `got: (nil)` stays, as the first text does on Windows; with `(nil)` taken for an address after any name, on Windows too, or nowhere, the test fails.
  A name with a line break keeps its text, with `(address)` in the place of the address; with such a name taken for a plain one the test fails.
  `tests/sandbox.rs`: `error(json.null)` as a block fails with `error object is a userdata value`, which the fix changes on Linux alone.
  The comparison with stock Lua sorts two tables under one metatable whose `__lt` is `false`, and a table with a `__lt` beside one with none in both orders, and it names a type in the refusal of a comparison function and of a `__len` by a `__name` up to its first zero byte.
  With the sort asking only about two values of two types, with the right value asked for its `__lt` first, and with the name of a type never cut, the comparison fails.
  `table.concat` names a failure that a `__close` handler received `userdata`, and a `__len` that is `messages` a `MessageList value`; with such a failure named `error`, and with no `__name` read for a userdata, the test of each fails.
  `iteration-tests.rs`: `next` with a NaN as the key refuses a table that has a table key, and a weak table, in the words of the table; with the key refused first in either the test fails.
  `tests/sys_and_var.rs`: a nil written to a name that is not UTF-8, and to a name of a list, is no error; with a nil refused as a write is, the test fails.
- More cases, each for a fault that the sixth review of the whole change found, or for code that it found no test for.
  `tests/sandbox.rs`: after `up = string.upper`, `string.again = string.rep`, and `floor = math.floor`, four calls that give the function no name fail with its stock name in 16 VMs, and the copies hold no function under two names; with no copies, and with a copy of the globals alone, the test fails.
  A traceback names a stock function that a sort calls by its stock name, and a function of the block that two globals hold by the line that defines it, in 16 VMs; with no copies the test fails.
  `coro.rs`: a way that comes back to a string, and a table that is its own `__index`, raise Lua's `'__index' chain too long; possible loop`, where the scans of a way that went round pass the budget; with the way followed past a value that it has met, and with the table given left out of those values, the test fails.
  65 tables whose metatables share one table above them, which has 1 MiB of `__mode`, are refused past the 64 MiB of one check, so a `__mode` is scanned each time.
  `tools/tests-offering.rs`: an array that its `__len` makes weak, one that the `__index` function of an entry makes weak, and one that an `__index` function of the globals makes weak are each refused; with the test of the array after a read left out where the `__index` of the array is a table, the test fails for the third.
  `error-tests.rs`: `userdata: 0` is a raised value where the machine is not Windows, and `got: 0`, `a userdata: 0`, and `userdata: (nil)` behind a position stay; with either text of the null pointer left out, with one taken after any name or after a name that ends in `userdata`, and with one taken on Windows too, the test fails.
  The cases for code that had no test: a table under a metatable with weak values is refused by `next`, by `pairs` of a view of it, by `tasks.fanout`, by `tools.offer`, by the array of a parameter of `tools.adhoc`, by `json.encode_lines`, and by `markdown.render` and `markdown.select`, and a `__mode` of `KV` or of `V` makes no table weak.
  The table given to a read by key is refused under a metatable with weak values although it holds the field, the options of `tasks.spawn` are read through a view, and a parameter of `tools.adhoc` whose name is not UTF-8 is refused.
  The `__index` function of a weak table on the way of a read has not run when `tasks.cancel`, `tasks.join`, `tools.offer`, a `prose`, or `models.loop` refuses the read.
  With each of those refusals taken out, with upper case read as a mode, and with the check made after the read in each of the five, the test of each fails.
- More cases, each for a fault that the seventh review of the whole change found, or for code that it found no test for.
  `tests/sandbox.rs`: a stock function that is the handler of an `xpcall` answers as in stock Lua, with its stock name; with the handler called by a variable the test fails.
  A traceback names `jump` and the Engine's `xpcall` that a sort calls by the names of their globals, where the block holds each under another global and has taken its own global away, in 16 VMs, and the copies hold no function under two names with the Engine's global functions among them; with the copy of the globals not written the test fails.
  `coro.rs`: a way from the metatable of strings to a string, with no table between, raises Lua's error for the length of the way; with a string left out of the values met the test fails.
  `error-tests.rs`: `userdata count: 0` and `userdata: 10` stay; with a name that only starts with `userdata`, and with an address that only ends in `0`, the test fails.
- More cases, each for a fault that the eighth review of the whole change found, or for code that it found no test for.
  `tests/sandbox.rs`: the copy of the globals holds each of the Engine's eight global functions under its name, in a VM that has `require`; with a plain write of the global in the place of any of the eight the test fails.
- More cases, each for a fault that the ninth review of the whole change found, and the test of the cancel flag at a metatable.
  `tests/sandbox.rs`: an `error()` in a metamethod that a replacement calls fails as `<no error object>` on the line of the raise, for each of the six calls, and so does an `error()` of the block itself; with a failure told by its raised value the test fails.
  `data-tests.rs`: a read that fails is returned as it is whatever fault the value has; with the second walk made after any failure the test fails.
  `tests/cancellation.rs`: under a set cancel flag, `json.encode`, `pairs`, and `tasks.join` of a table with a metatable each end the block as canceled, in blocks too short for the hook to run, and each runs on with no cancel; with no read of the flag in `MetaNames` the test fails.
  No test holds the count of the looks of an offer for an entry that its array lacks: Lua gives no count of them, and the review's measure is under "The problem".
- More cases, each for a fault that the tenth review of the whole change found, or for code that it found no test for.
  `tests/cancellation.rs`: `json.encode` with options that have a metatable ends the block as canceled under a set flag, and each of the three reads of a `MetaNames` fails with the error of the hook; with the `__mode` of the options read with no read of the flag, with the flag read before a `__mode` alone, and with it read before the other two fields alone, the test fails.
  `iteration-tests.rs`: `next` and `pairs` refuse a weak table under a metatable with weak values in one text; with the words of `pairs` as they were the test fails.
  `data-tests.rs`: under a budget of 8,192 values, a table of 10,000 values that sits past the depth limit under a key that the conversion does not read, and an unread list that holds the table on the path twice, cost neither walk its budget; with either walk going on into an unread table past the limit, and with the second going on into one on the path, the test fails.
  `messages-tests-view.rs`: 70 views of a record of 4,096 bytes that the conversion does not read are too large for 262,144 bytes of text, beside a fault and without one; with an unread view left out of the count of either walk the test fails.
  The tests of the set of the tables with no `__mode` went out with the set: the two tests of the seventh review, the three of the eighth, and the cases that three more tests had for it.
- More cases, each for a fault that the eleventh review of the whole change found.
  `tests/sandbox.rs`: a join from the second index of a list of two strings, a number, a value with `__tostring`, and a string joins the elements from that index; with the loop of the join started at index 1 this test and the comparison with stock Lua fail.
  `data-tests.rs`: with the collector stopped, a second conversion of a table with a boolean key, a key that is not UTF-8, and 1,000 float keys leaves the Lua heap at the size it had; with a table made for each refused key the test fails.
  `tests/cancellation.rs`: the test of a canceled Engine function compares the outcome with `assert_eq!`.
  `data-tests.rs`, less: the case of a table past the depth limit under an unread key went out of the test of what a list holds beside its items, since the test of an unread table holds it under a budget.
- More cases, each for a fault that the twelfth review of the whole change found, or for code that it found no test for.
  `tests/sandbox.rs`: in the VM of a block, which has the coroutine shims, under a memory limit of 4 MiB, a list of 79,999 integers and a table with `__tostring` joins to 388,890 bytes beside a held string of 0, of 16,000, and of 32,000 bytes; with the join of the tree before the twelfth review, and with the list of the stock call first filled by `table.move`, the test fails.
  The eleventh review's test of that join, in a VM without the shims, went out for it.
  `tests/sandbox.rs`, more: the comparison with stock Lua has a join from the second index of a list that ends in a boolean; with a boolean put into the list of the stock call the comparison fails.
  `data-tests.rs`: under a memory limit 256 KiB above the heap in use, a table that holds a list with a gap and a view of 50,000 items is refused for the gap in each of 16 VMs; with the copy of a view made in the first walk the test fails.
  `tests/cancellation.rs`: under a set cancel flag, `tasks.fanout` over a collection with a metatable and `tools.offer` of an array with a metatable each end the block as canceled, and each runs on with no cancel; with the failed read of the flag swallowed in the read of a collection, and in the first read of the array, the test fails.
  `tests/cancellation.rs`, more: a `__len` and an `__index` of an offered array that set the cancel flag each end the block as canceled, at the test of the array after that call; with the failed read of the flag swallowed in that test the new test fails.
  The thirteenth review found that the case of the `__index` could not fail, and it now can, as the next list tells.
  `tests/require/environment.rs`: under a set cancel flag, the load of a library fails as canceled at the metatable of a `tasks` table that has one; with the failed read swallowed in the build of the library's environment the test fails.
  `prelude-tests.rs`: under a set cancel flag, the install of a prelude fails with `runtime error: lua execution canceled` and defines no global; with the failed read swallowed in the read of the prelude's globals the test fails.
- More cases, each for a fault that the thirteenth review of the whole change found, or for code that it found no test for.
  `tools/tests-offering.rs`: an array whose `__len` is a table with a `__call` is refused in the name of the verb, as `a table whose __len is of type table, not a function`; with such a `__len` taken the test fails.
  `tests/cancellation.rs`: the test of a cancel inside the code of an offered array runs in a VM that has the Pack which the `__index` names, and each of its two arrays is offered where its code sets no flag; with the failed read of the flag swallowed in the test of the array after a read through the `__index` alone, the test fails.
  `tests/cancellation.rs`, more: under a set cancel flag, `next` of a table with a metatable, `pairs` of a table whose metatable has a `__pairs` and a metatable of its own, `tools.adhoc` with attributes that have a metatable and with the array of a parameter that has one, and `markdown.render` of a table with a metatable each end the block as canceled, and each runs on with no cancel; with the failed read swallowed in the place of each, the test fails.
  `models-tests.rs`: under a set cancel flag, `models.use` with options that have a metatable fails with `lua execution canceled` and selects nothing, and it selects the role with no cancel; with the failed read swallowed in the test of the options, the test fails.
- More cases, each for a fault that the fourteenth review of the whole change found, or for code that it found no test for.
  `tests/cancellation.rs`: under a set cancel flag, `table.sort` of a list of 20,000 integers that one call makes ends the block as canceled before the first call of its comparison function; with the copy of the list made by one call of `table.move`, the test fails.
  `tests/cancellation.rs`, more: under a set cancel flag, `tools.adhoc` with parameters that have a metatable, and `messages:append` of a record that holds a table with a metatable, each end the block as canceled, and each runs on with no cancel; with the failed read swallowed in the read of the parameters, and in the first walk of the conversion, the test fails.
  `tools/tests-offering.rs`: an array whose `__len` is a string is refused as `a table whose __len is of type string, not a function`; with a `__len` that is no table and no function taken, the test fails.
- More cases, each for a cost that the fifteenth review of the whole change found, or for code that it found no test for.
  `tests/sandbox.rs`: a `%p` behind a `%s` is refused before the `__tostring` of that argument runs, and before the stock function gets the part in front of the `%s`, whose `%d` it would refuse; with no look through the conversions that follow, with that look made after the part is given, with a look for a `%p` that has no flags alone, and with no refusal of a `%p` in the walk, the test fails.
  `tests/cancellation.rs`: under a set cancel flag, `tasks.spawn` with options whose `__pairs` takes their metatable off, `models.loop` with a compactor, and `models.loop` with no compactor, a `sys` that the block made, and a `compactors` that has a metatable each end the block as canceled, and each runs on with no cancel; with the failed read swallowed in the check of the options before the walk of their keys, in the read of `sys.taskid`, and in the read of `compactors.fail`, the test fails.
  `tests/cancellation.rs`, more: under a set cancel flag, a render of prose that names a global which is not set ends the block as canceled, and it renders with no cancel; with the failed read swallowed in the read of that global, the test fails.
  `tests/cancellation.rs`, more: a hook counts the instructions of one sort of 64 numbers and aborts a second sort of an equal list 64 instructions before that count, and the list is then written in part; with the result of such a sort written back by one call of `table.move`, the abort leaves the list as it was, and the test fails.
  `tests/sys_and_var.rs`: a table in the place of `var` whose `__eq` returns true fails the read-back as a reassignment; with a comparison that calls the `__eq` and drops its failure, the test fails.
- More cases, each for code that the sixteenth review of the whole change found no test for.
  `tests/sandbox.rs`: a `%p` right behind a `%s`, and one behind a `%s` and a `%d`, are refused before the `__tostring` of the argument runs too; with a look that starts one byte late, and with a look that ends at the first conversion it reads, the test fails.
  `tests/cancellation.rs`: under a set cancel flag, `json.encode_lines` of a list with a metatable and with options that have one, `markdown.render` of a list that holds a block with a metatable, and `json.encode` with `debug` of a table with weak keys each end the block as canceled, and each runs on with no cancel; with the failed read swallowed in the read of the list of `json.encode_lines`, in that of its options, and in the read of a block, and with no read of the flag in the check of a table that a read through views refuses, the test fails.
  `tests/cancellation.rs`, more: the block of that render of prose gives `_G` no metatable; with no read of the flag at the guard of the globals, the test fails.
  `tests/sandbox.rs`, more: a format with a `%%p` and a `%% p` behind a `%s` whose argument has a `__tostring` gives `%p` and `% p`; with a look that refuses by its pattern alone, with no walk of the conversions behind it, the test fails.
  `tests/sandbox.rs`, more: a hook counts the instructions of a format of 4, of 8, and of 12 times `'%s %%p '`, each argument with a `__tostring`, and the count grows by one amount from each to the next; with the look made again at each such argument, the test fails.
  `tests/sandbox.rs`, more: under a memory limit that has room for half of the copy that the Engine makes of a `__name` up to its zero byte, a `%s` of the value alone fails with `not enough memory`, and with a `%p` behind it the format is refused for the `%p`; the next entry has the other cases of that test.
- More cases, each for a fault that the seventeenth review of the whole change found, or for code that it found no test for.
  `tests/sandbox.rs`: under that memory limit, `string.format('%d %s', 'x', value)` raises the stock function's refusal of the `%d`, and `table.concat({ 'a', value })` the refusal of a table in stock Lua's words, each with no copy of the name; with the text made in the walk of the format, and with the text made for a table of a join, the test fails.
  `tests/sandbox.rs`, more: a `%p` behind a `%s` of a string is refused before a `__tostring` of the metatable of strings runs; with no look at a string, the test fails.
  `tests/sandbox.rs`, more: a format of 4 and of 8 times `'%s p '`, each argument with a `__tostring`, takes the same count of instructions more than one of `'%s q '`; with the two searches for a `p` made again at each such argument, where the rest was searched and no `%p` found, the test fails.
  `tests/cancellation.rs`: under a set cancel flag, a write of a table with a metatable to `var`, `markdown.select` and `markdown.section_or` of a list with one, `markdown.section` of a list that holds a section with one, `tools.adhoc` with a schema that holds a table with one, `messages:user` with a `meta` that has one, and `messages:replace` with a record that has one each end the block as canceled, and each runs on with no cancel; with the failed read swallowed in each of those seven calls, the test fails.
  `tests/cancellation.rs`, more: the test of a render of prose has a block whose global is a table with a metatable, which the render converts to data, in the place of the block that gave `_G` an `__index`; with the failed read swallowed in that conversion, the test fails, and the block that gives `_G` no metatable fails for every change that the old block failed for.
  `tests/cancellation.rs`, more: a cancel that is set after a block has yielded `tools.call`, `tasks.spawn`, or `call` with a table that has a metatable refuses the request when the Engine parses it, in the words of the conversion, and with no cancel the request is parsed; with the failed read swallowed in the conversion of the arguments of `tools.call`, of the `item` of a spawn, and of the arguments of `call`, the test fails.
  `tests/cancellation.rs`, more: a cancel that is set while `tasks.fanout` waits on its arm ends the block as canceled when the arm is delivered as `tool_loop_exhausted` and its item has a metatable, and with no cancel the block returns the stub of that arm; with the failed read swallowed in the conversion of the item, the test fails.
- More cases, each for code that the eighteenth review of the whole change found no test for.
  `tests/sandbox.rs`: a format of 8 times `'%s %%p '` takes the count of instructions of one of 8 times `'%s %%q '` where each argument is a table with no metatable; with a look made at each such argument, and with one look made at the first such argument, the test fails.
  `tests/sandbox.rs`, more: the count of instructions that a format of 4 times `'%s p '` takes more than one of `'%s q '` is not zero, so the test of the two searches does not pass where the hook counts nothing.
  `tests/sandbox.rs`, more: a failure that a `__close` handler received prints as its message by `tostring`, by `%s`, and by a join, in a test that `50fd7841` has; with the text not made by `tostring`, with the text not made by `table.concat`, and with the text of such a failure made of its type, the test fails.
  `tests/cancellation.rs`: a cancel that is set after a block has yielded `tools.call` with a list that holds itself in front of a table with a metatable refuses the request in the words of a cancel, and with no cancel in those of a table that holds itself; with the failed read swallowed in the walk that names the fault of a conversion, and with that walk made with no read of the flag, the test fails.
- More cases, each for code that the nineteenth review of the whole change found no test for.
  `tests/sandbox.rs`: a format of 8 times `'%s '` in front of 8 times `'%%p '` takes the count of instructions of one with the 8 times `'%%p '` in front, for a table with no metatable and for a table whose `__name` has a zero byte in it, in the place of the eighteenth review's comparison with `'%%q'`; with a look made at each such argument or once at the first of them, and with a walk of the rest that no search goes in front of made there, the test fails.
  `data-tests.rs`: a value with no view, and one whose only view a function reads, convert in one walk, and a value with a view of a table in two, by a count of the walks in a test build; with every value walked twice, the test fails.
  `data-tests.rs`, more: a chain of 127 tables whose last holds the first is refused as `recursive table detected`; with the depth asked in front of the path in the walk that names the fault, the test fails.
  `tests/cancellation.rs`: under a set cancel flag, `json.encode` of a list that holds a table with a metatable, `json.encode` in debug mode of such a table under a key that is no string, `markdown.render`, `markdown.section_or`, and `markdown.select` of a section whose `blocks` have a metatable each end the block as canceled; with the failed read dropped at an item of a list, at a value of the debug form, at the visit of a block, at the list of a section, or at a block of a lookup or of `markdown.select`, the test fails.
  `tests/cancellation.rs`, more: a cancel that is set after a block has yielded `execute` or `tasks.spawn` with `args` that hold a table with a metatable, and one that is set before the Engine parses a batch of a model's calls whose `args` have one, refuses the request in the words of a cancel; with the failed read dropped at the `args` of `execute`, at those of a spawn, or at a call of the batch, the test fails.
- A test of the single load of the chunk of the `__concat`, for the fault that the twentieth review found.
  `error_value-tests.rs`: the build of the metatable of the error values takes as many bytes as a metatable that the test makes by one load of the chunk and one call of it, each in a VM of its own whose collector is stopped; with the chunk loaded by the binding's `eval` the test fails, by 606 bytes in each of 200 runs.
- A test and a case for code that the twenty-fourth review found no test for.
  `tests/sandbox.rs`: `refused .. {}` is the message of the error value and `table`; with the metatable of the error values built in front of the replacements, the test fails on the address of the table.
  `messages-tests-view.rs`, in the test of the nesting of a view: a view of a record 126 deep under one table, with a function under a later name, is refused for the function; with the view taken for one level deeper in the walk that names the fault, the test fails.
- A test and cases for code that the twenty-fifth review found no test for.
  `tests/markdown/views.rs`: with a memory limit of 1 MiB, a list that holds a chain of 100 views of one block 2,000 times is too large for `markdown.render`, and one that holds the block itself 2,000 times renders; with no value counted for a view that a walk of blocks passes, the test fails.
  `data-tests.rs`, in the test of several faults: a float key, a string that is not UTF-8, and a thread, each under a name in front of a function, is the fault that is named; with a float key, such a string, or a thread and a userdata taken for no fault in the walk that names one, the test fails.
  `data-tests.rs`, in the test of a table that holds itself through a view: a table that views alone hold in itself is refused where the conversion reads it, and a list that holds such a view under a name converts to its items within the values that a 64 KiB heap gives a walk; with the views kept on the path in the place of their data, in the walk that names a fault or in the first walk, the test fails.
  `data-tests.rs`, in the test of the bytes of text: five keys of 1 MiB in a table that a list holds under a name are too large under 4 MiB, with a string as the item of the list and with a function; with the key of an entry counted only in a table that the conversion reads, in either walk, the test fails.
  `data-tests.rs`, in the test of a shared chain of views: under a limit of 100 values a table behind 99 views converts and one behind 100 is too large; with six values spent for a view the test fails.
- Cases for code that the twenty-sixth review found no test for, or none that fails in every run.
  `data-tests.rs`, in the test of several faults: a userdata under a name in front of a function is the fault that is named; with a userdata alone taken for no fault in the walk that names one, the test fails.
  `data-tests.rs`, in the test of the second walk: a list that holds a view in front of a table, and a view whose data holds a table, are each walked twice and convert to the data of the view with that table, and a list that holds a view which leads back to itself converts to a list of one empty object in one walk; with whether a value holds a view taken from the table that a walk reads last, or with such a view refused, the test fails.
  `data-tests.rs`, in the test of a shared `__mode` and in the test of a shared chain of views: five references to a table with a `__mode` of 1 MiB are too large under 4 MiB in a table that a list holds under a name too, and under a limit of 100 values a list of one item that holds a table behind 97 views under a name converts to its item, and one that holds a table behind 98 is too large, each with a string as the item of the list and with a function; with nothing spent for the views and the modes of a table that the conversion does not read, in either walk, both tests fail.
  `messages-tests-view.rs`, in the test of the nesting of a view: a view of a record 128 deep, which the test puts into the list since no builder takes one, is refused as a `meta` by itself; with a value at the top that is no table taken for one that the conversion does not read, the test fails.
  `messages-tests-view.rs`, in the test of the budget of a view: two views of a record of 4,111 bytes of text convert under a limit of 8,222 bytes and are too large under 8,221; with one byte less spent for a view of a record than its form holds, the test fails.
- Cases for code that the twenty-seventh review found no test for.
  `tests/sandbox.rs`, in the comparison with stock Lua: with a `__len` alone added to the metatable of strings a sort of a string is refused as stock Lua refuses it, and so are a sort of a string that has a `__newindex` and a `__len` and no `__index`, and a join of a string that has a `__len` and no `__index`; with a sort that asks for no `__newindex` or for no `__index`, or a join that asks for no `__index`, the test fails.
  `data-tests.rs`, in the test of a list with a gap: a gap under a name of 100 bytes is named with 64 bytes of the name; with the whole name written into the place, the test fails.
  `data-tests.rs`, in the test of several faults: a userdata that is a key and a thread that is a key are each refused in the Engine's words; with either handed to the binding for its words, the test fails.
  `data-tests.rs`, in the test of what a list leaves out: a userdata under a key that is no item, beside a function, is no fault; with a userdata that is not read named as the fault, the test fails.
  `data-tests.rs`, in the test of the bytes of text: a list of one item with five names of 1 MiB each is too large under 4 MiB, with a string as the item and with a function; with the names of a list that the conversion reads left out of the count, in either walk, the test fails.
  `messages-tests-view.rs`, in the test of the budget of a view: in a list under 126 tables one view of a record of 4,111 bytes of text is refused for its depth, and 70 are too large for 262,144 bytes; with nothing spent for a view that nests too deep in the walk that names a fault, the test fails.
- Cases for code that the twenty-eighth review found no test for.
  `messages-tests-view.rs`, in the test of the values of a view: 217 lists of 50 views of a record under a name of a list, where the conversion does not read them, are too large with the list and its item, by their values, with a string as the item and with a function; with the values of a view that is not read left out of the count, in either walk, the test fails.
  In the same test, under a limit of 131 values, a list of a view and two numbers under 126 tables is too large; with the values of a view that nests too deep left out of the count in the walk that names a fault, the test fails.
  `data-tests.rs`, in the test of a list with a gap: a list whose items are in the part of the table that holds names converts, written from the first item to the last and written from the last to the first behind four names; with the largest item of a list taken for the item that the walk met last, the test fails.
  `data-tests.rs`, in the test of several faults and in the test of what a list leaves out: the key -1 alone is refused as a key that is no string, and beside an item what it holds is left out; with an integer key below 0 counted as an item, both tests fail.
  `data-tests.rs`, in the test of what a list leaves out: a marked table with no item that holds a view under a name converts to `[]`, and a weak table that is an item of a marked table is refused; with the copy of such a table made with no list marker, or with no item of a marked table read, the test fails.
  `data-tests.rs`, in the test of a value past the budget: a table with a gap that itself holds the values is too large; with the gap named before the entries are walked, the test fails.

Each new refusal was taken out of the code in turn, and the tests of `runvil-lua` run without it.
Without the weak-table refusal of `tools.adhoc` and `models.use`, of `json.encode`, of `tools.offer`, and of the conversion, the tests of each fail.
Without the cut at 64 bytes four tests of a long text fail, without the gap check seven tests fail, and without the second walk sixteen.
The test of a weak table past a gap failed in its first VM with `the value is too large to convert` before the walks left a weak table alone.

Probes that are not tests, each run once: the three measures of the conversion over 24 fresh VMs before the change, the stack overflow of a value 1000 deep before the change, and the times above in a release build.

More probes, each run once on the three commits made after the review, and none kept as a test.
A handle behind 1500 views and then 400, 500, and 501 tables that end in a weak table is refused, refused, and raises Lua's `'__index' chain too long; possible loop`.
A handle behind 1500 and 1999 views that end in a view whose `__index` is a function is read through that function, and behind 2000 it raises Lua's error.
A string as `__index` gives a field that the `string` table holds, a userdata gives nil, and a number and `json.null` raise Lua's `attempt to index`.
A set whose first member it holds, and whose end is read from a weak table, is refused, and so is a `sys` that is a weak table itself, in the words of a weak table.
A `var` global that holds a table with an `__eq` is refused by `tasks.spawn`, and the `__eq` does not run.
The record of the review, 140,000 bytes of content and as many of an argument under a memory limit of 262,144 bytes, is refused with 280,052 bytes of text.
Of the records that a builder, or `append` of a table, took within 130 bytes of a limit of 1 MiB, 485 in five shapes, `append` took a view of each, and the first record that a builder refused held 1 to 3 bytes more than the limit.
By the listing of `luac` 5.5.1, no function of an Engine chunk reads or writes a global: every such read is in the body of a chunk.

One more probe, run on an earlier tree of the change and not kept as a test, takes its answer from the collector and not from the check.
It makes ways of 0 to 2,003 tables from a fixed seed, with weak tables and tables under a weak metatable among them, and at their end nothing, a function, a number, a string, a weak table, a table under a weak metatable, or a table of the way again.
The function changes the way when a read calls it, in one of eleven manners, and each weak table and each weak metatable holds values that nothing else uses, so a collection takes them out.
It makes 6 to 65 reads of four keys on each way, twice: once with the collector stopped, and once with a full collection before each check and before each read.
Over 20,000 ways behind a table and 20,000 behind the globals, the two gave the same refusals and the same values: 1,419,224 reads, 500,893 of them refused and 154,108 answered by a function.
With the check of a weak table, of a weak metatable, or of the metatable of strings taken out, with the check made after the look into a table, and with no table asked past the one that the read is written for, a read gave one value with the collector stopped and another after a collection.
A reviewer of the second review wrote a probe of the same kind, with a model of the read that it took from `luaV_finishget` and from the collector and not from the check, and it was run again on the tree before the third review, where a metatable counts as weak by its values alone.
Over 24,127 random reads of two seeds the check refused no read that the model leaves to a collection unchanged and took none that a collection changes, but for a table given under a metatable with weak values that holds the field itself, which the read through views refuses by the rule.
Of the reads at the limit of 2000 values, six differed: each was a weak table behind 2,001 or 2,002 views, which the check refused on that tree and leaves to Lua's error since the fourth review.
That model took a table with weak keys alone on the way of a read for one that a collection changes, as the check did, so it did not find the fault of the third review.
A reviewer of the third review wrote two probes more, and both were run on the tree before the fourth review.
One reads `task` through 5,106 random ways of one to seven steps, of twenty kinds, with the collector stopped and after two collections: `tasks.cancel` gave one text in both for every way, 3,017 refused and 2,089 read, and it refused each of the 1,008 ways that a plain `h.task` reads otherwise after a collection.
The other is a model of the read written from `lvm.c` and from the rule, with a table on the way refused for weak values alone: over 6,844 reads by `tasks.cancel`, `tasks.join`, and `tasks.spawn`, with ways at the limit of 2000 values and past the guard among them, the check and the model gave one answer for each.
The four ways of that review with a table of weak keys alone are read, with the same value before and after a collection, and the handle behind 1, 999, 1,000, 1,500, and 1,999 views that end at the globals with no entry is refused in both.

## Verification

On the last tree, the change on `af336702`:

- `cargo nextest run --locked --workspace --all-features`: 4100 run, 4100 passed, 25 skipped.
  The run had `--no-fail-fast`, eight test threads, and a limit of 40 minutes for a test in the place of 180 s, for the load of the machine, which checked each commit of the change alone at that time.
  This run and the checks below it were made on a tree that differs from the last in this plan and in one decision page alone, and the format check was made again on the last.
  One run before the tenth review failed in `effect_loop::a_cancel_writes_one_dropped_answer_per_outstanding_effect` of `harness-runner`, a test of `master` that sets a cancel 50 ms of the clock after its start and expects two effects out by then, while clippy and this run held the load average of the machine near 50.
  The test passed five times of five alone, and the run passed whole when it was repeated.
  The first run on the tree of the twenty-fourth review failed in the same test and ended six tests of `build-xtask` at 180 s each, under the load of the machine, and stopped there, after 604 of the tests; its repeat passed whole, 4072 of 4072.
  The run had a build directory of its own: the one the machine shares between worktrees gave a test build of `runvil-runtime` a `runvil-types` of another branch.
- `cargo clippy --workspace --all-targets --all-features` with `CARGO_BUILD_WARNINGS=deny`: clean.
- `cargo fmt --all --check`: clean.
- `cargo doc --workspace --no-deps --all-features` and `cargo doc -p runvil-engine --no-deps`, both with `RUSTDOCFLAGS="-D warnings"`: clean.
- `cargo +nightly-2026-09-05 xtask api --check`: 0 violations for each facade, and each listing matches its `public-api.txt`.
- `cargo test -p build-xtask`: 204 passed.
- `node --test tools/docs-claims.mjs`: 3 passed.

`af336702` with the two plans alone runs 3991 tests, which pass but for the one that the check of each commit tells of below, so the change adds 109.
`50fd7841` with the two plans ran 3965, and the change added 107 there before the twenty-fourth review, which adds one test, as the twenty-fifth does.
`cc55a351` with the two plans ran 3965 too, and the change added 77 there: the review of the whole change adds four tests, the second review two, the third three, the sixth two, the ninth two, the tenth one, the eleventh one, the twelfth five, the thirteenth one, the fourteenth one, the fifteenth two, the sixteenth two, the seventeenth two, the nineteenth one, and the twentieth one.
The eleventh review added two, and the twelfth review's fix takes one of them out for a test of its own, as "Tests" tells.
The two tests of the seventh review and the three of the eighth were tests of the set of the tables with no `__mode`, and went out with it.
`92abc305` with the two plans ran 3957, and the change added 76 there: the five commits of `master` between the two add eight tests, and the move adds one, of a view of `tools.adhoc` that the collector can change.
`5d9c7bf8` with the two plans ran 4060: the twelve commits of `master` between the two change the tests of `harness-gateway-client`, `runvil-engine`, and `harness-runner`.

Each commit of the code was checked alone on `50fd7841` before the ninth review, in its order: the format check and clippy were clean, and every test of the workspace passed, 3966 at the first commit, 4051 at the address of a raised `json.null`, 4056 at the commit of the sixth review that kept the set, and 4058 at the names of the stock functions.
Those runs were made under `cargo test`, with the tests of `harness-plugin-loader` under `cargo nextest`.
`cargo test` runs the tests of one binary in one process, and with those of `harness-plugin-loader` it ran the tree of the eighth review with the 4058 passes and the 25 ignored tests that `cargo nextest` reported.
A test of `harness-plugin-loader` counts the loads of a Plugin in statics of its process, so those tests need a process each.
A run of the workspace under `cargo nextest` took 157 s to 169 s alone and 18 to 33 minutes beside another run of `cargo nextest` on the machine, which is why the commits ran otherwise.
The ninth review's fixes change the commits from the replacements on, and each of those was checked alone again after them: the format check and clippy were clean, and every test of `runvil-lua` and `runvil-runtime` passed under `cargo nextest`, 2170 at the replacements and 2242 at the last commit.
The tenth review's fixes change the commits from the weak table in every reader on, and each of those was checked alone again after them in the same way, with 2200 tests at the weak table in every reader and 2243 at the last commit.
The eleventh review's fixes change the commits from the replacements on, and the checks of this section ran on the last tree after them.
The twelfth review's fixes change the commits from the replacements on too, and each of those up to the conversion to data was checked alone again after them in the same way, with 2171 tests at the replacements and 2230 at the conversion to data.
The thirteenth review's fixes change the commits from the weak table in every reader on, and the checks of this section ran on the last tree after them.
The fourteenth review's fixes change the commits from the replacements on, and the checks of this section ran on the last tree after them.
The fifteenth review's fixes change the commits from the replacements on too, and the checks of this section ran on the last tree after them.
The sixteenth review's fixes change the commits from the replacements on too, and the checks of this section ran on the last tree after them.
The seventeenth review's fixes change the commits from the replacements on too, and the checks of this section ran on the last tree after them.
The eighteenth review's fixes change the commits from the replacements on too, and the checks of this section ran on the last tree after them.
In the code they change two comments alone, one of the chunk of the replacements and one of its Rust module, so the measures that this plan gives of the tree after the seventeenth review's fixes are those of the last tree.
The nineteenth review's fixes change the commit of the replacements, the commit of the conversion, and, in its tests alone, the commit of the read of the cancel flag at a metatable, and the twentieth review's fix changes the commit of the chunk of the `__concat`; the checks of this section ran on the last tree after them.
In the code they change the load of that chunk, two doc comments of `program.rs`, and a count of walks that a test build alone keeps, so the times that this plan gives of the tree after the seventeenth review's fixes are those of the last tree.
The twenty-fourth review's fixes change the commit of the replacements, in one doc comment of `program.rs`, the commit of the chunk of the `__concat`, in its tests alone, and the commit of the conversion, in its tests and in which modules see the count of walks that a test build keeps.
The twenty-fifth review's fixes change the commit of the weak table in every reader, in its tests alone, and the commit of the conversion, in its tests and in the place that the count of walks of a test build has in its file.
The twenty-sixth review's fixes change the commit of the conversion, in its tests alone.
The twenty-seventh review's fixes change the commit of the replacements, in one doc comment of `stdlib.rs` and in its tests, the commit of the conversion, in its tests alone, and the commit of the bytes of a record, which no longer brings the limit of a test into its test file.
Each of the 26 commits was checked alone on `af336702`, in its order, on a tree that differs from that commit's in this plan and in one decision page alone: the format check and clippy were clean at each, the plan commit ran the 3991 tests of the workspace, and each commit of the code and the commit of the pages ran the tests of `runvil-lua` and of `runvil-runtime`, which all passed, 2156 at the first commit of the code and 2264 at the last and at the pages.
The plan commit and the first two commits of the code were checked before the twenty-fifth review, whose fixes change no file of them but this plan, and the other twenty-three after the twenty-seventh review's fixes, which change no file of the three before them but this plan.
The twenty-eighth review read the change after pull request #78 was merged as `79515462`, so its fixes are one commit on that, in test code and in this plan alone.
Each check of the list above was run again for that commit and passed, with the same counts of tests, on a tree that differs from it in this plan alone, and the format check and the check of the wording were made again on the commit.
At the plan commit one of the 3991 failed, `effect_loop::a_cancel_writes_one_dropped_answer_per_outstanding_effect` of `harness-runner`, the test of `master` that the first check of this section tells of, while five such checks ran at once, and it passed five times of five alone on that commit.
The single load changes what a built VM holds when a block starts, by 48 bytes that are not live: the heap of a built VM was taken again on the last tree, in 128 VMs, and no other measure of memory was; those of the nineteenth review are of the tree that it read.

On `cc55a351`, before the review of the whole change, each of the eighteen commits of the code was checked alone in the same way, with 3966 tests at the first commit and 4042 at the last.
On `92abc305`, before the move, each commit of the code was checked alone in the same way: the three made after the review under `cargo nextest`, with 4031, 4032, and 4033 tests, and the fifteen before them under `cargo test`, with 3958 tests at the first commit and 4026 at the last.
On `5d9c7bf8`, before the review, each of the fifteen was checked alone by the format check, clippy, and `cargo nextest`: 4061 tests at the first commit and 4129 at the last.
One run failed there, at the commit on the unknown keys of `tools.adhoc`: `transport::tests::limits::a_single_event_trickled_past_the_timeout_completes` of `harness-gateway-client`, a test of a timeout of 100 ms, while other builds held the load average of the machine above 90.
The test passed alone on that tree under the same load, and the run passed whole when it was repeated.
The runs from that commit on let a failed test run twice more, and no test did.

Each test of a fault that the review found was run with the fix taken out, as "Tests" tells for each, and failed.
With the three fixes taken out together on the change on `cc55a351`, the nine tests of them fail and the other 898 of `runvil-lua` pass: the seven that the three commits add and the two that they change.
For that run the code of the read by key and of the comparisons was put back as the commit before the three has it, and the check of the bytes of a record was taken out of `parse_record`, whose other tests give it the new argument.
The two tests of the count fail with the count taken out, with a byte of text counted in its place, and with its refusal dropped, and the test of a `prose` fails with a budget for each read.
With the fixes of the review of the whole change taken out together on the tree before the second review, seven tests of `runvil-lua` fail and the other 904 pass.
For that run `weak.rs`, `globals.rs`, `tools/offer.rs`, and `iteration.rs` were put back as the change on `a590ed58` had them before that review, and the locals `select` and `tostring` were taken out of `__impl_coro.lua`.
The seven are the two of `coro.rs`, the test of the scans of a `prose`, the test of `next`, and the three of `tools/tests-offering.rs` that have a view.
Each fix of the second review was taken out of its tree in turn, one place of the code at a time, and each time the tests that "Tests" names for it failed and the other tests of `runvil-lua` passed.
The same was done on the tree before the fourth review for the third review, in sixteen places: each fix, and each place of the code that the review found no test for.
Each time one or two of the 916 tests of `runvil-lua` failed, those that "Tests" names, and the others passed.
The same was done for the fourth review, in thirteen places, with the same result; that review adds cases to tests that the change has and no test, so the counts above stand.
The same was done for the fifth review, in twenty-four places: each time the tests that "Tests" names failed, 1 to 15 of the 916, and the others passed; that review adds cases alone too.
The same was done for the sixth review on the tree after it, in thirty places: fourteen of its own fixes, and sixteen that the review found no test for.
Each time the tests that "Tests" names failed, 1 to 6 of the 918, and the others passed; that review adds two tests, of the name of a function that no Lua code calls by name.
The same was done for the seventh review on the tree after it, in eighteen places, and for the eighth review on the tree after it, in thirty-five: each time the tests that "Tests" named then failed, 1 to 4 of the 920 and 1 to 3 of the 923, and the others passed.
The places of those two runs that were in the set of the tables with no `__mode`, the twenty-seven of the eighth review's sets and scopes among them, went out with the set and with its five tests.
Of the others, the eight installs of a global function stand, where the test of a traceback fails too with a plain write of `xpcall` or of `jump`.
For the ninth review, the two fixes that have a test and the read of the cancel flag were each taken out of the last tree in turn: each time the one test that "Tests" names for it failed, and the other 919 of `runvil-lua` passed.
For the tenth review, ten places of the last tree were changed in turn: the nine that "Tests" names for the cases of that review, and the test of an array after a read through a table that is its `__index`.
Each time the one test that "Tests" names for the place failed, and the other 920 of `runvil-lua` passed.
For the eleventh review, eight places of the tree after it were changed in turn, and each time one or two of the 923 tests of `runvil-lua` failed and the others passed.
Four of the eight were in the test of the elements that `table.concat` made before its stock call, which the twelfth review's fix takes out, with the eleventh review's test of the join.
The other four stand: a failure of any type read as text by `raised_here`, a failure that is not the stock function's own raised at level 4, a table made for each refused key, and the words of a weak metatable alone for a `pairs` that refuses.
For the twelfth review, nine places of the last tree were changed in turn: the copy of a view made in the first walk of a conversion, the failed read of the cancel flag swallowed in the read of a prelude's globals, in the build of a library's environment, in the read of a collection of `tasks.fanout`, in the first read of the array of `tools.offer`, and in the test of that array after a call, the loop of `table.concat` started at index 1, a boolean put into the list of its stock call, and that list first filled by `table.move`.
For each of the first eight, the tests that "Tests" names for the place failed, one or two of the 927 of `runvil-lua`, and the others passed.
For the ninth, six failed and the others passed: the test of a join in the VM of a block and five others of `tests/sandbox.rs`, since that change also reads each element a second time, from a C function.
The test of a join in the VM of a block was also run on the tree before the twelfth review, and failed there for each of its three held strings.
For the thirteenth review, eight places of the last tree were changed in turn: the failed read of the cancel flag swallowed in the test of the array of `tools.offer` after a read through its `__index`, in the read of `next`, in the look of `pairs` above a metatable, in the test of the options of `models.use`, in the read of the attributes of `tools.adhoc`, in the read of the array of one of its parameters, and in the read of `markdown.render`, and a `__len` that is a table taken by `tools.offer`.
Each time the one test that "Tests" names for the place failed, and the other 927 of `runvil-lua` passed.
For the fourteenth review, four places of the last tree were changed in turn: the copy of the list of a sort made by `table.move`, the failed read of the cancel flag swallowed in the read of the parameters of `tools.adhoc` and in the first walk of a conversion to data, and a `__len` that is no table and no function taken by `tools.offer`.
Each time the one test that "Tests" names for the place failed, and the other 928 of `runvil-lua` passed.
For the fifteenth review, ten places of the last tree were changed in turn: the failed read of the cancel flag swallowed in the check of the options of a `tasks` function before the walk of their keys, in the read of `sys.taskid` and in that of `compactors.fail` by `models.loop`, and in the read of a global by a render of prose, the result of a sort whose first item is a number written back by one call of `table.move`, the `var` global compared by an `__eq` whose failure is dropped, and in `string.format` the look through the conversions that follow taken out, that look made after the part in front is given to the stock function, the look made for a `%p` with no flags alone, and the refusal of a `%p` in the walk taken out.
Each time the one test that "Tests" names for the place failed, and the other 930 of `runvil-lua` passed, but for the write of a sort, where a test of `tests/sandbox.rs` on the frame of a replacement failed too.
For the sixteenth review, twenty places of the last tree were changed in turn: those ten again, in `string.format` a look that starts one byte late, a look that ends at the first conversion it reads, a look that refuses by its pattern alone, a look made again at each argument that has a `__tostring`, and a look made after the Engine has asked about the argument, the failed read of the cancel flag swallowed in the read of the list of `json.encode_lines`, in that of its options, and in the read of a block of `markdown.render`, and the read of the flag left out at the guard of the globals and in the check of a table that a read through views refuses.
Each time a test that "Tests" names for the place failed, and the others of the 933 of `runvil-lua` passed: one test failed for sixteen of the places, and two for four, for the write of a sort as for the fifteenth, and in `string.format` for the look taken out, for the look made after the part in front is given, and for the look that refuses by its pattern alone.
For the seventeenth review, thirty-nine places of the last tree were changed in turn: nineteen of those twenty again, all but the look made after the Engine has asked about the argument, which is the order of the last tree; in the replacements, the text of a `__name` with a zero byte made in the walk of `string.format`, that text made for a table of a join, the text not made by `tostring` and not made by `table.concat`, the text of a Rust callback's failure made of its type, and a name not cut at its zero byte; in `string.format`, the two searches for a `p` made again at each argument where the rest holds no `%p`, and no look at a string; and the failed read of the cancel flag swallowed in a write to `var`, in `markdown.select`, in `markdown.section`, in `markdown.section_or`, in the schema form of `tools.adhoc`, in the conversion of a global for a render of prose, in a builder of `messages`, in `messages:replace`, in the conversion of the arguments of a yielded `tools.call`, of the `item` of a spawn, and of the arguments of a `call`, and in the stub of an exhausted arm of `tasks.fanout`.
Each place was run against 85 tests of `runvil-lua`, the 34 of `tests/sandbox.rs`, the 15 of `tests/cancellation.rs`, the 35 of `tests/sys_and_var.rs`, and one of the model loop with `cancellation` in its name, and all 935 of `runvil-lua` pass on the tree with no place changed: each time a test that "Tests" names for the place failed and the others of the 85 passed, one test for thirty-three of the places, two for five, for the write of a sort, for the look that refuses by its pattern alone, for the refusal of a `%p` in the walk taken out, for the text of a failure made of its type, and for a name not cut, and three for the text not made by `tostring`.
For the eighteenth review, forty-three places of the last tree were changed in turn: those thirty-nine again; in `string.format`, a look for a `%p` made at each argument of a `%s` that has no `__tostring`, and one look made at the first such argument; and in the walk that names the fault of a conversion, the failed read of the cancel flag swallowed, and the walk made again with no read of the flag.
Each place was run against the same 85 tests, and all 935 of `runvil-lua` pass on the tree with no place changed: each time a test that "Tests" names for the place failed and the others of the 85 passed, one test for thirty-six of the places, two for six, the five of the seventeenth review and the look taken out, and three for the text not made by `tostring`.
For the nineteenth and the twentieth review, twenty-two more places of the last tree were changed in turn: in `string.format`, a walk of the rest of a format with no search in front of it made at each argument of a `%s` that has no `__tostring` and once at the first of them, and a look for a `%p` and such a walk made at each argument whose text the Engine makes and once at the first of them; in the conversion, every value walked twice, and the depth asked in front of the path in the walk that names a fault; the failed read of the cancel flag dropped at an item of a list and at a value of the debug form of `json.encode`, at the visit of a block, at the list of a section in a render, in a lookup, and in `markdown.select`, at a block of the list of a lookup and of `markdown.select`, at the `args` of `execute` and of a spawn, and at a call of the batch that `models.loop` yields; the `__concat` chunk loaded as an expression first and as a block when that fails; a new VM that does not grow the stack of its references; and the test of the build with 37 tables inside `args`.
Two of the places of `string.format`, the look for a `%p` made at each argument whose text the Engine makes and once at the first of them, were each run against 152 tests of `runvil-lua`: those of `tests/sandbox.rs`, of `tests/cancellation.rs`, of `tests/sys_and_var.rs`, of `tests/budgets.rs`, of `data-tests.rs`, of the error value, and of `coro.rs`, with others that have one of those names in their own.
Eighteen places were each run against the 147 of those tests that have no `budgets` in their name, and the two places of the build against the 5 that have; all 937 of `runvil-lua` pass on the tree with no place changed.
Each time the one test that "Tests" names for the place failed, and the others of that run passed.
The forty-three places of the eighteenth review were not run again on the last tree but for four: the result of a sort written back by one call of `table.move`, the `var` global compared by an `__eq` whose failure is dropped, the look of `string.format` that ends at the first conversion it reads, and the text of a `__name` with a zero byte made in its walk, which failed one test each, and the write of a sort two, as in the runs before.
The code of the last tree differs from the tree of that run in the load of the `__concat` chunk, in comments, and in a count that a test build alone keeps.
For the twenty-fourth review, three places of the tree of that review with its fixes were changed: the chunk of the `__concat` loaded by the binding's `eval`, against the test of the single load in 200 runs, which failed in each; and, in one run against the 938 tests of `runvil-lua`, the metatable of the error values built in front of the replacements together with a view taken for one level deeper in the walk that names a fault, where the two tests that "Tests" names for them failed, each at its own place, and the other 936 passed.
Those runs were made before the move to `af336702`.
For the twenty-fifth review, the nine places that it found no test for were changed in turn in the code of the last tree, each in one run against the 939 tests of `runvil-lua`: no value counted for a view that a walk of blocks passes; a float key, a string that is not UTF-8, and a thread or a userdata, each taken for no fault in the walk that names one; the views kept on the path in the place of their data, in each of the two walks; the key of an entry counted only in a table that is read, in each of the two walks; and six values spent for a view in a conversion.
Each failed the one test that "Tests" names for it, and the other 938 passed.
For the twenty-sixth review, the seven places that it found no test for in every run were changed in turn in the code of the last tree, each in one run against the 939 tests of `runvil-lua`, and the first of them in five: whether a value holds a view taken from the table that a walk reads last; a view that leads back to itself refused; a value at the top that is no table taken for one that the conversion does not read; one byte less spent for a view of a record than its form holds; nothing spent for the views and the modes of a table that the conversion does not read, in each of the two walks; and a userdata alone taken for no fault in the walk that names one.
Each failed the test that "Tests" names for it, the two walks that spend nothing the two tests, and the others passed, but in two of the five runs of the first, where the test that had failed for it in some runs before failed too.
For the twenty-seventh review, the ten places that it found no test for were changed in turn in the code of the last tree, each in one run against the 939 tests of `runvil-lua`: a sort that asks for no `__newindex`, a sort that asks for no `__index`, and a join that asks for no `__index`; a userdata that is not read named as the fault; nothing spent for a view of a record that nests too deep in the walk that names a fault; the whole of a name written into the place of a refused value; the names of a list that the conversion reads left out of the count, in each of the two walks; and a userdata that is a key, and a thread that is one, refused in the words of the binding.
Each failed the one test that "Tests" names for it, and the other 938 passed.
For the twenty-eighth review, eight changes were made in turn in the code of its commit's tree, each in one run against the 939 tests of `runvil-lua`: the six places that it found no test for, one of them in each of the two walks, and the values of a view that nests too deep left out of the count in the walk that names a fault.
Each failed the one test that "Tests" names for it, an integer key below 0 counted as an item the two, and the others passed.
The probes of the fourth review's reader of the read by key were run again on the tree after that review, with its model of `luaV_finishget` ended at 2000 views as the check was.
Over 15,000 random ways through `tasks.cancel`, 12,000 through `tasks.join`, and 8,000 through the read of a `prose`, each run with the collector stopped and after two collections, the check and the model gave one answer and the Engine one text in both; the 312 ways at the limit of 2000 values and the 90 ways behind 1,998 to 2,500 views gave no fault either.
Those probes and the probes of the fifth review's reader of the read by key were run again on the tree after the fifth review, with the read through views taken out of the model as it is out of the check.
Over 18,000 random ways through `tasks.cancel` and 15,000 through `tasks.join`, 3,000 of each behind 1 to 4 or 1,994 to 2,003 views, and 8,000 through the read of a `prose`, the check and the model gave one answer and the Engine one text with the collector stopped and after two collections.
The table under a metatable with weak values behind 2000 views, which that review found refused, raises Lua's error in both, as the same table behind 2000 tables does.
The probes of the sixth review's reader of the read by key were run again on the tree after the eighth review, with the set of the tables that a call kept handed to the one probe that calls the check of an offer itself.
That reader wrote its model anew over a graph of tables, with no code of the check, in which any table can be the metatable or the `__index` of any other, itself included.
Over 168,000 random graphs from four seeds, by the keys `task`, `1`, and `args`, 688 ways that end in each kind of value behind 0 to 2,002 tables or views, and 36 loops of 1 to 2,001 views, the check and the model gave one answer, and the Engine one text, with the collector stopped and after two collections.
The probe of the budget gave the three pairs of counts that the review reports; its fourth pair does not fit the VM of 16 MiB that the probe builds it in.
None of those probes was run again after the ninth review, whose fixes take the set out of the check and leave the way of a read as it was.

The measures of this plan were taken on the trees that "Basis" names, and were not repeated on `5d9c7bf8`, on `92abc305`, on `cc55a351`, or on `50fd7841`, but for those that name the last tree.
What this plan gives for the last tree and for `50fd7841` was run before the move to `af336702` and not again after it, but for the checks of this section and the runs of the twenty-fifth, of the twenty-sixth, of the twenty-seventh, and of the twenty-eighth review, which read the change on `af336702`: of the code of `runvil-lua`, the five commits of that move change two comments alone.
The review of the whole change read the change on `a590ed58`, which is `master` six commits before `50fd7841`, and what this plan gives of that review and of its fixes was run there: the times of a join and of a sort, the times of `tools.offer` and of a `prose` on the last tree, and the runs under "The problem".
Of `runvil-lua`, the six commits change comments alone, in `coro.rs` and in `vm/state.rs`.
The times of the count of the tables that a read by key follows were taken on the change on `92abc305`, and of the files of `runvil-lua` the move changes `tools.rs` and two files of tests alone.
The instructions of the loop over a set of tasks were counted on the code of the read by key, and again on the last tree, by a hook that counts each instruction in a VM of the Engine.
The fourth review changed the check of a `tasks` function and of `models.loop`, the count of the scans of a walk's read through views, and the look for a zero byte in a `__name`, and no code of `tools.offer`, of a `prose`, or of the conversion.
So what this plan names the last tree for was run before those fixes, but for the checks of this section, the times of a check of a `tasks` function, and the probes of that review.
The fifth review changed the check of a `tasks` function and of `models.loop` again, the scan of a `__mode`, and the text of a raised `json.null`.
It took out a test of the last step in the loop that follows a `__call` chain, which changed no result, and a method of the reader of JSON that none of its three sources calls.
The times of a scan, of a check of a `tasks` function, and of the placeholders of a `prose` in "Known" were taken after those fixes.
The sixth review changed the check of a read by key again, which ends at a value it has met, the looks for a `__mode`, of which a call made one for a table that had none, the text of a raised `json.null`, which has the form of musl too, and the name of a function that no Lua code calls by name.
It took the test of the first part out of the rule on an address: a part behind the first starts with a line break, so the test changed no result.
The times that "Known" gives for the tree after that review were taken after those fixes, and the times of a scan and of the placeholders of a `prose` were not taken again.
The seventh review changed the names that the search holds, which the Engine's global functions are among, the call of the handler of an `xpcall`, and the sets of a builder, of a `messages:replace`, and of a `prose`, of which each call kept one.
The time of the copies was taken after those fixes.
The other measures that name the last tree were taken on the tree after the sixth review: those fixes change no code of a check of a `tasks` function, of `tools.offer`, or of a walk, but for the set that a walk is handed.
The eighth review changed the sets that the calls kept: one for each Rust call of the Engine, and one for each scope of a `tasks` function.
The ninth review's fixes take those sets out, so a call looks for a `__mode` at each table that it reads, as it did before the sixth review, and they add the read of the cancel flag.
The times that "Known" gives for a wait, for `pairs` and `next`, and for a check of a `tasks` function without the set, and the instructions of a member were taken on the last tree before the read of the cancel flag was in, which keeps its hook in the Engine's own memory and changes no Lua code.
The times of a cancel and of the read of the flag and the heap of a built VM were taken on the last tree, and the times of the formats and the sizes from which a sort and a conversion fit after the seventeenth review's fixes.
The times of `json.encode` and of `tools.offer` over tables of one chain were taken on the tree before the sixth review, which makes the looks that the last tree makes, and those of a `messages:replace` and of a `prose` by the seventh and the eighth review; none of those was taken again.
In a measure of an earlier review, "the last tree" is the tree of that review, as this section tells for each.

Not run on this machine: `cargo dylint`, and any test on Windows.
The tests of `runvil-lua` were run on Linux on the tree that the ninth review read, in two containers of Docker on this machine with Rust 1.95.0: one of Debian with glibc 2.41 and one of Alpine with musl, each on `aarch64`.
All 923 passed in each, so the rule on the address of a raised `json.null` has run against the text that each C library gives, and the crate has built on Rust 1.95.
They were not run there after that review's fixes, the tenth's, the eleventh's, the twelfth's, the thirteenth's, the fourteenth's, the fifteenth's, the sixteenth's, the seventeenth's, the eighteenth's, the nineteenth's, the twentieth's, the twenty-fourth's, the twenty-fifth's, the twenty-sixth's, the twenty-seventh's, or the twenty-eighth's.
No other crate of the workspace was built there.
The CI of pull request #78 ran the three for `4fdbe940`, for `b306088e`, and for `665933bf`, with its other jobs, and every job passed.
`665933bf` is the change on `cc55a351` before the review of the whole change: the last tree differs from it in the fixes of the reviews of the whole change with their tests, in the moves to `50fd7841` and to `af336702`, in this plan, and in the decision pages.

## What the build found

- **A C function that Lua tail-calls keeps the caller's frame.** `return base_tostring(v)` therefore put the chunk's position on the failure, which is why a stock function that can fail is called from a chunk function under `pcall`, over values whose metamethods it does not use.
- **Stock Lua's sort puts no position on a failure of the comparison.** Neither does the replacement, and the Engine places it on the line of the call by the traceback.
- **A string has a length with no `__len`.** Lua takes the length of a string without a look at the string metatable, which the stock `table.concat` still requires to hold a `__len` for a string as its list.
- **Lua 5.5 words the end of an `__index` chain `possible loop`.** The comparison with the stock Lua found the text, which was first written from memory.
- **A replacement that the author tail-calls loses the author's frame,** as the first plan found.
  `error(text, 3)` in a metamethod under `return tostring(value)` names the caller's line too, where stock Lua names the line of the `return`.
  The Engine's `pcall` and `xpcall` are Lua functions too: `return xpcall(f, 5)` in a function puts the refusal on the line that called the function, and on no line when a `pcall` called it, where stock Lua names the line of the `return`; a probe ran the three cases beside stock Lua.
  An argument error of any replacement that is tail-called has that position, and the name that "Known" gives.
- **What `mlua` gives of a frame of Lua's stack.** `Lua::inspect_stack` hands a closure the frame at a level, and `Debug::names` and `Debug::is_tail_call` give the name of the call, the kind of that name, and whether the frame was tail-called (`debug.rs` of `mlua` 0.12.0).
  The name is text that `mlua` makes from Lua's bytes, with U+FFFD for each part that is not UTF-8.
  `mlua` gives no count of the values that a `__call` put in front of the arguments, which is `extraargs` of `lua_Debug` in `mlua-sys`.
- **A Lua function with no debug info is a frame with no position.** `error(text, level)` reads the line of the frame at `level` and puts nothing in front of the text when there is none (`luaL_where` in `lauxlib.c`, `luaG_getfuncline` in `ldebug.c`).
  A probe gave the same four texts for the levels 1 to 4 under such a function and under the stock `tostring`.
- **`mlua` pushes a value of a type with no protected call to give that type's metatable.** `Lua::type_metatable` in `state.rs` of `mlua` 0.12.0 pushes an empty string for the metatable of strings, and a memory error of that push inside a callback ends the process.
- **`mlua` keeps the Lua values of Rust on a stack that grows under the memory limit and does not shrink.** Each handle of a table, a function, a string, or a userdata takes a slot of a Lua thread of `mlua`'s own, and a copy of a handle shares the slot (`stack_value` in `state/raw.rs` and `types/value_ref.rs` of `mlua` 0.12.0).
  The stack starts at 17 slots and doubles when a handle finds none free, and `mlua` panics with `cannot create a Lua reference, out of auxiliary stack space` when Lua cannot grow it, which under a memory limit is when the heap has no room for the growth (`state/extra.rs`).
  A slot whose handle is dropped is free for the next handle, and the stack keeps its size (`drop_ref` in `state/raw.rs`).
  A probe took handles of the globals on a built VM until the panic: the stack of `22a0992f` has 34 slots with 26 free, and each table inside `args` and `var` takes one for the life of the VM, on both trees.
  A table inside `sys` takes none on either tree, and a table inside `item`, a bound model, and an offered tool take none on this change.
  A second probe held handles through the build until the stack grew: the build of `22a0992f` holds 24 values at once, where the coroutine shims install, and the build of this change 32.
  A table that a Pack prelude makes a global is an empty proxy over the prelude's table, and takes a slot on both trees, from the install of the preludes on, where the build holds 16 values at once on `22a0992f` and 22 on this change.
  With the growth in `SectionVm::new` the stack has 68 slots with 54 free, and it grows to 136 slots from 37 tables inside `args` or `var`, and to 272 from 105; on `22a0992f` it grows to 68 from 11 tables, to 136 from 45, and to 272 from 113.
  With the tables of one prelude counted in, it grows to 136 slots from 47 tables, and on `22a0992f` to 68 from 19.
  A review found three more holders, and a probe that counts the free slots of a built VM after two collections gave these counts, the second of each pair on `22a0992f`.
  The environment of a prelude holds the `var` table, through the read-only view of `var` that each prelude gets, until the collector frees the environment, and a function of the prelude that reads a global keeps it for the life of the VM: 54 and 26 slots are free with `function f() end` for a prelude, 53 and 25 with `function f() return string end`, and 52 and 24 with two such Packs.
  So a second Pack takes one from the count of tables: with 36 tables inside `args` the stack stays at 68 slots with 9 table globals in the first of two Packs and grows with 10, and on `22a0992f` with no table inside `args` it stays at 34 slots with 17 and grows with 18.
  `mlua` keeps the object that carries a failure out of a Rust function in a slot, from the first such function that returns, and one for each level of such calls inside one another (`state/util.rs`): 53 and 25 slots are free after one `pairs` that runs a `__pairs`, 52 and 24 after two levels of it, and 49 and 21 after five.
  The names of `pairs`, `next`, and the check of the `tasks` functions take three slots each on this change, from the first table with a metatable that each reads: 50 slots are free after a prelude that calls `pairs` on a view, where `22a0992f` has 25, and 44 after all three, by a review's run.
  So this change never grows the stack more often under the run's limit than `22a0992f`, and grows it as often, by twice the slots, for 37 to 44 tables, for 105 to 112, and so on at each doubling.
- **A pass over the limits by one byte.** A probe built a VM under every limit from 8,192 bytes below the heap after the Engine values are injected to the heap of the built VM, 61,023 limits with no table inside `args`, 71,762 with 36, and 72,786 with 37.
  Those counts are of the tree of the pass: a later tree of the change had 60,993, 71,668, and 72,756 such limits, and the pass was not run on the last one.
  On `22a0992f`, no limit panics with 10 tables, 641 do with 11, 958 with 12, and 967 with 16.
  With the one `mistyped` function and no growth in `SectionVm::new`, none panics with no table, 310 do with 3 tables, 964 with 4, 954 with 8, and 320 with 16.
  On the final tree every limit gives a built VM or `memory error: not enough memory` with 0, 3, 4, 8, 16, and 36 tables, and 1,147 limits panic with 37.
  With a Pack prelude and the `require` function installed too, and 46 tables in all, as 36 inside `args` and 10 of the prelude, as 36 inside `var` and 10, as 18 inside each and 10, and as 46 of the prelude, every limit gives a built VM or a memory error, and with 36 inside `args` and 11 of the prelude 576 limits panic.
  A review's pass with two Packs met the panic at 763 limits with 36 tables inside `args` and 10 table globals in the first Pack, at 576 with 5 in each Pack, and at 1,144 with no table inside `args` and 46 in the first Pack.
  With one Pack whose prelude calls `json.decode` before it makes 10 tables global, and 36 tables inside `args`, it met the panic at 1,191 limits.
  Each count of limits that panic is that of one pass, and two passes of one binary differ: six more of three reviews gave 1,161, 1,151, 1,145, 1,162, 1,149, and 1,130 for 37 tables, and three gave 637, 636, and 646 for 11 on `22a0992f`.
  The limits that give a built VM were the same in each of them, so a limit that the build does not fit ends it with the panic in one run and with `not enough memory` in the next.
  The cause was not looked for.
  Through the scheduler, with `lua_memory_bytes` at 1 MiB, a child whose `item` holds nine references to a string of 100,000 bytes and a filler of 30,000 to 99,999 bytes ran with a filler of up to 39,190 bytes and failed with `not enough memory` from 39,191, with no panic and no abort, on an earlier tree of this change, whose VM held less than that of the last tree; on `22a0992f` it ran up to 42,493, by a review's run.
  With `args` of one string of 985,000 to 995,999 bytes under that limit, every build fails with the memory error of the install it was in.
  The heap of a built VM with empty `args` is 115,345 bytes on the last tree when a block starts, and 104,326 after two full collections, where `50fd7841` and `22a0992f` have 102,843 and 97,215, so a block has 12,502 bytes less under the same limit when it starts, and 7,111 less of live data.
  A review measured it at each commit of an earlier tree: most of it comes with the replacements, with the names of the stock functions, and with a weak table in the `tasks` functions, and the rest with three other commits.
  A VM of `50fd7841` starts a block with 105,992 bytes, and holds 97,151 after two full collections, in about one of twelve, 251 of 3,035 in a review's runs, by nothing that the block gives; from the commit on the chunk of the `__concat` on, every VM starts with one heap, by that review's runs of 144 VMs at each commit.
  The cause of the two heaps was not looked for.
  On an earlier tree of this change, 528 of the bytes were the growth of the stack, and 2,968 the copies that name a function, by the same VM built with no copies.
- **A chunk that `mlua` loads with no name is named by the Rust line that loads it.** `Lua::load` takes the place of its caller for the name, so the position of such a chunk has a file of the crate, that line, and then the line of the chunk (`state.rs` of `mlua` 0.12.0).
- **Lua writes a chunk name of at most 59 bytes whole.** `LUA_IDSIZE` is 60 in `luaconf.h`, with the zero byte at the end counted, and `luaO_chunkid` in `lobject.c` writes a longer name as `...` and its end.
- **A path of `var` costs a write that is taken nothing.** 1,000,000 integers written to a list took 0.27 s to 0.30 s at the top of `var` and 0.27 s to 0.28 s under 120 tables with keys of 64 bytes, and 2,000,000 took 0.54 s to 0.55 s in both places, over three runs in a release build.
  On `22a0992f` the same run gave 0.50 s to 0.52 s and 1.14 s to 1.17 s for 1,000,000, and 1.01 s to 1.03 s and 2.31 s to 2.33 s for 2,000,000.
  Each time is that of a whole block, `for i = 1, count do list[i] = i end return #list`, with the VM made for it and the read-back of `var` at its end.
  A review timed the loop alone for 1,000,000: 0.16 s in both places, against 0.36 s to 0.39 s and 1.01 s to 1.04 s on `22a0992f`.
  A write at the top of `var` builds no text for its target either; what part of its gain that is was not measured.

Costs, in a release build, over stock Lua, measured when the replacements became one frame.
The two rows of a sort with no `__lt` were measured again on the final tree, as the least of five runs.
The three rows of a join were measured on the last tree, as the least of five runs in each of three rounds at load averages of 5 to 7.
The other rows were not measured again:

| Call                                                       | Stock | Replacement                           |
| ---------------------------------------------------------- | ----- | ------------------------------------- |
| `tostring` of a number or a table                          | 1×    | 1.7× to 2.1×, 0.07 to 0.11 µs more    |
| `tostring` of a value with `__tostring`                    | 1×    | 11×, about 0.31 µs more               |
| `string.format('%d:%d', ...)`                              | 1×    | 2.3×, about 0.24 µs more              |
| `string.format('%d:%s', ...)` of a string or a table       | 1×    | 5.4× to 7.7×, 1.1 to 1.2 µs more      |
| `string.format('%d:%s', ...)` of a value with `__tostring` | 1×    | 12×, about 1.9 µs more                |
| `table.concat` of 1,000 strings                            | 1×    | 4.1× to 4.3×, 0.036 µs more an item   |
| `table.concat` of 10 strings                               | 1×    | 8.0× to 8.1×, about 1.0 µs more       |
| `table.concat` of 1,000 strings in a list with a metatable | 1×    | 4.1× to 4.5×, 0.037 µs more an item   |
| `table.sort` of 100,000 integers                           | 20 ms | 76 ms                                 |
| `table.sort` of 100,000 integers and one table with `__lt` | 22 ms | 139 ms                                |
| `table.sort` of 100,000 integers behind a metatable        | 21 ms | 77 ms                                 |

On `22a0992f` the two rows of a sort with no `__lt` took 83 ms, with a metatable and without.
The rows of a join were not measured beside `22a0992f`: the table of the joins below has the join beside `50fd7841`, whose replacements are those of `22a0992f`.
The integers of the sort are pseudo-random from a fixed seed, and the metatable is an empty one.
A review measured eleven of the rows on the tree of its round, with a number for the first row and a string for the fourth: 2.2×, 9.4×, 2.5×, 7.7×, and 12× for the five of `tostring` and `string.format`, 1.04×, 4.3×, and 3.7× for the three joins, and 76 ms, 151 ms, and 81 ms for the three sorts, against 22 ms to 23 ms.
On the tree of that round a join handed a list with no metatable to the stock function, which the twelfth review's fix ends, so its first two joins are not those of the last tree.

Costs against `22a0992f`, in a release build, on the final tree.
Each row is a whole block of 1,000,000 calls, where the row names no other count, run on a copy of `22a0992f`, on the final tree, and in a stock `Lua::new()`, in milliseconds.
The two numbers are the least and the most: of ten runs on `22a0992f`, of fifteen on the final tree, and of twenty-five in stock Lua.
Where a row here is a row of the table above, the times here are the later ones.

| Block                                       | Stock      | `22a0992f`   | This change  |
| ------------------------------------------- | ---------- | ------------ | ------------ |
| `pcall(f)`                                  | 20 to 24   | 90 to 106    | 96 to 102    |
| `xpcall(f, handler)`                        | 22 to 25   | 185 to 190   | 209 to 214   |
| `pcall(f)` that fails, 100,000 calls        | 27 to 32   | 36           | 39 to 44     |
| `tostring(i)`                               | 109 to 113 | 191 to 200   | 193 to 222   |
| `tostring('abc')`                           | 26 to 35   | 171 to 175   | 92 to 95     |
| `tostring(t)` of a table                    | 101 to 109 | 198 to 201   | 143 to 157   |
| `string.format('%d:%d', i, i)`              | 175 to 191 | 487 to 501   | 430 to 439   |
| `string.format('%d:%s', i, 'abc')`          | 156 to 165 | 935 to 962   | 1066 to 1081 |
| `string.format('%d:%s', i, t)` of a table   | 260 to 271 | 1379 to 1393 | 1389 to 1431 |
| `table.sort` of 100,000 integers, one sort  | 22 to 26   | 86 to 88     | 80           |

So, by the least time of each row, a `pcall` costs about 0.006 µs more than on `22a0992f`, an `xpcall` about 0.02 µs, a `pcall` that fails about 0.03 µs, `%s` of a string about 0.13 µs, and `%s` of a table about 0.01 µs.
`tostring` of a string or of a table, a format with no `%s`, and the sort of 100,000 integers cost less than on `22a0992f`, and `tostring` of a number costs 0.002 µs more, which is inside the spread of the runs.
The join of 10 strings is out of this table, where it had 1004 ms to 1049 ms on `22a0992f` and 519 ms to 534 ms on a tree that handed a list with no metatable to the stock function.
On the last tree it takes 1137 ms to 1158 ms against 141 ms to 144 ms in stock Lua, by the runs of the table above, which were not made beside `22a0992f`: the table of the joins below has the join beside `50fd7841`, whose replacements are those of `22a0992f`.
The two rows of a `%s` are of a tree before the fifteenth review's fix, which takes a second walk out of a format that holds a `p`: the table of the formats below has a `%s` of a string and of a table on the last tree beside `50fd7841`.
Before the captures read a metamethod by a name made once, `tostring` of a table took 222 ms to 241 ms and `%s` of a table 1498 ms to 1514 ms: the capture made a Lua string of the name of the type at each call.
The cost of `pcall` and `xpcall` is the check of their arguments.
The causes of the other costs were read from the code and not measured apart: a caught text now goes through the rule on the position of an Engine chunk, and the walk of a format now takes where each conversion starts and ends, to hand the stock function a part of the format.
A test of the arguments before that walk, which hands a format to the stock function whole when no argument can print with an address or through a `__tostring`, was built, measured, and taken out.
It took `%s` of a string to 694 ms to 738 ms and `%s` of a table to 1603 ms to 1746 ms, so it trades the cost of one row for that of another.
The build of a section VM of the test support takes 0.19 ms in a release build and 0.56 ms in a debug build, against 0.17 ms and 0.54 ms on `22a0992f`: the least of three rounds of 200 VMs, at a load average of 6.

A join and a sort of a short list, in a release build, in milliseconds.
Each number is the least of five runs of a block of 1,000,000 calls, and a row gives the least and the most of four rounds, each round one tree after the other, at load averages of 6 to 8: on `a590ed58`, whose replacements are those of `22a0992f`, on the change before the review of the whole change, and on the tree of that time.

| Block                                               | `a590ed58`   | Before the review | This change  |
| --------------------------------------------------- | ------------ | ----------------- | ------------ |
| join of 5 strings in a list with a metatable        | 959 to 1017  | 1439 to 1530      | 1166 to 1191 |
| sort of 2 numbers                                   | 838 to 899   | 1049 to 1110      | 692 to 705   |
| sort of 7 numbers with a comparison function        | 1985 to 2065 | 2537 to 2604      | 2061 to 2106 |
| the loop and the `setmetatable` of the blocks alone | 270 to 292   | 268 to 276        | 267 to 279   |

So, by the least time of each row, a join of a list that has a metatable costs about 0.21 µs more than on `a590ed58`, which is 1.22 times the time for five strings and about 0.2 s for 1,000,000 joins: the one call of a Rust capture that says what Lua refuses the length of the list for.
A table read from `var`, from `args`, or from `json.decode` has a metatable.
In these runs a sort of seven numbers with a comparison function cost about 0.08 µs more than on `a590ed58`, 4%, and the two ranges met.
A sort of two numbers cost less.
The row of a join of a list with no metatable is out of this table: its time was of a tree that handed such a list to the stock function, and the table of the joins below has the join on the last tree.
By the table of the sorts below, which was measured after the fourteenth review's fix, 1,000,000 sorts of 2 numbers take 668.6 ms to 683.3 ms on the last tree against 871.4 ms to 881.5 ms on `50fd7841`, and 1,000,000 sorts of 7 numbers with a comparison function 1886.0 ms to 1902.3 ms against 2043.0 ms to 2070.7 ms.

A sort on the last tree against `50fd7841`, in a release build, in milliseconds.
Each number is the least of five runs of a block, each in a fresh VM, and a row gives the least and the most of four rounds, each round one tree after the other, at load averages of 9 to 15.
The third column is the last tree with the two copies of a sort made by `table.move`, as they were before the fourteenth review's fix.
The keys of the tables and the integers are pseudo-random from a fixed seed, and each time includes the making of the list that is sorted.

| Block                                                         | `50fd7841`       | This change      | With `table.move` |
| ------------------------------------------------------------- | ---------------- | ---------------- | ----------------- |
| sort of 7 tables by `__lt`, 50,000 sorts                      | 119.4 to 122.5   | 227.1 to 230.1   | 226.4 to 229.1    |
| sort of 7 tables by a comparison function, 50,000 sorts       | 104.2 to 106.0   | 95.2 to 98.0     | 95.2 to 96.6      |
| the lists of the 7 tables alone, 50,000                       | 4.4 to 4.6       | 4.4 to 4.6       | 4.4 to 4.6        |
| sort of 1,000 tables by `__lt`, 50 sorts                      | 41.3 to 41.7     | 128.5 to 143.6   | 125.9 to 129.3    |
| sort of 1,000 tables by a comparison function, 50 sorts       | 29.8 to 30.5     | 29.8 to 30.6     | 29.9 to 30.3      |
| sort of 100,000 tables by `__lt`                              | 171.2 to 184.3   | 492.8 to 556.7   | 486.0 to 505.3    |
| sort of 100,000 tables by a comparison function               | 128.6 to 136.9   | 130.0 to 132.9   | 128.2 to 134.5    |
| sort of 100,000 integers and one table with `__lt`            | 89.4 to 91.2     | 146.1 to 148.1   | 145.9 to 147.5    |
| sort of 100,000 integers                                      | 89.2 to 91.7     | 58.6 to 59.5     | 57.4 to 59.1      |
| sort of 100,000 integers by a comparison function             | 88.9 to 93.7     | 89.9 to 91.1     | 89.8 to 90.6      |
| sort of 2 numbers, 1,000,000 sorts                            | 871.4 to 881.5   | 668.6 to 683.3   | 698.1 to 703.2    |
| sort of 7 numbers with a comparison function, 1,000,000 sorts | 2043.0 to 2070.7 | 1886.0 to 1902.3 | 1865.8 to 1874.8  |
| the lists of 2 and of 7 numbers alone, 1,000,000 each         | 152.4 to 155.2   | 153.6 to 156.3   | 153.3 to 153.7    |

So, by the least time of each row, a sort of tables by `__lt` takes 1.9, 3.1, and 2.9 times the time of `50fd7841`, and a sort of integers with one table among them 1.63 times.
That is about 0.2 µs for each comparison of two items that are not both numbers or both strings: the call of the Rust capture that says whether Lua can call the `__lt`.
A sort by a comparison function takes 0.91 times the time of `50fd7841` for 7 tables and 0.92 times for 7 numbers, and the time of `50fd7841` for 1,000 and for 100,000 items, where the ranges of the two trees meet.
A sort of integers alone takes 0.66 times the time of `50fd7841`, and a sort of 2 numbers 0.77 times.
Against the copies by `table.move`, the copies in Lua loops cost at most 2.1% of the time of a row, 1.2 ms for a sort of 100,000 integers and 0.02 µs for a sort of 7 numbers with a comparison function, and a sort of 2 numbers takes 4% less.

A format with a `%s` on the last tree against `50fd7841`, in a release build, in milliseconds.
Each number is the least of twelve rounds, a round the least of five runs of 250,000 calls in one block, each round one tree after the other, at load averages of 10 to 16.
`shown` is a table whose `__tostring` returns a string, and `plain` is a table with no metatable.

| Block                                  | `50fd7841` | This change | Ratio |
| -------------------------------------- | ---------- | ----------- | ----- |
| `string.format('%d:%s', i, 'abc')`     | 250.3      | 279.9       | 1.12  |
| `string.format('%d:%s p', i, 'abc')`   | 254.4      | 287.9       | 1.13  |
| eight `%d` and `'%s q'`, a string      | 550.3      | 641.3       | 1.17  |
| eight `%d` and `'%s p'`, a string      | 548.5      | 638.2       | 1.16  |
| `string.format('%d:%s %%p', i, 'abc')` | 266.3      | 310.5       | 1.17  |
| `string.format('%d:%s q', i, shown)`   | 409.3      | 535.2       | 1.31  |
| `string.format('%d:%s p', i, shown)`   | 415.5      | 555.8       | 1.34  |
| `string.format('%d:%s %%q', i, shown)` | 431.1      | 564.0       | 1.31  |
| `string.format('%d:%s %%p', i, shown)` | 430.7      | 651.3       | 1.51  |
| `string.format('%d:%s q', i, plain)`   | 373.6      | 374.0       | 1.00  |
| `string.format('%d:%s %%p', i, plain)` | 380.7      | 397.8       | 1.04  |
| `string.format('page %d of %d', i, i)` | 145.6      | 127.5       | 0.88  |

So a format with a `%s` of a string takes 1.12 times the time of `50fd7841`, about 0.12 µs more for each call, and 1.17 times with eight `%d` in front, about 0.36 µs more: the walk takes where each conversion starts and ends, to hand the stock function a part of the format.
A `p` in the text of the format adds nothing to that: 1.13 and 1.16 times, where the tree before the fifteenth review's fix took 1.51 and 1.57 times by the run of that fix, and a format with `%%p` takes 1.17 times.
A `%s` of a value with a `__tostring` behind a `%d` takes 1.31 times the time of `50fd7841`, about 0.50 µs more for each call: the stock function is called for the part in front of that argument and again for the rest, and the two results are joined.
Where a `p` follows it in the text, it takes 1.34 times: the look for a `%p` finds the `p`, and then no `%` in front of it.
The rest of a format is walked a second time only behind a `%s` of fewer than 23 bytes whose argument has a `__tostring`, which for a string is that of the metatable of strings, and only where that rest holds a `p` behind a `%` and its flags, as in `%%p`: `string.format('%d:%s %%p', i, shown)` takes 1.51 times the time of `50fd7841`, about 0.35 µs more for each call than the same format with `%%q`.
A `%s` of a table with no metatable takes the time of `50fd7841`, and 1.04 times with a `%%p` behind it, about 0.07 µs more for each call: no look is made for such an argument since the seventeenth review's fix, where the tree before it took 1.05 and 1.27 times by the run of the sixteenth review's fix.
A format with no `%s` takes 0.88 times the time of `50fd7841`.
One format of 200,000 times `'%s '`, each of a string, under a `__tostring` that a block put in the metatable of strings, takes 4.47 times the time of `50fd7841`, 159.2 ms against 35.6 ms: about 0.6 µs more for each argument, which is the cost of a `%s` of a value with a `__tostring`, by the nineteenth review's runs in a release build at load averages of 23 to 49.
The text of a table whose `__name` has a zero byte last takes 1.6 to 1.8 times the time by the same runs: 8,000 calls of `tostring` with a name of 64 KiB took 320.7 ms against 201.9 ms, 8,000 formats of `'%.0s'` with it 348.7 ms against 215.2 ms, and one `'%s'` with a name of 16 MiB 10.11 ms against 5.73 ms.
The capture that says how such a value prints reads the name for its zero byte, and the capture that makes the text reads it again and copies it once, where `50fd7841` reads it once and copies it twice: 0.60 ns for each byte against 0.34 ns, in Rust calls with no read of the cancel flag, which is about 40 ms for a name of 64 MiB by that rate.

The joins on the last tree against `50fd7841`, in a release build, in milliseconds.
Each number is the least of five runs of a block, each in a fresh VM, and a row gives the least and the most of four rounds, each round one tree after the other, at load averages of 6 to 8.

| Block                                                           | `50fd7841`     | This change    |
| --------------------------------------------------------------- | -------------- | -------------- |
| join of 6 strings, 250,000 joins                                | 183.3 to 189.2 | 219.5 to 225.3 |
| join of 5 strings and a value with `__tostring`, 250,000 joins  | 359.6 to 373.4 | 273.0 to 274.7 |
| join of 1,000 strings, 2,500 joins                              | 126.5 to 129.9 | 120.2 to 121.2 |
| join of 1,000 integers, 2,500 joins                             | 261.2 to 270.7 | 248.0 to 251.8 |
| join of 999 integers and a value with `__tostring`, 2,500 joins | 261.6 to 272.5 | 249.7 to 253.2 |

So, by the least time of each row, a join of six strings takes 1.20 times the time of `50fd7841`, which is about 0.14 µs more for each join and 0.14 s for 1,000,000 joins: the one call of the Rust capture that says what Lua refuses the length of the list for.
A join of 1,000 strings or integers takes 0.95 times the time of `50fd7841`, with a value with `__tostring` among them too, and a join of five strings and such a value 0.76 times.
Until the eleventh review the join tried the stock function first over a list with no metatable, and until the twelfth it read the type of each element before the stock call.
By runs of the same five blocks on those trees, the first form took 0.37, 0.21, and 0.52 times the time of `50fd7841` for the three rows of strings or of numbers alone and 1.24 and 1.47 times for the two with a value, and the second 0.76, 0.72, and 0.86 times and 0.85 and 0.92 times.
Each of the two failed joins with `not enough memory` that `50fd7841` makes, as "The problem" tells.

The joins near the memory limit on the last tree against `50fd7841`, in a release build, each join in a block of a fresh VM with the coroutine shims.
Eight shapes of list were joined at 17 sizes under 4 MiB, 60,000 to 140,000 elements by 5,000, and at 11 sizes under 64 MiB, 1,200,000 to 2,200,000 by 100,000: strings, integers, floats, integers with a value with `__tostring` last, in the middle, and first, and floats and strings with such a value last.
Each of the 224 joins fits or fails with `not enough memory` on the last tree as it does on `50fd7841`: under 4 MiB the two shapes of floats join up to 95,000 elements and the other shapes up to 130,000, and under 64 MiB every shape joins up to 2,000,000.
A sort of integers at the same 28 sizes fits or fails as on `50fd7841` too, up to 130,000 and up to 2,000,000.
With a string held beside the list, the join of 99,999 integers and a value with `__tostring` under 4 MiB fails for 79 of 151 sizes of that string, 0 to 600,000 bytes by 4,000, where `50fd7841` fails for 92, and the join of 100,000 integers alone gives the same two counts.
The sizes that fail are not the same on the two trees: in a run of the thirteenth review of that block with the string made first, which gave 79 and 89, 15 sizes failed on the last tree alone and 25 on `50fd7841` alone, in three bands on each tree.
By the fourteenth review's run of that block by 2,000 bytes, the bands of the last tree are 24,000 to 134,000, 258,000 to 330,000, and 436,000 to 566,000 bytes of held string, and those of `50fd7841`, in the VMs that start with 102,843 bytes, are 12,000 to 168,000, 284,000 to 356,000, and from 470,000 to the end of the sweep, so the edges of a band lie 12,000 to 34,000 bytes apart on the two trees.
The join of 1,599,999 integers and a value under 64 MiB fails for 3 of 21 sizes of the string, 0 to 8,000,000 bytes by 400,000, on both trees, and by smaller steps its band starts at a held string of 6,492,000 bytes on the last tree and of 6,520,000 on `50fd7841`, with the string made before the list, by the thirteenth review's run.
With the list made first, by steps of 4,000, the last tree joins beside 6,488,000 bytes and fails beside 6,492,000, and `50fd7841` joins beside 6,480,000 and fails beside 6,488,000, by the fourteenth review's run, whose report does not give the outcome of `50fd7841` beside 6,484,000.
The other edges of the bands under 64 MiB lie 20,000 to 36,000 bytes apart on the two trees, with the string made first, by that review's run.
The thirteenth review also joined 12,592 lists under 4 MiB beside other live data, a held string, a second list, closures, a table of tables, or garbage made first: 5,071 failed on the last tree and 5,092 on `50fd7841`, 834 of them on the last tree alone and 855 on `50fd7841` alone.
With no other data, at sizes round the boundary of each shape, 20 of 1,310 joins failed on the last tree alone and none on `50fd7841` alone, each a list of distinct strings: 51,000 strings `'s' .. i` fail here and join there.
With the loop of `50fd7841` put into the chunk of the last tree, so that one VM has both, 18,060 joins differed in 21: 11 failed with the loop of the last tree alone and 10 with the other alone.
So near the memory limit a join fits or fails by the state of the heap, on `50fd7841` too, and the two trees differ there by the heap that a VM holds when a block starts, as "Known" tells.
The sorts of 100,000 integers in the first two tables of this section are of trees before the merge was written once for each order, and the sorts of the first three are of trees that copied a list with no metatable by `table.move`: the table of the sorts has both on the last tree.

The readers of a table that has a metatable, in a release build, in milliseconds.
Each number is the least of seven runs of a block, and a row gives the least and the most of three rounds, each round one tree after the other, at load averages of 4.5 to 6.8: on a copy of `22a0992f` and on the final tree.

| Block                                                                      | `22a0992f` | This change |
| -------------------------------------------------------------------------- | ---------- | ----------- |
| `json.encode` of ten lists of two integers from `json.decode`, 100,000     | 718 to 726 | 665 to 678  |
| `messages:user` of the same list, 50,000                                   | 390 to 403 | 423 to 427  |
| `messages:user` of ten plain lists of two integers, 50,000                 | 301 to 307 | 337 to 340  |
| `next` over a table of `var` with three keys, 1,000,000                    | 899 to 945 | 785 to 786  |
| `pairs` over a table with three keys and an empty metatable, 300,000 loops | 562 to 585 | 518 to 526  |
| `json.encode` of a table of `var` that holds three tables, 100,000         | 410 to 419 | 364 to 375  |

Three earlier rounds, at load averages of 3 to 8, had the tree as it read the fields of a metatable by Rust text beside the other two, before `view_data` made its budget at need.
In them `22a0992f` took 705 to 726, 391 to 394, 302 to 308, 907 to 928, 569 to 603, and 403 to 424, the tree that read by Rust text 797 to 821, 491 to 510, 336 to 340, 1000 to 1033, 568 to 613, and 439 to 463, and the tree with the names 658 to 684, 422 to 438, 333 to 354, 813 to 830, 528 to 547, and 369 to 383.
A round before those three, begun as the build of the tree with the names ended, gave 764, 459, 356, 935, 603, and 428 on it, and is left out.
With the test of a weak table taken out of the read, the tree that read by Rust text took 696, 438, 334, 906, 535, and 381 in one round, against 794, 498, 343, 1004, 562, and 439 with the test in that round: 0.09 µs to 0.15 µs for each table that has a metatable.
With the name of `__mode` kept in the VM's app data, it took 784, 474, 341, 949, 547, and 414.
The second and the third row are a conversion to data, which takes 5% to 16% more than on `22a0992f` over the six rounds: 0.04 µs to 0.09 µs for each of the eleven tables of a call.
The other four rows take 4% to 17% less.

The same readers of a table with no metatable, in a release build, in milliseconds: the least of nine runs of a block, in three rounds at load averages of 3.4 to 5.2.

| Block                                                        | `22a0992f` | This change |
| ------------------------------------------------------------ | ---------- | ----------- |
| `next` over a table with three string keys, 1,000,000        | 613 to 630 | 592 to 597  |
| `next` of an empty table, 2,000,000                          | 221 to 228 | 198 to 214  |
| `pairs` over a table with three string keys, 300,000 loops   | 461 to 468 | 471 to 515  |
| `pairs` over a list of three items, 300,000 loops            | 341 to 347 | 344 to 347  |
| `pairs` of an empty table, 1,000,000                         | 537 to 550 | 538 to 552  |

`view_data` made a `WalkBudget` at each call, which a review measured at 13 ns, and in that review `pairs` of an empty table took 546 to 560 against 532 to 542; it now makes one at the first `__mode` that has bytes.
The third row is 0.7% to 11% more in these rounds, and its runs differ more than the trees do: 1,000,000 calls of `pairs` on that table from Rust took 1507 ns and 1601 ns a call on `22a0992f` and 1480 ns and 1302 ns on the final tree, in two rounds.
The `next` rows take 3% to 12% less, and the cause of neither difference was found.

Of the depth of the replacements: a replacement calls the author's `__tostring` or comparison function as a Lua function, which takes none of Lua's 200 C calls.
A `__tostring` that prints its own value with `tostring`, `string.format`, or `table.concat`, and a comparison function that sorts, therefore nest until Lua's own stack is full, and fail with `stack overflow` at the default memory limit of 64 MiB, where stock Lua fails with `C stack overflow` within its limit of 200 C calls, `LUAI_MAXCCALLS` in `ldo.h`: a review counted 196 calls on a stock Lua 5.5.1.
The nests through `tostring`, `string.format`, `table.concat`, and `table.sort` fail after 0.09 s to 0.31 s in a debug build and after 0.03 s to 0.05 s in a release build, in the runs made on the last tree at load averages of 4 to 15.
Until the eleventh review the nest through `table.concat` failed after 1.7 s to 2.6 s in a debug build and after 1.5 s to 2.5 s in a release build where the `__tostring` is `return table.concat({ self })`, and after 2.8 s to 3.4 s and after 2.7 s to 3.5 s where it is `local s = table.concat({ self }) return s`.
Each of those ranges is the least and the most of all the runs made, by the author and by reviews, at load averages of 2.5 to 13.
The time of that nest did not follow the load: one release build of one tree gave 1.6 s to 1.8 s, 2.0 s to 2.1 s, and 2.3 s to 2.5 s for the first form in three runs, the second at a load average of 2.8 and the third at one of 7 to 12, and the cause was not found.
Each level of that nest had a failure of the stock function, which the replacement caught, and Lua walks its whole call stack after a failure that a `pcall` catches (`stackinuse` under `luaD_shrinkstack` in `ldo.c`).
So the time of that nest went with the square of its depth, which Lua's limit of 1,000,000 stack slots bounds, `LUAI_MAXSTACK` in `ldo.c`.
Lua raises that failure in the frame that asks for more stack, so its text starts with `?:?:`, which Lua writes for a function with no debug info, when that frame is the replacement's, and with the author's position when it is the metamethod's.
The rule on the position of an Engine chunk takes the `?:?:` off.
A `__len`, a `__lt`, an `__index`, or a `__newindex` that calls the replacement again is a metamethod that Lua runs for an operator of the replacement, which takes one of Lua's C calls at each level, so that nest fails with `C stack overflow` and no position, as in stock Lua.
A probe ran six such nests, through the `__len`, the `__lt`, the `__index`, and the `__newindex` of a sort and through the `__len` and the `__index` of a join: a `pcall` around each caught the string `C stack overflow` with no position, after 196 levels, and after 195 with one more `pcall` around the probe.
The stock `lua5.5` 5.5.1 of the machine has 196 levels for that nest in its main chunk, 195 in a coroutine, and 194 with one more `pcall` around it there.
On `22a0992f` each of the six fails after 98 levels with no position, and after 97 with the author's position in front of the text when one more `pcall` is around the probe.
With the read of a metamethod by Rust text, which `mlua` pushes under a protected call, five of the six gave an error value, since that protected call was the C call that met the limit.
A `__len` that takes the length again, with `tostring({})` at each level, fails with the author's line in front of `C stack overflow`, as in stock Lua, where `22a0992f` has no line.
With `string.format('%d', 1)` or `table.concat({ 'a', 'b' })` at each level the text has no position, on `22a0992f` too, where stock Lua has the author's line: each calls the stock function under a `pcall`, and that is the C call that meets the limit.
The failure is the same in every run.
Lua goes on from a failure that a `pcall` caught inside a coroutine with its count of C calls set back (`precover` under `lua_resume` in `ldo.c`), and a block is a coroutine.
So a nest of such metamethods with a caught failure at each level passes the 200 C calls and runs until Lua's stack is full: a `__len` that calls `pcall(error, 'x')` and takes the length again fails after 250,036 levels and 37 s in a release build, on `22a0992f` and here.
Until the eleventh review the join of a value that is no string and no number had a caught failure, that of the stock function, so a `__len` that joins a list with the message list in it and takes the length again failed with `stack overflow` after 249,982 levels and 38 s in a release build, where `22a0992f` fails at once with `C stack overflow` at 195 levels.
The join now reads the elements itself and makes its one stock call after them, which refuses none, and that nest fails at 196 levels: with an error value for a list that holds the message list, as "Known" tells, and with the string `C stack overflow` for a list that holds a table with `__tostring`.
Under a smaller memory limit the nest can fill the heap before the stack, and it then fails with `not enough memory`.
A probe ran the four nests at limits of 1, 2, 4, 8, 16, 24, 32, 48, and 64 MiB: the nest through `tostring` fails with `not enough memory` up to 16 MiB, that through `table.sort` up to 24 MiB, and that through `string.format` up to 48 MiB, and each fails with `stack overflow` at the limits above.
The nest through `table.concat` failed with `not enough memory` up to 24 MiB before the eleventh review, and does up to 16 MiB on the last tree.
Each `__tostring` of that probe returns the call, as in `function(self) return tostring(self) end`, which is a tail call.
With the result kept in a local first, `local s = tostring(self) return s`, the nest through `tostring` fails with `not enough memory` up to 24 MiB, and those through `table.concat` and `string.format` up to 24 MiB and 48 MiB.
A function of the author's that calls itself with no replacement between, `local function f() return 1 + f() end`, fails with `not enough memory` at each of the nine limits, on `22a0992f` too.

Of the order of other containers, read and left as they are:

- **The hash containers of the Engine and Harness crates.** No order of a `HashMap` or `HashSet` reaches an effect, an event, or a record.
  The withdrawn ids of a step are sorted when the step is taken, the ids that wait on a task are sorted, the registries of tools, streams, and Packs are ordered maps, and the loops over the file system and the admission add up or check, in any order.
  The `headers` map of the MCP Plugin reaches the HTTP request and a sorted debug print only.
- **The Lua shims.** The option check of a task walks with the Engine's `pairs`, a task set is read by index from 1 to the first nil, as `ipairs` reads it, and the forwarder of the globals copies.
  The `tasks` chunk reads a set, a handle, and the options of the author's by index and by key, and it now refuses a weak one.
  The guard of the globals reads the metatable that the author gave the globals, as Lua reads a metatable.

## Left alone

Closed here, of what the first plan left alone:

- **The conversion of a table with a gap,** by the rule on a table that becomes data.
- **An offer whose `__index` fills a gap,** by the rule on the array of an offer.
- **The size of one refusal of `tools.adhoc`,** by the rule on a quoted key or name.
- **A weak table that another Engine function reads,** by the rule on a weak table in every reader.
- **The guide in `runvil-docs`,** which changes with this plan.

Known:

- **The position rule changes a text that only looks like a position.** A text that starts with `?:?: `, or with `crates/runvil-internal/lua/src/`, a name with no `/`, `:`, or line break in it, `:`, digits, and `: `, loses that start, whoever wrote it.
  The loss is that one start: `error('?:?: boom', 0)` reads `boom`.
  Under a `pcall`, a `__close` handler gets a failure as Lua raised it, with the position, because it runs before the Engine's `pcall` reads the failure.
  That is a refusal that Lua raises in a replacement and one that it raises in the guard of the globals for a handler it cannot index, each with `?:?: ` in front.
  It is also a stack overflow, with `?:?: ` or with an Engine file and a line in front, and an `error` at level 3 in a function under the Engine's `pcall`, with a line of `__impl_coro.lua` in front, where the `pcall` gives `boom`.
  Under an `xpcall` a handler gets what the message handler returned, as in stock Lua, and that handler got the text without the position.
  The refusals in a replacement are the read or the write of a list that takes none, the call of a `__tostring` that cannot be called, and the comparison of two values with no order.
  Stock Lua gives a handler those refusals with no position, so a handler that compares the text finds the difference, and the `pcall` around it finds none.
  The text without the start is a new string, so a caught text of N bytes that has such a start needs N bytes of the heap for it, and with less free the Engine's `pcall` raises `not enough memory`, where `22a0992f` returns `false` and the text.
  A review ran `pcall(error, s, 0)` under a limit of 4 MiB for an `s` of 2,240,000 bytes that starts with `?:?: `: the block fails with the memory error, and the handler of an `xpcall` gets it as an error table.
  A `pcall` that returned the text with its start when the copy fails would hand the author's code the position of an Engine chunk, or not, by the memory that is free.
- **An argument error under a tail call or a `__call` metamethod.** An argument error names a replacement as the author's call is written, and the calls below read otherwise than in stock Lua, for the reasons under "Decisions".
  A replacement that is tail-called is named by the field of the library: `local order = table.sort` and then `return order(5)` reads `sort`, where stock Lua reads `order`, and `return table.sort(5)` reads the same in both.
  Its own refusal is then on the line that called the function the `return` is in, and has no position when no Lua code called that function, where stock Lua has the line of the `return`: a tail call puts the replacement in the place of that function, so the code that called the replacement is the code that called that function.
  The guard of the globals tail-calls a handler that is a function, so a replacement that is the `__index` or the `__newindex` of the globals is named that way too: after `setmetatable(_G, { __index = string.format })`, a read of an unset global reads `bad argument #1 to 'format'`, where stock Lua reads `'index'`, and `22a0992f` reads `'format'` too.
  The tail call keeps the levels of the handler as stock Lua has them, and leaves no frame of the guard for the name to be read from.
  The Engine's `xpcall` tail-calls the author's handler, on `22a0992f` too, so a replacement that is the handler is named that way as well: `xpcall(function() error({}) end, string.format)` returns `bad argument #1 to 'format' (string expected, got table)`, on both trees, where stock Lua reads `'string.format'`.
  That tail call leaves no frame of the Engine's either.
  A stock function that is the handler reads by its name in the library, as in stock Lua: the Engine calls the handler as a value with no name, so Lua takes the name from the search.
  A method call that is a tail call counts its value, and a refusal of that value is no bad self: `return ('%d'):format('x')` names argument 2, where stock Lua names argument 1, and `return text:format()` on a table reads `bad argument #1 to 'format'`, where stock Lua reads `calling 'format' on bad self`.
  A replacement that is the `__call` of a value has that value among its arguments: with `callee = setmetatable({ 2, 1 }, { __call = table.sort })`, `callee(5)` names argument 2, where stock Lua names argument 1, and a refusal of the value itself reads `bad argument #1`, where stock Lua reads `bad extra argument #1`.
  A replacement that a block took out of its field of the library, or put in another, and that no Lua code calls, as in `pcall(sort, 5)` for a local `sort`, is named `table.sort`, where stock Lua reads `?`, or the field that it finds the function in.
  A name of the call that is not UTF-8 reads U+FFFD for each part that is not, where stock Lua writes the bytes.
  Each of those texts is the same in every run, and a probe ran each beside stock Lua.
  The count of a method call that is no tail call, `#2` in the first plan where stock Lua says `#1`, is now stock Lua's.
- **A sort of three or more items of mixed types can name another pair than stock Lua.** The refusal of a comparison names the types of the two items that the sort compares first, and a merge sort compares other pairs than the quicksort of stock Lua.
  `table.sort({ 1, {}, 'x' })` reads `attempt to compare table with number`, where stock Lua reads `attempt to compare string with number`, and `table.sort({ 1, 2, 'x', 3 })` reads `attempt to compare number with string`, where stock Lua reads `attempt to compare string with number`, by a review's run.
  For two items the text is stock Lua's.
  The text is the same in every run, a test holds the first, and the page states it.
- **A stock C function that a replacement runs as a metamethod is named by the event.** A C function reads the name of its call from the Lua code that called it, and takes its name in the library only when no Lua code did (`luaL_argerror` in `lauxlib.c`).
  Under the stock `table.concat` or `table.sort` a C function calls the metamethod, and under a replacement Lua code does, at an operator.
  So `table.concat(setmetatable({}, { __index = string.rep, __len = function() return 1 end }))` reads `bad argument #1 to 'index' (string expected, got table)`, where stock Lua reads `'string.rep'`.
  A `__len` that is `math.floor` reads `'len'`, a `__newindex` of a sorted list that is `string.rep` reads `'newindex'`, and a `__lt` that is `string.rep` reads `'lt'`, by a review's run.
  A stock function that is the `__tostring` of a value or the comparison function of a sort reads as in stock Lua, since the replacement makes a plain call of each.
  Since the sixth review it reads by its name in the library in every run, where stock Lua reads another global that holds the function in some runs, as "The rule" tells.
  The reads of `a590ed58` are Lua code too, so the text is the same there by its code, which was not run.
  The text is the same in every run, a test holds two of the four beside stock Lua's, and the page states it.
  A fix is a capture for each read of a list, which a join and a sort of a list with a metatable would pay at each item; it was not built.
- **A capture that makes a Lua string at Lua's limit of nested C calls, or of its stack, fails as an Engine function does.** A capture of the replacements makes a Lua string, under a protected call of `mlua`'s, to refuse, to read the metatable of a userdata, which `mlua` reads by Rust text alone, to print a Rust callback's failure, and to print a value whose `__name` has a zero byte in it.
  A capture reads the metatable of a userdata to print it, to take it as the list of a join or of a sort, to join it as an item of a list, and to compare it in a sort.
  Inside a nest of about 196 metamethods that Lua runs for an operator, that protected call can be the C call that meets Lua's limit of 200.
  A `pcall` around the nest then catches an error value that reads `prompt:2: C stack overflow. The Lua code failed at runtime. Fix the code at this location.` for a call on line 2 of the block, where Lua's own failure is the string `C stack overflow`.
  Whether it is an error value follows the length of the traceback that `mlua` makes for the failure: one past 1,024 bytes needs a nested C call more to close its buffer, and the failure is then Lua's string, on `50fd7841` too, by the eighteenth review's reading of `mlua` and of Lua and by its run of one format inside a function with a name of 1 byte and with one of 40; one block gives one result in every run.
  A probe ran a `__len` that takes the length again, with one call more at each level: `tostring` of the message list gives the error value at 196 levels, where `22a0992f` gives the string, and so does `tostring` of a table whose `__name` has a zero byte; `string.format('%s', ...)` of the message list gives the string on both trees, at 195 levels here and 194 there, and `string.format('%s', ...)` of a table whose `__name` has a zero byte gives the error value at 194 levels, and of a failure that a `__close` handler received at 195, where `50fd7841` gives the string at those levels, by the eighteenth review's probe.
  The nineteenth review ran that probe in a VM with the shims for a block that starts at each of fifteen lines of its file, from 1 to 10,000, since the line stands in each frame of the traceback.
  `string.format('%s', ...)` of the table gives the error value from a block in lines 1 to 99, with a traceback of 1,009 and 1,021 bytes, and the string from line 100; with 10 more lines in front of the nest it gives the error value in lines 1 to 9, and with 100 more at no line.
  `string.format('%s', ...)` of the failure gives the error value in lines 1 to 9, with a traceback of 1,020 bytes, and the string from line 10, and `json.encode({ 1 })` the error value in lines 1 to 99 and the string from line 100.
  `tostring` of the table and of the message list gives the error value at line 5,000 and the string at line 10,000, and `tostring` of the failure the error value at line 999 and the string at line 1,000.
  That review also ran a nest of `__len` handlers that are each a call of a local function whose name has 1 to 65 bytes, on both trees: the level that meets the limit is the same on the two for each call, and the kind of the failure goes by the length of the name.
  `string.format('%s', ...)` of the table meets the limit at 194 levels, with the error value for a name of up to 9 bytes and the string from 13 bytes here, and the string at each length on `50fd7841`; of the failure at 195 levels, with the error value up to 5 bytes and the string from 9 here, and the string at each length there.
  `tostring` of the table meets it at 196 levels, with the error value up to 13 bytes and the string from 17 here, and the error value up to 3 bytes and the string from 5 on `50fd7841`; `tostring` of the failure at 197 levels, with the error value up to 9 bytes and the string from 13 here, and the error value at 1 byte and the string from 2 there.
  So the two trees make the text at one depth and differ by the traceback: a frame of this change's chunk, which has no debug info, has a `?` where a frame of `50fd7841` has the name of the file of its chunk.
  A join of the message list at each level, and a sort of a list that holds a table with `__lt` and the message list, give the error value at 196 levels, where `22a0992f` gives the string with the author's position in front at 195.
  A join of a list that holds a failure that a `__close` handler received joins at 196 levels and gives the error value at 197, where `50fd7841` gives the string at both, by the nineteenth review's run in a release build.
  A join of a list that holds the message list gives the error value at 196 levels too, where that nest ran to the end of Lua's stack before the eleventh review.
  In each of those runs the message list is a local of the block: a block reads the global `messages` through the guard of the globals, which is a metamethod, so a nest that reads the global at each level meets the limit in that read, with Lua's string and the author's line in front.
  `tostring` of an error value at each level gives the error value at 197 levels, where `22a0992f` gives the string at 195: the `__tostring` of an error value is a Rust function of the Engine, which reads the message by Rust text.
  `json.encode({ 1 })` at each level gives the error value on both trees, as a Rust function of the Engine does at that limit.
  The end of Lua's own stack can be met in the same protected call.
  A `__tostring` that prints the message list and then its own value with `tostring` was run with 0 to 23 more lines of a local in it: a `pcall` around the nest caught an error value that reads `prompt:13: stack overflow. The Lua code failed at runtime. Fix the code at this location.` at one of the 24 sizes of frame, and the string `stack overflow`, with the author's position or none, at the other 23, where `22a0992f` gives the string `C stack overflow` at all 24; a review found it.
  The other reads of the metatable of a userdata are the same call, and were not run at that limit.
  The failure is the same in every run, and a block with no such nest does not meet it.
  A fix reads the metatable of a userdata with no protected call, which `mlua` 0.12.0 does only in a walk of all its fields; the walk was not built, for its cost at each comparison of a sort of userdata values, which was not measured.
- **A `C stack overflow` under `string.format` or `table.concat` has no position.** Each calls the stock function under a `pcall`, on `22a0992f` too, and a `pcall` is a nested C call.
  So a `__len` that takes the length again, with `string.format('%d', 1)` or `table.concat({ 'a', 'b' })` at each level, meets Lua's limit in that `pcall`: the caught text is `C stack overflow`, on both trees, where stock Lua puts the author's line in front.
  The join of a list that holds a table with `__tostring` gives the same text there.
  The failure is the same in every run, and a test holds the text.
- **`string.format` holds the text in front of an argument with `__tostring` beside the result.** The replacement gives the stock function the part of the format in front of such an argument before it runs the `__tostring`, as "Decisions" tells, and joins the texts of the parts at the end, where `50fd7841` makes the result in one call of the stock function.
  At the default limit of 64 MiB, in a release build, by sizes in steps of 1 MiB: `string.format('%s%s', text, value)` formats a text of 21 MiB and fails with `not enough memory` from 22 MiB, where `50fd7841` formats 25 MiB and fails from 26.
  `string.format('%s%s%s', half, value, half)` formats a result of 25 MiB and fails from 26, where `50fd7841` formats 39 MiB and fails from 40, and a format of 15 MiB that ends in `%s` is formatted and one of 16 MiB fails, where `50fd7841` formats 19 MiB and fails from 20.
  With a string in the place of the value, both trees format a text of 25 MiB and fail from 26.
  By reckoning, which agrees with those runs, the call holds such a text three times at once where it is an argument, as the argument, as the text of its part, and as the result, and four times where it is the format, whose part is a string of its own too.
  The failure is `not enough memory`, which a `pcall` catches, and a format with no such argument is one call of the stock function, as before.
  A fix makes the result in one call of the stock function after the last `__tostring`, and formats a part in front of one only to see whether the stock function refuses it; it was not built.
  The text of such a part is then garbage beside which the buffer of the last call grows with no collection, which is the fault of the join that the eleventh review found.
- **A join near the memory limit fits or fails by the state of the heap.** The stock function joins in a buffer that grows with no collection, and it makes a string of each number, so a join of a list that takes a large part of the memory limit fits or not by where Lua's collector stands when the stock call starts.
  A string of another size held beside the list can change the outcome, on `50fd7841` too: under 4 MiB the join of 99,999 integers and a value with `__tostring` fails for 79 of 151 sizes of a held string, where `50fd7841` fails for 92, by the runs under "What the build found".
  On this change every VM starts a block with one heap, in each of 3,035 VMs of a review's runs, and a block whose list is in a local gave the same outcome in each run that was repeated.
  A block that keeps a list in a global does not, by the sixteenth review's runs in a release build: after `list = table.create(25000) for i = 1, 25000 do list[i] = i + 0.5 end for i = 1, 25000 do local s = 's' .. i end` the heap was 508,157 bytes in 115 of 120 VMs and 767,773 or 767,774 in 5, each VM having started alike.
  Under 4 MiB, the join of such a list of 30,000 strings beside a held string of 1,524,000 bytes was made in 6 of 100 VMs and failed in 94, and beside one of 1,580,000 bytes it was made in 93 and failed in 7; of 141 sizes of the held string, by 16 VMs each, 7 to 11 had two outcomes on this change and 0 or 1 on `50fd7841`.
  So near an edge of a band, such a join is made in one run and fails in the next, in a share of the VMs that goes from none to a half by what else the block holds, on `50fd7841` too.
  The cause is the seed of Lua's string hash, which `mlua` takes anew for each VM: the seed sets the order of the names in a table, the table of the globals among them, the collector marks the values of a table in that order, and the step of the collector that comes to a list of 25,000 slots ends with it, so the mark phase takes one step more or one fewer by how much work lies behind the list in that order, by the seventeenth review's reading of Lua's collector and its runs.
  Of 800 VMs of that review's tree, the heap after the block above was 508,112 bytes in 754, among them all 742 in which `math`, `models`, `store`, `table`, `tasks`, or `tools` comes behind `list` in the order of the globals, and another size in 46 of the other 58.
  A local table of `K` slots held beside the list is `K` units more of that work: the heap after the block was a step of the collector from the commonest in 12 of 200 VMs of this change and in none of 182 of `50fd7841` with no such table, in 92 of 200 and in 67 of 174 with one of 1,000 slots, in 44 of 200 and in 88 of 190 with one of 1,200, and in none on either tree with one of 1,800, each VM of `50fd7841` being one that started with 102,843 bytes.
  So `50fd7841` has the two outcomes too, among VMs that start with one heap: the sizes at which a block has them are one step of the collector wide, and the copies of the libraries that name a stock function, about 260 units of that work, put them 200 to 300 slots lower on this change, so the block above lies just inside them here and just outside them there.
  This change has a second, smaller spread that the runs of `50fd7841` lack: in about one VM of 28 the heap after such a block lies 30 or 91 bytes from the commonest of its step, in 63 of 1,800 VMs over nine sizes of that table from none to 2,400 slots, 4 of 200 at 1,800 slots, against none of 1,800 VMs of `50fd7841`, by the eighteenth review's runs in a release build; on the tree of the seventeenth review it was 1 to 152 bytes, in 178 of 5,000 VMs, by that review's count of the seventeenth review's log.
  The VMs 30 bytes apart held one heap after two full collections, 358,191 bytes in each of 400 at 1,800 slots, so the spread is in what the collector had not freed when the block ended, as the step is.
  With the copies of the libraries left out, that review's tree had one heap in 400 VMs at 1,800 slots and no third heap at 200, 1,000, and 1,500, and the tree of the seventeenth review with no copies had 15 VMs of 5,000 that lay 915 bytes off, all with a table of 400 slots; why the spread comes with the copies was not looked for.
  The nineteenth review found what the step and that spread have in common: the collector marks in steps while the block runs, and what a step marked and the block then dropped stays for that cycle, so the bytes that the cycle counts as live, and with them the start of the next cycle, go by where the steps fall, which the seed moves.
  After the second cycle of the block above, with the table of 1,800 slots, the collector counted 341,337 bytes as live in 567 of 600 VMs and 341,307 in 33, each VM having started the block with one heap and one state of the collector.
  The bytes of that spread are no bound of the limits at which the join has two outcomes.
  With a join of the list at the end of that block, the limits under which the block fails lie in bands, so a larger limit can fail a block that a smaller one runs, and near an edge of a band the block has both outcomes, on `50fd7841` and on `af336702` too.
  The nineteenth, the twenty-fourth, and the twenty-fifth review scanned such blocks, and a finer scan found a band and edges that a coarser one had stepped over: the twenty-fourth review's scan, with 12 VMs every 8,000 bytes between two edges, gave no VM from 1,068,000 to 1,117,021 bytes for that block, where every one of 40 VMs of the twenty-fifth review's scan ran it at each of 23 limits from 1,089,250 to 1,094,750.
  So this entry lists no bands: a scan gives the bands that it found, a band narrower than its step can lie between two of its limits, and the windows below are those that the runs found and no bound.
  That block, with its table of 1,800 slots, has both outcomes on this change in three windows of the limit, of about 4,000, 9,000, and 8,500 bytes, and within less than 500 bytes of six of its edges on `master`, three by the twenty-fourth review's runs of `50fd7841` and three more by the twenty-fifth's of `af336702`.
  The same list with no table and no strings beside it, `list = table.create(25000) for i = 1, 25000 do list[i] = i + 0.5 end local joined = table.concat(list)`, in a VM with no tools and no models, by the twenty-fifth review's scan of every 500 bytes from 800,000 to 1,450,000, with 8 VMs at each limit and 40 near an edge: on this change it has both outcomes in eight windows, five of them of 4,000 to 9,000 bytes, and every VM runs it from 1,435,000 bytes; on `af336702` it has both outcomes at ten places, each under 2,500 bytes, and every VM runs it from 1,439,000.
  Below those limits it fails in every VM in bands, three of them above 1,000,000 bytes on each tree, the last from 1,368,000 to 1,426,500 bytes on this change and from 1,372,500 to 1,436,500 on `af336702`.
  The 991,933 and the 987,492 bytes that the twenty-fourth review's bisection gave for this change and for `50fd7841` are the lower edges of one band each, in a VM with tools and models, and no least limit: every VM of that scan ran the block from 947,500 to 960,000 bytes on this change, and at 888,500 and 889,000 on `af336702`.
  With a table of 1,000 slots in the place of the 1,800, the two trees change places, by the twenty-fifth review's runs of 100 VMs every 2,000 bytes: the join has both outcomes in three windows on this change, the widest of 34,000 bytes of the limit, and in two on `af336702`, of 66,000 and of 64,000 bytes, in which a third to two thirds of the VMs fail, with seven more of 8,000 to 24,000 bytes below them by 24 VMs every 4,000 bytes.
  Of the other block of this entry: under limits from 11,000 to 23,000 bytes above 4 MiB, 1 to 12 of 128 VMs of this change failed the join of 30,000 strings beside a held string of 1,600,000 bytes, where none failed at 10,000 bytes above and all at 24,000, and 120 to 123 of 128 failed from 64,000 to 74,000 bytes above, where all failed at 62,000 and none at 76,000.
  On `50fd7841` that block failed in 14 and in 8 of 128 VMs at 31,000 and 32,000 bytes above 4 MiB, in none at 30,000 and in all at 33,000, and in 117 of 128 at 83,000, in all at 82,000 and in none at 84,000: at each of those three limits the VMs that started with 102,843 bytes had one outcome and those that started with 105,992 the other.
  So that block has both outcomes over about 13,000 bytes of the limit at one edge of its band and over 10,000 to 14,000 at the other on this change, and over 1,000 to 3,000 and over less than 2,000 on `50fd7841`.
  So which tree has the wider window goes by the block: this change at three of those four blocks, and `af336702` at the fourth.
  The call that fills the limit decides whether a block has the two outcomes: Lua tries an allocation of its own that the limit refuses again after a full collection, but for the growth of its stack, and the buffer of `table.concat` and of a function of the string library that builds its result in one grows by a call of the allocator with no second try, so what the collector has not freed counts against a buffer and against the stack.
  With one call in the place of the join of the block with 1,000 slots, by the twenty-fifth review's runs of 40 VMs at each limit: a recursion of 5,000 levels has both outcomes in five windows of 26,000 to 36,000 bytes on this change and in six of 24,000 to 26,000 on `af336702`, and `local copy = { table.unpack(list) }` fails with `too many results to unpack` in 11 to 21 of the 40 at 39 limits over 38,000 bytes on this change, and in 17 to 29 at 29 limits over 28,000 on `af336702`, where the other VMs run.
  On this change, `string.upper` of 400,000 bytes failed there in 7 to 10 of 24 VMs over 30,000 bytes of the limit, and `string.sub` of 400,000 bytes, which builds no buffer, had one outcome at each of 161 limits; `table.create(50000)` had one outcome at each of 161 on both trees.
  `string.byte` and `utf8.codepoint` ask for one slot of the stack for each byte of their slice, and `string.unpack` for each item, and each fails in its own words where the stack cannot grow, `stack overflow (string slice too long)` and `stack overflow (too many results)`, by the twenty-sixth review's runs at the end of that block, in a VM with no tools and no models: `local copy = { string.byte(big, 1, -1) }` of a string of 25,000 bytes fails so in 10 to 20 of 40 VMs of this change at each of 15 limits from 1,228,000 to 1,256,000, and in 3 to 9 of 16 VMs of `af336702` at each of 14 limits from 1,120,000 to 1,250,000, where the other VMs run; `utf8.codepoint` of that string fails so in a part of the VMs on both trees, and so does `string.unpack` of 25,000 items, with its text.
  With the count of the results of that `string.byte` taken inside a `..`, one block under one limit fails with `not enough memory` in a part of the VMs and with `stack overflow (string slice too long)` in the others, on both trees.
  In that VM, `{ table.unpack(list) }` at the end of that block fails in 11 to 23 of 40 VMs of `af336702` at each of 29 limits from 1,090,000 to 1,230,000, over 140,000 bytes, and in 4 to 8 of 16 VMs of this change from 1,210,000 to 1,230,000, where the VM with tools and models gave 28,000 bytes for `af336702` and 38,000 for this change above, so the window goes by what else the VM holds too.
  With one allocation in the place of the join of the block with 1,800 slots, `string.rep('x', 400000)` failed in 10 and in 15 of 200 VMs of this change at two limits one byte apart and had one outcome at each of nine limits on `50fd7841`, and `table.create(50000)` and a `..` that makes a string of 400,000 bytes had one outcome at each limit on both trees, by the twenty-fourth review's runs.
  With the list in a local variable of its own, the block with 1,000 slots has one heap in front of the call in each of 200 VMs of this change, and one outcome at each of 271 limits, of 40 VMs every 2,000 bytes, on both trees, for the join and for the recursion; it fails under bands of limits all the same.
  A list that a table holds under a name is in the case of a list in a global, with no global of the block's own, since the seed sets the order of the names of every table, by the twenty-sixth review's runs.
  With `local state = { list = table.create(25000), other = table.create(N) }` in the place of the global list, the heap in front of the join was one of two at four sizes of `other` from 1,400 to 1,550 slots on this change, the smaller in 33 to 40 of 80 VMs, and at six sizes from 1,400 to 1,900 slots on `af336702`: 635,171 or 731,024 bytes at 1,500 slots on this change and 731,839 or 760,692 on `af336702`, and which of the two fields Lua's walk of the table gives first told the heap in each of 200 VMs of this change.
  At 1,500 slots the join of that block has both outcomes at 32 of 201 limits from 700,000 to 1,500,000 on this change, in 11 windows, of which one is of 40,000 bytes, and at two limits on `af336702`; at 1,700 slots it has one outcome at each of 151 limits on this change and both at one limit on `af336702`, by 24 VMs every 4,000 bytes.
  In a VM with no tools and no models, a local table of six names, one of them the list, had two heaps in 400 VMs of this change, 722,155 bytes in 344 and 751,008 in 56, and two for each of the two heaps that a VM of `af336702` starts with, and the join of that list, by 24 VMs every 4,000 bytes from 900,000 to 1,500,000, has both outcomes in one window on this change, from 1,168,000 to 1,176,000, and in four on `af336702`; the same six values under the integer keys 1 to 6 had one heap in 400 VMs of this change and one outcome at each of 76 limits.
  A list that `var` alone holds had three heaps in 200 such VMs of this change, and its join has both outcomes at 12 of 81 limits from 700,000 to 1,500,000 on this change and at 14 on `af336702`, by 16 VMs every 10,000 bytes.
  In the twenty-sixth review's probe VM, which has tools and models, the list and the second table as two locals, or as the two items of a local list, had one heap in 64 VMs at each of seven sizes on this change and of nine on `af336702`.
  A global beside a local list brings more than one heap back: with a global function that reads the list the block had three heaps in 120 VMs of this change, and with a global table of 2,000 slots two.
  A block with one heap has one outcome on each side of an edge of a band: `string.rep('x', 400000)` alone, in that probe VM, fails in each of 100 VMs of this change at each limit from 522,255 to 522,264, runs in each at each limit from 522,265 to 522,275 and from 522,305 to 522,312, and in each of 40 at three limits between, and fails in each of 100 from 522,313 to 522,325.
  Where that band of 48 limits lies goes by what the VM holds: by the twenty-eighth review's runs the block runs from 517,570 to 517,617 in a VM with no tools and no models, and from 520,528 to 520,575 in one with tools and models and no function of a probe.
  No bound of the window over all blocks is known: it was measured for these blocks, and at another block `50fd7841` has the second heap in more VMs than this change, as the counts above for a table of 1,200 slots tell.
  So a block that keeps its data under names, as globals, in `var`, or as the fields of a table, and whose limit lies near an edge of such a band can run in one run and fail in the next, with `not enough memory` or with the words of a function that asks for the stack of its results, on `50fd7841` and on `af336702` too, and which tree has the wider window goes by the block, by the call, and by what else the VM holds.
  A setting that runs each cycle of the collector in one step was built for it and is not in this change, as the entry of the twentieth review tells.
  With a local table of 1,100 slots made first, on `50fd7841` and under 4 MiB, the join of 30,000 strings in a global was made in 34 VMs and failed in 38 beside a held string of 1,528,000 bytes, and was made in 41 and failed in 33 beside one of 1,584,000, of the VMs that started with 102,843 bytes, by the seventeenth review's runs.
  A VM of `50fd7841` also starts with one of two heaps, as "What the build found" tells, and near the limit the two give two outcomes for one block: beside a held string of 12,000 bytes the join of 99,999 integers and a value with `__tostring` failed in 53 of 60 VMs and joined in 7, where it joined in 60 of 60 on this change, by the fourteenth review's runs.
  The failure is `not enough memory`, which a `pcall` catches.
  With no other live data the 224 joins of the runs under "What the build found" fit or fail as on `50fd7841`.
  Past those, a join that `50fd7841` makes can fail here, and one that fails there can be made here: of 12,592 joins near the limit under 4 MiB beside other live data, 834 failed on this change alone and 855 on `50fd7841` alone, under 64 MiB a band of failures starts 28,000 bytes of held string earlier with the string made before the list and 4,000 or 8,000 bytes later with the list made first, and with no other data 51,000 distinct strings under 4 MiB fail here and join there, by a review's runs.
  The cause is not the loop of the replacement, which fits or fails as the loop of `50fd7841` does in one VM, in all but 21 of 18,060 joins: a VM of this change holds more when a block starts, by the bytes that "What the build found" gives, and the collector then stands elsewhere at the stock call.
  The edge of a band of failures lies up to 36,000 bytes of other live data apart on the two trees, in the runs that were made, so a block whose join is that near to an edge on `50fd7841` can fail with `not enough memory` on this change, and the other way round.
  The bands are those of a join that meets garbage: the buffer of the stock function grows with no collection and raises at the first allocation that fails, so the strings that it makes of its numbers, which are garbage at once, and the garbage that the block left both count against it.
  Under 4 MiB, a join of 30,000 strings that the block made by `'s' .. i` and holds in a local, each of which leaves the string of its number dead, fails beside a held string in a local of 1,552,000 to 1,600,000 bytes and from 1,884,000 on this change, and of 1,532,000 to 1,580,000 and from 1,892,000 on `50fd7841`, by the sixteenth review's runs by 4,000 bytes; with two full collections between the making of the list and the join, each tree fails from the second size alone.
  A sort and a conversion that makes one copy ask Lua's allocator, which runs a full collection and tries again when an allocation fails, so each fits below one size of other live data and fails above it, and so does a join of strings in a heap that holds no garbage.
  Garbage that is no short string does not move that size: a dropped string of 300,000 bytes and 30,000 dropped tables left it where it was, by a review's runs.
  Short strings made first move it, on `50fd7841` too: the collection that a failed allocation runs does not shrink Lua's table of strings, which doubles as short strings are made, so the size is lower by 8 bytes for each bucket of that table, and not in step with the count of the strings.
  Under 4 MiB, 100 to 20,000 short strings made first lowered the size from which the conversion of a view of 100,000 integers fails by about 4,000, 12,000, 28,000, or 61,500 bytes, the 8 bytes of each bucket past the first 512 of a table of 1,024, 2,048, 4,096, or 8,192 buckets, by that review's runs and reckoning: 1,800 strings lowered it by about 28,000 bytes, 2,000 by 61,500, and 2,200 by about 28,000 again.
  With no short string made first, that size is about 7,000 bytes lower on this change, by the live data that a VM holds more: under 4 MiB the conversion of a view of 100,000 integers fits beside a held string of 1,137,239 bytes on this change and of 1,144,328 on `50fd7841`, 7,089 apart, and a sort of 100,000 integers beside 1,106,643 and beside 1,113,607, 6,964 apart, or beside 1,113,671 in one run of `50fd7841`, by the sixteenth review's bisections, run again on the last tree.
  So a sort or a conversion that has less than about 7,100 bytes to spare under its limit on `50fd7841` fails with `not enough memory` on this change.
  After short strings the two trees can differ by one doubling of the table of strings more, since the live data of this change brings the doubling on earlier: after 2,000 short strings that conversion fits beside 1,075,863 bytes of held string on this change and beside 1,115,704 on `50fd7841`, 39,841 bytes apart, and the sort beside 1,045,267 and beside 1,085,047, 39,780 apart, by the same bisections, or beside 1,115,703 and 1,085,044 in one run of `50fd7841`.
- **A join costs one call of a Rust capture more than on `50fd7841`.** The capture says what Lua refuses the length of the list for, so that the failure has stock Lua's text.
  That is about 0.14 µs for each join in a release build: 1.20 times the time of `50fd7841` for a join of six strings, and 0.14 s more for 1,000,000 such joins, by the table of the joins under "What the build found".
  A join of 1,000 items takes 0.95 times the time of `50fd7841`.
- **A failure under the guard of the globals has no position in a caught text.** The `__index` and the `__newindex` of the guard are Lua functions, on `22a0992f` too, and the guard reads a handler of the author's that is no function in its own frame.
  So a handler that Lua cannot index fails with `?:?: ` in front, which the position rule takes off: after `setmetatable(_G, { __index = 5 })`, a `pcall` around a read of an unset global gives `attempt to index a number value`, where stock Lua has the line of the read in front.
  A handler that is a table with an `__index` function of its own runs that function over the guard's frame, so `error('boom', 2)` in it gives `boom`, where stock Lua names the line of the read, and a block that fails with it is placed on the line of that function.
  A handler that is a Lua function is tail-called, and its levels are stock Lua's.
  A handler that is a C function is tail-called too, and a C function that is tail-called runs over the frame of its caller, the guard, which has no line: after `setmetatable(_G, { __index = string.rep })`, a read of an unset global gives `bad argument #1 to 'string.rep' (string expected, got table)` with no position, where stock Lua has the line of the read and the name `'index'`.
  A function of a library, stock or a replacement, that a handler table hands the read or the write to fails with no position as well, and with the name of the event, as in stock Lua: the guard's frame is the Lua code that called it.
  A test holds each of those texts beside stock Lua's.
  A fix follows the chain of `__index` and `__newindex` in the guard as Lua does, and calls the function at its end as a tail call; it is a change of its own.
- **`pairs` and `next` word their own argument errors.** Both are Rust functions of the Engine, as on `22a0992f`: `pairs(5)` raises `bad argument #1 to 'pairs' (table expected, got integer)`, where stock Lua's `pairs` takes any value, and `next(5)` raises `bad argument #1: error converting Lua integer to table`, in `mlua`'s words.
  `untrusted` is a Rust function too, and `pcall(untrusted)` returns `bad argument #1: error converting Lua nil to String (expected string or number)`, as on `master`, by a review's run.
  This change touches none of those texts.
  A change tried after the merge of pull request #78 gave `next` the words of `pairs` for a value that is no table, and one nil at the end of a table, as stock Lua has it, and a review's runs had it dropped.
  A call of `next` took 8% to 21% longer in release runs, most of it since `mlua` pushes a result of one or two values from a `MultiValue` on the heap, where it pushes a pair in place; 2% to 7% stayed with the pair returned, of a cause that the review did not find.
  The argument error, caught and raised again, had `mlua`'s `runtime error: ` in its prose, as that of `pairs` has.
  The guide states the two nils at the end of a table.
- **A `__tostring` in the metatable of strings words every failure that is a string.** `mlua` makes the text of a failure with `luaL_tolstring`, which runs that `__tostring` for a string, and a block can write that metatable.
  After `getmetatable('').__tostring = function() return 'X' end`, `error('plain')` fails with the prose `X`, and with `error in error handling` when the function raises, the same in every run and on `master`, by a review's run, where the metatable of strings has no metatable with weak values; with one, the text follows the collector, as the entry on a weak table read by key tells.
  This change leaves it.
- **Level 3 under the Engine's `pcall` and `xpcall` has no position.** Both are Lua functions around the stock ones, with debug info, on `bdcadfbb` too, so `error('boom', 3)` in the called function names a line of `__impl_coro.lua`, which the position rule takes off.
  `pcall(function() error('boom', 3) end)` gives `boom`, and the same under `xpcall`, where stock Lua names the line of the `pcall`.
  The stock `pcall` is a frame of its own under the Engine's, so no debug info there would give level 3 no position and level 4 the author's line, one level off.
- **A record of the loop can nest deeper than 127, or hold more values or more text than one conversion spends.** `models.loop` appends the tool calls of a model as the model gave them, and `parse_record` does not see them.
  A call whose arguments nest more than 124 deep makes a record more than 127 deep, a view of which is refused wherever a value converts, `append` and `replace` among them.
  So is a view of a record whose arguments hold more values than one eighth of the memory limit in bytes, or more bytes of text than the limit, which no test runs.
  The arguments come from the caller's answer to a chat, and a check of them is a change to the loop, not to the conversion.
- **`#t` of a table with a gap, and what stock Lua measures by it.** `#t`, `table.insert`, `table.remove`, `table.concat`, `table.unpack`, and `table.sort` give such a table a length that differs between two runs, as on `bdcadfbb`.
  `#t` is an operator, and `mlua` seeds the hash of a new state itself and takes no seed from its caller, so the Engine cannot fix the length.
  `table.concat` and `table.sort` stay with `#list` for the reason under "Decisions".
  The lists that the Engine itself measures by `#t`, in a batch answer and in the calls of a model reply, are made without a gap by the Engine's own code; that was read from their comments and not tried.
  A list in `var` has no gap: a write is refused that would leave one, by the code of the guard, which was read.
- **A list's other keys in the conversion.** A table with an item 1 converts to a list, and what its other keys hold is left out with no error, as on `bdcadfbb`: a name, a boolean, a number with a fraction, the key 0, and a negative index.
  What a table, a function, a userdata, a name that is not UTF-8, an infinity, or a whole number of 2^63 or more holds as a key of a list is left out too, by a review's run on the last tree: the conversion reads no key of a list but its items.
  `{ [1] = 'a', [2] = 'b', [2.5] = 'x' }` converts to `["a","b"]`, and `{ [-1] = 'a', [1] = 'b' }` to `["b"]`, on `22a0992f` too.
  The result is the same in every run, so it is no fault of determinism, and `json.encode` refuses the same table.
  A refusal here would change what a prompt can pass today, and is a change of its own.
- **The time of the scans of `__mode` in one call.** One walk scans at most the memory limit and one scan more, so less than 128 MiB at the default: 75 ms in a release build and 0.44 s in a debug build on this machine, and a cancel ends the walk before its next scan.
  The conversion of a table to data walks a value in which it comes to a view whose data it reads a second time, for its copies, and a value that it refuses once more, and a walk scans more than the limit only when it ends the conversion as too large.
  So it scans less than 256 MiB, which is twice those times by reckoning: a review counted 3.75 times the limit for a value past the budget, 3.00 for a value with a view that the Lua binding refuses, and 2.00 for a value with a view that converts.
  Outside that count, `json.encode` scans the `__mode` of its options once, `models.use` that of its options, `require` that of the `tasks` table at each load of a library, and the prelude install that of the environment, each after a read of the cancel flag.
  `pairs` scans the `__mode` above the metatable of its table before it asks for a `__pairs`, and a `pairs` that refuses there scans the table's own `__mode` for its words, each outside that count and after a read of the cancel flag too.
  `tools.adhoc` reads its attributes and its parameters through a view, with a budget for each of the two reads, so each scans as much as one walk does at most.
  A `tasks` function scans the `__mode` of a table before each read of it, each scan a Rust call of its own that reads as many bytes as one walk does, the bytes above, since the `__mode` that passes the limit is read to its end before it is counted: one scan for a member of a set that is a task id, and two for a member that is a handle.
  The check of a read by key scans the tables on the way of that read too, within the budget of the same Rust call.
  That check also takes time for each table on the way: about 0.11 µs in a release build and about 0.92 µs in a debug build on this machine for a table whose metatable has no `__mode` and no metatable of its own, where the read that Lua makes takes about 6 ns and about 16 ns.
  `tools.offer` makes the check for each entry that its array lacks, and one `prose` for each global of a placeholder that the globals lack, in one Rust call, which a cancel ends at the next table with a metatable on the way of a read, and the budget of that call holds the tables of all its checks to 8,388,608 at the default limit.
  So one call of `tools.offer` over such tables took at most 1.02 s in a release build and 8.2 s in a debug build, for an array past the budget, which it refused, and for 100,000 entries behind 83 tables, the most that fit; one `prose` over them took at most 0.97 s in a release build.
  The calls were timed again where the check became the one walk that goes on past the guard, on that tree and on the tree before it, in a release build at load averages of 6 to 12: 1.01 s to 1.13 s for an offer of 100,000 entries behind 83 tables, 0.95 s to 1.04 s for one behind 2,000 tables, which is refused, 0.98 s to 1.25 s for a `prose` of 4,194 reads through 2,000 tables, the most that fit, and 1.08 s to 1.28 s for one of 101,067 reads through 83.
  The two trees gave the same times within the spread of the runs.
  The tables of those calls have a metatable with no `__mode` and no metatable of its own.
  The check reads the `__mode` of the metatable of each table on the way and of the metatable above it, and a review found that a `__mode` on both takes twice the time, inside the same budget of tables.
  On the tree before the sixth review, in a release build at load averages of 12 to 16, the offer of 100,000 entries behind 83 tables took 1.06 s to 1.19 s with such metatables, 1.42 s to 1.48 s with a metatable above each, and 2.25 s to 2.45 s with a `__mode` of one byte, which makes no table weak, on each metatable and on the one above it.
  The check makes every step that it has for a table in that shape, and what is left to slow it is the memory: the three tables of each step of a way, read from places of the heap that are far from one another.
  So the shape was run again with 3,100 ways of 83 tables, spread over 61 MiB of the heap by a fixed step, and a function at the end of each way that puts the array on the next way: the offer took 3.29 s to 3.99 s in a release build at load averages of 14 to 22, 2.84 s to 2.95 s with 2,000 ways over 42 MiB, and 2.04 s to 2.40 s with one way.
  A table costs at most about 0.48 µs there, so the checks of one call of `tools.offer` or of one `prose` take at most about 4.1 s at the default limit over such tables, by reckoning: 8,388,608 tables at that cost, and less than 128 MiB of `__mode` to scan, which is the 75 ms above.
  The shape was not run for a `prose` or in a debug build.
  That reckoning is for tables in which Lua finds a key, or finds that the table has none, at once, and the sixth review found the tables that it does not hold for.
  The check looks for the field in each table of the way, as Lua's read does, and a look for a key that a table lacks walks one chain of the table's hash part, on which a block can put half of the table.
  So the checks of one call take about as long as the reads that Lua makes of the same entries, which walk the same chains, and the call takes about twice what it takes on `master`.
  The review ran an array of 100,000 entries that reads through 16 tables of 131,072 nodes each, half of each on one chain, 51.6 MB of heap, in a release build at load averages of 35 to 41: the checks took 32.7 s, Lua's reads of the same entries 29.9 s, and the call of `tools.offer` 55.8 s in one Rust call; with 2 such tables the checks took 6.96 s and the call 8.3 s.
  Each look of a check is for another key, so nothing that one check finds serves the next, and no check was found that reads what the read reads for less.
  The looks for a `__mode` ask the metatable of each table on the way, and the table above that metatable, for one key, at each entry.
  On the tree before the sixth review, in a release build, an offer of 100,000 entries that reads through one table under a metatable of one chain, 25 MB, took 28.5 s to 81.9 s in five of six VMs, and one under a plain metatable with such a table above it 65.9 s and 87.7 s in two of six, against 0.042 s to 0.044 s through a table under a plain metatable and 0.007 s to 0.008 s for each of the three on `master`.
  The sixth review's fix made each of those looks once in a call, by a set of the tables with no `__mode`, and the set is out, as "Decisions" tells: the last tree makes the looks of that tree, and the offers were not timed again on it.
  Where a function gives the entries, the read of each entry runs code of the author, which can give any table a `__mode`, so a sound check looks again at each entry whatever it keeps.
  The seventh review ran such offers of 100,000 entries in a release build: 61.7 s in one of four VMs with the function in a metatable of one chain, 25 MB, and 0.07 s to 0.08 s in the other three; 37.8 s, 54.1 s, and 4.5 s in three of four with such a table above a plain metatable; and 74.3 s in one VM with the stock `type` for the function, at the end of a way of one table under such a metatable.
  `master` took 0.046 s to 0.066 s for each of the first two shapes, but for one run of 0.151 s, and Lua's reads of the same entries 0.003 s to 0.011 s; the third was not run there.
  Each is one Rust call, and its time has no bound but the cancel, by the owner's rule on a block that makes its own run slow, which "Decisions" quotes.
  What it can take is by reckoning.
  A walk and the checks of one call read at most 8,388,608 tables at the default limit, by their budget, and look for a `__mode` twice at each, into its metatable and into the table above that.
  The heap holds 2.8 million nodes of 24 bytes at that limit, so one look walks at most that many nodes.
  A node of a chain that lies in the order of memory, as keys that collide land, takes 1 ns to 2 ns by the runs above, so one look takes at most about 5.6 ms and the looks of one budget at most about 26 hours, which no run came near: the slowest that was run is the 87.7 s above.
  A block can put a chain out of that order: a key whose own place is the node of a chain key takes that node, and Lua moves the chain key to a free one.
  The eighth review built such a table of 24 MiB with a fifth of its nodes moved, which took the block 658 s under the hook, and measured 45 ns for a node of it, and 15 ns and 18 ns for a node of two others; at 45 ns for every node of the heap one look would take about 0.13 s.
  A `prose` and a conversion that is refused spend more than one budget, as the entries above tell.
  `master` makes one look of the same kind, for a `__metatable`, at each table of a walk, with no cancel inside, as "Left alone" tells.
  A cancel ends each of those calls at its next read of a metatable, so a canceled run waits for one look into a metatable and, in a read by key, for one look for the entry: at most about 11 ms by the first reckoning and about 0.25 s by the second.
  The pass of the Lua binding inside a conversion to data is outside that: it reads no flag, so a cancel that comes during it waits for its end, as on `master`.
  The tenth review ran `tools.call` with 2,000,000 references to one table with a metatable in a release build at load averages of 11 to 15: the walk took 0.48 s and the pass about 0.33 s, a cancel set in the walk ended the parse 6.75 µs later, and a cancel set in the pass was seen 182 ms to 192 ms later, at the end of a parse that converted the request.
  By that review's reckoning the pass takes about 1.2 s for the 7.4 million references that fit the default heap, and the entry below on the empty slots of a table gives what a pass over emptied slots can take.
  On the last tree, in a release build at load averages of 10 to 34, with 65,536 keys on one chain of a metatable: `json.encode` of 50,000 tables under it took 3.1 s and 6.3 s in two of five VMs, and a cancel that was set 0.4 s into the call ended it 0.13 ms and 1.97 ms later; `tools.offer` of 100,000 entries in a table under it took 3.7 s to 6.6 s in three of five, and ended 0.14 ms after the cancel in each; and a loop of `pcall(json.encode, list)` ended 0.14 ms to 0.19 ms after the cancel in five VMs.
  Each ended the block as canceled.
  Lua's own read of an entry, after the check, has no read of the flag in it, as on `master`.
  Neither have three raw reads of a metatable that the Engine makes with no read of the flag of their own, each one look of the kind above.
  `pairs` reads a `__pairs`, as on `master`.
  `tools.offer` reads a `__len` after it has asked the same metatable whether the array is a view, which reads the flag.
  The four replacements look for a metamethod where the stock functions do, at most 19 times in one Rust call, two for a `__lt`, 16 for a `__call` chain, and one for a `__name`, and the hook runs between the instructions of their Lua code.
  A loop over `pairs` or `next` of many tables looks at each call, and the hook runs between two calls.
  On the last tree before the read of the cancel flag was in, in a release build at load averages of 8 to 13, 5,000 calls over tables whose metatables share one table of one chain above them, 25 MB, took 3.58 s to 8.79 s for `pairs` and 1.79 s to 4.06 s for `next` in the six of twelve VMs whose look fell on the chain, at 0.36 ms to 0.88 ms for one look, against 0.005 s and 0.002 s on `master`.
  `pairs` looks twice for one call, once before it asks for a `__pairs` and once in its walk, and a `pairs` that refuses before the `__pairs` looks twice too, the second time for its words.
  One look for the two was not built: where the metatable loses a field between them, the words of the refusal would follow the collector.
  A wait checks each member of its set in a Rust call of its own, and each check looks into the metatable of the set and into a metatable that the handles share.
  In the same runs, `tasks.join` of 20,000 members of a set under a metatable of one chain, 25 MB, took 7.10 s to 13.49 s in five of twelve VMs, and of 20,000 handles under such a metatable 2.20 s to 12.33 s in seven of twelve, at 0.10 ms to 0.68 ms for one look, against 0.005 s to 0.012 s under a plain metatable, but for one VM that took 0.073 s and 0.045 s, and 0.002 s to 0.005 s on `master`.
  The hook runs between two members, and each check reads the cancel flag at its first look.
  One `messages:replace` converts each record that it is given, and one `prose` checks and converts the global of each placeholder, so each looks at each record and at each placeholder.
  The seventh review ran both in a debug build on the tree before its fixes, which looked as the last tree does: with 32,766 keys on one chain of the metatable that 50,000 views share, one `replace` of the views took 1.33 s to 3.48 s in six VMs against 0.65 s to 0.93 s on `master`, and one `prose` of 50,000 placeholders that name such a view 1.68 s to 4.28 s against 0.72 s to 1.23 s.
  In a release build there, one `prose` that reads a global 100,000 times through a table under a metatable of one chain, 25 MB, took 81.9 s, where Lua's own reads of that global took 19 ms.
  The eighth review ran a `prose` of 100,000 placeholders whose globals a function gives, in a release build: 84.2 s and 19.2 s in two of four VMs with the function in a metatable of the globals under a table of one chain, 25 MB, and 59.2 s, 99.9 s, and 13.1 s in three VMs with a function that gives a view under such a metatable, where Lua's own reads of the globals took 0.014 s to 0.023 s.
  Neither a `replace` nor a `prose` was timed again on the last tree.
  A `prose` has no limit of placeholders but the bytes of its text.
  On the tree before the sixth review, in a release build, `json.encode` of 50,000 views under one metatable of one chain took 25.6 s to 39.5 s in three of six VMs, against 0.03 s in each on `master`, and of 50,000 tables under a plain metatable with such a table above it 20.7 s and 27.0 s in two of six against 0.03 s.
  `json.encode` of 50,000 tables that are no views under one metatable of one chain is another case, which `master` has: the look that tells a view walks the chain for each table, as "Left alone" tells.
  The scan that tells whether the author's metatable of the globals is a weak table counts against the budget of the `prose` too, so the checks of one `prose` scan at most the memory limit and one scan more for all its placeholders.
  One read of a `prose` also converts each global that holds a table, once for each placeholder that names it, as on `master`, and each conversion has a budget of its own.
  So each such placeholder adds at most four times the limit of `__mode` to scan: about 0.15 s in a release build and about 0.9 s in a debug build at the default limit, reckoned from the times above.
  A table under two metatables with a `__mode` of 20 MiB each, named by 1, 4, and 10 placeholders of one `prose`, took 0.14 s, 0.56 s, and 1.41 s in a debug build and 20 ms, 80 ms, and 0.21 s in a release build, with no refusal, for 40 MiB of `__mode` at each placeholder.
  With no count, 100,000 entries behind 2,000 tables took 21.3 s in a release build, and before the check the same call took 1.2 s.
  The time follows the memory limit that the Host sets: about 15 ms for each MiB in a release build over the plain tables, and about 63 ms over the slowest that were found.
  It ends at 100,000 entries behind 4,000 tables each, the most that one array and one way have, which a limit of about 3 GiB allows: about 43 s and about 190 s, reckoned and not run.
  A run that is canceled inside such a call ends at the next table with a metatable on the way of a read.
  A `tasks` function makes the check in a Rust call of its own for each read, so the hook runs between two checks, and each check is of at most about 4,000 tables: 1,999 that end at the globals with no entry, and 2,001 values past the guard.
  2,000 checks of that shape took 0.94 s in a release build and 8.2 s in a debug build over plain tables, and 1.89 s and 16.1 s with a `__mode` of one byte on each metatable and on the one above it, by the least of three runs at load averages of 9 to 10.
  In the same run, 2,000 checks of a handle behind 2,000 tables took 0.47 s in a release build, of one behind 2,000 views 0.49 s, and of one behind 400,000 views 0.48 s, where one check of the last took 93 ms before the fourth review.
  The sixth review's fix keeps the values of a way, and a check takes more for it.
  On the last tree before the read of the cancel flag was in, in a release build at load averages of 8 to 13, by the least and the most of two runs of three: 2,000 checks of a handle behind 2,000 tables took 0.61 s to 0.85 s, behind 2,000 views 0.63 s to 0.64 s, behind 2,000 views with the `__mode` 1.10 s to 1.13 s, and of the shape of about 4,000 tables 1.24 s to 1.63 s over plain tables and 2.22 s to 4.41 s with the `__mode`; a handle behind 400,000 views took 0.63 s to 0.66 s, and a loop of 2,000 views 0.62 s to 1.14 s, where each call fails with Lua's error for the length of the way.
  With the read of the flag, the first of those took 0.643 s to 0.645 s against 0.617 s to 0.618 s without it, as "Decisions" tells.
  A cancel ends a check at its next read of a metatable, and the hook ends the loop over the members.
  A member that is a handle is 50 instructions of the chunk, and one that is an id 36, by a hook that counts each instruction in a VM of the Engine, where `master` has 23 and 22.
  With the set read by `ipairs`, as in `4fdbe940`, the two were 43 and 31 instructions, by a count hook of Lua 5.5.1 over that chunk.
  The scan of one `__mode` has no read of the flag inside, so a cancel waits for one scan at most, the 75 ms above.
  A review measured a `__mode` of 16 MiB with no `k` or `v` in a debug build, with the scan as it was before the third review: 46 ms for one scan, 9.22 s for a `tasks.join` of 200 members and 18.59 s for one of 400, and 9.20 s for 200 calls of `pairs` in a loop of a block, which scans as much.
  The count of members is that of the author's set, so the scans of one call have no limit of their own, as those of a loop in a block have none.
- **The time of a conversion that names a fault.** The second walk visits every value, makes a reason for each fault it finds, and asks the Lua binding once about each key and each string that `from_value` refuses.
  It makes no table to ask about a key, since the eleventh review, and to ask about a string that is not UTF-8 it makes a string of one byte, of which Lua keeps one copy.
  On the last tree, in a release build at a load average of 10, by the least of three VMs: 4,000,000 references to one table took 2.65 s with a key table in it and 2.76 s with a float key in it, against 2.34 s for a table that converts, and 8,000,000 references to a string that is not UTF-8 took 5.09 s, with no cancel inside.
  With a table made for each refused key, the float key took 3.7 s in an earlier run with memory free, and far longer near the memory limit, as "The problem" tells.
  One conversion visits at most 8,388,608 values at the default limit.
- **The conversion of a value in which the walk comes to a view whose data it reads walks it twice.** The first walk makes no copy, as "Decisions" tells, so the conversion of such a value takes about 1.35 times the time it took, for the three shapes that were measured: 14 ms more for one view of a list of 200,000 strings, in a release build.
  A value whose time is in the walk and not in the copies or the conversion takes up to twice the time: a review measured 1.54 times for 2,000 visits of a table with 100,000 emptied slots beside a view, at a load average of 40.
  A value that holds no view is walked once, as before, and so is one whose views the walk does not read through: a view whose data only a function can read, and a chain of views that leads back to one of its own.
- **A conversion that makes two or more copies near the memory limit converts or fails by Lua's own order.** A copy grows while it is made, and Lua makes the new part of a table before it frees the old one, so the most memory that the copies take at once depends on which copy is made first, and the size that one copy ends with, and the most that it takes while it grows, follow the order in which Lua's walk gives the entries of its data.
  A table that holds a view of 40,000 string keys and a view of 10,000, with 2,400 KiB to 2,600 KiB free of the 2,700 KiB that every order fits in, converts in the VMs that meet the larger view first and fails with `not enough memory` in the others, on `50fd7841` too, by a review's runs of 32 VMs for each size.
  With a function or a key that is no string beside the two views, the same VMs give the refusal of the Lua binding where the others give `not enough memory`.
  One view whose data holds a view is such a value too, by that review's run, and so is a table of `var` that holds a table, by its reading of `var.rs`.
  A table that the walk refuses is refused in every order, which is the fix of the twelfth review, and one view of names alone, or of a list alone whose table lost no key, that is too large to copy fails every order alike; one view of 5 names and 3 items converts from 344 bytes free in some VMs and from 384 in the others, by a review's run.
  The heap is the same in every VM of such a run, so this is a result that differs between two runs by Lua's order alone, inside that band of free memory.
  The band is 384 KiB wide for these sizes, the hash part of the smaller copy: by a review's bisection in 12 VMs the value converts from 2,312 KiB free in the VMs that meet the larger view first and from 2,696 KiB in the others.
  No bound of the band is stated: it grows with the count of the copies, and not with the size of the largest.
  By a review's bisections in 16 VMs, a view of a list of 65,535 items that Lua walks from the end beside a view of 10,000 names has a band of 393,344 bytes, where its largest copy is 589,876 bytes, and a list of 20,000 views of 5 names and 3 items each has a band of 800,000 bytes, 40 bytes for each copy, with the copies made in one order in every VM.
  A fix gives each copy its size when it is made, from a count of the items and of the other entries of its data, so that no copy grows and the copies take the same memory at once in every order.
  A review built it as a probe: the value above then converts from 1,928 KiB free in each of 12 VMs, and seven of eight shapes of value need 192 KiB to 768 KiB less than the least that any VM needs today.
  The eighth is a view that the conversion does not read, under a name of a list, whose whole-number keys start at 2: a count puts those keys in the hash part, where Lua grows a list part for them, so its copy needs 1,544 KiB against 872 KiB, and a conversion that fits today would fail.
  The fix is not in this change: `50fd7841` makes the copies in the same way, and a fix that fails no conversion of today also leaves a view that the conversion does not read with no copy, which changes what the second walk makes and is a change of its own.
- **`tools.offer` refuses an array that is read through an `__index` for a long `__mode` that makes it no weak table.** The array is tested again after each read of an entry that the table itself lacks, and each test scans the `__mode` of its metatable, as "Decisions" tells.
  The call scans that `__mode` twice before the first entry too, so it refuses the array once the bytes of that `__mode`, times two more than the entries that the table itself lacks, pass the memory limit: a `__mode` of 672 bytes for 100,000 such entries at the default limit, one of 932,068 bytes for 70, and one of 1 MiB for 63, by a review's runs.
  An array that holds every second entry of 100,000 itself is taken with a `__mode` of 1,342 bytes and refused with one of 1,343.
  The refusal gives the bytes of `__mode` that the call came to and the most that one call scans, in the same words in every run, and at the default limit a `__mode` of one or two letters is never refused that way.
- **A walk passes the empty slots of a table at each visit.** A table that held items and holds none keeps its slots, and Lua's own walk passes each slot to find no entry.
  Every walk of a conversion makes that pass at each visit of the table, and a visit costs the budget one value, whatever the slots.
  The read through views first asks whether a table with `__metatable` has an entry, which is one pass more.
  `json.encode` makes one pass, and two with a `__metatable` on the table.
  A conversion to data makes two, by its walk and by the conversion, and three with a `__metatable`, as on `22a0992f`.
  A conversion that is refused makes one more, by the walk that names the fault, and that walk asks about a `__metatable` too: three passes, and five with a `__metatable`, where `22a0992f` makes two and three.
  The conversion of a value that it walks twice makes the passes of its second walk too, one more and two more with a `__metatable`: three and five for a value that converts, and four and seven for one that is refused.
  On `22a0992f`, 4,000 visits of a table that had held 400,000 items, which left 524,288 slots, took `json.encode` 0.58 s in a release build and 2.10 s in a debug build, and 1.14 s and 4.21 s with a `__metatable` on the table.
  That is about 0.28 ns for a slot in a release build and about 1.0 ns in a debug build.
  A review measured both trees in a debug build, over 400 visits of a table with 100,000 emptied slots.
  A conversion took 107 ms on each tree, and 158 ms on each with a `__metatable`; a refused one took 158 ms against 105 ms on `22a0992f`, and 265 ms against 158 ms with a `__metatable`.
  The most was reckoned and not run.
  A slot of the list part of a table is 9 bytes, and a slot of the other part is larger, by `ltable.c` and `lobject.h`, so a table inside the default limit of 64 MiB has fewer than 7,456,541 slots, and one walk visits at most 8,388,608 values, so one pass reads fewer than 6.3e13 slots: 4.9 hours in a release build and 17 hours in a debug build.
  One refused conversion of a value whose tables have a `__metatable` is five such passes, about 24.5 hours in a release build, in one Rust call, and seven, about 34 hours, where the value is walked twice too, where `22a0992f` makes three, about 14.7 hours.
  A cancel ends the passes of the walks, four of two walks or six of three, at their next visit of the table, since a table with a `__metatable` has a metatable, and waits for the end of the one that the Lua binding makes: 4.9 hours by the same reckoning, as on `22a0992f`.
  `local t = emptied for i = 1, 22 do t = { t, t } end`, with an `emptied` of 4,194,304 slots, is 4,194,304 visits inside that budget and 1.8e13 slots for a pass, which is 1.4 hours and 4.9 hours.
  The pass more for a refused value is the walk that names the fault, which "Decisions" has.
  A budget counts values and cannot count slots, which `mlua` does not give, and a read of the cancel flag at each value of a walk is a change of its own, which `decisions/engine.md` has as planned work: a table that has a `__metatable` has a metatable, so the walk reads the flag at each visit of it, and one with no metatable is walked with no read of the flag, and the pass of the Lua binding reads none for either.
- **A cancel waits for a C function of Lua's library.** The hook that reads the cancel flag runs between two instructions of Lua code and not inside a C function, as on `50fd7841`.
  A block's own call of `table.move` is such a function: over a table of 196,608 bytes whose hash part is one chain it held a cancel 7.46 s on `50fd7841`, by a review's run.
  The stock call of a join is such a function too, over a list of the replacement's own, which holds strings and numbers alone and has no such chain, and `50fd7841` makes the same call over the same list.
  An author sets its time by the count of the items and by the kind of number, since the stock function makes a string of each number: for 1,000,000 equal items, each from an `__index`, that call took 0.016 s for a string, 0.06 s for an integer, and 0.17 s to 2.6 s for a float, by a review's runs in a release build.
  At the default limit a list with no metatable joins up to 2,097,152 items, and 4,194,304 where each item comes from an `__index`.
  A cancel set at the read of the last item ended the block 95 ms to 97 ms later for 2,097,152 equal integers, 2.7 s to 3.7 s later for as many floats `1e-308`, and 5.3 s to 7.1 s later for 4,194,304 such floats from an `__index`, where `50fd7841` took 96 ms to 102 ms, 3.0 s to 3.8 s, and 7.7 s to 9.5 s, by that review's runs at load averages of 19 to 32.
  For as many integers `i` the block ended 0.23 s to 0.88 s after such a cancel, and 0.23 s to 0.54 s on `50fd7841`, by the sixteenth review's runs at load averages of 14 to 26.
  A join of 1,000,000 floats `-i / 7e-300` took 2.35 s to 2.36 s on the last tree and 2.33 s to 2.35 s on `50fd7841`, and the block ended 2.20 s to 2.21 s and 2.18 s to 2.20 s after a cancel set 150 ms into it, in three runs of each in a release build at a load average of 10.
  `table.sort` makes no such call: it copied a list with no metatable by `table.move` until the fourteenth review, and copies in Lua loops now, as "Decisions" tells.
- **Other texts that a message quotes whole.** The 64-byte rule covers a path and the refusals of `tools.adhoc`.
  Seven other messages were run with a key of 1,000 bytes, and each quotes it once and whole: an unknown key of `tools.offer`, of the options of `json.encode`, and of the options of `tasks.spawn`, a write to `args` and to `sys`, a read of an unknown field of `sys`, and a key of a `tasks.fanout` collection.
  Such a text is the key and the words around it, so it is at most the VM's memory limit, 64 MiB at the default, and a block can raise a text of that size with `error`.
  The other messages of the Engine that quote a string of the author were not read for their size.
  One function for the text of a key serves these messages and the lookup of a tool by its name, so a cut there would change the lookup.
- **A fault in `mlua`'s words names no place.** The conversion gives a fault that `mlua` names `mlua`'s own text, which has no path: `tasks.spawn('S', { item = { f = function() end } })` raises `item must be a JSON-representable value: deserialize error: unsupported value type` and the type, as on `22a0992f`.
  The short form of `tools.adhoc` does the same for a parameter's name or description that is not UTF-8: `error converting Lua string to &str (invalid utf-8 sequence of 1 bytes from index 0)`, on the line of the call, as on `22a0992f`.
  A commit after the merge of pull request #78 words both as the other refusals of `tools.adhoc`, with the other texts of [#55](https://github.com/cppalliance/runvil-harness/issues/55).
  The same commit words the key of a `tasks.fanout` collection, the id in a `tasks.join` set, and the field of an assignment to a tool object or a Pack object, and the guide's sentence on the fanout key changes with it.
  A string that is not UTF-8 inside a value that becomes data keeps the text of the conversion, `invalid type: byte array, expected any valid JSON value`, as the function of this entry keeps its own.
  The second walk has the steps to that fault, and a text with the path in front would differ from the one `mlua` gives for the same value, which the rule on a table that becomes data keeps and a test compares.
  It is a change of the wording of every such refusal, and of the chapters that quote them, and is a change of its own.
- **NaN and the infinities in the conversion.** `{ 0/0, 1/0 }` converts to `[null,null]` with no error, as on `22a0992f`, where `json.encode` and a write to `var` refuse such a number.
  The result is the same in every run, the pages now state it, and a refusal would change what a prompt can pass today.
- **A key that is no string or integer is shown as its type.** `tools.adhoc` with the key `true` among its attributes raises `unknown key "boolean"`, and with the key `2.5` it raises `unknown key "number"`, as on `22a0992f`.
  With booleans first in the shared order, `"boolean"` is the key the refusal names when one is there.
  The guide states the rendering.
- **A key of the options of a `tasks` function that a walk has no place for is refused in the name of `pairs`.** The check of the keys of `opts` walks the table with the Engine's `pairs`, which refuses a table that holds a table, a function, or a userdata as a key before it gives the first key.
  So `tasks.spawn('S', { bogus = 1, [{}] = 1 })` raises `'pairs' walks boolean, number, and string keys only: the table has a table key, which has no order that is the same in two runs`, and not the refusal of the unknown key `bogus`, as on `22a0992f`; a review found it.
  The text is the same in every run, and the guide now states it where it gives the refusal of an unknown key.
  A refusal in the name of the call needs a walk of the options that takes such a key, which the Lua code of the Engine does not have, and is a change of its own.
- **A refusal for size names no limit.** `the value is too large to convert` says neither which limit the value passed, of values or of bytes of text, nor what the limit is, as on `22a0992f`.
  With this change it is also the refusal of a value whose strings, or whose `__mode` strings, hold too many bytes.
  `value is too large to encode`, `is too large to store`, `blocks are too large to walk`, and `parameters are too large to convert` have the same form on `22a0992f`, and the pages give the two limits.
  A text that names the limit and the count is a change to all five and to the chapters that quote them, and is a change of its own.
- **`models.loop` reads `sys.taskid` from the `sys` global.** The loop takes the first line of a message that arrives during it from whether the section runs in a task, and reads that from the `sys` global, as on `22a0992f`.
  A block that puts a table of its own in `sys` chooses between the two lines, and an `__index` of that table runs once at the start of each `models.loop`; a failure of it reads as the main chain, by the code, which was not run.
  The line is in the block's own conversation, to which the block can append any text, and the same block gives the same line in every run.
  A `sys` whose `__index` leads to a weak table for `taskid` is refused at the call of `models.loop`, by the rule on a read by key, so the collector has no part in the line.
  A fix hands the loop the task of the VM from the Engine's own copy of `sys`, through the install of the shims, and is a change of its own.
- **`models.loop` reads its default compactor from `compactors.fail`.** A call with no compactor reads the `fail` field of the `compactors` table at each call, as on `22a0992f`, and the guide gives that field as the default and says that what it holds is not checked.
  The Engine takes the table when it installs `models.loop`, so a `compactors` global that a block replaces has no part in it.
  The read is not a raw one: with the field taken out, an `__index` of a metatable that a block put on the table is asked for `fail` once at the start of each `models.loop`, inside the Engine's call, which was run.
  That code is the block's own, the same block gives the same compactor in every run, and a failure of it is raised at the call of `models.loop`, by the code, which was not run.
  An `__index` that is a table and leads to a weak one for `fail` is refused at that call, by the rule on a read by key.
  What the field holds is called as it is when a round overflows, so a table there is called through its `__call`, which Lua looks up in the metatable of that table: with that metatable under a metatable with weak values, `models.loop` raised what the `__call` raises with the collector stopped and `attempt to call a table value` after two collections, by two reviews' runs, and `50fd7841` reads and calls the field in the same way, by its code, which was not run.
  A refusal of a `compactors.fail` that is no function at the call of `models.loop` would fail a block whose rounds never overflow, which the guide gives as one that runs, so it is not in this change.
  A raw read would change what a prompt can give as the default today, and is a change of its own.
- **A new chunk of the Engine with no name, or with a name that has no test.** Each of the ten names has a test, and nothing finds a load of text that is added without one; "Decisions" has the scan that was taken out.
- **The first `var` of a VM is not counted.** `guarded_var` takes the data it is given with no count of its levels.
  The Engine gives a VM an empty object or the `var` that an earlier read-back gave, which writes made, and neither facade has a way for its caller to give one.
- **JSON text that other crates parse.** `serde_json::Value` reads the key `$serde_json::private::RawValue` as JSON text wherever a crate parses into it, and `plain_json.rs` covers `runvil-lua` alone.
  `harness-gateway-client` parses the arguments of a model's tool call and each chunk of a stream into `serde_json::Value`, `harness-plugin-loader` the parameter schema of a Pack tool, and `runvil-prompt` the arguments of a run.
  The first of the four was run with the feature on, on a thread with a stack of 2 MiB: arguments of 4,634 bytes with the key inside itself parsed to data 1,211 deep, and arguments of 5,257 bytes overflowed the stack, which aborts the process, in a debug build.
  In a release build 47,665 bytes parsed to data 5,688 deep, and 78,993 bytes overflowed the stack.
  The other three were read and not run.
  The arguments of a tool call are text that a model writes, so with the feature on a model reply can end the process of a Host.
  A fix is one reader for the four crates.
  `harness-gateway-client` depends on the `runvil` facade alone, and `harness-plugin-loader` on neither `runvil-lua` nor `runvil-types`, so the reader is a new item of a facade or a new edge between crates, which this plan does not name.
  It is a change of its own.
- **The data of a conversion is held outside the VM's memory limit.** The budget of a conversion counts values and the bytes of strings, and one value of the data takes more memory than the 8 bytes the count gives it.
  The most is an object of one key, about 670 bytes: 66,576 references to a chain of 126 tables with one key each, 1,183 KiB of the Lua heap and 8,388,577 values, converted in 4.48 s with 5.6 GB in the process, which is 5.2 GiB, in a release build with the default limit of 64 MiB.
  A view of a message record takes about twice as much at once, since the binding copies the form of the record once more on the way to the data, as that of `50fd7841` does: the nineteenth review counted 279.25 MiB held at once for a view of a record of 300,008 values against 129.50 MiB for the same data as a table, and 16.00 MiB for a record of 8 MiB of text.
  No such view was run at the default limit.
  `json.encode` of the same value returned 50 MiB of text in 6.28 s with 5.7 GB in the process.
  That is about 84 times the limit, and the page on the limits states it.
  4,194,303 references to `{ a = 1 }` converted with 3.0 GB, and a write of them to `var` ended in `not enough memory` after 2.6 s with 3.3 GB.
  A review measured 669.6 bytes for a value over 1,048,573 values of the first shape, by the peak memory of the process.
  The count of values is that of `22a0992f`, by its code, which was not run for these sizes.
  A fix counts what the data itself takes, as a budget of bytes for the data of one conversion, and refuses values that convert today.
  It changes the budget of every walk, so it is a change of its own.
- **`serde_json`'s `arbitrary_precision`.** With that feature on, `serde_json` hands a number of JSON text to a reader as a map of one key, `$serde_json::private::Number`, and writes a number to Lua the same way.
  No crate of the workspace asks for it, by `cargo tree` over the workspace with all features and all targets.
  A review built both trees with it on.
  On `22a0992f`, `json.decode('[1]')` gives a table for the number, and so does a read of a number from `var`, so the Engine does not work in such a build before this change.
  With this change two more values are that table: a number in a tool's structured output, and a number in the `var` that the VM reads back, since `PlainJson` reads the map as an object.
  A reader that tells the map of a number by its key would make that key more than a name in every build, which the rule on a key of JSON text ends.
  A fix reads a number without `serde_json`'s map, in both directions, and is a change of its own.
- **`serde_json`'s `preserve_order`.** With that feature on, a `serde_json::Map` keeps its keys in the order of their insertion, and the conversion of a table to data inserts them in the order of Lua's own walk, as `serde_json::Value` does on `master`.
  A review built `runvil-lua` with the feature: the data of one table of twelve keys gave 24 texts in 24 VMs, where the build of the workspace gives one.
  `deny.toml` bans the feature for every crate of the workspace, and a test of `runvil-types` holds the sorted keys of an object, so no build that the workspace allows has it.
  A sort of the keys in the reader would be code that no test of the workspace can run, and was not built.
- **The ids of a `tasks_live` error table are one string each on the Rust heap.** The read of a raised error table splits the `tasks` field of that code at `, `, as on `master`, and Lua code can write `code` and `tasks` on an error table that it caught and raise it again.
  An id of one byte and its separator are three bytes of the field and about 48 bytes on the Rust heap, 16 times, so a field of 60 MiB, the most that fits the default limit beside its own making, is about 1 GiB there until the failure is recorded, by reckoning and not run.
  A count of ids that the read refuses past would end it; the split is not of this change, and it was left.
- **The Rust copy of `fail`.** `envelope_failure` in `models_loop.rs` calls the `tostring` global for a failure of a loop round that is no table.
  The Engine answers a round with an error table, so no run reaches that call; it was read and left as it is.
- **A loop that cannot yield leaves its flag set.** `models.loop` sets the flag of a running loop before its first yield, and a step of the loop clears it.
  A call of `models.loop` inside a metamethod that a Rust function of the Engine runs cannot yield: Lua raises `attempt to yield across a C-call boundary`, no step runs, and every later `models.loop` and `models.compact` of that VM is refused with `a loop or a compactor is already running in this section`.
  `tools.offer(setmetatable({}, { __len = function() models.loop() return 0 end }))` under a `pcall`, and then `pcall(models.loop)`, gave those two failures; a review found it.
  The lines that set and clear the flag are those of `a590ed58`, where the block was not run, and it gives the same failures in every run.
  A fix clears the flag when the call ends without a step, as the load of a library ends through a to-be-closed variable, and is a change of its own.
- **Engine functions that call each other through the author's code can end a debug build.** A Rust function of the Engine that calls a metamethod takes a part of the thread's stack for each level, and Lua stops the nesting at 200 C calls with `C stack overflow`.
  A `__pairs` that calls `pairs` on its own table needs between 2,368 KB and 2,432 KB of stack to reach that failure in a debug build, on this change and on `22a0992f`, and between 512 KB and 768 KB in a release build.
  `tools.offer` under a `__len` that calls `tools.offer` needs between 1,664 KB and 1,728 KB in a debug build, where `22a0992f` needs between 1,472 KB and 1,536 KB, and between 256 KB and 384 KB in a release build on both.
  On a thread with less, the process ends with `thread has overflowed its stack`.
  The Harness steps a run on the thread that polls its future, which the Host chooses, and no crate of the workspace sets a stack size; a thread of `std` and a worker of `tokio` 1.54.1 have 2 MiB when their maker names no size.
  So a debug build of a Host that polls the run on such a thread ends for the first of those blocks, and a release build does not.
  A fix is a count of the Engine functions on the stack, or a stack check, in every Engine function that calls a metamethod, and is a change of its own.
- **A table that the loop of `pairs` makes weak.** `pairs` tests its table when the walk begins, and the iterator then reads each value by its key.
  A loop body that gives the walked table a `__mode` leaves the entries not yet visited to the collector.
  A test before each step is a Rust call for each step of every `pairs` loop, and the read is one by key, as the entry on a weak table read by key says.
- **Two orders of keys.** A walk of a table, by `pairs`, `next`, or `tasks.fanout`, puts the whole numbers from 1 up first.
  `json.encode` visits the keys of a table, and a refusal names one of several entries, with every number by its value, after the booleans.
  So a refusal of two keyed members of a collection can name the one whose arm would come second.
  Each order is the same in every run, and the guide states both.
- **Two shapes of item in one collection.** A member of the list is the arm's item as itself, and an index past a gap is a pair, so `{ 'a', nil, 'c' }` hands its arms a string and a table.
  Issue #69 names it, and only a refusal of a collection with a gap ends it.
- **A weak table read by key.** What it holds follows the collector, as the first plan says.
  This is a read in a block.
  The Engine's own reads of a table refuse a weak one, and so does a read of one field that Lua makes for the Engine through an `__index` of the author's that is a table, by the rule on a read by key.
  An `__index` that is a function is the author's code, and what it reads from a weak table is a read in a block.
  It is also a metamethod that Lua looks up in a metatable with weak values, for `t.x`, `#t`, an operator, and `tostring`: the replacements of `tostring`, `string.format`, `table.concat`, and `table.sort` read the `__tostring`, the `__name`, the `__len`, the `__lt`, and the `__call` that stock Lua reads, and `table.concat` and `table.sort` the `__index` and the `__newindex` that stock Lua asks the metatable of a list that is no table for, so `tostring` prints by a `__tostring` in one run and prints the type in the next, and `table.sort` of a string, which `50fd7841` refuses in every run, sorts in one run and is refused in the next where the metatable of strings has weak values and it alone holds its `__index` or its `__newindex`, by the eighteenth review's runs.
  `pairs` is not among them: it refuses a table whose metatable has weak values before it asks for a `__pairs`, since its walk of a table with no `__pairs` refuses that table already.
  `tools.offer` is not among them either: it refuses an array whose metatable has weak values, and a `__len` that is no function, which Lua would call through a `__call` that it looks up.
  More places are among them, wherever Lua calls or prints a value of the author's for the Engine, on `50fd7841` too by its code, by three reviews' runs on the trees of their rounds; the list is of what those reviews found.
  `models.loop` calls what `compactors.fail` holds, as the entry on that field tells.
  `tasks.spawn`, `tasks.join`, and `tasks.join_any` walk the keys of their options by the `__pairs` of the options: Lua calls the iterator that the `__pairs` returns, which can be a table with a `__call`, asks the fourth value for a `__close`, and the refusal of an unknown key names a key that is no string by `tostring`.
  The text of a failure whose value is a table is made by the `__tostring` of that value, by the handler of the Lua binding, for a value that the block raises and for one raised under an Engine function.
  For a failure whose value is a string, and for one that Lua words itself, that handler asks the `__tostring` of the metatable of strings, which a block can write and can give a metatable with weak values: `error('plain', 0)` then reads `X` with the collector stopped and `plain` after two collections.
  The `..` of an error value of the Engine with another value prints that value by `tostring`, and so by a `__tostring` that Lua looks up: `err .. v` ends with the text of that `__tostring` with the collector stopped and with `table` after two collections.
  `setmetatable(t, mt)` raises for a `__gc` that the collector left in an `mt` with weak values and returns where it took the field, `setmetatable(_G, mt)` does the same for a `__mode` that is a table, a function, or a userdata, and `getmetatable(err)` hands out the metatable of an error value, which a block can give weak values, after which `tostring(err)` prints `table` once the collector has run.
  `getmetatable` and `setmetatable` go by a `__metatable` field that the collector left in a metatable with weak values, for the globals as for any table, as Lua's own two functions do: `getmetatable(_G).mark` reads the mark of that field with the collector stopped and `nil` after two collections, and `setmetatable(_G, {})` is refused with `cannot change a protected metatable` and then taken.
  A `__pairs` is a function of the author's, and what it returns is the result of the author's code; a walk of the options with no `__pairs` would change what a block can hand as options today, and is a change of its own.
  The guard of the globals looks up the fields of the metatable that the author gave the globals in the same way: it copies them when the author sets it, but for the `__metatable`, which the sentence before this one tells of, and for the `__index` and the `__newindex`, which a read of a global that is not set and a write of a new global take from that metatable each time; a `__gc` and a `__mode` it refuses.
  A read of one field that comes to the globals refuses such a metatable, by the same rule, the read of a placeholder's global among them.
- **A table that was weak earlier.** The Engine tests a table when it reads it, and a table that is no longer weak holds what the collector left.
- **A table of one chain under a walk, and a loop of `__index` over one.** A look for a key that a table lacks walks one chain of the table's hash part, and a block can put half of a table on one chain, as "Known" tells of a read by key.
  A walk of a value asks the metatable of each table for a `__metatable`, which tells a view, as on `master`, and a plain metatable has none.
  So `json.encode` of 50,000 tables under one metatable of one chain took 5.0 s to 26.5 s in three of six VMs on `master`, in a release build, against 0.02 s for tables with no metatable.
  The change adds the looks for a `__mode` to that walk: on the tree before the sixth review, which looks as the last tree does, the same call took 4.1 s to 49.5 s in five of six VMs.
  Lua's own read of a field through a loop of `__index` over such a table looks for the field 2001 times in one C call (`luaV_finishget` in `lvm.c`), with no check of the Engine in it: one read of `[1]` took 0.72 s to 0.74 s in a release build on the change, and the review that found it gives 0.3 s to 3.5 s.
  Neither comes of this change, and neither has a cancel inside on `master`.
  On this change the walk reads the cancel flag at each table with a metatable, so a cancel ends the first at its next table; the second is one C call of Lua, which no cancel ends.
- **The panic of `mlua` near the memory limit, past 68 slots.** [#64](https://github.com/cppalliance/runvil-harness/issues/64) stands: the stack of the Lua values that Rust holds grows under the run's limit when a call needs a slot and none is free, and `mlua` 0.12.0 panics when the heap has no room for the growth.
  A built VM with no data and no Pack prelude has 54 of its 68 slots free, where `22a0992f` has 26 of 34.
  Each of these takes one slot for the life of the VM, on both trees: a table inside `args` or `var`; a table that a Pack prelude makes a global; a Pack whose prelude has a function that reads a global; and each level of Engine functions called inside one another, from the first that returns.
  On this change alone, `pairs`, `next`, and the check of the `tasks` functions take three each, from the first table with a metatable that each reads.
  The build takes 18 more while the coroutine shims install, and 8 more while a prelude loads, with one for each Pack before it until the collector frees that environment.
  So the build grows the stack from 37 tables inside `args` and `var`, and with one Pack whose prelude defines functions and tables alone from 47 with its table globals, where `22a0992f` grows it from 11 and from 19.
  Each further Pack takes one from that count, a prelude that calls an Engine function while it loads takes one, and a prelude that calls `pairs` or `next` on a table with a metatable takes three more.
  With 37 tables inside `args`, 1,130 to 1,162 of the limits that a pass by one byte tries ended the build with the panic in the seven passes made, which is a record of those passes and no bound, and with 36 tables and 10 table globals in the first of two Packs 763 did in one.
  So with a stack of one size this change has 6 slots fewer free than `22a0992f`, and 15 fewer after those three reads, and a call that holds that many values more at once grows the stack where `22a0992f` does not.
  That is a VM whose build grew the stack on `22a0992f`, with 11 to 36 tables inside `args` and `var`; a VM with 10 or fewer has a stack of twice the size here, with 28 slots more free, and 19 more after those reads.
  A call of an Engine function takes a slot for each table, function, string, and userdata among its arguments, and for each one it holds while it runs.
  One handle of `var` for all the preludes would take one slot where each Pack takes one, and was not built: it moves the count by the number of Packs and leaves the fault, as a larger stack does.
  `mlua` 0.12.3 has a form of the growth that returns an error, in its `state/extra.rs`, and a call that returns no `Result`, such as `Lua::globals`, still panics, by its maintainer's note on [mlua-rs/mlua#733](https://github.com/mlua-rs/mlua/issues/733).
  The upgrade also changes how `mlua` walks a table and converts it, by the titles of its commits, and none of that has been run against this change, so it is a change of its own.
- **The other entries of "Left alone" in the first plan.** Each one that this plan does not name stands as the first plan has it.

Not tested:

- **The counts of a build with a Pack prelude.** The test of a build under every sixteenth limit installs no prelude.
  The 22 values that the install of the preludes holds at once, the 46 tables, and the one more for each further Pack are the counts of the probes under "What the build found", which were run on the trees that "Verification" names and not on the last one.
- **Windows.** The tests ran on Windows in the CI of pull request #78 for `4fdbe940`, for `b306088e`, and for `665933bf`, and passed.
  No test ran on a Windows machine outside that CI, and no fix of the reviews of the whole change, which `665933bf` lacks, ran on one.
- **A raised `json.null` under another C library.** The tests of `runvil-lua` ran on Linux with glibc and with musl, as "Verification" tells, and the rule has the text of each.
  A C library that prints the null pointer in a third form keeps that form in the failure: none was looked up.
- **The sign of a NaN.** The NaN that `0/0` gives was read on Apple silicon alone, where `next` went on from it at the place of a positive number.
  The test hands `next` both `0/0` and `-(0/0)`, so it has a NaN of each sign on any processor.
  The rule on the position of an Engine chunk reads names that the Engine writes itself, each with `/` on every platform, and a test holds each name to that opening.
- **`cargo dylint` and Rust 1.95.** Both ran in the CI of pull request #78 for `4fdbe940`, for `b306088e`, and for `665933bf`, and passed.
  `cargo dylint` did not run on this machine, so it did not run on the fixes of the reviews of the whole change or on the moves to `50fd7841` and to `af336702`.
  Of Rust 1.95, the tests of `runvil-lua` ran on the tree that the ninth review read, in the two containers of "Verification", and no other crate was built there.

Out of scope:

- [#64](https://github.com/cppalliance/runvil-harness/issues/64), a panic of `json.encode` and `tools.offer` in the Lua binding when the VM is close to its memory limit, and of the build of a VM with more tables than "Known" states.
  By the twenty-seventh review's runs on this change, `json.encode`, a write to `var`, and `markdown.select` panic so for a table of 20,000 string keys, or a list of 20,000 blocks, at each of 105 limits from 1 KiB to 400 KiB above the heap that holds the value; `af336702` has the same code there, and the twenty-eighth review's run of it in a VM with no tools and no models gave the panics that the same run gave on this change.
- [#65](https://github.com/cppalliance/runvil-harness/issues/65), a decimal number of 16 digits that the rule on an address takes for an address on Windows.
- [#67](https://github.com/cppalliance/runvil-harness/issues/67), the empty schema of `tools.adhoc` when `parameters` is a table from `var` or `args`, which `cc55a351` ends on `master`: this change adds the refusal of a weak table to that read, as "Basis" tells.
- [#68](https://github.com/cppalliance/runvil-harness/issues/68), the two copies of every string key that one step of `next` makes.
- A `__gc` that a block writes into the metatable of the Engine's error values, as the entry of the twentieth review tells: with it the collector decides what a block returns, away from the memory limit too, a cancel waits for the finalizer, a finalizer that reads `prose` can stop the block on the lock that the read of `prose` holds, and Lua runs the finalizer inside the drop of the VM too, where no cancel reaches a loop of the author's and an Engine function that it calls can panic out of the drop or end the process with a signal.
  `af336702` has the same, and the drop does not return for 16 of 73 finalizers there where this change has 13, and two comments of `master`, in `globals.rs` and in `__impl_globals.lua`, say that finalizers are kept out of the sandbox; this change leaves the code and the comments as they are, and no issue is filed for it.
- A table written to `var`, which stays in the Lua heap for the life of the VM, about 579 bytes for each, though the block takes it out again.
  A block that writes `var.x = { {}, {}, {}, {}, {}, {}, {}, {} }` and then `var.x = nil` held 20,846,472 bytes more after 4,000 rounds and two collections and 59,853,448 after 12,000, and failed with `not enough memory` before 16,000, at the default limit, and `50fd7841` gave the same numbers within 500 bytes, by the twenty-fourth review's runs.
  This change files no issue for it.
- The steps of Lua's collector, which are stock Lua's on this change as on `50fd7841`.
- A replay of a recorded run.

## Git

- The commits go on `af336702`: this plan first, with the new wording of the first plan, then the code in twenty-four commits, then the pages.
  The first fifteen of the code are the commits that pull request #78 had on `5d9c7bf8`, the next three end the faults that its review found, the next two end two of the faults that the review of the whole change found, the next ends one that the fifth review found, the next two end two that the sixth review found, and the last is the read of the cancel flag at a metatable, which the ninth review's fixes bring in.
  The fixes of the other faults of that review are in the commits of the code that they correct, and so are the fixes of the second review, of the third, of the fourth, of the fifth, of the sixth, of the seventh, of the eighth, of the ninth, of the tenth, of the eleventh, of the twelfth, of the thirteenth, of the fourteenth, of the fifteenth, of the sixteenth, of the seventeenth, of the eighteenth, of the nineteenth, of the twentieth, of the twenty-fourth, of the twenty-fifth, of the twenty-sixth, and of the twenty-seventh, but for the four that have a commit.
  The twenty-eighth review's fixes are a commit of their own on `79515462`, since the change was merged before that review ended.
- A commit of the code makes one change of "Code", with its tests, or several that change the same code.
  In their order, with the numbers of "Code": the label of a failure (2), the position of an Engine chunk (11), the replacements (1, 12, 14, 17, 18, 19, and 20), the chunk of the `__concat` (15), the fields of a raised error table (9), the globals that an Engine chunk reads, the keyed members of `tasks.fanout` (4), the array of `tools.offer` (5), a key as a name (10), the quoted keys and names (8), the depth and the keys of `var` (13), a weak table in every reader (3), the unknown keys of `tools.adhoc` (6), a weak table in the `tasks` functions (16), the conversion to data (7), a read by key that looks into a weak table (21), the bytes of text of a record (22), the comparisons by identity (23), the key that `next` goes on from (24), an array of `tools.offer` that is a view (25), the address of a raised `json.null` (26), the way of a read by key that goes round (27), the names of the stock functions (28), and the cancel flag at a metatable (29).
  The seven of the replacements share the capture that words an argument error and the values that its installs hold: the two chunks of the replacements, the chunk of `pcall` and `xpcall` and the chunk of the guard of the globals, which take that capture, and the build of the VM, which makes room for the values that the installs hold at once.
  The commit on the globals has the raw read of the `var` global from 13, and from 16 the globals that the chunks take as locals and the chunk of `require`.
- Each of those commits was built and tested alone, as "Verification" tells.
  Where two commits change one statement, the earlier one holds a form of it that the later one replaces.
- Each message ends with `Plan: /plan/2026-11-23-1-deterministic-lua-follow-up.plan.md`.
- The change closes [#63](https://github.com/cppalliance/runvil-harness/issues/63), the conversion of a list with a gap, [#66](https://github.com/cppalliance/runvil-harness/issues/66), the position of a comparison function's failure, and [#69](https://github.com/cppalliance/runvil-harness/issues/69), the two orders of one table.
- The chapters of the guide are eleven commits in `runvil-docs`, on its branch `kb/lua-fixes`: one for the first fifteen commits of the code, one for the three after them, one for the fixes of the review of the whole change, and one each for those of the second review, of the third, of the fourth, of the fifth, of the sixth, of the seventh, of the eighth, and of the ninth.
  The one sentence that the tenth review changes there, and the sentences that the eleventh, the twelfth, the thirteenth, the fourteenth, the fifteenth, the sixteenth, the seventeenth, and the eighteenth change, are in the commit of the ninth.
  The nineteenth review's fixes, the twentieth's, the twenty-fourth's, the twenty-fifth's, the twenty-sixth's, the twenty-seventh's, and the twenty-eighth's change no sentence of the guide.
