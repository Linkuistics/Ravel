<a id="configuration-evaluation"></a>

# Configuration evaluation

This specification describes how Ravel 2.x evaluates a configuration script
before a launch. It owns the rules that the Lua and Rhai configuration
languages share. These rules cover entry discovery, the language registry,
requests, the selection context, selections, settings and host capabilities.
They also cover the evaluation bounds, cancellation, notices and delivery.

The [Lua configuration specification](lua-configuration.md) owns the Lua
contract, the primary language of 2.x. The
[Rhai configuration specification](rhai-configuration.md) keeps the Rhai
contract of Ravel 2.0.0, which 2.x does not change. The
[session execution specification](session-execution.md) owns the managed launch
and result contract. The [completion specification](result-job-completion.md)
owns detailed settlement and native-entry requirements.

The [skill discovery specification](skill-discovery.md) owns skills: the skill form, the skill selection of a Lua script and the directory delivery of a Rhai script.
It defines the request fields `originalPrompt`, `prompt` and `skills`, and the settings key `skills`.

Four decisions bind this area:

- [The configuration script uses Lua](../adr/the-configuration-script-uses-lua.md).
- [Configuration evaluation precedes the launch](../adr/configuration-evaluation-precedes-the-launch.md).
- [A configuration script asks a model through a harness run](../adr/a-configuration-script-asks-a-model-through-a-harness-run.md).
- [Ravel builds the command line of a supported harness](../adr/ravel-builds-the-command-line-of-a-supported-harness.md).

The decision that [the launched child is a job](../adr/the-launched-child-is-a-job.md)
governs each harness run.

The [glossary](../../CONTEXT.md) defines the terms. GitHub issues 2 and 6 state
the requirements. The [Lua design views](../design/lua-configuration/README.md)
draw the language registry, the configuration table and the bounds. The
[Rhai design views](../design/rhai-configuration/README.md) draw the processes,
the evaluation sequence and the paths that stop an evaluation.

## Problem

Ravel 2.x reads a configuration script in two languages. Lua is the primary
language. Rhai keeps its 2.0.0 behaviour for owners who have not moved to Lua.
Both languages need the same authority, the same host capabilities and the
same bounds. A later major removes Rhai, and that removal must not reach the
code that both languages use.

Owners also want a configuration script to ask a model a question, for example to classify a
task before it chooses a route. A 1.x script needed its own process or network code for that work. Ravel controlled neither its deadline nor its cleanup. The owner signs in to Claude Code and Codex with a
subscription. A subscription sign-in is not an API key that another program can
send.

## Solution

The configuration script is a Lua chunk or a Rhai module. Ravel evaluates it in
a configuration worker, which is Ravel's own binary in an internal role. The
worker only computes. One language registry names each configuration language,
its default entry, its extensions and its worker role.

