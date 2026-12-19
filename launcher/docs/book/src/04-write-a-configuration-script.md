# Write a configuration script

Suppose that your tool asks for a review. You want one program to
review the change and a different program to fix it. How can you
test that choice without a model account?

Start with the [first session](03-a-complete-session.md#run-the-first-session).
For the kind `demo`, a fake agent printed your prompt and sent
`finished`. This time, ask the fake to send its first argument back
as the result. The result is the one value that Ravel returns
unchanged to the caller after cleanup. You can then see whether your
script put the right instructions in the right place.

Ask for a fix too. Until you give it a rule for fixes, the script
refuses.

As the [owner](02-actors-and-words.md#caller-and-owner), you control
two files. Your **configuration script** gives each kind a route. A
kind is the caller's name for a sort of work, such as `review`. A
route is the choice of program and how to run it. Your **settings**
set limits and name the harnesses that the script can use. A harness
is an agent program such as Claude Code.

The [caller](02-actors-and-words.md#caller-and-owner) is the person or
program that invokes Ravel and interprets the result. You act as the
caller when you test the script with `ravel start-session`.

| Your task | Where to start |
|---|---|
| Try a command and a refusal | [Run the examples](#run-the-examples-of-this-chapter) |
| Find the script that a project uses | [Find the entry and read the request](#define-a-configuration-script-and-read-the-request) |
| Share routes across kinds and files | [Put the routes in a table](#put-each-kind-and-its-route-in-one-table) |
| Choose from project data | [Read a choice file](#let-a-repository-choose-an-arrangement) or [use selection context](#supply-selection-context) |
| Let the script read an environment variable | [Set bounds and grants](#set-bounds-and-environment-grants-in-the-settings) |
| Ask a model for help | [Run a harness during evaluation](#run-a-harness-during-evaluation) |
| Adapt a script from Ravel 2.0 | [Move from Rhai to Lua](#move-from-rhai-to-lua) |
| Apply a rule and offer a guide | [Choose skills for a review](#choose-skills-for-a-review) |
| Move from Gemini CLI | [Test OpenCode](#replace-a-gemini-cli-entry-with-opencode) and [check the account](#choose-a-connection-and-check-the-account) |
| Check hooks and delegates | [Compare harnesses](#check-what-each-harness-can-do) |

## Run the examples of this chapter

Use a new directory for each complete example. The examples reuse file
names. Some commands change the files for the next test. Use a location
without a `.ravel` directory in it or in any parent up to the filesystem
root. A private home isolates your settings. It does not change where
Ravel looks for project files.

The first example is `fixed-route`. Here are its paths.

```text
~/ravel-chapter-4/fixed-route/
├── config.lua
├── bin/
│   └── fake-agent
├── home/
│   └── .config/ravel/settings.json
└── tmp/
```

| Path | Purpose |
|---|---|
| `config.lua` | A Lua script that directs only reviews to the fake |
| `bin/fake-agent` | A shell script that returns the first argument |
| `home/.config/ravel/settings.json` | Private settings that exclude installed skill sources. The script selects no skills. |
| `tmp/` | The command creates this directory for the temporary files of the session |

1. Use the shell where `ravel --version` succeeded in chapter 3.
2. Make the directories with the first setup command below.
3. Use the second setup command to `cd` into `fixed-route`.
4. Save each file at the path above its block.
5. Run the first command block without the shell prompts `$ `.
6. Immediately after the block, check the status with `echo "$?"`.
7. Compare both streams and the status with the example.
8. For each later command block, repeat steps 5 to 7 with that block.

Some lines in the command blocks end in `|| exit "$?"`. The example check
runs each block as one script, and this part stops the script at a failed
line. When you type such a line in an interactive shell, omit this part.
Otherwise a failed line closes your shell before `echo "$?"` can run.

Fragment for setup. It omits the three files and the tests.
For each later example, replace `fixed-route` in both commands with
the example name. Make any extra directories that the example names.

```sh
mkdir -p ~/ravel-chapter-4/fixed-route/bin ~/ravel-chapter-4/fixed-route/home/.config/ravel
cd ~/ravel-chapter-4/fixed-route
```

Complete example. Check the review instruction and the refusal of a fix.

**`home/.config/ravel/settings.json`**

```json
{"skills":{"schemaVersion":2,"defaults":false}}
```

**`config.lua`**

```lua
return {
    contract = 1,
    version = "fixed-route",
    kinds = {
        review = {
            program = "fake-agent",
            args = { "You are a careful code reviewer. " .. ravel.prompt },
            provider = "local",
            model = "fake",
            effort = "low",
            reason = "Reviews go to the fake agent.",
        },
    },
    otherwise = ravel.refuse {
        code = "unknown_kind",
        message = "This script only handles reviews.",
        remedy = "Use the kind review.",
    },
}
```

**`bin/fake-agent`**

```sh
#!/bin/sh
set -eu
ravel end-session -- "$1"
```

**Command**

```console
$ mkdir -p tmp && chmod +x bin/fake-agent || exit "$?"
$ env -i HOME="$PWD/home" TMPDIR="$PWD/tmp" PATH="$PWD/bin:$PATH" ravel start-session --config config.lua --kind review --prompt "Check the parser."
```

**Standard output, without a final newline**

```text
You are a careful code reviewer. Check the parser.
```

**Standard error includes**

```text
ravel: starting provider local, model fake, effort low for kind "review"
```

**Exit status**

```text
0
```

**Command**

```console
$ env -i HOME="$PWD/home" TMPDIR="$PWD/tmp" PATH="$PWD/bin:$PATH" ravel start-session --config config.lua --kind fix --prompt "Fix the parser."
```

**Standard output**

```text
```

**Standard error includes**

```text
  config code: unknown_kind
  remedy: Use the kind review.
```

**Exit status**

```text
3
```

In the first test, the text after `reviewer.` came from the caller.
The script supplied the first sentence and the space. The fake received
both sentences in one argument. It sent them back with `end-session`.
Ravel wrote the result unchanged after cleanup. In a terminal, the next
shell prompt can appear on that same line.

In the second test, the caller asked for `fix`. The script chose
`otherwise`. You get a remedy on standard error and status 3.
No program ran to fix the parser.

| Part of the first test | Effect |
|---|---|
| `chmod +x bin/fake-agent` | Lets Ravel execute the file |
| `env -i`, `HOME` and `TMPDIR` | Starts with an empty environment and gives this example its own home and temporary directory |
| `PATH="$PWD/bin:$PATH"` | Puts the fake first. Keep the installed `ravel` on the rest of the path. |
| `--config config.lua` | Chooses this script, with settings still in the private home |
| `--kind review` | Asks for the route at `kinds.review` |
| `--prompt "Check the parser."` | Supplies the caller's text. The fake runs `ravel end-session` without instructions in the prompt. |

A real prompt also tells the agent what result to send and when to run
`ravel end-session`. The [review prompt](01-what-ravel-is-for.md#follow-one-code-review-from-request-to-result)
gives both outcomes. Ravel adds no such instruction.

## Follow the evaluation of a configuration script

How does a file become a command? Ravel includes
[Lua 5.5](https://www.lua.org/manual/5.5/manual.html), a language
for scripts. A Lua **table** associates keys with values. In
`fixed-route`, `return` gives Ravel a table.

The field `contract`
has the integer value `1`. It identifies the Lua interface. Give
`version` a nonblank string so that you can recognise your revision
in a JSON notice. The third required field, `kinds`, holds another
table. Each key in it is a nonempty kind.

| Step | What happens for `review` |
|---|---|
| Load | The Ravel CLI starts a second copy of itself, the [configuration worker](02-actors-and-words.md#evaluation-and-supervision). It runs the file once and checks the table. |
| Collect facts | An optional function, `load_context`, can read data for this choice. The first example needs none. |
| Choose | The worker finds `review` in `kinds`. The entry gives the route directly. A function there could choose one for this request. |
| Prepare | The Ravel CLI checks the response and completes worker cleanup. It builds the prepared prompt for the chosen skills and puts it in place of the prompt marker. |
| Launch | The Ravel CLI reports the choice on standard error and launches `fake-agent`. The fake alone receives the new result path. <!-- tc: depart synonym-rotation because the step name Launch labels the managed launch, while start describes the process that begins --> |

The Ravel CLI is the parent process of the worker. The parent can
enforce a deadline and handle the worker's requests while the worker
runs. A failure in the worker leaves the parent able to report it.
The parent collects the worker's exit status before the final launch.
The worker has no `RAVEL_EXIT_FILE` with which to send the session result.

The worker accepts Lua source text. You can use `string`, `table`,
`math`, `utf8` and `coroutine`. Ravel omits direct file and process
access through `io` and `os`. It also omits `package`, `debug`,
`load`, `loadfile`, `dofile` and `string.dump`. A script can print
diagnostics with `print`. Keep private data out of those messages.

To read a file, the script asks the parent to do it. The book calls
such an operation a [host capability](02-actors-and-words.md#evaluation-and-supervision).
The parent can read files that your account can read. The script
can also select a program that runs with your permissions. Use only
code that you trust.

## Define a configuration script and read the request

Which file controls the review? The file where evaluation starts is
the **entry**. In `fixed-route`, `--config config.lua` selects the
file in the caller's working directory. Without that option, try the
personal path `$HOME/.config/ravel/config.lua` in a private home.

| Personal files without `--config` | What Ravel does |
|---|---|
| Only `config.lua` | Uses Lua and checks for a nearer project script |
| Only `config.rhai` | Uses the earlier language, Rhai, which Ravel 2.x keeps for the transition. Ravel does no project discovery for Rhai. |
| Both | Refuses with `config_conflict` before it opens either script |
| Neither | A trusted project can supply the Lua script. With no entry, `config_missing` names the file to create. A lone retired `policy.ts` gives `config_format_retired`. |

Use an absolute `HOME` for personal discovery. An explicit `--config`
accepts a `.lua` or `.rhai` file even when both personal files exist.
The entry resolves to a readable regular UTF-8 file of at most 1 MiB.
For a personal or explicit entry, a symbolic link selects the real file.
The script cannot supply replacement settings.

### Decide which projects you trust

Suppose you work in `/work/team/api/src`. The team supplies
`/work/team/.ravel/config.lua`. The API project supplies
`/work/team/api/.ravel/config.lua`. Do you trust everyone who can
change either tree to choose programs for your account?

Fragment of personal `settings.json`. It omits the scripts and
all other settings. This example assumes that `/work/team` is a
physical directory that you trust, with all its present and future
descendants.

```json
{"trustedProjectRoots":["/work/team"]}
```

Use absolute physical paths without `..`. The default list is empty.
Lua discovery starts at the physical working directory and checks
every ancestor across repository boundaries. Each `.ravel` needs a
parent at or below a trusted root.

| What Ravel finds | Consequence |
|---|---|
| Both project scripts, no other `.ravel` | The API script replaces the whole team or personal script. A missing kind has no rule from the parent. |
| Only the team script | That script supplies the routes to the API project too. |
| An empty `/work/.ravel` as well | `project_untrusted` names that path. Inspection, preview and launch stop before evaluation. |
| An explicit Lua file | Ravel evaluates that file. Trust checks still apply because the session inherits project skills. |

A project can supply skills individually through `.ravel/skills`.
For each [bare name](#write-the-two-skills), the name of a skill
without its namespace, Ravel uses the nearest definition. A project
`settings.json` has no authority.

Use real directories for `.ravel`
and `skills` and a regular file for the project script. A link in
place of one of these entries can cause `config_unreadable`.
If a path surprises you, inspect it or work outside that tree.
Do not widen trust just to run an example.

### Read the caller's data

The top level of the Lua file runs before the request is available.
If a rule needs the request, put a function in `kinds`. For example,
let the caller request a short review.

Fragment for `kinds.review`. It omits the outer configuration table
and the two routes `short` and `full`.

```lua
review = function(request, context)
    if request.params.scope == "short" then
        return short
    end
    return full
end
```

The function gets two arguments. The first holds the request.
The second holds optional [selection context](#supply-selection-context),
facts that can help the choice. This function uses only the first.

The test `==` compares values. When the test succeeds, `return`
ends the function with `short`. Otherwise the function returns `full`.

| Request field | What the caller supplies |
|---|---|
| `kind` | A nonempty token such as `review` |
| `originalPrompt` | The exact text from `--prompt` or `--prompt-file`, up to 1 MiB. The system can limit arguments further. |
| `params` | Strings from `--param scope=short` and other distinct names. The first `=` separates name and value. |
| `cwd` | The caller's working directory |
| `taskFile`, `taskId` | Optional `--task-file` and `--task-id`. Ravel makes the file path absolute without a read. |
| `context` | The caller's checked `--context` document, before the loader or Ravel's measurements |
| `limits` | The effective bounds, which the script cannot raise |

The request is a record with known fields. If the caller omits
`--task-id`, `request.taskId` is `nil`, Lua's absent value.
A spelling error such as `request.taskID` raises an error.

The keys in `params` are ordinary data. An absent `scope` there
gives `nil`, so the function chooses `full`. In Lua, only `nil`
and `false` fail a truth test. An empty string passes.

## Select a command or refuse

For `review`, the first script returns a **command route**.
Ravel looks for `fake-agent` on the caller's `PATH`. A program
name with a slash can instead give an absolute path or a path
relative to the caller's working directory.

Fragment from the review route. It omits the program and labels.

```lua
args = { "You are a careful code reviewer. " .. ravel.prompt },
```

Each item between these braces supplies one argument after the
program name. Lua numbers the items from 1. The operator `..` joins
text and a marker into one item. Separate two items with a comma.

Ravel performs no shell expansion or word splitting. An empty list
`{}` gives no arguments. An empty string gives one empty argument.
No argument can contain NUL.

| Marker in `args` | What the program receives |
|---|---|
| `ravel.prompt` | The prepared prompt, with the skill instructions and intact caller text. With no skills, just the original prompt. |
| `ravel.original_prompt` | The caller's text alone |
| `ravel.preamble` | The instructions before the caller's text, or an empty string with no skills |

Use markers only in the arguments of a command route. If you omit
all markers, Ravel inserts no prompt text. If you copy
`request.originalPrompt` directly into an argument, the JSON notice
can expose it. A marker leaves a placeholder in that notice.

For a command route, supply nonblank `provider`, `model` and `effort`
labels. They describe the choice in the [routing notice](01-what-ravel-is-for.md#the-selection-and-the-routing-notice).
The provider labels the model's origin. A label adds no option to a
command route. The optional `reason` explains the choice. If you
omit it, Ravel reports where it found the route.

A **harness route** uses `harness` in place of `program`. It names
an entry in the settings. The adapter for that harness builds the
arguments for the model, optional effort and prompt. The route can
add options in `args` and absolute paths in `directories`.
Give each route exactly one of `program` and `harness`.

What happens if you cannot serve a request? Compare these cases.

| Rule | What the caller sees |
|---|---|
| No rule for `fix` and no `otherwise` | `kind_not_routed`, with the kind and the file |
| `otherwise = ravel.refuse { ... }` as in `fixed-route` | `config_refused` with your own code, message and remedy |
| A route function returns `nil` | `selection_abstained` |
| A route function raises an error that it does not catch | `selection_threw` with the location |

All four cases return status 3 without a final launch. In
`ravel.refuse { ... }`, the braces make one table argument. Lua lets a
call omit the parentheses when its only argument is a table. For a deliberate
refusal, give `ravel.refuse` exactly three nonblank strings. Use
`code` for a stable name, `message` for the problem and `remedy` for
the action the caller can take.

<!-- tc: depart synonym-rotation because validate names the complete trial of a script with fake agents, which the contract names, while check names one inspection -->
## Validate a configuration script with fake agents

Can a mistake in the rule for fixes prevent a review? Ravel checks
every fixed route when it loads the file. A function can hide a
mistake until a request takes that path. Test both the file and
each choice.

In `fixed-route`, keep the three files. The second command below
creates `broken.lua`, a test copy with a misspelt field. The last
command evaluates the original file without a final launch.

Fragment for a manual check. It omits the files from `fixed-route`
and the reports. Use the same shell and directory as for the first test.

```sh
env -i HOME="$PWD/home" TMPDIR="$PWD/tmp" PATH="$PWD/bin:$PATH" ravel inspect-config --config config.lua --kind review
sed 's/effort =/efort =/' config.lua > broken.lua
env -i HOME="$PWD/home" TMPDIR="$PWD/tmp" PATH="$PWD/bin:$PATH" ravel inspect-config --config broken.lua
env -i HOME="$PWD/home" TMPDIR="$PWD/tmp" PATH="$PWD/bin:$PATH" ravel preview-session --config config.lua --kind review --prompt "Check the parser."
```

| Check | What to look for | Limit |
|---|---|---|
| `inspect-config` | Find `review` under `Kinds`. Check the program and the prompt marker. The copy gives `config_invalid` at `kinds.review.efort`. | Inspection runs the top level, which can read files. It reports route functions and menus without a [harness run](#run-a-harness-during-evaluation). Status 0 can include warnings or a future refusal. |
| `preview-session` | Compare the command, limitations and exact prepared prompt with the request. Keep this output private. | Evaluation can run a harness, use tools and spend account usage. The final program does not run. |
| `start-session` | Compare the arguments that the fake received, the notice, the result and the status. | The fake gives no evidence about a real service or its charges. |

For a syntax error, use the file and line in `config_parse_failed`.
For a worker failure, check the installation before you change a
route. The parent needs to start the same executable in its worker role.
A timeout applies to the whole evaluation, even before the script
chooses a program.

## Put each kind and its route in one table

Now give `fix` a route. Both kinds can share the same program. Let
the fake report each argument on a separate line. That check can
distinguish two arguments from one with a space in it.

In `two-kinds`, use the [same paths](#run-the-examples-of-this-chapter)
as in `fixed-route`. The new script shares a base route. The new
fake prints the arguments and sends `checked`. The private settings
stay the same.

Complete example. Test both argument lists and an unknown kind.

**`home/.config/ravel/settings.json`**

```json
{"skills":{"schemaVersion":2,"defaults":false}}
```

**`config.lua`**

```lua
local base = {
    program = "fake-agent",
    provider = "local",
    model = "fake",
    effort = "low",
    args = { "--read-only", ravel.prompt },
}

return {
    contract = 1,
    version = "two-kinds",
    kinds = {
        review = base,
        fix = { base, effort = "high", args = { "--edit", "--task=" .. ravel.prompt } },
    },
}
```

**`bin/fake-agent`**

```sh
#!/bin/sh
set -eu
printf 'arg=<%s>\n' "$@"
ravel end-session checked
```

**Command**

```console
$ mkdir -p tmp && chmod +x bin/fake-agent || exit "$?"
$ env -i HOME="$PWD/home" TMPDIR="$PWD/tmp" PATH="$PWD/bin:$PATH" ravel start-session --config config.lua --kind review --prompt "Check two files."
```

**Standard output, without a final newline**

```text
checked
```

**Standard error includes**

```text
arg=<--read-only>
arg=<Check two files.>
```

**Exit status**

```text
0
```

**Command**

```console
$ env -i HOME="$PWD/home" TMPDIR="$PWD/tmp" PATH="$PWD/bin:$PATH" ravel start-session --config config.lua --kind fix --prompt "Fix two files."
```

**Standard output, without a final newline**

```text
checked
```

**Standard error includes**

```text
arg=<--edit>
arg=<--task=Fix two files.>
```

**Exit status**

```text
0
```

**Command**

```console
$ env -i HOME="$PWD/home" TMPDIR="$PWD/tmp" PATH="$PWD/bin:$PATH" ravel start-session --config config.lua --kind test --prompt "Run tests."
```

**Standard output**

```text
```

**Standard error includes**

```text
kind_not_routed
```

**Exit status**

```text
3
```

The word `local` gives the table a name in this file. The rule
for `review` uses it unchanged. The rule for `fix` lists `base`
inside its own braces. Ravel takes the fields of the base, then
replaces `effort` and the whole `args` list.

Because Ravel replaces the whole list, the fake receives no
`--read-only` for `fix`. The options `--read-only` and `--edit` are
test options. They give the fake no access restrictions.

For a kind with a dash, use a string key such as
`["review-fix"] = base`. For several bases, list them before the
named fields. Two bases that supply the same field give
`route_conflict` even if the route also supplies it. Remove the
field from one base. A cycle or more than eight levels of bases
also gives this refusal.

## Share routes with Lua modules

To share a table, put it in a separate file that returns it.
Lua calls such a file a module. In the next example, the entry
uses `require "lib.routes"` to read `lib/routes.lua`.
Ravel replaces each dot with a directory separator and adds `.lua`.

| Question | Rule for a Lua module |
|---|---|
| Where does the search start? | Beside the real entry file, even for a request from another module. A symbolic link there can lead to another directory. |
| Which names work? | Use 1–64 ASCII letters, digits, underscores or dashes per segment. Ravel reserves `ravel` as the first segment. |
| What happens on a second request for the same name? | Ravel reuses the value in that evaluation. A file that returns nothing gives `true`. |
| What can stop the load? | A missing module, a cycle or a 65th distinct module gives `config_import_failed`. Each file has the same 1 MiB limit as the entry. |

Ravel records the real path, byte count and SHA-256 digest of the
entry and its modules. Check the JSON notice if you suspect that a
different copy supplied a rule.

## Let a repository choose an arrangement

You can let a checkout choose how much to review without permission
to supply a script. Offer two names in your own script. Read one
name from a data file in the caller's directory. A name outside
your list gives a refusal.

In `choice`, make `lib/` beside `bin/`. Save the two Lua files,
the private settings and the fake below. The module holds the
permitted routes. The fake returns its first argument. The second
and third commands write `.ravel-choice`. Start without that file.

Complete example. Compare an absent choice, a known name and an unknown name.

**`home/.config/ravel/settings.json`**

```json
{"skills":{"schemaVersion":2,"defaults":false}}
```

**`config.lua`**

```lua
local routes = require "lib.routes"

local function review(request)
    local path = ravel.path_resolve(request.cwd, ".ravel-choice")
    local ok, read = pcall(ravel.read_text, path, 4096)
    if not ok then
        if read.code == "source_missing" then
            return routes.short
        end
        return ravel.refuse {
            code = "choice_unreadable", message = read.message,
            remedy = "Check the choice file.",
        }
    end
    local name = read.text:match("^%s*(%S+)%s*$")
    if name and routes[name] then
        return routes[name]
    end
    return ravel.refuse {
        code = "bad_choice", message = "Unknown review scope.",
        remedy = "Write short or full in .ravel-choice.",
    }
end

return { contract = 1, version = "choice", kinds = { review = review } }
```

**`lib/routes.lua`**

```lua
local base = { program = "fake-agent", provider = "local", model = "fake", effort = "low" }
return {
    short = { base, args = { "short", ravel.prompt } },
    full = { base, args = { "full", ravel.prompt } },
}
```

**`bin/fake-agent`**

```sh
#!/bin/sh
set -eu
ravel end-session -- "$1"
```

**Command**

```console
$ mkdir -p tmp && chmod +x bin/fake-agent || exit "$?"
$ env -i HOME="$PWD/home" TMPDIR="$PWD/tmp" PATH="$PWD/bin:$PATH" ravel start-session --config config.lua --kind review --prompt "Check the parser."
```

**Standard output, without a final newline**

```text
short
```

**Exit status**

```text
0
```

**Command**

```console
$ echo full > .ravel-choice || exit "$?"
$ env -i HOME="$PWD/home" TMPDIR="$PWD/tmp" PATH="$PWD/bin:$PATH" ravel start-session --config config.lua --kind review --prompt "Check the parser."
```

**Standard output, without a final newline**

```text
full
```

**Exit status**

```text
0
```

**Command**

```console
$ echo other > .ravel-choice || exit "$?"
$ env -i HOME="$PWD/home" TMPDIR="$PWD/tmp" PATH="$PWD/bin:$PATH" ravel start-session --config config.lua --kind review --prompt "Check the parser."
```

**Standard output**

```text
```

**Standard error includes**

```text
config code: bad_choice
```

**Exit status**

```text
3
```

The field `review = review` gives the kind on the left the function
on the right. That function calls `pcall` to try a read. The first
return value tells you whether the call succeeded. The second holds
the record from the read or an error.

Only `source_missing` selects
the default. A file larger than 4,096 bytes stops evaluation with
`source_too_large`. No `pcall` can catch `source_too_large`.

The Lua pattern in `match` accepts one word with optional whitespace
on either side. The expression `routes[name]` looks for the key
whose value is in `name`. An unknown key gives `nil`. The text from
the file never supplies a command.

In `read.text:match(...)`, the colon calls the string function
`match` on `read.text`. The test `not ok` passes when `ok` is `false`.
The test `name and routes[name]` passes only when both values pass.

| Operation | What it gives you |
|---|---|
| `ravel.path_resolve(request.cwd, ".ravel-choice")` | An absolute path. An absolute second argument replaces the base. |
| `ravel.path_parent(request.cwd)` | The parent path. Both path helpers work on text without a file read. |
| `ravel.read_text(path, 4096)` | The text and a `source` record with the real path, byte count and digest |
| `ravel.read_json(path)` | The parsed `value` and a `source` record. Invalid JSON gives `source_invalid_json`. |

A relative read starts at `request.cwd`. A relative module name
starts beside the entry. Thus, a caller in a subdirectory can get
a different choice file with the same module.

## Supply selection context

Suppose the caller knows which file changed. Your script knows how
to read the latest test report. You want the review to cover both.
Put the caller's facts in a JSON document and give its path with
`--context`. A **context loader** can combine those facts with
a report before the route function runs.

In `facts`, use the same three paths as in `fixed-route`. Add
`task.json` for the caller and `tests.json` for the report, both
beside `config.lua`. The script reads the report only if the caller
supplies a document. The fake returns the scope of the review.

Complete example. Use both files, then omit the caller document.

**`home/.config/ravel/settings.json`**

```json
{"skills":{"schemaVersion":2,"defaults":false}}
```

**`task.json`**

```json
{"schemaVersion":1,"summary":"src/parse.rs"}
```

**`tests.json`**

```json
{"failed":2}
```

**`config.lua`**

```lua
local function collect(request)
    if not request.context then
        return ravel.refuse {
            code = "need_task", message = "No task document.",
            remedy = "Pass --context task.json.",
        }
    end
    local report = ravel.read_json("tests.json")
    return {
        schemaVersion = 1,
        summary = request.context.summary,
        facts = report.value,
    }
end

local function review(request, context)
    local scope = context.summary or "all files"
    if context.facts.failed > 0 then
        scope = scope .. " and failed tests"
    end
    return {
        program = "fake-agent", args = { scope, ravel.prompt },
        provider = "local", model = "fake", effort = "low",
    }
end

return {
    contract = 1, version = "facts",
    load_context = collect, kinds = { review = review },
}
```

**`bin/fake-agent`**

```sh
#!/bin/sh
set -eu
ravel end-session -- "$1"
```

**Command**

```console
$ mkdir -p tmp && chmod +x bin/fake-agent || exit "$?"
$ env -i HOME="$PWD/home" TMPDIR="$PWD/tmp" PATH="$PWD/bin:$PATH" ravel start-session --config config.lua --kind review --context task.json --prompt "Check the change."
```

**Standard output, without a final newline**

```text
src/parse.rs and failed tests
```

**Exit status**

```text
0
```

**Command**

```console
$ env -i HOME="$PWD/home" TMPDIR="$PWD/tmp" PATH="$PWD/bin:$PATH" ravel start-session --config config.lua --kind review --prompt "Check the change."
```

**Standard output**

```text
```

**Standard error includes**

```text
config code: need_task
```

**Exit status**

```text
3
```

The two arguments to `review` give you different views of the task.

| Value | In this test |
|---|---|
| `request.context` | The original task document. It has no test report. |
| `context` | The document from `collect`. It has the summary and the report in `facts`. |
| `context.measured` | Ravel's record of the reads. The caller's document comes first, then the report. |

In `review`, `context.summary or "all files"` gives the summary, or
`"all files"` when the summary is `nil`.

The loader gets its own copy of the request. Return the facts you
need instead of a change to that copy. Without a loader, the function
gets the caller's document with measurements, or `nil` if there is
no document. With a loader, a return of `nil` gives `context_invalid`.
A refusal from the loader stops evaluation before `review`.

Each document needs `schemaVersion = 1`. You can add a string
`summary`, a list of strings `acceptanceCriteria`, an object `facts`,
`assessments` and `sources`. Each assessment names its author in
`by` and carries data in `value`. Each source needs a `name` and
at least a `version` or a `sha256` digest. You can also give its
byte count in `bytes`.

Only Ravel supplies `measured`. The JSON notice also lists reads
at load time and in the route function. The measurements tell you
which bytes the script read. They cannot establish that the caller
or report is trustworthy.

## Check JSON with the data helpers

What if `tests.json` gives the string `"two"`? The comparison with
zero needs a number. Check the shape of the report before you use it.
A **schema** describes the values that you accept.

In `report`, use the usual three paths. This time the caller gives
the report as text in `--param`. The script checks the text and
passes the checked data to the fake. No report file is necessary.

Complete example. Accept an integer and refuse a string.

**`home/.config/ravel/settings.json`**

```json
{"skills":{"schemaVersion":2,"defaults":false}}
```

**`config.lua`**

```lua
local schema = {
    type = "object",
    properties = { failed = { type = "integer" } },
    required = { "failed" },
    additionalProperties = false,
}

local function review(request)
    local ok, report = pcall(function()
        local value = ravel.json_parse(request.params.report or "")
        return ravel.json_check(value, schema)
    end)
    if not ok then
        return ravel.refuse {
            code = "bad_report", message = report.message,
            remedy = "Give failed as an integer in the report.",
        }
    end
    return {
        program = "fake-agent", args = { ravel.json_encode(report) },
        provider = "local", model = "fake", effort = "low",
    }
end

return { contract = 1, version = "report", kinds = { review = review } }
```

**`bin/fake-agent`**

```sh
#!/bin/sh
set -eu
ravel end-session -- "$1"
```

**Command**

```console
$ mkdir -p tmp && chmod +x bin/fake-agent || exit "$?"
$ env -i HOME="$PWD/home" TMPDIR="$PWD/tmp" PATH="$PWD/bin:$PATH" ravel start-session --config config.lua --kind review --param 'report={ "failed": 2 }' --prompt "Check."
```

**Standard output, without a final newline**

```text
{"failed":2}
```

**Exit status**

```text
0
```

**Command**

```console
$ env -i HOME="$PWD/home" TMPDIR="$PWD/tmp" PATH="$PWD/bin:$PATH" ravel start-session --config config.lua --kind review --param 'report={"failed":"two"}' --prompt "Check."
```

**Standard output**

```text
```

**Standard error includes**

```text
config code: bad_report
```

**Exit status**

```text
3
```

The function inside `pcall` groups two checks. The first failure
stops that function. The script then returns its own refusal.
On success, this route deliberately passes only the report to the fake.

| Helper | What you get |
|---|---|
| `ravel.json_parse` | Data from strict JSON, or `json_invalid` for a syntax error |
| `ravel.json_check` | The same data if it matches. A wrong type gives `json_mismatch`. An unsupported schema keyword gives `schema_invalid`. |
| `ravel.json_encode` | Compact JSON with object keys in code point order. A value without a JSON form gives `json_unencodable`. |

The check accepts a negative integer too. Check its range separately
if a negative count would change your decision.

For JSON data, use string keys for an object or consecutive integer
keys from 1 for an array. A mixture, a gap, a cycle or more than
100 levels fails conversion. Use `ravel.null` for JSON `null`.
A Lua `nil` removes the key. Where the type of an empty table is
unclear, use `ravel.array()` or `ravel.object()`.

## Set bounds and environment grants in the settings

Suppose you run reviews on a test server. You want the script to
read `REVIEW_SCOPE` from the caller. The worker itself starts with
an empty environment. A **grant** lets it ask the Ravel CLI for
one name. The grant makes no change to the environment of the
program that Ravel launches.

In `grant`, save the same three paths. The settings permit a read of
`REVIEW_SCOPE`. Compare a value, an absent value and a name without
a grant. The fake sends the first argument back.

Complete example. Distinguish an unset variable from a refused read.

**`home/.config/ravel/settings.json`**

```json
{"configEnv":["REVIEW_SCOPE"],"timeoutMs":30000,"contextBytes":262144,"skills":{"schemaVersion":2,"defaults":false}}
```

**`config.lua`**

```lua
local function review(request)
    print("Limit: " .. request.limits.contextBytes)
    local ok, value = pcall(ravel.env, request.params.name or "REVIEW_SCOPE")
    if not ok then
        return ravel.refuse {
            code = value.code, message = value.message,
            remedy = "Use REVIEW_SCOPE.",
        }
    end
    return {
        program = "fake-agent", args = { value or "short" },
        provider = "local", model = "fake", effort = "low",
    }
end

return { contract = 1, version = "grant", kinds = { review = review } }
```

**`bin/fake-agent`**

```sh
#!/bin/sh
set -eu
ravel end-session -- "$1"
```

**Command**

```console
$ mkdir -p tmp && chmod +x bin/fake-agent || exit "$?"
$ env -i HOME="$PWD/home" TMPDIR="$PWD/tmp" PATH="$PWD/bin:$PATH" REVIEW_SCOPE=full ravel start-session --context-bytes 8192 --config config.lua --kind review --prompt "Check."
```

**Standard output, without a final newline**

```text
full
```

**Standard error includes**

```text
config stdout: Limit: 8192
```

**Exit status**

```text
0
```

**Command**

```console
$ env -i HOME="$PWD/home" TMPDIR="$PWD/tmp" PATH="$PWD/bin:$PATH" ravel start-session --config config.lua --kind review --prompt "Check."
```

**Standard output, without a final newline**

```text
short
```

**Exit status**

```text
0
```

**Command**

```console
$ env -i HOME="$PWD/home" TMPDIR="$PWD/tmp" PATH="$PWD/bin:$PATH" ravel start-session --config config.lua --kind review --param name=OTHER --prompt "Check."
```

**Standard output**

```text
```

**Standard error includes**

```text
config code: env_not_granted
```

**Exit status**

```text
3
```

The first command replaces the setting of 262,144 bytes with 8,192.
The script prints the effective limit. Ravel writes that diagnostic
to standard error. Only `full` reaches standard output.

A permitted name with no value gives `nil`. The expression
`value or "short"` then selects the default. With no grant, the
read raises `env_not_granted` even if the name is unset. Never use
this test to send a secret as a result.

| Names | Rule |
|---|---|
| `HOME`, `PATH`, `TMPDIR`, `LANG` and `LC_*` | Readable without a grant |
| `LD_*`, `DYLD_*`, `RAVEL_*` and `HARNESS_DISPATCH_*` | Reserved. A grant gives `excluded_grant`, status 2. |
| Other names | List nonempty UTF-8 names without `=` in `configEnv`. Each `--config-env NAME` adds a grant. |

A missing settings file selects defaults. Ravel rejects unknown
keys and duplicate keys, even inside objects. A flag can replace
a valid limit. It cannot make an invalid setting valid.

| Limit for one evaluation | Default and control |
|---|---|
| Whole deadline | `timeoutMs` or `--timeout-ms`, 30,000 ms. Range 1,000–600,000. It covers worker startup, modules, the loader, route choice and host calls. |
| Caller document and delivered selection context | Each fits `contextBytes` or `--context-bytes`, 262,144 bytes. Range 1–8,388,608. Allow space for measurements. |
| One measured read | The smaller of 65,536 bytes and the `contextBytes` limit. An explicit positive byte limit can reach the `contextBytes` limit. |
| Sources | 256 measured sources, with the caller document. Reads that yield bytes count even if conversion fails. The document can also list up to 256 sources. |
| Worker messages and diagnostics | 1 MiB per worker message. The two diagnostic streams together have 262,144 bytes. |
| Harness runs | `budgets.harnessRuns`, 0 by default. The owner can permit up to 16. |
| Lua work | 100 million instructions and a 1 GiB worker heap. A chain of route functions has at most 16 levels. |

Read `request.limits` for the effective bounds. Use `ravel.remaining()`
for the time in `ms`, the `harnessRuns` and the `sources` left.
The whole deadline gives `selection_timeout` and status 124.
It does not limit the final managed process, the program that Ravel
launches for the session. A malformed host call
gives `host_request_invalid`. Neither this error nor a breach of an
evaluation bound gives the script a chance to recover with `pcall`.

## Run a harness during evaluation

Suppose that the request says which files changed but gives no
review scope. You want a model to choose a short or full review.
You still want to control which program runs. Give the model two
names and a description of each choice. Keep the programs and
arguments in your own table.

This choice needs a **harness run**, a separate execution of a
program in your settings. The Ravel CLI starts it for the worker
before the final launch. A **deciding model** chooses one entry
from your menu. Only the program for the review gets the review's
result path.

![For ravel.decide, the Lua worker asks the Ravel CLI for a run of the advisor entry and waits. The Ravel CLI checks the budget and starts the fake adviser with its own result channel. The adviser reads the question and menu on standard input, writes the choice short and exits. After cleanup the Ravel CLI returns the run to the worker. The script takes the route short. The Ravel CLI reaps the worker and launches fake-agent, which sends short as the session result.](figures/evaluation-harness.svg)

*Figure: The answer of the harness run returns to the script as data, not to the caller. Ravel reaps the worker before it launches the managed process.*

[Open the evaluation harness sequence at full size](figures/evaluation-harness.svg).

### Test a menu with a fake adviser

In `menu`, save the usual three files and `bin/adviser`. The settings
name that fake and permit one run. The adapter builds arguments for
the Claude Code interface, but the program is a local shell script.
The names of both models in this test are fictitious.

The fake adviser takes the place of the deciding model.
It checks the arguments and saves the question in `question.txt`.
It gives a fixed answer. The second command creates `invalid-answer`
to request a name outside the menu. The third replaces the private
settings without a run budget. The final fake returns its first
argument as the session result.

Complete example. Check the choice and the fallback with the same caller prompt.

**`home/.config/ravel/settings.json`**

```json
{"harnesses":{"advisor":{"program":"./bin/adviser","adapter":"claude-code"}},"budgets":{"harnessRuns":1},"skills":{"schemaVersion":2,"defaults":false}}
```

**`config.lua`**

```lua
local base = { program = "fake-agent", provider = "local", model = "fake", effort = "low" }

return {
    contract = 1,
    version = "menu",
    kinds = {
        review = ravel.decide {
            ask = { harness = "advisor", provider = "local", model = "judge" },
            question = "How much review does this change need?",
            sees = { "kind" },
            choose = {
                short = {
                    when = "Only a comment changed.",
                    route = { base, args = { "short", ravel.prompt } },
                },
                full = {
                    when = "The change affects behaviour.",
                    route = { base, args = { "full", ravel.prompt } },
                },
            },
            fallback = "full",
            timeoutMs = 5000,
        },
    },
}
```

**`bin/adviser`**

```sh
#!/bin/sh
set -eu
test "$#" = 3
test "$1" = -p
test "$2" = --model
test "$3" = judge
cat > question.txt
grep -Fq 'Only a comment changed.' question.txt
grep -Fq 'Check the new comment.' question.txt
if test -f invalid-answer; then
    printf '%s\n' '{"choice":"other","reason":"No match."}'
else
    printf '%s\n' '{"choice":"short","reason":"Only a comment changed."}'
fi
```

**`bin/fake-agent`**

```sh
#!/bin/sh
set -eu
ravel end-session -- "$1"
```

**Command**

```console
$ mkdir -p tmp && chmod +x bin/adviser bin/fake-agent || exit "$?"
$ env -i HOME="$PWD/home" TMPDIR="$PWD/tmp" PATH="$PWD/bin:$PATH" ravel start-session --json --config config.lua --kind review --prompt "Check the new comment."
```

**Standard output, without a final newline**

```text
short
```

**Standard error includes**

```text
"decision":{"choice":"short","kind":"review","outcome":"chosen"
```

**Exit status**

```text
0
```

**Command**

```console
$ touch invalid-answer || exit "$?"
$ env -i HOME="$PWD/home" TMPDIR="$PWD/tmp" PATH="$PWD/bin:$PATH" ravel start-session --json --config config.lua --kind review --prompt "Check the new comment."
```

**Standard output, without a final newline**

```text
full
```

**Standard error includes**

```text
"decision":{"choice":"full","kind":"review","outcome":"invalid_answer"
```

**Exit status**

```text
0
```

**Command**

```console
$ printf '%s\n' '{"harnesses":{"advisor":{"program":"./bin/adviser","adapter":"claude-code"}},"skills":{"schemaVersion":2,"defaults":false}}' > home/.config/ravel/settings.json || exit "$?"
$ env -i HOME="$PWD/home" TMPDIR="$PWD/tmp" PATH="$PWD/bin:$PATH" ravel start-session --json --config config.lua --kind review --prompt "Check the new comment."
```

**Standard output, without a final newline**

```text
full
```

**Standard error includes**

```text
"decision":{"choice":"full","kind":"review","outcome":"no_budget"
```

**Exit status**

```text
0
```

The option `--json` puts a JSON notice on standard error. Compare
the `decision` fields above. The result `full` alone cannot tell
you whether the adviser chose it or the script used its fallback.

Read `question.txt` in `menu`. The model gets your question, the
names and descriptions, the requested fields and the answer format.
The original prompt comes last. The menu text omits the commands.
Even if you omit `sees`, the model still gets the caller's task.

| Field | How to use it |
|---|---|
| `ask` | Name a harness route with an adapter in the settings. This route asks the question. |
| `choose` | Give 1–16 entries, each with a `when` description and a `route` table. Start each name with a lowercase ASCII letter. Use up to 64 lowercase ASCII letters, digits, underscores or dashes. |
| `sees` | Include only the extra data you need from `kind`, `cwd`, `params`, `taskId` and `context`. |
| `fallback` | Name a menu entry for a failed choice. Omit this field to refuse with `decision_failed`, status 3. |
| `timeoutMs` | Set a maximum duration of 1,000 ms or more. Ravel reserves time for cleanup and the answer check. |

The first answer has the two required fields, `choice` and `reason`.
The choice names `short`. For the second answer, `other` gives
`invalid_answer`. Ravel uses `full` because the script names that
fallback. The model's own explanation stays out of the notice.

The third test also gives `full`, this time with `no_budget`.
Without a budget, Ravel takes the fallback without a run.
Too little time can have the same effect. An unavailable program, a failed run or an invalid
answer can also lead there. When Ravel tries to use an unsupported
route, `route_unsupported` stops the choice even with a fallback.
A cancellation, expiry of the whole deadline or a failure to clean
up the harness run also stops evaluation.

A real decision can incur charges before the review starts.
The menu limits the choice of route. The `sees` field limits the
extra text in the question. Neither limits the tools of the harness.
Ravel warns you about this risk with `decision_tools`, even during preview.
Check the permissions of the harness for the caller's working
directory before you preview a real decision.

### Ask your own question

What if you need a test count instead of a route name?
Use `ravel.run_harness` in a function to request a run and examine
the answer yourself. The settings name the executable. The call
supplies all arguments. You can use `ravel.headless_args(route)`
for the arguments of a harness route without a terminal.

Fragment of a route function. It omits the settings entry `counter`,
the fake that prints a JSON integer and the route that uses the count.

```lua
local run = ravel.run_harness {
    harness = "counter", args = ravel.array(),
    stdin = "How many tests failed?", timeoutMs = 5000,
}
if run.status ~= "exited" or run.exitCode ~= 0 then
    return ravel.refuse {
        code = "count_failed", message = "No test count.",
        remedy = "Check the counter program.",
    }
end
local count = ravel.json_check(ravel.json_parse(run.stdout), { type = "integer" })
```

The counter takes no arguments. Use `ravel.array()` for an empty list of arguments.
Here Ravel cannot tell whether `{}` means an empty array or an
empty object. With `{}`, Ravel refuses the request with
`host_request_invalid` before the counter can answer.

Here `~=` means unequal. Check both the status and the exit code
before you parse `stdout`. An error from a JSON helper escapes
this fragment. Use `pcall` as in [the report test](#check-json-with-the-data-helpers)
if you want a specific remedy.

| Observation | Consequence |
|---|---|
| `ravel.harnesses()` lists an available program | Ravel found the executable without a run. This check tells you nothing about sign-in or model access. |
| `unavailable` | Check `error` and the settings entry. No run consumed the budget. |
| `exited` or `signalled` | Check `exitCode` or `signal`. Read `stderr` for diagnostics. |
| `timed_out` or `output_limit` | The run reached its own deadline or exceeded 1 MiB on either stream. The script can respond if evaluation still has time. |
| `result` has a value | The run sent that value with `end-session` on its own channel. It cannot finish the review. |

The run starts in the caller's working directory without a controlling
terminal. It gets no Lua skill delivery. Ravel sets `RAVEL_CONFIG_RUN`
to prevent a new `start-session` during evaluation. The runner,
Ravel's supervision code, can stop descendants only while they stay
in the process group of the run.

A direct `ravel.run_harness` call at load time gives `host_request_invalid`.
A call with no budget gives `harness_budget_exhausted`. In contrast,
`ravel.decide` can check the budget before it requests a run.

## Move from Rhai to Lua

If your personal script is `config.rhai`, you can keep it for now.
Ravel 2.x preserves the behaviour of Ravel 2.0 for Rhai. New features
such as the choice of skills in the script need Lua. A later major
release removes Rhai. Translate a copy before you change the default.

### Know the Rhai language

[Rhai](https://rhai.rs/book/) is the script language that Ravel 2.0
embeds. Ravel 2.x keeps it only for the transition to Lua. To find the rules in an old script, look for `fn select`.
It receives the request and selection context. It returns a map,
a set of named fields between `#{` and `}`.

Fragment of a Rhai script for the transition. It omits the version
exports and the refusal for other kinds.

```rhai
if request.kind == "review" {
    return #{
        status: "selected",
        program: "fake-agent",
        args: ["You are a careful code reviewer. " + request.prompt],
        provider: "local", model: "fake", effort: "low",
        reason: "Reviews go to the fake agent.",
    };
}
```

Compare this branch with [the Lua review](#run-the-examples-of-this-chapter).
Use a command route first if you want to compare the argument lists
without a change of harness options.

| In Rhai | In Lua |
|---|---|
| `export const SCHEMA_VERSION = 4;` and `export const VERSION = "v1";` | Return a table with `contract = 1`, `version = "v1"` and `kinds` |
| `fn select(request, context)` | Put each branch under its kind. Use a function only where the rule needs data. Keep a default or refusal in `otherwise`. |
| `status: "selected"` | Omit the status. Use `program` and `args` for a command route. |
| `status: "refused"` | Give the code, message and remedy to `ravel.refuse` |
| `"prefix" + request.prompt` | Use `"prefix" .. ravel.prompt` in `args`. Lua has no `request.prompt`, `request.skills` or `request.schemaVersion`. |
| `fn load_context(request)` | Give `load_context` a Lua function. Keep `schemaVersion = 1` in the document. |
| `global::ROUTES` | Declare `local routes` before the functions that use it |
| `ravel::read_text` and `try` with `catch` | Call `ravel.read_text` through `pcall` for a recoverable read error |
| `()` | Use `nil` for absent fields and `ravel.null` for JSON null |

### Import other Rhai files

A Rhai script in 2.x can import other Rhai files. Translate each of
them. A relative Rhai import starts beside the file that imports the module.
Ravel adds `.rhai` if you omit the extension. An absolute import also
works in Rhai. In Lua, give `require` a module name relative to the
entry directory, even from a second module.

For example, suppose `lib/review.rhai` contains
`import "routes" as routes;`. It reads `lib/routes.rhai`.
For a Lua entry one level above `lib`, use
`local routes = require "lib.routes"` to load `lib/routes.lua`.
Translate each module and its return value too.

### Compare the two configurations

A Rhai script receives a prepared prompt before it chooses a command.
With Lua, Ravel builds the prepared prompt after the script chooses skills.
A match between commands without skills cannot establish that the
same instructions reach the agent.

| Personal settings | Rhai | Lua |
|---|---|---|
| `skills.schemaVersion` | `1` | `2` |
| Installed sources | An explicit `sources` array replaces them. An empty array disables them. | Configured sources add to them. Use `"defaults": false` inside the `skills` object to exclude them. |
| Instructions for every task | `mandatory` names files | Apply skills by identifier in the Lua script. Offer optional skills separately. |
| Projects | No project search | `trustedProjectRoots` controls which trees can supply scripts and skills |

1. Keep a copy of the old script, modules and settings outside the default directory.
2. Make separate test directories for the two versions, each with its own `home/.config/ravel/settings.json` and fake programs.
3. In each [private environment](#run-the-examples-of-this-chapter), test each kind with `start-session --config` and the entry for that version.
4. Test both versions with an unknown kind, missing inputs and failed decisions too.
5. Compare the arguments, notices, results and exit statuses of each pair of tests.
6. In the private Lua environment, check the entry with `ravel inspect-config --config config.lua`.
7. With the same fake programs, preview each Lua route with `ravel preview-session --config config.lua` and its test inputs.
8. Compare the prepared prompt and skills with the instructions you intend the agent to receive.
9. Between sessions, move the old entry out of the default location.
10. Install the Lua file, its modules and its settings.
11. Check the default route from the directory where you work. A project script can now replace your personal choice.

To return to Rhai in 2.x, move the Lua entry out of the default
location and restore the old files together. An explicit script selects one language.
It still reads the settings of its `HOME`. A version 1 `skills`
object does not work with a Lua script.

## Choose skills for a review

Suppose that every data change needs a recovery step. Some of
these changes affect a database. Give the agent the recovery rule
for every data review. Give it a way to find the database guide
when it needs one.

| What you want | What the agent receives | What happens to the skill's hooks |
|---|---|---|
| Apply the recovery rule | The instructions of the **applied skill** for the whole session | The harness can run them at the specified events |
| Offer the database guide | A catalogue entry for the **available skill** with its identifier, description and file | They do not run, even if the agent reads the guide |

A **hook** lets a skill act when an event occurs. For example, a
hook can give the agent a reminder each time it receives a prompt.
If you need that reminder, apply the skill. Access to the file alone
cannot give you the reminder.

### Write the two skills

Use the example directory `skill-review`. Under
`home/.config/ravel/skills/`, make `team` and `team/recovery`.
The directory `team` gives your skills a **namespace**, the part
of a skill identifier before the colon. The file `team/database.md`
gives the skill its **bare name**, `database`. Its full identifier
is `team:database`.

Fragment of the example files. This view omits the script, the
settings and the fake OpenCode program.

```text
home/.config/ravel/skills/team/
├── database.md
└── recovery/
    ├── SKILL.md
    └── reminder.txt
```

A file skill needs only Markdown. Describe its use in the first paragraph.
Ravel skips initial blank lines, headings that start with `#` and
HTML comments. A list or a code block in place of that paragraph
gives no description.

A directory skill can have resources. Use `SKILL.md` as its
entry and give paths relative to that directory. Ravel looks for
skills at the root of the source. It does not search inside a skill
for more skills. A file skill cannot have resources or hooks.

Fragment of `recovery/SKILL.md`. It omits the instructions after
the second `---` and the reminder file.

```yaml
---
name: recovery
description: Check how to undo a change.
hooks:
  prompt:
    inject: reminder.txt
---
```

These optional first lines are YAML metadata. The `description`
takes the place of the first paragraph in the catalogue. Give it
1 to 1,536 characters after Ravel combines spaces and line breaks.
If you supply an empty description, Ravel refuses the skill.

The optional `name` must match the bare name. Ravel uses only
`name`, `description` and `hooks`. Check for spelling errors in
the keys that `inspect-config` ignores.

### Select skills by identifier

Give the script defaults for all kinds. Change a field on a route
to replace the whole list for that field. For example, keep the
guide for a review and give a simple test no skills.

Fragment of `config.lua`. It omits the contract, version and routes.

```lua
applied = { "team:recovery" },
available = { "team:database" },
bare_names = { "team" },
```

Now the caller can say “Use the `database` skill”. The agent can find
`team:database` in the map of bare names. The `bare_names` list
does not select any skills by itself. Use the full identifier in
the Lua lists.

| Source | How to select its skills |
|---|---|
| Your own files | Put each namespace in a real directory under `$HOME/.config/ravel/skills`. This location stays the same with `--config`. |
| Installed files | Use the source ID as the namespace. For example, `design:grove-design` selects one skill. `design:*` includes the experimental `design:decomposition-design`. Its evaluation is incomplete. Name individual skills to exclude it. |
| A local checkout | Add a source to `skills.sources` in your settings. Its `id` gives the namespace. You supply and update the checkout. |
| A [trusted project](#decide-which-projects-you-trust) | Ravel offers the nearest definition of each bare name in `.ravel/skills` automatically. Apply a project skill explicitly if it needs hooks. |

Fragment of `settings.json`. It omits the other settings and the
files in `/work/guides`. A file `/work/guides/skills/sql.md`
gives `shared:sql`.

```json
{
  "skills": {
    "schemaVersion": 2,
    "sources": [
      {"id":"shared","type":"local","path":"/work/guides","roots":["skills"]}
    ]
  }
}
```

Use an absolute source path and relative roots. Keep private data
outside the source. Ravel saves a copy of the whole source when it
captures a skill. The copy lets the agent read the same resources
after the checkout changes.

Use 1 to 64 lowercase ASCII letters, digits and single dashes for
each name. Start with a letter and end with a letter or digit.

The pattern `team:*` selects all skills in `team`. Ravel expands it
in bare name order by byte. It keeps the first position of each
applied skill. If you also offer that skill, it stays applied.
Do not repeat an identical reference in one list.

| Situation | What the agent can use |
|---|---|
| Both `/work/team` and `/work/team/api` supply `.ravel/skills/database.md` | From `api/src`, `database` means `project-1:database`. You can still select `project-2:database` explicitly from the parent. Numbers count skill directories from the nearest one. Check them from the launch directory. |
| Your script also selects `team:database` | The bare name means the project skill. The full identifier still reaches your own guide. |
| No project supplies the name and two namespaces in `bare_names` supply it among the selected skills | Ravel refuses with `skill_bare_name_conflict`. Remove one namespace from `bare_names` and use full identifiers. List order gives no priority. |
| Two sources supply the same namespace | A skill selection that names it gives `skill_namespace_conflict`. Give the sources distinct IDs. |
| A root holds both `database.md` and `database/SKILL.md` | The identifier is invalid. Remove the duplicate. Even a pattern that selects an invalid skill gives `skill_invalid`. |

If both lists are empty, the script selects no skills. Ravel still
offers inherited project skills.
The setting `"defaults":false` excludes only installed sources.

To move a mandatory file from Rhai, find the skill that supplies
its instructions or write a skill for that file. Remove `mandatory`
from the version 2 settings. Put the identifiers in `applied` in
the required order.

Suppose that you required the rules for English from `writing`.
The file is now `craft/writing-in-controlled-english/SKILL.md`
in `communication`. In Lua, use
`applied = { "communication:writing-in-controlled-english" }`.
This skill has hooks for all seven events. Remove any duplicate
native hook installation to avoid two checks of the same event.

## Replace a Gemini CLI entry with OpenCode

The old `gemini-cli` adapter stops even an unrelated request.
Ravel checks every entry in `settings.json` before it evaluates
the script. For `settings_invalid` at `harnesses.NAME.adapter`,
remove an unused entry or change both the program and the adapter.
Inspection, preview and launch all give status 2 for this error.

Keep the entry name if other files use it. Suppose its name is
`reviewer`. The new entry lets OpenCode run the session. You
choose the service that answers the model requests separately.

Fragment of `settings.json`. It omits the budget and skill settings.

```json
{"harnesses":{"reviewer":{"program":"opencode","adapter":"opencode"}}}
```

1. Find each route and decision that uses `reviewer`.
2. Check explicit commands in Rhai and Lua for calls to Gemini CLI too.
3. In the settings, replace the old entry with the OpenCode entry above.
4. In each affected harness route, replace the old model with the full connection and model ID.
5. If you need an explicit effort, set `effort` separately.
6. Replace any explicit Gemini CLI calls with OpenCode commands.
7. Remove Gemini CLI prompt options, extension arguments and home overrides. Shared Google data can stay.
8. For extra access on a harness route, give `directories` absolute paths without wildcards, backslashes or `.` or `..` components.
9. Test the new arguments with a fake before you use an account.

Ravel does not translate an extension or rewrite a command that
names `gemini`. A Gemini model on another service is a separate
choice. The [account checks](#choose-a-connection-and-check-the-account)
explain which choices the trials covered.

### Compare the two calls

Use the same program for the [menu decision](#test-a-menu-with-a-fake-adviser)
and the review. For the decision, Ravel writes the question, menu,
answer format and caller task to standard input. The decision has no
session skills. For the review, Ravel launches Mini, the interactive
interface of OpenCode. Each call has its own server.

| Call | Arguments for the ChatGPT example | How the call ends |
|---|---|---|
| Decide | `run --standalone --format json --model openai/gpt-6.3-astra#high` | OpenCode writes events on standard output. Ravel joins the text of one complete answer and checks its choice. |
| Review | `mini --standalone --model openai/gpt-6.3-astra#high`, a private `--agent NAME` for skills and one `--prompt=TEXT` argument | The caller tells the agent to send the result with `ravel end-session`. |

The adapter joins `--prompt=` and the text so that even `--help`
can be prompt data. Leave the prompt, mode and model options to
the adapter. Put no `#` in `model` or `effort`. The adapter adds it
for an explicit effort. Omit `effort` to use the harness default.

### Test the decision and the review

Save these files in `skill-review`. Use a system temporary directory
outside the example tree. The commands use `TMPDIR` or, if it is
empty or absent, `/tmp`.

The private settings name the fake by path. The fake checks which
call it receives. For a decision it writes three events for one
answer. For the review it checks the task and the file that
describes the skill delivery.

The `data` choice uses the default skill lists. The `other` choice
and the kind `title` use `plain`, which clears all three lists.
The last two kinds contain deliberate errors. Keep them only in
the test script.

Complete example. Choose a review for a database change. Then test
an empty skill selection and two refusals.

**`home/.config/ravel/skills/team/database.md`**

```markdown
Use this guide for a database change.

Check that the old program can read the new rows.
```

**`home/.config/ravel/skills/team/recovery/SKILL.md`**

```markdown
---
name: recovery
description: Check how to undo a change.
hooks:
  prompt:
    inject: reminder.txt
---
Ask for a recovery step in every review.
```

**`home/.config/ravel/skills/team/recovery/reminder.txt`**

```text
Name the file to restore.
```

**`home/.config/ravel/settings.json`**

```json
{
  "harnesses": {"reviewer":{"program":"./bin/opencode","adapter":"opencode"}},
  "budgets": {"harnessRuns":1},
  "skills": {"schemaVersion":2,"defaults":false}
}
```

**`config.lua`**

```lua
local reviewer = {
    harness = "reviewer", provider = "openai",
    model = "openai/gpt-6.3-astra", effort = "high",
}
local plain = { reviewer, applied = {}, available = {}, bare_names = {} }

return {
    contract = 1,
    version = "skill-review",
    applied = { "team:recovery" },
    available = { "team:database" },
    bare_names = { "team" },
    kinds = {
        review = ravel.decide {
            ask = reviewer,
            choose = {
                data = { when = "The change affects data.", route = reviewer },
                other = { when = "Only the title changes.", route = plain },
            },
        },
        title = plain,
        typo = { reviewer, available = { "team:databse" } },
        raw = {
            program = "./bin/opencode", args = { ravel.prompt },
            provider = "local", model = "fake", effort = "low",
        },
    },
}
```

**`bin/opencode`**

```sh
#!/bin/sh
set -eu
model=openai/gpt-6.3-astra#high
if test "$1" = run; then
    test "$#" = 6
    test "$2 $3 $4 $5" = "--standalone --format json --model"
    test "$6" = "$model"
    test -z "${RAVEL_SKILL_DELIVERY-}"
    cat > question.txt
    grep -Fq 'The change affects data.' question.txt
    grep -Fq 'Review the rows.' question.txt
    cat <<'ANSWER'
{"sessionID":"s","type":"step_start","part":{"sessionID":"s","messageID":"m","type":"step-start"}}
{"sessionID":"s","type":"text","part":{"sessionID":"s","messageID":"m","type":"text","text":"{\"choice\":\"data\",\"reason\":\"Rows change.\"}"}}
{"sessionID":"s","type":"step_finish","part":{"sessionID":"s","messageID":"m","type":"step-finish","reason":"stop"}}
ANSWER
    exit 0
fi
test "$1 $2 $3" = "mini --standalone --model"
test "$4" = "$model"
if test "$5" = "--prompt=Check the title. Run ravel end-session plain."; then
    test "$#" = 5
    test -z "${RAVEL_SKILL_DELIVERY-}"
    ravel end-session -- plain
else
    test "$#" = 7
    test "$5" = --agent
    test -n "$6"
    case "$7" in --prompt=*) ;; *) exit 1 ;; esac
    printf '%s\n' "$7" | grep -Fxq 'Review the rows. Run ravel end-session reviewed.'
    grep -Fq 'Use this guide for a database change.' "$RAVEL_SKILL_DELIVERY"
    grep -Fq 'Ask for a recovery step in every review.' "$RAVEL_SKILL_DELIVERY"
    grep -Fq 'reminder.txt' "$RAVEL_SKILL_DELIVERY"
    printf '%s\n' "$OPENCODE_CONFIG_CONTENT" | grep -Fq -- "$6"
    ravel end-session -- reviewed
fi
```

**Command**

```console
$ chmod +x bin/opencode || exit "$?"
$ env -i HOME="$PWD/home" TMPDIR="${TMPDIR:-/tmp}" PATH="$PWD/bin:$PATH" ravel start-session --json --config config.lua --kind review --prompt "Review the rows. Run ravel end-session reviewed."
```

**Standard output, without a final newline**

```text
reviewed
```

**Standard error includes**

```text
"decision":{"choice":"data","kind":"review","outcome":"chosen"
```

**Exit status**

```text
0
```

**Command**

```console
$ env -i HOME="$PWD/home" TMPDIR="${TMPDIR:-/tmp}" PATH="$PWD/bin:$PATH" ravel start-session --json --config config.lua --kind title --prompt "Check the title. Run ravel end-session plain."
```

**Standard output, without a final newline**

```text
plain
```

**Exit status**

```text
0
```

**Command**

```console
$ env -i HOME="$PWD/home" TMPDIR="${TMPDIR:-/tmp}" PATH="$PWD/bin:$PATH" ravel start-session --json --config config.lua --kind typo --prompt "Review the rows."
```

**Standard output**

```text
```

**Standard error includes**

```text
"code":"skill_not_found"
```

**Exit status**

```text
3
```

**Command**

```console
$ env -i HOME="$PWD/home" TMPDIR="${TMPDIR:-/tmp}" PATH="$PWD/bin:$PATH" ravel start-session --json --config config.lua --kind raw --prompt "Review the rows."
```

**Standard output**

```text
```

**Standard error includes**

```text
"code":"skill_hook_unsupported"
```

**Exit status**

```text
3
```

For `review`, the decision chose `data`. The same model name
appears in each call. Only Mini gets `--agent` with a private name
that Ravel also gives the plugin. The fake checks that name against the
configuration in `OPENCODE_CONFIG_CONTENT`.

The fake also reads the **delivery record**, the file that
`RAVEL_SKILL_DELIVERY` names.
The record holds the recovery instructions and the description of
the database guide. The fake never loads the plugin or runs a hook.
Thus, this test shows that the record carries the hook. It does not
show that the hook takes effect.

| Kind | Why the outcome differs |
|---|---|
| `title` | The route replaces all three lists with empty lists. Mini gets the original prompt, no private agent and no delivery record. |
| `typo` | Ravel cannot find `team:databse`. Change it to `team:database`. Even an optional guide must exist if you select it. |
| `raw` | The command route inherits the recovery hook. Ravel refuses before it launches the program. Use the `reviewer` route in place of the command to keep the hook. |

### Check the delivery before launch

Use the files from `skill-review`. Run the two commands below in
order, then check their reports with the steps after them.

Static inspection shows both menu choices without a model call. Preview runs
the decision again. Keep the fake for this check. Keep the reports private.
With a real program, even a preview can use
tools and incur charges.

Fragment for a manual check. It omits the files above and the reports.

```sh
env -i HOME="$PWD/home" TMPDIR="${TMPDIR:-/tmp}" PATH="$PWD/bin:$PATH" ravel inspect-config --config config.lua --kind review
env -i HOME="$PWD/home" TMPDIR="${TMPDIR:-/tmp}" PATH="$PWD/bin:$PATH" ravel preview-session --config config.lua --kind review --prompt "Review the rows. Run ravel end-session reviewed."
```

1. In the inspection report, check the path to the fake under `Harness entries`.
2. Under `Kinds`, compare `data` and `other`.
3. Compare the descriptions under `Skills`. The first paragraph supplies one. The metadata supplies the other.
4. In the preview, find `chosen name data`.
5. Check the model, effort and final prompt argument.
6. Under `Delivery`, find `team:recovery` beside `prompt`. This entry shows only that the adapter carries the hook.
7. In the delivery record, check the bare name `database` and the path of its guide.
8. Read `Limitations`.
9. Under `Prompt`, check the caller's task.

For `server_plugin_required`, the server must load the plugin for
each agent. Even the report line `full skill support: yes` depends
on that condition. Full skill support means that the adapter
carries every hook of every applied skill and that the harness runs
hooks. The line still does not show that a hook takes effect.

If the plugin fails, stop work that needs it. Check whether the
OpenCode server permits the plugin on the selected connection.
Start a new session through Ravel.
An OpenCode that you start outside Ravel lacks the plugin.

Preview creates the record but does not create the private plugin
directory. For `session_setup_failed` at launch, check the temporary
directory. Keep it outside the working directory, the Ravel
configuration and the skill cache.

## Choose a connection and check the account

OpenCode controls the tools and the skills. The **model service**
answers requests and charges the account. The `provider` field
labels the choice for the caller. In an OpenCode route, the first
part of `model` chooses the connection. A change of service keeps
the adapter and the skill rules.

The author checked the help of OpenCode 2.5.1, Claude Code 2.1.322
and Codex CLI 0.172.0 on 2026-12-19. The account instructions
below are for real use, outside the fake tests. See the
[OpenCode documentation](https://opencode.ai/docs/) for installation
and the [provider guide](https://opencode.ai/docs/providers/) for
connections. Check current terms with the service before you sign in.

### Choose a service in OpenCode

Use `opencode auth login` and select the connection for your
account. You can also give the connection ID after `login`.
Check the account in the harness. Use `opencode models --standalone`
to find the full model ID. A name in that list alone cannot prove
your right to use the model or the price of a call.

| Service | How to connect | What the Ravel trials established |
|---|---|---|
| [ChatGPT](https://opencode.ai/docs/providers/#chatgpt) | Use `opencode auth login openai`. Select the ChatGPT sign-in and complete it in the browser. Avoid the API key option for a subscription. | The trial used `openai/gpt-6.3-astra` with `effort = "high"`. |
| [Claude Agent](https://opencode.ai/docs/claude-agent) | Install Claude Code and use `claude auth login` with the Claude plan. Then use `opencode auth login claude-agent` for the external login. | `claude-agent/opus` reached Opus 5.5. The trial set high effort on the route and as the provider default. Mini can lose the explicit effort between turns. |
| [Kimi Code](https://www.kimi.com/code/docs/en/third-party-tools/opencode.html) | Select the membership connection for your region. Enter its membership key in OpenCode. Choose K3 or later. | The global trial used `kimi-code-plan-global/k3.1-pro` without an explicit effort. It did not test `kimi-code-plan-cn`. |
| Gemini | Check [Google's eligibility and data terms](https://aistudio.google.com/docs/google-ai-plan-in-other-apps) before you choose `google-ai-plan`. The separate `google` connection uses an API key. | No live subscription trial. The change from Gemini CLI above uses ChatGPT. |
| [OpenRouter](https://openrouter.ai/docs/faq) | Connect `openrouter` with its own key. Use the full `openrouter/PROVIDER/MODEL` ID. Check charges on that account even with a subscription to the model vendor. | The Ravel trials did not test a live OpenRouter connection. |

With Claude Agent, local Claude Code calls the service. OpenCode
still controls permissions, skills and delegates, the agents that
OpenCode starts for part of the work. Do not assume that
the hooks of a direct Claude Code session run there.

### Check costs and permissions

Ravel holds no model credentials. It cannot tell you which plan pays.
The trials did not establish a charge for each request. A title,
summary or delegate can use another model or account. A delegate
is an agent that the harness starts for part of the work.

| Code | Action before real use |
|---|---|
| `service_selection` | Check auxiliary requests as well as the main model. Set limits at the service. Check credits and extra usage when the plan allowance ends. |
| `credential_override` | Check the variable names in the report. A key or cloud setting can change the account. Remove unintended overrides from the launch environment. |
| `decision_tools` | Limit the tools of the adviser. The caller's text can direct those tools even in a preview. |

Keep keys out of the script and the caller's prompt. Use the harness's own
sign-in. Check its permissions in the actual project.

OpenCode project plugins can run before the session plugin. If Ravel cannot
exclude that possibility, move trusted plugins to your own OpenCode configuration.
Use plain JSON for the project. Leave `OPENCODE_CONFIG_CONTENT`
and the skill route's `--agent` option to Ravel.

In your real settings, change `./bin/opencode` to `opencode`.
Remove the example's `bin` from the search path. Copy only the
routes you need and check the real skill identifiers. Run
`ravel inspect-config --kind review` from the launch directory.
Check the executable, menu and warnings again. Preview a real
decision only when you accept its data access and possible cost.

## Check what each harness can do

A session can use Claude Code or Codex directly. In that case
the program you select also controls the tools and skills. Use
[Claude Code](https://code.claude.com/docs/en/authentication) with
`claude auth login` or [Codex](https://developers.openai.com/codex/auth/)
with `codex login`. Choose the plan sign-in that you intend to use.
Check the account separately for each program.

Fragment of `settings.json`. It omits the budget and other settings.

```json
{
  "harnesses": {
    "direct": {"program":"claude","adapter":"claude-code"},
    "code": {"program":"codex","adapter":"codex"}
  }
}
```

Fragment of a Lua `kinds` table. It omits the rest of the script
and any other kinds. Check the model names against your account.

```lua
review = { harness = "direct", provider = "anthropic", model = "sonnet" },
fix = {
    harness = "code", provider = "openai", model = "gpt-6.3-astra", effort = "medium",
    applied = { "communication:writing-in-controlled-english" },
},
```

| Adapter | Decision on standard input | Interactive arguments |
|---|---|---|
| `claude-code` | `-p` | `--model sonnet`, then any extra options, `--` and the prepared prompt |
| `codex` | `exec` | `--model gpt-6.3-astra -c 'model_reasoning_effort="medium"'`, then any extra options, `--` and the prepared prompt |

The `fix` route applies the installed writing rules. Their hooks
include checks on questions, writes and replies. This choice lets you
[inspect the limits](#check-the-effect-on-the-agent) before you run Codex.

The Claude Code example leaves effort to the harness. Its trials
used Sonnet at medium effort. For an explicit effort such as
`medium`, the adapter adds `--effort medium`. Codex takes the
effort as a quoted value after `-c`.

The decision gets the same model and effort options as the
interactive route. Both direct adapters add `--add-dir` for each
extra directory.

For an interactive session with skills, the adapter adds delivery
options before your own arguments. The prepared prompt contains a
short introduction and the unchanged caller task. Put the instruction
to end the session in that task.

### Choose a hook for an event

<!-- tc: depart synonym-rotation because fix is the example's kind name, while correct names a change to a reply -->
A reminder gives the agent information. A check can ask the model
to change a question or correct a reply. Choose the event that lets the check act in time.

A **turn** starts when the model takes a new human prompt with
no turn open. One turn can include several messages and tool calls.
To save space, a harness can replace earlier messages with a
summary. This replacement is **compaction**.

A check can stop a question dialog or the end of a turn and give
the model a message. That outcome is a
[block](06-reference.md#question-and-reply-blocks).

| Event | When it acts | What the handler can do |
|---|---|---|
| `session-start` | At startup, resume, clear or compaction | Add instructions |
| `delegate-start` | A delegate starts | Add instructions for that delegate |
| `prompt` | A new prompt arrives | Add instructions for the model |
| `after-write` | A file tool changes a file | Add feedback. Check shell writes separately. |
| `question` | Before the harness shows a question from its question tool | Stop the dialog and give the model a reason to revise the question |
| `reply` | Before the turn ends | Keep the turn open for one correction |
| `delegate-reply` | A delegate replies | Observe the reply. Ravel ignores the output. |

For a fixed reminder, use `inject` as in the recovery example.
Only the first four events in the table allow `inject`.

For a check, place an executable in the skill directory and use
`run`. Ravel finds the program relative to the skill directory.
It passes the arguments directly and supplies one JSON object on
standard input. The `cwd` field of that object holds the working
directory that the harness reports for the event. Ravel runs the
program there.

Fragment of the YAML metadata of a directory skill. It omits the
marker lines, instructions and executable.

```yaml
hooks:
  question:
    run: [scripts/check, question]
  reply:
    run: [scripts/check, reply]
```

For `question`, check `questions`. For `reply`, check the ordered
`texts` of the turn. These include text before tool calls. After a block,
they include only the correction. If the history is incomplete,
`texts` can be `null`. Check `reply` in that case.

Write
nothing to allow the event. To stop it, exit successfully with
one JSON object such as `{"block":"Name the file to restore."}`
on standard output. A timeout, a failed program or invalid output
blocks nothing.

A new question can trigger a new check. A reply block leaves the
first text visible. The model can add a correction in the same
turn. If `afterBlock` is true, handlers still run but Ravel ignores each new block
in that turn. Ravel also ignores each new block if it cannot tell
whether a block already took effect.

### Check the effect on the agent

Inspection shows which handlers the adapter can carry. For a
question block, check that only the revised dialog appears.
For a reply block, check that the same turn continues for the
correction. A hook entry in a report proves neither effect.

| Route | How the instructions reach the agent | What to check |
|---|---|---|
| OpenCode Mini | A private server plugin supplies system text and a catalogue to the parent and delegates. | Check plugin permission and the experimental callback that can delay completion. Repeat the checks after an upgrade. |
| Direct Claude Code | A system prompt file adds the rules. Session plugins offer the other skills. | Check workspace trust and enabled hooks. If the skill list loses a description, use the catalogue in the record. |
| Direct Codex | A developer message supplies the rules and catalogue. A hook helps a delegate whose role replaces that message. | Keep hooks enabled and the login shell silent on standard output. The native skill list alone omits the delivered catalogue. |
| A command route | `ravel.prompt` carries all instructions and the task. Even a command that names `codex` uses this route if you set `program`. | After compaction, read the record again. Give a delegate the record and read access. For an applied hook, choose a harness route. |

Keep the same record after compaction. Do not give delegates
the caller's instructions to end the session. A delegate can
inherit `RAVEL_EXIT_FILE`. Only the parent should send the result.

The trials used OpenCode Mini 2.5.1 with ChatGPT on 2026-12-14
and with Claude Agent and Kimi Code on 2026-12-17.
They exercised all seven events, both blocks, delegates and recovery after a
summary. The Kimi and Claude Agent trials added a wait for the
first delegate. Ordinary launches do not add that wait. Only
offline tests cover resume and clear of the same history in Mini
2.5.1.

On 2026-12-17 and 2026-12-18, the trials of direct Claude Code 2.1.322
exercised all seven events and both blocks.
Delegates read the record and resources. The result of a write
reached the model after an automatic summary. Only offline checks
cover two cases. In one, the harness cancels a delegate and
does not notify the parent. In the other, new work starts before the
first reply check returns.

The trials of direct Codex 0.172.0 ran from 2026-12-17 to 2026-12-19.
The parent received fresh instructions after compaction.
The trials saw completed delegate answers and a reason
for a rejected question. The [open checks in Ravel issue 38](https://github.com/Linkuistics/Ravel/issues/38)
matter if your work depends on these effects.

For example, to check the `fix` route, run
`ravel inspect-config --kind fix` with your script in its default
location. Read `limitations` under `Kinds`. The codes depend on
the hooks that you apply. For example, `parent_reply` applies
to a `reply` handler. Preview gives a remedy for each gap.

| Direct Codex limit in inspection or preview | What to do |
|---|---|
| `delegate_compaction` | A delegate can lose fresh instructions or its skill selection. Ask it to read the record again and state the rules. Check file permissions separately. Other readable files can remain accessible. |
| `pending_write_compaction` | A summary can lose both a write result and the feedback on that edit. Check the edit again. |
| `revised_question` | Only Plan mode offers the question tool. The trials did not establish that the dialog shows only the revised question. Check the question before you answer. |
| `parent_reply` | The final check can miss a late answer or cancellation. New input can take effect after a verdict. Wait for delegates and checks, then review the final reply. |
| `reply_compaction` | A summary can lose part of the correction instruction. Check the correction. |

The next three recipes keep the Rhai interface for comparison.
They construct their own arguments. Use the Lua harness routes
above for the new skill delivery.

## Ask a model through Claude Code

This Rhai transition example tests a direct call through Claude Code.
Use a separate directory as in [the review test](#run-the-examples-of-this-chapter).
Save `settings.json` beside `config.rhai` for these Rhai tests.
Their commands copy the settings into the private home.

An
[LLM call](02-actors-and-words.md#evaluation-and-supervision) is a
harness run that asks a model a question. Claude Code runs the call under your
own sign-in, so the call can use your subscription. Ravel stores no model
credential.

The script reads the answer and decides what it means. A model can give an
unexpected answer, so the script asks for structured output. Structured output
is an answer in JSON, in a shape that a JSON Schema describes. The script then
checks the answer against the same schema with `ravel::json_check`. The fake
below uses the same arguments as a real call, but it returns a fixed answer.

The example uses the arguments and response field of an earlier
test with Claude Code 2.1.310. The author checked the flags against
the help of 2.1.322 on 2026-12-19.

| Argument | Purpose |
|---|---|
| `-p` | Print an answer and exit. |
| `--model haiku` | Select the model for this call. |
| `--tools ""` | Give the call no tools. |
| `--no-session-persistence` | Do not retain the session in local history. |
| `--output-format json` | Return a JSON document. |
| `--json-schema TEXT` | Request an answer of this shape, in `structured_output`. |

The prompt goes to `stdin`, not into `args`, as in the recorded real call.
Thus, the arguments stay the same for each prompt.
The script checks the run status and exit code before it parses standard output.
It then checks `structured_output` against the same schema.
The schema permits only `yes` or `no`.
Thus, the answer never supplies a program name or arbitrary command argument.

The next example is `claude-question`, in `~/ravel-chapter-4/claude-question`
with a `bin` subdirectory. It has four files:

| Path in `claude-question` | Purpose |
|---|---|
| `settings.json` | Names the harness entry `claude` and permits one harness run. The first command block copies it into the private home. |
| `config.rhai` | Asks the harness run a question, checks the answer and selects `fake-agent` |
| `bin/claude` | The settings name `./bin/claude` directly. A missing fake stops the call. |
| `bin/fake-agent` | The same fake agent as in `fixed-route` |

The fake `claude` writes two files when it runs: `call.args` and
`call.prompt`. The first command block also writes the result to a file,
`result`. Then it prints the three files. The second command block first makes
an empty file, `invalid-answer`, with `touch`. That file makes the fake give
an answer that the schema does not permit.

Complete example for the Rhai transition. Ask through a fake Claude Code and refuse an invalid answer.

**`settings.json`**

```json
{"harnesses":{"claude":{"program":"./bin/claude"}},"budgets":{"harnessRuns":1},"skills":{"schemaVersion":1,"sources":[]}}
```

**`config.rhai`**

```rhai
export const SCHEMA_VERSION = 4;
export const VERSION = "claude-question-1";

fn refuse() {
    #{ status: "refused", code: "no_answer", message: "The call gave no valid answer.",
       remedy: "Check the harness and its output." }
}

fn select(request, context) {
    let schema = #{ type: "object",
                    properties: #{ prime: #{ type: "string", enum: ["yes", "no"] } },
                    required: ["prime"], additionalProperties: false };
    let run = ravel::run_harness(#{
        harness: "claude",
        args: ["-p", "--model", "haiku", "--tools", "", "--no-session-persistence",
               "--output-format", "json", "--json-schema", ravel::json_encode(schema)],
        stdin: "Is 17 a prime number? Answer with the JSON object only.",
        timeoutMs: 20000,
    });
    if run.status != "exited" || run.exitCode != 0 { return refuse(); }
    let answer = ();
    try {
        let document = ravel::json_parse(run.stdout);
        if type_of(document) != "map" || !document.contains("structured_output") {
            return refuse();
        }
        answer = ravel::json_check(document.structured_output, schema);
    } catch (error) { return refuse(); }
    let result = if answer.prime == "yes" { "prime" } else { "not-prime" };
    #{ status: "selected", program: "fake-agent", args: [result],
       provider: "example", model: "fake", effort: "low", reason: "checked model answer" }
}
```

**`bin/claude`**

```sh
#!/bin/sh
printf '%s\n' "$@" > call.args
cat > call.prompt
if test -f invalid-answer; then
    printf '%s\n' '{"structured_output":{"prime":"perhaps"}}'
else
    printf '%s\n' '{"structured_output":{"prime":"yes"}}'
fi
```

**`bin/fake-agent`**

```sh
#!/bin/sh
ravel end-session -- "$1"
```

**Command**

```console
$ mkdir -p home tmp && chmod +x bin/*
$ mkdir -p home/.config/ravel && cp settings.json home/.config/ravel/settings.json
$ env -i HOME="$PWD/home" TMPDIR="$PWD/tmp" PATH="$PWD/bin:$PATH" ravel start-session --config config.rhai --kind question --prompt "hello" > result && cat call.args && cat call.prompt && printf '\n' && cat result
```

**Standard output, without a final newline**

```text
-p
--model
haiku
--tools

--no-session-persistence
--output-format
json
--json-schema
{"additionalProperties":false,"properties":{"prime":{"enum":["yes","no"],"type":"string"}},"required":["prime"],"type":"object"}
Is 17 a prime number? Answer with the JSON object only.
prime
```

**Exit status**

```text
0
```

**Command**

```console
$ touch invalid-answer
$ env -i HOME="$PWD/home" TMPDIR="$PWD/tmp" PATH="$PWD/bin:$PATH" ravel start-session --config config.rhai --kind question --prompt "hello"
```

**Standard output**

```text
```

**Standard error includes**

```text
config_refused
```

**Exit status**

```text
3
```

Follow the first command block from the script to the result:

| Order | Who acts | What happens in this example |
|---|---|---|
| 1 | The configuration script | Calls `ravel::run_harness` for the entry `claude`, with the arguments in the table above and the question on `stdin` |
| 2 | The fake `claude` | Writes its arguments to `call.args` and its standard input to `call.prompt`. Then it prints `{"structured_output":{"prime":"yes"}}`. |
| 3 | The Ravel CLI | Gives the script a map with `status: "exited"`, `exitCode: 0` and that line in `stdout` |
| 4 | The configuration script | Parses `stdout`, checks `structured_output` against the schema and selects `fake-agent` with the argument `prime` |
| 5 | `fake-agent` | Sends `prime` with `end-session`. After cleanup, `prime` becomes the result of `ravel start-session`. |

The first command block then prints `call.args`, `call.prompt` and the result. Thus, the
output shows each argument that a real Claude Code would receive. In the
second command, the fake answers `perhaps`. The schema permits only `yes` or
`no`, so the script refuses.

`type_of` reports the Rhai type name.
The map check and the `contains` test run before the read of `structured_output`.
If either check fails, the script refuses.
The schema rejects `perhaps`, and the script returns its own refusal.

A different script could choose a fixed fallback after an unusable answer.
It still cannot catch an exhausted
[evaluation budget](02-actors-and-words.md#evaluation-and-supervision).
An evaluation budget is a limit that you set in the settings for one
evaluation, such as the number of harness runs in `budgets.harnessRuns`.

The shipped Rhai example `llm.rhai` asks Claude Code to classify the caller's prompt. It
gives `request.originalPrompt` to the classifier.
It limits the answer to keys from the route table of `static.rhai`.
After an unusable answer, it uses the caller's kind instead.
It imports `static.rhai`, so both files must be present.

## Ask a model through Codex

This Rhai transition example tests a direct call through Codex. The
script asks for structured output, reads the answer from standard output and
checks it with the same schema.

One difference matters.
Codex accepts its structured-output schema as a file path, not as text.
Keep that file where the run can read it.
The script cannot write the schema file itself.
The example places it in the caller's working directory and reads the same
file with `ravel::read_json`.

The example uses the arguments of an earlier test with Codex CLI
0.164.0. The author checked the flags against the help of 0.172.0
on 2026-12-19.
The final message on standard output is the JSON answer.
This recipe does not use `--json`, which selects JSON Lines events instead.

| Argument | Purpose |
|---|---|
| `exec` | Run noninteractively. |
| `--ephemeral` | Do not retain the session in local history. |
| `--skip-git-repo-check` | Permit the call outside a Git repository. |
| `--sandbox read-only` | Select the harness's read-only sandbox. |
| `-c 'model_reasoning_effort="low"'` | Set the effort for this call. |
| `--output-schema PATH` | Read the answer schema from a file. |
| `-` | Read the prompt from standard input. |

The next example is `codex-question`, in `~/ravel-chapter-4/codex-question`
with a `bin` subdirectory. It has the shape of `claude-question`, with two
differences:

- `settings.json` names the harness entry `codex`, and `bin/codex` is a fake
  Codex in place of `bin/claude`.
- A fifth file, `answer-schema.json`, holds the schema of the answer. The
  configuration script reads it, and the fake Codex receives its path.

The second command block makes an empty file, `failed-call`, with `touch`.
That file makes the fake Codex fail. In the output of the first block,
`<scratch>/work` stands for the example's directory. In your shell, the line
shows the absolute path of your `codex-question` directory.

Complete example for the Rhai transition. Ask through a fake Codex,
check the schema and inspect every argument.

**`settings.json`**

```json
{"harnesses":{"codex":{"program":"./bin/codex"}},"budgets":{"harnessRuns":1},"skills":{"schemaVersion":1,"sources":[]}}
```

**`answer-schema.json`**

```json
{"type":"object","properties":{"prime":{"type":"string","enum":["yes","no"]}},"required":["prime"],"additionalProperties":false}
```

**`config.rhai`**

```rhai
export const SCHEMA_VERSION = 4;
export const VERSION = "codex-question-1";

fn refuse() {
    #{ status: "refused", code: "no_answer", message: "The call gave no valid answer.",
       remedy: "Check the harness and its output." }
}

fn select(request, context) {
    let schema = ravel::read_json("answer-schema.json").value;
    let run = ravel::run_harness(#{
        harness: "codex",
        args: ["exec", "--ephemeral", "--skip-git-repo-check", "--sandbox", "read-only",
               "-c", "model_reasoning_effort=\"low\"", "--output-schema",
               ravel::path_resolve(request.cwd, "answer-schema.json"), "-"],
        stdin: "Is 17 a prime number? Answer with the JSON object only.",
        timeoutMs: 20000,
    });
    if run.status != "exited" || run.exitCode != 0 { return refuse(); }
    let answer = ();
    try { answer = ravel::json_check(ravel::json_parse(run.stdout), schema); }
    catch (error) { return refuse(); }
    let result = if answer.prime == "yes" { "prime" } else { "not-prime" };
    #{ status: "selected", program: "fake-agent", args: [result],
       provider: "example", model: "fake", effort: "low", reason: "checked model answer" }
}
```

**`bin/codex`**

```sh
#!/bin/sh
printf '%s\n' "$@" > call.args
cat > call.prompt
if test -f failed-call; then
    printf '%s\n' 'The fake call failed.' >&2
    exit 1
fi
printf '%s\n' '{"prime":"yes"}'
```

**`bin/fake-agent`**

```sh
#!/bin/sh
ravel end-session -- "$1"
```

**Command**

```console
$ mkdir -p home tmp && chmod +x bin/*
$ mkdir -p home/.config/ravel && cp settings.json home/.config/ravel/settings.json
$ env -i HOME="$PWD/home" TMPDIR="$PWD/tmp" PATH="$PWD/bin:$PATH" ravel start-session --config config.rhai --kind question --prompt "hello" > result && cat call.args && cat call.prompt && printf '\n' && cat result
```

**Standard output, without a final newline**

```text
exec
--ephemeral
--skip-git-repo-check
--sandbox
read-only
-c
model_reasoning_effort="low"
--output-schema
<scratch>/work/answer-schema.json
-
Is 17 a prime number? Answer with the JSON object only.
prime
```

**Exit status**

```text
0
```

**Command**

```console
$ touch failed-call
$ env -i HOME="$PWD/home" TMPDIR="$PWD/tmp" PATH="$PWD/bin:$PATH" ravel start-session --config config.rhai --kind question --prompt "hello"
```

**Standard output**

```text
```

**Standard error includes**

```text
config_refused
```

**Exit status**

```text
3
```

In the first command block, the fake `codex` printed `{"prime":"yes"}`. The script
checked that answer against the schema from `answer-schema.json`, and
`fake-agent` sent `prime` as the result. The output also shows the full path of
the schema file. The script made that path from `request.cwd`, so Codex can
find the file when the caller runs the example from its directory.

In the second command block, the fake failed.
The failed run returns `status: "exited"` and `exitCode: 1` to the script.
The script then refuses. Ravel itself assigns no meaning to the harness's text.
A retry would need another run in the budget and time before the whole deadline.

The fake examples prove the arguments, prompt placement and the checks of each answer.
They do not prove that a real harness accepts the arguments. Two opt-in tasks
in a Ravel checkout check the flags and schema with real calls.
They use Lua with a 240,000 ms evaluation limit. They do not repeat
the Rhai examples with their shorter limits.

| Task | What it proves | What it needs |
|---|---|---|
| `task harness:smoke:claude` | The Claude Code recipe, with a real call | An installed Claude Code with the owner's sign-in. Task and the Rust toolchain, because the task builds Ravel from the checkout. The call spends subscription usage. |
| `task harness:smoke:codex` | The Codex recipe, with a real call | An installed Codex with the owner's sign-in. Task and the Rust toolchain, because the task builds Ravel from the checkout. The call spends subscription usage. |

These tasks run from `launcher/` in the checkout. Use them only if you intend to spend account usage.
[Chapter 10, “Prepare a checkout”](10-develop-ravel.md#prepare-a-checkout),
gives the tools that a checkout needs.

Those tasks use a temporary home with its own configuration. The home holds
one link to your real home: the sign-in store of the harness.

| Harness | The one link to your real home |
|---|---|
| Claude Code on macOS | `Library/Keychains` |
| Claude Code on Linux | `.claude/.credentials.json` |
| Codex | `.codex/auth.json`. The task sets `CODEX_HOME` to the temporary `.codex`. |

The tasks do not need edits to your own settings.

A Claude Code task stops before it runs Claude Code if your environment holds
`CLAUDE_CONFIG_DIR`, `CLAUDE_SECURESTORAGE_CONFIG_DIR` or one of the three
`CLAUDE_CODE_PLUGIN_*` location variables. A Codex task stops if `CODEX_HOME`
is empty or names a path in your real home. Run the task again without that variable.

The harness manages its own sign-in.
See the [Claude Code setup documentation](https://code.claude.com/docs/en/setup)
and [Codex authentication documentation](https://developers.openai.com/codex/auth/)
for account setup. This chapter assumes an installed, signed-in harness for real calls.
Ravel reports no token usage. Its notice lists run metadata, not the prompt or answer.
A script that copies an answer into diagnostics or delivered selection context exposes it there.

## Select Claude Code or Codex for the caller's work

This Rhai transition example tests the final launch.
The harness runs above answer a question for the configuration script.
Usually, you also want a harness to do the caller's work, such as the review
of chapter 1. Then the harness is the managed process: the program that Ravel
launches and supervises for the session. An interactive harness waits for more
input when its LLM completes the task. Thus, the caller's prompt tells the LLM
to run `ravel end-session RESULT`, and that command ends the session.

A final interactive harness is the managed process, not a harness run.
Select its `program` and `args` directly.
This Rhai selection needs no `harnesses` entry or harness-run budget.

The caller's prompt gives the complete task. In the review of chapter 1, the
prompt named the two files to review. It gave two permitted results,
`approved` and `changes-needed`, and the condition for each result. It told
the LLM to send the result with `ravel end-session`. The orchestrator then
acted on each result.

These values are the caller's convention. Ravel assigns
them no meaning, and it returns the value unchanged after cleanup.

Your script passes `request.prompt` to the harness. With skill delivery
enabled, that field also holds discovery instructions before the caller's
unchanged text. `request.originalPrompt` always holds only the caller's text.
Ravel does not add the instruction to end the session.

How does `ravel end-session` find the session? Ravel puts the path of the
session's result file in the `RAVEL_EXIT_FILE` environment variable of the
harness. The harness runs each command of the LLM in a child process, for
example a shell. Each child inherits `RAVEL_EXIT_FILE` from its parent unless
the parent changes it. Thus, `ravel end-session` finds the path in its own
environment.
[Chapter 1, “How `end-session` finds its session”](01-what-ravel-is-for.md#how-end-session-finds-its-session),
shows the paths of a real nested run.

Follow the review with a real Claude Code, from the script's choice to the result:

| Order | Who acts | What happens in the review |
|---|---|---|
| 1 | The configuration script | Selects `claude` with the caller's prompt as its last argument |
| 2 | The Ravel CLI | Writes the routing notice, puts the path of the result file in `RAVEL_EXIT_FILE` and launches `claude` |
| 3 | The LLM in Claude Code | Reviews the two files, finds a problem and writes `review-notes.md`. Then it asks Claude Code to run `ravel end-session changes-needed`. |
| 4 | `ravel end-session` | Finds the path in `RAVEL_EXIT_FILE`, writes `changes-needed` there and asks Ravel to end the session |
| 5 | The Ravel CLI | Stops Claude Code and the rest of its process group, then completes cleanup |
| 6 | The Ravel CLI | Writes `changes-needed` unchanged on standard output. It is the result of `ravel start-session`. |
| 7 | The orchestrator | Reads `review-notes.md`, then requests a session of the kind `fix` |

| Intended use | Action of the configuration script | How it completes |
|---|---|---|
| Ask a question before the script selects a program | Call `ravel::run_harness` with noninteractive arguments. | Read its output, status or run result. |
| Run an interactive LLM session | Return a selected map for the harness. | A program in the session runs `end-session`. |

The noninteractive recipes above are for the first row.
The author checked the interactive flags against the help of
Claude Code 2.1.322 and Codex CLI 0.172.0 on 2026-12-19.
Both routes use the harness's configured model default.
Only the Claude Code route sets an explicit effort.

`--` separates the prompt from options, even when its first character is `-`.
Codex's `--no-daemon` makes Codex run without its shared background server.
Ravel supervises the selected process group. A process that leaves that group
is outside its cleanup.

The next example is `interactive-routes`, in
`~/ravel-chapter-4/interactive-routes` with a `bin` subdirectory. It has four
files: `settings.json`, `config.rhai`, a fake Claude Code at `bin/claude` and a fake Codex at
`bin/codex`. The script names each fake by its relative path.
If a fake is absent, Ravel does not look for a real harness on `PATH`. Each fake sends all its arguments as the result, one per line, each in
`<` and `>`.

The first command block is a `for` loop over two kinds, `claude-demo` and
`codex-demo`. Type it as one command over five lines. Your shell shows a
continuation prompt for the second to fifth lines. The second block asks with
the kind `other`.

Complete example for the Rhai transition. Pass an instruction to end the session to two fake interactive
harnesses.

**`settings.json`**

```json
{"skills":{"schemaVersion":1,"sources":[]}}
```

**`config.rhai`**

```rhai
export const SCHEMA_VERSION = 4;
export const VERSION = "interactive-1";

fn select(request, context) {
    let program = "";
    let args = [];
    let effort = "configured-default";
    if request.kind == "claude-demo" {
        program = "./bin/claude";
        effort = "medium";
        args = ["--effort", effort, "--", request.prompt];
    } else if request.kind == "codex-demo" {
        program = "./bin/codex";
        args = ["--no-daemon", "--no-alt-screen", "--sandbox", "workspace-write",
                "--ask-for-approval", "on-request", "--", request.prompt];
    } else {
        return #{ status: "refused", code: "unsupported_kind",
                  message: "No interactive route matches this kind.",
                  remedy: "Use claude-demo or codex-demo." };
    }
    #{ status: "selected", program: program, args: args,
       provider: "agent-configured", model: "configured-default",
       effort: effort, reason: "attended harness route" }
}
```

**`bin/claude`**

```sh
#!/bin/sh
set -eu
result=$(printf '<%s>\n' "$@")
ravel end-session -- "$result"
```

**`bin/codex`**

```sh
#!/bin/sh
set -eu
result=$(printf '<%s>\n' "$@")
ravel end-session -- "$result"
```

**Command**

```console
$ mkdir -p home/.config/ravel tmp && chmod +x bin/*
$ cp settings.json home/.config/ravel/settings.json
$ (for kind in claude-demo codex-demo; do
    printf '%s\n' "$kind"
    env -i HOME="$PWD/home" TMPDIR="$PWD/tmp" PATH="$PWD/bin:$PATH" ravel start-session --config config.rhai --kind "$kind" --prompt 'Review the change. If it is correct, run ravel end-session approved. Otherwise, run ravel end-session changes-needed.' || exit "$?"
    printf '\n'
  done)
```

**Standard output**

```text
claude-demo
<--effort>
<medium>
<-->
<Review the change. If it is correct, run ravel end-session approved. Otherwise, run ravel end-session changes-needed.>
codex-demo
<--no-daemon>
<--no-alt-screen>
<--sandbox>
<workspace-write>
<--ask-for-approval>
<on-request>
<-->
<Review the change. If it is correct, run ravel end-session approved. Otherwise, run ravel end-session changes-needed.>
```

**Exit status**

```text
0
```

**Command**

```console
$ env -i HOME="$PWD/home" TMPDIR="$PWD/tmp" PATH="$PWD/bin:$PATH" ravel start-session --config config.rhai --kind other --prompt "hello"
```

**Standard output**

```text
```

**Standard error includes**

```text
config_refused
```

**Exit status**

```text
3
```

The fakes return their arguments. They do not act on the prompt.
This check establishes prompt delivery, not whether an LLM obeys the instruction.
Real interactive harnesses need a foreground terminal.
Ravel can lend that terminal to the managed process and recover it afterwards.

The harness needs permission to run `ravel` and write its inherited result path.
Keep `ravel` on its `PATH`, or name the installed absolute path in the caller's prompt.
The harness's sandbox and approvals must permit these actions, and the
operating system's file permissions must allow the result write.
A natural exit without `end-session`, even exit status 0, returns no result to the caller.

## Copy a configuration script and its files

The installation includes scripts that you can copy and edit.
Look in `$(brew --prefix ravel)/share/ravel/examples/` for a
Homebrew installation. In a checkout, use `launcher/crates/ravel/examples/`.

| Lua file | What to change for your own test |
|---|---|
| `static.lua` | Replace `my-agent-wrapper` with your fake. Check the model and effort arguments for each kind. |
| `sample.lua` | Copy `static.lua` beside it. Try `default` and `careful` in `.ravel-choice` in the caller's directory. The careful choice sets high effort and replaces the arguments. |
| `llm.lua` | Copy `static.lua` beside it. Listed kinds use their routes directly. For another kind, provide a fake `claude` entry with the `claude-code` adapter and a budget of one run. |

How does `static.lua` keep the label and the command consistent?
The same local value supplies the model option and the model label.
The function argument supplies the effort in both places.

Excerpt from `crates/ravel/examples/static.lua`. The helper returns
one command route.

```lua
local function agent(effort)
  local model = "your-model"
  return {
    program = "my-agent-wrapper",
    args = { "--model", model, "--effort", effort, ravel.prompt },
    provider = "your-provider",
    model = model,
    effort = effort,
  }
end
```

Excerpt from `crates/ravel/examples/static.lua`. The entry calls
the helper once for each kind when Ravel loads the file.

```lua
return {
  contract = 1,
  version = "ravel/examples/static 1",
  kinds = {
    question = agent("low"),
    bugfix = agent("medium"),
    feature = agent("high"),
    migration = agent("xhigh"),
    architecture = agent("xhigh"),
  },
}
```

For example, `agent("medium")` builds the route for `bugfix`.
You can replace the kinds and efforts with your own. An unlisted
kind gives `kind_not_routed` because this file has no `otherwise`.

In `llm.lua`, a failed choice can take the `feature` route.
With the default budget of zero, even a successful launch can
therefore have no model decision run. Check the JSON notice.
The Rhai files `static.rhai`, `sample.rhai` and `llm.rhai` serve
the earlier interface, which Ravel 2.x keeps for the transition. The two latter files need `static.rhai`.
Their choices can differ from the Lua examples.

Copy modules with their entry. Preserve the paths for `require`.
Check paths for data files from each caller's working directory.
Move only the settings entries and grants the new script needs.

## Review your configuration script before real use

Start with the command that your caller will use. Keep the private
home and fake programs until you can explain each outcome.

| Test | What to check |
|---|---|
| Each kind and an unknown kind | The expected route or a refusal with a useful remedy |
| Empty arguments, spaces and an initial dash | The fake receives each argument intact, with the prompt where you intended |
| Absent and malformed inputs | The script distinguishes a default from a refusal and a bound breach |
| The skill selection | Check each applied rule, each available guide and each bare name. Test missing skills too. |
| A harness route | Check the executable, service and effort. Then check the risks to each hook, delegate and later turn. |
| A model decision | The adviser gets the intended data. A failed choice takes only the fallback you chose or refuses. |
| The final session | The caller supplies instructions to end the session. The caller reads the result only after a successful exit. |

For a real harness, check the account, tool permissions and any
limitations before you spend usage. [Chapter 5, “Run sessions”](05-running-sessions.md),
shows how to run a session and interpret the outcome.
