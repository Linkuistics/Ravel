<a id="lua-configuration"></a>

# Lua configuration

This specification describes the Lua configuration contract of Ravel 2.x. It
owns the Lua runtime, the configuration table, routes, harness adapters, the
Lua libraries, modules, value conversion, the Lua worker and the model-chosen
route. The [configuration evaluation specification](configuration-evaluation.md)
owns everything that Lua and Rhai share. That covers entry discovery, the
request, the selection context, host capabilities, harness runs, budgets,
cancellation, notices and refusals. The [Rhai configuration specification](rhai-configuration.md)
keeps the Rhai contract of Ravel 2.0.0, which 2.x does not change.

Four decisions bind this area:

- [The configuration script uses Lua](../adr/the-configuration-script-uses-lua.md).
- [Ravel builds the command line of a supported harness](../adr/ravel-builds-the-command-line-of-a-supported-harness.md).
- [Configuration evaluation precedes the launch](../adr/configuration-evaluation-precedes-the-launch.md).
- [A configuration script asks a model through a harness run](../adr/a-configuration-script-asks-a-model-through-a-harness-run.md).

The [glossary](../../CONTEXT.md) defines the terms. GitHub issue 6 states the
requirements. The survey [Embedding Lua in Ravel](../research/lua-runtime-a.md)
holds the evidence for the runtime, the libraries, the conversion and the
bounds. The [design views](../design/lua-configuration/README.md) draw the
configuration table, route resolution, the conversion, the bounds and the
model-chosen route.

## Problem

Most configuration scripts are small tables. They map a kind to a harness, a
model and an effort. In Rhai, the owner writes each command line by hand. The
model and the effort then appear twice: once as flags, and once as labels.
Issue 5 asks for Lua, "because of its popularity as an extension and
configuration language".

Issue 6 also makes Ravel responsible for skill delivery on each supported
harness. Ravel must then add its own flags to a harness command line. A command
line that the script wrote as strings gives Ravel no safe place for them.

An embedded Lua is not a sandbox. Its default libraries give a script files,
processes and the loading of bytecode. A limit inside the runtime is an
ordinary Lua error, which `pcall` catches. The default value conversion of the
binding loses data in silence.

## Solution

`config.lua` returns one table. Its `kinds` field maps each kind to a route
value. The teaching example is a plain table, and code goes only where a value
needs logic. A route names a harness entry, a provider, a model and an effort.
Ravel's harness adapter for that harness writes the command line. Any other
program takes a command route, with its own program and arguments.

Ravel evaluates the table in a Lua worker. The worker is the configuration
worker of the shared specification, with a Lua engine. It opens a short list
of libraries, loads text only, and counts instructions with a hook from the
first instruction. A breach of the instruction bound or of the heap bound ends
the worker from Rust, so no Lua code runs after it. The kill at the deadline
stops a C function that never yields.

Every value that crosses to the Ravel CLI passes one strict converter of
Ravel's own. It reads every key and never guesses a type. Ravel checks every
field of the table and of every fixed route, and it refuses an unknown field
with its path.

A kind can let a model choose its route. `ravel.decide` asks the model to choose
from a menu of routes that the owner writes. It checks the budget and the time
before the run. Without a fallback, every failure refuses with a remedy.

## Decisions

### Runtime and bindings

| Component | Pin | Role |
|---|---|---|
| PUC Lua | 5.5.1, from `lua-src` `=551.1.1` | The configuration language in the Lua worker |
| `mlua` | `=0.12.3`, features `lua55` and `vendored` | The Rust binding |
| `mlua-sys` | `=0.14.0` | The C interface under `mlua` |

The build compiles the Lua source into `bin/ravel`. A release needs no separate
Lua installation, and the runtime adds no file to the archives. The release
smoke shows this on each target, as the shared specification's *Installed
layout and delivery* states. The Lua build uses unwinding panics, as the rest
of Ravel does.

`mlua-sys` 0.14.0 seeds a Lua 5.5 state with `getrandom` from glibc. glibc added
that symbol in 2.25, so the link fails at Ravel's glibc 2.17 floor. Ravel
supplies a `getrandom` of its own for the GNU/Linux targets. It calls the
`getrandom` system call directly. The release smoke runs a Lua evaluation at
the floor.

The owner chose Lua 5.5.1 on 2026-11-27. The table names the reason against
each rejected candidate.

| Candidate | Reason against it |
|---|---|
| PUC Lua 5.4.9 | Lua.org makes no further 5.4 release. Two bugs listed against 5.5.1 exist since 5.4.0 and 5.0.0, with no 5.4 fix |
| LuaJIT 2.1 | It has no tags to pin. Its count hook does not fire in compiled code. Since July 2026 it accepts syntax that standard Lua rejects |
| Luau 0.748 | It is a dialect of Lua 5.1 with no integers, so it is not standard Lua. It needs C++17 and releases weekly at 0.x |
| `rlua` | It is deprecated in favour of `mlua`, and it wraps `mlua` 0.9 |
| `hlua` | It supports only Lua 5.2, and it has open undefined behaviour on allocation failure |
| `tlua` | It works only inside Tarantool |
| piccolo | It is experimental, with a sparse standard library |
| `luars` | It was created in 2026 and has no record |

Lua 5.5 seeds the length operator on a table with holes, so `#t` can change
from one run to the next. Ravel's converter never reads `#`. A script that
reads `#` on a table with holes gets the behaviour that the Lua manual
describes: any border of the table.

### The configuration table

The entry is a Lua chunk that returns one table, the configuration table. Ravel
runs the chunk once per evaluation, before any other function. That run is the
load phase. The request does not exist in the load phase, so the top level
cannot depend on it.