The worker has an empty environment. It reads no file and launches no process. Ravel
trusts the configuration script, so a configuration script can still receive a credential through a
host capability, as [credentials](#credentials) states.

The configuration script asks the Ravel CLI for each host capability: measured reads,
discovery and harness runs. The Ravel CLI performs each one and returns data.
It runs a harness that the owner names in settings through the runner, as a job
with a result channel of its own. The data helpers run in the worker.

An LLM call uses a noninteractive harness run and the harness's own
sign-in. Ravel holds no model credential and opens no network connection.
In an explicit run, the script supplies the arguments and reads the
output or result. In a [Lua decision](#decisions-through-an-adapter),
the host adapter builds the arguments and extracts the answer.
The decision helper checks the choice.

The outcome of a host call is data that the script interprets. A harness run
that Ravel stops at its own deadline or at its output bound is such an outcome.
A breach of any other bound ends the evaluation. The script cannot catch that
breach, with `try` in Rhai or with `pcall` in Lua.

The Ravel CLI kills
the worker at the deadline or on cancellation. It stops the host work in
progress, and nothing launches. On the path to a launch, each host call ends
before the worker sends its result. The Ravel CLI reaps the worker before the
managed process launches.

The caller supplies the request and interprets the result. The script selects the command, and Ravel supervises it.

## Decisions

### Versions and toolchain

| Component | Pin | Role |
|---|---|---|
| Rust | 1.99.1, edition 2024 | The workspace floor and the toolchain file. It is the newest stable release at design time |
| Tokio | 1, a current-thread runtime | The asynchronous runtime of the evaluation phase |

The Lua and Rhai specifications pin their runtimes. The owner chose the newest
stable Rust as the floor, and a later release may raise it through the upgrade
checks.

Ravel has no LLM client library. Rig, reqwest and rustls are not dependencies,
because a [harness run](#llm-calls-through-a-harness) makes each LLM call.

### Configuration entry and discovery

The default directory is `$HOME/.config/ravel`, and `HOME` must be absolute.
`--config PATH` names another entry, relative to the caller's working
directory. It wins over project and personal entries. The environment
cannot select a replacement script.

Personal discovery uses the [language registry](#the-configuration-languages).
Lua has the default entry `config.lua` and the extension `.lua`. Rhai has the
default entry `config.rhai` and the extension `.rhai`. The retired TypeScript
format names `policy.ts` and six extensions, which refuse with a remedy.

| Entry state | Result |
|---|---|
| Only `config.lua` exists | Ravel evaluates it as Lua |
| Only `config.rhai` exists | Ravel evaluates it as Rhai, exactly as 2.0.0 does |
| Both `config.lua` and `config.rhai` exist | `config_conflict`, exit 3. Ravel opens neither file. The remedy asks the owner to remove one, or to pass `--config` |
| Neither exists, and `policy.ts` exists | `config_format_retired`, exit 3. The remedy names `config.lua` and the book's chapter 4, "Write a configuration script" |
| None of the three exists | `config_missing`, exit 3. The message names `config.lua` |
| `--config` names a `.lua` file | Ravel evaluates it as Lua |
| `--config` names a `.rhai` file | Ravel evaluates it as Rhai |
| `--config` names a `.ts`, `.mts`, `.cts`, `.js`, `.mjs` or `.cjs` file | `config_format_retired`, exit 3 |
| `--config` names any other file | `config_unreadable`, exit 3. The remedy asks for a `.lua` or a `.rhai` file |

The table gives entry results before project discovery. If both default
scripts exist, `inspect-config` reports the entry conflict first.
`start-session` and `preview-session` still check settings under the
2.0 rules and check caller inputs before reporting that conflict.
For example, a version 2 `skills` object then gives `settings_invalid`,
exit 2. Neither script runs.

For Lua, the
optional `trustedProjectRoots` array in the personal settings names physical
absolute directories without `..`. The default is empty. Walk from the
physical working directory to the filesystem root, across repository
boundaries. For each `.ravel` directory, check that its parent equals or
lies below a listed root before looking inside it.

The first untrusted `.ravel` stops inspection, preview and launch before
script evaluation, even if the directory is empty, a nearer directory
is trusted or the caller gave `--config`. The refusal names the path
and the personal setting that controls trust. An absent `.ravel` has no
effect.

The nearest `.ravel/config.lua` replaces the complete personal Lua
script, including its routes, model choices, skill fields, functions and
version. It can supply the only script when no personal entry exists. The personal language conflict still refuses.
A personal Rhai entry keeps its own discovery rules.

An explicit `--config` skips project script selection. A Lua launch still
[discovers project skills](skill-discovery.md#project-skills). Project
settings files have no authority. Trust includes all descendant checkouts
and allows them to select commands and run harnesses. Use a root only
when you trust everyone who can change that tree.

For project discovery, `.ravel` and `skills` must be real directories and
`config.lua` a regular file. Only absence continues the search. A link,
an unreadable path or the wrong type refuses as `config_unreadable`.
A selected script that fails to load refuses the launch.

The owner chose the refusal for both files on 2026-11-26. Ravel checks both
default files before it reads either, so it never evaluates the wrong script in
silence. An explicit `--config` names one file, so it never conflicts.

`policy.rhai` is not a default-path alias. An explicit entry may have any
basename with a registered extension, including `policy.rhai`. The `policy.ts`
probe only produces a retired-format refusal. It never selects an entry.

The entry must canonicalise to a readable regular UTF-8 file of at most 1 MiB.
For personal and explicit entries Ravel admits a symlink by its real file. Modules then resolve from the
directory of that real file. Settings stay at `$HOME/.config/ravel/settings.json`,
also with `--config`.

Each language states how a script loads its modules. The Ravel CLI reads each
module with the file rules of the entry, and each module loads once per
evaluation. A failed load refuses as `config_import_failed`. Ravel measures the
entry and every module. The routing notice lists each with its canonical name,
its byte count and its SHA-256.

### The configuration languages

One language registry in the Ravel CLI names every configuration format. It is
the only place outside a language's module that names that language. Each
entry has these parts:

| Part | Meaning |
|---|---|
| Name | `lua`, `rhai` or `typescript` |
| Status | Evaluated or retired |
| Default entry | The basename in `$HOME/.config/ravel`, such as `config.lua` |
| Extensions | The extensions that `--config` accepts for the format |
| Worker role | For an evaluated language, the internal role that runs its engine |
| Remedy | For a retired format, the remedy of `config_format_retired` |

Entry discovery, the conflict rule, the choice of a worker role, the handshake
and the notice read the registry. No other code of the Ravel CLI names a
language.

A language module owns its engine, its value converter, its module loader, its
engine limits and the names of its host functions. It reaches the host
capabilities only through the protocol of the configuration worker. The host
capabilities, the budgets, the harness runs, the harness adapters, the judge
and the runner know no language.

| Format | Status in 2.x | Build |
|---|---|---|
| Lua | Evaluated | Always |
| Rhai | Evaluated | Only with the build feature `rhai`, which is on by default |
| TypeScript | Retired since 2.0.0 | Always |

A build without the feature `rhai` has no Rhai entry in its registry, so
`config.rhai` is an ordinary file there. The check of the build without Rhai
runs the Lua tests at the command-line seam.

A later major removes Rhai in two moves. First, it removes the Rhai module.
That module is the Rhai source, its tests, its examples and its Taskfile tasks.
It is also the build feature with its dependency pin, the notice entry and the
Rhai configuration specification. Second, it changes the Rhai entry of the registry
to a retired format, whose remedy names `config.lua`.

A check lists every file under `launcher/` outside the Rhai module that
names Rhai. Only the registry, documentation and changelog may appear.
The positive control
of the check is the Rhai module itself. The task `rhai:isolation` runs the
check, and `task check` runs it too.

The file `scripts/rhai-module.paths` lists the launcher paths of the module. Five shared
manifests hold lines of the module beside shared lines: `Cargo.toml`,
`crates/ravel/Cargo.toml`, `about.toml`, `Taskfile.yml` and
`.config/nextest.toml`. In these files, each line of the module lies between a
`# rhai-module: begin` mark and a `# rhai-module: end` mark. The later major
removes each region with its two marks. `Cargo.lock` names Rhai only in the
package entries of the Rhai crates and in the dependency entries that name
them. Cargo writes those lines from the manifests, so the removal regenerates
the lock.

Each language has a nextest profile, `<language>-worker` in
`.config/nextest.toml`, that selects the tests of its worker. The campaign of
`task test:native-linux` runs each such profile as one step of its own. The
shared launcher scripts for release, smoke and campaign name no language.
A language module puts its own cases in files that a name pattern selects.

The 2.0 to 2.1 upgrade rehearsal belongs to the Rhai module. Each scenario
tests the old configuration. When retiring `release:upgrade` and
`scripts/release-upgrade.py`, remove the scenario argument and branches
that invoke it from `scripts/release-fresh.sh`. Keep the fresh installation
check and its verification of the installed product.

The launcher scan cannot check files in other components. The root
`check:release-payload` and the launcher's `release:fresh` both use
[`skills/scripts/check-release-payload.py`](../../../skills/scripts/check-release-payload.py).
Its Rhai cases run the static and sample policies from
[`looper/assets/ravel-policy`](../../../looper/assets/ravel-policy/).
The root check also removes `examples/static.rhai` to test detection
of a missing policy file. When removing Rhai, replace these cases with
checks of the remaining examples, including the missing-file test.
Update the Looper policy checks and the upgrade and release instructions
at the same time.

### Request, context and selection

`kind` is an open nonempty caller token. Ravel derives no kind or identity from a task file or filename.
`taskId` is optional nonempty UTF-8 of at most 1,024 bytes.
`taskFile` is optional and becomes an absolute UTF-8 path relative to the caller's working directory.
It need not exist, and Ravel does not read it automatically.

The prompt requires exactly one of `--prompt` and `--prompt-file`.
Ravel preserves its UTF-8 bytes, including empty text and newlines, in `originalPrompt`.
The prompt bound is 1 MiB, although platform argument limits can refuse less.
A prompt file resolves against the caller's working directory. Ravel never reads a prompt from terminal stdin.

With skill delivery disabled, the prompt to deliver holds the same bytes as `originalPrompt`, and Ravel adds no instructions.
With delivery enabled, it is the [prepared prompt](skill-discovery.md#the-prepared-prompt).
A Rhai script reads it as `request.prompt`. A Lua script never reads it, because Ravel builds it after the skill selection and places it, as the Lua specification states.

Each repeatable `--param NAME=VALUE` supplies caller data.
A name must be nonempty, contain no `=` and occur once. The value is the exact text after the first `=`.
All names and values together have a bound of 65,536 UTF-8 bytes.

The request is data with the fields below. An optional field that the caller
did not supply is absent. Each language specification states how its scripts
see an absent field.

| Field | Type | Meaning |
|---|---|---|
| `schemaVersion` | The integer 4 | Rhai only. The version of the Rhai request shape |
| `kind` | String | The caller's kind |
| `originalPrompt` | String | The caller's prompt, unchanged |
| `prompt` | String | Rhai only. The prompt to deliver |
| `cwd` | String | The caller's working directory, as data |
| `params` | Map of strings | Each `--param NAME=VALUE` |
| `taskFile` | String, optional | The caller's `--task-file`, absolute. Ravel does not read it |
| `taskId` | String, optional | The caller's `--task-id` |
| `context` | Object, optional | The caller's `--context` document, checked |
| `skills` | Object, optional | Rhai only. The resolved skill directories, absent with delivery disabled. The skill discovery specification defines the object |
| `limits` | Object | The effective bounds, for reading |

`limits` holds `selectionMs`, `contextBytes`, `sourceBytes`, `sources`,
`messageBytes`, `diagnosticsBytes` and `harnessRuns`. A configuration script
cannot raise any of them. Fields keep their documented JSON names in both
languages, so a value converts to JSON unchanged.

The selection step is the part of a script that chooses the route: a route
value in Lua, `select` in Rhai. A context loader is `load_context` in either
language.

The selection context uses schema version 1 and the checks below. Without a
context loader, the selection step receives the caller's context with its
measurement, or no context. With a context loader, the selection step receives
what the loader returns, with the measured sources attached. A loader that
returns no value refuses as `context_invalid`. One that returns a refusal
refuses as `config_refused`, and the selection step does not run.

A selection context is a JSON object with these fields:

| Field | Shape |
|---|---|
| `schemaVersion` | Required integer 1 |
| `summary` | Optional string |
| `acceptanceCriteria` | Optional array of strings |
| `facts` | Optional object |
| `assessments` | Optional object whose values contain only required `by` and `value` fields. `by` is nonblank text, and `value` is JSON data |
| `sources` | Optional array of at most 256 source records |

A source record has a nonblank `name` and at least one of `sha256` or `version`. `sha256` has 64 lowercase hexadecimal digits. `version` is nonblank text, and optional `bytes` is a nonnegative integer.

A source record has no other field. Unknown or executable context fields refuse. The caller and loader cannot supply `measured`.

Ravel attaches that list from its own reads, with the caller's document first. Attribution is data and supplies no execution authority or authentication. The delivered JSON encoding must fit the context budget.

Ravel never truncates the delivered context.

The worker sends the Ravel CLI one selection document. It has one of three
forms:

| Form | Fields | Languages |
|---|---|---|
| Command | `status: "selected"`, `program`, `args`, `provider`, `model`, `effort` and `reason` | Lua and Rhai |
| Harness | `status: "selected"`, `harness`, `provider`, `model`, `effort`, `directories`, `args` and `reason` | Lua |
| Refused | `status: "refused"`, `code`, `message` and `remedy` | Lua and Rhai |

All listed fields are required, and no unknown field is present. The strings
are nonblank, except that an argument can be empty. `program` and every
argument must contain no NUL. The judge accepts from each language only the
forms of its specification, so a Rhai selection in the harness form refuses as
`selection_malformed`.

In the command form, `args` is an array of UTF-8 strings. In a Lua selection,
an element can also be `{"ravelPrompt": true}`, where the Ravel CLI puts the
prompt to deliver at the launch. Ravel performs no shell expansion or word
splitting. A shell runs only when the script selects one.

In a Lua selection, an element can also be `{"ravelJoin": PARTS}`, the joined
argument of the Lua specification. PARTS is an array of at least two parts. Each part is a
string or `{"ravelPrompt": true}`, and at least one part is
`{"ravelPrompt": true}`. The Ravel CLI writes the parts in their order as one
argument. Both forms can occur in more than one element.

In the harness form, `harness` names a harness entry that has an adapter.
`effort` is a string or `null`. `directories` is an array of absolute paths, and
`args` is an array of strings. The Ravel CLI builds the program and the
arguments with the adapter of the entry, as the Lua specification states.

Absolute paths, relative paths with separators and `PATH` names resolve in the caller's execution context. The labels are owner text, and Ravel assigns them no provider integration. A refusal launches nothing and carries the owner's code as `configCode`.

A selection step that returns no value refuses as `selection_abstained`. An
uncaught error refuses as `selection_threw`, with the file and the line. Ravel
never substitutes another route.

### Values at the boundary

Every value that crosses between a script and the Ravel CLI is JSON data. Each
language converts with one converter of its own, in both directions. The
converter names the location of each value that it refuses, such as
`result.args[2]`. Arrays and objects nest at most 100 levels. From JSON, an
integer outside the signed 64-bit range becomes a float. The Lua and Rhai
specifications give the table of each converter.

### The configuration worker

The Ravel CLI launches the worker when it re-executes its own binary in an
internal role. The language registry names the role of each language. On Linux
the Ravel CLI executes the running image itself. On macOS it executes the
canonical path that it resolved when it launched. In both cases the worker
reports the build identity of its binary. The Ravel CLI refuses another
identity as `worker_identity_mismatch`, and a worker that cannot launch as
`worker_missing`.

The worker gets a private mode-0700 empty
directory, null stdin, an empty environment and the private socket at fd 3. It
inherits no other descriptor. The internal role accepts no command-line input,
and without the expected socket and handshake it exits with status 2. It cannot
launch a process or read a file, so it offers no bypass of selection.

The private socket carries length-prefixed JSON frames, separately from stdout
and stderr. The handshake checks protocol 1, package version, build identity
and the version of the language runtime before evaluation. A Rhai worker
reports `rhaiVersion`, as in 2.0.0. A Lua worker reports `language`,
`luaVersion` and `mluaVersion`. The build identity hashes the Rust sources of
Ravel and its runner, the crate manifest, build script and Cargo lockfile.

It pairs the supervisor and worker builds. It does not authenticate the installation against its owner. The Ravel CLI drains and bounds worker stdout and stderr concurrently.

Neither stream can supply a selection or an opaque result.

Admission follows the [worker teardown contract](result-job-completion.md#worker-teardown-before-admission), including failure precedence and diagnostic retention.

The worker evaluates the script on one thread with a stack of 64 MiB. Each
language specification lists its engine limits. A counting allocator in the
worker enforces the heap bound of 1 GiB for both languages. It counts every
live byte of the worker process. When an allocation would pass the bound, the
worker reports `memory_limit` and exits.

The worker exits after it sends its result. The Ravel CLI reaps it and removes
its private directory before the managed process launches.

### The bridge between the script and the CLI

A host function is a blocking call in the worker. It sends one request to the
Ravel CLI over the private socket and waits for the reply. The script therefore
sees only synchronous calls. It conducts several interactions in sequence, and it
keeps any message history itself.

The Ravel CLI serves the socket from a Tokio current-thread runtime that exists
only for the evaluation phase. While a host call runs, the runtime keeps
watching the deadline, the cancellation latch, the health of the worker and the
output bounds. A long read or harness run therefore never blocks the work that
stops it.

The runtime thread makes no filesystem call. A reader thread of the Ravel CLI
does the filesystem work of the host functions. That work is the reads of the
entry, of each module and of each measured source. It also includes the program
lookups of discovery and of a harness run. The Ravel CLI reads the entry after it
launches the worker, so the whole deadline covers every read.

The runtime waits for the reply of the reader as it waits for any host call. The
reader is not a blocking task of the runtime, because Tokio cannot stop a running
blocking task, and its shutdown waits for one.

The runtime spawns no blocking task. Its shutdown therefore never waits for
work that Tokio cannot stop.

Only one host call runs at a time, because the script is synchronous. The
worker sends its result only after the reply to its last host call. A message
from the worker while a host call is in progress breaks the protocol, and the
evaluation refuses as `worker_failed`. On the path to a launch, no host call is
therefore in progress. The runtime shuts down with all of its tasks finished
before the managed process launches.

Each message from the worker is at most `messageBytes`, 1 MiB, except a
delivered context, which has the context budget. A reply from the Ravel CLI has
the bound of its capability.

#### Frame bounds

A frame is a four-byte length and that many bytes of JSON. One constant bounds
every frame that the Ravel CLI sends and the worker reads. The largest such
frames are the evaluate frame and the reply to a harness run.

The evaluate frame carries the entry source and the request, with both prompts
and `skills`. It also carries the caller's context twice: in `request.context`,
and as the delivered context in `selectContext`. Its bound comes from the
public bounds at the largest JSON escape. A control character escapes to six
bytes. A parameter adds at most six bytes of quotes and separators, beside the
escape of its name and value.

```text
6 × (entry 1 MiB + original prompt 1 MiB + prepared prompt 1 MiB + task ID 1,024 bytes)
+ 12 × parameters 65,536 bytes
+ 2 × context budget maximum 8 MiB
+ descriptor 1 MiB
+ envelope 1 MiB
= 38,541,312 bytes
```

The reply to a harness run holds three strings of at most 1 MiB each, escaped
six-fold. One more message bound covers the rest of the map. That is 19 MiB. The
frame bound is the larger value, 38,541,312 bytes.

Every request within the public bounds therefore fits. Only an exceptionally
long kind, working directory or task-file path can pass the bound, because
Ravel does not bound those three values itself. Before it sends the evaluate
frame, the Ravel CLI compares the encoded frame with the frame bound. A larger
frame refuses as `malformed_input`, stage `cli`, exit 2. The refusal names the
encoded size and the largest members of the request.

Ravel then stops and reaps the worker, and it evaluates nothing. A frame over
the bound is never a `protocol_error` or a `worker_failed`.

The worker checks each of its own messages against `messageBytes` before it
sends it. A script result over that bound refuses as `message_too_large`,
exit 3. A selection that carries the prepared prompt in `args` uses part of
that bound. The argument limit of the platform can refuse a smaller selection
when the program launches.

The frame bound is a conservative sum, not the encoded size of one request.
Its envelope allowance of 1 MiB is much larger than the other members of an
ordinary request. With delivery enabled, the prepared prompt contains the
original prompt. With delivery disabled, no descriptor exists. The two prompts
and the descriptor therefore cannot all fill their allowances.

A request at every public bound thus encodes to less than the frame bound. A
bound that is one byte lower still admits that request. Such a control cannot
show whether the check runs.

Three tests cover the bound and its check:

1. At the command-line seam, a request at every public bound, with the largest
   escape, fits and evaluates.
2. The check compares the encoded frame with a limit that it receives as an
   argument. A unit test encodes a known evaluate frame. The frame passes at a
   limit equal to its encoded size, and it refuses at a limit one byte lower.
   The test also shows that the production limit is 38,541,312 bytes.
3. At the command-line seam, a request fills the public bounds. A long kind
   takes its encoded frame over the frame bound. The request refuses as
   `malformed_input` before evaluation. A removed check gives another failure
   or an evaluation, so this test also detects that removal.

The argument limit of the platform bounds the kind and the task-file path. The
platform does not bound the working directory at these sizes. On macOS and on
GNU/Linux, Ravel can read a working directory of 600,000 bytes. A deep working
directory can therefore pass the frame bound on each release platform.

Test 3 runs where the argument limit admits a long enough kind. A variant of
test 3 takes the frame over the bound with a deep working directory, and it runs
on each release platform. The
[design evidence](../skill-discovery-design-evidence.md#frame-bound-platforms)
records the measurements and each platform where test 3 cannot run.

No test needs a public flag that changes the frame bound. A selection over the
message bound refuses as `message_too_large`.

A stop does not wait for a read in progress. The Ravel CLI abandons the read and
its reply, and nothing launches after the stop. The reader thread keeps the
descriptor of that read, and it closes it when the call returns or the Ravel CLI
exits.

The Ravel CLI creates the thread with INT, TERM and HUP blocked, as it creates
the readers of the worker output. The thread can outlive the stop through the
finalisation of the Ravel CLI, and it must not take a signal there. Ravel opens
every descriptor close-on-exec, so no harness run inherits one. These rules
bound the waiting of Ravel. As in the [native-entry contract](result-job-completion.md#checked-native-entry-transitions),
they are no real-time guarantee against a stall in the kernel.

The kernel can hold a filesystem call without interruption, as with a read from
a stalled network filesystem. Such a call can then delay the exit of the Ravel
CLI. The refusal and its report are already written at that time.

### Host capabilities

Lua names each host function `ravel.NAME`, and Rhai `ravel::NAME`. The table
uses the bare name. Each language specification states the phases in which a
function is available.

| Function | Returns | Data failure | Ends the evaluation |
|---|---|---|---|
| `read_text(path)`, `read_text(path, max_bytes)` | An object with `text` and `source` | `source_missing`, `source_not_regular`, `source_unreadable` or `source_not_utf8` | `source_too_large`, `too_many_sources` |
| `read_json(path)`, `read_json(path, max_bytes)` | An object with `value` and `source` | As `read_text`, and `source_invalid_json` | As `read_text` |
| `json_parse(text)` | A value | `json_invalid` | Nothing |
| `json_encode(value)` | A string | `json_unencodable` | Nothing |
| `json_check(value, schema)` | The value, unchanged | `json_mismatch`, `schema_invalid` or `json_unencodable` | Nothing |
| `uuid_v4()` | A string | Nothing | Nothing |
| `path_resolve(base, path)` | A string | `path_not_absolute` | Nothing |
| `path_parent(path)` | A string | `path_not_absolute` | Nothing |
| `env(name)` | A string, or no value | `env_not_granted` or `env_not_utf8` | Nothing |
| `harnesses()` | An array of objects | Nothing | Nothing |
| `remaining()` | An object | Nothing | Nothing |
| `run_harness(request)` | A result object | A `status` other than `exited` | A budget, the whole deadline, cancellation, `host_request_invalid`, `harness_cleanup_failed` |

A data failure is an error value with `code`, `message` and, where it applies,
`name`. A Rhai script catches it with `try`, and a Lua script with `pcall`. A
malformed request to any host function ends the evaluation as
`host_request_invalid`. Its location names the function, the field and the line
in the script.

#### Measured reads

A read resolves a relative path against `request.cwd`. It reads a regular UTF-8
file once. It opens the file without blocking, so a FIFO cannot hold
the read. It checks that the open file is a regular file, and it reads at most
one byte beyond its bound.

A read returns the content with a source record: the canonical `name`, the
`bytes` that it read and their `sha256`. `max_bytes` defaults to `sourceBytes`
and may rise to `contextBytes`. The bound of 256 sources counts the caller's
context document and every read in the evaluation.

A read counts once the file
gave its bytes, whether or not they decode. A file that is not UTF-8, is not JSON or
nests too deep is therefore a source, and a script cannot retry it without
limit. A read that finds no file to read is no source.

`read_json` returns a value that nests at most 100 levels, the bound of the
conversion rule. A deeper file is a data failure, `source_invalid_json`. Its
message names the first level past the bound.

Reads that `load_context` makes enter the `measured` list of the delivered
context. The caller's document comes first, when there is one. Ravel
also measures the reads that the selection step and the top level make, and the notice
lists every read with its phase. A breach of a read
bound refuses even if the script catches the error. The shipped samples read a choice file with `read_text`.
#### Data helpers

`json_parse` parses strict JSON. `json_encode` writes the canonical form of
Ravel:

- It writes no whitespace.
- It writes object members in ascending order of their keys, by code point.
- It writes `\"`, `\\`, `\b`, `\f`, `\n`, `\r` and `\t` in strings. It
  writes each other character below U+0020 as `\u00xx`, with lowercase
  hexadecimal digits. It writes every remaining character as UTF-8.
- It writes integers in decimal, and finite floats in the shortest form that
  reads back exactly, such as `1.5`, `1.0`, `1e-7` and `1e+21`. A float keeps
  its type when `json_parse` reads it back.

Equal values therefore give equal bytes. For a string that the language can hold,
`json_encode` writes the bytes that `JSON.stringify` writes. A caller that needs
a fixed member order, such as the provider receipt of Grove, therefore joins
members that `json_encode` wrote.

A value that has no JSON form throws `json_unencodable`, and its message names
the location, such as `value.args[2]`. A text that is not strict JSON throws
`json_invalid`. Strict JSON has no trailing comma, comment, single-quoted
string, `NaN` or text after the value. `json_parse` reads an integer outside
the signed 64-bit range as a float. It throws `json_invalid` for a value that
nests deeper than 100 levels, the bound of the conversion rule.

`json_check` checks a value against a JSON Schema in the subset below. It
returns the value unchanged when the value matches. A script checks the answer
of an [LLM call](#llm-calls-through-a-harness) with it, after `json_parse`. A
schema checks shape only, and the script decides what the value means.

| Keyword | Accepted value |
|---|---|
| `type` | One of `object`, `array`, `string`, `number`, `integer`, `boolean` and `null`, or an array of them |
| `properties` | A map from a name to a schema |
| `required` | An array of property names |
| `additionalProperties` | A boolean |
| `items` | A schema |
| `enum` | An array of strings, numbers, booleans or nulls |
| `title`, `description` | Strings. The check ignores them |

Any other keyword, or a nesting deeper than 32 levels, throws `schema_invalid`.
The root schema is level 1, and each member of `properties` and each `items`
schema is one level more. The message names the keyword or the schema that
breaks the rule, such as `schema.properties.a.format`.

A keyword applies to the kinds of value that it describes. `required`,
`properties` and `additionalProperties` say nothing about an array, and `items`
says nothing about an object. A number with no fraction is an `integer`, so
`3.0` matches.

A value that does not match throws `json_mismatch`. Its message
gives the location in the style of the conversion table, such as
`value.items[1].name`. The location can include property names from the value,
but the message omits property values.

The check converts the value by the conversion rule. A value with no JSON form
throws `json_unencodable`, as in `json_encode`.

The data helpers run in the worker and send no message. `json_encode` may write
any string that the language can hold, which is more than one message of the worker
holds.

`uuid_v4` returns a random version 4 UUID in lowercase hexadecimal. It takes its
randomness from the operating system.

`path_resolve` and `path_parent` are lexical, and they read no file.
`path_resolve` joins a relative path to an absolute base. It then removes `.` and
empty segments, and it applies each `..` to the segment before it, never above
`/`. An absolute path replaces the base. `path_parent` removes the trailing
slashes and the last segment, and the parent of `/` is `/`.

For absolute inputs,
both follow the rules of the `path.resolve` and `path.dirname` of Node, which
the migration of the owner's configuration script needs. That includes the cases where
`dirname` does not normalise: the parent of `/a//b` is `/a/`, the parent of
`/a/./b` is `/a/.`, and the parent of `//a` is `//`. A relative `base` or a
relative `path_parent` argument throws `path_not_absolute`, whatever the other
argument is.

`env` returns the caller's value of a readable name, or `()` when that name is
unset. The readable names are `HOME`, `PATH`, `TMPDIR`, `LANG`, `LC_*` and the
names that `configEnv` or `--config-env` grant. Any other name throws
`env_not_granted`, whether or not the caller has set it, and the message never
holds a value. A value that is not UTF-8 throws `env_not_utf8`, because Ravel passes
only UTF-8 to a script. The worker itself has no environment.
#### Discovery

`harnesses()` returns one map for each harness entry, in name order. Each map
has `name`, `program`, `available`, `resolved`, `reason` and `capabilities`.
Ravel resolves the program as it resolves a selected program, and it runs
nothing.

`reason` is `not_found` or `not_executable` when `available` is false.
`resolved` is the path that the lookup found, and `()` when `available` is
false. `reason` is `()` when `available` is true. `capabilities` repeats the
labels of the owner, and Ravel gives them no meaning. An owner can label the
models that a harness offers there, such as `model:sonnet`.

`remaining()` returns `ms`, `harnessRuns` and `sources`: what the evaluation
still has. `ms` is the time to the whole deadline, and `harnessRuns` is the
budget less the runs that the runner launched. `sources` is the bound of
256 less the caller's document and every read that arrived.

Discovery uses no
network and runs no harness. It reports availability, never a recommendation. A
harness offers no model list that Ravel can read without a run, so Ravel lists
only the labels that the owner writes.

A Lua script also reads `adapter` in each entry: the name of its harness
adapter, or no value. A Rhai script reads the fields of 2.0.0 only.

#### Harness runs

`run_harness(request)` runs a harness that settings name, through the
runner, and returns what happened. It never evaluates a configuration script.

| Field | Type | Required | Meaning |
|---|---|---|---|
| `harness` | String | Yes | The name of a harness entry in settings |
| `args` | Array of strings | Yes | The arguments after the program of the entry. No string holds a NUL |
| `stdin` | String | No | Text for standard input. Without it, standard input is at end of file |
| `timeoutMs` | Integer | No | The deadline of this run. Ravel lowers it to the time that remains |

The entry names the program. For an explicit run the script supplies
the entire argument vector and places the prompt in an argument or
in `stdin`. Lua can use `ravel.headless_args` to build that vector.

A harness run has these properties:

- It runs noninteractively, in a new POSIX session, with no controlling
  terminal.
- Its working directory is `request.cwd`.
- It receives the environment of a managed process. That is the caller's
  environment with the same scrub.
- It receives `RAVEL_EXIT_FILE` for a fresh result channel of its own, and the
  marker `RAVEL_CONFIG_RUN`.
- Under Rhai it receives `RAVEL_SKILL_DIRECTORIES` under the
  [directory contract](skill-discovery.md#ravel_skill_directories).
  Under Lua it receives neither skill variable. No selection exists yet.
- Ravel does not confine it, as
  [Ravel does not confine a session](../adr/ravel-does-not-confine-a-session.md)
  records. The script selects the sandbox of the harness through `args`. An
  example is `--sandbox read-only` for an LLM call through `codex exec`.

The runner supervises the run as a job, and its process group is the scope of
cleanup. A value sent on its channel triggers the escalation of a managed
process. At the deadline of the run or on cancellation, the Ravel CLI asks the
runner to stop it. The runner escalates from TERM to KILL. Each output stream
has a bound of 1 MiB, and Ravel stops the run at the first byte beyond it.

| Field | Meaning |
|---|---|
| `status` | `exited`, `signalled`, `timed_out`, `output_limit` or `unavailable` |
| `exitCode` | An integer, or `()` |
| `signal` | A signal name such as `SIGTERM`, or `()` |
| `stdout`, `stderr` | The captured text. Invalid UTF-8 shows as U+FFFD |
| `result` | The value that the run sent with `end-session`, or `()` |
| `elapsedMs` | An integer |
| `error` | `()`, or `#{ code, message }` when `status` is `unavailable` |

`unavailable` has the codes `unknown_harness`, `harness_not_found`,
`harness_not_executable` and `harness_launch_failed`. Those runs use no budget.
A run whose process group survives cleanup, or whose reap fails, ends the
evaluation as `harness_cleanup_failed`, exit 5. For an explicit run only the script
interprets output, exit status and `result`. A session
identifier that a harness prints reaches the script only in that output.

#### LLM calls through a harness

An LLM call is a harness run whose program asks a model one question and prints
the answer. The owner names a harness, such as Claude Code or Codex, in a
harness entry. For an explicit run the script
supplies the noninteractive arguments. It can use `ravel.headless_args`
for argument-only routes. A [Lua decision](#decisions-through-an-adapter)
selects the adapter's full launch and answer handling instead.

The rules of [harness runs](#harness-runs) apply unchanged. They cover the
budget, the deadlines, the output bounds, the environment and the stop.

The harness owns authentication. Ravel leaves credentials in the
[caller's environment](#credentials). For [Claude Agent](https://opencode.ai/docs/claude-agent)
the local [Claude Code binary](https://code.claude.com/docs/en/legal-and-compliance#authentication-and-credential-use)
handles its own login and makes the request. See the
[account comparison](../skill-discovery-design-evidence.md#which-account-pays).

For an explicit run the script owns the exchange.

- It builds the prompt, and it puts the prompt into an argument or into `stdin`.
- It chooses the model, the effort and the tools with the flags of the harness.
- It reads the answer from `stdout`, or from `result` when the harness sends the
  answer with `end-session`.
- It parses a JSON answer with `json_parse`, and it checks the shape with
  `json_check`.
- It reads a failure, such as a refusal or a rate limit, from the exit status
  and the output. It decides whether to try again or to try another harness.

The installed releases at design time were Claude Code 2.1.310 and Codex CLI
0.164.0. The facts below come from their documentation and their `--help`
output. The book gives the recipes, and the smoke tasks prove them.

| Fact | Claude Code | Codex |
|---|---|---|
| A noninteractive run | `claude -p` prints the answer and exits | `codex exec` prints the final message on `stdout` |
| JSON output | `--output-format json` writes one document. The answer is in `result`, beside `usage` and `total_cost_usd` | `--json` writes JSON Lines events. `turn.completed` carries `usage` |
| Structured output | `--json-schema` takes the schema as text. The value is in `structured_output`, which is absent when the run ends without valid structured output | `--output-schema` takes the path of a schema file |
| The sign-in | `--bare` never reads the sign-in, so a call through a subscription omits it | `codex exec` uses the saved sign-in by default |

The sources are [Run Claude Code programmatically](https://code.claude.com/docs/en/headless)
and [Codex non-interactive mode](https://learn.chatgpt.com/docs/non-interactive-mode).

A script cannot write a file. A Codex call with structured output therefore
names a schema file that the owner keeps. The script reads the same file with
`read_json`.

It then checks the answer against the schema that Codex
received. A harness run can read a schema file beside the configuration script.

Ravel reports no usage and counts no token for an LLM call. The usage that a
harness prints reaches only the script, and a configuration script that wants it in the
diagnostics prints it. The harness-run budget, the deadline of the run and the
whole deadline bound the work instead. A subscription also has rate limits of
its own, which Ravel cannot see.

The prompt and the answer stay out of the notices and logs of Ravel, as all
output of a harness run does. The notice lists the run with its harness, its
status and its elapsed time. A script that copies an answer into the context
that `load_context` returns, or into its own output, publishes the answer
there. The notice reports the delivered context.

#### Decisions through an adapter

For [`ravel.decide`](lua-configuration.md#a-kind-that-a-model-routes) the
worker requests one headless run by entry and checked route values. The
request distinguishes an adapted decision from a script's explicit
`run_harness`. The latter always runs the given arguments unchanged.
No argument spelling requests adaptation. The host verifies the entry
and derives the adapter from settings. A worker cannot supply another
executable, environment, plugin, client or result path.

The [adapter](lua-configuration.md#harness-adapters) owns the program's
arguments, session settings and answer format. Launch the configured
program as the direct child of the managed job. Only a decision passes
the captured output to the adapter for decoding. The host returns the
result to the worker through the existing private exchange. An OpenCode
decision needs no interactive client or long-lived server.

Apply the [decision tool policy](lua-configuration.md#tools-in-a-decision)
in `request.cwd`, also during an evaluated preview. Pass the arguments
of `ask`. A permission that needs an answer gets no approval from Ravel.
Check project trust before loading project code. A later layer of
OpenCode settings cannot undo an earlier plugin load.

One run spends one budget unit on launch. Resolve the entry and check
executability before charging it. The deadline and cancellation cover
setup, communication and shutdown.

Bound each harness output stream before decoding and each returned
stream at the existing limit. Extra protocol traffic can exhaust the
limit. Return `output_limit` even if
the captured prefix looks like an answer. Preserve the run's other failure
outcomes, including cleanup precedence. Only the adapter decodes vendor
messages. Only the Lua decision checks the answer against the menu.

#### OpenCode configuration of one job

For an adapted OpenCode job that needs generated settings, set
`OPENCODE_CONFIG_CONTENT` and the reserved marker
`RAVEL_OPENCODE_JOB=1` together. Only that job receives the pair.
Put the job's plugin and permission requests in this layer alone.
Preserve other plugins, trust checks and restrictions across the merge.
A decision receives no delivery plugin or grant to read skills.

Ordinary descendants can inherit both names. On entry to Ravel, remove
the marked pair from the environment used for evaluation, including
granted reads. Remove it before building the environment of **every**
managed process and harness run. This includes nested command routes,
Rhai jobs and explicit runs. An adapted child builds its own layer
after removal. Leave the parent unchanged.

Preserve an unmarked `OPENCODE_CONFIG_CONTENT` from the caller. If a
job needs that slot, refuse as `route_unsupported` before launch.
Name the variable and suggest moving the owner's settings to the
harness configuration. Never print its contents.

A job without a generated layer adds neither name.
The marker distinguishes inherited settings within Ravel. It cannot
isolate arbitrary programs outside Ravel.

### Credentials

Ravel opens no login store and reads no key value for authentication.
Each harness finds its own sign-in or key. Reuse the user's existing
login on both interactive and decision routes. Ravel never creates
a login store, asks for passwords or logs the user out. Only a missing
or expired login calls for sign-in through the harness. An inaccessible
store or an unverified connection does not establish expiry.

Ravel trusts the configuration script, because the owner writes it. The credential rules
therefore do not defend against the configuration script. They keep Ravel itself from holding
or passing on a credential, as the terms of the harnesses require. The data
that a configuration script reads stays untrusted, such as a context document, a file or the
answer of a model. That is why neither language can run text as code.

A harness run receives the environment of a managed process. That is the
caller's environment with the same scrub. A run therefore has the owner's
`HOME`, and with it the sign-in store of the harness. A run also receives an
API key that is in the caller's environment, such as `ANTHROPIC_API_KEY`, as any
other caller variable. Ravel does not scrub it, because a harness may
authenticate with it.

#### Account warnings on Lua harness routes

Preserve the inherited environment for authentication. Report possible
overrides without reading values or granting the script access.
The same rule covers a decision and an interactive harness route,
including a route without skills.

| Adapter | Names to check for presence, even when empty |
|---|---|
| Claude Code | `ANTHROPIC_API_KEY`, `ANTHROPIC_AUTH_TOKEN`, `CLAUDE_CODE_OAUTH_TOKEN`, `CLAUDE_CODE_USE_BEDROCK`, `CLAUDE_CODE_USE_VERTEX`, `CLAUDE_CODE_USE_FOUNDRY` |
| Codex | `OPENAI_API_KEY`, `CODEX_API_KEY` |
| OpenCode | Both rows above, plus `OPENROUTER_API_KEY`, `GEMINI_API_KEY`, `GOOGLE_API_KEY` and `KIMI_API_KEY` |

Show `accountWarnings` for each known harness route in static inspection.
In preview and the Lua notice include them for each adapted run and
the selected harness route.
In JSON this is an array of objects with `code` and `names`. List only
present names in byte order, once each. Use the same codes in text.

- If any listed name is present, include `credential_override` with
  those names. Advise the owner to check the intended login and remove
  unintended overrides from the calling environment.
- For OpenCode always include `service_selection` with an empty list.
  The adapter leaves auxiliary model settings unchanged. A title,
  summary or child request can send task data to another service and
  incur a charge. Check the allowed services and spending limits before use.

An empty list proves nothing about a login, wrapper, saved setting or
charge. These warnings describe the environment of this invocation.
Static inspection can warn before any use. A preview that calls a
model can already spend usage before the report appears.

#### Sandbox home for real harness runs

Ravel reads its settings from `$HOME/.config/ravel` and has no override. A
harness run receives the caller's `HOME`. A smoke task or a skill trial
therefore cannot run in the owner's `HOME` without writing the owner's
settings.

Each such run uses a sandbox home with its own settings and configuration
script. For Claude Code and Codex the sandbox reuses only the
sign-in store listed below. Keep harness configuration separate.

| Harness | The one linked path in the sandbox home | State that the sandbox home owns |
|---|---|---|
| Claude Code on macOS | `Library/Keychains`, the login keychain that Claude Code finds through `HOME` | `.claude` and `.claude.json` |
| Claude Code on Linux | `.claude/.credentials.json`, the sign-in file | The rest of `.claude`, and `.claude.json` |
| Codex | `.codex/auth.json`. Each run sets `CODEX_HOME` to the sandbox `.codex` | The configuration, hooks, agents, plugins and skills of the sandbox `.codex` |

A link to the whole `.codex` or `.claude` tree is not permitted. It exposes the
real configuration, hooks, plugins and skills. A configuration write in the
sandbox would also change the real files.

The Claude Code rows hold for the default locations only. Claude Code reads
`CLAUDE_CONFIG_DIR` in place of `$HOME/.claude`. That variable also moves the
sign-in. The sign-in file and the macOS Keychain entry then belong to that
directory. `CLAUDE_SECURESTORAGE_CONFIG_DIR` moves only the sign-in store, the
file and the Keychain entry, and leaves the configuration directory in place.

Three more variables add Claude Code plugin locations:
`CLAUDE_CODE_PLUGIN_CACHE_DIR`, `CLAUDE_CODE_PLUGIN_DIRS` and
`CLAUDE_CODE_PLUGIN_SEED_DIR`. Ravel scrubs none of these five names from the
environment of a managed process or a harness run.

A Claude Code run refuses before the harness launches when its inherited
environment holds one of the five names, also with an empty value. An inherited
value can expose a real configuration, plugin tree or sign-in store that no
link check sees. The remedy is to launch the run without that variable. No
launch of the harness precedes this check, including the version probe.

The run does not remove such a variable. After a removal, the linked default
sign-in can belong to another account. The run also does not set
`CLAUDE_CONFIG_DIR` to the sandbox, because that value moves the sign-in away
from the linked path.

Before the harness launches, each run lists every link in the sandbox home. The
list holds only the path of the table for that harness. The run records the
effective configuration directory of the harness. For Claude Code, that is the
sandbox `.claude`. The sign-in check of a real Claude Code run compares it with
the `configDirectory` that `claude auth status` reports.

For Codex, the effective configuration directory is the sandbox `.codex`. The
run refuses an inherited `CODEX_HOME` that points into the real home before the
harness launches. The test uses the physical path, so an alias of the real home
also refuses. An empty value selects the default in the real home and refuses
too. The run replaces an inherited value outside the real home with the sandbox
`.codex` and reports the replacement.

After each launch, the run checks that each linked path is still the same link.

A Claude Code sign-in with a claude.ai account also downloads the skills of
that account into the sandbox `.claude/skills/synced`. These skills are
platform-managed residue, not a native copy from the real home. A trial records
them with the other skills that the session lists.

Each wrapper that builds a sandbox home has isolation controls with fake
harnesses. An inherited `CLAUDE_CONFIG_DIR` that names a decoy real directory
must refuse before the fake harness launches. `CLAUDE_SECURESTORAGE_CONFIG_DIR`
and each plugin-location variable must refuse in the same way. So must an
inherited `CODEX_HOME` in the real home. `task harness:smoke:test` runs these
controls for the smoke tasks, in a fake real home. Actual trials rely on the
sandbox only after these controls pass.

A harness can replace the sign-in link with a file when it refreshes a token.
The run then fails. Its remedy is to sign in again in the real home, because
the real store can hold a revoked token.

The smoke tasks `task harness:smoke:claude` and `task harness:smoke:codex` use
this technique. The task reads no sign-in, because the harness opens its own
store. The task also removes the API keys from the environment, so the call
proves the sign-in.

For OpenCode, use **no links** to the real home.
Use an isolated workspace, home and configuration, data, state and cache
directories. Check effective roots before even a version probe. Reject
inherited overrides that lead outside them, including aliases. Recheck
afterwards.

Use the harness's own sign-in inside that environment or
an owner-authorised credential supplied directly to the harness. Remove
unrelated credentials. A missing or expired sign-in leaves the trial open.

| Harness | Account and isolation check |
|---|---|
| OpenCode | Give the standalone server private home and XDG roots. Use a separate harness login in the sandbox for each approved service. Include Claude Code's own sign-in and settings roots when Claude Agent launches it. Detect inherited key or cloud overrides and check the account used by secondary requests. |

The [OpenCode survey](../research/harness-channels-a.md#directories-and-cleanup)
describes what moves with the home. Repeat with decoy homes, denied trust, a
conflicting saved preference and an ordinary session alongside the trial.
No trial may import a real project, hook tree or database to make login
work. Preserve managed restrictions. Remove only owned temporary state,
after the job has stopped, including on interruption and partial setup.

The credential boundary covers the caller variables that `env` serves. It
is not a filesystem sandbox. A measured read is not limited by path, so a
configuration script that reads a file that holds a credential receives the credential.

The
sign-in file of a harness, such as `~/.codex/auth.json`, can be such a file. On
Linux, the
environment file of a process under `/proc` can hold a credential. That includes
the file of the Ravel CLI itself, which performs the read.

Ravel accepts this exposure, because it trusts the configuration script. A list of refused
paths would not remove the exposure in any case, because the other files and
processes of the same user stay readable. A harness run that prints
its environment also returns a credential of the caller's environment to the
script in its output.

### Settings and environment grants

Settings remain at `$HOME/.config/ravel/settings.json`, including with an explicit `--config` entry. A missing settings file selects defaults. Without an absolute `HOME`, an explicit entry uses defaults.

A settings file must be a readable regular JSON object. Both languages accept `timeoutMs`, `contextBytes`, `configEnv`, `harnesses`, `budgets` and `skills`. Lua also accepts `trustedProjectRoots`. Unknown keys refuse as `settings_invalid`, exit 2.

A member name that repeats in any object of the file refuses the same way. The [skill discovery specification](skill-discovery.md#settings) owns the `skills` object.

No key opens a persistent store. Flags override the timeout and context bounds. `--config-env` adds names to `configEnv`, with duplicates counted once.

Ravel 2.0.0 refuses `--policy-env` as an unknown option and `policyEnv` as an unknown settings key. Neither is an alias.

`configEnv` is an array of environment names. A grant must be nonempty UTF-8 and contain no `=`. Names in `LD_*`, `DYLD_*`, `RAVEL_*` and `HARNESS_DISPATCH_*` are reserved and refuse as `excluded_grant`, exit 2.

Other malformed grants refuse as `malformed_input`, exit 2. Bun and Node variables are ordinary grantable names after runtime removal. Grants let `env` read caller values through the Ravel CLI.

They do not populate the configuration worker's empty environment. Diagnostics report grant names and presence, never values. The six exact controls scrubbed for a managed launch are a separate rule in the session spec.

### Harness entries

The `settings.json` key `harnesses` is a map from a name to an entry. A name has
1 to 64 lowercase letters, digits and dashes. Its first character is a letter or
a digit. An unknown field refuses as `settings_invalid`.

| Field | Type | Meaning |
|---|---|---|
| `program` | String | Required and nonempty. An absolute path, a `PATH` name or a relative path with a separator. Ravel resolves it as it resolves a selected program |
| `capabilities` | Array of nonempty strings | Optional labels that discovery repeats |
| `adapter` | String | Optional. A Lua harness route requires one of `claude-code`, `codex`, or `opencode`. Rhai sees only the 2.0 fields |

A settings problem names its place in the file, such as
`harnesses.claude.program` or `budgets.harnessRuns`, as the `location` of the
refusal.

#### Replace a Gemini CLI entry

Settings validation checks every entry before evaluation, including unused
entries. An unknown adapter gives `settings_invalid`, exit 2. For
`gemini-cli`, the error names `settings.json`, `harnesses.NAME.adapter` and
the removed value. Its remedy tells the owner to remove the unused entry or
choose a new program and adapter together. Inspection, preview and launch
report the same error. Ravel launches no worker or program and creates no result channel.

For OpenCode, keep the entry name if desired, set `program` to `opencode`
or the owner's wrapper, and set `adapter` to `opencode`. Review each
Lua route and decision that names the entry. Select a verified account and
the full service and model ID. Replace the old prompt and directory
options with the [route fields](lua-configuration.md#harness-adapters).
Remove old extension arguments and home overrides.

Check sign-in, workspace
trust and the new delivery in isolation. Check the route with `inspect-config`
before an evaluated preview, which can spend usage. Preserve shared Google
data. Ravel neither migrates extensions nor rewrites the owner's files.

An entry name, executable, provider or model can still contain `gemini`.
The old program can appear in a Rhai selection, an explicit harness run
or a Lua command route. The owner changes the command and arguments.
Ravel assigns those strings no special meaning. A missing executable
keeps its ordinary failure. The removed adapter was never part of Rhai 2.0.

### Evaluation budgets and their composition

| Bound | Default | Source and range | Breach |
|---|---|---|---|
| Whole evaluation | 30,000 ms | `timeoutMs` or `--timeout-ms`, from 1,000 to 600,000 | `selection_timeout`, exit 124 |
| One harness run | The time that remains | The `timeoutMs` of the run, lowered to the time that remains | The run ends as `timed_out` |
| Delivered context | 262,144 bytes | `contextBytes` or `--context-bytes`, from 1 to 8,388,608 | `context_too_large`, exit 3 |
| One measured read | The smaller of 65,536 bytes and the context budget | `max_bytes`, up to the context budget | `source_too_large`, exit 3 |
| Measured sources | 256 | Fixed | `too_many_sources`, exit 3 |
| Worker messages | 1,048,576 bytes | Fixed | `message_too_large`, exit 3 |
| Configuration diagnostics | 262,144 bytes | Fixed | `output_limit`, exit 3 |
| Harness runs | 0 | `budgets.harnessRuns`, from 0 to 16 | `harness_budget_exhausted`, exit 3 |
| Harness output | 1,048,576 bytes for each stream | Fixed | The run ends as `output_limit` |
| Host calls at one time | 1 | Fixed by the synchronous script | None |
| Engine limits and worker heap | As in each language specification | Fixed | `script_limit` or `memory_limit`, exit 3 |

The bounds compose by these rules:

- Every budget belongs to one evaluation, which is one `start-session`. A nested
  session in a managed process has budgets of its own.
- The whole deadline runs from the launch of the worker to the judged result. It
  covers the load of the entry and its modules, the context loader, the
  selection step and every host call.
- The deadline of a harness run is the smaller of its `timeoutMs` and the time
  that remains. When the whole deadline passes during a run, the evaluation
  ends, not only the run.
- The deadline and the output bound of a harness run belong to that run. When
  Ravel stops a run at one of them, `run_harness` returns `timed_out` or
  `output_limit`, and the script goes on. A breach of any other bound in the
  table ends the evaluation, and the script cannot catch it.
- The run status `output_limit` is data. The refusal `output_limit`, exit 3, is
  the breach of the diagnostics bound.
- A harness run uses one run when the runner launches it. An LLM call is a
  harness run, so it uses one run too.
- A run with no run left ends the evaluation before the runner launches it. The
  script cannot catch it, because the worker hears nothing more.
- Teardown after the deadline or a cancellation adds at most the kill-grace of
  the runner and one second. It does not wait for a read in progress.
- Only the owner sets the harness-run budget, in settings. Callers get no new
  flag. A script can read its budgets but cannot raise one.

### Cancellation and deadlines

An INT, TERM or HUP during the evaluation, or the end of the whole deadline,
stops the evaluation in this order:

1. The Ravel CLI records the first cause. A later cause does not repeat the
   stop.
2.

It abandons a read in progress, and it does not wait for it.
3. It asks the runner to stop a harness run in progress. The runner escalates
   from TERM to KILL, clears the group and reaps the child.
4.

It stops the worker with TERM, kills it if it is still there after one
   second, and reaps it. The worker holds nothing that needs a graceful stop.
5. It removes the private directories, and it reports every cleanup failure.
6.

It reads the cancellation latch again, and then it refuses.

Only one of steps 2 and 3 applies, because one host call runs at a time.

A stop that the runner reports ends within the kill-grace of the runner and one
second. Ravel does not wait for a read in progress. If the runner does not
report, Ravel waits at most the kill-grace and three more seconds. Those seconds
are the runner's bounds for a reap that fails and for the group to disappear.
Ravel then ends the evaluation as `harness_cleanup_failed`.

The final read of the latch applies the precedence of the
[completion contract](result-job-completion.md#outcome-and-diagnostic-order), for every evaluation. A signal that Ravel consumed before that read wins over the deadline.
The refusal is then `selection_cancelled` with 128 plus its number, and Ravel
raises the same signal again. Among signals, the first consumed signal stays the
cause. The report keeps an earlier deadline as the original failure.

Without a signal, the deadline refuses as `selection_timeout`, exit 124. A run
whose group survives, or whose reap fails, replaces the deadline: the refusal is
`harness_cleanup_failed`, exit 5. The same final read follows every other
refusal of the evaluation.

A consumed signal therefore also wins over a breach
of a bound and over a cleanup failure. The report keeps the replaced refusal as
the original failure. No managed process launches after a stop.

Each language reads a stop flag between its own steps, as its specification
states, so a cooperative script stops at once. The flag is set when the Ravel
CLI closes its end of the private socket. A native call that does not yield
stops only when the worker dies. That is why the worker is a process.

A stop of an LLM call cancels local work only. The model service behind the
harness may finish a request that it already accepted, and it may count that
request against the owner's plan. Ravel cannot withdraw such a request.

### Diagnostics, notices and results

Stdout carries only the final result. The output of a harness run
returns to the script, and it reaches no stream unless the script prints it.
The configuration script's `print` and `debug` output, the notices of Ravel and the runner
reports go to stderr.

The JSON routing notice of a Rhai evaluation uses schema version 2, as in 2.0.0:

- `worker` reports `path`, `version`, `buildId` and `rhaiVersion`.
- `config.modules` lists the canonical name, bytes and SHA-256 of the entry and
  of each module. The entry comes first, and each module follows in the order
  of its first import.
- `reads` lists every measured read with its `via`, its phase, its name, its
  bytes and its SHA-256. The `via` is `read_text` or `read_json`, and the phase
  is `load`, `context` or `selection`. A read that failed is no measured read,
  also when its bytes arrived and did not decode.
- `harnessRuns` lists the harness, status, exit code or signal, elapsed time of
  each run, and whether it sent a result. An LLM call is one of these runs. The
  list also holds a call that launched nothing, with the status `unavailable`.
- `bounds` includes `harnessRuns`.
- `skills` reports skill delivery, or `null` when delivery is disabled. The
  [skill discovery specification](skill-discovery.md#diagnostics) defines it.

The JSON failure document uses schema version 2, with the owner refusal code
in `configCode`. Routing notices retain version 2 and report `config` and
`configEnvironment`. The script interface has version 4.

Text diagnostics
use `config stdout:` and `config stderr:`. The former `policy_` prefix on
Ravel-owned codes becomes `config_`, and the former `policy.` prefix on
named script locations becomes `config.`. Owner strings and opaque results
remain unchanged. For an error in a script, its
`location` has the form `LINE:COLUMN`, and its `source` names the file.

The routing notice of a Lua evaluation uses schema version 3. It has the
members of version 2, with these changes:

- `config.language` is `lua`.
- `worker` reports `language`, `luaVersion` and `mluaVersion` in place of
  `rhaiVersion`.
- `selection` reports the form of the route in `form`, which is `harness` or
  `command`. For a harness route it adds the harness entry in `harness` and its
  adapter in `adapter`. It reports the command line in `args`. Each text that
  Ravel places shows as a placeholder, such as `<prompt>` or
  `<original-prompt>`, also inside a joined argument. The
  [skill discovery specification](skill-discovery.md#the-routing-notice-and-the-logs)
  lists the placeholders.
- `skills` reports the skill delivery of a Lua launch, or `null` with an empty
  skill selection. The skill discovery specification defines its members.
- `selection` on a harness route and each adapted entry of `harnessRuns`
  include [account warnings](#account-warnings-on-lua-harness-routes).
- `decision` reports the kind, the outcome and the chosen name of a
  model-chosen route, or `null`. A decision includes `decision_tools`
  in `warnings`, as the [Lua specification](lua-configuration.md#tools-in-a-decision) states.

Neither notice holds a prompt body, a skill body, the answer of a model or the
reason of a model.

### Errors and refusals

The tables below name configuration refusals and worker failures.
A script function returns synchronously, so it cannot leave a promise unsettled.

| Code | Stage | Exit | Meaning |
|---|---|---|---|
| `home_unset` | `authority` | 3 | Default discovery lacks an absolute `HOME` |
| `config_missing` | `authority` | 3 | No configuration entry exists. The message names `config.lua` |
| `config_conflict` | `authority` | 3 | Both `config.lua` and `config.rhai` exist. Ravel opens neither |
| `project_untrusted` | `authority` | 3 | A discovered `.ravel` directory lies outside every trusted tree. Review the directory and trust its parent only if its entire tree may run commands |
| `config_unreadable` | `authority` | 3 | Entry admission, reading, extension or project path checks failed |
| `context_unreadable` | `context` | 3 | Ravel cannot read the caller's context document |
| `context_invalid` | `context` | 3 | Caller or loader context failed shape checks |
| `context_too_large` | `context` | 3 | Caller or delivered context exceeds its byte budget |
| `source_too_large` | `context` | 3 | A measured source exceeds its read bound |
| `too_many_sources` | `context` | 3 | The source count exceeds its bound |
| `selection_abstained` | `selection` | 3 | The selection step returned no value: `()` in Rhai, `nil` in Lua |
| `kind_not_routed` | `selection` | 3 | A Lua configuration has no route for the kind and no `otherwise` |
| `route_conflict` | `load` or `selection` | 3 | Two base routes of a Lua route set the same field, or the bases nest too deep |
| `route_unsupported` | `load` or `selection` | 3 | A Lua harness route names an entry without an adapter, or a field that its adapter cannot express |
| `decision_failed` | `selection` | 3 | A model-chosen route without a fallback found no menu entry. The report names the outcome |
| `selection_malformed` | `selection` | 3 | The selected or refused map failed shape checks |
| `config_refused` | `context` or `selection` | 3 | The script refused, with its code in `configCode` |
| `message_too_large` | `selection` | 3 | A script result exceeds the message bound |
| `output_limit` | `evaluation` | 3 | Worker diagnostics exceed their combined bound |
| `selection_timeout` | `evaluation` | 124 | The whole evaluation deadline passed |
| `selection_cancelled` | `evaluation` | 128 plus signal | INT, TERM or HUP cancelled evaluation |
| `protocol_error` | `worker` | 5 | The private conversation violated its frame contract |
| `config_format_retired` | `authority` | 3 | The entry is a retired format, such as TypeScript or JavaScript. Write a Lua configuration script with chapter 4 of the book |
| `config_reentry_refused` | `authority` | 3 | `start-session` runs inside a harness run, where it cannot select |
| `config_parse_failed` | `load` | 3 | A syntax error or a binary chunk in the entry or a module, with its file and line |
| `config_load_failed` | `load` | 3 | The load phase of a Lua entry raised an error that it did not catch |
| `config_import_failed` | `load` | 3 | A module is missing, unreadable, too large, in a cycle or the 65th, or its top level failed |
| `config_invalid` | `validation` or `load` | 3 | An export or a field is missing, unknown or of the wrong type or arity, or the version is blank |
| `unsupported_version` | `validation` or `context` | 3 | A Rhai `SCHEMA_VERSION` is not 4, a Lua `contract` is not 1, or the selection context has an unsupported unsigned schema version instead of 1 |
| `selection_threw` | `selection` | 3 | The selection step raised an uncaught error. The report has its file and line |
| `context_loader_failed` | `context` | 3 | The context loader raised an uncaught error. The report has its file and line |
| `host_request_invalid` | `load`, `context` or `selection` | 3 | A host function received a malformed request |
| `script_limit` | `evaluation` | 3 | An engine limit, which `bound` names |
| `memory_limit` | `evaluation` | 3 | The worker heap reached 1 GiB |
| `harness_budget_exhausted` | `evaluation` | 3 | No harness run remained |
| `harness_cleanup_failed` | `evaluation` | 5 | The group of a harness run survived, or its reap failed |
| `worker_missing` | `worker` | 5 | Ravel cannot re-execute its own binary |
| `worker_identity_mismatch` | `worker` | 5 | The re-executed binary reports another build |
| `worker_failed` | `worker` | 5 | The worker died, broke the protocol or failed its teardown |

Settings problems in the new keys use `settings_invalid`, exit 2. A configuration script
refusal stays `config_refused`, with the
owner's `configCode`. Ravel never selects a fallback after a failure. The
defaults for the harness, the model, the effort and every recovery belong to the
configuration script. The host defaults are the ones in this specification.

### Re-entry and completion authority

A harness run executes its harness directly, through the runner. It never
invokes `start-session`, so it evaluates no configuration script. An LLM call is a harness
run, and the same rule holds for it. A configuration script that wants the route of another
kind for a question calls its own route function. It needs no second selection,
as [a configuration script asks a model through a harness run](../adr/a-configuration-script-asks-a-model-through-a-harness-run.md)
records.

`start-session` refuses as `config_reentry_refused` when `RAVEL_CONFIG_RUN` is in
its environment. It refuses before it reads settings or a configuration script. The final managed process cannot inherit that marker, because this refusal prevents its launch.

Ravel scrubs only the six exact launch controls in the
[managed-process contract](session-execution.md#managed-process-and-result). It does not scrub every `RAVEL_*` name. Each harness run receives its own fresh marker and result path.

Sessions that the final harness nests therefore stay allowed.

The refusal is cooperative. It is isolation by inherited context, as in the
[session execution specification](session-execution.md#managed-process-and-result),
not authentication against code of the same user. A harness run that removes the
marker from its environment escapes the refusal. A Ravel 1.x on `PATH` also
escapes it, because 1.x ignores the marker.

After an escape, the budget and the deadline of the outer evaluation bound only
the harness run itself. The stop of the run reaches the process group of the
run. The managed process of an escaped `start-session` is a job in a group of
its own, so it can outlive that stop.
[The launched child is a job](../adr/the-launched-child-is-a-job.md) puts every
process that leaves its group outside group cleanup.

Completion authority stays separate:

- The result channel of the outer session does not exist during evaluation.
  Ravel allocates it after the selection.
- Each harness run has a fresh channel, and its `RAVEL_EXIT_FILE` names only
  that channel. The value that it sends reaches only the script, as `result`.
- When Ravel itself runs inside an enclosing session, the channel of the run
  replaces the enclosing `RAVEL_EXIT_FILE`. The run cannot complete the
  enclosing session.
- The worker receives no `RAVEL_EXIT_FILE` and runs no program.

### Installed layout and delivery

The launcher's `task install` supplies the following files.

- `bin/ravel`, the only executable. Its configuration workers are the same binary in internal roles.
- `share/ravel/examples/`, with `static.lua`, `sample.lua` and `llm.lua`, and the Rhai examples `static.rhai`, `sample.rhai` and `llm.rhai`.
- `share/ravel/notices/THIRD-PARTY-NOTICES.md`, the notices for the Rust dependency tree.

`task notices` uses pinned cargo-about 0.8.4 and locked Cargo metadata.
It writes `target/notices/THIRD-PARTY-NOTICES.md` and refuses a licence outside the allowlist.
Installation, archives and the Homebrew formula copy those bytes unchanged.
Rhai lists `smartstring`, which is MPL-2.0, although `compact_str` keeps its code out of the build.
The allowlist records that distinction.

With Ravel's configuration, cargo-about replaces the Lua licence of `lua-src` with a template that lacks the line "Lua.org, PUC-Rio".
A `clarify` entry restores it, and a check of the generated file refuses notices without that line, because a stale checksum drops the entry in silence.
The `vendored` feature of `mlua` also lists `luajit-src`, although no LuaJIT code enters the build.

`task install PREFIX=/path` builds and verifies the installation from that prefix alone.
`task smoke` exercises a disposable prefix through the executable directly and through a relative symlink.
Neither path requires a host JavaScript runtime or caller binary.
Skill delivery reads local directories only, so the installation needs no Git, as the [skill discovery specification](skill-discovery.md#sources-outside-ravel) states.
The book checks use a checkout-local Bun as a development tool, outside the installed product.
The release carries no JavaScript runtime, SDK, declarations or separate worker executable.

On macOS, `task smoke:pair OLD=<1.1 executable> NEW=<prefix>` runs an installed 1.1 release and the installation under `NEW` at the same time.
Each run has its own temporary home, and a guard denies both runs the real home.

`task release:archives` builds unreleased archives for aarch64-apple-darwin,
aarch64-unknown-linux-gnu and x86_64-unknown-linux-gnu.
Each archive contains the launcher files above, README and LICENSE.
Under the [combined release contract](release-channels.md#combined-release-at-210),
each archive also contains these files from the same revision.

- `bin/grove` and `bin/grove-llm`, with the policy examples in `libexec/ravel-policy`.
- The seven product sources in `libexec/skill-sources` and their
  [relative aliases](skill-discovery.md#packaging-a-default-source) in `share/ravel/skills`.
- The source revision in `share/ravel/notices/REVISION`. The same directory
  holds the component and pack licences and the notices for both Grove commands.

The archive check compares the members with the expected paths, types,
modes, link targets and contents. It rejects missing, extra or duplicate entries.
The Linux build uses Zig's glibc 2.17 target.

`task release:smoke` rebuilds and checks the archives on their target userlands. The macOS target runs natively. Linux targets run in pinned glibc 2.17 userlands.

The release smoke shows on each target that `bin/ravel` needs no separate Lua installation.
The dynamic loader of the target lists the libraries that it loads for `bin/ravel`.
The list must name the C library and no Lua library.
On Linux, the same listing of the floor image's `rpm` must name its `liblua-5.1`, so the listing is seen to find a Lua library.
The installed Lua case also returns `_VERSION`, which must be `Lua 5.5`, although the floor image holds Lua 5.1.

Floor and above-floor symbol probes check the libc boundary. QEMU models Nehalem and Cortex-A53 for CPU checks. Above-floor instructions must fail with SIGILL at the floor and run under `-cpu max`.

The same direct/symlink installation check runs on every target. Containers and QEMU do not measure a kernel floor.
Skill publication needs a kernel and a cache filesystem with a rename that does not replace, as the [skill discovery specification](skill-discovery.md#publication-concurrency-and-cleanup) states.

The unversioned Homebrew formula installs the combined product and writes
the [installation record](skill-discovery.md#the-installation-record).
It needs no separate Grove installation.
Its temporary-prefix test requires the installed Lua static example and checks exact result bytes through a symlink.
The release scripts take every file of the examples directory, `crates/ravel/examples/`, so they name no language.
That directory holds only the shipped examples.
These preparation tasks neither cut nor publish a release.
The [delivery instructions](../book/src/11-deliver-ravel.md) own prerequisites, publication and recovery procedures.

The launcher-only archive test names the shared entries and the Lua examples.
It accepts any other entry only as a file of the examples directory.
The test of each language module names the examples of that module.
The installed smoke, `scripts/installed-smoke.sh`, runs its shared cases in Lua.
A language module adds its own installed cases in `scripts/<module>-installed-cases.sh`.
The smoke runs each such file through the executable and through its link, and the release smoke copies those files to each target.

### Upgrades

The Lua and Rhai specifications state how an upgrade of each runtime is proved.

A harness upgrade can change arguments, client messages, hook timing or
trust. Repeat the [adapter cases](lua-configuration.md#harness-adapters)
and [real trials](skill-discovery.md#lua-harness-trials) for the affected
program. The two existing smoke tasks check individual calls through
Claude Code and Codex. Record the program version, model, effort and
service. Real calls require the owner's approval for usage. Command routes
and Rhai keep the recipes that the owner wrote.

## Requirements

SHALL carries its BCP 14 meaning (RFC 2119, RFC 8174), only in capitals.

### Requirement: Deterministic selection

Ravel SHALL select from a configuration script that makes no host call, with no
network access and no harness run.

#### Scenario: Route table

- **WHEN** a Lua or a Rhai configuration script maps `kind` to a harness, a
  model and an effort in a table
- **THEN** the fake harness receives the argument vector from the table, and
  the notice reports no harness run

### Requirement: Generic LLM interaction

Ravel SHALL let a configuration script build a question, ask a model through
a harness run and interpret the answer. The host SHALL pass the exact
arguments of an explicit `run_harness` call. For `ravel.decide` the
adapter SHALL build the arguments and extract the answer.

#### Scenario: LLM-assisted selection

- **WHEN** the selection step runs a fake harness that classifies the prompt, and maps
  its answer to a route
- **THEN** Ravel launches that route, the fake harness ran once as a harness
  run, and it received exactly the arguments and the `stdin` of the script

#### Scenario: Another purpose

- **WHEN** `load_context` runs a fake harness for a summary and returns the
  summary in `facts`
- **THEN** the selection step receives the summary in the delivered context

#### Scenario: A structured answer that does not match

- **WHEN** a fake harness prints a JSON answer that lacks a required property,
  and the configuration script checks it with `json_check` and catches the failure
- **THEN** the script receives `json_mismatch` with the location of the
  property and no part of the answer, and the configuration script goes on

#### Scenario: A failed call and a fallback

- **WHEN** the first fake harness exits 1 with a rate-limit message, and the
  configuration script then runs a second harness
- **THEN** the script sees `exited` with `exitCode` 1, and the session uses the
  answer of the second harness

### Requirement: Measured context and neutral discovery

Ravel SHALL measure and report every read. Discovery SHALL report configuration
and availability only.

#### Scenario: A read in the selection step

- **WHEN** the selection step reads a file with `read_text`
- **THEN** the notice lists the read with its phase, its bytes and its SHA-256

#### Scenario: A FIFO as a source

- **WHEN** the selection step calls `read_text` on a FIFO that no process writes
- **THEN** `read_text` throws `source_not_regular` at once, and the evaluation
  goes on

### Requirement: Direct invocation without re-entry

A harness run SHALL execute its harness without a selection. `start-session`
SHALL refuse inside a harness run.

#### Scenario: Re-entry attempt

- **WHEN** a fake harness in a harness run invokes `ravel start-session`
- **THEN** that invocation exits 3 with `config_reentry_refused`, and the script
  receives the exit status of the run

#### Scenario: Completion attempt

- **WHEN** a fake harness in a harness run sends `end-session other`
- **THEN** the script receives `other` as `result`, and the session returns only
  the value of the managed process

### Requirement: Harness failures are data

The status of each harness run SHALL reach the script, unless the evaluation
stops during the run. A stop at the deadline or at the output bound of the run
SHALL end only the run. A cleanup failure SHALL end the evaluation.

#### Scenario: Missing program

- **WHEN** a harness entry names a program that is not on `PATH`
- **THEN** `run_harness` returns `unavailable` with `harness_not_found`, and the
  run uses no budget

#### Scenario: Output bound

- **WHEN** a fake harness writes 2 MiB to `stdout`, and the configuration script then selects
  a route
- **THEN** `run_harness` returns `output_limit`, the process group of the run is
  gone, and Ravel launches the route

#### Scenario: Deadline of one run

- **WHEN** a fake harness never exits in a run with a `timeoutMs` of 1,000, and
  the configuration script then selects a route
- **THEN** `run_harness` returns `timed_out`, the process group of the run is
  gone, and Ravel launches the route

### Requirement: Deadlines and cancellation stop the evaluation

At the whole deadline or on cancellation, Ravel SHALL stop the script and the
harness run. It SHALL clear the process group of the run, reap the child of the
run and the worker, and launch nothing. A process that left the group of the run
is outside this stop. Ravel SHALL NOT wait for a read in progress. A consumed
signal SHALL win over the deadline.

#### Scenario: A native call that does not yield

- **WHEN** a Rhai `select` calls `sleep(600)`
- **THEN** Ravel exits 124 with `selection_timeout` within the deadline and its
  teardown bound

#### Scenario: A stalled harness

- **WHEN** a fake harness in a harness run never exits
- **THEN** Ravel exits 124 with `selection_timeout`, and neither the harness nor
  its child exists afterwards

#### Scenario: Descendants of a harness run

- **WHEN** Ravel receives TERM while a fake harness and its child sleep
- **THEN** Ravel exits 143, and neither process exists afterwards

#### Scenario: A signal after the deadline

- **WHEN** the deadline passes during a harness run whose fake harness ignores
  TERM, and Ravel receives TERM before the kill-grace ends
- **THEN** Ravel exits 143 with `selection_cancelled` and raises TERM, and the
  report keeps `selection_timeout` as the original failure

### Requirement: Credential boundary

Ravel SHALL hold no model credential. A harness run SHALL receive the environment
of a managed process. `env` SHALL return no caller variable outside the
readable names and the grants. Ravel SHALL remove no credential from a measured
read or from the output of a harness run, because it trusts the configuration script.

#### Scenario: Leak probes

- **WHEN** the caller's environment holds a sentinel `ANTHROPIC_API_KEY` that
  no grant names
- **AND** a script that makes no measured read and runs no harness calls
  `env` with that name and prints every other value that it can reach
- **THEN** `env` throws `env_not_granted`, and the sentinel appears in no
  diagnostic or notice

#### Scenario: Possible change to API billing

- **WHEN** the caller sets a sentinel `ANTHROPIC_API_KEY` for a Claude
  Agent decision and launch without skills
- **THEN** the fake receives the unchanged value. Inspection, preview
  and the notice name the variable without its value. With the name
  absent, `accountWarnings` holds only `service_selection` in a clean environment

#### Scenario: A harness finds its own sign-in

- **WHEN** a fake harness in a harness run prints its `HOME` and the
  value of the same ungranted sentinel
- **THEN** the script receives the caller's `HOME` and the sentinel, both
  unchanged

### Requirement: Entry discovery

Ravel SHALL evaluate the one default entry that exists. It SHALL refuse while
both `config.lua` and `config.rhai` exist, and it SHALL open neither. It SHALL
refuse a lone `policy.ts` with the remedy that names `config.lua`.

#### Scenario: Both files

- **WHEN** both `config.lua` and `config.rhai` exist in the configuration
  directory, the caller supplies valid inputs without `--config` and
  the settings pass the 2.0 checks
- **THEN** Ravel exits 3 with `config_conflict`, the remedy names both files,
  and neither file was read

#### Scenario: An explicit entry beside both files

- **WHEN** both default files exist, and `--config` names `config.rhai`
- **THEN** Ravel evaluates `config.rhai` as 2.0.0 does

#### Scenario: A retired format

- **WHEN** only `policy.ts` exists in the configuration directory
- **THEN** Ravel exits 3 with `config_format_retired`, and the remedy names
  `config.lua`

### Requirement: Language isolation

The language registry SHALL be the only place outside a language's module that
names that language. A build without the Rhai module SHALL pass the Lua tests.

#### Scenario: The build without Rhai

- **WHEN** Ravel builds without the feature `rhai`
- **THEN** the Lua tests pass at the command-line seam, and the registry names
  no Rhai entry

#### Scenario: The isolation check

- **WHEN** a source file, a test or a release script outside the Rhai module
  names Rhai
- **THEN** the isolation check fails and names the file

## Test seams

The owner agreed the command-line seam in the requirements sessions. Acceptance
tests run the real `ravel start-session` against a sandbox home that holds
`config.lua` or `config.rhai`, and `settings.json`. Fake harness scripts on a
private `PATH` stand behind it, as the existing tests use. They serve the
managed process and the harness runs, and with them the LLM calls. A fake
harness for an LLM call prints a scripted answer, and it records its arguments
and its `stdin` for the test.

Acceptance tests use the real configuration workers and runner. Opt-in
Taskfile smoke tasks make one real LLM call through Claude Code and one through
Codex, with the owner's sign-in. The default test run never includes them.

Three more seams belong to the coexistence of the two languages:

- **The comparison of the owner's configuration.** A Taskfile task on the
  owner's machine runs the real `config.rhai` and its Lua translation through
  the command-line seam. It covers every configured kind and an unknown kind,
  and it writes its results outside the repository.
- **The build without Rhai.** A check builds Ravel without the feature `rhai`
  and runs the Lua tests at the command-line seam.

Both tasks belong to the Rhai module. `task rhai:parity OUT=DIR` runs the
comparison. It reads `~/.config/ravel/config.rhai` and the translation
`~/.config/ravel/lua/config.lua` by default, and `RHAI` and `LUA` name other
entries. The translation stays in a subdirectory, because a `config.lua`
beside `config.rhai` prevents a default launch.

Each kind runs in four working directories: no `.jj`, a primary jj workspace,
a secondary jj workspace and an empty `.jj/repo`. The comparison checks the
exit status, the result, the program and the arguments that a fake harness
saw. It also checks the provider, the model, the effort and each refusal. It
fails unless the unknown kind refuses in both languages and at least one run
launches a fake. `task check` runs its test with an invented pair, and each
compared field has a mutant that fails.

`task rhai:absent` runs the build without Rhai, and `task check` runs it. The
default build must route a `config.rhai`, which is the control. The build
without Rhai must refuse it as `config_missing`, and as `config_unreadable`
when `--config` names it. Then every test of the `ravel` package outside the
Rhai module runs with that build.
- **The isolation check.** A check lists the files outside the Rhai module that
  name Rhai, as [the configuration languages](#the-configuration-languages)
  states.

Hostile checks retain their applicable firing controls. Configuration scripts at the same seam
test the pure functions, such as `json_encode`, `json_check` and `path_resolve`. Engine unit tests supplement this seam.

No fake model runs inside the binary.

The seam cannot make the kernel hold a read. The nonblocking open removes the
stalls that a test can make, such as a FIFO. The FIFO case proves the open, and
its firing control is a blocking open of the same FIFO, which stalls. No test at
the seam proves that a stop never waits for a read. That property rests on the
reader thread and the stop order in this specification.

A signal after the deadline needs a teardown that lasts. On Linux, a test stops
the worker. A stopped worker takes the TERM of the teardown only when it
continues, so the Ravel CLI waits out its grace. macOS ends a stopped process on
TERM. The case therefore runs on Linux only, and on macOS the stop order rests
on the unit tests of the supervision.

## Out of scope

- The inspection commands. The skill discovery specification proposes them,
  and the Lua specification states what they show of a route.
- A call from Ravel itself to a model service, through Rig or another HTTP
  client. Model authentication and billing stay with the selected harness
  and its service.
- A nested `start-session` inside a harness run. A configuration script calls its own route
  function instead.
- Vendor protocols in the generic host or in a configuration script's
  decision helper. The adapter extracts answer text from standard output.
- Usage accounting and a token budget for an LLM call. The adapter
  reads answer events and ignores usage metadata.
- Streaming answers to a script.
- More than one host call at a time.
- Live model lists.
- Modules that a script loads from Ravel. Ravel's Lua helpers are fields of the
  `ravel` table.
- A host function that takes a URL or a credential. A script reaches a model
  only through a harness run.
- A filesystem sandbox. A measured read can read each file that the user can
  read.
- A precedence between `config.lua` and `config.rhai`.
