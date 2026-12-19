# Reference

Do you have a question about one option, one exit status, one line on
standard error or one file? This chapter answers it in one entry. You can come
here from any page of the book, or directly from an error message. You do not
have to read the earlier chapters first.

Each entry explains its terms and links to the chapter that teaches the subject.
The entries repeat short explanations so that each entry makes sense alone.

Many entries use the code review of
[chapter 1](01-what-ravel-is-for.md#follow-one-code-review-from-request-to-result)
as their example. An orchestrator, a program that runs LLM work as steps of
its own work, wants an LLM to review the last commit. It writes a prompt file,
`review-prompt.txt`, and runs this command:

> **Fragment.** The request of chapter 1's review. This block omits the code of the
> orchestrator that runs the command.

```sh
ravel start-session --kind review --prompt-file review-prompt.txt
```

The prompt tells the LLM to run `ravel end-session approved` if it finds no
problem. If it finds a problem, the LLM writes `review-notes.md` and runs
`ravel end-session changes-needed`.

Chapter 1 shows a real run of this request. Its short configuration script selects a fake agent in place of
Claude Code. The fake agent wrote `review-notes.md` and sent
`changes-needed`, as the LLM does when it finds a problem. Ravel wrote
`changes-needed` on standard output, and `ravel start-session` exited with
status 0. The orchestrator gives the two
values their meaning. Ravel does not.

The table below gives the words that this chapter uses on every page. The
owner's configuration has two parts, the configuration script and the
settings. The last column connects each word to the review:

| Word | What it names | In the review |
|---|---|---|
| [Session](02-actors-and-words.md#caller-and-owner) | One run of `ravel start-session`, from the request to the result | The review |
| [Caller](02-actors-and-words.md#caller-and-owner) | The person or program that runs that command. The caller gives a prompt and a kind. | The orchestrator |
| [Kind](02-actors-and-words.md#caller-and-owner) | A short token that names the sort of work | `review` |
| [Owner](02-actors-and-words.md#caller-and-owner) | The person who controls the configuration of Ravel for the account. The owner can be you. | The person who chose a harness for `review` |
| [Configuration script](02-actors-and-words.md#caller-and-owner) | A file of Lua or Rhai code that the owner writes. Ravel gives the request to the script. The script selects a program and its arguments, or it refuses the request. | The script that selected the harness for `review` |
| [Settings](#settingsjson) | The values in the JSON file `settings.json`, such as limits and the harnesses that the script can run | The default values |
| [Configuration worker](02-actors-and-words.md#evaluation-and-supervision) | The second copy of the `ravel` executable that evaluates the configuration script. Each session has a new worker, and it ends before Ravel launches the selected program. | The process that ran the script for `review` |
| [Managed process](02-actors-and-words.md#the-managed-process-and-its-result) | The program that the configuration script selected. It is usually a [harness](02-actors-and-words.md#the-managed-process-and-its-result), such as Claude Code or Codex, the program in which an LLM works on the prompt. | Claude Code, or a fake agent in the book's run |
| [Result](02-actors-and-words.md#the-managed-process-and-its-result) | The text that a program in the session sends with `ravel end-session`. Ravel does not interpret it. Thus, the book calls it an opaque result. | `changes-needed` |
| [Ravel CLI](02-actors-and-words.md#evaluation-and-supervision) | The `ravel` command-line program. It evaluates the configuration script in the configuration worker, launches the selected program and returns the result. | The program that ran the review and returned `changes-needed` |

Ravel uses `config` in file names, options and diagnostic codes, such as
`config.lua`, `--config-env` and `config_refused`. Its diagnostic prose uses
“configuration script”.

Why does Ravel evaluate the script in a separate process? The Ravel CLI
launches a second copy of its own executable as a child process, the configuration
worker. The parent stays in control while the script runs:

- **The deadline.** Each evaluation has a deadline. When it expires, the
  parent ends evaluation and can signal the worker process. Rhai cannot
  interrupt some of its own functions, such as `sleep`. A kernel stall can
  delay the worker's exit.
- **Requests from the script.** The worker only computes. When the script
  reads a file or runs a harness, the worker asks the parent. The parent does
  the work and sends the data back.
- **Isolation of a failure.** If the script exhausts the memory of the worker
  or overflows its stack, only the worker stops. The parent continues,
  reports the failure to the caller and launches no program.

The worker does not run at the same time as the selected program. Ravel waits
until the worker exits and collects its exit status. Only then does Ravel
launch the program that the script selected.

Ravel includes Lua 5.5 and Rhai. Write new scripts in
[Lua](#configlua). For example, a Lua function can call
`ravel.env("HOME")`. The Rhai equivalent is `ravel::env("HOME")`.
Each call uses a [host capability](#host-capabilities), an operation that
the parent performs for the script. Thus, each call asks the parent for a value.

Ravel still runs Rhai scripts during 2.x. A later major version
will remove Rhai. See [how to move from Rhai to Lua](04-write-a-configuration-script.md#move-from-rhai-to-lua)
and [the Rhai entry](#configrhai) for the transition.

Which entry answers your question? Use the table, or the headings of this
chapter:

| Your question | Entry |
|---|---|
| Which options does `ravel start-session` accept? | [`start-session`](#start-session) and the entries after it |
| How do I check a route and its warnings? | [Inspect](#inspect-config), then [preview](#preview-session). Check [account warnings](#account-warnings). |
| How do I select a skill? | [Names](#lua-skill-names-and-sources), [skill selection](#lua-skill-selection) and [delivery](#skill-delivery-at-launch). For Rhai see [skills resolve](#skills-resolve). |
| Why did the hook have no effect? | [Events](#hook-events), [handlers](#hook-handlers), [blocks](#question-and-reply-blocks), [adapter limits](#adapter-limits) and [skills hook](#skills-hook) |
| How do I let a model choose? | [Lua routes](#lua-routes) and [model decisions](#model-decisions) |
| How does a program send its result? | [`end-session RESULT`](#end-session-result) |
| What does an exit status mean? | [Exit statuses](#exit-statuses) |
| What does a line on standard error mean? | [Streams and notices](#streams-and-notices) |
| What does a code such as `config_refused` mean? | [Diagnostic codes](#diagnostic-codes) |
| Which environment variables does Ravel read, set or remove? | [Environment variables](#environment-variables) |
| Where is the configuration script, and which settings exist? | [Configuration script and settings](#configuration-script-and-settings) |
| Which limits apply to evaluation? | [Bounds](#bounds) and [Engine and conversion bounds](#engine-and-conversion-bounds) |
| What does the configuration script receive and return? | [Configuration script and request](#configuration-script-and-request) and [Selection and refusal](#selection-and-refusal) |
| Which functions can the script call? | [Selection context and host capabilities](#selection-context-and-host-capabilities) |
| Which example configuration scripts does Ravel install? | [Example configuration scripts](#example-configuration-scripts) |
| Where are the installed files? | [Installed layout](#installed-layout) |

The entries describe the version that this book names, installed with
[Homebrew](03-a-complete-session.md#install-ravel-and-check-its-version).

This chapter writes INT, TERM, HUP and KILL without the SIG prefix.
Other signal names keep that prefix. Code and diagnostic text keep their literal names.

## Command line

### `ravel`, help and version

Do you want to know which verbs Ravel has, or which version you installed?
Use `ravel --help` for the commands and `ravel skills --help` for
the two skill commands, `resolve` and `hook`. Ravel has no `help` subcommand.

| Request | Output | Status |
|---|---|---|
| `ravel` without a verb, or `ravel skills` without a subcommand | Help on standard error. | `2` |
| `ravel --help` or `--help` after a command or subcommand | Help on standard output. `-h` is the short option on each of these command lines. | `0` |
| `ravel --version`, `ravel -V` | The package version of the [Ravel CLI](02-actors-and-words.md#evaluation-and-supervision) on standard output. The version option belongs only to the top-level command. | `0` |

> **Fragment.** The output of `ravel --help` from the checkout build on 2026-12-19.
> This block omits the command and its status, 0.

```text
Route and supervise a session, returning its opaque result

Usage: ravel <COMMAND>

Commands:
  start-session    Route the prompt, with any skill directories, through the owner's configuration script and supervise its selected process
  end-session      Send exactly one opaque result to Ravel and ask Ravel to end the enclosing session
  preview-session  Evaluate a Lua launch as start-session would, and show its route, command line, skill delivery, limitations and exact prompt, without launching it
  inspect-config   Show the routes and the skills of a Lua configuration from its load phase, without a function call, a harness run or a cache object
  skills           Resolve the skill sources of the owner settings or of the default skill directory, without a configuration script or a harness

Options:
  -h, --help     Print help
  -V, --version  Print version

Examples:
  ravel start-session --kind feature --prompt 'Implement the parser; finish with ravel end-session done'
  ravel end-session done
  ravel skills resolve
```

Help and version text is informational output, never an opaque result.
See [the first complete session](03-a-complete-session.md#run-the-first-session)
for the two verbs in use.

After `--`, Ravel reads no more options. For `end-session`, put `--` before a
result that looks like an option. Inside a live session,
`ravel end-session -- '--help'` sends the literal value `--help`. See
[result arguments](#end-session-result).

### `start-session`

<!-- tc: depart synonym-rotation because launch refers to process creation, while start also denotes the beginning of a deadline -->
You use `ravel start-session` when you want a harness, or another program, to
do one piece of work and give your program one result.
`ravel start-session --kind TEXT` also needs exactly one of `--prompt TEXT`
and `--prompt-file PATH`.

What happens after you run the command? The table follows one successful
session from your command to your result:

| Order | Who acts | What happens |
|---|---|---|
| 1 | The caller | Runs `ravel start-session` with a kind, a prompt and optional caller data |
| 2 | The Ravel CLI | Reads the settings and checks the [entry](#--config-path), the configuration script file that it loads first. For Rhai it prepares skills now. Then it starts the worker. <!-- tc: depart synonym-rotation because launch names the creation of the managed process, while start names another process or step --> |
| 3 | The configuration script | Supplies a route or refuses the request. |
| 4 | The Ravel CLI | Reaps the worker. For Lua it now prepares skills. It writes the text routing notice on standard error and launches the program. With `--json` the notice follows the supervision attempt. |
| 5 | The managed process | Does the work, then runs `ravel end-session RESULT` |
| 6 | The Ravel CLI | Stops the program and the rest of its process group, completes cleanup and writes the result on standard output |

To **reap** a process is to collect its exit status from the operating system.
After the reap, the operating system can use the process ID again. Ravel
launches the managed process in a **process group** of its own. Each child of
the managed process is in that group too, unless the child leaves it. The
[routing notice](#standard-streams) is the line that tells the caller which
provider, model and effort the configuration script chose.

At row 3, the configuration script can also refuse. After a
[refusal](02-actors-and-words.md#evaluation-and-supervision), Ravel
launches no final managed process and tries no alternative route. Before it
returns, the script can run harnesses of its own. These
[harness runs](#harness-run-request) return their output to the script, not to
the caller.

<!-- tc: depart synonym-rotation because confirmed absence is a successful cleanup observation, not just an input check -->
At row 6, Ravel writes the sent result unchanged to standard output. This write occurs only after the reap, the confirmed
absence of the process group and the required cleanup. Ravel does not
interpret the result. Then `ravel start-session` exits with status 0.

> **Fragment.** The first command of the example `notices` in chapter 5, “Read
> notices separately from results”, and its standard error. That example runs
> the review of chapter 1 in the directory `~/ravel-chapter-5/notices`. This
> block omits the configuration script, the prompt file `review-prompt.txt`,
> the fake agent `review-agent` and the environment of the command. Chapter 5
> runs this session as a complete example, and the book's example check
> compares these two lines.

```console
$ ravel start-session --kind review --config config.lua --prompt-file review-prompt.txt
ravel: starting provider local, model fake, effort low for kind "review"
review-agent: the review is complete
```

The first line is the routing notice of the Ravel CLI. The second line comes
from the fake agent. The fake agent then ran `ravel end-session -- "changes-needed"`.
Thus, standard output held `changes-needed`, with no added newline, and the status
was 0. See [run a complete session](03-a-complete-session.md#run-the-first-session)
and [interpret the outcome](05-running-sessions.md#interpret-the-exit-status).

> **Note:** The project measured inherited signal settings, cancellation,
> cleanup and terminal recovery on aarch64 macOS and aarch64 GNU/Linux. For
> x86_64 GNU/Linux, the project built Ravel and ran it only under emulation. Native x86-64 qualification is still open. The
> row for a different host in
> [Know when Ravel cannot guarantee cleanup](05-running-sessions.md#know-when-ravel-cannot-guarantee-cleanup)
> gives the scope of these measurements.

All thirteen options below belong after `start-session`. Only `--param` and
`--config-env` accept more than one occurrence. A repeated single-value option
or switch is a command-line error. `-h` and `--help` are also available on
this verb.

Ravel 2.x does not accept `--confine` or `--runtime-read`, which Ravel 1.1
accepts. When the rest of the command line parses, either flag, in any
position, gives `confinement_withdrawn` with status 2. With both flags, the
failure names the first. Ravel stops before it reads the settings or starts the worker.

Remove both flags, and select the sandbox of the harness in the configuration
script. A word that is the value of another option, such as the text of
`--prompt --confine`, is caller data and gives no `confinement_withdrawn`. See
[know what the managed process receives](05-running-sessions.md#know-what-the-managed-process-receives).

### `--kind TEXT`

<!-- tc: depart synonym-rotation because the owner's words "extend or modify the prompt" are kept -->
Why does the caller give a kind? The
[kind](02-actors-and-words.md#caller-and-owner) is a short token that tells
the configuration script what sort of work the caller wants, such as `review` or
`bugfix`. The script can use the kind to choose a harness, a model and an
effort. It can also use the kind to extend or modify the prompt.

For launch and preview, `--kind` is required. It supplies `request.kind`
unchanged. An absent or empty kind gives status 2. Use nonempty UTF-8.
For [inspection](#inspect-config), omit it to see all kinds.

Ravel has no catalogue of kinds and gets no kind from a task file. Ravel gives
the token no meaning. Only the configuration script and the caller do. See
[supply the prompt and caller data](05-running-sessions.md#supply-the-prompt-and-caller-data).

### `--prompt TEXT` and `--prompt-file PATH`

The prompt is the text of the task for the LLM. It also tells the LLM how to
end the session, for example “Then run: ravel end-session changes-needed” in
chapter 1's review. Ravel adds
no instructions to end the session. Thus, your prompt gives them.

Exactly one of these two prompt inputs is required.

| Option | Source of `request.originalPrompt` |
|---|---|
| `--prompt TEXT` | The argument text, also when its first character is `-`. |
| `--prompt-file PATH` | One read of the file, relative to the caller's working directory. |

The prompt can be empty. It contains no NUL, is valid UTF-8 and has a maximum
of 1,048,576 bytes (1 MiB). Ravel puts its bytes unchanged in
`request.originalPrompt`, with trailing newlines.

A Lua harness route passes the [prepared prompt](#skill-delivery-at-launch),
the text that the harness receives. It holds the original prompt intact.
A Lua command route inserts the prepared prompt at `ravel.prompt` in the
arguments. See [Lua routes](#lua-routes) for the other markers.

In Rhai, `request.prompt` holds the prepared prompt. With no skills
it holds the original bytes. The script chooses how to pass them.

An unreadable prompt file reports `prompt_unreadable`. Invalid encoding, a
NUL or too many bytes reports `prompt_invalid`. Both give status 2. A command with
no prompt input, or with both prompt inputs, also exits 2. Ravel does not
implicitly read the prompt from standard input, and it refuses a prompt file that is a terminal. See [supply the prompt and caller data](05-running-sessions.md#supply-the-prompt-and-caller-data).

> **Note:** Shell command substitution removes trailing newlines before Ravel
> receives an argument. `--prompt-file` preserves those bytes. An
> operating system can set a smaller argument limit. This limit also applies
> when the configuration script puts a prompt from a file into the arguments of the selected
> command.

### `--task-file PATH` and `--task-id ID`

<!-- tc: depart synonym-rotation because the owner's words "extend or modify the prompt" are kept -->
You may want to tell the configuration script which task the session serves. These
two options carry that caller data to the script. The script can use it to
choose a route, or to extend or modify the prompt. Ravel itself does nothing
with the values. Invalid input gives status 2.

| Option | Request field | Value and effect |
|---|---|---|
| `--task-file PATH` | `request.taskFile` | Ravel joins the caller's working directory and the given path to make an absolute UTF-8 path. It does not canonicalise or read the path. The file does not have to exist, and the path supplies no kind or task identity. |
| `--task-id ID` | `request.taskId` | Nonempty opaque UTF-8 with a maximum of 1,024 bytes. Its first character can be `-`. Ravel does not search for a task record. |

For example, `--task-id T-17` gives the script `request.taskId` with the value
`"T-17"`. Without the option its value is `nil` in Lua or `()` in Rhai.
The [request entry](#selectionrequest) shows a real request with this value.
See
[caller data](05-running-sessions.md#supply-the-prompt-and-caller-data) for
both fields.

### `--config PATH`

You may want to try a configuration script before you install it, or use one
script for one project. `--config` selects that script file, which the book
calls the **entry**. A relative path starts in the caller's working directory.

For example, `--config review.lua` selects `review.lua` even when both
personal scripts, `config.lua` and `config.rhai` in `$HOME/.config/ravel/`,
exist. Ravel skips the project script search. It still
checks project directories for Lua skills. Without the option, the
[entry rules](#configlua) start with the files in `$HOME/.config/ravel/`.

The entry resolves to a readable regular UTF-8 file of at most 1 MiB. Its canonical path is UTF-8. A symlink selects its
real file, and the directory of that file is the base for relative imports.

An empty option value is malformed input, status 2. If Ravel cannot accept
the entry file, the status is 3. A different entry does not move the settings
file from `$HOME/.config/ravel/settings.json`. See
[define a configuration script](04-write-a-configuration-script.md#define-a-configuration-script-and-read-the-request),
[share Lua modules](04-write-a-configuration-script.md#share-routes-with-lua-modules)
and [import other Rhai files](04-write-a-configuration-script.md#import-other-rhai-files).

### `--param NAME=VALUE`

<!-- tc: depart synonym-rotation because the owner's words "extend or modify the prompt" are kept -->
You may want to give the configuration script a value that only your caller
knows, such as the name of a repository. The script can use the value to choose a
route, or to extend or modify the prompt. `--param` adds a string to
`request.params`, and it is repeatable with different names.

For example, `--param repo=ravel` gives the script `request.params` with the
value `#{repo: "ravel"}`. The [request entry](#selectionrequest) shows a real
request with this value. The table gives the parts of each argument and their
limit.

| Part | Rule |
|---|---|
| Name | Nonempty UTF-8 without `=`. Each name occurs only once. |
| Separator | The first `=` separates the name from the value. |
| Value | UTF-8, possibly empty or with more `=` characters. |
| Whole argument | Its first character can be `-`. |
| Combined size | All names and values together have a limit of 65,536 bytes. The separators do not count. |

A repeated name, a missing separator, invalid
encoding or a total above the limit gives status 2. Ravel gives names and values no
meaning. See
[caller parameters](05-running-sessions.md#supply-the-prompt-and-caller-data).

### `--context PATH`

<!-- tc: depart synonym-rotation because modify occurs only in the owner's kept phrase "extend or modify the prompt" -->
You may want facts about the task to change the choice of the configuration
script. For example, a large change can go to a higher effort.
**Selection context** is a JSON document of such facts, such as a summary and
acceptance criteria. A Lua route function or Rhai `select` receives the delivered document as its second argument.

The book uses “context” for three different things. This option supplies only
the first:

| Name | What it is |
|---|---|
| Selection context | JSON data about the task, for the choice of the configuration script |
| Session-result context | The path in `RAVEL_EXIT_FILE`, through which `end-session` sends the result |
| The caller's working directory | The directory of the request, in `request.cwd` |

<!-- tc: depart synonym-rotation because validation enforces a data shape, while confirmation establishes cleanup -->
`--context` reads a regular file, relative to the caller's working directory,
as [selection context](02-actors-and-words.md#three-different-types-of-information).
Ravel validates it and records its canonical name, byte count and SHA-256.
The [selection-context entry](#context-and-deliveredcontext) shows a real
document as a Rhai script receives it.

A configuration script can define `load_context`, a function that assembles
the selection context. This function is the loader. Without
`load_context`, the delivered document is this data with the measured
sources attached. With a loader, the data is input to the loader, and the
loader assembles the document for the route. With neither document
nor loader, the second argument is `nil` in Lua or `()` in Rhai.

Ravel refuses an unreadable, invalid or oversized document with status 3.
Malformed command-line syntax still gives status 2. This option supplies
selection context, never a
[session-result context](02-actors-and-words.md#three-different-types-of-information). See [supply selection context](04-write-a-configuration-script.md#supply-selection-context).

### `--timeout-ms MS`

<!-- tc: depart synonym-rotation because launch names process creation, while begin names the first moment of a deadline -->
You may want more time for evaluation, for example when the configuration
script asks a model through a harness run. **Evaluation** is the work of the
configuration worker until it returns a command or a refusal. `--timeout-ms` replaces the
`timeoutMs` setting for this invocation. The table gives its syntax
and values. Invalid syntax or range gives status 2.

| Property | Value |
|---|---|
| Input syntax | Decimal digits. |
| Inclusive range | 1,000–600,000 milliseconds. |
| Default, with no flag or setting | 30,000 milliseconds. |

Ravel validates the settings before the flag replaces a value. Thus, an
invalid setting fails even with a valid flag.

<!-- tc: depart synonym-rotation because launch names process creation, while begin names the first moment of a deadline -->
The deadline begins when the Ravel CLI spawns the [configuration worker](02-actors-and-words.md#evaluation-and-supervision).
It covers the worker startup, the import of the configuration script, the
loader of the selection context and the selection, with every host call. At expiry, Ravel stops any evaluation
harness run, then the worker. It reports `selection_timeout`, status 124,
unless cancellation or failed harness cleanup has priority. Cleanup time is additional.

The deadline does not limit the time that the managed process
works. See
[set bounds and environment grants](04-write-a-configuration-script.md#set-bounds-and-environment-grants-in-the-settings).

### `--context-bytes BYTES`

You may want a larger budget when the selection context holds a long
task description. `--context-bytes` replaces the `contextBytes` setting.
It takes decimal digits in the inclusive range 1–8,388,608 bytes. With no flag
and no setting, the budget is 262,144 bytes.

Invalid syntax or range gives status 2. Ravel validates the settings first.
Thus, an invalid setting fails even with a valid flag.

The budget limits the caller document and the encoded selection context that
the selection step receives, with the measured source records. It is also the maximum
for a host source read. Ravel refuses data above a bound, and it does not
truncate that data. `context_too_large` uses status 3. See [selection context](04-write-a-configuration-script.md#supply-selection-context)
and [bounds](04-write-a-configuration-script.md#set-bounds-and-environment-grants-in-the-settings).

### `--config-env NAME`

You may want the configuration script to read a variable of the caller, for
example a mode that selects a different effort. `--config-env` grants the
script one such variable. Repeat the option to grant more names.

The worker has an empty environment. When Lua calls `ravel.env(name)`
or Rhai calls `ravel::env(name)`, the Ravel CLI checks the name.
It returns the caller's value. An unset variable gives `nil` in Lua
or `()` in Rhai.

For example, grant `BOOK_EFFORT` and set `BOOK_EFFORT=high`.
Then `ravel.env("BOOK_EFFORT")` returns `"high"`. A name outside
the permitted set gives `env_not_granted` even if unset. See
[the variables that the script can read](#variables-that-ravel-and-the-configuration-script-read)
for the base names.

| Grant property | Behaviour |
|---|---|
| Settings | The flags add to the `configEnv` array of the settings. |
| Duplicate names | Ravel merges them into one grant, in the order of their first occurrence. |
| Value | A grant lets the script read the variable through `ravel.env` or `ravel::env`. |
| Recipient | The grant changes no managed process or evaluation harness environment. |

A name is nonempty UTF-8 and contains no `=`. It cannot match a
[reserved grant class](#names-that-an-environment-grant-cannot-use). A malformed name reports
`malformed_input`, and a reserved name reports `excluded_grant`. Both give
status 2.

The `configEnvironment` field of the [JSON routing notice](#json-routing-notice)
lists each grant. It gives the name and whether the caller's environment has the variable.
It never gives the value.
See [set bounds and environment grants](04-write-a-configuration-script.md#set-bounds-and-environment-grants-in-the-settings).

### `--exit-dir DIR`

The [result channel](02-actors-and-words.md#the-managed-process-and-its-result)
is a private temporary directory, with a path for one result file in it.
`end-session` writes the result to that file, and Ravel reads it from there.
By default, Ravel makes the channel in the caller's temporary directory:
`TMPDIR`, or `/tmp` when `TMPDIR` is not set. `--exit-dir` chooses a
different parent directory for the channel.

The parent is a writable directory that exists. Ravel resolves it from the
caller's working directory.

The option chooses a parent, not a result filename or a persistent store. An invalid
parent can report `exit_dir_unusable` with status 2. If Ravel later cannot
allocate the result channel, it reports `session_channel_unavailable` with
status 5. See
[know what the managed process receives](05-running-sessions.md#know-what-the-managed-process-receives).

### `--json`

Your program may want to read the routing notice and the failures as data, not
as text. The routing notice tells the caller which provider, model and effort
the configuration script chose. A failure document tells the caller why a session failed.

For `start-session`, `--json` replaces Ravel's text notice and failure
document with JSON on standard error. It leaves the result and
the program's output unchanged. For [inspection](#inspect-config),
[preview](#preview-session) and [skill resolution](#skills-resolve),
check the command entry for the report on standard output.

The time of the notice also changes. Ravel writes the text notice before the
launch. Ravel writes the JSON notice after the supervision attempt, so the JSON
document also records what happened during the session.

> **Fragment.** The `selection` field of the Lua review in
> [chapter 5](05-running-sessions.md#read-notices-separately-from-results).
> This block omits the other fields of the notice.

```json
{"selection":{"args":["<prompt>"],"effort":"low","form":"command","model":"fake","provider":"local","reason":"Reviews go to the fake agent."}}
```

See [streams and notices](#streams-and-notices) for the fields and the order of output,
and [read notices](05-running-sessions.md#read-notices-separately-from-results)
for their use.

<!-- tc: depart synonym-rotation because display format names presentation, not an action to show data -->
After a successful parse of the command line, a value such as
`--prompt '--json'` is caller data, not a switch. If the parse fails, Ravel
searches the argument words for an exact `--json` to choose the error
format. Help, version and the help for a missing verb keep their usual
display format.

### `end-session RESULT`

A harness usually cannot exit by itself when its LLM finishes the task. It
waits for more input. Thus, the caller's prompt tells the LLM to run
`ravel end-session RESULT` when the work is complete. This command sends one
UTF-8 argument, the result, to the live session that encloses it. It also
tells Ravel to stop that session.

How does `end-session` find its session? It takes no session ID and no target
argument. Before the launch, Ravel makes a private
[result channel](#--exit-dir-dir) for the session. Ravel puts the path of its
result file in the `RAVEL_EXIT_FILE` environment variable of the program that
it launches. Each child process gets a copy of its parent's environment, unless
the parent changes it. The table shows the path when each parent leaves it unchanged:

<!-- tc: depart synonym-rotation because the table repeats chapter 1's words, and start names any parent's process creation while launch names Ravel's supervised launch -->
| Process | Which process starts it | Its `RAVEL_EXIT_FILE` |
|---|---|---|
| `ravel start-session` | The caller | None, unless the caller itself runs in a session |
| The harness, which is the managed process | Ravel | A new path that Ravel makes for this session |
| A shell for a command of the LLM | The harness | The same path, inherited from the harness |
| `ravel end-session changes-needed` | That shell | The same path, inherited from the shell. The command writes the result there. |

Each child inherits its parent's path unless its parent changes it.
In a nested session, Ravel sets a new path for the inner harness.

![A caller starts outer start-session without a result path, and its configuration worker has no path. Ravel gives the outer harness an outer path, which its shell and end-session inherit. The shell starts inner start-session with the outer path. The inner harness receives a new inner path, which its end-session inherits. Each end-session writes to its own path. An evaluation harness run gets a separate path and returns its result to the configuration script.](figures/inherited-result-path.svg)

*Figure: Each end-session writes to the path that it inherits from its harness. The inner launch does not change the path of the outer harness.*

[Open the inherited result paths at full size](figures/inherited-result-path.svg).

The book calls this path the
[session-result context](02-actors-and-words.md#three-different-types-of-information).
The [`RAVEL_EXIT_FILE` entry](#ravel_exit_file) shows real paths, also for a
nested session. The verb accepts no settings option, and it reads no configuration
script or settings. `-h` and `--help` show the help of this verb. `--` permits a result
that looks like an option.

What happens after the send? Ravel finds the result in the channel. Ravel
then stops the harness and the rest of its process group, and completes
cleanup. Then `ravel start-session` writes the result on its standard output
and exits 0. Thus, the value that the LLM gave to `end-session` becomes the
result of `ravel start-session`.

The table gives the inputs of `end-session`. Quote `RESULT` so that it
stays one argument.

| Input | Value or effect |
|---|---|
| `RESULT` | One UTF-8 argument. It can be empty, multiline or Unicode, with a maximum of 1,048,576 bytes (1 MiB). |
| `RAVEL_EXIT_FILE` | The inherited path of the live session's private result channel. |
| `--` | Ends the options, so a value that looks like an option can follow as `RESULT`. |
| `-h`, `--help` | Shows help, without a send. |

Ravel keeps the first complete result that it receives. After that result
arrives, Ravel stops the
[harness](02-actors-and-words.md#the-managed-process-and-its-result). Thus,
a second `end-session` and that shutdown are in a race: either can occur
first. For example, another process in the group can send a result before
Ravel stops that process. Ravel keeps the first result, even if the second
command succeeds. The shutdown can stop the second command, or the removal
of the result channel can make it fail.

A successful `end-session` exits 0 and prints nothing. It means only that the channel accepted
the result, or that a valid first result was already present. It does not
mean that the job ended or that the result reached the caller. A
cancellation or a failure of required cleanup still returns no result to
the caller.

`end-session` exits 1, with a text diagnostic on standard error, if the [session-result context](02-actors-and-words.md#three-different-types-of-information)
is missing, empty, stale or invalid. It also exits 1 for an oversized value
or an I/O failure of the send. If the Ravel CLI finds an argument-count or encoding
error, it exits 2. The operating system can set a smaller argument limit
before the executable runs.

> **Fragment.** Standard error of `ravel end-session changes-needed` in a shell outside
> any session, from the checkout build on 2026-10-29. This block omits the
> command and its status, 1.

```text
ravel: end-session: no enclosing Ravel session (RAVEL_EXIT_FILE is unset or empty)
```

See [accept a result only after success](05-running-sessions.md#accept-a-result-only-after-success).

After Ravel detects the sent result, it gives a job that still
runs 2 seconds. Then it sends TERM, waits up to 5 more seconds and uses KILL
if necessary. If the direct child exits, Ravel stops the other group members
before the reap, with no new grace period. Ravel can stop code that
runs after `end-session`.

### `inspect-config`

Use `ravel inspect-config --kind review` before you spend any account
usage. It loads the Lua configuration script, measures its file reads
and checks the programs and skills in place. It calls no route function
or context loader. It runs no harness and writes no skill cache or result
channel. A route function can still choose a different route when a session runs.

Even on success, script output and worker reports can reach
standard error. This also applies with `--json`.

| Option | Effect |
|---|---|
| `--config PATH` | Select a [Lua entry](#configlua) relative to the caller's working directory or by absolute path. Otherwise use normal discovery. |
| `--kind TEXT` | Show that kind, its `otherwise` rule if necessary, or `kind_not_routed`. Limit the skills to the references the report can identify. Keep all namespaces and invalid entries. Without this option show all kinds. |
| `--json` | Write one object with `schemaVersion` 1 on standard output. On failure write the [failure document](#json-failure-document) on standard error. |

Read the text sections in order, or use these fields of the JSON report.

| Section and field | What to check |
|---|---|
| Configuration · `configuration` | The `entry` path, `language`, owner `version`, `modules` and load `reads`. Compare the [file measurements](#json-routing-notice) with the files you expect. |
| Harness entries · `harnesses` | Each [entry](#discovery-and-available-budgets) gives its name, program, adapter, capabilities and the result of the executable search. Availability proves no sign-in. |
| Budgets · `budgets` | `deadline.ms` and `harnessRuns.runs`, each with `from` in its parent object. |
| Kinds · `kinds` | The full list has each `kind` in name order, then `null` for `otherwise` if present. With `--kind` a match through `otherwise` keeps the requested name and gives `"from":"otherwise"`. Check `from` for the rule and `form` for how the rule chooses. See below. |
| Namespaces · `namespaces` | For each source check `name`, `place`, `path`, `origin`, `roots`, `conflict` and any `location` or `refusal`. |
| Skills · `skills` | Check `identifier`, `bareName`, `namespace`, `place`, `file`, `form`, `description`, `descriptionFrom` and `ignoredKeys`. Each hook in `hooks` gives its `event` and `inject` or `run`. A program also has `timeoutMs` and `blocks`. |
| Invalid entries · `invalid` | Check `kind`, `path`, `code` and `reasons`. A namespace adds `name` and `place`. A skill adds `identifier`. An unrelated invalid skill need not prevent your launch. |

For a fixed route, compare `route` with the [Lua fields](#lua-routes).
In `skills` compare the references in `applied`, `available` and
`bareNames` with the actual lists under `delivers`. Check `channels` beside `delivers`.
Check `refusal`, `limitations` and [`fullSkillSupport`](#adapter-limits).
Check [account warnings](#account-warnings) even with no skills.

| `form` under `kinds` | What the report can tell you |
|---|---|
| `route` | The fixed route and checks above. A rejected route can stop the checks before skills. |
| `function` | See `defined` for the source location and `defaultRefusal` for a problem with default skills. The function can replace the defaults. |
| `decision` | Check `ask`, `question`, `sees`, `timeoutMs`, `fallback` and `menu`. Each entry has a `name`, a `when` description and the route checks. A refusal there applies only to that choice. |
| `refusal` | Read the owner's `code`, `message` and `remedy`. |
| `unrouted` | The requested kind has no rule. Read `refusal`. |

For a decision compare `cost.harnessRuns` with `cost.budget`.
Check `warnings` for tool access. With `decision_no_budget` or
`decision_short_deadline`, check the [fallback](#model-decisions)
and any `refusal` before you spend usage.

> **Fragment.** The default rule from the [review check](05-running-sessions.md#check-a-route-before-launch).
> This block omits the `review` route and the rest of the inspection report.

```text
  otherwise
    route: the refusal unknown_kind: Only review is available.
    remedy: Use the kind review.
    refuses as config_refused
```

For a kind other than `review`, this script refuses the request.
The script supplies the owner's code `unknown_kind`. Ravel reports
its own code, `config_refused`.

Status 0 means the report exists, even with refusals. A cache error
or a change to a source can still stop a launch. Bad options, bad
settings or a Rhai entry give 2. An entry or load refusal can give 3.
See [exit statuses](#exit-statuses) for operational failures.

### `preview-session`

Use `ravel preview-session --kind review --prompt-file review-prompt.txt`
to check the request before launch. Use the same working directory,
environment and [options as for `start-session`](#start-session).
The command requires a kind and exactly one prompt source.

Inspect first. Preview evaluates Lua, performs any evaluation harness runs
and saves the selected sources and delivery record. Those runs can use tools
and incur charges.

Preview creates no final result channel. It also does not create the
private plugin that delivers [skills and hooks](#lua-delivery) to
OpenCode Mini at launch. Preview launches no final program
and writes no routing notice.
The script's own output goes to standard error.

The report goes to standard output. With `--json` it is one object with
`schemaVersion` 1. Keep it private. It can show the full task.

| Text section | JSON field and contents |
|---|---|
| Evaluation | `evaluation.configuration` gives `path`, `language`, `version` and `modules`. Check `reads` and `harnessRuns`, the `route` and its reason, and `decision` or `null`. Check account warnings on the route and runs. |
| Command line | `commandLine` gives `program`, `executable`, `resolution` and `args`. [Placeholders](#json-routing-notice) mark text that Ravel inserts. |
| Environment under Command line | `environment.set` gives `name` and `value` pairs. `removed` lists names. Private paths such as `<result channel>` stand for resources that only launch creates. |
| Delivery | `delivery` is `null` without skills. Otherwise check `recordPath`, `mode`, `sources` with namespace, place and digest, and `parts`. Each part gives a `part` and `channel` with `skills` or bare `names`. |
| Delivery files and hooks | `generatedFiles` gives `path` and `holds`. Each item in `hooks` gives `event`, `native`, `matcher` or `null`, `skills` and `blocks`. Read `fullSkillSupport` with the limits. |
| Limitations | Each entry of `limitations` gives `kind` (`gap` or `warning`), `code`, `message` and `alternative`. For `original_prompt_argument`, check for a copy of the task in a visible argument. Use a [marker](#lua-routes). |
| Prompt | Each entry of `prompt` gives `place`, `bytes` and `text`. A harness gets the prepared prompt. A command shows the markers it uses. No marker can mean no prompt. |

In text, read the byte count on each `BEGIN` line. The newline before
`END` belongs to the delimiter. A new launch chooses a fresh caller
block identifier and evaluates the script again. Use the
[delivery record](#skill-delivery-at-launch) to locate the files the
agent must read. Check access separately.

> **Fragment.** The last two arguments in the [review preview](05-running-sessions.md#check-a-route-before-launch).
> This block omits the earlier arguments, the prompt and the rest of the report.

```text
  argument 5: "--"
  argument 6: "<prompt>"
```

The separator `--` ends the options. At launch, the fake reviewer
checks that argument 6 contains the task from the Prompt section.

Status 0 means evaluation and preparation succeeded. It cannot confirm
that the temporary directory works, that the program starts or that a
hook acts. A refusal gives the launch code and status. A Rhai entry
gives `command_language_unsupported`, status 2, as for `inspect-config`.
With `--json` a failure goes to standard error as a failure document.

### `skills hook`

A harness calls `ravel skills hook --delivery PATH --adapter ADAPTER --event EVENT`
when one of the [hook events](#hook-events) occurs. Ravel then runs the
[handlers](#hook-handlers) of the applied skills for that event. The owner
declares the handlers in the skill. All three options are required.

| Option | Value |
|---|---|
| `--delivery` | Absolute path of the delivery record |
| `--adapter` | `claude-code`, `codex` or `opencode` |
| `--event` | One of the [seven events](#hook-events) |

Ravel reads up to 8 MiB of native data on standard input. It converts
that data to the handler's JSON input. It writes the harness's form
of the joined added context or block on standard output, or writes nothing.
For `delegate-start` the instructions for the delegate precede any
added context. For `delegate-reply` no output goes back.

Ravel discards the handler's standard error. If Ravel cannot keep
or recover the private turn state, it can warn on standard error.

Even a bad command line, unreadable record or invalid payload gives
status 0. A failed hook adds nothing and blocks nothing. A successful
exit alone says nothing about the effect. See
[how to check a block](04-write-a-configuration-script.md#check-the-effect-on-the-agent).

### `skills resolve`

`ravel skills resolve` prepares the skill sources of a Rhai configuration.
Which check fits your configuration? Find it in this table:

| Your configuration | How to check the skills |
|---|---|
| The default personal entry resolves to Lua | `skills resolve` gives `command_language_unsupported`, status 2. Use [inspection](#inspect-config) or [preview](#preview-session). |
| No default personal Lua entry, even with a Lua project script | `skills resolve` checks the Rhai settings. A `skills` object with `schemaVersion` 2 or the Lua key `trustedProjectRoots` gives `settings_invalid`. |
| Valid Rhai settings | See [how an agent receives skills under Rhai](05-running-sessions.md#give-the-agent-skills). |

Do you want an agent to read the skill sources of the owner, but outside a
session? `ravel skills resolve` prepares those sources and prints the discovery
instructions. You then give that text to an independent harness.

The command reads the [`skills` object](#settingsjson) of the settings.
Without `sources` in that object, it reads the
[default skill directory](#default-skill-directory) instead. It
evaluates no configuration script, creates no result channel and launches no
harness. It takes no skill name, task, prompt or source override. Ravel reads
no `SKILL.md` file, no frontmatter and no skill name.

Each source is a local directory. Ravel runs no Git or other VCS command and
makes no network request for a source. A checkout of a repository is an
ordinary local source, and a tool outside Ravel makes and updates it.

For each source, the command copies the current bytes of the
whole source directory. The copy leaves out each `.git` and `.jj` entry, at
every level. The command checks each search directory and each mandatory file
in the copy. Then it stores an immutable snapshot of the copy in the cache. It
also stores an immutable descriptor of the directory set. The skill discovery specification
in the repository, `docs/specs/skill-discovery.md`, owns the complete contract.

Each run writes to the cache `$HOME/.cache/ravel/skills/v1`.
Ravel keeps the snapshots and the descriptors after the command, the session
and an upgrade. They also stay after a change or removal of the source and
after a change of the settings. Ravel has no automatic collector and no prune
command.

A snapshot has no write permission. Remove an object manually only
when no reader of it runs. After the removal, the next resolution copies the
source again. When the source is gone, the resolution refuses as
`skill_source_missing`. It does not use another snapshot of that source.

The table gives the inputs and the outputs.

| Form or result | Standard output | Status |
|---|---|---|
| `ravel skills resolve`, delivery enabled | The discovery instructions, with a final newline. | `0` |
| `ravel skills resolve --json`, delivery enabled | One JSON object, with a final newline. | `0` |
| Delivery disabled, plain form | Nothing. | `0` |
| Delivery disabled, `--json` | `{"schemaVersion":1,"status":"disabled"}`, with a final newline. | `0` |
| A settings problem | Nothing. The refusal goes to standard error. | `2` |
| A skill refusal | Nothing. The refusal goes to standard error. | `3` |
| An internal failure, such as `skill_cleanup_failed` | Nothing. The refusal goes to standard error. | `5` |
| The resolution deadline passed | Nothing. The refusal goes to standard error. | `124` |
| INT, TERM or HUP during the resolution | Nothing. The refusal goes to standard error, and Ravel raises the same signal again. | `130`, `143` or `129` |

Delivery is disabled when a resolution has no source and no mandatory file:

- `"sources": []` with no mandatory file disables delivery.
- Without `sources`, a default skill directory that supplies no source disables delivery.
- Without an absolute `HOME`, Ravel reads no settings and no default skill directory.

A disabled resolution creates no cache.

With `--json`, a resolved object holds these members:

| Member | Value |
|---|---|
| `schemaVersion` | `1`. |
| `status` | `"resolved"`. A disabled object holds only `schemaVersion` and `status`. |
| `descriptorPath` | The absolute path of the retained `directories.json`. |
| `sources` | One record for each source, in configured order or in the byte order of default source IDs: `id`, `type`, `resourceDigest`, `snapshotRoot` and `originPath`. |
| `directories` | One record for each search directory: `source` and the absolute `path`. A repeated path appears once, at its first position. |
| `mandatory` | One record for each mandatory file, in configured order: `source` and the absolute `path`. |
| `instructions` | The discovery instructions, without the final newline of the plain form. |

The descriptor holds the same `schemaVersion`, `sources`, `directories` and
`mandatory`. The name of its directory is the SHA-256 digest of its bytes. The
`resourceDigest` of a source is the SHA-256 digest of the manifest of its
snapshot. Two sources with the same content share one snapshot, and each
source keeps its own record.

The discovery instructions give each path as a JSON string literal. They list
the search directories, the mandatory files in order and the descriptor path.
Then they tell the agent how to read mandatory files, find skills, report
problems, recover after a compaction and brief a delegate. They hold no task,
and no instruction that ends a session. The instructions are the same text that a launch
puts before the task of the caller.

Each run captures current bytes. A run reuses a stored snapshot only when the
new copy has the same content digest. An edit of a local source therefore
gives a new snapshot, and an earlier snapshot keeps its bytes.

Do not change a local source while Ravel copies it. Ravel examines each entry
two times: when it lists the entry, and after it copies the entry and its
directory. When the entry, its type, its identity, its size or a change time
is different, the run refuses as `skill_source_changed`. Then try again.

This check does not make a copy atomic. An edit that restores the size and both
change times is not visible to it. A successful second run does not prove that
the first copy was atomic.

Ravel reads back the copy in the cache and compares it with the source. The
filesystem of the cache can fail to keep two names apart, for example `A.md`
and `a.md` on the default macOS volume. It can also change the spelling of a
name, for example to another Unicode normalisation form. Then the run refuses
as `skill_resource_invalid` and names the paths. Ravel never writes one entry
over another, and it never changes a name. A filesystem that keeps both names
keeps both.

Ravel examines each directory on the path to the cache:

| Directory | Condition |
|---|---|
| Each directory on the path | It belongs to your account or to root. |
| Each directory on the path | Other accounts cannot write it, unless it is sticky and your account owns its entry. |
| The cache root and its directories | Other accounts have no access. |

Ravel keeps the cache directories open while it writes. Before it adds an object, it
checks that the path still reaches the same directory.

<!-- tc: depart synonym-rotation because fixed describes an unchanging route or bound, while repair restores a damaged resource -->
Two runs can add the same object at the same time. A reader sees no object or
a complete object. A run that finds an object with the same name reads all of
it again.
When the object holds other content, the run refuses as `skill_cache_corrupt`.
Ravel does not repair the object, because other readers can use it.

These skill refusals have stage `skills` and status 3:

| Code | Cause | Remedy |
|---|---|---|
| `skill_source_missing` | A source directory or a configured search directory does not exist. Or a mandatory file names a source that the default skill directory does not hold. | Restore or install the source, or change the settings deliberately. |
| `skill_directory_invalid` | The installation record is invalid, or an entry of the default skill directory is not a source. | Remove or repair the entry, or reinstall the package that installed it. |
| `skill_source_changed` | A local source changed while Ravel copied it. | Stop all changes to the source, then try again. |
| `skill_mandatory_invalid` | A mandatory file is missing, unreadable, not a regular file or not UTF-8. Two references can also lead to the same saved file. | Restore the file as UTF-8 text, or change the reference. |
| `skill_resource_invalid` | An entry that a snapshot cannot keep exactly. Examples are an absolute link, a link to a missing target, a link in a cycle and a link out of the source. A special file, an unreadable file and a name that is not exact UTF-8 or holds a control character also give this refusal. So do two names that the filesystem of the cache cannot keep apart, and a name whose spelling it changes. | Repair, rename or remove the named entry. |
| `skill_access_unavailable` | A source overlaps `$HOME/.config/ravel`, the settings file, the skill cache or the result channel of an enclosing session, also through a symbolic link. A launch also refuses a source that overlaps the directory of its configuration entry. | Move the source. |
| `skill_limit_exceeded` | A count or a size passes a [bound of a resolution](#bounds-deadline-and-cancellation). At launch, the prepared prompt is more than 1,048,576 bytes. | Configure fewer or smaller sources, files or directories, or give a smaller task that refers to other files. |
| `skill_cache_unavailable` | Ravel cannot use the cache. Examples are a permission and full storage. A directory on the path that another account can write, and a link on the path that changed during the run, also give this refusal. | Make the cache a private writable directory of your account, or free storage. |
| `skill_cache_corrupt` | A stored object does not hold the content that its name identifies. | Stop its readers, then move it out of the cache or remove it, and resolve again. |

A failed resolution leaves no partial descriptor. Complete snapshots and
descriptors can remain, for example after cancellation just after storage.
A later resolution can reuse them. Ravel removes its own private temporary directories,
and no other temporary directories. A failure of that removal after a
successful run is `skill_cleanup_failed`, status 5. After a refusal, the
refusal keeps its code and also reports the failure.

A run that stops because of a signal such as KILL can leave a temporary
directory. Remove it only when no Ravel run is active.

#### Default skill directory

Do you install skill sources with a package manager? Then Ravel can read
them with no settings. A package, such as a Homebrew formula, exposes its
source in the default skill directory.

Lua includes that directory unless `skills.defaults` is `false`. Rhai uses it only when the
settings omit `skills.sources`. In Rhai, `"sources": []` disables it.
See [how to choose a source](04-write-a-configuration-script.md#select-skills-by-identifier).

Ravel finds the directory through its installation record, the file
`share/ravel/installation.json` below `PREFIX`. `PREFIX` is the parent of the
directory that holds the canonical path of the Ravel executable. The record
is a JSON object with exactly these members:

| Member | Value |
|---|---|
| `schemaVersion` | The integer `1`. |
| `skillDirectory` | The absolute UTF-8 path of the default skill directory. It has no empty segment, `.`, `..`, tilde, control character or separator at the end. |

The Homebrew formula writes the record at installation.
It sets `skillDirectory` to `$(brew --prefix)/share/ravel/skills`,
for example `/opt/homebrew/share/ravel/skills`.

The release archives and `task install` write no record, because only the
installation knows its prefix. A build in `target` and a copied executable
also have no record. Such an installation has no default skill directory.
Name the sources in the settings. Lua can also use owner and trusted project skills.

An absent record is valid. A record must be a regular file with
one UTF-8 object of the stated form and no repeated member.
Rhai refuses a bad record as `skill_directory_invalid` unless
`sources` replaces the default. Lua skips the record with
`defaults` set to `false`. Otherwise Lua can list the problem
under `invalid` and continue. A request for a missing skill
can then give `skill_not_found`.

Ravel lists the default skill directory at each resolution. An absent
directory supplies no source and refuses nothing. The table gives the result
of each entry:

| Entry | Result |
|---|---|
| A name that starts with `.`, such as `.DS_Store` | Ravel ignores it. |
| A directory that has a valid source ID as its name and holds `skills`, `craft` or both | A source. The entry name is its ID. |
| A symbolic link whose chain ends at such a directory | A source, as above. |
| A directory that holds neither `skills` nor `craft` | Ravel refuses it. |
| A name that is not a valid source ID | Ravel refuses it. |
| A regular file, or another object that is not a directory | Ravel refuses it. |
| A link to a missing target, or a link in a cycle | Ravel refuses it. |

A bad entry gives `skill_directory_invalid`, status 3.
In Lua it stops a session only if the skill selection names that namespace.
Inspection still lists the problem.
Remove the entry, or reinstall the package that installed it.
`brew cleanup --prune-prefix` removes a Homebrew link to a missing target.

The search directories of a default source are `skills` and `craft`, in that
order, where each exists. Its source path is the path of the entry. Default
sources follow the byte order of their IDs. A refusal about a default source
names its entry path in place of a settings location.

In Rhai, a mandatory file can name a default source by its ID. An ID that the
directory does not hold refuses as `skill_source_missing`. The
[JSON routing notice](#json-routing-notice) of a launch gives the directory as
`skills.defaultDirectory`.

An upgrade of a package can remove its source for a short time. A resolution
in that interval delivers the other sources. A mandatory file in the absent
source refuses as `skill_source_missing`. The default skill directory belongs
to the installation, not to a `HOME`, so a separate `HOME` receives the same
default sources.

A package keeps each source intact. It installs the source as a private copy
and adds a relative directory symlink to that copy. A Homebrew formula uses
these paths in its keg:

| Path in the keg | Content |
|---|---|
| `libexec/skill-sources/ID/` | The private copy of the source, with its executable bits and its links. |
| `share/ravel/skills/ID` | The relative directory symlink `../../../libexec/skill-sources/ID`. |

Homebrew links the symlink into the default skill directory as one entry. Do
not install a real source directory under `share/ravel/skills`. When another
keg links into the same directory, Homebrew can replace that source with links
to its individual files. Those links go out of the source, so capture of that source
gives `skill_resource_invalid`. In Rhai this stops the whole resolution.

#### Bounds, deadline and cancellation

Each resolution has fixed count and byte bounds. A value equal to a bound
passes. A larger value refuses as `skill_limit_exceeded`, status 3.

The refusal gives the value, the bound and the subject. Its `bound` member holds
the name and the value of the bound. Ravel never truncates a file, omits a
directory or a mandatory file, or disables delivery to meet a bound.
See [how an agent receives skills](05-running-sessions.md#give-the-agent-skills).

| Subject | Bound | `bound.name` |
|---|---|---|
| Sources | 16 in Rhai, 64 in Lua | `skillSources` |
| Search directories, in all sources together | 256 | `skillSearchDirectories` |
| Mandatory files in Rhai | 256 | `skillMandatoryFiles` |
| One mandatory file in Rhai | 65,536 bytes | `mandatoryFileBytes` |
| Namespaces in the Lua list | 256 | `listedNamespaces` |
| Applied skills in Lua | 64 | `appliedSkills` |
| Available skills in Lua | 1,024 | `availableSkills` |
| Namespaces for bare names in Lua | 64 | `bareNameNamespaces` |
| One applied skill file in Lua | 65,536 bytes | `appliedSkillFileBytes` |
| Lua delivery record | 1 MiB | `deliveryRecordBytes` |
| One regular file of a source | 16,777,216 bytes (16 MiB) | `resourceBytes` |
| The regular files of one source | 134,217,728 bytes (128 MiB) | `sourceBytes` |
| The regular files of all sources | 536,870,912 bytes (512 MiB) | `totalSourceBytes` |
| The entries of one source, with directories and links | 20,000 | `sourceEntries` |
| The Rhai descriptor | 1,048,576 bytes | `descriptorBytes` |
| The discovery instructions or Lua preamble | 1,048,576 bytes | `preambleBytes` |
| Prepared prompt | 1,048,576 bytes | `preparedPromptBytes` |
| Codex developer message | [Platform argument limit](#lua-delivery) | `argumentBytes` |

For Rhai, Ravel checks the three counts before it copies a file. It
checks the other bounds during the copy, and it stops at the first entry or
file that passes a bound. Then the value in the refusal starts with "at
least", because Ravel did not count the rest of the source. Each source adds
its bytes to the total, also when two sources name one directory. Ravel
checks the descriptor and the discovery instructions before it stores the
descriptor.

The setting `skills.resolutionTimeoutMs` bounds one complete resolution: the
copy, the checks and the storage. Its default is 120,000 ms. When that time
passes, the run refuses as `skill_resolution_timeout`, status 124. The
refusal gives the deadline and its origin. It also gives the source and the
operation that were active. Raise the setting for valid sources on slow
storage.

Ravel examines the time between operations: at each entry, at each block of
64 KiB of a copy and at each entry of a check. Ravel cannot interrupt one
operating-system call that storage holds. The refusal then comes after that
call returns.

An INT, TERM or HUP signal during a resolution stops it at the next
examination. Ravel removes its private temporary directory, and it never
leaves a partial descriptor. A signal that arrives after Ravel stores the
descriptor still cancels the resolution. The complete descriptor then stays,
as after any other refusal. The refusal is `skill_resolution_cancelled`,
with status 128 plus the signal number. Ravel then raises the same signal
again, so the caller sees that signal.

| Signal | Status of `skill_resolution_cancelled` |
|---|---|
| INT | 130 |
| TERM | 143 |
| HUP | 129 |

A signal that arrives before another refusal has priority over that refusal. The
report keeps the other refusal as the original failure. At launch
the resolution deadline applies before evaluation for Rhai and
after evaluation for Lua.

### Lua skill names and sources

A skill identifier, such as `team:review`, has a namespace before the
colon and a bare name after it. The namespace `team` names the source.
The bare name `review` names one skill there.

If `team:review` is missing, run `ravel inspect-config` in the launch
directory. Look for `team` under Namespaces and `team:review` under
Skills. Use the [entry rules](#configlua) to check project trust.
See [how to select skills](04-write-a-configuration-script.md#select-skills-by-identifier).

| Source | Namespace and roots |
|---|---|
| Owner | Each real directory in `$HOME/.config/ravel/skills` supplies its own name and root. For example, `team/review.md` supplies `team:review`. Ravel follows no link for `skills` or for `team`. |
| Installed | Each entry in the [default directory](#default-skill-directory) supplies its name. Ravel uses `skills` then `craft` where present. `skills.defaults: false` excludes the installation only. |
| Configured | Each local [source record](#settingsjson) supplies its `id` and `roots`. Lua adds these sources to the installed ones. |
| Project | Each trusted `.ravel/skills` is a root. The nearest such directory gives `project-1`, the next gives `project-2` and so on. A different working directory can change these names. |

A source ID and a bare name each start with a lowercase ASCII letter.
Use 1–64 characters, in groups of lowercase ASCII letters and digits
with single hyphens between groups. Two sources for one namespace
cause `skill_namespace_conflict` if the skill selection names it.

Ravel reads the immediate entries of a root. It ignores dot names.
A regular `NAME.md` is a file skill. A directory `NAME` with a regular
`SKILL.md` is a directory skill. Only a directory skill can have hooks or
resources.

A resource path is relative to the directory of its skill. Even `../` can work
if the path stays in the source. A permitted link counts as its target.
[Hook paths](#hook-handlers) have stricter rules.

Ravel does not seek more skills inside a directory skill. Other entries appear in
inspection with a reason. Two entries for one identifier make it invalid.

### Skill metadata

For `team:review`, save the guide as UTF-8 in `team/review/SKILL.md`.
A hook can then name an adjacent file.

> **Fragment of `SKILL.md`.** This fragment omits the guide and `reminder.txt`.

```yaml
---
name: review
description: Check a change to the parser.
hooks:
  prompt:
    inject: reminder.txt
---
```

The optional metadata starts with `---` on the first line and ends
with another `---` line. Use one YAML 1.2 object of at most 65,536
bytes between those lines. Empty metadata, anchors, aliases, tags and
repeated keys invalidate the skill.

| Key | Rule |
|---|---|
| `name` | Optional string equal to the bare name. The path determines identity. |
| `description` | String of 1–1,536 characters after Ravel trims white space and replaces each run with one space. Inline Markdown stays. |
| `hooks` | One [handler](#hook-handlers) per declared event. A file skill with this key is invalid. |
| Other keys | Inspection lists them under `ignoredKeys`. They have no effect, even `paths`, `harnesses` and `disable-model-invocation`. |

Only an absent `description` takes the first paragraph of the body.
Ravel skips initial blank lines, headings with `#` and line-start HTML
comments. It takes the next run of nonblank lines. A code fence, list,
table row, quote or HTML tag at its start gives no paragraph.
A missing or invalid description makes the skill invalid. See
[the two skill files](04-write-a-configuration-script.md#write-the-two-skills).

### Lua skill selection

A Lua configuration script gives each session a skill selection in three
lists. An applied skill is one that the agent follows for the whole
session. An available skill is one that the agent reads when the task
needs it. For a review, apply a rule that you need every time, and offer
guides for specific tasks.

These fields work on both the configuration table
and a [route](#lua-routes). The route replaces each list it supplies
in full. An absent list uses the configuration default, otherwise
an empty list. An explicit `{}` clears that default.

| List | Values and order |
|---|---|
| `applied` | Identifiers or `NAMESPACE:*`. Ravel expands each pattern in place in byte order of bare names. Overlap keeps the first place. The agent follows the whole skill and its hooks run. |
| `available` | Same references. Ravel offers the skills once each in identifier byte order and omits any already applied. The agent reads them as needed. Their hooks do not run. |
| `bare_names` | Namespaces whose delivered skills answer bare names. Their order gives no priority. This field selects no skill by itself. |

A repeated literal reference within a list gives `config_invalid`
on a fixed route. In a route that a function returns the same
mistake can give `selection_malformed`.
A pattern includes invalid skills too. For example, `design:*` includes
the experimental `design:decomposition-design`. Select individual
guides to exclude it.

Ravel also offers the nearest project definition of each bare name,
even with empty lists. A skill already applied stays applied.
An invalid nearer definition stops the launch.
That project definition answers the bare name first. Explicit qualified
choices keep their identity and applied hooks.

For other bare names, two
answers give `skill_bare_name_conflict`. The agent reads the bare-name map.
Ravel does not search the task for names. See
[how to select by identifier](04-write-a-configuration-script.md#select-skills-by-identifier).

### Hook events

A **hook** lets an applied skill act when the harness reports an event.
For example, a question check can stop a dialog before you see it.
An ordinary question in prose reaches only the reply check. Use the
[handler rules](#hook-handlers) to choose the response.
See [how to choose an event](04-write-a-configuration-script.md#choose-a-hook-for-an-event).

| Event | When and what it can do | Claude Code and Codex | OpenCode |
|---|---|---|---|
| `session-start` | Add context at startup, resume, clear or compaction | `SessionStart` | First context for that start or change |
| `delegate-start` | Add context for a new child agent | `SubagentStart` | Child prompt and first context |
| `prompt` | Add context when the model takes new human input | `UserPromptSubmit` | Root message ID identifies the input |
| `after-write` | Add context after a successful file tool change | `PostToolUse` for Claude Code `Write`, `Edit` or `NotebookEdit`, or Codex `apply_patch` | Match the file call and success by ID. Supply context on the agent's next request. |
| `question` | Block a structured question before the dialog | `PreToolUse` for `AskUserQuestion` or Codex `request_user_input` | Before the `question` tool runs |
| `reply` | Hold the end of the turn for one correction | `Stop` | Final parent check in `experimental.idle` after child work |
| `delegate-reply` | Observe a delegate's final reply | `SubagentStop` | Final child idle and that child's context |

The table gives the intended effects. Check [adapter limits](#adapter-limits)
before you rely on one. A shell write can bypass the file tool.
An available skill has no active hook until the configuration script applies it.

### Hook handlers

In a directory skill, `hooks` maps each event to one handler.
For example, `reply: {run: [bin/check, reply]}` asks the program
`bin/check` to examine a reply. Use exactly one action.

| Action | File and arguments | Result |
|---|---|---|
| `inject: PATH` | Regular UTF-8 file relative to the skill directory, at most 10,000 characters | Adds the file text. Only the four context events accept it. |
| `run: [PROGRAM, ARGUMENT, …]` | Regular executable file relative to the skill directory. Ravel passes the arguments unchanged without a shell. | Receives one JSON object on standard input. It runs in the event's working directory, in a process group of its own. It inherits the environment that the harness gives `ravel skills hook`. |

For either action use a nonempty relative path without control
characters. Each segment must have a name. Neither `.` nor `..`
is valid as a segment. Supply each argument as a string.

Only `run` accepts `timeoutMs`, an integer from 1,000 to 60,000,
default 10,000. An unknown event or handler key, wrong action or
missing resource invalidates the skill. At launch a handler that the
route cannot carry gives `skill_hook_unsupported`. At the event a
timeout, nonzero exit or bad output adds nothing and blocks nothing.

| Input field | Value in the handler's JSON object |
|---|---|
| `schemaVersion`, `event` | Integer 1 and the portable event name |
| `skill`, `skillDirectory` | Qualified identifier and absolute directory in the saved copy |
| `harness`, `sessionId`, `delegateId`, `model` | Adapter, harness session ID, delegate ID and model. Each is a string or `null`. Outside a delegate its ID is `null`. |
| `cwd`, `source` | Event working directory and, for `session-start`, `startup`, `resume`, `clear` or `compact` when known. Otherwise `source` is `null`. |
| `paths` | Array of absolute paths for `after-write`, empty otherwise or with no paths |
| `questions` | For `question`, an ordered array. Each object has `header` (string or `null`), `question` (text) and `options` (ordered array, possibly empty). Each option has `label` and nullable `description` and `preview` strings. Otherwise `questions` is `null`. |
| `reply` | Reply text for either reply event when available, otherwise `null` |
| `texts`, `afterBlock` | Visible texts and the prior block check for `reply` only. Both are `null` for all other events, even `delegate-reply`. |

For a Claude Code reply, Ravel looks for the model in the last
1 MiB of the transcript. Make your handler accept a missing value.

Write nothing for no effect. Otherwise write one JSON object with
exactly the key for the event on standard output. Keep output within
256 KiB. Only `run` can request a block.

| Event | Accepted output and effect |
|---|---|
| `session-start`, `delegate-start`, `prompt`, `after-write` | `{"context":"Check the tests."}` adds up to 10,000 characters. Ravel joins contributions in applied order with a blank line between them. |
| `question`, `reply` | `{"block":"Explain the choice."}` requests a block. The message has 1–10,000 characters. |
| `delegate-reply` | Ravel ignores output. |

[`skills hook`](#skills-hook) translates the handler output for the harness.
All handlers run in applied order. For each event, Ravel declares one native hook to the harness.
The timeout of that hook is the sum of the `run` timeouts, plus five seconds. The direct Claude Code and Codex adapters round
a fractional total up to a whole second. For example, 7,500 ms
becomes 8 seconds and 5,000 ms stays 5 seconds.

When the joined added context exceeds 10,000 characters, Claude Code
gives the model a file path and a preview.

Native delivery includes `delegate-start` even without a handler
for that event. For a `reply` check, the direct adapters also
use `prompt` and `delegate-reply` to track the turn.
The hooks name the real path of `ravel`. If you remove that
executable during the session, the hooks cannot run.
See [how to choose an event](04-write-a-configuration-script.md#choose-a-hook-for-an-event).

### Question and reply blocks

A question block stops the tool before the dialog. The model receives
the reason and can ask again. Every new tool call gets a new check.
A reply block leaves the visible text in place. The model receives
the reason and can add a correction before the turn ends. Ravel joins
the reasons into one message with each skill identifier in applied order.

The message starts with Ravel's own line: `Ravel: an applied skill blocked
this question.` or `Ravel: an applied skill held the end of this turn.`

A **turn** starts when the model takes human input with no turn open.
Tools, extra input during that work, delegate answers and a correction
belong to the same turn. A normal end waits for the work and the final
check. The human can also cancel the turn.

| Field on `reply` | How to use it |
|---|---|
| `texts` | Check the visible texts in order, even those before tools. Only public text counts. After a block, check only the correction texts. If history is incomplete or the boundary is outside the last 8 MiB, use `reply` alone when `texts` is `null`. |
| `afterBlock` | `false` permits one block for this turn. `true` means a block already acted or Ravel cannot exclude one. Handlers still run but further blocks have no effect. On direct Claude Code and Codex an owner's separate stop block also counts. |

A block message does not prove that the harness stopped the dialog
or kept the turn open. Check [the effect on the agent](04-write-a-configuration-script.md#check-the-effect-on-the-agent).

### Adapter limits

A harness adapter is Ravel's code for one supported harness. It builds the
launch of a harness route and delivers its skills and hooks through the
channels of that harness. Each adapter has limits, and this entry lists them.
See [what each harness can do](04-write-a-configuration-script.md#check-what-each-harness-can-do).

Use `ravel inspect-config` for a fixed route. Use `ravel preview-session`
for the selected route. For an applied hook, read `fullSkillSupport`.
Check `given`, `condition` and `message` together. A true value means
the adapter can carry the handlers under those conditions. Without
an applied hook the field is `null`.

Read `limitations` even when the value is true. A delivery can succeed
while a check has no effect. See [the trials and their limits](04-write-a-configuration-script.md#check-the-effect-on-the-agent).

| Route | Code and action |
|---|---|
| Command | `prompt_compaction` and `prompt_delegates`. A summary or a delegate can lose the instructions. Supply the record again. Applied hooks require a harness route. |
| Command, Claude Code or Codex | `native_skill_shadowing`. Remove a duplicate native skill or check which file the agent reads. |
| All three adapters | `after_write_shell`. Check shell edits separately. For `question_tool_offered`, check that the structured tool exists in this mode. For `resume_outside_ravel`, launch through Ravel again. |
| Claude Code and Codex | `hooks_turned_off`. Enable hooks in the harness. |
| Claude Code | `workspace_trust_hooks`. Hooks need workspace trust. `native_plugin_hooks_twice` can mean two checks. Remove the duplicate. |
| Claude Code | `native_plugin_replaced`. Ravel supplies a plugin for each namespace with available skills. Claude Code skips its own plugin of the same name for this session. With `skill_listing_budget` check the record for descriptions the list omits. |
| Claude Code | `transcript_lag`. Check late texts at the end of the turn. Only offline checks cover a silent delegate cancellation or new work before the verdict returns. |
| Codex | `hook_trust_hash`. Check hook effects after upgrades. For `login_shell_output` keep the login shell silent on standard output. |
| Codex | `developer_message_argument`. Check the argument size. For `native_skills_only` use the delivered catalogue. For `delegate_developer_message` check for a role that replaces the message. |
| Codex | `block_message_spill`. Keep the reason short. Above about 2,500 tokens Codex can give the model a file path. |
| OpenCode Mini | Mini is the interactive interface of OpenCode. `server_plugin_required`. Check that the standalone server loads Ravel's plugin and gives each agent its skill instructions. For `idle_callback_required` check that the experimental callback can delay completion. Only offline checks cover resume and clear in Mini 2.5.1. |

For direct Codex check these gaps before you choose the route.
If you need a particular effect, test it on the installed version.

| Code | Risk and check |
|---|---|
| `parent_reply` | A late answer, cancellation or new input can escape the verdict. Wait for delegates and check the final reply. |
| `reply_compaction` | A summary can lose part of a block message. Check the correction. |
| `delegate_compaction` | A delegate can lose instructions or its skill selection. Ask it to read the record again. Check file access separately. |
| `pending_write_compaction` | A summary can lose both the tool result and the feedback. Check the edit again. |
| `revised_question` | Only Plan mode offers the tool. The trials did not establish that the dialog shows only the revised question. Check the actual dialog. |

### Skill delivery at launch

#### Lua delivery

A review can apply a rule and offer a guide. After evaluation Ravel
resolves the [skill selection](#lua-skill-selection). Only sources that
supply selected skills need a copy. Each copy includes the whole
source. The [snapshot checks](#skills-resolve) apply to resources too.
Do not put secrets in those directories.

Installed and configured sources must stay separate from the
configuration directory, settings file, cache and known result channels.
Owner namespaces and project skill directories can be next to their
respective scripts. Keep them separate from the cache and result channel.
Check [project trust](#configlua) even with an explicit script.

With no skills the prepared prompt equals the caller's prompt.
There is no delivery record. Otherwise `RAVEL_SKILL_DELIVERY` points
to `$HOME/.cache/ravel/skills/v1/deliveries/DIGEST/delivery.json`.
The file persists. The digest identifies the files in the directory.
The record contains no caller task.

| Record field | Value |
|---|---|
| `schemaVersion` | Integer 1 |
| `applied` | In applied order, each `id` with absolute `file` and `directory`. A file skill has `null` for the directory. |
| `available` | The same fields plus `description`, in identifier order |
| `bareNames` | Each `name` with its `id`, in name order |
| `hooks` | Each `event` and `skill` with an absolute `inject` path or a `run` vector with an absolute program and `timeoutMs` |
| `instructions` | The whole preamble, with the rules, applied bodies, catalogue and bare names |

A harness route puts a short reference to the record before the caller
block. The adapter supplies the rest.

| Harness | How it gets the skill instructions |
|---|---|
| Claude Code | The system file gives the rules. For each namespace with available skills, a plugin lists those skills for this session. |
| Codex | Developer message and delegate hook |
| OpenCode Mini | Ravel creates a plugin for this job. The standalone server uses it to give each agent the instructions and run hooks. |

Check that the harness and its delegates can read the record's
directory and the saved source trees, with their resources.
OpenCode handles this access separately from the route's extra
directories. An empty skill selection, a command route or a decision
gets no such OpenCode grant. Check the sandbox and its denials.
See [how to check delivery](04-write-a-configuration-script.md#check-the-delivery-before-launch).

A command route puts the whole preamble
before the block at `ravel.prompt`. See [markers](#lua-routes) to
separate the parts. The block has the same delimiters as for Rhai below.

Give each delegate the record, the same obligations and read access
to the copies. Keep the parent's result instructions private.
Forbid delegates to send that result. After compaction or in a new
model context, read the same record again. Report an ambiguous name or a
missing resource before work that needs it.

Each prompt has a 1 MiB limit. On Linux allow 131,072 bytes per
argument with its final NUL. On macOS the arguments and environment
share `ARG_MAX`. Also check [skill bounds](#bounds-deadline-and-cancellation).

#### Rhai delivery

When the settings enable skill delivery, `start-session` reads them,
the caller inputs and the script entry first. Then it captures and
checks the sources as [`skills resolve`](#skills-resolve) does.
A skill refusal here prevents the start of the worker, script evaluation,
result channel allocation and the managed launch.

Check that the sandbox lets the agent and its delegates read
the descriptor directory and each `snapshotRoot`, with its resources.
See [how an agent receives skills](05-running-sessions.md#give-the-agent-skills).

A launch also protects the directory of the selected configuration entry. A
source that overlaps that directory refuses as `skill_access_unavailable`.
With `--config`, that directory can be outside `$HOME/.config/ravel`.

The prepared prompt has these parts, in this order:

1. The discovery instructions that `skills resolve` prints.
2. An empty line, then the line `Caller task`.
3. The line `BEGIN RAVEL CALLER TASK NONCE`.
4. The bytes of the caller's prompt, unchanged.
5. A newline, then the line `END RAVEL CALLER TASK NONCE`, with a final
   newline.

`NONCE` is 32 lowercase hexadecimal digits from the random source of the
operating system. The nonce occurs only in the two delimiter lines. When it
occurs elsewhere in the prompt, Ravel chooses a new nonce. After
16 unsuccessful attempts it gives `random_unavailable`, status 5.
The newline before
the last delimiter line belongs to the delimiter, also when the caller's prompt ends
with a newline. An empty caller prompt gives an empty block, and the discovery
instructions stay.

The prepared prompt has a maximum of 1,048,576 bytes. A larger prepared
prompt refuses as `skill_limit_exceeded`, and the message gives both byte
counts. Ravel never truncates the task and never omits a directory.

This table gives each place where a launch delivers the prepared sources:

| Place | What it holds |
|---|---|
| `request.prompt` | The prepared prompt |
| `request.originalPrompt` | The caller's prompt alone |
| `request.skills` | `descriptorPath`, `sources`, `directories` and `mandatory`, as in the descriptor |
| [`RAVEL_SKILL_DIRECTORIES`](#managed-process-environment) | The descriptor path, in the managed process and in each harness run |
| The JSON routing notice | The [`skills` member](#json-routing-notice) |

Ravel does not change the arguments that the script selects. A script that
ignores `request.prompt` does not deliver the directories.

A source that overlaps `$HOME/.config/ravel`, the settings file, the skill
cache or the result channel of an enclosing session also refuses as
`skill_access_unavailable`, status 3.
See [the source checks](#skills-resolve). File modes make the snapshots read-only.
Ravel does not restrict the other access of the managed process to the cache.

## Exit statuses

Your program ran `ravel start-session` or `ravel end-session` and received an
exit status. What does it mean, and what do you do next? Find the status in
the table below. The status is the exit status of the Ravel CLI, not the exit
status of the managed process.

[Inspection](#inspect-config) and [preview](#preview-session)
return 0 for a report. Check its contents before launch. A failure
uses the relevant status below. [Hook dispatch](#skills-hook) returns
0 even on failure.

`ravel skills resolve` uses only 0, 2, 3, 5, 124 and 128 plus a signal
number, with the meanings in [its section](#skills-resolve).

For `start-session`, accept the result on standard output only when the final status
is 0. Neither the exit status of the managed process nor an earlier
successful `end-session` decides the result of the enclosing session.

Status 0 needs complete **cleanup**. In cleanup, Ravel stops the processes
that remain in the process group of the managed process. Ravel reaps the
managed process, which collects its exit status from the operating system.
Ravel then confirms that the group is gone and removes the private result
channel.

Cancellation has priority over an original failure. Failed harness cleanup
can replace an evaluation deadline with `harness_cleanup_failed`, status 5.
After evaluation, an original failure keeps its status if later cleanup also fails.
Required cleanup failures prevent success. All applicable cleanup
reports stay as diagnostics. See
[outcome priority](05-running-sessions.md#interpret-the-exit-status).

| Status | Meaning and next action | Taught in |
|---|---|---|
| `0` | `start-session` wrote the sent result unchanged to standard output and flushed it. This occurs after the reap, the confirmed absence of the group and the required cleanup. An empty result is valid. A later nonzero exit of the managed process does not make the sent result invalid. Ravel does not interpret the result. Interpret it with the caller's convention. For `end-session`, status 0 confirms only that it sent the result, or that a valid first result was already present. An explicit help or version request also gives status 0. | [Accept a result](05-running-sessions.md#accept-a-result-only-after-success) |
| `1` | `start-session` reports `session_result_missing`, even when the managed process exits 0. For `end-session`, status 1 means that it could not send the result. For example, the session-result context was missing, empty or stale, or the value was too large. Check that the call occurs inside a live session. A missing result is not an empty result. | [The sent result and its absence](05-running-sessions.md#accept-a-result-only-after-success) |
| `2` | Malformed command-line input or settings, an unusable `--exit-dir`, or a withdrawn confinement flag. Without a verb, `ravel` prints help with this status. Correct the named input or setting before you try again. <!-- tc: depart synonym-rotation because fixed describes an unchanging route or bound, while correct changes an input --> | [Caller inputs](05-running-sessions.md#supply-the-prompt-and-caller-data), [what the managed process receives](05-running-sessions.md#know-what-the-managed-process-receives) |
| `3` | The configuration script refused, or Ravel could not accept its entry, behaviour, shape or selection result, or the selection context. Evaluation bounds and a `start-session` inside an evaluation harness run also use 3. No fallback route runs. Read the code, the stage and the remedy. For `config_refused`, also read `configCode`. Skill-source, resource and cache refusals also use 3. Read their `skills` stage and remedy. | [Select or refuse](04-write-a-configuration-script.md#select-a-command-or-refuse) |
| `5` | A worker or supervision failed, or the result was invalid. Required cleanup or terminal recovery failed, a group survived, or the result output failed. A failed worker re-execution, identity mismatch or evaluation harness cleanup also gives 5. Retain the diagnostics, repair the installation or the named resource, and discard any partial result bytes. | [Operational diagnostics](05-running-sessions.md#read-notices-separately-from-results) <!-- tc: depart synonym-rotation because repair restores a resource, while correct also describes a valid value --> |
| `124` | The evaluation of the configuration script passed its deadline, and Ravel launched no managed process. Examine the work of the script before you increase `timeoutMs` or `--timeout-ms`. Failed harness cleanup or cancellation can replace this outcome. The deadline does not limit the managed process. Skill resolution has a separate deadline, `skills.resolutionTimeoutMs`, and reports `skill_resolution_timeout` with 124 before Rhai evaluation or after Lua evaluation. | [Bounds](04-write-a-configuration-script.md#set-bounds-and-environment-grants-in-the-settings) |
| `126` | The selected program is not executable, or the launch failed before the runner reported the start, for a reason other than ENOENT. Check the permissions, the format, the interpreter and the execution environment. Retain any recovery reports. | [Program resolution](05-running-sessions.md#supply-the-prompt-and-caller-data) <!-- tc: depart synonym-rotation because the start is the runner's named report, while launch names process creation --> |
| `127` | Ravel did not find the selected program, or the launch failed with ENOENT before the start. A script that exists can have a missing interpreter. Check `PATH`, the selected path and the interpreter. | [Program resolution](05-running-sessions.md#supply-the-prompt-and-caller-data) <!-- tc: depart synonym-rotation because the start is the runner's named report, while launch names process creation --> |
| `129` | Cancellation by HUP (signal 1), during skill resolution, selection or supervision. Ravel returns no result to the caller, even if it already received one. Retain the cleanup reports, and try again only if the caller still wants the work. | [Cancellation](05-running-sessions.md#cancel-during-selection-or-supervision) |
| `130` | Cancellation by INT (signal 2), during skill resolution, selection or supervision. Ravel returns no result to the caller, even if it already received one. A keyboard Ctrl-C that goes only to the group of the managed process is not necessarily a cancellation of Ravel. | [Cancellation and terminal INT](05-running-sessions.md#cancel-during-selection-or-supervision) |
| `143` | Cancellation by TERM (signal 15), during skill resolution, selection or supervision. Ravel returns no result to the caller, even if it already received one. Retain the cleanup reports, and try again only if the caller did not intend the termination. | [Cancellation](05-running-sessions.md#cancel-during-selection-or-supervision) |

The three signal statuses in the table follow the shell convention: 128 plus
the signal number. Ravel attempts the cleanup and then raises the same signal
again. Thus, a process API reports termination by a signal. If the
propagation fails, Ravel reports the failure and uses the numeric status in
its place. A caller that uses a process API handles both cases.

If the caller ignores INT, TERM or HUP when it runs Ravel, Ravel
continues to ignore that signal. If the caller blocks the signal,
Ravel does not cancel merely because the signal waits for delivery.
See [the signal state at entry](09-jobs-signals-and-the-terminal.md#preserve-the-entry-signal-state).

> **Note:** KILL or another abrupt stop can end Ravel before it decides
> the final outcome. A signal that arrives after the final decision about
> cancellation can interrupt the result write. Neither case confirms the
> cleanup or that the caller received the complete result. A failed final write can leave a prefix on standard output.
> The row for an abrupt stop in
> [Know when Ravel cannot guarantee cleanup](05-running-sessions.md#know-when-ravel-cannot-guarantee-cleanup)
> describes the first case.
> [Interpret the exit status](05-running-sessions.md#interpret-the-exit-status)
> describes the second.

## Streams and notices

### Standard streams

Your program reads the result from one stream and the diagnostics from
another. Which stream carries what? The table gives the answer for each
standard stream of `ravel start-session`.

> **Table — Streams:** Standard output carries only the result. Standard error combines the
> managed output and the diagnostics. Standard input serves the managed
> process and does not implicitly supply a prompt.

| Stream | Session behaviour | Taught in |
|---|---|---|
| Standard output | `start-session` writes only the result of a successful session, unchanged and with no added newline. Ravel does not interpret it. An empty sent result is zero bytes. A failed final write can leave a prefix, so check the status. `end-session` writes nothing to standard output. | [Accept a result](05-running-sessions.md#accept-a-result-only-after-success) |
| Standard error | The standard output and standard error of the managed process, Ravel notices and failures, captured diagnostics of the configuration script and operational reports. Without `--json`, each runner operation report has the form `ravel: <report>`. Without `--json`, the lines `config stdout:`, `config stderr:`, `ravel: decision on`, `ravel: selection:` and `ravel: warning decision_tools` also appear. With `--json`, the JSON routing notice carries their content instead. | [Read notices](05-running-sessions.md#read-notices-separately-from-results) and [runner operation reports](08-follow-a-session-through-the-code.md#complete-cleanup-and-write-the-result) |
| Evaluation harness output | Captured standard output, standard error and optional result return to the configuration script as data. They reach a caller stream only if the script copies them into visible output. | [Harness runs](04-write-a-configuration-script.md#run-a-harness-during-evaluation) |
| Standard input | Ravel does not implicitly read a prompt from standard input. The worker receives a null standard input. A harness run receives its requested text or EOF. The managed process can use the caller's standard input. | [Caller inputs](05-running-sessions.md#supply-the-prompt-and-caller-data), [what the managed process receives](05-running-sessions.md#know-what-the-managed-process-receives) |

The script can refuse, or it can return its choice of program and
arguments. The JSON routing notice describes that choice in the
`selection` field for both Lua and Rhai. On a command route, `provider`, `model`,
`effort` and `reason` describe the choice. On a Lua harness route,
the adapter also uses the model and any effort to construct arguments.

The caller does not read the owner's configuration script. Thus, Ravel tells
the caller what the script chose in the **routing notice**:

- **Who writes it:** the Ravel CLI.
- **When:** in text form, after the configuration script selects a program
  and before Ravel launches it. In JSON form, after the supervision attempt and before the final cleanup.
- **Where:** the caller's standard error. Standard output carries only the
  result.
- **Who reads it:** the caller, or the person who watches the terminal.
- **Why:** this notice is the way in which Ravel tells the caller which
  provider, model and effort the configuration script chose.

> **Fragment.** The text routing notice of chapter 1's real run of the review, as
> Ravel writes it on standard error. The script of that run selects a fake
> agent, not Claude Code. This block omits the other lines on standard error.

```text
ravel: starting provider local, model fake, effort low for kind "review"
```

In this review the command runs the fake agent. The labels go to the caller.

![The configuration worker returns the fake-agent command and the local, fake and low labels. The Ravel CLI reaps the worker, writes the routing notice on the caller's standard error and launches fake-agent. Its one argument joins the instruction and the prompt. Labels do not go to the program. With JSON, the notice follows the supervision attempt.](figures/routing-notice.svg)

*Figure: The review route reaches the program and the caller by separate paths.*

[Open the command route and routing notice at full size](figures/routing-notice.svg).

The line names the provider, model and effort that the script chose.
It also names the caller's kind. The line does not show `program` or
`args`.

These first lines help you recognise a message on standard error.

| First part of the line | Who writes it, and what it means |
|---|---|
| `ravel: starting provider` | The Ravel CLI. The text routing notice. |
| `ravel: selection:` or `ravel: decision on` | The Ravel CLI. A notice about the final choice or a decision run. Check [account warnings](#account-warnings). |
| `ravel: warning decision_tools` | The Ravel CLI. The model that chose a route can have tool access. Check harness permissions. |
| `config stdout:` or `config stderr:` | Ravel with one line from the script. `print` writes to its standard output. Rhai `debug` writes to its standard error. |
| `ravel: refused (CODE, stage STAGE):` | The Ravel CLI. A failure. The word “refused” also covers operational failures, and the code and the status show which failure it is. The [diagnostic codes](#diagnostic-codes) entry shows a real example. |
| `ravel: end-session:` | `ravel end-session`. It could not send the result. |
| `ravel: ` and a runner report | The Ravel CLI. A report of the runner about the stop of a process or the cleanup. |

A message can continue on another line. For example, a label
can contain a newline. The managed process and its children
can also write text that looks like a Ravel message. A prefix
alone cannot identify the writer. See [how to read notices](05-running-sessions.md#read-notices-separately-from-results).

### JSON routing notice

You may want your program to record what the configuration script chose and
what evaluation used, for each session. With `--json`, the Ravel CLI writes the routing notice
as one JSON document on standard error. The text notice names
the provider, model, effort (`none` if absent) and kind. Check separate
warnings too. JSON adds the reason, executable, files and bounds.

Ravel prepares the `--json` routing notice after three steps succeed: the
selection, the reservation of the result output and the allocation of the
result channel. It prints the notice before the final cleanup decision,
even if setup fails and the runner never starts the program.
Without the runner's report of how the job ended, `operationReports` is absent.
The notice proves neither launch nor success.
Standard error stays a mixed stream, and the managed process can print
text that looks like a Ravel document. See
[read notices](05-running-sessions.md#read-notices-separately-from-results).

> **Fragment.** Fields from the [Lua review](05-running-sessions.md#read-notices-separately-from-results).
> This fragment omits the other fields and the earlier line from the fake agent.

```json
{"schemaVersion":3,"selection":{"args":["<prompt>"],"effort":"low","form":"command","model":"fake","provider":"local","reason":"Reviews go to the fake agent."}}
```

In Lua, `args` shows `<prompt>`, `<original-prompt>`, `<preamble>`
and `<skill-text>` where Ravel supplies text. A literal copy of the
task can appear in full. Keep the document private.

| Field | Value and meaning |
|---|---|
| `schemaVersion` | Lua 3, Rhai 2. The failure document uses 2 for both. |
| `selection` | `provider`, `model`, `effort` and `reason`. Lua adds `form` (`command` or `harness`) and `args`. A harness choice adds `harness`, `adapter` and [`accountWarnings`](#account-warnings). An absent effort gives `null`. |
| `decision` | Lua only. `null` or `kind`, [`outcome`](#model-decisions), `choice` and `warnings` with the `decision_tools` code and message. |
| `config` | Canonical entry `path`, owner's `version` and `modules`. Lua adds `language`. |
| `worker` | Executable `path`, package `version` and `buildId`. Lua gives `language`, `luaVersion` and `mluaVersion`. Rhai gives `rhaiVersion`. Ravel checks the identity of the worker before evaluation. |
| `selectionMs` | Time for evaluation in milliseconds |
| `skills` | `null` without delivery. Otherwise both languages give `resolutionMs` and `sources`. Each source has `resourceDigest` and `disposition` (`captured`). Both `originalPrompt` and `prompt` give `bytes` and `sha256`. |
| Lua `skills` | Each source adds `namespace` and `place`. Check `deliveryPath`, `applied` and `available` identifiers and `bareNames` with `name` and `id`. Check `channel` and [`limitations`](#adapter-limits). Each item in `hooks` gives `event`, `native` and `skills`. See [preview](#preview-session) for `blocks`. |
| Rhai `skills` | Each source adds `id` and `type`. Check `descriptorPath` and `defaultDirectory`. `defaultDirectory` gives the default directory if used, otherwise `null`. |
| `context` | `null` when there is no delivered selection context. Otherwise, the report in the next table. It is never the session-result context. |
| `bounds` | Objects named `selection`, `context`, `source`, `sources`, `message`, `diagnostics` and `harnessRuns`. Each has its field for the value with a unit (`ms`, `bytes`, `sources` or `runs`) and `from`. `from` gives `default`, `fixed`, `settings.json` or the flag that set the value. |
| `configEnvironment` | An array of `{name, set}` grants. `set` is a boolean that shows whether the caller has the variable, never its value. Ravel does not add the [base variables](#variables-that-ravel-and-the-configuration-script-read) that `ravel.env` and `ravel::env` permit to this list. |
| `resolution` | A string that gives the resolved executable path and the base of the resolution: an absolute path, the caller's working directory or a `PATH` entry. |
| `promptSource` | `argument` for `--prompt`. For `--prompt-file`, the file path joined to the caller's working directory. |
| `diagnostics` | An object with `stdout` and `stderr`, the captured streams of the configuration script as strings. Invalid UTF-8 bytes show as replacement characters. |
| `operationReports` | An array of the report strings that the [runner](02-actors-and-words.md#evaluation-and-supervision) retained. It is present only when the runner returned its report of how the job ended. It is empty when there are no reports. A failed stop attempt in this list does not alone decide the final status. |

The following arrays describe evaluation activity. They can be empty.
Each record has all the fields in its row.

| Array | Record fields and order |
|---|---|
| `config.modules` | `name`: canonical file path. `bytes`: source byte count. `sha256`: lowercase SHA-256 of those bytes. The entry comes first, then modules in first-import order. |
| `reads` | `via`: `read_text` or `read_json`. `phase`: `load`, `context` or `selection`. `name`: canonical path. `bytes`: count before the JSON parse. `sha256`: lowercase digest. Successful host reads appear in call order, also for repeated reads. |
| `harnessRuns` | `harness`: settings entry name. `status`: the run status. `exitCode`: integer or `null`. `signal`: signal name or `null`. `elapsedMs`: integer duration. `sentResult`: whether the run sent a result. Calls appear in order, also for `unavailable` calls. For `ravel.decide`, the harness adapter builds the command and reads the model's answer. These runs add [`accountWarnings`](#account-warnings). |

`load` means module top-level execution, `context` means `load_context`, and
`selection` means route selection. The caller's context file appears in `context.sources`,
not in `reads`. Failed reads do not appear in `reads`, even when their bytes
consumed a source from the budget.

A harness-run record contains no prompt, output, result text or token usage.
Its `status` is `exited`, `signalled`, `timed_out`, `output_limit` or `unavailable`.
An unavailable call has null exit code and signal, zero elapsed time and `sentResult: false`.
See [harness-run outcomes](#harness-run-result) for the meaning of each status.

The non-null `context` report has six fields. They describe the data that
the selection step receives. [Chapter 4's selection-context section](04-write-a-configuration-script.md#supply-selection-context)
teaches where they come from.

| Selection-context report field | Meaning |
|---|---|
| `loader` | Whether the `load_context` of the configuration script made the delivered document. |
| `sources` | Measured source records. Each has the canonical `name`, `via` (`--context`, `read_text` or `read_json`), `bytes` and `sha256`. |
| `sourceBytes` | The sum of the measured source byte counts. |
| `encodedBytes` | The byte length of the compact JSON encoding of the delivered document, with the measured records. |
| `sha256` | The SHA-256 of that encoding. |
| `value` | The delivered selection-context document. |

> **Note:** The notice can contain selection-context data and the captured
> output of the configuration script. The field `configEnvironment` omits
> the values of the variables, but the trusted script can still print a value itself.

### JSON failure document

When a session fails with `--json`, the Ravel CLI writes a failure document
on the caller's standard error. Your program can read from it why the session
failed and what to do next. A failed final write can leave a prefix of the
result on standard output. Discard those bytes and use the failure status.

> **Fragment.** The failure document of the third command of the example `notices`
> in chapter 5, “Read notices separately from results”. The configuration
> script has no rule for the kind `deploy`. This block omits the command and
> its status, 3. Here `<scratch>/work` stands for the example's directory. In
> your shell, the document shows absolute paths in that directory, for
> example `/Users/you/ravel-chapter-5/notices/config.lua`.

```text
{"diagnostics":{"stderr":"","stdout":""},"error":{"code":"config_refused","configCode":"unknown_kind","exit":3,"input":"--kind deploy","message":"the configuration script <scratch>/work/config.lua refused the selection: This configuration script has no rule for the kind deploy.","remedy":"Use the kind review.","source":"<scratch>/work/config.lua","stage":"selection"},"schemaVersion":2}
```

A JSON failure document has `schemaVersion: 2`, an `error` object and an
optional top-level `diagnostics`. That object contains the `stdout` and
`stderr` strings of the configuration script. Ravel supplies the first part of
the `message`. The configuration script supplies the `configCode`, the words
of the `message` after its colon and the `remedy`.

Read `code` and `stage`
together, and retain the complete standard error stream. Secondary operational reports can occur outside this document.
See [read failure notices](05-running-sessions.md#read-notices-separately-from-results).

| `error` field | Presence and meaning |
|---|---|
| `code` | Required. A stable Ravel diagnostic code, such as `malformed_input` or `session_result_missing`. |
| `stage` | Required. A stage string from the table below. |
| `message` | Required. An explanation. It can contain original and secondary operational details. |
| `remedy` | Required. A suggested correction or recovery action. |
| `exit` | Required. The numeric status. A cancellation also has its numeric status here. |
| `input` | Optional. The caller input involved, such as a flag. |
| `source` | Optional. The file that relates to the failure, such as the entry of the configuration script. |
| `location` | Optional. The location inside the source or data, such as `result.args[2]` or a script position `LINE:COLUMN`. A host-request failure also names the function and field. |
| `configCode` | Optional. The refusal code that the owner supplied, beside Ravel's `config_refused`. |
| `bound` | Optional. The exhausted bound: `name`, the field for the value with its unit, and `from`. |
| `signal` | Optional. `SIGINT`, `SIGTERM` or `SIGHUP`, the signal of the cancellation. |

The stage tells where Ravel found a problem, not which process ultimately caused it. For
example, Ravel uses `evaluation` for the whole deadline, because the Ravel
CLI cannot see which operation of the script ran at expiry.

| Stage | Scope | Taught in |
|---|---|---|
| `cli` | The command line and the settings. | [Caller inputs](05-running-sessions.md#supply-the-prompt-and-caller-data), [settings](04-write-a-configuration-script.md#set-bounds-and-environment-grants-in-the-settings) |
| `authority` | The choice of the entry of the configuration script and the attempt to open it, or the query for the caller's working directory. | [Define a configuration script](04-write-a-configuration-script.md#define-a-configuration-script-and-read-the-request) |
| `worker` | The re-execution of Ravel as its configuration worker, or the check of the worker and its protocol. | [Check and evaluate](03-a-complete-session.md#check-the-request-and-evaluate-the-configuration-script) |
| `evaluation` | The evaluation by the worker as a whole, with the deadline and the cancellation of selection. | [Bounds](04-write-a-configuration-script.md#set-bounds-and-environment-grants-in-the-settings), [cancellation](05-running-sessions.md#cancel-during-selection-or-supervision) |
| `load` | The entry, its modules and the Lua configuration table. | [Module resolution](#module-resolution) |
| `context` | The read, assembly, validation and measurement of the selection context. | [Supply selection context](04-write-a-configuration-script.md#supply-selection-context) |
| `validation` | The check of Rhai exports and function parameter counts. | [Define a configuration script](04-write-a-configuration-script.md#define-a-configuration-script-and-read-the-request) |
| `selection` | The choice of route and the check of the result. | [Lua routes](#lua-routes) |
| `resolution` | The search for the selected program. | [Program resolution](05-running-sessions.md#supply-the-prompt-and-caller-data) |
| `exec` | The preparation and supervision of the managed launch, and the decision about its outcome. This stage also covers failures of the result output or the result channel before the spawn. | [Results](05-running-sessions.md#accept-a-result-only-after-success), [notices](05-running-sessions.md#read-notices-separately-from-results) |
| `skills` | The capture, checks and storage of skill sources, and the prepared prompt of a launch. A settings problem keeps the stage `cli`. | [`skills resolve`](#skills-resolve) |

## Environment variables

### Variables that Ravel and the configuration script read

The worker receives an empty environment. Lua calls `ravel.env(name)`
and Rhai calls `ravel::env(name)` for a caller value. The worker sends
that request to the Ravel CLI over a private socket. The Ravel CLI checks the
name and answers from the caller's environment.

The helper, `ravel.env` or `ravel::env`, permits the base names below and explicit grants.
A permitted but unset name gives `nil` in Lua or `()` in Rhai.

An ungranted name throws `env_not_granted`, even when unset.
A value outside UTF-8 throws `env_not_utf8`.
See [environment grants](04-write-a-configuration-script.md#set-bounds-and-environment-grants-in-the-settings).

| Variable or class | Meaning and effect |
|---|---|
| `HOME` | Locates the default configuration script and settings. The default entry needs an absolute value. With `--config`, an absent or relative value supplies no settings. The helper permits it. |
| `PATH` | Resolves a bare program for the managed process or a harness run. If unset, Ravel cannot search. An empty or relative entry resolves from the caller's working directory. The helper permits it. |
| `TMPDIR` | Chooses the system temporary directory for the private worker and job directories and for result channels without `--exit-dir`. A temporary directory inside the working directory, `$HOME/.config/ravel` or the skill cache gives `session_setup_failed`. The helper permits it. |
| `LANG`, `LC_*` | Caller locale values that the helper permits. `LC_*` means every name with that case-sensitive prefix. |
| Explicit grants | `configEnv` and `--config-env` add names that the helper permits. Duplicates count once. The caller supplies each value. |
| `XDG_CONFIG_HOME` | Does not move the configuration script or the settings from `$HOME/.config/ravel`. It needs an explicit grant for `ravel.env` and `ravel::env`. |
| `RAVEL_CONFIG_RUN` | Marks an evaluation harness run. Its presence, even empty, stops launch or preview before evaluation with `config_reentry_refused`. |

A grant controls the helper, not file access or the environment of a
harness run. The trusted configuration script can read a credential file through a measured read,
or receive credentials that a harness prints. Ravel does not redact that data.

### Names that an environment grant cannot use

Some names control the dynamic loader or Ravel itself. `configEnv` and
`--config-env` do not accept a name in these four prefix classes.

The match is case-sensitive. `*` means any suffix, also the empty
suffix. It is not shell expansion. A grant that names one of them reports
`excluded_grant` with status 2. Other names, such as `NODE_OPTIONS`, are
names that you can grant.

These classes restrict grants for Lua `ravel.env` and Rhai `ravel::env`.
The next section lists the changes to the managed process environment. See
[grant environment names](04-write-a-configuration-script.md#set-bounds-and-environment-grants-in-the-settings).

| Class | Why Ravel reserves it |
|---|---|
| `LD_*` | Dynamic-loader controls. They can make a program load other libraries. |
| `DYLD_*` | macOS dynamic-loader controls, with the same risk. |
| `RAVEL_*` | Ravel's own controls. They include `RAVEL_EXIT_FILE`, the session-result context that the configuration worker never receives. |
| `HARNESS_DISPATCH_*` | Names of the earlier `harness-dispatch` command. Ravel reserves them with its own names. |

### Managed-process environment

A managed program or evaluation harness inherits the caller's
environment, credentials included, with the changes in the table below.
Grants affect only the script helper. For example, a nested session gets its own
result path. It can still use the same login as its parent.
See [nested sessions](05-running-sessions.md#keep-nested-sessions-separate).

| Variable | Change before the program starts |
|---|---|
| `RAVEL_EXIT_FILE` | Ravel replaces it with the new result path for this job. |
| `RAVEL_RUN_ID`, `RAVEL_STATE_DIR` | Ravel removes both. |
| `HARNESS_DISPATCH_EXIT_FILE`, `HARNESS_DISPATCH_RUN_ID`, `HARNESS_DISPATCH_STATE_DIR` | Ravel removes all three. |
| `RAVEL_CONFIG_RUN` | Ravel sets it only for an evaluation harness run. |
| `RAVEL_SKILL_DELIVERY` | Ravel removes the inherited path. It sets the [record path](#skill-delivery-at-launch) only for the final Lua program with skills. |
| `RAVEL_SKILL_DIRECTORIES` | Ravel removes the inherited path. It sets the descriptor path for Rhai delivery, also for evaluation harnesses. |
| `RAVEL_TURN_STATE` | Ravel removes inherited state. Direct Codex and Claude Code use a private path for `reply`, `after-write` or `delegate-reply` checks. |
| `OPENCODE_CONFIG_CONTENT` with `RAVEL_OPENCODE_JOB=1` | Ravel supplies the two together for an OpenCode job that needs generated settings. A decision gets no skill plugin or grant to read skills. |

Ordinary children can inherit the OpenCode pair. Ravel removes the
marked pair even for granted reads and nested jobs. It preserves
unmarked `OPENCODE_CONFIG_CONTENT`. If a job needs that variable,
`route_unsupported` tells you to move your settings into OpenCode.

### Account warnings

The harness signs in with its own sign-in, and Ravel holds no model
credential. A key or cloud setting in the environment can change the
account that the harness uses. Ravel names such a setting in `accountWarnings`.

For example, even an empty `OPENAI_API_KEY` can trigger
`credential_override` for a Codex harness route. Check your login
and remove unintended overrides before [preview](#preview-session).
Preview can already spend usage. See [account checks](04-write-a-configuration-script.md#check-costs-and-permissions).

| Adapter | Names that trigger `credential_override` |
|---|---|
| `claude-code` | `ANTHROPIC_API_KEY`, `ANTHROPIC_AUTH_TOKEN`, `CLAUDE_CODE_OAUTH_TOKEN`, `CLAUDE_CODE_USE_BEDROCK`, `CLAUDE_CODE_USE_VERTEX`, `CLAUDE_CODE_USE_FOUNDRY` |
| `codex` | `OPENAI_API_KEY`, `CODEX_API_KEY` |
| `opencode` | Both rows plus `OPENROUTER_API_KEY`, `GEMINI_API_KEY`, `GOOGLE_API_KEY` and `KIMI_API_KEY` |

Check `accountWarnings` for Lua harness routes and for
[model decisions](#model-decisions) through `ravel.decide`.
In both cases Ravel's adapter builds the command for the harness.
An explicit `ravel.run_harness` uses the script's arguments unchanged.

Each entry gives `code` and `names`, once each
in byte order, without values. OpenCode always adds `service_selection`
with an empty list. Titles, summaries and delegates can still use a
different service and incur charges. Check service limits separately.
An empty `accountWarnings` array cannot confirm a login or exclude charges.

### `RAVEL_EXIT_FILE`

`RAVEL_EXIT_FILE` is the inherited
[session-result context](02-actors-and-words.md#three-different-types-of-information):
the path that `end-session` uses to send the result to its enclosing session.
The path names one result file in the private result channel of the session.
The Ravel CLI sets it separately for each managed launch and evaluation harness run. The configuration worker never
receives it.

How does the path reach `end-session`? Ravel puts it in the environment of the
program that it launches. Each child process gets a copy of the environment of
its parent, unless the parent changes it. If each parent leaves the path
unchanged, a shell that the harness starts and the `ravel end-session` in that
shell have the same path. `end-session` reads the path from its own environment
and writes the result to that file.

What happens when sessions nest? A nested launch replaces the path only for
its own managed process. The value of the outer caller does not change. In the
real run below, a fake agent printed its own `RAVEL_EXIT_FILE`. Then it was the
caller of a second, inner session. The inner fake agent printed its value, and
the outer fake agent printed its value again.

> **Fragment.** Standard error of the real nested session of chapter 1, on macOS
> with `TMPDIR=/tmp`. This block omits the cleanup reports. The random parts of
> each path change in each run. macOS gives `/tmp` the real path `/private/tmp`.

```text
ravel: starting provider local, model fake, effort none for kind "outer"
outer-agent: RAVEL_EXIT_FILE=/private/tmp/ravel-session-mlcN86/signal-c7d5f2eed4198eb768996f7b4868bbcc
ravel: starting provider local, model fake, effort none for kind "inner"
inner-agent: RAVEL_EXIT_FILE=/private/tmp/ravel-session-QpztGn/signal-b643cbee529e5887c7d2a3d0496210c9
outer-agent: the inner session returned inner-done
outer-agent: RAVEL_EXIT_FILE=/private/tmp/ravel-session-mlcN86/signal-c7d5f2eed4198eb768996f7b4868bbcc
```

Each child inherits its parent's path unless its parent changes it.
In a nested session, Ravel sets a new path for the inner harness.

![A caller starts outer start-session without a result path, and its configuration worker has no path. Ravel gives the outer harness an outer path, which its shell and end-session inherit. The shell starts inner start-session with the outer path. The inner harness receives a new inner path, which its end-session inherits. Each end-session writes to its own path. An evaluation harness run gets a separate path and returns its result to the configuration script.](figures/inherited-result-path.svg)

*Figure: Each end-session writes to the path that it inherits from its harness. The inner launch does not change the path of the outer harness.*

[Open the inherited result paths at full size](figures/inherited-result-path.svg).

The inner session got a new path, but only the inner fake agent received it.
The outer fake agent kept its own path. Thus, each `end-session` goes to the
session that encloses it.

If the path is unset, empty or stale, `end-session` fails with status 1. Do
not use it as a persistent result location or as an address across sessions.
The result channel separates ordinary sessions. It is not a defence against
hostile code that runs as the same user. See
[nested sessions](05-running-sessions.md#keep-nested-sessions-separate) and
the row for code of the same user in
[Know when Ravel cannot guarantee cleanup](05-running-sessions.md#know-when-ravel-cannot-guarantee-cleanup).

## Configuration script and settings

### `config.lua`

`config.lua` is the file name of a Lua configuration script. The
personal script is in `$HOME/.config/ravel/`, and a project script is in
a `.ravel` directory of the project.

To check the script for this directory, run `ravel inspect-config`.
Add `--json` for the JSON report. Compare `configuration.entry` in that
report with the canonical path you expect. With no explicit
entry, check the personal files first. Then check for a nearer
project script. Use [the choice table below](#configrhai) for both
languages, even when you have only a project file.

An explicit `--config FILE.lua` fixes the script for this request.
It still permits [project skills](#lua-skill-names-and-sources).
Anyone who can write a project script in a trusted tree can choose
a program that runs under your account there. This includes future
checkouts below the trusted root. Grant trust only if you would
let each of those authors choose that program. See [project trust](04-write-a-configuration-script.md#decide-which-projects-you-trust)
and [the required Lua table](#contents-of-a-configuration-script).

### `config.rhai`

The **entry** is the script that Ravel loads first. For example, if you
keep `config.rhai` while you try a Lua version, give the trial file a
different name. Use `--config trial.lua` to test it. A launch without
that option still uses Rhai. If you name the new file `config.lua`
beside `config.rhai`, the same launch refuses.

Personal entries are in `$HOME/.config/ravel/` and need an absolute
`HOME`. An explicit path starts in the caller's working directory.
For a personal or explicit file, these checks apply.

The entry must canonicalise to a readable regular UTF-8 file of at most 1 MiB.
Its canonical path must also be UTF-8. A symlink selects its real file.
Imports resolve from the directory of that real file.
An unacceptable entry gives status 3 before the script runs.
See [define a configuration script](04-write-a-configuration-script.md#define-a-configuration-script-and-read-the-request).

| Personal scripts, without `--config` | Effect before project discovery |
|---|---|
| Only `config.rhai` of the two personal scripts exists | Ravel uses Rhai. It skips project discovery. |
| Only `config.lua` of the two exists | Ravel uses Lua. A nearer project script can replace this file. |
| Both exist | Ravel refuses with `config_conflict`, status 3. Ravel opens neither. |
| Neither exists, but `policy.ts` exists | Ravel refuses with `config_format_retired`, status 3. The remedy names Lua and chapter 4. |
| None exists | Ravel looks for a project script. Without one, it reports `config_missing`, status 3. |
| Explicit `.rhai` or `.lua` entry | Ravel uses that file after the checks. |
| Explicit `.ts`, `.mts`, `.cts`, `.js`, `.mjs` or `.cjs` entry | Ravel refuses with `config_format_retired`, status 3. |
| Other explicit extension | Ravel refuses with `config_unreadable`, status 3. Supply a `.lua` or `.rhai` file. |

For Lua, Ravel checks each `.ravel` directory from the physical working
directory to the filesystem root. The nearest `.ravel/config.lua` replaces
the whole personal script unless you specify `--config`. A project can
also supply the only script. Project settings never replace personal settings.

Each `.ravel` directory must have a parent at or below a directory in
`trustedProjectRoots`. The search continues above a trusted directory.
An untrusted `.ravel` stops the search even if it is empty.
Ravel refuses links in place of the project directories or project script.

Ravel evaluates a Rhai entry in the configuration worker, a second copy of its own executable.
At the deadline, the Ravel CLI ends evaluation and can signal the worker.
A kernel stall can delay its exit. A memory or stack failure of the script stops only the worker.
The configuration script has no direct filesystem, network, process or environment access.
It uses the [host capabilities](#host-capabilities) for permitted effects.

The worker receives no session-result context.
Before the final managed launch, every host call ends and Ravel reaps the worker.
Ravel also removes the worker's private directory.

### `settings.json`

You may want the same limits, grants and harnesses for every session of your
account. The owner writes them once in a settings file. A command-line option
can then replace some values for one session.

`$HOME/.config/ravel/settings.json` supplies the owner's defaults for `start-session`.
`--config` does not move it, and `XDG_CONFIG_HOME` does not select it.

> **Fragment.** A settings file with four of the top-level keys, which the checkout build
> accepted on 2026-10-29. This block omits the configuration script and the
> program `fake-classifier`.

```json
{"timeoutMs":60000,"configEnv":["BOOK_EFFORT"],"harnesses":{"classifier":{"program":"fake-classifier","capabilities":["classify"]}},"budgets":{"harnessRuns":1}}
```

These settings give evaluation 60 seconds and let the configuration script
read `BOOK_EFFORT`. They name one harness, `classifier`, and permit one harness run
for each session. `contextBytes` is absent, so its default applies.

A missing file, an absent or relative `HOME` or an empty JSON object supplies
no settings. A file that exists must be a readable regular file that contains
a JSON object. `end-session` reads neither the settings nor the configuration script. See
[set bounds and grants](04-write-a-configuration-script.md#set-bounds-and-environment-grants-in-the-settings).

| Key | Accepted value, default and consequence | Taught in |
|---|---|---|
| `timeoutMs` | Optional whole number of milliseconds, 1,000–600,000 inclusive. The default is 30,000. `--timeout-ms` replaces the value after settings validation. It limits worker startup, module loads, the loader, selection and every host call. It does not limit the final managed process. | [Set bounds](04-write-a-configuration-script.md#set-bounds-and-environment-grants-in-the-settings) |
| `contextBytes` | Optional whole number of bytes, 1–8,388,608 inclusive. The default is 262,144. `--context-bytes` replaces it after validation. It limits the caller document and the delivered selection context. It is also the ceiling for a host read. | [Set bounds](04-write-a-configuration-script.md#set-bounds-and-environment-grants-in-the-settings) |
| `configEnv` | Optional array of environment-variable names. The default is no extra grants. Each name is nonempty UTF-8 without `=` and cannot match a reserved grant class. Flags add names. Ravel merges duplicates, and unset values stay absent. Grants permit reads through the environment helper. They change no managed-process or harness-run environment. | [Set bounds and environment grants](04-write-a-configuration-script.md#set-bounds-and-environment-grants-in-the-settings) |
| `harnesses` | Optional object of named programs for evaluation runs and Lua harness routes. Default is empty. A command route needs no entry. | [Harness entries](04-write-a-configuration-script.md#run-a-harness-during-evaluation) |
| `budgets` | Optional object with only `harnessRuns`. An empty object uses the default budget. | [Evaluation budgets](04-write-a-configuration-script.md#set-bounds-and-environment-grants-in-the-settings) |
| `trustedProjectRoots` | Lua only. An array of physical absolute directory paths without `..`. The default is empty. Trust lets anyone who can change a descendant checkout select commands there. | [Entry rules](#configrhai) |
| `skills` | Optional object. The version and fields below depend on the language. | [Lua sources](#lua-skill-names-and-sources) and [Rhai resolution](#skills-resolve) |

A harness name contains 1–64 lowercase ASCII letters, digits or dashes.
The first character is a letter or digit. Ravel refuses unknown nested fields.

| Nested setting | Accepted value and default |
|---|---|
| `harnesses.NAME.program` | Required nonempty string without NUL. An absolute path, a relative path with `/`, or a bare `PATH` name. Resolution uses the caller's directory and environment. |
| `harnesses.NAME.adapter` | Optional `claude-code`, `codex` or `opencode`. A Lua harness route and a decision need an adapter. A program name alone selects none. Remove a retired `gemini-cli` entry or [replace both the adapter and the program](04-write-a-configuration-script.md#replace-a-gemini-cli-entry-with-opencode). |
| `harnesses.NAME.capabilities` | Optional array of nonempty strings. Default: empty. Discovery repeats these owner labels without interpretation. |
| `budgets.harnessRuns` | Optional integer from 0 to 16 inclusive. Default: 0. Only settings can raise it. Each launched harness run consumes one. |
| `skills.schemaVersion` | Required in `skills`. Integer 2 for Lua, 1 for Rhai. |
| `skills.defaults` | Lua only. Boolean, default `true`. Set `false` to omit installed sources. Owner and trusted project directories still count. |
| `skills.sources` | Optional array of source records. Lua adds them. In Rhai they replace the default directory. There `[]` without mandatory files disables delivery. |
| `skills.sources[N].id` | Required unique token of 1 to 64 lowercase ASCII letters and digits. Single hyphens separate groups, and the first character is a letter. |
| `skills.sources[N].type` | Required. `local`, the only source type. Ravel reads it before the other fields of the record. A missing value or another value refuses at this location. |
| `skills.sources[N].path` | Required. An absolute UTF-8 directory path without control characters. Ravel expands no tilde and no environment variable. |
| `skills.sources[N].roots` | Required nonempty array of search directories, relative to the source. `.` is the source itself. A repeated root refuses. |
| `skills.mandatory` | Rhai only. Optional array of records with exactly `source` and `path`, in the order to read them. `source` names the ID of a source in `sources`, or without `sources` a source of the default skill directory. `path` is a file, relative to that source, and `.` is not a file. A repeated pair gives `settings_invalid`. Different pairs for one saved file give `skill_mandatory_invalid` at resolution, even through links or identical snapshots. |
| `skills.resolutionTimeoutMs` | Optional integer from 1,000 to 3,600,000. Default: 120,000. It bounds one complete resolution, and a breach refuses as `skill_resolution_timeout`, status 124. No flag changes it. |

Ravel checks each search root and mandatory file path relative to
its source. It accepts `.` alone only as a search root. For all other
paths in these two fields, Ravel requires one or more names with
a single `/` between them. It rejects `/` at either end,
a `.` or `..` segment, a backslash or a control character.

These problems report `settings_invalid`, status 2:

- an unknown key, also the obsolete `stateDir` and a `config` key
- an unreadable or non-regular file
- invalid JSON, or a document that is not an object
- a `configEnv` that is not an array of strings
- a malformed `harnesses` entry or `budgets` object, also an invalid `harnessRuns` value
- a malformed `skills` object or an unknown field in it
- with `sources`, a mandatory record that names a source outside `sources`
- a `trustedProjectRoots` value that is not an array of absolute paths without `..`
- a source `type` other than `local`, such as `git`. The remedy tells you to make any checkout of a repository with a tool outside Ravel, and to name its directory in a `local` record
- a repeated member name in any object of the file, for every key

Invalid `timeoutMs` or `contextBytes` values and malformed grant names use `malformed_input`, and
excluded grants use `excluded_grant`. Both have status 2. Ravel validates the
whole file before flags replace values. Thus, an invalid setting fails even
with a valid flag. See
[settings validation](04-write-a-configuration-script.md#set-bounds-and-environment-grants-in-the-settings).

A change to the settings leaves earlier copies of skill sources in
`$HOME/.cache/ravel/skills/v1`. A session can still need those files
after a source changes. See [Rhai snapshots](#skills-resolve)
and [Lua delivery records](#lua-delivery).

## Bounds

A **bound** is a limit on evaluation: on its time, on the data that it reads
or on the harness runs that it makes. When a bound stops evaluation, Ravel
launches no final managed process. Harness runs can occur before that stop.
You can change some bounds in the settings or on the
command line. Ravel sets the others, and you cannot change them.

The configuration script can read the effective bounds in `request.limits`. For example,
with no settings and no bound options, a real request had this member:

> **Fragment.** The `limits` member of the request in the
> [request entry](#selectionrequest). This block omits the other members.

```json
{"limits":{"contextBytes":262144,"diagnosticsBytes":262144,"harnessRuns":0,"messageBytes":1048576,"selectionMs":30000,"sourceBytes":65536,"sources":256}}
```

`request.limits` gives seven effective bounds. The Ravel CLI and worker enforce
their own copies. A change to the request map cannot raise a bound.
Evaluation bounds end selection, even inside Lua `pcall` or Rhai `try`. A harness run
can instead return its own timeout or output-limit status as data. The JSON notice names each bound separately and
records its origin.

The first message to either worker contains the entry and the
request. The encoded message, with JSON escapes, must fit in
38,541,312 bytes. This limit is separate from `messageBytes`
and `contextBytes`. An unusually long kind, working directory or
task-file path can give `malformed_input`, stage `cli`, status 2.
Shorten the largest members that the report names.

See [set bounds](04-write-a-configuration-script.md#set-bounds-and-environment-grants-in-the-settings).

| Request field / notice name | Default or fixed value | Adjustment and consequence | Taught in <!-- tc: depart synonym-rotation because fixed describes an immutable bound, not an action to correct an error --> |
|---|---:|---|---|
| `selectionMs` / `selection` | 30,000 ms | `timeoutMs`, then `--timeout-ms`, within 1,000–600,000. Ravel measures it from the worker spawn through the startup, the import, the loader and the selection. Expiry is `selection_timeout`, status 124, unless cancellation or failed harness cleanup has priority. The cleanup time is additional. | [Selection deadline](04-write-a-configuration-script.md#set-bounds-and-environment-grants-in-the-settings) |
| `contextBytes` / `context` | 262,144 bytes | `contextBytes`, then `--context-bytes`, within 1–8,388,608. The caller file and the compact delivered JSON with `measured` must both fit. If one does not fit, the code is `context_too_large`, status 3. | [Selection-context budget](04-write-a-configuration-script.md#supply-selection-context) |
| `sourceBytes` / `source` | The smaller of 65,536 bytes and `contextBytes` | A positive whole-number `max_bytes` of a host read can replace the default, up to `contextBytes`. Too many bytes, or a requested limit that is too large, cause `source_too_large`, status 3. No script `try` can prevent this refusal. | [Host reads](04-write-a-configuration-script.md#supply-selection-context) |
| `sources` / `sources` | Fixed 256 | It applies separately to the measured reads, with the caller document and reads in every phase, and to the attributed `sources` array of the document. If either has more, the code is `too_many_sources`, status 3. A caught exception for a read bound still causes the refusal. | [Measured and attributed sources](04-write-a-configuration-script.md#supply-selection-context) |
| `messageBytes` / `message` | Fixed 1,048,576 bytes | It limits a host request, selection result or failure report from the worker. A message that is too large gives `message_too_large`, status 3. A delivered document has the selection-context budget instead. | [Protocol bounds](04-write-a-configuration-script.md#set-bounds-and-environment-grants-in-the-settings) |
| `diagnosticsBytes` / `diagnostics` | Fixed 262,144 bytes | The combined standard output and standard error of the worker, with `print` and Rhai `debug` output. Output above the limit gives `output_limit`, status 3. Ravel retains the first 262,144 bytes and discards the rest while it stops the worker. | [Output bounds](04-write-a-configuration-script.md#set-bounds-and-environment-grants-in-the-settings) |
| `harnessRuns` / `harnessRuns` | 0 runs | Only `budgets.harnessRuns` changes it, within 0–16. A launched run consumes one. Exhaustion gives `harness_budget_exhausted`, status 3. | [Harness runs](04-write-a-configuration-script.md#run-a-harness-during-evaluation) |

`from` in a reported bound is `default`, `fixed`, `settings.json` or the flag
that set the bound. If the selection-context budget makes a source limit lower,
that limit gets the origin of the budget. If a read gave its own limit, a
source-bound refusal reports `max_bytes` as its `from`. The report uses `ms`,
`bytes`, `sources` or `runs` for its numeric field. See [bounds and their inputs](04-write-a-configuration-script.md#set-bounds-and-environment-grants-in-the-settings).

## Configuration script and request

### Contents of a configuration script

#### Lua table

A Lua entry returns one table. To check it without a launch,
use [inspection](#inspect-config). Ravel checks fixed routes,
decisions and refusals for every kind at load. It checks a function's
result when it calls that function.

> **Fragment of `config.lua`.** This fragment omits the local definition of
> the `review` route and the program it selects.

```lua
return { contract = 1, version = "review 1", kinds = { review = review } }
```

| Field | Rule |
|---|---|
| `contract` | Required integer 1. A different version gives `unsupported_version`. |
| `version` | Required nonblank string. Give the script a version you can recognise in the notice. |
| `kinds` | Required table. Each nonempty string key names a kind. Its value is a [Lua route](#lua-routes). An empty table is valid. |
| `otherwise` | Optional route for a missing kind. With neither match nor default, expect `kind_not_routed`. |
| `load_context` | Optional function of the request. Return a [selection context](#context-and-deliveredcontext) or a refusal. A `nil` result gives `context_invalid`. |
| `applied`, `available`, `bare_names` | Optional default [skill lists](#lua-skill-selection). |

An extra field, missing required field or wrong shape gives
`config_invalid`. Follow the path in the report, for example
`kinds.review`. See [the complete script](04-write-a-configuration-script.md#define-a-configuration-script-and-read-the-request).

#### Rhai module

A Rhai entry exports two constants and defines `select`.

> **Fragment.** The Rhai version of a review. This fragment omits the fake agent
> `review-agent` and the command that runs the script.

```rhai
export const SCHEMA_VERSION = 4;
export const VERSION = "notice-demo";

fn select(request, context) {
    if request.kind == "review" {
        return #{
            status: "selected",
            program: "review-agent",
            args: [request.prompt],
            provider: "local",
            model: "fake",
            effort: "low",
            reason: "Reviews go to the fake agent.",
        };
    }
    #{
        status: "refused",
        code: "unknown_kind",
        message: "This configuration script has no rule for the kind " + request.kind + ".",
        remedy: "Use the kind review.",
    }
}
```

`#{ … }` is a Rhai map, a set of named values. The last expression of a Rhai
function is its return value. Thus, `select` returns the refusal map when the
kind is not `review`.

The entry exports constants and defines public functions with the parameter counts below.
Other constants and functions can serve as helpers.
Top-level statements run once before the loader and selection.
See [define a configuration script](04-write-a-configuration-script.md#define-a-configuration-script-and-read-the-request).

| Declaration | Contract |
|---|---|
| `export const SCHEMA_VERSION = 4;` | Required integer 4. Another integer, such as 3, gives `unsupported_version`. A missing or mistyped export gives `config_invalid`, status 3. |
| `export const VERSION = "...";` | Required nonblank owner-maintained string. The notice reports it independently of Ravel's package version. |
| `fn select(request, context)` | Required public function with two parameters. Returns a selected or refused map. The second argument is the delivered selection context or `()`. |
| `fn load_context(request)` | Optional public function with one parameter. Returns selection context or a refusal before `select`. A return of `()` gives `context_invalid`. |

Functions read top-level constants through `global::NAME`.
They do not capture variables around them.
Ravel checks undefined variables at compilation and refuses absent map properties at execution.
Ravel disables `eval`.
`print` writes to the script's captured standard output, and Rhai `debug` writes to its captured standard error with source information.
Both streams count towards the diagnostics bound and reach the caller's standard error.

### `SelectionRequest`

#### Lua request

Ravel builds a **selection request** from caller inputs and effective
bounds. A Lua loader receives one argument, the request. A Lua route
function receives a request and the delivered selection context. Use the
loader's result to pass data to the route. Changes to the loader's
copy of the request do not change the next copy.

| Lua record field | Value |
|---|---|
| `kind`, `originalPrompt` | The kind and the original task text, unchanged |
| `cwd` | The caller's working directory |
| `params` | String values by name. For example, `--param profile=careful` gives `request.params.profile` the string `"careful"`. |
| `taskFile`, `taskId` | Absolute task file path and task ID, each `nil` if absent |
| `context` | Checked caller data before the loader, or `nil` |
| `limits` | The [effective bounds](#bounds) |

A Lua record rejects an unknown field. For example,
`request.prompt` fails. Use [a prompt marker](#lua-routes).
`skills` and `schemaVersion` also do not exist here. A missing
key in plain data such as `params` gives `nil`.
See [caller data](04-write-a-configuration-script.md#read-the-callers-data).

#### Rhai request

Rhai passes the request to the loader and `select` as their first
argument. The selection request is a Rhai map. Every field below is present.
An absent optional input has the value `()`, Rhai's empty value, not an empty
string. The request carries data and limits, never the session-result context.

> **Fragment.** A real request, from the checkout build on 2026-11-02. The
> configuration script printed `ravel::json_encode(request)`, and the Ravel CLI wrote that line on
> standard error. This block omits the other lines and the command. It shows
> the working directory of the other fragments of this chapter.

```text
config stdout: {"context":null,"cwd":"/private/tmp/ch6","kind":"review","limits":{"contextBytes":262144,"diagnosticsBytes":262144,"harnessRuns":0,"messageBytes":1048576,"selectionMs":30000,"sourceBytes":65536,"sources":256},"originalPrompt":"Review the changes to src/parse.rs and tests/parse.rs in the last commit.\nCheck that the code is correct and that the tests cover each change.\n\nWhen the review is complete, end this session with one command:\n- If you found no problem, run: ravel end-session approved\n- If you found a problem, write your findings to review-notes.md.\n  Then run: ravel end-session changes-needed\n","params":{"repo":"ravel"},"prompt":"Review the changes to src/parse.rs and tests/parse.rs in the last commit.\nCheck that the code is correct and that the tests cover each change.\n\nWhen the review is complete, end this session with one command:\n- If you found no problem, run: ravel end-session approved\n- If you found a problem, write your findings to review-notes.md.\n  Then run: ravel end-session changes-needed\n","schemaVersion":4,"skills":null,"taskFile":null,"taskId":"T-17"}
```

The caller gave `--kind review`, `--param repo=ravel`, `--task-id T-17` and
`--prompt-file review-prompt.txt`, the prompt file of chapter 1's review. The
prompt keeps each newline of the file, also the last one, which JSON shows as
`\n`. JSON shows each `()` as `null`, so `context`, `skills` and `taskFile`
were `()` in the script. See [read the request](04-write-a-configuration-script.md#define-a-configuration-script-and-read-the-request).

| Field | Value and limits | Taught in |
|---|---|---|
| `schemaVersion` | Always the integer `4`, the version of the interface between Ravel and the configuration script. The selection context has its own `schemaVersion`, `1`. | [Read the request](04-write-a-configuration-script.md#define-a-configuration-script-and-read-the-request) |
| `kind` | Required nonempty caller token, unchanged from `--kind`. Ravel defines no catalogue. | [Caller inputs](05-running-sessions.md#supply-the-prompt-and-caller-data) |
| `originalPrompt` | Required UTF-8 string, possibly empty, with a maximum of 1,048,576 bytes and no NUL. The caller bytes and newlines stay unchanged. Read this field when the script examines the task. | [Prompt delivery](05-running-sessions.md#supply-the-prompt-and-caller-data) |
| `prompt` | Required UTF-8 string: the prompt to give to the program. With skill delivery disabled, it holds the same bytes as `originalPrompt`. With delivery enabled, it is the [prepared prompt](#skill-delivery-at-launch). The configuration script chooses how to give it to its program. | [Prompt delivery](05-running-sessions.md#supply-the-prompt-and-caller-data) |
| `cwd` | The caller's working directory as data. Relative input paths and selected program paths resolve from it. The worker starts in a private directory. The script cannot change that directory or read files directly. | [Caller directory](05-running-sessions.md#supply-the-prompt-and-caller-data) |
| `params` | String values by caller-supplied name, or `#{}` if there are none. Names are nonempty without `=`. Ravel refuses a duplicate name. All names and values together have a maximum of 65,536 bytes. | [Caller parameters](05-running-sessions.md#supply-the-prompt-and-caller-data) |
| `taskFile` | Absolute UTF-8 path from `--task-file`, or `()`. Ravel does not canonicalise or read it, and the file does not have to exist. | [Caller data](05-running-sessions.md#supply-the-prompt-and-caller-data) |
| `taskId` | Nonempty opaque UTF-8 string of at most 1,024 bytes, or `()`. It names no Ravel record. | [Caller data](05-running-sessions.md#supply-the-prompt-and-caller-data) |
| `context` | The caller's checked selection context, or `()`, before Ravel attaches `measured`. A loader sees this input, also when it returns different data for `select`. | [Caller and delivered documents](04-write-a-configuration-script.md#supply-selection-context) |
| `skills` | `()` with skill delivery disabled. Otherwise a map with exactly `descriptorPath`, `sources`, `directories` and `mandatory`, as in the descriptor. It holds no prompt offsets. | [Read the request](04-write-a-configuration-script.md#define-a-configuration-script-and-read-the-request) |
| `limits` | Required map with the seven effective fields in [Bounds](#bounds). A change to this map cannot change enforcement. | [Effective bounds](04-write-a-configuration-script.md#set-bounds-and-environment-grants-in-the-settings) |

## Selection and refusal

During selection, the script chooses what to run for the requested kind.
A Lua script gives the kind a route. In Rhai, `select` returns a map that
names the program and its arguments. Either script can instead refuse
the request and tell the caller how to correct it.

### Lua routes

A route is what a Lua configuration script gives one kind. A harness route
names a harness entry of the settings, and the harness adapter builds its
command line. A command route names a program and its arguments. See
[put each kind and its route in one table](04-write-a-configuration-script.md#put-each-kind-and-its-route-in-one-table).

For example, a review can choose a named harness or construct the entire command.
A [configuration table](#contents-of-a-configuration-script) can also
give a function, a [model decision](#model-decisions) or a refusal
in place of either table. A function returns another route value.
A chain of functions can be up to 16 deep. A `nil` result gives
`selection_abstained`. An uncaught error gives `selection_threw`.

| Field | Harness route | Command route |
|---|---|---|
| `harness` or `program` | Require `harness`, a [settings entry](#settingsjson) with an adapter. | Require `program`, an absolute path, a relative path with a slash or a name on `PATH`. |
| `provider` | Required owner label | Required owner label |
| `model` | Required model for the adapter | Required label |
| `effort` | Optional. Without it the harness chooses. | Required label |
| `directories` | Optional array of absolute paths. Ravel passes the paths without resolution. | Omit. |
| `args` | Optional array of extra string arguments before the prompt | Required array of strings, markers or joined arguments |
| `reason` | Optional. Ravel supplies a reason if absent. | Same |
| `applied`, `available`, `bare_names` | Optional [skill lists](#lua-skill-selection) | Same. Applied hooks require a harness route. |

Use exactly one form. Unknown fields fail. Strings must contain
no NUL and must be nonblank except for arguments. Ravel expands
no shell expressions. For example, `"--query=" .. ravel.prompt`
joins a prefix and the prepared prompt into one argument.
Use `..` with strings, markers and joined arguments only.

| Command marker | With skills | Without skills |
|---|---|---|
| `ravel.prompt` | Whole preamble and task block | Original prompt |
| `ravel.original_prompt` | Original prompt | Original prompt |
| `ravel.preamble` | Whole preamble | Empty string |

Ravel replaces each occurrence at launch. With no marker Ravel
inserts neither task nor skill text. A literal copy can expose
the task in the [notice](#json-routing-notice).

To share fields, put base tables in the list part of a route.
For example, `{ base, effort = "high" }` replaces the effort of
`base`. An array replaces the whole array. Ravel merges bases
first. Two bases with the same field give `route_conflict` even
with a local replacement. A cycle or depth above eight also fails.

| Adapter | Interactive arguments | Decision arguments |
|---|---|---|
| `claude-code` | `--model MODEL`, optional `--effort EFFORT`, `--add-dir DIR` for each directory, then options and `-- PROMPT` | `-p` for text |
| `codex` | `--model MODEL`, optional `-c` with `model_reasoning_effort` as a quoted TOML string, directories as for Claude Code, options and `-- PROMPT` | `exec` for the final message |
| `opencode` | `mini --standalone` with `--model CONNECTION/MODEL` and one `--prompt=TEXT` argument. Extra directories request permission. Denials still apply. | `run --standalone --format json` for one complete answer |

For OpenCode give the whole model ID. Use `effort` to append
`#variant`. Ravel joins the prompt to its option so that a prompt
such as `--help` stays text. For `route_unsupported` check the
[connection](04-write-a-configuration-script.md#choose-a-service-in-opencode)
and these rules.

| Input | OpenCode adapter check |
|---|---|
| `model` | Include a slash. Extra slashes can be part of the model. Each part must have a nonblank character. The ID cannot start with `-`. Neither the model nor the effort can contain `#`. |
| `directories` | Use absolute paths without `*`, `?`, backslashes or components of `.` or `..`. |
| `args` | Omit `--model`, `-m`, `--variant`, `--prompt`, `-p`, `--server`, `--worktree`, `-w`, `--auto`, `--format`, `--attach`, `--no-standalone`, `--standalone`, `--dir`, `--cwd` and `--`. Skill delivery also reserves `--agent`. These rules include forms with `=`. |

OpenCode can load a project plugin before the session can check
trust. Ravel checks the working directory and each ancestor even
inside `trustedProjectRoots`. Move trusted plugins into the
owner's OpenCode configuration. Neither `.opencode/plugin` nor
`.opencode/plugins` can be present.

Check `opencode.json` and `opencode.jsonc` both directly and under
`.opencode/` at each level. Each file that exists must be a readable
regular file of at most 1 MiB. A symbolic link fails the check.

Use one plain JSON object even in a `.jsonc` file. Omit `{env:`
and `{file:`. Omit `plugin` and `plugins` or give them empty arrays.
See [the review setup](04-write-a-configuration-script.md#replace-a-gemini-cli-entry-with-opencode).

To decline a request, return `ravel.refuse` with exactly `code`,
`message` and `remedy`, all nonblank strings. The caller gets
`config_refused` and your code in `configCode`. See
[the complete example](04-write-a-configuration-script.md#select-a-command-or-refuse).

### Model decisions

Use `ravel.decide` to let a model choose by name from a fixed menu.
That model is the deciding model. It runs in a
[harness run](#harness-run-request), and it never chooses a route outside
the menu. For example, a small change can take a short review. A larger
change can take a full review. See [the fake adviser](04-write-a-configuration-script.md#test-a-menu-with-a-fake-adviser).

| Field | Rule |
|---|---|
| `ask` | Required harness route for the deciding model |
| `choose` | Required table of 1–16 entries. Each gives a route table in `route` and a nonblank description in `when`. Names start with a lowercase ASCII letter. Use 1–64 lowercase ASCII letters, digits, underscores or hyphens. |
| `question` | Optional nonblank text before the menu. The default asks which route best fits the task. |
| `sees` | Optional array of distinct extra fields from `kind`, `cwd`, `params`, `taskId` and `context`. Default is none. |
| `fallback` | Optional name of a menu entry for a failed decision |
| `timeoutMs` | Optional integer of at least 1,000 ms. Ravel reserves six seconds of the time left for cleanup and the answer. A smaller `timeoutMs` shortens the run of the deciding model further. |

Ravel checks the table at the call. A bad field gives
`host_request_invalid`. The deciding model gets the question, names and
descriptions in name order, any extra fields, the answer format
and the original prompt on standard input. No selected skills or
terminal reach it. Check `decision_tools` and [account warnings](#account-warnings).
The harness can have tools even with an empty `sees`.

| `outcome` | Cause |
|---|---|
| `chosen` | One JSON object with exactly `choice` (a menu name) and `reason` (a string). Ravel permits outer white space and one outer Markdown fence. |
| `no_budget` | No harness run left |
| `no_time` | Less than 1,000 ms after a six-second reserve for cleanup and the answer |
| `unavailable` | No program started. The budget stays unchanged. |
| `timed_out` | The run reached its own deadline. |
| `failed` | Signal, excess output, nonzero exit, permission failure or failed or incomplete OpenCode stream |
| `invalid_answer` | Multiple answers or an answer outside the required shape |

Only `chosen` uses the model's choice. Other outcomes take the
fallback or give `decision_failed`. A route keeps its own reason.
Check `decision.outcome` even if the reason looks normal.
An unsupported adapter at the call gives `route_unsupported`.
Cancellation, the whole deadline and failed cleanup can end
evaluation even with a fallback.

### `Selected`

When a Rhai script chooses a program, it returns a
**Rhai selection**, a map with `status: "selected"`. The selected map is the
command that `select` returns. `program` and `args` are the command that Ravel
runs. The other fields are labels.

A label describes the choice of the script, but it does not configure the
harness. For example, a script that selects Claude Code puts the model option
of Claude Code in `args`. The `model` label only tells the caller which model
the script chose. Ravel writes the labels in the
[routing notice](#standard-streams) on the caller's standard error. The labels
do not reach the program.

All seven fields are required, and Ravel refuses unknown fields. Ravel
validates the shape, then resolves the program. It does not check that the
prompt is in the arguments or that the labels describe the actual program.
The [contents entry](#contents-of-a-configuration-script) shows a Rhai selection, and the table
gives its values. See [select a command](04-write-a-configuration-script.md#select-a-command-or-refuse).

| Field | Accepted value and effect | Taught in |
|---|---|---|
| `status` | Literal `"selected"`. | [Select or refuse](04-write-a-configuration-script.md#select-a-command-or-refuse) |
| `program` | Nonblank string without NUL. It is an absolute path, a path relative to the caller that contains `/`, or a bare name that Ravel finds through the caller's `PATH`. It also supplies `argv[0]`. | [Program resolution](05-running-sessions.md#supply-the-prompt-and-caller-data) |
| `args` | Array of strings after `program`. Ravel accepts an empty array and empty strings, but not NUL. Each string is one argument. Ravel does no word splitting, shell expansion or template interpretation. | [Construct arguments](04-write-a-configuration-script.md#select-a-command-or-refuse) |
| `provider` | Nonblank owner label for the model origin. Ravel reports it as given. Ravel does not infer it or use it to contact a provider. | [Rhai selection labels](04-write-a-configuration-script.md#select-a-command-or-refuse) |
| `model` | Nonblank owner label. It does not have to occur in `args`, and it does not configure the selected program by itself. | [Rhai selection labels](04-write-a-configuration-script.md#select-a-command-or-refuse) |
| `effort` | Nonblank owner label. Ravel defines no effort levels and does not change this label into a flag. | [Rhai selection labels](04-write-a-configuration-script.md#select-a-command-or-refuse) |
| `reason` | Nonblank explanation by the owner. Ravel reports it verbatim in routing diagnostics. | [Rhai selection labels](04-write-a-configuration-script.md#select-a-command-or-refuse) |

### `Refused`

A Rhai script can decline a request, for example a
kind that has no route. The script then returns a **refusal**: a map with `status: "refused"`.
The refused map declines the request from `select` or `load_context`. All four
fields are required, and Ravel refuses unknown fields. Ravel launches no final
managed process and tries no other route.

A valid refusal reports Ravel's `config_refused`,
status 3, with the owner's code beside it as `configCode`. The stage is
`selection` for `select` and `context` for `load_context`. See [return a refusal](04-write-a-configuration-script.md#select-a-command-or-refuse)
and [refuse from a loader](04-write-a-configuration-script.md#supply-selection-context).

| Field | Accepted value and effect | Taught in |
|---|---|---|
| `status` | Literal `"refused"`. | [Return a refusal](04-write-a-configuration-script.md#select-a-command-or-refuse) |
| `code` | Nonblank owner-defined string. It is separate from the namespace of Ravel's diagnostic codes. | [Return a refusal](04-write-a-configuration-script.md#select-a-command-or-refuse) |
| `message` | Nonblank explanation of what prevents selection. | [Return a refusal](04-write-a-configuration-script.md#select-a-command-or-refuse) |
| `remedy` | Nonblank action that the caller or owner can take. | [Return a refusal](04-write-a-configuration-script.md#select-a-command-or-refuse) |

What does the caller receive after a refusal? The configuration script of the
[contents entry](#contents-of-a-configuration-script) refuses the kind `deploy` with the code
`unknown_kind`. The Ravel CLI writes the refusal on the caller's standard
error and exits with status 3. Standard output stays empty. The
[diagnostic codes](#diagnostic-codes) entry shows the real text, and the
[JSON failure document](#json-failure-document) entry shows the JSON form.

### Diagnostic codes

Did a session fail with a code such as `config_refused`? Find the code in the
tables below. Each row gives the stage, the status and what to do next. The
Ravel CLI writes each failure on the caller's standard error. Without
`--json`, the first line has the form `ravel: refused (CODE, stage STAGE):`,
and each detail follows on its own line.

> **Fragment.** Standard error of a refused request, from the checkout build on
> 2026-10-29. The configuration script of the
> [contents entry](#contents-of-a-configuration-script), saved as
> `refuse.rhai` in `/tmp/ch6`, refused the kind `deploy`. This block omits the
> command and its status, 3.

```text
ravel: refused (config_refused, stage selection): the configuration script /private/tmp/ch6/refuse.rhai refused the selection: This configuration script has no rule for the kind deploy.
  input: --kind deploy
  source: /private/tmp/ch6/refuse.rhai
  config code: unknown_kind
  remedy: Use the kind review.
```

`config_refused` is Ravel's code. `unknown_kind` is the code of the owner,
from the refusal map. Ravel supplies the first line up to “refused the
selection:”, and the input and source lines. The configuration script
supplies the rest of the first line, the config code and the remedy.

With `--json`, the same failure is a
[JSON failure document](#json-failure-document). In a JSON failure document,
`error.code`, `error.stage` and `error.exit` identify a Ravel failure. These
tables give the usual classification of each code.

Cancellation has priority over a failure that already occurred.
Failed evaluation harness cleanup can replace a deadline with status 5.
After evaluation, the original error decides the code and status.
Ravel reports later cleanup errors beside it. Thus, a code in these tables can also occur
as retained detail beside a different outcome.

Read the complete standard error
stream. See [interpret notices](05-running-sessions.md#read-notices-separately-from-results).

| Code | Stage | Status | Meaning and remedy | Taught in |
|---|---|---|---|---|
| `command_language_unsupported` | `cli` | 2 | The command does not support the language of the entry. Use inspection and preview with Lua. Use `skills resolve` without a Lua entry. | [Inspect](#inspect-config) |
| `malformed_input` | `cli` | 2 | Invalid command-line input, numeric setting or grant name. Also check the [encoded request size](#bounds). Correct the named input and range. An invalid setting fails even with a valid flag. | [Inputs](05-running-sessions.md#supply-the-prompt-and-caller-data), [settings](04-write-a-configuration-script.md#set-bounds-and-environment-grants-in-the-settings) |
| `prompt_unreadable` | `cli` | 2 | Ravel cannot open or read the prompt file, or the file is a terminal. Supply a readable file that is not a terminal, or use `--prompt`. | [Prompt inputs](05-running-sessions.md#supply-the-prompt-and-caller-data) |
| `prompt_invalid` | `cli` | 2 | The prompt is invalid UTF-8, contains NUL or is larger than 1 MiB. Correct the encoding or the content, or make the prompt shorter. | [Prompt inputs](05-running-sessions.md#supply-the-prompt-and-caller-data) |
| `settings_invalid` | `cli` | 2 | The settings file, a key or a nested entry is invalid, or an object repeats a member name. Check the named location against the seven optional Lua settings or the six Rhai settings. | [Settings and bounds](04-write-a-configuration-script.md#set-bounds-and-environment-grants-in-the-settings) |
| `excluded_grant` | `cli` | 2 | A grant in the settings or in a flag names a reserved variable or prefix: a dynamic-loader control or one of Ravel's own names. Remove the grant. | [Grants](04-write-a-configuration-script.md#set-bounds-and-environment-grants-in-the-settings) |
| `confinement_withdrawn` | `cli` | 2 | The command line holds `--confine` or `--runtime-read`, which Ravel 2.x does not accept. Remove both flags, and select the sandbox of the harness in the configuration script. Ravel 1.1 keeps `--confine`. | [What the managed process receives](05-running-sessions.md#know-what-the-managed-process-receives) |
| `exit_dir_unusable` | `cli` | 2 | The parent of the result channel is unusable. Name a writable directory that exists, or omit `--exit-dir`. | [Channel placement](05-running-sessions.md#know-what-the-managed-process-receives) |
| `cwd_unavailable` | `authority` or `cli` | 3 or 2 | Ravel cannot get the caller's directory. Inspection gives `cli` and 2. Run from a readable directory that exists. | [Caller directory](05-running-sessions.md#supply-the-prompt-and-caller-data) |
| `home_unset` | `authority` | 3 | The default entry has no absolute `HOME`. Set an absolute `HOME` or use `--config`. | [Define a configuration script](04-write-a-configuration-script.md#define-a-configuration-script-and-read-the-request) |
| `config_conflict` | `authority` | 3 | Both personal scripts exist. Keep one or name the script with `--config`. | [Entry rules](#configrhai) |
| `project_untrusted` | `authority` | 3 | A project directory lies outside the trusted trees. Leave the tree or review it before you grant trust. | [Entry rules](#configrhai) |
| `config_missing` | `authority` | 3 | No default entry exists. Create `config.lua` or name a file with `--config`. | [Define a configuration script](04-write-a-configuration-script.md#define-a-configuration-script-and-read-the-request) |
| `config_unreadable` | `authority` | 3 | The entry is not a readable regular UTF-8 file within 1 MiB, or its path or extension is unusable. Supply a valid `.lua` or `.rhai` entry. | [Define a configuration script](04-write-a-configuration-script.md#define-a-configuration-script-and-read-the-request) |
| `worker_missing` | `worker` | 5 | Ravel cannot locate its executable, or the system cannot find the file at the start of the worker. Repair the installation. For other failures to start the worker, see `worker_failed`. | [Validate with fake agents](04-write-a-configuration-script.md#validate-a-configuration-script-with-fake-agents) |
| `worker_identity_mismatch` | `worker` | 5 | The re-executed worker reports a different protocol, package, build or engine identity. Reinstall Ravel and start a new invocation. | [Validate with fake agents](04-write-a-configuration-script.md#validate-a-configuration-script-with-fake-agents) |
| `worker_failed` | `worker` | 5 | The preparation, execution or required teardown of the worker failed. Examine the retained operation details, and repair the installation or the named resource. | [Operational failures](05-running-sessions.md#read-notices-separately-from-results) |
| `protocol_error` | `worker` | 5 | The private worker conversation is malformed or closed unexpectedly. Retain the diagnostics and reinstall or rebuild Ravel. | [Validate with fake agents](04-write-a-configuration-script.md#validate-a-configuration-script-with-fake-agents) |
| `selection_timeout` | `evaluation` | 124 | The whole deadline expired during worker startup, imports, loader, selection or host calls. Reduce the work or increase the permitted deadline. Failed harness cleanup can replace this outcome. | [Settings and bounds](04-write-a-configuration-script.md#set-bounds-and-environment-grants-in-the-settings) |
| `selection_cancelled` | `evaluation` | 129/130/143 | HUP, INT or TERM ended the selection. Retain the cleanup reports, and try again only if the caller still wants the work. Termination by the signal is the usual outcome at the process level. | [Selection cancellation](05-running-sessions.md#cancel-during-selection-or-supervision) |
| `output_limit` | `evaluation` | 3 | The standard output and standard error of the worker together are larger than 262,144 bytes (256 KiB). Print less. Ravel keeps the first part of the output for diagnosis and accepts no command. | [Output bound](04-write-a-configuration-script.md#set-bounds-and-environment-grants-in-the-settings) |
| `config_import_failed` | `load`, `context` or `selection` | 3 | A Lua `require` can fail in any of these phases. A module read, import cycle, module-count breach or top-level execution failed. Correct the file, import chain or top-level code. | [Lua modules](#lua-modules), [import other Rhai files](04-write-a-configuration-script.md#import-other-rhai-files) |
| `config_load_failed` | `load` | 3 | An uncaught error in the Lua entry stopped its load. Check the file and line of the error. | [Lua entry](#configlua) |
| `config_invalid` | `load` or `validation` | 3 | The configuration table or a fixed route has an extra field, a missing required field or a wrong shape. Check the named Lua field or fixed route. For Rhai check exports, visibility and parameter counts. | [Contents](#contents-of-a-configuration-script) |
| `unsupported_version` | `load`, `validation` or `context` | 3 | The script or the selection context gives a version that Ravel does not support. Supply the whole supported shape. Use Lua `contract` 1, Rhai `SCHEMA_VERSION` 4 or context `schemaVersion` 1. | [Contents](#contents-of-a-configuration-script) |
| `kind_not_routed` | `selection` | 3 | The kind has no rule, and the table has no `otherwise`. Add the kind or `otherwise`. | [Contents](#contents-of-a-configuration-script) |
| `route_conflict` | `load` or `selection` | 3 | Two bases of a route give the same field, or the bases form a cycle or go too deep. Remove a duplicate field between bases, a cycle or excess depth. | [Lua routes](#lua-routes) |
| `route_unsupported` | `selection` | 3 | The adapter does not accept the route. Check the adapter, model, options, permissions and inherited OpenCode settings. | [Lua routes](#lua-routes) |
| `decision_failed` | `selection` | 3 | The model decision gave an outcome other than `chosen`. Check the outcome and budget. No fallback applies. | [Model decisions](#model-decisions) |
| `message_too_large` | `selection` | 3 | A host request, selection result or failure frame exceeds the 1 MiB worker-message bound. Reduce the data. The delivered selection context has its separate budget. | [Settings and bounds](04-write-a-configuration-script.md#set-bounds-and-environment-grants-in-the-settings) |
| `context_unreadable` | `context` | 3 | Ravel cannot read the caller document as a regular file with a canonical UTF-8 path. Correct `--context` or omit it. | [Selection context](04-write-a-configuration-script.md#supply-selection-context) |
| `context_invalid` | `context` | 3 | The caller or loader document is invalid JSON, or it has invalid fields or data. Or the loader returned nothing, unserialisable data or a malformed refusal. Correct the named location to valid selection context or a valid refusal. | [Selection context](04-write-a-configuration-script.md#supply-selection-context) |
| `context_too_large` | `context` | 3 | The caller bytes, or the delivered JSON with the measurements, are larger than the budget. Deliver less, or increase `contextBytes` or `--context-bytes` within its range. | [Selection-context budget](04-write-a-configuration-script.md#supply-selection-context) |
| `context_loader_failed` | `context` | 3 | An ordinary error escaped `load_context`. Correct the source or handle the data error. No selection follows without the required selection context. | [Selection context](04-write-a-configuration-script.md#supply-selection-context) |
| `source_too_large` | `context` | 3 | A source exceeds its read limit, or `max_bytes` exceeds the context budget. Read less or use an allowed limit. No `try` can prevent refusal. | [Selection context](04-write-a-configuration-script.md#supply-selection-context) |
| `too_many_sources` | `context` | 3 | Measured reads, with the caller document and failed UTF-8 or JSON conversion, exhausted 256 sources. Or attributed sources exceed 256. Read or attribute fewer sources. | [Selection context](04-write-a-configuration-script.md#supply-selection-context) |
| `config_refused` | `selection` or `context` | 3 | The configuration script refused. Follow the owner's `configCode`, message and remedy. | [Refusal](#lua-routes) |
| `selection_abstained` | `selection` | 3 | A Lua route function returned `nil` or Rhai `select` returned `()`. Supply a route or refusal. | [Lua routes](#lua-routes) |
| `selection_malformed` | `selection` | 3 | The route or the Rhai selection that the script returned is malformed. Correct the shape, types, NUL or excess function depth at the named location. | [Lua routes](#lua-routes) |
| `selection_threw` | `selection` | 3 | An error escaped a route function or `select`. Handle the error or return a refusal. | [Host errors](#host-data-errors) |
| `config_parse_failed` | `load` | 3 | The entry or an imported module does not compile. Correct the syntax or undefined variable at the source location. | [Validate with fake agents](04-write-a-configuration-script.md#validate-a-configuration-script-with-fake-agents) |
| `config_format_retired` | `authority` | 3 | The selected entry uses a retired format. Write `config.lua` or keep a Rhai script during the 2.x transition. | [Define a configuration script](04-write-a-configuration-script.md#define-a-configuration-script-and-read-the-request) |
| `config_reentry_refused` | `authority` | 3 | `start-session` or `preview-session` inherited `RAVEL_CONFIG_RUN` from an evaluation harness run. Call the function of the route in the configuration script directly, not another session. | [Harness runs](04-write-a-configuration-script.md#run-a-harness-during-evaluation) |
| `host_request_invalid` | `load`, `context` or `selection` | 3 | A host call has an invalid argument type, field or value. Correct the function and field at the reported location. This failure is not catchable. | [Data helpers](04-write-a-configuration-script.md#check-json-with-the-data-helpers) |
| `script_limit` | `evaluation` | 3 | The configuration script exceeded an engine bound. Reduce its operations, recursion or data size. A `try` block cannot suppress this failure. | [Settings and bounds](04-write-a-configuration-script.md#set-bounds-and-environment-grants-in-the-settings) |
| `memory_limit` | `evaluation` | 3 | The worker exceeded its 1 GiB heap bound. Reduce retained data. The worker exits, and no managed launch follows. | [Settings and bounds](04-write-a-configuration-script.md#set-bounds-and-environment-grants-in-the-settings) |
| `harness_budget_exhausted` | `evaluation` | 3 | The configuration script requested a harness run with no runs left. Reduce calls or raise `budgets.harnessRuns` in the settings, at most to 16. No caller flag raises it. | [Harness runs](04-write-a-configuration-script.md#run-a-harness-during-evaluation) |
| `harness_cleanup_failed` | `evaluation` | 5 | A harness run left a group, failed reap or failed required cleanup. Retain the reports and inspect the named resources. This failure replaces an evaluation deadline. | [Harness runs](04-write-a-configuration-script.md#run-a-harness-during-evaluation) |
| `program_not_found` | `resolution` | 127 | The selected path does not exist, or no entry of the caller's `PATH` has the bare name. An unset `PATH` gives no match. An empty entry searches the current directory. Correct the path or `PATH`. | [Program resolution](05-running-sessions.md#supply-the-prompt-and-caller-data) |
| `program_unexecutable` | `resolution` | 126 | The selected file is not an executable regular file, or a bare name found an unusable file and no later executable match. Correct the permissions, the file or `PATH`. | [Program resolution](05-running-sessions.md#supply-the-prompt-and-caller-data) |

| Code | Stage | Status | Meaning and remedy | Taught in |
|---|---|---|---|---|
| `cancellation_unavailable` | `exec` or `skills` | 5 | For `skills resolve` the stage is `skills`. The Ravel CLI cannot prepare for cancellation. Examine the reported OS error and the execution environment. | [Operational failures](05-running-sessions.md#read-notices-separately-from-results) |
| `signal_state_unavailable` | `exec` or `skills` | 5 | For `skills resolve` the stage is `skills`. The capture of the signal state at entry, or a required transition of the signal state, failed. Retain all reports, and correct the execution environment. Do not treat any result as success. | [Know when Ravel cannot guarantee cleanup](05-running-sessions.md#know-when-ravel-cannot-guarantee-cleanup) |
| `output_unavailable` | `exec`, `skills` or `cli` | 5 | Check standard output. Reservation or restoration can fail for a result. Output can also fail for `skills resolve` (`skills`) or inspection (`cli`). Supply a writable output stream, and examine any error of the restoration. | [Result output](05-running-sessions.md#accept-a-result-only-after-success) |
| `session_channel_unavailable` | `exec` | 5 | Ravel cannot allocate or prepare the private result channel. Correct the temporary storage or `--exit-dir`, and examine the reports of a partial cleanup. | [Channel placement](05-running-sessions.md#know-what-the-managed-process-receives) |
| `session_setup_failed` | `exec` | 5 | Private session files failed after preparation. Try a writable `TMPDIR` outside the project, configuration and skill cache. Preview can succeed without these files. | [Preview](#preview-session) |
| `supervision_failed` | `exec` | 127, 126 or 5 | Before the runner reports the start, ENOENT gives 127, and other failures give 126. After the start, the status is 5. Check the executable and the interpreter, the execution environment and the retained reports of the runner and the terminal. | [Launch and supervision](05-running-sessions.md#interpret-the-exit-status) |
| `session_result_missing` | `exec` | 1 | The managed process ended and sent no result, even if its own status was 0. Make the managed process call `end-session` when its work succeeds. | [The sent result and its absence](05-running-sessions.md#accept-a-result-only-after-success) |
| `session_result_invalid` | `exec` | 5 | Ravel cannot accept the sent entry in the result channel or the result bytes, for example because of an invalid encoding, type or size. If the group survives or the stop is interrupted, Ravel can skip the byte check. Cancellation takes priority. Check cleanup and use `end-session` with at most 1 MiB. | [Result validity](05-running-sessions.md#accept-a-result-only-after-success) |
| `session_cleanup_failed` | `exec` | 5 | The required cleanup of the result channel or of a private directory failed. Examine the named path and the ownership report before you remove any residue. Ravel returns no result to the caller. | [Know when Ravel cannot guarantee cleanup](05-running-sessions.md#know-when-ravel-cannot-guarantee-cleanup) |
| `process_group_survived` | `exec` | 5 | Ravel did not confirm the absence of the group when it decided the final outcome. Examine the reported group and the cleanup failures before you try again. The sent result alone is not sufficient. | [Cleanup and success](05-running-sessions.md#accept-a-result-only-after-success) |
| `session_cancelled` | `exec` | 129/130/143 | HUP, INT or TERM has priority when Ravel decides the final outcome, even after Ravel received the result. Ravel returns no result to the caller. Retain the original and cleanup errors. Try again only if the caller still wants the work. | [Cancellation](05-running-sessions.md#cancel-during-selection-or-supervision) |
| `result_write_failed` | `exec` | 5 | The final write or flush of the result failed after Ravel decided the outcome. Correct the output destination, and discard any prefix that Ravel already wrote. | [Result output](05-running-sessions.md#accept-a-result-only-after-success) |

| Code | Stage | Status | Meaning and remedy | Taught in |
|---|---|---|---|---|
| `skill_not_found` | `skills` | 3 | Ravel cannot find a skill that the skill selection names. Check the namespace and identifier in this directory. | [Names](#lua-skill-names-and-sources) |
| `skill_invalid` | `skills` | 3 | A selected skill failed its checks. For example, two files at one level can give the same identifier, or a handler can name a missing file. Correct the problem that Ravel reports for that skill or omit the skill. | [Metadata](#skill-metadata) |
| `skill_namespace_conflict` | `skills` | 3 | Two sources supply one namespace, and the skill selection names it. Give each source its own namespace. | [Names](#lua-skill-names-and-sources) |
| `skill_bare_name_conflict` | `skills` | 3 | Two skills answer one bare name. Remove one namespace from `bare_names`. | [Skill selection](#lua-skill-selection) |
| `skill_hook_unsupported` | `skills` | 3 | The route cannot carry a handler of an applied skill. Choose a harness route that can carry the applied hook. | [Limits](#adapter-limits) |
| `skill_delivery_unavailable` | `skills` | 3 or 5 | Ravel cannot prepare skill delivery. For status 3, OpenCode cannot request access to a literal path. Remove `*`, `?` and backslashes from the cache path or choose another harness. For status 5, Ravel cannot find its own executable, resolve its path or express that path in UTF-8. Run an installed copy with a UTF-8 path. | [Delivery](#skill-delivery-at-launch) |
| `skill_source_missing` | `skills` | 3 | A local source directory or a configured search directory does not exist. Or a mandatory file names a source that the default skill directory does not hold. Restore or install the source, or change the settings deliberately. | [`skills resolve`](#skills-resolve) |
| `skill_source_changed` | `skills` | 3 | A local source changed while Ravel copied it. Stop all changes to the source, then try again. | [`skills resolve`](#skills-resolve) |
| `skill_directory_invalid` | `skills` | 3 | The installation record is invalid, or an entry of the default skill directory is not a source. Remove or repair the entry, or reinstall the package that installed it. | [Default skill directory](#default-skill-directory) |
| `skill_mandatory_invalid` | `skills` | 3 | A mandatory file is missing, unreadable, not a regular file or not UTF-8. Two different references can also lead to one saved file. Restore the file or change the references. | [`skills resolve`](#skills-resolve) |
| `skill_resource_invalid` | `skills` | 3 | A link, an entry or a path that the snapshot cannot keep exactly. Repair or remove the named entry. | [`skills resolve`](#skills-resolve) |
| `skill_access_unavailable` | `skills` | 3 | A source overlaps a protected path: the configuration, the settings file or the directory of the configuration entry. The skill cache and the result channel of an enclosing session are also protected. Move the source. | [Skill delivery at launch](#skill-delivery-at-launch) |
| `skill_limit_exceeded` | `skills` | 3 | A count or a size passes a bound of a resolution, or the prepared prompt is more than 1,048,576 bytes. Configure fewer or smaller sources, or give a smaller task that refers to other files. | [Bounds, deadline and cancellation](#bounds-deadline-and-cancellation) |
| `skill_resolution_timeout` | `skills` | 124 | The resolution passed `skills.resolutionTimeoutMs`. Raise the setting, or address the latency of the storage of the source. | [Bounds, deadline and cancellation](#bounds-deadline-and-cancellation) |
| `skill_resolution_cancelled` | `skills` | 129/130/143 | HUP, INT or TERM arrived during the resolution. Ravel removed its private temporary directory and raises the same signal again. Try again only if the caller still wants the work. | [Bounds, deadline and cancellation](#bounds-deadline-and-cancellation) |
| `skill_cache_unavailable` | `skills` | 3 | Ravel cannot use the cache, because of a permission or full storage. Make the cache writable, or free storage. | [`skills resolve`](#skills-resolve) |
| `skill_cache_corrupt` | `skills` | 3 | A cached object fails its check. Stop its readers, then remove it and resolve again. | [`skills resolve`](#skills-resolve) |
| `skill_cleanup_failed` | `skills` | 5 | Ravel cannot remove its own private temporary directory. Remove the named directory when no resolution runs. | [`skills resolve`](#skills-resolve) |
| `random_unavailable` | `skills` | 5 | The operating system gave no random bytes for the nonce of the caller block. Or 16 attempts failed to give a unique delimiter. Repair the random source, then start the session again. | [Skill delivery at launch](#skill-delivery-at-launch) |

An `end-session` failure is a plain `ravel: end-session:` message with
status 1. It is not an entry in the JSON code table. A missing, empty or stale
`RAVEL_EXIT_FILE`, an oversized argument or a failed send does not mean an
empty result. See [send and accept results](05-running-sessions.md#accept-a-result-only-after-success).

## Selection context and host capabilities

### `Context` and `DeliveredContext`

You may want facts about the task to change the choice of the configuration
script. For example, a large change can go to a higher effort.
**Selection context** carries such facts to a Lua route function
or Rhai `select` as the second argument. The data grants no
authority to execute a command. Keep it separate from the
session-result context, the path in `RAVEL_EXIT_FILE`.

> **Fragment.** A real caller document and the delivered selection context that
> `select` received, from the checkout build on 2026-10-29. The caller gave
> `--context context.json`, and the configuration script printed
> `ravel::json_encode(context)`. This block omits the command and the other
> lines on standard error.

```text
$ cat context.json
{"schemaVersion":1,"summary":"Review the change","facts":{"effort":"high"}}
config stdout: {"facts":{"effort":"high"},"measured":[{"bytes":76,"name":"/private/tmp/ch6/context.json","sha256":"695ce021a52f9af91d5b1b71e5571bbe1096b0c9543f108c8fc7864453512d88","via":"--context"}],"schemaVersion":1,"summary":"Review the change"}
```

The script had no `load_context`, so `select` received the caller's document.
Ravel added `measured`, with the size and the SHA-256 digest of the 76 bytes
that it read. The script can now read `context.facts.effort` and choose the
effort `high`.

Selection context is a JSON document. `--context` supplies it, or
`load_context` returns it. An absent optional field means unknown, which is different from a
known empty object, array or string. Ravel refuses unknown top-level fields,
for example `program`, `args`, `argv`, `command`, `select`, `load_context`, `env`,
`environment`, `exec`, `shell` and `script`. These names inside free-form JSON
facts stay data. See [supply selection context](04-write-a-configuration-script.md#supply-selection-context).

| Field | Accepted value | Taught in |
|---|---|---|
| `schemaVersion` | Required number `1`. The Rhai selection request has its own `schemaVersion`, `4`. | [Selection-context shape](04-write-a-configuration-script.md#supply-selection-context) |
| `summary` | Optional string, which can be empty. | [Selection-context shape](04-write-a-configuration-script.md#supply-selection-context) |
| `acceptanceCriteria` | Optional array of strings. The array and the strings can be empty. | [Selection-context shape](04-write-a-configuration-script.md#supply-selection-context) |
| `facts` | Optional object that maps names to JSON values. A fact is data. Ravel never runs it as a command. | [Selection-context shape](04-write-a-configuration-script.md#supply-selection-context) |
| `assessments` | Optional object that maps names to attributed `{ by, value }` objects. | [Attributed judgements](04-write-a-configuration-script.md#supply-selection-context) |
| `sources` | Optional array of 256 or fewer attributed source records. These records are separate from measured reads. A record does not cause the read of a file. | [Source attribution](04-write-a-configuration-script.md#supply-selection-context) |

The delivered selection-context map adds `measured` to the accepted document. Neither the caller nor the loader supplies that field.
Without a loader, the selection step receives the caller document with the
measurements. With no document it receives `nil` in Lua or `()` in Rhai.

A loader replaces the document that the route receives, but `request.context`
still gives the caller's original input. Ravel does not merge the two
automatically. Ravel refuses a loader that returns nothing. See
[caller and delivered documents](04-write-a-configuration-script.md#supply-selection-context).

`measured` holds the successful reads in order. The caller's `--context`
document comes first when present, then successful `load_context` reads,
also repeated reads of one file. Top-level and selection reads appear
only in the notice's `reads` list.

The separate limit of this list is 256 records. The
compact encoding of the whole delivered document, with this list, must fit
`contextBytes`. Source attribution and measurement do not prove who the
author was or that a claim is true. See
[measurement and its limits](04-write-a-configuration-script.md#supply-selection-context).

### Nested data and measured records

This entry gives the shapes inside a selection-context document: assessments,
source records and the records of measured reads. Use it when Ravel refuses a
document as `context_invalid` and names a field.

JSON data allows null, booleans, finite numbers, strings, arrays and objects of
JSON values. Ravel cannot deliver cycles, executable values or other values
that are not JSON. An object whose only key is `$ravel` is ordinary JSON data. See
[JSON data in selection context](04-write-a-configuration-script.md#supply-selection-context).

| Type and field | Accepted value or meaning | Taught in |
|---|---|---|
| `Assessment.by` | Required nonblank string that names who made the judgement. | [Assessments](04-write-a-configuration-script.md#supply-selection-context) |
| `Assessment.value` | Required JSON value. Null is valid. Ravel refuses unknown assessment fields. | [Assessments](04-write-a-configuration-script.md#supply-selection-context) |
| `SourceRecord.name` | Required nonblank name, such as a path, URL or evidence label. It does not cause a read. | [Attributed sources](04-write-a-configuration-script.md#supply-selection-context) |
| `SourceRecord.sha256` | Optional digest of exactly 64 lowercase hexadecimal digits. At least this field or `version` is required. | [Attributed sources](04-write-a-configuration-script.md#supply-selection-context) |
| `SourceRecord.version` | Optional nonblank version string. At least this field or `sha256` is required. Ravel accepts both. | [Attributed sources](04-write-a-configuration-script.md#supply-selection-context) |
| `SourceRecord.bytes` | Optional nonnegative whole-number byte count. Ravel refuses unknown source-record fields. | [Attributed sources](04-write-a-configuration-script.md#supply-selection-context) |
| `MeasuredSource.name` | Required canonical file path of the source that Ravel measured. | [Measured sources](04-write-a-configuration-script.md#supply-selection-context) |
| `MeasuredSource.via` | Required `"--context"`, `"read_text"` or `"read_json"`. It identifies the read. | [Measured sources](04-write-a-configuration-script.md#supply-selection-context) |
| `MeasuredSource.bytes` | Required count of the bytes that Ravel actually read, before it parses any JSON. | [Measured sources](04-write-a-configuration-script.md#supply-selection-context) |
| `MeasuredSource.sha256` | Required lowercase SHA-256 digest of those bytes. | [Measured sources](04-write-a-configuration-script.md#supply-selection-context) |
| `ReadSource.name` | Required canonical file path that the host returns beside the content of a read. | [Host reads](04-write-a-configuration-script.md#supply-selection-context) |
| `ReadSource.bytes` | Required actual byte count that the host returns. | [Host reads](04-write-a-configuration-script.md#supply-selection-context) |
| `ReadSource.sha256` | Required lowercase SHA-256 of the bytes that the host read. The configuration script can put the three-field object in the attributed `sources`. | [Host reads](04-write-a-configuration-script.md#supply-selection-context) |

### Host capabilities

A configuration script cannot read a file, read the environment or run a
program by itself. When it needs one of these effects, it calls a
**host capability**. For example, Lua `ravel.read_json` reads
a JSON file. Rhai spells that call `ravel::read_json`.

How does a host call work? The configuration worker sends the request to the Ravel
CLI over a private socket and waits. The Ravel CLI checks the request, does
the work and sends the answer back. Then the script continues with the
returned value. The reads `read_text` and `read_json`, and `env`, `harnesses`, `remaining` and
`run_harness` work in this way. The data helpers, `json_parse`, `json_encode`,
`json_check`, `uuid_v4`, `path_resolve` and `path_parent`, compute inside the
worker and send no request.

The table uses Lua names. In Rhai replace `ravel.` with `ravel::`.
Lua permits reads at load but refuses `ravel.run_harness` there.
Use it in `load_context` or a route function.
Calls are synchronous, so only one host call runs at a time.
See [host capabilities](04-write-a-configuration-script.md#check-json-with-the-data-helpers).

| Function | Arguments, return value and failure |
|---|---|
| `ravel.read_text(path)` | Read a nonempty string path to a regular UTF-8 file. A relative path uses `request.cwd`. Return `{ text, source }`, with the [`ReadSource` record](#nested-data-and-measured-records). |
| `ravel.read_text(path, max_bytes)` | The same read with an explicit positive integer byte limit, at most `contextBytes`. The default is the smaller of 65,536 and `contextBytes`. |
| `ravel.read_json(path)` | The same read and measurement, then a strict JSON parse. Return `{ value, source }`. JSON depth is at most 100 levels. |
| `ravel.read_json(path, max_bytes)` | The same JSON read with the explicit limit described for `read_text`. |
| `ravel.json_parse(text)` | Parse a string as strict JSON. Return Lua data. Invalid JSON or depth beyond 100 levels throws `json_invalid`. |
| `ravel.json_encode(value)` | Return canonical JSON text, with sorted object keys and no whitespace. A value without a JSON form throws `json_unencodable`. |
| `ravel.json_check(value, schema)` | Check the JSON Schema subset below and return the value unchanged. Throw `schema_invalid`, `json_unencodable` or `json_mismatch` on failure. |
| `ravel.uuid_v4()` | Return a random version-4 UUID string in lowercase hexadecimal. If the operating system supplies no random bytes, throw `random_unavailable`. |
| `ravel.path_resolve(base, path)` | Both arguments are strings. Join a relative path to an absolute base, then normalise it. An absolute path replaces the base. A relative base throws `path_not_absolute`. |
| `ravel.path_parent(path)` | Return the parent of an absolute string path. Remove final slashes and the last segment. The parent of `/` is `/`. A relative path throws `path_not_absolute`. |
| `ravel.env(name)` | Read a string name from the caller's permitted environment. Return its string value or `nil` when unset. Throw `env_not_granted` or `env_not_utf8` on failure. |
| `ravel.harnesses()` | Return the settings entries in name order, with the discovery fields below. Resolve programs without execution or network access. |
| `ravel.remaining()` | Return the milliseconds left, run budget and source count in the fields below. |
| `ravel.run_harness(request)` | Run the named settings entry with the request below. Return the run result after cleanup. A budget breach or cleanup failure ends evaluation. |

Lua also supplies [prompt markers and refusals](#lua-routes),
[decisions](#model-decisions), [JSON markers](#json-values-and-schema-checks)
and [`ravel.headless_args`](#harness-run-request).

The read functions raise catchable errors for absent, non-regular, unreadable,
non-UTF-8 or invalid-JSON sources. The [data-error table](#host-data-errors)
gives each code. A map has `code`, `message` and a `name` when applicable.
A wrong argument type or malformed host request ends evaluation as `host_request_invalid`.
Rhai resolves function arity before the host function runs. A wrong argument count
therefore raises an ordinary function-call error instead.

A source consumes one count when its bytes arrive, even if UTF-8 or JSON conversion fails.
A read with no file consumes none. Repeated reads each consume one.
Only successful reads enter the measurement records.
Entry and module loads have their own module bound and do not consume this source count.

A read above its byte bound gives `source_too_large`.
A read after the source count reaches 256 gives `too_many_sources`.
Neither failure is catchable. A requested `max_bytes` above `contextBytes` also ends evaluation.
The source-count check occurs before the read, also a request for an absent file.

The path helpers read no file and resolve no symlink.
`path_resolve` removes empty and `.` segments and applies `..` without a step above `/`.
`path_parent` keeps the spelling that remains: `/a//b` gives `/a/`, and `/a/./b` gives `/a/.`.
See [data helpers](04-write-a-configuration-script.md#check-json-with-the-data-helpers) for their use.

### JSON values and schema checks

A configuration script often handles JSON: a selection-context document, a
file that it reads or the answer of a model. You may want to check that an
answer has the right shape. Lua uses `ravel.json_check` and Rhai
uses `ravel::json_check`. Both limit conversion depth to 100.

| Lua value | JSON rule |
|---|---|
| `ravel.null` | JSON `null`. It tests true in Lua. An absent optional field gives `nil`, which cannot encode a JSON value. |
| Boolean or UTF-8 string | Same type |
| Integer or finite float | Number. On input a fraction, exponent or integer outside signed 64-bit range gives a float. An integral float stays a float. |
| Keys 1 through n with no holes | Array |
| String keys only | Object in code point order of keys |
| Empty table | Use `ravel.array()` or `ravel.object()`. Either accepts a table to mark. A route field such as `directories` supplies its own type. Data from JSON keeps its type. |

A mark must agree with the keys. Mixed, sparse or invalid keys,
cycles, untyped empty tables, functions, threads and other userdata
fail conversion. For example, a list with `ravel.null` at index 2
keeps that element. A `nil` there before index 3 leaves a hole.

The next table gives the Rhai rules.
A conversion failure identifies the value's location, such as `result.args[2]`.
See [data conversion](04-write-a-configuration-script.md#check-json-with-the-data-helpers).

| Rhai value | JSON value or outcome |
|---|---|
| `()` | `null`. |
| Boolean | Boolean. |
| Signed 64-bit integer | Integer. A JSON integer outside this range becomes a float on input. |
| Finite float | Number. Ravel refuses NaN and infinities. |
| String | String. |
| Array | Array of converted values. |
| Map | Object of converted values. |
| Character, BLOB, function pointer, timestamp, range or custom type | Refused. These values have no JSON form at this boundary. |

`json_parse` rejects comments, final commas, single-quoted strings, NaN and text after the value.
`json_encode` sorts object keys by code point and writes no whitespace.
It escapes quotes, backslashes and control characters with JSON escapes.
Other characters remain UTF-8.
Finite floats use the shortest form that reads back exactly and retains their float type.
These helpers have different rules from Rhai's built-in `parse_json` and `to_json`.

`json_check` accepts only the keywords below. The root schema has level 1.
Each nested property schema or `items` schema adds one level, up to 32.
An unknown keyword or unsupported schema shape throws `schema_invalid`.
A mismatch throws `json_mismatch`. Its location can contain property names,
but its message omits property values.

| Keyword | Accepted value and effect |
|---|---|
| `type` | One of `object`, `array`, `string`, `number`, `integer`, `boolean`, `null`, or an array of those names. An integral float such as `3.0` matches `integer`. |
| `properties` | Object from property names to schemas. Applies to objects. |
| `required` | Array of property names that an object must contain. |
| `additionalProperties` | Boolean that permits or refuses object properties outside `properties`. |
| `items` | Schema for each array item. |
| `enum` | Array of scalar JSON values: strings, numbers, booleans or nulls. |
| `title`, `description` | Strings that the check ignores. |

Object keywords impose no requirement on an array, and `items` imposes none on an object.
Use `type` when the value must have a particular type.
A schema checks data shape and permitted values. The configuration script still decides their meaning.

### Discovery and available budgets

You may want the configuration script to choose only a harness that is
installed on this computer. Lua `ravel.harnesses()` and Rhai
`ravel::harnesses()` report the entries without execution.
The Ravel CLI finds each program as it finds a
selected program, and it tells the script whether it found an executable file.
It reports availability, not a recommendation or live model list.

> **Fragment.** The value that `ravel::harnesses()` returned with the settings of
> the [settings entry](#settingsjson), from the checkout build on 2026-10-29.
> The configuration script printed it with `ravel::json_encode`. This block omits the command
> and the other lines.

```text
config stdout: [{"available":true,"capabilities":["classify"],"name":"classifier","program":"fake-classifier","reason":null,"resolved":"/tmp/ch6/bin/fake-classifier"}]
```

Each map contains these fields.
See [discover harnesses](04-write-a-configuration-script.md#run-a-harness-during-evaluation).

| Field | Value |
|---|---|
| `name` | Settings entry name. Entries appear in name order. |
| `program` | The owner's program string. |
| `available` | Boolean: whether program resolution found an executable regular file. |
| `adapter` | Lua only. Adapter name or `nil`. |
| `resolved` | Resolved path when available, otherwise `nil` in Lua or `()` in Rhai. |
| `reason` | `not_found` or `not_executable`. With an available program, `nil` in Lua or `()` in Rhai. |
| `capabilities` | The owner's string labels, unchanged. An omitted setting gives an empty array. |

You may want the configuration script to decide whether it has time and budget for one more
harness run. Lua `ravel.remaining()` and Rhai `ravel::remaining()` give these fields.
The call changes no budget. Each nested session in the final managed process has its own budgets.
See [evaluation bounds](04-write-a-configuration-script.md#set-bounds-and-environment-grants-in-the-settings).

| Field | Value |
|---|---|
| `ms` | Milliseconds before the whole evaluation deadline. |
| `harnessRuns` | The run budget of the settings minus the runs that started. |
| `sources` | 256 minus the caller's context document and host reads whose bytes arrived. Failed UTF-8 or JSON conversion still consumes a source. |

### Harness-run request

You may want an LLM to choose the best harness, model, effort and prompt
additions for a kind and a prompt. You can do this with a harness run in your
configuration script. A **harness run** is one run of a program from your `harnesses`
settings, during evaluation. Its answer goes back to the script, not to the
caller. The script then makes its own choice.

How does the answer get back to the script? Follow one harness run:

| Order | Who acts | What happens |
|---|---|---|
| 1 | The configuration script | Calls Lua `ravel.run_harness` or Rhai `ravel::run_harness` with the name of a settings entry, the arguments and the text for standard input |
| 2 | The configuration worker | Sends the request to the Ravel CLI over its private socket and waits |
| 3 | The Ravel CLI | Finds the entry's program, checks the run budget and runs the program in a new POSIX session with its own result channel |
| 4 | The harness run | Reads its standard input, writes its answer on standard output and exits |
| 5 | The Ravel CLI | Stops the processes that remain in the group of the run, completes cleanup and sends a map back to the worker |
| 6 | The configuration script | Reads `status`, `exitCode` and `stdout` from the map, then continues |

The harness run returns its answer to the configuration script before Ravel launches the final managed process.

![The configuration worker requests a harness run from the Ravel CLI and waits. The Ravel CLI checks the budget and starts the run with its own result channel. The run reads standard input, writes its answer and exits. After cleanup the Ravel CLI returns a map to the worker. After the script selects, the Ravel CLI reaps the worker and launches the managed process. The labels follow the menu example of chapter 4.](figures/evaluation-harness.svg)

*Figure: The evaluation harness run and the managed process are separate programs. Only the managed process sends the session result.*

[Open the evaluation harness sequence at full size](figures/evaluation-harness.svg).

A harness run differs from the managed process. The managed process is the
final program, which Ravel launches after evaluation. Its result goes to the
caller. A harness run happens during evaluation, and its output goes only to
the configuration script.

Lua `ravel.run_harness(request)` and Rhai `ravel::run_harness(request)`
run a program from `harnesses`. The request has only these fields.
See [run a harness](04-write-a-configuration-script.md#run-a-harness-during-evaluation).

| Field | Contract |
|---|---|
| `harness` | Required string name of a settings entry. An unknown name returns `unavailable`. |
| `args` | Required array of strings after the entry's program. Empty arrays and strings are valid. NUL is not. Each string is one argument. |
| `stdin` | Optional string for standard input. Without it, input is at end of file. |
| `timeoutMs` | Optional positive integer in milliseconds. Ravel lowers it to the time left for evaluation. Without it, all the time left applies. |

For no arguments in a Lua host request, use `args = ravel.array()`.
Ravel converts the whole request before it checks
each field. At that point, a plain `{}` in `args` has no keys to show
whether it holds an array or an object. Ravel reports
`host_request_invalid`. A [command route](#lua-routes) gives
its own `args` field the array type, so it accepts `{}`.

The explicit call passes the arguments
unchanged and returns the output to the script.

Lua `ravel.headless_args(route)` gives the arguments for a harness
route without the question. With OpenCode the script gets the raw
event stream. Extra OpenCode directories need permission settings.
For a route with such directories, the helper gives `host_request_invalid`. Use a
[model decision](#model-decisions) to request permissions and
extract the answer.

The harness uses its own sign-in. Ravel holds no model credential or token budget.

Each run uses the caller's working directory, with a new POSIX session and no terminal.
It uses the managed-process environment rules. Ravel does not restrict its filesystem access.
It receives `RAVEL_CONFIG_RUN` and a fresh `RAVEL_EXIT_FILE` for its own result channel.
A result sent there reaches only the configuration script, not the outer session's caller.

Each launched run consumes one from `budgets.harnessRuns`.
An unavailable call consumes none, even with no budget left.
After successful program resolution, a call with no budget left ends evaluation before launch.
A malformed request also ends evaluation, as `host_request_invalid`.
The script cannot catch these evaluation failures.

### Harness-run result

The call returns after the run's required cleanup.
A natural exit does not need an `end-session` value.
The configuration script interprets the status, output and optional result.

> **Fragment.** The map that `ravel::run_harness` returned for a fake classifier,
> from the checkout build on 2026-10-29. The classifier wrote `review` and
> exited. The configuration script printed the map with `ravel::json_encode`. This block omits
> the command and the other lines.

```text
config stdout: {"elapsedMs":389,"error":null,"exitCode":0,"result":null,"signal":null,"status":"exited","stderr":"","stdout":"review\n"}
```

The run exited with status 0 after 389 milliseconds. It did not use
`end-session`, so `result` was `()`, which JSON shows as `null`. Its answer
was on standard output. The value of `elapsedMs` changes in each run.

The table uses `()` for an absent value in Rhai. In a Lua result
record the same absence gives `nil`.
See [interpret harness results](04-write-a-configuration-script.md#run-a-harness-during-evaluation).

| Field | Value and meaning |
|---|---|
| `status` | One of the five statuses in the next table. |
| `exitCode` | Integer process exit code when available, otherwise `()`. A nonzero code is data for the script. |
| `signal` | Signal name such as `SIGTERM`, or `()`. |
| `stdout` | Captured text, at most 1 MiB of source bytes. Invalid UTF-8 becomes U+FFFD. |
| `stderr` | Captured text, with the same independent 1 MiB bound and UTF-8 replacement rule. |
| `result` | Text sent with `end-session`, or `()` when no result exists. An empty string is a sent result. |
| `elapsedMs` | Integer elapsed milliseconds. An unavailable call reports zero. |
| `error` | `()` except for `unavailable`, which supplies `#{ code, message }`. The codes appear below. |

| Status | Meaning |
|---|---|
| `exited` | The program exited. Inspect `exitCode`, output and any result. |
| `signalled` | A signal ended the program. Inspect `signal`. |
| `timed_out` | This run's deadline expired. Ravel stopped the run and completed cleanup. Evaluation can continue if its whole deadline remains. |
| `output_limit` | One output stream exceeded 1 MiB. Ravel stopped the run and kept the bounded output. Evaluation can continue. |
| `unavailable` | No program started. Output strings are empty, result and termination fields are `()`, and `error` explains why. |

A result sent with `end-session` starts the same 2-second grace and 5-second TERM grace as a final managed process.
A per-run timeout requests TERM immediately, with KILL after the kill grace if necessary.
Cleanup covers descendants that stay in the run's process group.
A group that survives, a failed reap or failed required temporary-directory cleanup ends evaluation as `harness_cleanup_failed`, status 5.
The script cannot catch that failure.

### Host data errors

Your configuration script can handle some failures of a host call itself. For example, a
missing file can mean “use the default route”.

These codes reach the script as data. They have no exit status of their own.
Lua `pcall` can catch a table with `code`, `message` and sometimes
`name`. Rhai uses `catch`. An uncaught error at load can give
`config_load_failed` or `config_import_failed`. Later it can give
`context_loader_failed` or `selection_threw`.

Unavailable-run errors instead appear in `run.error`.
See [catchable errors](04-write-a-configuration-script.md#let-a-repository-choose-an-arrangement) and [harness outcomes](04-write-a-configuration-script.md#run-a-harness-during-evaluation).

| Code | Origin and remedy |
|---|---|
| `source_missing` | A measured read found no file. Supply the file or handle its absence. |
| `source_not_regular` | The source is not a regular file. Supply a regular file, not a directory or FIFO. |
| `source_unreadable` | The read, canonical path or encoded reply is unusable. Check permissions, path encoding and source content. |
| `source_not_utf8` | Source bytes do not decode as UTF-8. Correct the file encoding. The read still consumes one source. |
| `source_invalid_json` | `read_json` found invalid JSON or depth beyond 100 levels. Correct the data. The read still consumes one source. |
| `json_invalid` | `json_parse` found invalid strict JSON or excessive depth. Correct the text. |
| `json_unencodable` | A value given to `json_encode` or `json_check` cannot cross the JSON boundary. Correct the named value or its depth. |
| `schema_invalid` | `json_check` received an unsupported schema. Use the listed keywords and depth bound. |
| `json_mismatch` | A value fails `json_check`. Inspect its named location and handle the unusable value. |
| `path_not_absolute` | A path helper needs an absolute base or argument. Supply the caller's absolute directory or another absolute path. |
| `env_not_granted` | `ravel.env` or `ravel::env` cannot read that name. Grant it explicitly if permitted, or remove the read. |
| `env_not_utf8` | The permitted caller variable contains non-UTF-8 bytes. Correct the caller value. |
| `random_unavailable` | `uuid_v4` received no random bytes from the operating system. Handle the failure or correct the OS resource problem. |
| `unknown_harness` | `run_harness` names no settings entry. Correct the entry name or add the intended entry. |
| `harness_not_found` | The configured program does not resolve. Correct its path or the caller's `PATH`. |
| `harness_not_executable` | The configured program is not executable. Correct its file type or execute permissions. |
| `harness_launch_failed` | The runner could not start the configured program. Inspect the message, interpreter and execution environment. |

## Module resolution

### Import resolution

#### Lua modules

Use `require "lib.routes"` to load `lib/routes.lua` from the real
entry's directory, even inside another module. Dots separate
segments of 1–64 ASCII letters, digits, underscores or hyphens.
The first segment cannot be `ravel`. A symlink can point outside
the directory. The [entry file checks](#configlua) apply.

Lua loads each canonical file once in the same globals, even
through different names. `require` gives the first return value.
With `nil` or no return value it gives `true`.
A bad name, failed read, cycle, uncaught module error or 65th
distinct module gives `config_import_failed`. The entry does
not count. See [share routes](04-write-a-configuration-script.md#share-routes-with-lua-modules).

#### Rhai imports

`import "PATH" as NAME;` loads a file module.
A relative import resolves from the directory of the file that imports it.
An absolute import uses its own path.
An entry that is a symlink uses the directory of its real file.
See [import other Rhai files](04-write-a-configuration-script.md#import-other-rhai-files).

| Import property | Rule |
|---|---|
| Extension | Ravel appends `.rhai` when the path has no extension. |
| File | Readable regular UTF-8 file, at most 1 MiB, with a canonical UTF-8 name. |
| Repeated import | Each distinct canonical file loads once per evaluation. Repetition does not consume another module. |
| Count | At most 64 distinct imported modules, besides the entry. |
| Cycle | Ravel refuses an import cycle as `config_import_failed`. |
| Measurement | The notice lists the entry first, then modules in first-import order, with canonical name, bytes and SHA-256. |
| Embedded modules | None. Every import names a file. The `ravel` host namespace needs no import. |

A missing, unreadable, oversized or cyclic module gives `config_import_failed`.
A syntax error gives `config_parse_failed` with its source location.
The importer cannot catch a failed host import and continue selection.

### Engine and conversion bounds

#### Lua bounds

Lua loads text only. A binary chunk or syntax error gives
`config_parse_failed`. A read of an undefined global raises an
error. A global assignment is valid. Use `local` or an explicit
Lua 5.5 `global` declaration to help detect mistakes.

See [how to set bounds](04-write-a-configuration-script.md#set-bounds-and-environment-grants-in-the-settings)
and the [message size for both engines](#bounds).

| Lua feature | Limit or effect |
|---|---|
| Code | 1 MiB per entry or module. Up to 64 modules beyond the entry. |
| Worker | One thread, 64 MiB stack and 1 GiB heap. Excess heap use gives `memory_limit`. |
| Instructions | 100,000,000 across the evaluation. A check every 1,000 instructions includes coroutines. Excess gives `script_limit`. |
| Depth | Eight base levels, 16 route functions and 100 levels for conversion. See [Lua routes](#lua-routes). |
| Base | `assert`, `error`, `getmetatable`, `ipairs`, `next`, `pairs`, `pcall`, `rawequal`, `rawget`, `rawlen`, `rawset`, `select`, `setmetatable` without `__gc`, `tonumber`, `tostring`, `type`, `xpcall`, `_G`, `_VERSION` |
| Libraries | `table`, `math`, `utf8`, `coroutine` and `string` without `dump` |
| Ravel | `print` for captured output, `require` and the [`ravel` table](#host-capabilities) |
| Absent | `io`, `os`, `package`, `debug`, `load`, `loadfile`, `dofile`, `collectgarbage` and `warn` |

#### Rhai bounds

The Rhai
engine counts the operations, the call depth and the size of the data of a
script. Ravel sets a limit for each of these counts. When the script reaches a
limit, evaluation ends and Ravel launches no final managed process.

Ravel uses the same bounds in both development and release builds.
An engine limit ends evaluation as `script_limit`, status 3.
The worker heap bound gives `memory_limit`, status 3.
A `try` block cannot catch either, also inside an array or map callback.
See [evaluation bounds](04-write-a-configuration-script.md#set-bounds-and-environment-grants-in-the-settings).

| Bound | Fixed value and consequence |
|---|---|
| Operations | 100,000,000 across evaluation. |
| Function call depth | 64 levels. |
| Expression depth | 64 at top level, 32 inside a function. |
| String size | 16,777,216 bytes (16 MiB). |
| Array size | 1,048,576 elements, with nested elements. |
| Map size | 1,048,576 properties, with nested properties. |
| Variables | 16,384 at one time. |
| Script functions | 4,096. |
| Worker heap | 1,073,741,824 live allocated bytes (1 GiB). |
| Worker evaluation stack | 64 MiB. A worker abort is an operational failure, not a successful selection. |
| Imported modules | 64 files besides the entry. A 65th distinct module gives `config_import_failed`. |
| Entry or module source | 1,048,576 bytes per file. Entry failure gives `config_unreadable`, and module failure gives `config_import_failed`. |
| Encoded host-read reply | [38,541,312 bytes](#bounds), with JSON escapes and record fields. Excess throws catchable `source_unreadable` and consumes one source. |
| JSON conversion depth | 100 levels of arrays and maps. The boundary reports a data-conversion error at the value's location. |
| JSON Schema depth | 32 levels, with the root at level 1. Excess gives catchable `schema_invalid`. |
| Host calls at one time | One, because each host call is synchronous. |
| Harness output | 1,048,576 bytes per stream. Excess returns run status `output_limit` after cleanup. |
| One harness deadline | The smaller of its positive `timeoutMs` and the whole time left. Expiry can return `timed_out`. |

Rhai checks container size when a call returns a value.
An in-place change can exceed that container limit before such a check.
The worker heap bound still applies.
At the whole evaluation deadline, Ravel ends evaluation and stops the worker, even if a native call does not yield.

At cancellation or the whole deadline, Ravel abandons a read and does not wait for its reply.
It stops an active harness run before it stops and reaps the worker.
After it requests a stop, Ravel waits up to 8 seconds for the
reader thread to report the outcome of the harness run.
This limit allows 5 seconds for the kill grace, 2 for reap retries
and 1 to confirm that the group is gone.
If the wait expires, Ravel reports `harness_cleanup_failed`.
Worker teardown follows and has its own 1-second grace before KILL.

Kernel stalls can still delay process exit. These bounds are not a real-time guarantee.

## Example configuration scripts

Look in `share/ravel/examples/` for editable Lua and Rhai scripts.
Their checkout source is `launcher/crates/ravel/examples/`.
Copy the files that your chosen example imports, then replace the placeholder commands and labels.
Ravel installs no personal configuration script and has no `init` command.
See [copy a configuration script and its files](04-write-a-configuration-script.md#copy-a-configuration-script-and-its-files).

| File | Behaviour and dependencies |
|---|---|
| `static.lua` | Version `ravel/examples/static 1`. Uses the wrapper, labels and effort table below with `ravel.prompt`. A missing kind gives `kind_not_routed`. |
| `sample.lua` | Version `owner-choice-1`. Requires adjacent `static.lua`. For each known kind it checks `.ravel-choice` as below. |
| `llm.lua` | Version `llm-triage-1`. Requires adjacent `static.lua`. Keeps known routes. For another kind it asks `claude` with Haiku at low effort and a 20,000 ms limit. It sends the kind and task. The fallback is `feature`. |
| `static.rhai` | Exports `SCHEMA_VERSION` 4, `VERSION` `ravel/examples/static 3` and `ROUTES`. `agent(effort)` constructs a route, and `select_route(routes, request)` applies it. `select` uses the exported table. |
| `sample.rhai` | Imports adjacent `static.rhai`. Version `owner-choice-1`. Reads `.ravel-choice` in `request.cwd` and applies the choices below. |
| `llm.rhai` | Imports adjacent `static.rhai`. Version `llm-triage-1`. Calls the `claude` harness entry with a 20,000 ms timeout and a schema restricted to table keys. |

Both static examples select `my-agent-wrapper`, provider `your-provider` and model `your-model`.
Its arguments are `--model`, the model, `--effort`, the effort, and the prepared prompt.
The effort table maps `question` to `low`, `bugfix` to `medium`, and `feature` to `high`.
It maps `migration` and `architecture` to `xhigh`.
In Rhai a missing kind returns the owner refusal `incomplete_mapping`.
These names belong to the sample, not to Ravel's vocabulary.

Each choice sample reads at most 4,096 bytes and splits names at whitespace.
It preserves their order and duplicates, and searches no parent directory.
Successful reads appear in the notice.
See [let a repository choose an arrangement](04-write-a-configuration-script.md#let-a-repository-choose-an-arrangement).

| Choice input | Outcome |
|---|---|
| Missing file, also a dangling symlink | Use `default`. |
| Exactly `default` | Keep the Lua route or Rhai selection of the static example unchanged. |
| Exactly `careful` | Preserve program, model and provider. Set effort to `high`, rebuild the arguments, and use reason `careful choice`. A refusal of the static example stays a refusal. |
| Empty file or multiple offered names | Return owner code `one_choice`. |
| An unoffered name | Return owner code `choice_unoffered`. |
| Unreadable, non-regular or invalid-UTF-8 file | Return owner code `choice_unreadable`. |
| More than 4,096 bytes, or a read limit above `contextBytes` | End evaluation as `source_too_large`. The sample cannot catch a bound breach. |

For `llm.lua` to ask the model, give `claude` the `claude-code`
adapter and set `budgets.harnessRuns` to at least 1. With the
default budget of zero the decision takes the `feature` fallback.

`llm.rhai` needs a `claude` settings entry and at least one harness run in the budget.
It accepts only an allowed table key from a successful structured answer.
After an unavailable, unsuccessful or invalid answer, it uses the caller's kind instead.
An exhausted budget or whole deadline still ends evaluation.
The [Claude Code recipe](04-write-a-configuration-script.md#ask-a-model-through-claude-code)
teaches that call, and the [Codex recipe](04-write-a-configuration-script.md#ask-a-model-through-codex)
teaches its file-based schema alternative.

## Installed layout

Where are the files of an installed Ravel? You may want the executable for a
caller's configuration, or the example configuration scripts to copy.

`PREFIX` is the installation root, independent of the owner's `HOME`.
For the Homebrew formula `ravel`, `brew --prefix ravel` gives this path.
[Chapter 3](03-a-complete-session.md#install-ravel-and-check-its-version)
shows the combined installation. Ravel includes both language engines
and needs no separate runtime for them.
The seven skill source IDs of the installation are `communication`, `design`, `engineering`,
`looper`, `process`, `requirements` and `research`.

| Path below `PREFIX` | Purpose |
|---|---|
| `bin/ravel` | The Ravel CLI with both engines and the linked runner. It starts another copy of itself as the worker. |
| `bin/grove` and `bin/grove-llm` | [Grove](https://github.com/Linkuistics/grove) drives a tree of tasks and calls Ravel for each session. Use `grove-llm` to find a task file by its handle or mark a task as complete. Keep the checkout's `.grove/` when you upgrade. |
| `libexec/ravel-policy/` | Examples that a Rhai configuration script can import to choose a command for a Grove task. See [how to move imports](03-a-complete-session.md#move-your-configuration). |
| `libexec/skill-sources/ID/` | The source behind `share/ravel/skills/ID` in the keg |
| `share/ravel/examples/` | The [Lua and Rhai scripts](#example-configuration-scripts) |
| `share/ravel/notices/` | `REVISION`, `THIRD-PARTY-NOTICES.md`, `grove.md`, `grove-llm.md` and the licences `launcher-LICENSE`, `looper-LICENSE` and `skills-ID-LICENSE` for each source |
| `share/ravel/installation.json` | Only in a Homebrew installation. The installation record, which names the [default skill directory](#default-skill-directory). |

Compare `REVISION` with the revision of the package you intended to install.
The archive carries the project `README.md` and `LICENSE` at its root.
The [delivery chapter](11-deliver-ravel.md) gives release archive details.

The following figures show source responsibilities and installed files.
Ravel's runner is library code in the Ravel CLI, not a service or another executable.
The configuration worker is a separate process of the same binary.
Ravel completes host calls, reaps the worker and removes its directory before the final managed launch.

The C4 view groups internal code by process responsibility.
It does not define a sandbox or a supported library interface.

![Source responsibilities: crates/ravel checks the request, serves host calls through its reader thread and runtime, captures skills and decides the final outcome. The runner from crates/keyed-launch runs inside the process of the Ravel CLI and supervises each evaluation harness run. A separate Lua worker of the same binary evaluates the configuration script and requests host capabilities, and Ravel captures skills after its cleanup. A Rhai entry uses a Rhai worker instead, and Ravel captures skills before that worker starts. Harness-run data returns to the configuration script. Every host call and worker cleanup ends before the runner launches the final managed process.](figures/source-components.svg)

*Figure: The same linked runner supervises evaluation harness runs and the final managed process at different times.*

[Open the source-responsibility view at full size](figures/source-components.svg).

The deployment view groups installed files by directory.
Directory outlines do not show concurrent process lifetimes.

![Installed files. The Ravel CLI and its Lua or Rhai worker use bin/ravel. The Grove commands are in the same directory. The Grove policy modules and the skill sources are under libexec. The examples, skill links and notices are under share/ravel. Homebrew adds installation.json and links the commands and skill links into the shared prefix.](figures/installed-files.svg)

*Figure: One Ravel executable supplies the Ravel CLI and its worker. The Lua and Rhai examples stay editable.*

[Open the installed-file view at full size](figures/installed-files.svg).

> **Note:** Ravel supports no use of its runner outside the Ravel CLI. Another program invokes the Ravel CLI as a child process.
> The private runner can change process-wide signal state and does not restore that state on return.
> [Chapter 1](01-what-ravel-is-for.md#choose-a-route-through-the-book) explains the supported integration route.

> **Note:** Native x86-64 Linux qualification remains open.
> The row for a different host in
> [Know when Ravel cannot guarantee cleanup](05-running-sessions.md#know-when-ravel-cannot-guarantee-cleanup)
> distinguishes native measurements from emulation.
