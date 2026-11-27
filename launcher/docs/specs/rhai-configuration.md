<a id="rhai-configuration"></a>

# Rhai configuration

This specification keeps the Rhai contract of Ravel 2.0.0. Ravel 2.x reads a
Rhai configuration script exactly as 2.0.0 does, and Rhai gets no new feature.
The [configuration evaluation specification](configuration-evaluation.md) owns
the rules that Rhai shares with Lua. That covers entry discovery, the request,
the selection context, host capabilities, harness runs, budgets, cancellation,
notices and refusals. The [Lua configuration specification](lua-configuration.md)
owns the primary language of 2.x.

A later major removes Rhai, as
[the configuration script uses Lua](../adr/the-configuration-script-uses-lua.md)
records. It removes this specification together with the Rhai module. The
[design views of 2.0.0](../design/rhai-configuration/README.md) draw the Rhai
evaluation.

## Decisions

### Version

| Component | Pin | Role |
|---|---|---|
| Rhai | `=1.27.0`, with the `compact_str` feature | The configuration script language in the Rhai worker |

The Rhai module of Ravel builds only with the build feature `rhai`, which is on
by default. A build without that feature has no Rhai worker, and the language
registry then names no Rhai entry.

The design relies only on Rhai interfaces that it checked against the source of
the pinned release. The Rhai build never enables `unchecked`, because that
feature removes every limit.