| Field | Required | Meaning |
|---|---|---|
| `contract` | Yes | The integer 1, the version of this contract. Any other value refuses as `unsupported_version` |
| `version` | Yes | A nonblank string that the owner maintains. The notice reports it |
| `kinds` | Yes | A table from a kind to a route value. It can be empty |
| `otherwise` | No | The route value of a kind that `kinds` does not hold |
| `load_context` | No | A function of the request that returns a selection context or a refusal |
| `applied` | No | The default applied skills of every route, as [skill selection fields](#skill-selection-fields) states |
| `available` | No | The default available skills of every route |
| `bare_names` | No | The default namespaces that answer a bare name |

Each key of `kinds` is a nonempty string. Any other field, a missing required
field, a blank version or a value of the wrong type refuses as
`config_invalid`. The report names the field by its path, such as
`kinds.review`.

`load_context` behaves as the shared specification states for a context
loader. Its result is a selection context with schema version 1. A context
loader that returns `nil` refuses as `context_invalid`.

A later contract can add optional fields to the configuration table and to
the route table. [Skill selection fields](#skill-selection-fields) states the
rule for such a field. An existing field keeps its meaning while `contract`
stays 1.

### Route values

A route value is one of four things:

- A **route table**: a harness route or a command route.
- A **function** of the request and the selection context. It returns a route
  value.
- A **decision**, which `ravel.decide` returns. A model chooses a route from a
  menu.
- A **refusal**, which `ravel.refuse` returns.

Ravel resolves the route value of the requested kind in this order:

1. Ravel takes `kinds[kind]`. When `kinds` does not hold the kind, it takes
   `otherwise`.
2. When neither exists, Ravel refuses as `kind_not_routed`, exit 3. The remedy
   names the kind and the configuration file.
3. Ravel calls a function with the request and the context. It resolves the
   result again, from this step.
4. Ravel runs a decision. It resolves the route that the decision gives, from
   step 3.
5. A refusal refuses as `config_refused`, with the owner's code in
   `configCode`.
6. Ravel merges and checks a route table. It sends the result to the Ravel CLI.

A function that returns `nil` refuses as `selection_abstained`. A function that
raises an error that it does not catch refuses as `selection_threw`. The report
gives the file and the line of the error. A chain of functions has a depth
bound of 16. A deeper chain refuses as `selection_malformed`.

Ravel checks every fixed route value at load, for every kind and for
`otherwise`. A fixed value is a route table, a decision or a refusal that the
configuration table holds directly. A mistake in the route of one kind
therefore refuses each evaluation, whatever kind the caller asks for. Ravel
checks a value that a function returns when the function returns it.

### Route tables

A route table is a harness route or a command route. It holds exactly one of
`harness` and `program`.

A **harness route** names a harness entry that has an adapter:

| Field | Type | Required | Meaning |
|---|---|---|---|
| `harness` | String | Yes | The name of a harness entry in settings. The entry must name an adapter |
| `provider` | String | Yes | The owner's label for the origin of the model. Ravel reports it unchanged |
| `model` | String | Yes | The model. The adapter passes it to the harness |
| `effort` | String | No | The effort. The adapter passes it to the harness |
| `directories` | Array of strings | No | Absolute directories that the harness may use beside the working directory |
| `args` | Array of strings | No | Options for the harness, passed unchanged before the prompt |
| `reason` | String | No | The reason that the notice reports. Ravel writes one when it is absent |

A **command route** names a program, as a Rhai selection does:

| Field | Type | Required | Meaning |
|---|---|---|---|
| `program` | String | Yes | An absolute path, a `PATH` name or a relative path with a separator |
| `args` | Array | Yes | The whole argument vector. Each element is a string, a prompt marker or a joined argument |
| `provider` | String | Yes | The owner's label for the origin of the model |
| `model` | String | Yes | The owner's label for the model |
| `effort` | String | Yes | The owner's label for the effort |
| `reason` | String | No | The reason that the notice reports. Ravel writes one when it is absent |

Strings are nonblank, except that an argument can be empty. No string holds a
NUL. A directory is absolute, and Ravel does not resolve it. Ravel performs no
shell expansion or word splitting.

A **prompt marker** marks a place of a prompt text in a command route. Three
exist:

| Marker | The text at the launch |
|---|---|
| `ravel.prompt` | The prepared prompt. It equals the original prompt with an empty skill selection |
| `ravel.original_prompt` | The original prompt, exactly |
| `ravel.preamble` | The preamble of the skill delivery alone. It is the empty string with an empty skill selection |

The [skill discovery specification](skill-discovery.md#the-prepared-prompt-and-the-markers)
owns the content of each text. As an element of `args`, a marker stands for one
whole argument. Lua's `..` joins it with a string into one argument, such as
`"--query=" .. ravel.prompt`. The result is a **joined argument**. The `..`
operator joins a joined argument again with a string, with a marker or with
another joined argument. When one operand is a marker or a joined argument, an
operand of any other type raises an error that names the type.

A marker can occur in several arguments, and more than once in one argument.
A Rhai selection can build an argument from `request.prompt` or repeat it, so a
command route can do both.

At the launch, the Ravel CLI puts the text of each marker in each of its
places. A command route without a marker delivers no prompt and no skill text.
No prompt body therefore enters a selection, a notice or a log through Ravel.
A script that copies `request.originalPrompt` into an argument puts those
bytes in the notice, so a route uses `ravel.original_prompt` instead. A marker
and a joined argument stand only in the `args` of a command route. Anywhere
else, the converter refuses them with their path.

When a route has no `reason`, Ravel writes one from where the route came from,
such as `kinds.review` or `otherwise`. A route from a function adds the line
that defines the function. A route from a decision adds the deciding model and
the chosen menu entry.

#### Base routes

A route table can list base routes in its list part. A base route is a route
table, often a local value that several kinds share.

**Fragment** (it omits the other kinds, the version fields and the `codex`
base)

```lua
local opus = { harness = "claude", provider = "anthropic", model = "claude-opus-5-5" }

return {
  kinds = {
    design = { opus, effort = "xhigh" },
    impl = { opus, effort = "high" },
  },
}
```

Ravel merges a route table by these rules:

1. Ravel merges each base itself first, by these same rules.
2. Ravel takes every field of every base. Two bases that set the same field
   refuse as `route_conflict`. The report names the field and both bases.
3. A field that the route table writes itself replaces the field of its bases.
4. Ravel checks the merged table as one route table.

The bases have no order, so no order settles a collision. A field that the
route table writes itself does not settle a collision either, because rule 2
refuses before rule 3 applies. The remedy is to remove the field from one base.
Array fields, such as
`args`, follow the same rules: the route's own array replaces the array of its
bases. A base nests at most 8 levels deep. A deeper nesting, or a base that
contains itself, refuses as `route_conflict`.

The owner chose this form on 2026-11-27. A field that a route writes beside its
bases is an explicit replacement, because the author writes both in one table.

### Harness adapters

The [harness entry](configuration-evaluation.md#harness-entries) fixes
the program and adapter. A missing entry or adapter gives
`route_unsupported`, exit 3. A command route keeps its own program and
arguments, even if that program happens to be a supported harness.

The adapter turns a checked route into a description of one launch.
Inspection, preview and execution use the same calculation. It identifies
the program, mode, arguments, prompt channel, requested model and effort,
directory access, and any private files or environment changes.
Only execution creates temporary state. A harness route keeps the same
Lua fields whichever transport the adapter needs.

For a direct launch, put mode options first, then model and effort.
Append directories in order, [delivery options](skill-discovery.md#native-delivery-on-a-supported-harness),
the owner's `args` in order and the interactive prompt last. Omit absent
fields. Where settings or protocol messages carry a field, omit its flag.

Preserve each owner argument verbatim, including empty strings. The
owner must avoid conflicting options. Ravel does no general parsing of
`args`. A detected conflict with the requested behaviour fails explicitly.
A raw command remains available for other combinations.

#### Launch forms

The table gives the required forms. Program names are examples.
The [OpenCode survey](../research/harness-channels-a.md#opencode)
records which parts the experiments reached and what needs a trial.

| Adapter and program | Interactive session | Decision with the question on standard input |
|---|---|---|
| `claude-code` · `claude` | End options with `--`, then one prompt argument | `-p`. Read the answer text on standard output |
| `codex` · `codex` | End options with `--`, then one prompt argument | `exec` with no prompt argument. Read the final message on standard output |
| `opencode` · `opencode` | `mini --standalone` with `--prompt TEXT`, stdin attached to the terminal | `run --standalone --format json` with only the pipe. The adapter joins text fragments of the single completed primary answer in order |

The prompt in the second column is the prepared prompt. Carry it once
as data, including leading dashes or slashes, quotes, Unicode, spaces
and trailing line breaks. Disable command interpretation for that input
where necessary. Do not prepend terminal input, translate a slash command
or append a fixed instruction.

Empty skill selection adds no delivery.
A decision never receives a skill selection. Reject a known unrepresentable
input before sending it. An unexpected loss in transit fails the trial.

#### Model, effort and directories

| Adapter | Model and optional effort | Extra directories |
|---|---|---|
| `claude-code` | `--model MODEL` and `--effort EFFORT` | Repeat `--add-dir DIR` |
| `codex` | `--model MODEL` and `-c model_reasoning_effort=VALUE` with a quoted TOML string | Repeat `--add-dir DIR` |
| `opencode` | `--model provider/model` with `#variant` appended only for an explicit effort. Use the full service-qualified ID, including any further slash in the model | Add literal roots to the session's external-directory permission request. Preserve denials. Attaching a file gives no directory access |

Omitted effort leaves the harness default. The `provider` field remains
an owner label. The harness resolves the model and authenticates. For OpenCode the
`model` field names both the connection and the model. Use a configured
ID, for example `claude-agent/opus` or `openrouter/PROVIDER/MODEL`.
Supply the variant through `effort` alone.

An embedded `#`, missing connection or empty model component refuses
as `route_unsupported`.
A service change leaves the adapter and skill selection intact. Use the
actual model provider in any owner policy that compares providers across
Grove sessions. The adapter name alone cannot distinguish them.

OpenCode signs in through its own connections. Claude Agent needs a
local Claude Code binary signed in to the owner's Claude plan. That
binary makes the model call. OpenCode still controls the session.

Prefer a subscription wherever available to avoid API charges. Select
the ChatGPT login, Claude Agent, the Kimi Code membership or an eligible
Google plan explicitly. Keep direct Claude Code and Codex routes available
even when OpenCode passes its trials. A model on
OpenRouter uses that service's billing.

Check [account conditions](../skill-discovery-design-evidence.md#which-account-pays)
before use. Never infer a plan from the model name, the provider label or
a cost of zero shown by the harness. Ravel reads no login store, estimates no charge
and chooses no substitute account. An owner who needs a spending limit
must set it with the service and check auxiliary calls too.

The [account warnings](configuration-evaluation.md#account-warnings-on-lua-harness-routes)
report possible overrides. OpenCode retains the owner's auxiliary
model choices. Forcing the main model on other requests could change
which service receives data or bills the owner.

For an interactive route with skills, include the
[delivery reads](skill-discovery.md#read-access-and-delegation)
separately. Use the [job's own settings](configuration-evaluation.md#opencode-configuration-of-one-job)
for OpenCode sessions and decisions.

Each directory is one absolute path. Keep commas and spaces literal.
Escape permission patterns and preserve owner and managed restrictions.
Never grant access to a sibling or change the working directory.
Do not silently ignore a path on resume. Check effective access with
relative reads and a denied sibling.

A route that cannot represent a requested value gives
`route_unsupported` with the field, value and a supported alternative.
A harness error or a reported mismatch of an explicit request fails
the run. Never retry under a different model, weaker trust setting or
broader permission. A silent substitution requires a
[real trial](skill-discovery.md#lua-harness-trials) to detect it.

#### Tools in a decision

On Claude Code, Codex and OpenCode, append `ask.args` verbatim after
the mode, model, effort and directory options. Omit delivery options.
Keep the owner's sandbox, managed restrictions and project trust
checks. Ravel neither grants project trust nor approves tool requests.
Deny an action that needs a human answer. The `decision_tools`
warning describes this reliance on the harness sandbox.

Set the harness permissions before using a decision with untrusted
input. The harness can run tools in `request.cwd`, even during a preview.
A task or context document can direct a tool to read, write or run
a command within those permissions. Use a restricted harness profile
or wrapper if the default grants too much access.

If the route cannot preserve a restriction, refuse as `route_unsupported`
before launch. This includes a project plugin that would load before
the required trust check. A run that reports a trust or permission
failure gives `failed`. Tool output cannot select a route. A permitted
tool call leaves the normal answer check in force.

#### OpenCode decisions

Use the [same job boundary](configuration-evaluation.md#decisions-through-an-adapter)
as for the other harnesses. Use a standalone server for this job alone.

The adapter decodes the event stream for a decision. Exclude metadata,
reasoning, tool events and title requests from the answer.
Preserve text boundaries within the answer without trimming
fragments or adding line breaks.
An error, incomplete stream or missing completion fails the run. Multiple
answers, extra prose or malformed answer text cannot select a route.

`ravel.headless_args(route)` remains the argument-only helper for scripts
that call `ravel.run_harness` directly. It returns an array without the
question. On OpenCode the script sees the raw event stream.

If the route needs additional OpenCode directories, arguments alone
cannot express the permission request. In that case the helper gives
`host_request_invalid` and points to `ravel.decide`.
An explicit run never interprets an argument as a
request to decode an answer. All three adapters support `ravel.decide`.

### The request and the context

Every function of the configuration table receives the request as a table. Its
fields carry the JSON names of the shared specification. `load_context` and the
route functions each receive their own copy of the request. A change that
`load_context` makes to its copy therefore does not reach a route function.

| Field | Type | Meaning |
|---|---|---|
| `kind` | String | The caller's kind |
| `originalPrompt` | String | The caller's prompt, unchanged |
| `cwd` | String | The caller's working directory, as data |
| `params` | Table of strings | Each `--param NAME=VALUE` |
| `taskFile` | String or `nil` | The caller's `--task-file`, absolute. Ravel does not read it |
| `taskId` | String or `nil` | The caller's `--task-id` |
| `context` | Data or `nil` | The caller's `--context` document, checked |
| `limits` | Record | The effective bounds, for reading |

The Lua request has no `prompt`, `skills` or `schemaVersion` field. Ravel
places the prompt itself: through the adapter of a harness route, or at the
prompt markers of a command route. The configuration table declares its own
contract version in `contract`.

A **record** is a table that Ravel builds with a fixed set of fields. The
request, `limits`, the result of a read, the result of a harness run, a harness
entry from `ravel.harnesses()` and the result of `ravel.remaining()` are
records. A read of a documented field that is absent gives `nil`. A read of an
undocumented field raises an error that names the record and the field, such as
"request has no field `knd`". The error carries the file and the line of the
read. A record protects its metatable.

Everything that came from JSON is plain **data**: `params`, `context`, the
value of `ravel.read_json` and the value of `ravel.json_parse`.
A read of an absent key of data gives `nil`, as in any Lua table. The selection
context that a function receives is data.

### Refusals and script errors

`ravel.refuse { code = …, message = …, remedy = … }` returns a refusal. The three
fields are required nonblank strings, and no other field is allowed. A refusal
is a route value, so it can stand in `kinds`, in `otherwise` or as the result of
a function.

A refusal launches nothing. Ravel refuses as `config_refused`, exit 3, with the
owner's code in `configCode`.

`error(…)` in a function is a script error, not a refusal. A script error that
no `pcall` catches refuses as `selection_threw` in a route function, and as
`context_loader_failed` in `load_context`. A script error in the load phase
refuses as `config_load_failed`. The report gives the file and the line, and
the message of the error when it is a string.

A syntax error in the entry or in a module refuses as `config_parse_failed`,
with the file, the line and the message of the Lua parser.

### Globals and libraries

The worker opens this set and nothing else:

| Name | What the script gets |
|---|---|
| Base functions | `assert`, `error`, `getmetatable`, `ipairs`, `next`, `pairs`, `pcall`, `rawequal`, `rawget`, `rawlen`, `rawset`, `select`, `setmetatable` without `__gc`, `tonumber`, `tostring`, `type`, `xpcall`, `_G` and `_VERSION` |
| `print` | Writes to the captured configuration stdout |
| `require` | Ravel's module loader, as [modules](#modules) states |
| `string` | The string library without `string.dump` |
| `table`, `math`, `utf8`, `coroutine` | The whole library |
| `ravel` | Ravel's table, as [the ravel table](#the-ravel-table) states |

These names are absent:

| Name | Why it is absent |
|---|---|
| `load`, `loadfile`, `dofile` | A configuration script cannot run text as code, such as the answer of a model. `loadfile` and `dofile` would also read files outside the measured reads |
| `string.dump` | It writes bytecode, and Lua checks no bytecode |
| `io`, `os` | They give files, processes, the environment and `os.exit` |
| `package` | Ravel's `require` replaces it, so no search path and no native module exist |
| `debug` | It removes the instruction hook and reads the internals of any function |
| `collectgarbage` | A configuration has no use for it |
| `warn` | `print` is the one diagnostic channel |

Ravel's `setmetatable` raises an error when the metatable holds a `__gc`
field, which it reads with `rawget`. Lua runs a `__gc` handler with every hook
off, so neither the instruction bound nor the stop flag would reach it. Lua
marks a table for finalisation only when `setmetatable` finds `__gc`. A `__gc`
field that the script adds later therefore marks nothing. Ravel's own records
and markers carry no `__gc` handler in Lua either. The error is an ordinary
error, and no finaliser exists whether or not a `pcall` catches it.

A read of an undefined global raises an error that names it, such as "undefined
global `prnt`". The error carries the file and the line. An assignment to a
global is allowed. Lua 5.5 `global` declarations also work, and they catch a
misspelt declared name when the chunk compiles.

The worker loads every chunk in text mode. A binary chunk refuses as
`config_parse_failed`.

### The ravel table

The `ravel` table holds the host capabilities of the shared specification and
the helpers of this contract. Its functions take positional arguments. A table
argument uses the JSON names of the shared specification, such as `timeoutMs`.

| Function or value | Returns |
|---|---|
| `ravel.read_text(path [, max_bytes])` | A record with `text` and `source` |
| `ravel.read_json(path [, max_bytes])` | A record with `value` (data) and `source` |
| `ravel.json_parse(text)` | Data |
| `ravel.json_encode(value)` | A string in Ravel's canonical JSON |
| `ravel.json_check(value, schema)` | The value, unchanged |
| `ravel.uuid_v4()` | A string |
| `ravel.path_resolve(base, path)`, `ravel.path_parent(path)` | A string |
| `ravel.env(name)` | A string or `nil` |
| `ravel.harnesses()` | An array of records. Each record adds `adapter`, a string or `nil` |
| `ravel.remaining()` | A record with `ms`, `harnessRuns` and `sources` |
| `ravel.run_harness(request)` | A record, the result of the run |
| `ravel.headless_args(route)` | An array of strings |
| `ravel.refuse { … }` | A refusal |
| `ravel.decide { … }` | A decision |
| `ravel.null` | The marker for JSON `null` |
| `ravel.array([table])`, `ravel.object([table])` | The table, marked as an array or as an object |
| `ravel.prompt`, `ravel.original_prompt`, `ravel.preamble` | The prompt markers of a command route |

The host capabilities keep the behaviour, the bounds and the codes of the
shared specification. A data failure raises an error whose value is a table
with `code`, `message` and, where it applies, `name`. `pcall` catches it. A
breach of a bound ends the evaluation, and the script cannot catch it.

A call of `ravel.run_harness` in the load phase ends the evaluation as
`host_request_invalid`. Static inspection runs only the load phase, so it never
spends a harness run. The reads stay available in the load phase, and Ravel
measures them in the phase `load`.

A malformed argument to any function of `ravel` ends the evaluation as
`host_request_invalid`. The report names the function, the field and the line.

### Modules

`require(name)` loads a module from the directory of the entry. The name is one
or more segments joined by dots. Each segment has 1 to 64 ASCII letters,
digits, `_` or `-`. Ravel maps the dots to directory separators and adds
`.lua`, so `require "lib.routes"` loads `lib/routes.lua`. The directory of the
entry is the directory of its real file, after Ravel follows a symlink.

A module is a chunk. Ravel reads it through the Ravel CLI with the file rules of
the entry, and it measures it. The chunk runs once, in the same globals, and
its return value is the value of `require`. A later `require` of the same name
returns that value again. A chunk that returns nothing gives `true`.

These cases end the evaluation as `config_import_failed`, and the script cannot
catch them:

- A name that breaks the rule above.
- A name whose first segment is `ravel`. Ravel reserves it for its own helpers.
- A missing, unreadable or too large file.
- A cycle, such as a module that requires itself through others.
- The 65th module. The bound counts distinct modules, excluding the entry.
- An error in the chunk of the module that the chunk does not catch.

A module can stand in another directory of the owner's own. A symlink inside
the directory of the entry admits it by its real file.

### Conversion at the boundary

Every value that crosses between Lua and the Ravel CLI is JSON data. One
converter applies these rules in both directions. It names the location of each
value that it refuses, such as `result.args[2]` or `kinds.review.directories`.

| Lua value | JSON value |
|---|---|
| `ravel.null` | `null` |
| Boolean | Boolean |
| Integer | Integer |
| Float | Number. NaN and the infinities refuse. A float with no fraction stays a float |
| String | String. A string that is not UTF-8 refuses |
| Table with the keys 1 to n, n at least 1 | Array |
| Table with string keys only, at least one | Object, written in the order of its keys by code point |
| Table with no key, marked or at a typed place | Its type |
| Function, thread, other userdata, `nil` | Refused |

A table refuses in these cases:

- Its keys mix integers and strings, as in `{1, 2, x = 3}`.
- Its integer keys have a hole, as in `{1, nil, 3}`, or the first key is not 1.
- It holds a float key or a key of another type.
- It holds no key, carries no mark and stands at no typed place.
- It contains itself, or it nests deeper than 100 levels.

The converter reads every key of a table. It never reads `#` and never trusts
the order of `pairs`. A refusal therefore happens on every run, and two runs
that hold equal values write equal bytes.

An empty table needs a type. `ravel.array()` and `ravel.object()` mark one.
A typed place gives its own type, such as `args` and `directories`, which are
arrays. A value from JSON keeps its type: `[]` arrives as a table marked as an
array, and `{}` as one marked as an object. A mark on a table that holds keys
must agree with them, or the table refuses.

JSON `null` arrives as `ravel.null`, so arrays and objects keep their shape.
`ravel.null` is true in a condition, as any value but `nil` and `false` is. A
record uses `nil` for an absent optional field, never `ravel.null`.

From JSON, an integer outside the signed 64-bit range becomes a float. A
number with a fraction or an exponent becomes a float.

### Misspelt and invalid fields

Ravel checks the configuration table, every route table, every decision, every
refusal and every table argument of `ravel`. An unknown field refuses with its
path. When a known field of the same table is one or two edits away, the
message names it.

**Example** (the refusal of a misspelt field)

```text
ravel: refused (config_invalid, stage load): kinds.review.efort: unknown field "efort" (did you mean "effort"?)
```

Ravel checks the fields of a table in the order of their names, so the first
refusal is the same on every run. A wrong type names the place and both types,
such as "kinds.review.effort: expected a string, got an integer". A route that
a function returns names the function and the line that defines it.

Three layers catch a misspelt name:

- A read of an undefined global raises an error at once.
- A read of an undocumented field of a record raises an error at once.
- An unknown field of a table that Ravel checks refuses with its path.

A read of an absent key of data gives `nil`, as Lua does everywhere else.

### The Lua worker

The Lua worker is the configuration worker of the shared specification. It
builds one Lua state in this order, before any script code runs:

1. It opens the libraries of [globals and libraries](#globals-and-libraries)
   and never opens `debug`.
2. It installs the global hook, which every coroutine shares.
3. It installs the `ravel` table, `require` and the check on undefined globals.
4. It loads the entry in text mode and runs the load phase.

The worker evaluates the script on one thread with a stack of 64 MiB. These
bounds apply:

| Bound | Value | Breach |
|---|---|---|
| Instructions, counted for the whole evaluation | 100,000,000 | `script_limit`, bound `instructions` |
| Base route nesting | 8 | `route_conflict` |
| Function chain of one route value | 16 | `selection_malformed` |
| Modules | 64 | `config_import_failed` |
| Entry and each module | 1 MiB | `config_unreadable` or `config_import_failed` |
| Nesting of a converted value | 100 | The refusal of the converter |
| Worker heap | 1 GiB | `memory_limit` |

The hook runs every 1,000 instructions. When the count passes the bound, the
hook writes the `script_limit` frame with the file and the line, and the worker
exits. The same counting allocator as the Rhai worker's enforces the heap
bound. Lua allocates through it, so a breach ends the worker before any Lua
handler runs.

No Lua code runs after a breach of either bound. A `pcall`, an `xpcall` and a
`__close` handler therefore cannot catch it. A coroutine that the script
creates shares the global hook, so it counts too. Lua turns every hook off
while a `__gc` handler runs. A configuration therefore has no `__gc` handler,
as [globals and libraries](#globals-and-libraries) states.

The hook also reads the stop flag. The flag is set when the Ravel CLI closes
its end of the private socket, so a cooperative script stops within 1,000
instructions.

A C function that never yields runs to its end, because the hook runs only
between Lua instructions. Examples are `string.find` with a pattern that takes
exponential time, `string.rep` of a huge string and `table.sort` of a huge
table. The kill of the worker at the deadline stops such a call. That is why
the worker is a process.

Lua's own limits raise ordinary errors, such as a stack overflow or "not enough
memory" inside a C function. A script can catch them. The instruction bound, the
heap bound and the deadline still hold.

An embedded Lua is not a sandbox, and the worker is not one either. The worker
has an empty environment, reads no file and launches no process, as the shared
specification states. Ravel trusts the configuration script, because the
owner writes it. The short list of libraries keeps Ravel's own controls in
place: the measured reads, the hook and the boundary of the worker process.

The worker exits after it sends its result, and the Ravel CLI reaps it before
the managed process launches.

### A kind that a model routes

`ravel.decide { … }` returns a decision. A model chooses the route of the kind
from a menu that the owner writes. A decision is a route value.

| Field | Type | Required | Meaning |
|---|---|---|---|
| `ask` | Route table | Yes | The deciding model. It is a harness route |
| `choose` | Table | Yes | The menu: 1 to 16 entries, each from a name to `{ route = …, when = … }` |
| `question` | String | No | The question before the menu |
| `sees` | Array of strings | No | The request fields to include in the question. The default adds none |
| `fallback` | String | No | The name of the menu entry that a failure uses. Without it, a failure refuses |
| `timeoutMs` | Integer | No | The longest deadline of the run, at least 1,000. Without it, the deadline is the time that remains, less the reserve |

A menu name has 1 to 64 lowercase ASCII letters, digits, `_` or `-`. Its
first character is a letter. Each entry has a route table in `route` and a
nonblank description in `when`. The description tells the model when the entry
fits.

`sees` can name `kind`, `cwd`, `params`, `taskId` and `context`. `fallback`
names an entry of the menu.

`ravel.decide` checks its fields when the script calls it. A mistake ends the
evaluation as `host_request_invalid`, as for every function of `ravel`. The
report names the field, such as `choose.quick.route.efort`, and the line of the
call. The script calls a fixed decision in the load phase. Ravel therefore
checks a fixed decision at load, and its mistake refuses every kind. The
decision keeps the checked routes, so a later change to a base table does not
change it.

The deciding model reads one text on standard input, in this order:

1. The question. The default is "Choose the route that fits the caller's task
   best."
2. The menu: each name with its description, in the order of the names.
3. The fields that `sees` names, as one JSON object in Ravel's canonical form.
   Without `sees`, the text leaves out this part.
4. The format of the answer: one JSON object with `choice`, a menu name, and
   `reason`, one sentence.
5. The caller's task, the original prompt, last.

The question omits the routes of the menu. The model chooses by name
and description. `sees` limits only the fields in the question. The
[harness permissions](#tools-in-a-decision) govern access through tools.

A decision runs in these steps:

1. It reads `ravel.remaining()` once. When no harness run remains, the outcome
   is `no_budget`, and Ravel runs no harness.
2. It computes the deadline of the run as `min(timeoutMs, ms − reserve)`.
   `ms` is the time that step 1 read. The reserve is the kill-grace of the
   runner and one second. Without `timeoutMs`, the deadline is `ms − reserve`.
   When the deadline is under 1,000 ms, the outcome is `no_time`, and Ravel
   runs no harness.
3. It requests one [adapted harness run](configuration-evaluation.md#decisions-through-an-adapter)
   for `ask`. The question goes on standard input. No terminal or
   selected skills reach the job.
4. The adapter extracts the answer from standard output. The helper removes
   whitespace at both ends and one Markdown code fence around the whole answer.
5. It parses the answer with `ravel.json_parse` and checks it with
   `ravel.json_check`. The schema allows exactly `choice`, one of the menu
   names, and `reason`, a string.
6. When the check passes, the outcome is `chosen`, and the route of that entry
   is the route of the kind.

The table gives the outcome of each other case:

| Case | Outcome |
|---|---|
| No harness run remains | `no_budget` |
| Too little time remains for a run | `no_time` |
| The run returns `unavailable`. It uses no budget | `unavailable` |
| The run returns `timed_out` | `timed_out` |
| The run returns `signalled` or `output_limit`, or exits with a status other than 0 | `failed` |
| The run reports a trust or permission failure | `failed` |
| The OpenCode event stream contains an error or ends without a completed answer | `failed` |
| The adapter reports multiple answers, or the answer is not one JSON object that passes the check | `invalid_answer` |

With a fallback, every such outcome gives the route of the fallback entry. The
reason of the route names the outcome. Without a fallback, the kind refuses as
`decision_failed`, exit 3. The remedy names the outcome and the setting to
change, such as `budgets.harnessRuns` or `timeoutMs`. No route is chosen in
silence.

When a menu route has its own `reason`, the route keeps it. The notice reports
the outcome in every case.

The harness entry of `ask` needs an adapter, and that adapter must write the
route of `ask`. Otherwise the kind refuses as `route_unsupported`, exit 3,
with or without a fallback. A harness route at the launch refuses in the same
way. Such a refusal reports a mistake in the configuration, not an outcome of
the run. Ravel checks it at step 3, after the budget and the time.

The reserve leaves time for the teardown of a run that reaches its deadline. It
also leaves one second for the answer, the check and the fallback. Work between
the read of step 1 and the run uses part of that second. An example is the
lookup of the program. The reserve is therefore a margin, not a promise that
the fallback applies.

Three events still end the evaluation itself:

- The whole deadline passes, for example in a teardown that lasts beyond the
  reserve.
- A cancellation.
- A harness run whose process group survives its cleanup.

The steps above keep these events rare. The shared specification states each
of them.

The notice lists the run as any harness run. It adds the kind, the outcome and
the chosen name. The question, the caller's task, the answer and the model's
reason reach no notice and no log. The default `budgets.harnessRuns` is 0, so a
decision needs the owner to raise that budget.

A configuration script can still write its own decision with
`ravel.run_harness`, as the decision record on LLM calls states. `ravel.decide`
shares the harness-run budget but requests adapter handling explicitly.

### Inspection of a Lua configuration

The [skill discovery specification](skill-discovery.md#inspection-under-lua)
states the two inspection commands, `ravel inspect-config` and
`ravel preview-session`, and their whole output. This section states the
routing facts that each inspection reports for a Lua configuration.

**Static inspection**, `ravel inspect-config`, reads the settings and runs the load phase. It calls no
function of the configuration table and runs no harness. It reports:

- The entry, its language and its modules, with their digests.
- The reads of the load phase.
- Each harness entry, with its adapter and its availability.
- The budgets and the whole deadline.
- For each kind of `kinds`, in the order of the names, and for `otherwise`: what
  the route value is.

The table gives what static inspection shows for each route value:

| Route value | What static inspection shows |
|---|---|
| Route table | The merged route: harness and adapter, or program. Provider, model, effort, directories, args and reason |
| Function | "computed by the function at FILE:LINE" |
| Decision | The deciding model, the menu with names, descriptions and routes, `sees`, the fallback or "none: refuses", and the cost of one harness run |
| Refusal | The code and the message |

For each decision, show `ask.args` in static inspection. Use
`decision_tools` to warn that the harness can use tools with the
owner's permissions. Include the same warning on the decision in
preview and in the notice. Static inspection cannot establish
effective access.

For a decision, static inspection warns when `budgets.harnessRuns` is 0,
with the code `decision_no_budget`. It also warns when the deadline that
remains after the reserve is under `timeoutMs`, with the code
`decision_short_deadline`.

Static inspection asks the Lua worker for the load phase only. Its evaluate
frame then carries the member `mode` with the value `inspect`. The worker
runs the load phase and checks the configuration table, as a launch does.
Then it describes each route value and stops. It calls no function of the
table, so it receives no request and no context.

Its result frame holds the
inspection document, whose `status` is `inspected`. A launch refuses that
status, because a selection is `selected` or `refused`.

**The evaluated preview**, `ravel preview-session`, evaluates one request and
launches no selected session. It runs every phase with real host calls, harness runs
included. A harness run can use the owner's plan allowance or incur a
charge on the selected service.

The preview reports the reads, the runs
and the route. For a decision, it adds the outcome, the chosen name and the
model's reason. It shows the entry program, the arguments and the prompt channel, with the prompt position marked.
It distinguishes requested model, effort and directories from observations
that require a launch. The skill discovery specification states how the
preview shows the exact prompt.

### Skill selection fields

A route can carry a skill selection: its applied skills, its available skills
and the namespaces that answer a bare name. The
[skill discovery specification](skill-discovery.md#skill-selection-in-a-lua-configuration)
owns what each field means and how Ravel checks it against the skills.

| Field | Type | Meaning |
|---|---|---|
| `applied` | Array of strings | Skill references of the applied skills, in order |
| `available` | Array of strings | Skill references of the available skills |
| `bare_names` | Array of strings | Namespaces whose skills answer a bare name |

A skill reference is a skill identifier, such as `superpowers:brainstorming`,
or a namespace pattern, such as `superpowers:*`.

Each field can stand in the configuration table, in a harness route and in a
command route. These rules hold:

- The field of the configuration table is the default of every route. A
  route's own field replaces it whole, as a field that a route writes beside its
  bases does in [base routes](#base-routes). An empty array is an empty value.
- Base routes merge these fields by the rules of base routes. Two bases that set
  one field refuse as `route_conflict`.
- A route from a function, a decision or a menu entry carries the fields in the
  same way. A refusal carries none.
- The converter checks the form of each element and refuses a repeated element
  in one field, with its path, such as `kinds.design.applied[2]`.
- A field that this Ravel does not know refuses as `config_invalid`. An older
  Ravel therefore never ignores a selection field in silence.
- An optional field leaves `contract` at 1. A change to the meaning of an
  existing field raises `contract`.

The worker sends the skill selection beside the route. The Ravel CLI checks it
after the evaluation, and the adapters read it to build the delivery of each
supported harness.

### Examples

The installation ships three Lua examples beside the Rhai examples:
`static.lua`, `sample.lua` and `llm.lua`. The two examples below show the
table-oriented form and the programmable form. Their names are invented.

**Complete example** (a table-oriented configuration)

`settings.json`:

```json
{
  "harnesses": {
    "claude": { "program": "claude", "adapter": "claude-code" },
    "codex": { "program": "codex", "adapter": "codex" }
  }
}
```

`config.lua`:

```lua
local opus = { harness = "claude", provider = "anthropic", model = "claude-opus-5-5" }
local sonnet = { harness = "claude", provider = "anthropic", model = "claude-sonnet-5-5" }
local reviewer = {
  harness = "codex", provider = "openai", model = "gpt-6.1",
  args = { "--ask-for-approval", "never", "--sandbox", "workspace-write" },
}

return {
  contract = 1,
  version = "2026-11-27",
  kinds = {
    design = { opus, effort = "xhigh" },
    ["review-design"] = { reviewer, effort = "xhigh" },
    impl = { opus, effort = "high" },
    ["review-impl"] = { reviewer, effort = "high" },
    ["release-notes"] = { sonnet, effort = "medium" },
  },
  otherwise = ravel.refuse {
    code = "incomplete_mapping",
    message = "config.lua has no route for this kind",
    remedy = "add the kind to kinds in config.lua",
  },
}
```

For the kind `impl`, the Claude Code adapter builds
`claude --model claude-opus-5-5 --effort high -- <prompt>`.

**Complete example** (a programmable configuration, with the same
`settings.json` and `"budgets": { "harnessRuns": 1 }`)

```lua
local opus = { harness = "claude", provider = "anthropic", model = "claude-opus-5-5" }
local haiku = { harness = "claude", provider = "anthropic", model = "claude-haiku-5-5" }

-- In a secondary jj workspace, .jj/repo is a file that names the store of the
-- main repository. The harness then needs that repository as a directory.
local function main_repository(cwd)
  local ok, found = pcall(ravel.read_text, ravel.path_resolve(cwd, ".jj/repo"))
  if not ok then
    return nil -- a primary workspace, or no jj workspace at all
  end
  local store = ravel.path_resolve(cwd .. "/.jj", (found.text:gsub("%s+$", "")))
  return ravel.path_parent(ravel.path_parent(store))
end

local function with_main_repository(route)
  return function(request)
    local main = main_repository(request.cwd)
    if main == nil then
      return route
    end
    return { route, directories = { main } }
  end
end

return {
  contract = 1,
  version = "2026-11-27",
  kinds = {
    impl = with_main_repository({ opus, effort = "high" }),
    triage = ravel.decide {
      ask = { haiku, effort = "low" },
      choose = {
        quick = { route = { opus, effort = "medium" }, when = "A small change with a clear plan." },
        deep = { route = { opus, effort = "xhigh" }, when = "Design work, or a task with an unclear scope." },
      },
      fallback = "deep",
      timeoutMs = 20000,
    },
  },
}
```

A read of a missing `.jj/repo` raises `source_missing`, which `pcall` catches.
The function then returns the route unchanged. In a secondary workspace, the
route gains the main repository as a directory. The decision `triage` spends
one harness run. When the run fails or the answer is invalid, the kind takes
`deep`.

### From Rhai to Lua

The owner translates a Rhai configuration script by hand. The table records the
correspondence.

| Rhai 2.0 | Lua 2.x |
|---|---|
| `~/.config/ravel/config.rhai` | `~/.config/ravel/config.lua`. Ravel refuses while both exist |
| `export const SCHEMA_VERSION = 4;` | `contract = 1` in the configuration table |
| `export const VERSION = "…";` | `version = "…"` |
| `fn select(request, context)` | `kinds`, with a function where a route needs logic, and `otherwise` |
| `fn load_context(request)` | `load_context = function(request) … end` |
| A selected map with `program` and `args` | A command route, or a harness route that the adapter builds |
| `request.prompt` in `args` | `ravel.prompt` in a command route, joined with `..` where Rhai joined strings with `+`. A harness route places the prompt itself |
| `#{ status: "refused", … }` | `ravel.refuse { … }` |
| `()` for an absent value | `nil` in a record, `ravel.null` in data |
| `ravel::read_text(path)` | `ravel.read_text(path)` |
| `try { … } catch (e) { … }` | `pcall(function() … end)` |
| `import "module" as module;` | `local module = require "module"` |
| `print` and `debug` | `print` |
| `global::TABLE` | A local value of the chunk, which every function of the chunk sees |

### Upgrades

A Lua or `mlua` upgrade changes the pins of [runtime and bindings](#runtime-and-bindings).
A Taskfile task proves it at the command-line seam with the Lua engine tests and
the hostile classes. Each hostile class keeps its firing control. An upgrade to
a new Lua minor line is a change of language for owners, and it needs a
decision of the owner.

Repeat the [upgrade checks](configuration-evaluation.md#upgrades) when
the harness or its output protocol changes. Verbatim `args` let the owner
pass a new independent option without a Ravel release.

## Requirements

SHALL carries its BCP 14 meaning (RFC 2119, RFC 8174), only in capitals.

### Requirement: Table-oriented routing

Ravel SHALL route a kind from a plain configuration table, with no function,
no host call and no harness run.

#### Scenario: A harness route

- **WHEN** `kinds.impl` is `{ opus, effort = "high" }`, and `opus` names a
  harness entry with the adapter `claude-code`
- **THEN** the fake Claude Code receives `--model`, the model, `--effort`,
  `high`, `--` and the prompt, and the notice reports no harness run

#### Scenario: A command route

- **WHEN** a command route lists `ravel.prompt` as its last argument
- **THEN** the fake program receives the prompt there, and the notice shows no
  prompt body

#### Scenario: A joined prompt argument

- **WHEN** skill delivery is enabled, and a command route has
  `args = { "--query=" .. ravel.prompt, ravel.prompt }`
- **THEN** the fake program receives `--query=` and the prepared prompt as one
  argument, and then the prepared prompt again
- **AND** the notice shows `--query=<prompt>` and `<prompt>`, and no prompt body

#### Scenario: An unlisted kind

- **WHEN** the configuration table has no entry for the kind and no `otherwise`
- **THEN** Ravel exits 3 with `kind_not_routed`, and the remedy names the kind

### Requirement: Strict fields

Ravel SHALL refuse an unknown field, a wrong type or a missing required field
of every table that it checks, with its path. It SHALL check every fixed route
at load.

#### Scenario: A misspelt field in another kind

- **WHEN** `kinds.review` holds the field `efort`, and the caller asks for the
  kind `impl`
- **THEN** Ravel exits 3 with `config_invalid`, and the message names
  `kinds.review.efort` and `effort`

#### Scenario: A misspelt request field

- **WHEN** a route function reads `request.knd`
- **THEN** Ravel exits 3 with `selection_threw`, and the report names the field
  and the line

#### Scenario: Colliding bases

- **WHEN** a route lists two bases that both set `model`
- **THEN** Ravel exits 3 with `route_conflict`, and the report names `model`

### Requirement: Strict conversion

Ravel SHALL convert values with the rules of
[conversion at the boundary](#conversion-at-the-boundary). It SHALL NOT drop a
key or guess the type of an empty table.

#### Scenario: A mixed table

- **WHEN** `load_context` returns `facts = { 1, 2, x = 3 }`
- **THEN** Ravel exits 3, and the report names `facts` and its mixed keys

#### Scenario: A hole

- **WHEN** a command route has `args = { "a", nil, "c" }`
- **THEN** Ravel exits 3 with the location of `args`, on every run

#### Scenario: JSON null

- **WHEN** a script reads a JSON file that holds `[1, null, 3]` and returns it
  in `facts`
- **THEN** a route function receives three elements, and the delivered context holds
  `null` in the middle

### Requirement: The libraries of a configuration

The worker SHALL open only the libraries of
[globals and libraries](#globals-and-libraries), and it SHALL load text only.

#### Scenario: Absent libraries

- **WHEN** a script reads `io`, `os`, `debug`, `load` or `package`
- **THEN** each read raises "undefined global", and nothing launches

#### Scenario: Bytecode

- **WHEN** a module file holds a binary chunk
- **THEN** Ravel exits 3 with `config_parse_failed`

### Requirement: Bounds that a script cannot catch

A breach of the instruction bound or of the heap bound SHALL end the
evaluation, whatever the script does. The deadline SHALL stop a C function that
never yields.

#### Scenario: A caught instruction breach

- **WHEN** a script runs an endless loop inside `pcall`
- **THEN** Ravel exits 3 with `script_limit`, bound `instructions`, and the
  report names the line

#### Scenario: A loop in a coroutine

- **WHEN** a script runs an endless loop inside a coroutine that it creates
- **THEN** Ravel exits 3 with `script_limit`

#### Scenario: A loop in a close handler

- **WHEN** a `__close` handler runs an endless loop after an error
- **THEN** Ravel exits 3 with `script_limit`

#### Scenario: A finaliser

- **WHEN** the load phase calls `setmetatable` with a metatable whose `__gc`
  runs an endless loop
- **THEN** Ravel exits 3 with `config_load_failed`, and the report names `__gc`
  and the line

#### Scenario: A finaliser added later

- **WHEN** a script adds an endless `__gc` to a metatable after `setmetatable`,
  drops the table, and then allocates 100 MiB in small strings
- **THEN** no finaliser runs, and Ravel launches the route before the deadline

#### Scenario: Memory inside pcall

- **WHEN** a script grows a string without end inside `pcall`
- **THEN** Ravel exits 3 with `memory_limit`, and the Ravel CLI survives to
  report it

#### Scenario: A pattern that never yields

- **WHEN** a script calls `string.find` with a pattern that takes exponential
  time
- **THEN** Ravel exits 124 with `selection_timeout` within the deadline and its
  teardown bound

### Requirement: Modules from the configuration directory

`require` SHALL load modules only from the directory of the entry, once each.

#### Scenario: A nested module

- **WHEN** the entry requires `lib.routes`, and `lib/routes.lua` returns a table
- **THEN** the entry receives the table, and the notice lists the module with
  its digest

#### Scenario: A cycle

- **WHEN** module `a` requires `b`, and `b` requires `a`, under `pcall`
- **THEN** Ravel exits 3 with `config_import_failed`, and the report names the
  cycle

### Requirement: A kind that a model routes

`ravel.decide` SHALL choose only a route of its menu. It SHALL use its fallback,
or refuse as `decision_failed`, for every outcome other than `chosen`.

#### Scenario: A valid answer

- **WHEN** the fake deciding harness prints `{"choice":"quick","reason":"small"}`
- **THEN** Ravel launches the route of `quick`, the fake harness read the menu
  and the caller's task on standard input, and the notice names `quick`

#### Scenario: An answer outside the menu

- **WHEN** the fake deciding harness prints `{"choice":"other","reason":"x"}`,
  and the decision has the fallback `deep`
- **THEN** Ravel launches the route of `deep`, and the reason names
  `invalid_answer`

#### Scenario: A timeout without a fallback

- **WHEN** the fake deciding harness never exits, and the decision has no
  fallback
- **THEN** Ravel exits 3 with `decision_failed`, the remedy names `timeoutMs`,
  and the process group of the run is gone

#### Scenario: No budget

- **WHEN** `budgets.harnessRuns` is 0, and the decision has the fallback `deep`
- **THEN** Ravel runs no harness, and it launches the route of `deep`

#### Scenario: A tool call during a decision

- **WHEN** the context asks a fake deciding harness to write a test file
- **AND** `ask.args` selects a profile that denies writes and permits one fixture read
- **THEN** each adapter passes the arguments intact during preview and launch
- **AND** the write leaves no file and receives no approval
- **AND** a reported permission failure gives `failed` and follows the fallback rule
- **AND** in a separate run, the permitted read succeeds. A choice in its output cannot replace the final answer
- **AND** with project trust denied, a project plugin leaves no execution marker

#### Scenario: Omitted optional fields

- **WHEN** a decision sets neither `sees` nor `timeoutMs`, the whole deadline is
  10,000 ms, the decision has the fallback `deep`, and the fake deciding harness
  never exits
- **THEN** the fake harness read no request field other than the caller's task,
  and the run ends as `timed_out`
- **AND** Ravel launches the route of `deep` before the whole deadline passes

#### Scenario: A short deadline with time to spare

- **WHEN** a decision has `timeoutMs = 1000`, the whole deadline is 30,000 ms,
  the decision has the fallback `deep`, and the fake deciding harness never
  exits
- **THEN** Ravel runs the harness, the run ends as `timed_out`, and the reason
  of the route of `deep` names `timed_out`, not `no_time`

#### Scenario: Too little time

- **WHEN** the whole deadline is 5,000 ms, which is under the reserve, and the
  decision has the fallback `deep`
- **THEN** Ravel runs no harness, and the reason of the route of `deep` names
  `no_time`

### Requirement: Adapters build the command line

Each adapter SHALL write the parts of [harness adapters](#harness-adapters) in
their order. The prompt SHALL never be read as an option.

#### Scenario: Directories before a prompt

- **WHEN** a Claude Code route has two directories, and the first character of
  the prompt is a dash
- **THEN** the fake Claude Code receives two `--add-dir` options, then `--`, then
  the prompt as one argument

#### Scenario: One decision on each adapter

- **WHEN** the same decision runs on each of the three entries
- **THEN** one noninteractive job receives the exact question, with no
  skill delivery or terminal. A single valid answer selects the same
  menu entry on every route, including when a protocol splits its text.
  A second answer or stray prose gives `invalid_answer`. A failed job
  gives no choice from its output

#### Scenario: A route cannot preserve the request

- **WHEN** an adapter cannot encode a literal directory or a requested
  effort, even with a fallback in the decision
- **THEN** `route_unsupported` names the field and remedy before the
  program runs. An unsupported helper call follows
  [the argument-only rule](#opencode-decisions)

#### Scenario: The program changes a requested value

- **WHEN** the selected account cannot use the model, a saved preference
  changes the effort or a fork drops a directory
- **THEN** if the harness reports the error or the adapter observes
  the mismatch, the job fails. A silent change fails the trial even
  on exit 0. Missing evidence leaves the claim open

## Test seams

Run the public CLI with three substitute programs and a prompt-only command
on a private `PATH`. Record arguments, streams, environment, protocol
messages and readable files. Compare with inspection and preview.

Include two directories with a comma and spaces. Test a prompt that opens
with a dash or slash. Test an unavailable sign-in, failed setup,
timeout and interruption.
Check the program identity, charges, process group and cleanup in each
mode. Exercise direct runs separately to detect accidental adaptation.

The Lua engine tests supplement this seam. They cover the converter, the
merge of base routes and the field checks. The hostile classes run the
instruction, heap, coroutine, close-handler, finaliser and pattern cases, each
with a firing control. Each test also runs the same script with a harmless
amount, and that script launches its route.

A firing control is a test that fails when a change removes its safeguard. The
Taskfile task `test:lua-bounds:mutants` removes each safeguard in a scratch
copy of the sources, such as the global hook replaced by a hook on one thread.
Then it runs the test that names the class, and that test must fail. The safeguard of a
finaliser that a script adds after `setmetatable` is Lua's own rule, so no
source change removes it. Its test proves instead that the collector freed the
table, so the finaliser had its chance and did not run.

The comparison of the owner's configuration and the build without Rhai are
the seams of the shared specification. The [real trials](skill-discovery.md#lua-harness-trials)
check the vendor behaviour separately.

## Out of scope

- The layout of the inspection commands. The skill discovery specification
  states it.
- A sandbox inside the Lua runtime. The process boundary is the only boundary.
- Named option tables for a harness. A route passes options in `args`.
- An adapter for a harness outside the supported harnesses. Such a program
  takes a command route.
- Vendor output parsing in Lua. A decision reads the adapter's answer only.
- `os.time`, `os.date` and `os.clock`. No requirement asks for the time.
- LuaJIT, Luau and Lua 5.4.
- A precedence between `config.lua` and `config.rhai`. Ravel refuses while both
  exist.
