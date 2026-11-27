# Lua configuration contract review

The contract needs four repairs or explicit resolutions before implementation.
This is the findings artifact of `configuration-contract-k36`, reviewing
`configuration-contract-k19`, commit
`948881274e8d7dd0131382a5d91bbc30640bd3a1`. Locations below refer to that
commit. No production, test, specification or decision-record changes belong
to this review.

## Findings

### F1 — Instruction counting does not cover garbage-collection handlers

**Priority: high.** The [worker contract](../../specs/lua-configuration.md#the-lua-worker),
lines 543–563, promises a bound for the whole evaluation and a cooperative
stop within 1,000 instructions. The allowed `setmetatable` function lets a
script attach a Lua `__gc` handler to a table. Removing `collectgarbage` does
not remove automatic garbage collection or finalization when the state closes.

In the pinned `lua-src` 551.1.1 source, Lua 5.5.1's `lgc.c:968–991`, function
`GCTM`, sets `L->allowhook = 0` before calling the handler. It restores hooks
only after the handler returns. `ldo.c:444` checks that flag before calling a
hook. Thus a reachable handler such as `function() while true do end end`
executes Lua instructions without reaching Ravel's global hook. A finite
handler can likewise exceed the instruction budget and return without those
instructions being counted. The
[Lua manual's finalizer rules](https://www.lua.org/manual/5.5/manual.html#2.5.3)
also specify that hooks do not run during finalization.

Exiting directly from Rust when a hook observes a breach avoids `pcall`,
`xpcall` and error-driven `__close` unwinding. It does not address code that
never calls the hook. The heap allocator and the worker deadline still bound
this case; this finding does not establish an escape from the worker process.
It establishes that the stated instruction and cooperative-stop guarantees
cannot hold with the stated libraries and unmodified runtime.

**Smallest useful correction:** choose how the contract treats finalizers.
Either prevent script-defined finalizers through a mechanism that covers the
available metatable operations, change the runtime, or explicitly make these
handlers deadline-only work and obtain agreement to the weaker instruction
guarantee. The corresponding hostile acceptance case must include `__gc`,
including a finite handler that returns. The present list names coroutines,
close handlers and native calls but misses this class.

### F2 — Gemini splits valid directory paths at commas and trims spaces

**Priority: medium.** The [adapter table](../../specs/lua-configuration.md#harness-adapters),
line 286, encodes every directory as `--include-directories=DIR`. Route
validation, lines 200–202, accepts any absolute, nonblank, NUL-free directory.

Gemini CLI 0.71.1's installed source declares this option with
`coerce: coerceCommaSeparated`. That function applies `split(",")` and
`trim()` to each value. For example, one requested directory
`/work/team,private` becomes `/work/team` and relative `private`, which Gemini
then resolves. The `=` protects option parsing; it does not prevent this
second parsing step. A directory with a trailing space also changes. Besides
failing to grant the requested path, this can add unintended directories.

The inspected package identifies itself as `@google/gemini-cli` 0.71.1. In its
`bundle/gemini-7FHLRHNN.js`, the coercion is at 8567–8573, the option at
8814–8819 and path resolution at 8960. The same coercion occurs in the other
platform bundles of that package.

**Smallest useful correction:** specify an exact encoding supported by this
release, or refuse unrepresentable paths as `route_unsupported`, with a useful
remedy. A shell quote is not an escape for a comma inside an already separated
argument. Keep arbitrary owner-written `args` verbatim; the problem concerns
the adapter-owned `directories` field.

### F3 — The command-route migration does not preserve composed prepared prompts

**Priority: medium.** The [command-route contract](../../specs/lua-configuration.md#route-tables),
lines 194–208, permits the prompt marker only as one complete argument, at most
once. The [Lua request](../../specs/lua-configuration.md#the-request-and-the-context),
lines 323–326, has no prepared `prompt`. Rhai has no equivalent restriction:
it receives the prepared string and returns ordinary string arguments.

A valid Rhai selection can give a generic program one argument
`"--query=" + request.prompt`, or put the prepared prompt twice in its
argument vector. With skill delivery enabled, `request.originalPrompt` is not
an equivalent replacement: it omits the skill instructions. The proposed Lua
marker cannot express either vector while selecting the same program. Ravel's
Rhai request construction in `crates/ravel/src/choice.rs:494–530` and string
argument validation in `crates/ravel/src/config.rs` support these cases.

An explicit shell or executable wrapper can compose the argument after Ravel
substitutes the marker. That is a possible migration policy, but it changes
the selected program and adds another owner-maintained program or recipe.
The contract currently calls the command route the counterpart of a Rhai
selection without stating this cost. The parity task `configuration-parity-k21`
also compares the selected program and arguments, so a wrapper is not silently
equivalent under that check. No claim is made here that the owner's private
configuration uses either case; it was not read.

**Smallest useful correction:** state and demonstrate the supported translation
for a composed prepared prompt, with an acceptance case. If wrappers or a
narrower parity promise are intended, make that exception explicit and settle
it against the existing acceptance. Otherwise extend prompt substitution so
these command routes have a representation. Keep the owner comparison private.

### F4 — A decision's omitted timeout and reserve arithmetic are underspecified

**Priority: medium.** The [decision fields and algorithm](../../specs/lua-configuration.md#a-kind-that-a-model-routes),
lines 589–625, make `timeoutMs` optional but define no default. The algorithm
then computes with that value. The optional `sees` list has no stated default
either; it controls which caller data the deciding model receives.

The phrase “the smaller of `timeoutMs` and the time that remains, less a
reserve” also admits two formulas: `min(timeoutMs, remaining) - reserve` and
`min(timeoutMs, remaining - reserve)`. With 30 seconds remaining, a one-second
`timeoutMs` and the six-second reserve, one interpretation skips the run as
`no_time`; the other gives it one second. Both follow the prose. This affects
when a model is asked and when a fallback is used, rather than presentation.

**Smallest useful correction:** give the omitted fields explicit defaults and
state one duration formula. Include the omitted-timeout and minimum-timeout
cases in the acceptance contract. Account for the time between `remaining()`
and starting the run when describing what the reserve promises.

## Answers to the eight review questions

| Question | Finding or explicit no finding | Evidence and limit |
|---|---|---|
| Can the pinned runtime implement the records, undefined-global checks, conversion marks, locations and hook exit? | **F1** for the universal instruction guarantee. **No other finding** for these mechanisms. | `mlua` 0.12.3 supplies raw table reads and complete key iteration, table identity for private marks, metatables, text chunk mode and debug source/line queries. A protected `__index` can distinguish a known optional field from an unknown one; `_G` can reject an absent global. `state/raw.rs:921–928` preserves integer versus float for Lua 5.5, despite the broader wording of `Value::Integer`'s documentation. Paths can be carried by the converter. The Rust hook can write a failure and exit without returning to Lua. These are source-derived feasibility conclusions, not a running implementation proof. |
| Can code continue after an instruction or heap breach? | **F1** for uncounted `__gc` work. **No finding** for a breach already observed by a direct-exit hook or the counting allocator. | `mlua`'s global hook shares the callback across coroutines, unlike its per-thread hook. A direct process exit avoids the catchable hook-error and close-handler path described by the survey. `mlua/src/memory.rs:95–166` allocates through Rust's allocator; Ravel's `rhai_worker/heap.rs:84–110` writes its prepared report and calls `_exit`. The deadline remains necessary for native work and finalizers. |
| Does the decision reserve leave its fallback reachable? | **F4** for the ambiguous computation and missing default. **No additional finding** against the explicitly limited reserve promise. | `run.rs:24–27` sets five seconds of kill-grace, so the reserve is six seconds. Under `min(timeoutMs, remaining - reserve)`, a default 30-second evaluation gives a run at most 24 seconds, leaving five seconds for escalation and one for the reply, parsing and judgment. `rhai_worker/host.rs:409–449` starts its relative timer after program lookup and still watches the whole deadline externally. Slow lookup, scheduling or teardown can consume the margin. The Lua spec, lines 653–659, explicitly says that a whole-deadline expiry still ends evaluation. `keyed-launch/src/run.rs` also has two-second error settlement and one-second group confirmation. A cleanup failure must refuse rather than launch a fallback into unresolved process ownership. The six-second reserve is not a universal fallback guarantee. |
| Are the pinned adapter forms correct? | **F2** for directory representation. **No other finding** for the requested argument forms. | Claude 2.1.322 help defines its model, effort and multi-value `--add-dir` options. Codex 0.172.0's TUI CLI has an optional positional prompt; exec CLI reads stdin when it is omitted. Its `utils/cli/src/config_override.rs:59–98` parses the value of `model_reasoning_effort` as TOML, so the specified TOML string is right. `--` terminates option parsing before the interactive positional prompt. Gemini's installed option source, 8689–8700, and stdin combination, 19829–19835, put stdin first and the fixed `--prompt` text last, as specified. No model call was made. |
| Can a later major remove Rhai through the module and registry? | **No finding against the proposed architectural boundary**, with migration obligations identified in the inventory. | The shared specification explicitly requires discovery, handshake and notices to use the registry, moves engine knowledge into language modules, makes the dependency optional and makes release example discovery language-neutral. Existing 2.0.0 code is not that architecture yet. The [complete reference inventory](rhai-reference-inventory.md) distinguishes covered moves, shared tests that need preservation, and two build/check settings not expressly included in the removal list. Those settings should be reconciled during the planned isolation work; a textual hit by itself is not evidence of harmful runtime coupling. |
| Do the three specs change frozen Rhai behavior, duplicate authority or break links? | **No additional material finding.** | The producer's diff moves Rhai exports, conversion, engine limits and migration rules to its own specification. That specification retains the all-fields-present request, catchable data errors, top-level harness calls, pointer-call repairs and columns in error locations. Shared notices retain schema 2 and discovery omits `adapter` for Rhai. Conflict discovery and the retired-format Lua remedy are explicit agreed changes, not accidental changes to Rhai script execution. The moved sections and local Markdown links were inspected; no dangling local link or anchor was found in the three specs or their incoming Markdown links. Repeated worker stack/heap values are consistent; the shared spec owns them. No runtime equivalence claim follows from this source review. |
| Can Lua route every kind that Rhai can? | **F3** for exact program/argument parity with a composed prepared prompt. **No finding** for plain routes, dynamic kinds, refusals or original-prompt analysis. | Harness routes cover the supported adapters. Command routes cover arbitrary programs. Route functions and `otherwise` cover computed and unlisted kinds. `originalPrompt` supports task analysis and ordinary string composition when delivery is disabled. The prepared-prompt cases need a stated migration policy. |
| Can selection fields be added without changing contract 1 fields? | **No finding.** | The reserved extension section adds optional top-level and route fields, requires older binaries to refuse unknown fields, makes a route's own field an explicit replacement and requires a new contract version for a changed meaning. That leaves room for skill defaults and per-route selections without changing existing fields. The later skill design still owns exact field types, combination rules and preparation order. It must honor that promise. |

## Architecture, records and verification limits

The four decision records form a coherent set. They separately explain the
language choice and coexistence, adapter ownership, the worker process boundary
and subscription-authenticated harness calls. Each has a real cost or rejected
alternative. No merger or additional decision record is supported by this
review. The process boundary, generic host capabilities and pure adapters put
substitution at useful boundaries. The existing command-line seam can exercise
the contract with real workers and fake harness programs; the engine cases and
private owner comparison serve distinct obligations.

This review inspected the artifact before the producer's running log. It then
read the relevant owner decisions in `configuration-experience-k7` and
`plan-k1`. It read the surveys and the relevant source of Ravel 2.0.0, `mlua`
0.12.3, `lua-src` 551.1.1, Codex 0.172.0 and Gemini CLI 0.71.1. Claude help was
read without starting a session. Context7 supplied current `mlua` guidance,
explicitly reporting that it had no 0.12.3 documentation; the pinned source,
not that version-substituted guidance, supports the runtime judgments here.

The codebase graph could not be indexed. Its CLI returned:

> CBM CLI could not start because a pre-coordination or unverified CBM generation is active; close all CBM sessions and commands, then retry

No graph result or index-coverage claim is used. Direct source reads and
bounded searches supplied the evidence. No test, build, formatter, project
lint task, harness trial or subscription-backed model call ran. The integration
and implementation sessions own repairs and executable verification.