The design considered unreleased Rhai 1.27.1 changes for two issues.
One removes the endless loop of `pad` with an empty padding string (rhaiscript/rhai#1195).
The other restores imports for a closure that a host calls after the script ends (rhaiscript/rhai#1193). Ravel
calls named functions and holds no closure, so the second issue does not reach
it. A test guards the case.

Rhai's default limits differ between debug and release builds. In a debug
build, the call depth and the two expression depths are 8, 32 and 16. A release
build has 64, 64 and 32. Ravel sets every limit itself, so tests and releases
agree.

### Modules and imports

A module import has the form `import "PATH" as NAME;`. A relative path resolves
from the directory of the importing file. Ravel appends `.rhai` when the path
has no extension, and it accepts an absolute path. The Ravel CLI reads each
module with the file rules of the entry, and each module loads once per
evaluation.

A missing or unreadable module, a cycle or a 65th module refuses as
`config_import_failed`. The bound counts distinct imported files, excluding the entry. An import of a loaded
module is no new module, however many import statements run.

Ravel measures the entry and every module. The routing notice lists each with
its canonical name, its byte count and its SHA-256. Ravel 2.0.0 embeds no module
of its own, so every import names a file.

### The configuration module

| Export | Required | Meaning |
|---|---|---|
| `SCHEMA_VERSION` | Yes | The constant 4. Another value, including 3, refuses as `unsupported_version` |
| `VERSION` | Yes | A nonblank string that the owner maintains. The notice reports it |
| `fn select(request, context)` | Yes | It returns a selection or a refusal |
| `fn load_context(request)` | No | It returns a selection context or a refusal |

Ravel evaluates the entry as a module. Its top-level statements run once, before
any of its functions. A missing export, a wrong arity or a blank version refuses
as `config_invalid`.

Other functions and constants are helpers of the configuration script. A function reads a top-level constant through the `global::` namespace, such as
`global::TABLE`. Rhai functions do not see the variables around them. A wrapper
configuration script imports another module and calls its `select`. It can change the
selection that comes back.

The engine runs in a strict mode:

- An undefined variable fails when the script compiles.
- An absent map property fails with a source location, so a mistyped field
  cannot read as `()`.
- Ravel disables `eval`. A configuration script cannot run text as code, such as the answer
  of a model.
- `print` writes to the captured configuration script stdout. `debug` writes to the captured
  configuration script stderr.

### Request and selection in Rhai

The request is a Rhai map with the fields of the shared specification, and
`schemaVersion` holds the integer 4. Every documented field is present. An
optional field that the caller did not supply holds `()`.

of them. Map keys keep their documented JSON names, so a value converts to JSON unchanged. Host functions use the snake-case names of Rhai.

`select` returns a selected map or a refused map, in the command form of the
shared specification. The selected map has exactly `status`, `program`, `args`,
`provider`, `model`, `effort` and `reason`. `args` holds the prompt where the
script puts `request.prompt`. A Rhai script never returns a harness route.

A return of `()`
refuses as `selection_abstained`. An uncaught error refuses as
`selection_threw`, with the file, the line and the column. Ravel never
substitutes another route.

### Conversion at the boundary

Every value that crosses between Rhai and the Ravel CLI is JSON data. One
converter applies the same rules in both directions. It names the location of
each value that it refuses, such as `result.args[2]`.

| Rhai value | JSON value |
|---|---|
| `()` | `null` |
| Boolean | Boolean |
| 64-bit integer | Integer |
| Float | Number. NaN and the infinities refuse |
| String | String |
| Array | Array |
| Object map | Object |
| Character, BLOB, function pointer, timestamp, range or custom type | Refused |

From JSON, an integer outside the signed 64-bit range becomes a float. A shared
value that a closure captured converts as its current content. Arrays and
maps nest at most 100 levels. A deeper value refuses at its location.

### The Rhai worker

The Rhai worker is the configuration worker of the shared specification, with
the Rhai engine. Its handshake reports `rhaiVersion`.

The worker evaluates the script on one thread with a stack of 64 MiB. Its engine
limits are fixed:

| Limit | Value | Breach |
|---|---|---|
| Operations | 100,000,000 | `script_limit` |
| Call depth | 64 | `script_limit` |
| Expression depth | 64 at the top level, 32 in a function | `script_limit` |
| String | 16 MiB | `script_limit` |
| Array, with nested elements counted | 1,048,576 | `script_limit` |
| Object map, with nested properties counted | 1,048,576 | `script_limit` |
| Variables at one time | 16,384 | `script_limit` |
| Script functions | 4,096 | `script_limit` |
| Modules | 64 | `config_import_failed` |
| Worker heap | 1 GiB | `memory_limit` |

A counting allocator in the worker enforces the heap bound. It counts every live
byte of the worker process. When an allocation would pass the bound, the worker
reports `memory_limit` and exits.

The script cannot catch an engine limit with `try`. Rhai passes these errors
unwrapped through the boundary of a script function, and `try` does not catch
them. Rhai 1.27.0 does wrap every error that crosses a call of a function
pointer in the array and map functions. `try` catches that wrapper whatever it
holds.

The worker replaces each of those functions. A replacement does what the
original does. At the end of a pointer call it returns an error that `try`
cannot catch as it is.

It wraps every other error as before. So an ordinary
`throw` in a closure is still caught. A call-depth, data-size or variable breach
ends the evaluation.

The replaced functions are the 16 call sites of `call_raw_with_extra_args` in
Rhai 1.27.0. Those are `for_each`, `map`, `filter`, `find`, `find_map`,
`index_of`, `some`, `all`, `reduce`, `reduce_rev`, `zip`, `drain` and `retain`
of an array, and `map`, `filter`, `drain` and `retain` of an object map. They
include the deprecated forms that name a function with a string, such as
`map("f")` and `drain("f")`.

Rhai 1.27.0 also drops the error of a comparer
closure in `dedup`, in `sort` and in `order`, with no `try` involved. `order`
is also exported as `order_by`, and it calls the original `sort_by` in Rust, so
a replacement of `sort_by` does not reach it. The worker replaces those
functions too, and the string forms of `dedup` and `sort`. Each replacement
returns the first error of the comparer, as `map` does.

The worker counts operations itself, in the progress hook, for the top level
and `select` together. It latches a breach of the operations bound when it
happens, and it refuses that breach whatever the script returns afterwards. This
is a second line for the one limit that Rhai reports through a hook.

Rhai checks a data size when a call returns a value. It does not check the size
when `push` or an index assignment grows a container in place. A script can grow
a container past its size limit with those calls, and the heap bound ends that
growth.

The worker also checks a stop flag at each Rhai operation, so a cooperative
script stops at once. The flag is set when the Ravel CLI closes its end of the
private socket. A native call that does not yield stops only when the
worker dies. Examples are `sleep` and the `pad` loop of Rhai 1.27.0.

### Host functions in Rhai

The host capabilities of the shared specification are functions in the `ravel`
namespace, such as `ravel::read_text`. Each one is available in
`load_context`, in `select` and at the top level of a module. A data failure is
a thrown map with `code`, `message` and, where it applies, `name`, and `try`
catches it. `ravel::harnesses()` returns the fields of 2.0.0, without the
adapter of a harness entry.

The `to_json` of Rhai writes strings with Rust
debug escapes, which are not JSON for control characters. The `parse_json` of
Rhai reads Rhai syntax, so it accepts a trailing comma and a single-quoted
string. Neither is part of the contract of Ravel.

### Migration from TypeScript

Ravel 2.0.0 is a clean cutover with no compatibility period. The precedence of
the entry lets a Grove session that Ravel 1.1.0 launched keep reading
`policy.ts`, while 2.0.0 reads `config.rhai`.

| TypeScript 1.x | Rhai 2.0.0 |
|---|---|
| `~/.config/ravel/policy.ts` | `~/.config/ravel/config.rhai` |
| `export const policy = definePolicy({ … })` | A module with `SCHEMA_VERSION`, `VERSION`, `select` and optionally `load_context` |
| `schemaVersion: 2` | `export const SCHEMA_VERSION = 4;` |
| `version` | `export const VERSION = "…";` |
| `select(request, context, host)` | `fn select(request, context)` |
| `loadContext(request, host)` | `fn load_context(request)` |
| `request.prompt`, the caller's prompt | `request.originalPrompt`. `request.prompt` is the prompt to deliver |
| `host.readText`, `host.readJson` | `ravel::read_text`, `ravel::read_json`, now in every phase |
| `host.diagnostic(text)` | `debug(text)` |
| `host.signal` | Nothing. The worker stops the script itself |
| `readChoice` and `CHOICE_FILE` | A function in the sample, with `ravel::read_text` and `split()` |
| `import … from "ravel/sdk"` | Nothing. The host functions are built in |
| `import … from "ravel/examples/static"` | A copy of `static.rhai`, imported by its path |
| `./module.ts` imports | `import "module" as module;` |
| `node:fs` reads | `ravel::read_text`, which Ravel measures |
| `resolve` and `dirname` from `node:path` | `ravel::path_resolve`, `ravel::path_parent` |
| `randomUUID` from `node:crypto` | `ravel::uuid_v4` |
| `JSON.parse`, `JSON.stringify` | `ravel::json_parse`, `ravel::json_encode` |
| `process.env.NAME` | `ravel::env("NAME")` |
| `fetch` to a model API | `ravel::run_harness` with a harness entry for Claude Code or Codex, which uses its own sign-in |
| Code that launches a process | `ravel::run_harness`, with a harness entry in settings |
| `async` and `await` | Ordinary calls |
| `settings.json` keys | Unchanged, plus `harnesses`, `budgets` and `skills` |

The owner chose a one-off manual conversion of their configuration on
2026-10-26. The book has no migration chapter and assumes no TypeScript
knowledge. Its [chapter 4](../book/src/04-write-a-configuration-script.md) teaches
Rhai configuration script authoring directly. The translated examples and their equivalence
checks remain inputs to the manual conversion. The table above records the
implementation correspondence, outside the book.

Before removal, paired command-line runs compared TypeScript configurations with their Rhai translations over one request table.
The observations covered routing notices, fake-harness argument vectors, delivered contexts and refusals.
Those results are frozen fixtures. Current tests compare Rhai execution with those fixtures and never execute the retired worker.

#### Frozen comparison rules

The comparison checks routing choices, fake-harness argument vectors, delivered context values and refusal classifications.
It normalises sandbox paths. It excludes notice versions, configuration and worker identities, timing, signal reports and fields that only Rhai reports.
Those Rhai fields are measured reads, harness runs and their budget.

Context digests differ across sandbox paths. Each live encoded-byte count is checked against its actual value before path normalisation.
Runtime-specific decoder or system-error messages can differ while their refusal code, stage, exit status and remedy remain equal.

The retained cases require these intentional differences:

- A choice file beyond its read bound ends Rhai evaluation as `source_too_large`, rather than the former `choice_unreadable` refusal.
- U+FEFF and U+0085 have different whitespace classifications in JavaScript and Rhai splitting or trimming.
- An invalid UTF-8 jj store path refuses in Rhai, while TypeScript decoded it with replacement characters.

The tests prove those differences and keep their reasons beside each case.
Frozen TypeScript observations remain unchanged. Passing this comparison does not claim equality of every runtime field or every possible input.

Grove's helpers move in Linkuistics/grove#24. They need these capabilities, and
Ravel's own tests prove each one without Grove code:

- `read_text` for the task file.
- `json_parse` and `json_encode`.
- The string functions of Rhai for the handle and the marker lines.
- `uuid_v4`.
- A module import by path.
- A wrapper that calls the `select` of another module.

### Upgrades

A Rhai upgrade changes one pin. A Taskfile task proves it at the command-line
seam with the engine tests and the hostile classes, and each hostile class keeps
its firing control.

## Requirements

SHALL carries its BCP 14 meaning (RFC 2119, RFC 8174), only in capitals.

### Requirement: Typed boundaries

Ravel SHALL refuse a malformed selection, context or host request with its
location. It SHALL NOT launch from one.

#### Scenario: Unknown field

- **WHEN** `select` returns a selection with an extra field
- **THEN** Ravel exits 3 with `selection_malformed` and the location of the field

#### Scenario: Wrong argument type

- **WHEN** a configuration script calls `ravel::run_harness` with an integer in `args`
- **THEN** Ravel exits 3 with `host_request_invalid`, and the report names the
  field and the line of the script

### Requirement: Script failures with locations

Ravel SHALL report a parse error and an uncaught runtime error with the file,
the line and the column.

#### Scenario: Syntax error in a module

- **WHEN** an imported module has a syntax error
- **THEN** Ravel exits 3 with `config_parse_failed`, and `source` names that
  module

### Requirement: Resource exhaustion

Ravel SHALL end the evaluation at a breach of each bound in the
[budget table](configuration-evaluation.md#evaluation-budgets-and-their-composition). The deadline and the
output bound of one harness run are the exceptions. The script SHALL NOT catch a
breach with `try`.
That holds for a breach in the script itself and for a call-depth, data-size or
variable breach inside the call of a function pointer. A breach of the
operations bound or of the heap bound SHALL end the evaluation, however the
script handles errors.

#### Scenario: Caught budget breach

- **WHEN** a configuration script with `budgets.harnessRuns` of 1 wraps a second harness run
  in `try`
- **THEN** Ravel exits 3 with `harness_budget_exhausted`

#### Scenario: Memory

- **WHEN** a configuration script grows an array of strings without end
- **THEN** Ravel exits 3 with `memory_limit` or `script_limit`, and the Ravel CLI
  survives to report it

#### Scenario: A breach inside a function pointer under `try`

- **WHEN** a configuration script wraps `[1].map(|x| ..)` in `try`, and the closure breaches
  the call depth, a data size or the variable bound
- **THEN** Ravel exits 3 with `script_limit`, and nothing launches

#### Scenario: An ordinary error inside a function pointer under `try`

- **WHEN** a configuration script wraps `[1].map(|x| throw "boom")` in `try`
- **THEN** the catch block runs with the thrown value, and the configuration script goes on

#### Scenario: A breach inside a comparer

- **WHEN** a configuration script recurses past the call depth inside the comparer of `sort`,
  `order`, `order_by` or `dedup`
- **THEN** Ravel exits 3 with `script_limit`, and nothing launches

### Requirement: Migration equivalence

Each translated configuration SHALL satisfy the [frozen comparison rules](#frozen-comparison-rules) for choices, arguments, contexts and refusals.
The comparison SHALL preserve its exclusions and prove each intentional difference.

#### Scenario: The owner-shaped configuration script

- **WHEN** the translation of the owner-shaped configuration script runs in a secondary jj
  workspace for every kind that it lists
- **THEN** each argument vector equals its frozen TypeScript observation, including
  the `--add-dir` grant of the main repository

### Requirement: Request schema 4

Ravel SHALL evaluate only a configuration script that exports `SCHEMA_VERSION`
4. With skill delivery disabled, `request.prompt` SHALL equal
`request.originalPrompt`.

#### Scenario: A schema-3 script

- **WHEN** a configuration script exports `SCHEMA_VERSION` 3, and no settings
  file exists
- **THEN** Ravel exits 3 with `unsupported_version`, and the remedy names
  `originalPrompt`

#### Scenario: Disabled delivery

- **WHEN** a schema-4 script prints the request, and the settings hold no
  `skills` key
- **THEN** `prompt` and `originalPrompt` hold the caller's bytes, and `skills`
  is `()`

## Test seams

The command-line seam of the shared specification carries every requirement
above, with a sandbox home that holds `config.rhai`. The Rhai engine tests and
the hostile classes supplement it, and each hostile class keeps its firing
control. The build without Rhai runs none of these tests.

The tasks `rhai:parity` and `rhai:absent` belong to this module. They run the
comparison of the owner's configuration and the build without Rhai, as the
shared specification's *Test seams* states.

## Out of scope

- Any new feature, such as skill selection, harness routes or `ravel.decide`.
  They are Lua features.
- A compatibility period for TypeScript.
- The port of Grove's helpers, which Linkuistics/grove#24 carries.
- A port of the book checks that run on Bun.
- A regular-expression host function. The string functions of Rhai parse a
  handle and a marker line, and the tests prove it.
