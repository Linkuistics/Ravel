# Run sessions

Chapter 1 followed one code review. An orchestrator, a program that runs LLM
work as steps of its own work, wanted an LLM to review the last commit. It
wrote a prompt file, `review-prompt.txt`. The prompt told the LLM to run
`ravel end-session approved` if it found no problem. If it found a problem,
the LLM wrote `review-notes.md` and ran `ravel end-session changes-needed`.
Then the orchestrator ran this command:

Fragment: the request of chapter 1's review. This block omits the code of the
orchestrator that runs the command.

```sh
ravel start-session --kind review --prompt-file review-prompt.txt
```

The LLM found a problem. Ravel wrote `changes-needed` on standard output, and
`ravel start-session` exited with status 0. Then the orchestrator read
`review-notes.md` and requested a session of the kind `fix`.

Now you want to write the orchestrator's side of that review, or of your own
work. What does your program give to Ravel? What does each output and each
exit status mean, and what does your program do next? This chapter answers
these questions with the review and with other real examples.

The chapter also shows how to read the routing notice. That notice tells the
caller which provider, model and effort the configuration script chose. The
provider is the owner's label for the origin of the model. The
chapter also shows how to run a session inside another session. Then it states what the managed process receives from Ravel.

First, learn the words that this chapter uses on every page. The owner's
configuration has two parts, the configuration script and the settings. The
last column connects each word to the review:

| Word | What it names | In the review |
|---|---|---|
| [Session](02-actors-and-words.md#caller-and-owner) | One run of `ravel start-session`, from the request to the result | The review |
| [Caller](02-actors-and-words.md#caller-and-owner) | The person or program that runs that command. The caller gives a prompt and a kind. | The orchestrator |
| [Kind](02-actors-and-words.md#caller-and-owner) | A short token that names the sort of work | `review` |
| [Owner](02-actors-and-words.md#caller-and-owner) | The person who controls the configuration of Ravel for the account. The owner can be you. | The person who chose a harness for `review` |
| [Configuration script](02-actors-and-words.md#caller-and-owner) | A file of Lua code that chooses a program and skills or refuses the request. Ravel also reads Rhai during the 2.x transition. | The script that selected the harness for `review` |
| [Settings](02-actors-and-words.md#caller-and-owner) | The values in the JSON file `settings.json`, such as limits and the harnesses that the script can run | The default values |
| [Managed process](02-actors-and-words.md#the-managed-process-and-its-result) | The program that the configuration script selected. It is usually a [harness](02-actors-and-words.md#the-managed-process-and-its-result), such as Claude Code or Codex, the program in which an LLM works on the prompt. Ravel launches it and supervises it. | Claude Code, or a fake agent in the book's run |
| [Result](02-actors-and-words.md#the-managed-process-and-its-result) | The text that a program in the session sends with `ravel end-session`. Ravel does not interpret it. Thus, the book calls it an opaque result. | `changes-needed` |
| [Ravel CLI](02-actors-and-words.md#evaluation-and-supervision) | The `ravel` command-line program. It starts a separate process that evaluates the configuration script. Then it launches the selected program and returns the result. | The program that ran the review and returned `changes-needed` <!-- tc: depart synonym-rotation because start names the creation of the worker, while launch names the creation of the managed process --> |

<!-- tc: depart synonym-rotation because launch names process creation, while start also names the beginning of output -->
What happens between your command and your result? The table restates the
order from
[chapter 1, “From a request to a result”](01-what-ravel-is-for.md#from-a-request-to-a-result).
The column “In the review” gives the values of each row in the review. These
values come from chapter 1's real run, in which a fake agent stood in for the
harness. Each section of this chapter adds detail to one or more rows. Read
the sections in order, or go to the row that you need:

| Order | Who acts | What happens | In the review | Section that teaches it |
|---|---|---|---|---|
| 1 | The caller | Runs `ravel start-session` with a kind, a prompt and optional caller data | `--kind review --prompt-file review-prompt.txt` | [Supply the prompt and caller data](#supply-the-prompt-and-caller-data) |
| 2 | The configuration script | Selects a program and its arguments, or refuses the request | Selects the harness for the kind `review` | [Chapter 4](04-write-a-configuration-script.md#select-a-command-or-refuse) |
| 3 | The Ravel CLI | Writes the text routing notice on the caller's standard error. With `--json`, the notice follows the supervision attempt. | `ravel: starting provider local, model fake, effort low for kind "review"` | [Read notices separately from results](#read-notices-separately-from-results) |
| 4 | The Ravel CLI | Launches the selected program and supervises it | Launches the harness in a new process group | [Know what the managed process receives](#know-what-the-managed-process-receives) |
| 5 | The selected program | Does its work, which can include a nested session, and sends a result with `ravel end-session` | Writes `review-notes.md` and sends `changes-needed` | [Keep nested sessions separate](#keep-nested-sessions-separate) |
| 6 | The Ravel CLI | Stops the program and its process group, completes cleanup, writes the result on standard output and exits with a status | Writes `changes-needed` and exits with status 0 | [Accept a result only after success](#accept-a-result-only-after-success) and [Interpret the exit status](#interpret-the-exit-status) |

A cancellation can stop the session at any row from 2 to 6.
[Cancel during selection or supervision](#cancel-during-selection-or-supervision)
explains what you receive then. Did you come here for an exit code? Go to the
[status table](#interpret-the-exit-status). It gives each normal status of the
Ravel CLI and the three cancellation signals that Ravel handles, with an action
for each.

## Run the examples of this chapter

Each example uses a private home with its own `settings.json`.
The setting `"defaults": false` excludes the installed
[skill sources](04-write-a-configuration-script.md#select-skills-by-identifier),
the directories of skill guidance that packages install.
Use a directory without a `.ravel` directory here or in any parent.
Even with `--config`, Ravel checks for [project skills](04-write-a-configuration-script.md#decide-which-projects-you-trust).
If Ravel finds a `.ravel` directory that the settings do not trust, the command stops.

Every complete example in this chapter uses fake programs. A **fake agent** is
a small shell script that stands where a harness stands. Most fake agents run
`ravel end-session` themselves, as an LLM in a harness does when the prompt
tells it to. Ravel evaluates the real configuration script of each example.
No example needs an agent account or a model service.

<!-- tc: depart synonym-rotation because a version check compares output, while confirmation establishes completed cleanup -->
First, follow chapter 3 to
[install Ravel and check its version](03-a-complete-session.md#install-ravel-and-check-its-version).
You need the installed `ravel` and a shell.

Each example has a name and a directory of its own. Put these directories in
one workspace directory, `~/ravel-chapter-5`, in your home directory. Why a
new directory for each example? Several examples use the same file names,
such as `config.lua` and `bin/review-agent`, with different contents. Some
commands also write files, such as `result.txt` and `review-notes.md`. A file
from one example must not change the result of another example.

The chapter has eight examples. Each row names the example, its directory
under `~/ravel-chapter-5` and its task files. Each example also needs `settings.json`.

| Example | Section | What the example shows | Files that you save |
|---|---|---|---|
| `prompt-and-data` | [Supply the prompt and caller data](#supply-the-prompt-and-caller-data) | The prompt and the caller data that the configuration script receives | `config.lua`, `bin/echo-prompt`, `prompt.txt` and `caller-context.json` |
| `before-review` | [Check a route before launch](#check-a-route-before-launch) | An account check, a preview and a launch | `config.lua` and `bin/codex` |
| `outcomes` | [Accept a result only after success](#accept-a-result-only-after-success) | A sent result, an empty result and a natural exit without a result | `config.lua` and `bin/outcome` |
| `review-caller` | [Accept a result only after success](#accept-a-result-only-after-success) | An orchestrator script that acts on the result of the review | `config.lua`, `bin/review-agent`, `bin/fix-agent`, `review-prompt.txt` and `orchestrator.sh` |
| `nested` | [Keep nested sessions separate](#keep-nested-sessions-separate) | A session inside the managed process of another session | `config.lua`, `bin/inner` and `bin/outer` |
| `notices` | [Read notices separately from results](#read-notices-separately-from-results) | The text routing notice, the JSON routing notice and a refusal | `config.lua`, `bin/review-agent` and `review-prompt.txt` |
| `cancel-selection` | [Cancel during selection or supervision](#cancel-during-selection-or-supervision) | A cancellation while the configuration script waits for a harness run | `config.lua` and `bin/cancel-selection` |
| `cancel-session` | [Cancel during selection or supervision](#cancel-during-selection-or-supervision) | A cancellation after the managed process sent a result | `config.lua` and `bin/cancel-after-result` |

Do these steps for each example, in a shell where `ravel --version` succeeds:

1. Make the example directory and the subdirectories of its files.
2. `cd` into the example directory. The text before each example gives
   the commands for steps 1 and 2.
3. Save the files of the complete example at their labelled paths. Each label
   is a path in the example directory.
4. Run each line of one command block, without its first `$ `. The `$ `
   stands for the prompt of your shell.
5. Run `echo "$?"` immediately after the last line of each command block to
   see its exit status.
6. Compare the output and the status with the example before you continue to the next block.

Some lines in the command blocks end in `|| exit "$?"`. The example check
runs each block as one script, and this part stops the script at a failed
line. When you type such a line in an interactive shell, omit this part.
Otherwise a failed line closes your shell before `echo "$?"` can run.

The first example, `prompt-and-data`, shows each step in full. A tree shows
its paths, and a table says who makes each path and why. After its complete
command, a second table explains each part of that command. Each later example
has a paragraph that names its directory and says how it is different from
`prompt-and-data`.

Each example labels its output:

| Label | What it means |
|---|---|
| “Standard error includes” | Standard error contains those lines. It can also contain other lines, such as reports of cleanup operations. |
| “without a final newline” | Ravel added no newline after the result. Thus, the next prompt of your shell can appear on the same line as the result. |

The book checker runs the same files and commands with the built Ravel CLI.
For each example, it makes a new directory, saves the labelled files and makes
the files in `bin` executable. Then it runs the command blocks in order and
compares each output with the output that the book shows. You do the
preparation by hand, in the steps above.

## Supply the prompt and caller data

What does the selected program receive, and how can you give the
configuration script more facts about the task? You may want the LLM to
receive your instructions exactly as you wrote them. You may also want the
configuration script to choose a program from facts such as a profile name or
a task file. This section shows the inputs of `start-session` that do these
things.

First, look at the prompt. The orchestrator of the review wrote this file
before it ran `start-session`:

Fragment: the prompt file `review-prompt.txt` of chapter 1's review. This
block omits the other files and the command of the review. The
orchestrator writes this file. Ravel reads its text and gives it unchanged to
the configuration script. Ravel does not interpret the text.

```text
Review the changes to src/parse.rs and tests/parse.rs in the last commit.
Check that the code is correct and that the tests cover each change.

When the review is complete, end this session with one command:
- If you found no problem, run: ravel end-session approved
- If you found a problem, write your findings to review-notes.md.
  Then run: ravel end-session changes-needed
```

Your prompt has the same four parts as this one:

| Part of the prompt | In the review | Why your prompt needs it |
|---|---|---|
| The work | Review two named files | Tells the LLM what to do |
| The permitted results | `approved` and `changes-needed` | Gives the only values that your program expects |
| The condition for each result | No problem, or a problem with notes in `review-notes.md` | Tells the LLM which value to send |
| The command to end the session | `ravel end-session RESULT` | Tells the LLM how to end the session and send the value |

Ravel adds no instructions to end the session. An interactive harness does
not exit when its LLM completes the task. It waits for more input. Thus, your
prompt tells the LLM to run `ravel end-session RESULT` when the task is
complete. `RESULT` is a placeholder for the text to send.

The values and their meanings are your convention. Ravel gives them no
meaning.

Pass exactly one of `--prompt TEXT` and `--prompt-file PATH`. Ravel gives the
text to the configuration script unchanged in `request.originalPrompt`, also
when it is empty or ends with newlines. The book calls this text the
[original prompt](01-what-ravel-is-for.md#the-caller-asks-for-a-session).
A Lua configuration script receives the original prompt before
Ravel adds any skill instructions. Only a Rhai script also receives
`request.prompt`, with discovery instructions when applicable.

Ravel never reads a prompt from its standard input. A
prompt is UTF-8, contains no NUL and has a maximum size of 1 MiB. Ravel does
not truncate input that is not valid, but stops the invocation with status 2.

| Input | When to use it | What Ravel reads |
|---|---|---|
| `--prompt TEXT` | A short prompt that you write in the command | The argument, as the shell gives it to Ravel |
| `--prompt-file PATH` | A prompt whose exact text is important, for example with trailing newlines | The file, relative to the caller's working directory |

The argument limits of the operating system can be smaller than 1 MiB. These
limits also apply when the configuration script puts a prompt from a file into
the arguments of the selected program.

Why is a file safer for exact text? Shell command substitution removes
trailing newlines. Thus, `--prompt "$(cat prompt.txt)"` can change the text
before Ravel receives it. `--prompt-file prompt.txt` reads the file directly.
With skill delivery disabled, Ravel changes no text before the configuration
script receives it. Then the script makes the arguments of the selected
command and decides how to give the prompt to that program.

The [kind](02-actors-and-words.md#caller-and-owner) is a required caller
token that is not empty. Ravel has no catalogue of kinds and does not get a
kind from a file name. A configuration script can select a program for
`review`, refuse it or treat it as any other kind. The caller and the owner
agree on these tokens.

<!-- tc: depart synonym-rotation because the sentence keeps the owner's word "modify" from finding F3 -->
The caller can also use the kind to extend or modify the prompt. For example,
if the harness supports skills, the caller can add a line to the prompt for
the kind `review`. That line tells the LLM which skill to load. The
configuration script can also put text before the prompt for a kind. Ravel
gives neither the kind nor the prompt a meaning.

These inputs give data to the configuration script. They do not tell Ravel to
read a task or to give the task a meaning:

| Input | What the configuration script receives |
|---|---|
| `--param profile=careful` | `request.params.profile` with the string `careful`. Each name is not empty, contains no `=` and occurs one time. The value can be empty or contain more `=` characters. The limit for all names and values together is 65,536 UTF-8 bytes. |
| `--task-file tasks/check.md` | An absolute UTF-8 `request.taskFile`. Ravel makes it from the given path and the caller's working directory. Ravel does not read that file, and the file does not have to exist. Ravel gets no kind or identity from it. |
| `--task-id example-17` | An opaque `request.taskId`. It is UTF-8, is not empty and has a maximum of 1,024 bytes. Ravel does not search for a stored task. |
| `--context caller-context.json` | A JSON document of facts about the task, which Ravel measures and validates. If the configuration script has no loader, the document becomes the second argument to the route function. A loader can make a different document for the script. The compact JSON text of the document that the route function receives has a maximum of 262,144 bytes by default. The owner's `contextBytes` setting or `--context-bytes` changes that limit. <!-- tc: depart synonym-rotation because validation enforces a data shape, while confirmation establishes cleanup --> |

That last document is
[selection context](02-actors-and-words.md#three-different-types-of-information),
which is data that the configuration script uses to make its choice. The
complete example below shows a context document with its required
`schemaVersion` field.
[Chapter 6, “`--context PATH`”](06-reference.md#--context-path), gives the
fields and their values. The book uses the word “context” for three different
things, and it always names which one:

| Name | What it is | Who uses it |
|---|---|---|
| Selection context | The JSON document from `--context`, or the document that the `load_context` function of the configuration script makes | The configuration script, to make its choice |
| [Session-result context](02-actors-and-words.md#three-different-types-of-information) | The path of the result file, which Ravel puts in the `RAVEL_EXIT_FILE` environment variable of the program that it launches | `ravel end-session`, to send the result |
| Working directory, `cwd` | The current directory of the caller | The selected program, which runs there |

Chapter 4 teaches
[selection context and loaders](04-write-a-configuration-script.md#supply-selection-context)
and how to
[set bounds and environment grants in the settings](04-write-a-configuration-script.md#set-bounds-and-environment-grants-in-the-settings).

Ravel does not run your configuration script in the Ravel CLI's own process.
It launches a second copy of the `ravel` executable as a child process. That
child is the
[configuration worker](02-actors-and-words.md#evaluation-and-supervision). The worker
evaluates the configuration script and sends its choice or its refusal to
its parent. Chapter 1 gives three reasons for a separate process:

- **The deadline.** At the deadline, the parent ends evaluation and can
  signal the worker. A kernel stall can delay the worker's exit.
- **Requests from the script.** The worker only computes. When the script
  reads a file or runs a harness, the worker asks the parent, and the parent
  does the work.
- **Isolation of a failure.** If the script exhausts the memory of the worker
  or overflows its stack, only the worker stops. The parent reports the
  failure and launches no program.

The worker ends before Ravel launches the selected program. Ravel waits until the
worker exits and collects its exit status. Only then does Ravel launch the
managed process.

The request of the script in the second reason uses a
[host capability](02-actors-and-words.md#evaluation-and-supervision), a
`ravel.` function such as `ravel.read_text` or `ravel.run_harness`. Each such
request is a **host call**.

How long can evaluation take? The evaluation deadline defaults to 30 seconds
and covers every host call. A
[harness run](02-actors-and-words.md#evaluation-and-supervision) is one run
of a harness that the configuration script requests during evaluation. An
[LLM call](02-actors-and-words.md#evaluation-and-supervision) is a
harness run that asks a model a question. It uses that same deadline.

The owner can set `timeoutMs` in the settings. For one invocation, the
caller's `--timeout-ms` replaces that value. The permitted range is 1,000–600,000 ms.
This bound applies to the evaluation of the configuration script, not to the
time that the managed process works.

The owner also sets `budgets.harnessRuns`, from 0 to 16, in the settings. This
[evaluation budget](02-actors-and-words.md#evaluation-and-supervision)
limits the number of harness runs in one evaluation. Its default is 0, and
callers have no flag that raises it.

The selected program runs in the caller's working directory. The form of its
program path sets the base that Ravel uses to find the program:

| Selected program | Resolution base |
|---|---|
| Absolute path | The path itself |
| Relative path that contains `/` | The caller's working directory |
| Bare program name | The caller's `PATH` |

Ravel gives the argument strings directly to the program, without shell word
splitting or expansion.

How does the managed process get its environment? A child process gets a copy
of the environment of its parent. Thus, the managed process gets the
environment of the Ravel CLI, which is the caller's environment. Ravel makes
these changes to that copy before the launch:

- It removes `RAVEL_RUN_ID`, `RAVEL_STATE_DIR`, `HARNESS_DISPATCH_EXIT_FILE`,
  `HARNESS_DISPATCH_RUN_ID` and `HARNESS_DISPATCH_STATE_DIR`. These variables
  are controls of an enclosing session or of another launcher.
- It replaces `RAVEL_EXIT_FILE` with the path of the result file of the new
  session.
- It clears both inherited skill paths. With skills, Ravel supplies a new
  `RAVEL_SKILL_DELIVERY` for a Lua configuration script and a new
  `RAVEL_SKILL_DIRECTORIES` for a Rhai script.
  Each path identifies the guidance for this session. Neither lets a
  program end the session.
- It clears the inherited turn state, `RAVEL_TURN_STATE`. It also clears the
  inherited OpenCode settings that carry Ravel's marker `RAVEL_OPENCODE_JOB=1`.
  An adapter, Ravel's code for one supported harness, can also set variables for its
  [private files](06-reference.md#managed-process-environment).

Thus, `end-session` in the program and its children finds only the path of
the session that Ravel made for them. Put the installed `ravel` on the `PATH` of the managed
process. As an alternative, write the absolute path of `ravel` in the prompt's
instructions to end the session.

Now run these inputs yourself in the first example of this chapter,
`prompt-and-data`. Its caller gives a prompt file and each kind of caller
data. Its configuration script passes the prompt and the parameter `profile`
to a fake agent. The fake agent writes the profile, which you see on standard
error. Then it sends the prompt back as the result, so the result shows what
the agent received. When you finish the steps, the directory holds these paths:

```text
~/ravel-chapter-5/
└── prompt-and-data/
    ├── settings.json      you save it
    ├── config.lua           you save it
    ├── prompt.txt            you save it
    ├── caller-context.json   you save it
    ├── bin/                  you make it
    │   └── echo-prompt       you save it
    ├── home/                 the first command line makes it
    └── tmp/                  the first command line makes it
```

Each path has one purpose in the example:

| Path in `prompt-and-data` | Who makes it | Purpose |
|---|---|---|
| `settings.json` | You | Excludes installed skill sources. The script selects no skills. This example has no project skills. |
| `config.lua` | You | The configuration script. The option `--config config.lua` selects it. It gives the prompt and the value of `profile` to `echo-prompt`. |
| `prompt.txt` | You | The prompt, with a final newline. The option `--prompt-file prompt.txt` gives it to Ravel. |
| `caller-context.json` | You | The selection context. The option `--context caller-context.json` gives it to the configuration script, which does not use it here. |
| `bin/echo-prompt` | You | The fake agent that the configuration script selects. It writes `profile=careful`, then sends its first argument as the result. |
| `home/` | The first command line | A private home directory. The second command line copies the settings to `home/.config/ravel/settings.json`. |
| `tmp/` | The first command line | A private temporary directory. Ravel makes the result channel of the session here. |

The `start-session` command also names `tasks/check.md` with `--task-file`. You do not make
that file. Ravel gives its absolute path to the configuration script and does
not read it.

Do the six steps of
[Run the examples of this chapter](#run-the-examples-of-this-chapter). Steps 1
and 2 are this fragment.

Fragment: make the directory of `prompt-and-data` and `cd` into it. This
block omits the files, which you save next. The book checker makes its
own directory for each example and does not run this block.

```sh
mkdir -p ~/ravel-chapter-5/prompt-and-data/bin
cd ~/ravel-chapter-5/prompt-and-data
```

The `~` stands for your home directory, so these commands work from any
current directory.

Complete example: pass a prompt from a file, with its final newline, and
caller data. The configuration script uses `profile` as an argument. It does
not use the task fields or the selection context.

**`settings.json`**

```json
{"skills":{"schemaVersion":2,"defaults":false}}
```

**`config.lua`**

```lua
return {
    contract = 1, version = "prompt-demo", kinds = {},
    otherwise = function(request)
        return {
            program = "echo-prompt",
            args = { ravel.prompt, request.params.profile or "default" },
            provider = "local", model = "fake", effort = "none",
            reason = "Show the caller's prompt unchanged",
        }
    end,
}
```

**`bin/echo-prompt`**

```sh
#!/bin/sh
set -eu
printf 'profile=%s\n' "$2"
ravel end-session -- "$1"
```

**`prompt.txt`**

```text
Review the public behaviour.
When you finish, send the agreed result.
```

**`caller-context.json`**

```json
{"schemaVersion":1,"summary":"Check the public interface."}
```

**Command**

```console
$ mkdir -p home/.config/ravel tmp && chmod +x bin/*
$ cp settings.json home/.config/ravel/settings.json
$ env -i HOME="$PWD/home" TMPDIR="$PWD/tmp" PATH="$PWD/bin:$PATH" ravel start-session --kind review --config config.lua --prompt-file prompt.txt --param profile=careful --task-file tasks/check.md --task-id example-17 --context caller-context.json
```

**Standard output**

```text
Review the public behaviour.
When you finish, send the agreed result.
```

**Standard error includes**

```text
ravel: starting provider local, model fake, effort none for kind "review"
profile=careful
```

**Exit status**

```text
0
```

The command block prepares the directories, copies the settings and runs
the session. These are its parts:

| Part of the command | What it does in `prompt-and-data` |
|---|---|
| `mkdir -p home/.config/ravel tmp` | Makes the private configuration directory and `tmp`. |
| `cp settings.json home/.config/ravel/settings.json` | Puts the example's settings where Ravel reads them. |
| `chmod +x bin/*` | Makes each file in `bin`, here only `echo-prompt`, executable |
| `env -i` | Runs the rest of the line with an empty environment. Your own variables, such as a `RAVEL_EXIT_FILE` of an enclosing session, do not enter the example. |
| `HOME="$PWD/home"` and `TMPDIR="$PWD/tmp"` | Give Ravel the private directories. Your shell expands `$PWD` before `env` runs, so each value is an absolute path. |
| `PATH="$PWD/bin:$PATH"` | Puts `bin` first on the search path. Your shell expands `$PATH` before `env -i` clears the environment, so your installed `ravel` stays on the path. |
| `ravel start-session` | Asks Ravel for one session |
| `--kind review` | Gives the caller's kind. This configuration script does not examine it, but the routing notice names it. |
| `--config config.lua` | Selects the configuration script of the example, relative to the current directory |
| `--prompt-file prompt.txt` | Gives the text of `prompt.txt`, with its final newline, as the prompt |
| `--param profile=careful` | Gives `request.params.profile` the value `careful` |
| `--task-file tasks/check.md` | Gives `request.taskFile` the absolute path of `tasks/check.md` in the example directory |
| `--task-id example-17` | Gives `request.taskId` the value `example-17` |
| `--context caller-context.json` | Gives the document in `caller-context.json` to the route function as its second argument |

The private home and the explicit `--config` keep your own settings and
configuration script out of the example.

The table follows this example from the command to the result that the caller
receives:

| Order | Who acts | What happens in this example |
|---|---|---|
| 1 | The caller | Runs `start-session` with the prompt file, one parameter, the task fields and the selection context |
| 2 | The configuration script | Selects `echo-prompt`, with the prompt and `careful` as its two arguments |
| 3 | The Ravel CLI | Writes the routing notice `ravel: starting provider local, model fake, effort none for kind "review"` on standard error |
| 4 | `echo-prompt` | Writes `profile=careful` on its standard output. Ravel sends that output to the caller's standard error. |
| 5 | `echo-prompt` | Runs `ravel end-session` with the prompt as the result |
| 6 | The Ravel CLI | Stops the program's process group, completes cleanup and writes the prompt unchanged on standard output. It exits with status 0. |

The final newline came from `prompt.txt`. Ravel added no newline. The
`printf` output of the fake agent goes to the caller's standard error, because
Ravel uses standard output only for the result. This example does not need a
`tasks/check.md` file.

### Give the agent skills

For a review, you may want every agent to ask how to undo the change.
You may also want a database guide only when the change affects data.
In Lua, the owner's configuration script **applies** the first skill and makes the second
**available**. Only the hooks of the first skill run. A
[hook](04-write-a-configuration-script.md#choose-skills-for-a-review) is an
action that a skill declares for an event, such as a question to the user.

Ravel checks the skills after the Lua worker exits. It offers the nearest
project skill for each bare name, the skill name without its namespace,
unless the script already applies that skill. It keeps copies of
the selected sources and a delivery record in the skill cache. The
delivery record is the record of the skill selection of one session.
If a selected skill is missing, Ravel stops the launch with `skill_not_found`, status 3.

The table names two types of Lua
[route](04-write-a-configuration-script.md#select-a-command-or-refuse), the
choice that a configuration script gives one kind. A harness route names a
harness entry of the settings, and its adapter makes the command line. A
command route names a program and its arguments.

| Choice of command | How the agent gets the guidance |
|---|---|
| Lua harness route | The adapter supplies the applied skills and a catalogue of the available skills through the harness. A short prompt points to the delivery record. |
| Lua command route | The script puts `ravel.prompt` in the arguments. It carries the applied skills, the catalogue and the caller's task together. If an applied skill has a hook, Ravel refuses this route. |
| Rhai during the 2.x transition | Before evaluation, Ravel copies the sources and prepares a list of directories and mandatory files. The script passes `request.prompt`. The agent reads those files first, then finds the skills. |

With an empty Lua skill selection, `ravel.prompt` gives the original
prompt. With skills, `ravel.prompt` gives the
[prepared prompt](01-what-ravel-is-for.md#the-caller-asks-for-a-session),
the text that the harness receives. Ravel keeps the original prompt intact in
it, between two lines with a fresh identifier. Ravel adds no command to end the session.
If the script passes no prompt, the agent needs another way to get the task.

Use [the delivery entry](06-reference.md#skill-delivery-at-launch) to
check the paths a harness must read. A saved path alone gives no access.
The copies stay in the cache after the session, even if you remove
the original source. Keep them while a delegate or a later session
still needs them. A delegate is an agent that a harness creates for
delegated work.

[Bounds, deadline and cancellation](06-reference.md#bounds-deadline-and-cancellation)
gives the limits on the copy.

## Check a route before launch

You now know what your program gives to Ravel. Before a real launch, you can
check what Ravel would do with it. Suppose your review must use a subscription. Your shell has a variable
for an API key. Does the selected program get that variable?

Run `inspect-config` first. It can report `credential_override` even for an empty variable.
Check the sign-in before you try a preview. A preview can ask a model
to choose the route, use tools and incur a charge.

| Command | Question it answers | Work it does |
|---|---|---|
| [`inspect-config`](06-reference.md#inspect-config) | What can the owner choose for this kind? | Loads the Lua file and checks fixed routes. It calls no route function and runs no harness. |
| [`preview-session`](06-reference.md#preview-session) | What would this request send? | Evaluates the script and saves any skill copies and delivery record. It stops before the final launch. |
| [`start-session`](06-reference.md#start-session) | What result did the session send? | Evaluates again and supervises the chosen program. Check its status before you accept a result. |

Use `mkdir -p ~/ravel-chapter-5/before-review/bin`, then
`cd ~/ravel-chapter-5/before-review`. Save these three files there.

| File | Purpose |
|---|---|
| `settings.json` | Gives the name `reviewer` to the fake program. The Codex adapter makes the arguments. |
| `config.lua` | Chooses the reviewer for `review` and refuses other kinds. |
| `bin/codex` | Checks the six arguments and sends `approved`. No account or model takes part. |

The commands make `home` and `tmp` as before. They also save two
reports in `inspection.txt` and `preview.txt`. Open both files to read the full reports.
The commands show only the lines that this section needs. The check of the
model and configuration options used Codex CLI 0.172.0 help on
2026-12-19. The example uses the model name only in the argument checks.

Complete example: find a variable that can change the account of the
harness. Then remove the variable, and check the prompt before you run the
fake reviewer.

**`settings.json`**

```json
{"harnesses":{"reviewer":{"program":"./bin/codex","adapter":"codex"}},"skills":{"schemaVersion":2,"defaults":false}}
```

**`config.lua`**

```lua
return {
    contract = 1, version = "before-review",
    kinds = {
        review = {
            harness = "reviewer", provider = "openai",
            model = "gpt-6.3-astra", effort = "high",
        },
    },
    otherwise = ravel.refuse {
        code = "unknown_kind", message = "Only review is available.",
        remedy = "Use the kind review.",
    },
}
```

**`bin/codex`**

```sh
#!/bin/sh
set -eu
test "$#" = 6
test "$1" = --model
test "$2" = gpt-6.3-astra
test "$3" = -c
test "$4" = 'model_reasoning_effort="high"'
test "$5" = --
test "$6" = 'Run ravel end-session approved'
ravel end-session approved
```

**Command**

```console
$ mkdir -p home/.config/ravel tmp && chmod +x bin/codex || exit "$?"
$ cp settings.json home/.config/ravel/settings.json || exit "$?"
$ env -i HOME="$PWD/home" TMPDIR="$PWD/tmp" PATH="$PWD/bin:$PATH" OPENAI_API_KEY= ravel inspect-config --config config.lua >inspection.txt || exit "$?"
$ grep -E 'warning |refuses as' inspection.txt
```

**Standard output**

```text
    warning credential_override (OPENAI_API_KEY). Check the intended login and remove unintended overrides from the calling environment.
    refuses as config_refused
```

**Exit status**

```text
0
```

**Command**

```console
$ env -i HOME="$PWD/home" TMPDIR="$PWD/tmp" PATH="$PWD/bin:$PATH" ravel preview-session --config config.lua --kind review --prompt 'Run ravel end-session approved' >preview.txt || exit "$?"
$ sed -n '/^Delivery$/,$p' preview.txt
```

**Standard output**

```text
Delivery
  none: the skill selection is empty, so the prompt is the original prompt

Limitations
  none

Prompt
----- BEGIN prompt, 30 bytes -----
Run ravel end-session approved
----- END prompt -----
```

**Exit status**

```text
0
```

**Command**

```console
$ env -i HOME="$PWD/home" TMPDIR="$PWD/tmp" PATH="$PWD/bin:$PATH" ravel start-session --config config.lua --kind review --prompt 'Run ravel end-session approved'
```

**Standard output, without a final newline**

```text
approved
```

**Standard error includes**

```text
ravel: starting provider openai, model gpt-6.3-astra, effort high for kind "review"
```

**Exit status**

```text
0
```

**Command**

```console
$ env -i HOME="$PWD/home" TMPDIR="$PWD/tmp" PATH="$PWD/bin:$PATH" ravel preview-session --config config.lua --kind deploy --prompt 'Deploy.'
```

**Standard output**

```text
```

**Standard error includes**

```text
Only review is available.
```

**Exit status**

```text
3
```

Open `inspection.txt` at the section `Kinds`. The `credential_override` report belongs to the kind `review`.
The refusal belongs to `otherwise`, the rule for every other kind.
Status 0 of `inspect-config` means that you received a report. The last command requests the kind `deploy`,
and `preview-session` reports that refusal with status 3.

The review preview runs in a clean environment and omits the key.
Check `Evaluation` for account warnings even if `Limitations` says
`none`. Even if `Evaluation` shows no account warnings, check
which account the harness uses and what the service charges.
For OpenCode, also check the service that titles, summaries and delegates use.
It can be a different service, with its own charges.
See [account checks](04-write-a-configuration-script.md#check-costs-and-permissions).

In `preview.txt`, compare `Command line` with the checks in
`bin/codex`. Argument 6 shows `<prompt>`. `Prompt` gives its text.
The newline before the end marker belongs to the report. The fake
agent checks that the argument ends at `approved`.

With skills, check the paths in the delivery record. Check the hooks and
[adapter limits](06-reference.md#adapter-limits). A route can carry
a hook even when no trial proves that the hook stops a question in time.
The preview shows what the launch would carry. It does not show what a hook does in the harness.

Keep the report private. It can contain the task and the skill text.

A preview reserves no result path and creates no private plugin directory.
A later launch can still fail at those steps. If it fails with `session_setup_failed`,
check that `TMPDIR` is outside the project, configuration and skill cache.

A launch also reads the files again.
A model can choose another route. Ravel also gives the caller block,
the part of the prepared prompt that holds the original prompt,
a fresh identifier. Compare the actual [notice](#read-notices-separately-from-results)
and the final status with your expectations.

## Accept a result only after success

When can your program trust the result? You may want to act on the result as
soon as a program in the session sends it. But Ravel can still fail after that
moment, for example during cleanup. Thus, keep the result bytes and the status
of `start-session` together, and accept the result only with status 0.

Two operating-system words explain the conditions of status 0:

| Word | What it means | Why status 0 depends on it |
|---|---|---|
| [Process group](03-a-complete-session.md#launch-the-managed-job) | A set of processes that the operating system can signal together. Ravel puts the managed process in a new group. Its descendants stay in that group unless they leave it. | When the group is gone, no process of the session that stayed in the group still runs. |
| [Reap](03-a-complete-session.md#send-the-result-and-finish-the-job) | A parent collects the exit status of its child process. | After the reap, Ravel knows that the managed process ended. |

Status 0 means that all of these conditions are true:

- A program in the session sent a valid result.
- Ravel reaped the direct child, which is the managed process.
- Ravel confirmed that the process group of the managed process is gone. <!-- tc: depart synonym-rotation because confirmation establishes completed cleanup, while a check compares a value -->
- The required cleanup succeeded.
- The final write and flush of the result succeeded.

<!-- tc: depart synonym-rotation because correct is an adjective for the work, while fix is the example's kind name -->

An empty sent result is a successful result with zero bytes. If a managed
process exits with status 0 and sends no result, the status is 1. Ravel then
returns no result to the caller. But if a program sends a result and the child
then exits with a nonzero status, `start-session` can still exit with status 0.
Ravel's status shows whether Ravel delivered a sent result after cleanup. It
does not show whether the work in the prompt was correct.

`end-session` takes one UTF-8 argument with a maximum size of 1 MiB. Quote
it, and put `--` before a value that looks like an option, such as `--help`.
Ravel writes an empty, multiline or Unicode value unchanged to standard
output and does not interpret it. The operating
system can apply a smaller limit for command arguments before `end-session`
runs.

How does Ravel receive the result? `end-session` writes it through the
[result channel](02-actors-and-words.md#the-managed-process-and-its-result),
the private directory and result file that Ravel made for the session.

<!-- tc: depart synonym-rotation because start names the beginning of the shutdown here, while launch names process creation -->

Ravel keeps the first complete result that it receives. When that first result
arrives, Ravel starts to stop the
[harness](02-actors-and-words.md#the-managed-process-and-its-result). Thus, a
second `end-session` call and the shutdown are in a race: either can occur
first. For example, another process in the group can send a result before
Ravel stops that process. Ravel keeps the first result, even if the second
command succeeds.

Run the next example in the directory `outcomes`. Steps 1 and 2 are
`mkdir -p ~/ravel-chapter-5/outcomes/bin` and `cd ~/ravel-chapter-5/outcomes`.
You save `settings.json`, `config.lua` and `bin/outcome`. The fake agent
`outcome` examines the kind. For the kind `natural`, it exits without a
result. For any other kind, it sends the prompt as the result.

This example is different from `prompt-and-data` in two ways. It has no
prompt file, so each command gives the prompt with `--prompt`. It also has
three command blocks. Only the first block makes `home` and `tmp`. The other
two blocks use those directories. Run `echo "$?"` after each block.

Complete example: compare three outcomes. In the first, the program sends a
result and then tries a second call before it exits with status 7. The
shutdown can stop the program before that call or that exit. In the second,
the program sends an empty result. In the third, it sends no result and exits
naturally with status 0.

**`settings.json`**

```json
{"skills":{"schemaVersion":2,"defaults":false}}
```

**`config.lua`**

```lua
return {
    contract = 1, version = "outcome-demo", kinds = {},
    otherwise = function(request)
        return {
            program = "outcome", args = { request.kind, ravel.prompt },
            provider = "local", model = "fake", effort = "none",
            reason = "Compare a sent result with natural exit",
        }
    end,
}
```

**`bin/outcome`**

```sh
#!/bin/sh
set -eu
if [ "$1" = natural ]; then
  exit 0
fi
ravel end-session -- "$2"
ravel end-session -- "ignored second value"
exit 7
```

**Command**

```console
$ mkdir -p home/.config/ravel tmp && chmod +x bin/*
$ cp settings.json home/.config/ravel/settings.json
$ env -i HOME="$PWD/home" TMPDIR="$PWD/tmp" PATH="$PWD/bin:$PATH" ravel start-session --kind send --config config.lua --prompt '--help'
```

**Standard output, without a final newline**

```text
--help
```

**Exit status**

```text
0
```

**Command**

```console
$ env -i HOME="$PWD/home" TMPDIR="$PWD/tmp" PATH="$PWD/bin:$PATH" ravel start-session --kind send --config config.lua --prompt ''
```

**Standard output**

```text
```

**Exit status**

```text
0
```

**Command**

```console
$ env -i HOME="$PWD/home" TMPDIR="$PWD/tmp" PATH="$PWD/bin:$PATH" ravel start-session --kind natural --config config.lua --prompt ''
```

**Standard output**

```text
```

**Standard error includes**

```text
ravel: refused (session_result_missing, stage exec): the managed process ended without a result (exit status: 0)
```

**Exit status**

```text
1
```

The table follows each command to what the caller receives:

| Command | What the program does | What the caller receives |
|---|---|---|
| `--kind send --prompt '--help'` | Sends `--help`, then tries to send a second value and to exit with status 7 | The result `--help` and status 0. Ravel kept the first result. |
| `--kind send --prompt ''` | Sends an empty result | An empty result and status 0 |
| `--kind natural --prompt ''` | Exits with status 0 and sends no result | No result, the diagnostic `session_result_missing` and status 1 |

This chapter writes INT, TERM, HUP and KILL without the SIG prefix.
Other signal names keep that prefix. Code and diagnostic text keep their literal names.

`end-session` returns before the enclosing session finishes its cleanup.
When Ravel detects the sent result, the managed job, if it still runs, gets 2 seconds to
finish. Then Ravel sends TERM, waits for up to 5 more seconds and sends KILL
if necessary. These waits end early if the direct child exits. Ravel then
stops the other group members before it reaps the child. Those members do not
get a new 2-second wait.

Send the result after the work that has to finish, because Ravel can stop
code that comes after `end-session`.

For an automated caller that needs trailing newlines intact, redirect standard output
to a file. Read the file only after you check the status. Shell command
substitution removes trailing newlines. Use it only when the caller's result
convention accepts this change. A failed final write can leave only the first
part of the result in the file, so the bytes alone do not prove success.
Ravel has no persistent store for results, so it cannot recover a result
after a failed delivery.

How does a caller put these rules together? Return to the review. After the
session, the orchestrator has two facts: the status of `start-session` and
the bytes on standard output. It decides its next action from both:

| Outcome of `ravel start-session` | What the orchestrator does next |
|---|---|
| Status 0 and the result `approved` | Marks the review as complete and moves to its next task |
| Status 0 and the result `changes-needed` | Reads `review-notes.md`, then requests a session of the kind `fix` with the notes in its prompt |
| Status 0 and another value | Treats the review as failed, because its prompt permitted only two values |
| A status other than 0 | Reads standard error, then decides whether to request the review again. It does not use standard output as a result. |

Run the next example in the directory `review-caller`. Steps 1 and 2 are
`mkdir -p ~/ravel-chapter-5/review-caller/bin` and
`cd ~/ravel-chapter-5/review-caller`. You save `settings.json` and these five files:

| Path in `review-caller` | Purpose |
|---|---|
| `config.lua` | The configuration script. It selects `review-agent` for the kind `review` and `fix-agent` for the kind `fix`. |
| `bin/review-agent` | The fake harness of the review. It writes `review-notes.md` and sends `changes-needed`, as the LLM did in chapter 1. |
| `bin/fix-agent` | The fake harness of the `fix` session. It sends `fixed`. |
| `review-prompt.txt` | The prompt of chapter 1's review |
| `orchestrator.sh` | The caller. It runs both sessions and acts on each result. |

This example is different from `prompt-and-data`. Your command line does not
run `ravel start-session` itself. It runs `sh orchestrator.sh`, and the script
runs `ravel start-session` two times. Both inner command lines inherit the
private `HOME`, `TMPDIR` and `PATH` that `env -i` gave to `sh`. The script is
not in `bin`, so it needs no execute permission.

The run also writes four files in the example directory. `review-agent`
writes `review-notes.md`. The script writes `result.txt`, `fix-prompt.txt`
and `fix-result.txt`. You do not make these files.

Complete example: an orchestrator script runs the review and acts on each
outcome.

**`settings.json`**

```json
{"skills":{"schemaVersion":2,"defaults":false}}
```

**`config.lua`**

```lua
local function agent(request)
    return {
        program = request.kind .. "-agent", args = { ravel.prompt },
        provider = "local", model = "fake", effort = "low",
        reason = "Each kind goes to its own fake agent.",
    }
end

return {
    contract = 1, version = "review-caller",
    kinds = { review = agent, fix = agent },
    otherwise = ravel.refuse {
        code = "unknown_kind", message = "No route for this kind.",
        remedy = "Use the kind review or fix.",
    },
}
```

**`bin/review-agent`**

```sh
#!/bin/sh
set -eu
echo "parse_line accepts an empty line, and no test covers it." >review-notes.md
ravel end-session -- "changes-needed"
```

**`bin/fix-agent`**

```sh
#!/bin/sh
set -eu
ravel end-session -- "fixed"
```

**`review-prompt.txt`**

```text
Review the changes to src/parse.rs and tests/parse.rs in the last commit.
Check that the code is correct and that the tests cover each change.

When the review is complete, end this session with one command:
- If you found no problem, run: ravel end-session approved
- If you found a problem, write your findings to review-notes.md.
  Then run: ravel end-session changes-needed
```

**`orchestrator.sh`**

```sh
#!/bin/sh
set -u
if ravel start-session --kind review --config config.lua --prompt-file review-prompt.txt >result.txt; then
  status=0
else
  status=$?
fi
if [ "$status" -ne 0 ]; then
  echo "orchestrator: the review failed with status $status"
  exit 1
fi
if printf %s approved | cmp -s - result.txt; then
    echo "orchestrator: the review is complete"
elif printf %s changes-needed | cmp -s - result.txt; then
    echo "orchestrator: request a fix for these notes:"
    cat review-notes.md
    {
      echo "Fix the problems in these review notes:"
      cat review-notes.md
      echo "When the fix is complete, run: ravel end-session fixed"
    } >fix-prompt.txt
    ravel start-session --kind fix --config config.lua --prompt-file fix-prompt.txt >fix-result.txt || exit "$?"
    echo "orchestrator: the fix session sent $(cat fix-result.txt)"
else
    echo "orchestrator: an unexpected result, so the review failed"
    exit 1
fi
```

**Command**

```console
$ mkdir -p home/.config/ravel tmp && chmod +x bin/*
$ cp settings.json home/.config/ravel/settings.json
$ env -i HOME="$PWD/home" TMPDIR="$PWD/tmp" PATH="$PWD/bin:$PATH" sh orchestrator.sh
```

**Standard output**

```text
orchestrator: request a fix for these notes:
parse_line accepts an empty line, and no test covers it.
orchestrator: the fix session sent fixed
```

**Standard error includes**

```text
ravel: starting provider local, model fake, effort low for kind "review"
```

**Exit status**

```text
0
```

The standard output here is the output of the orchestrator script, not of
Ravel. The table follows the script from its first command to its last
action:

| Order | Who acts | What happens in this example |
|---|---|---|
| 1 | The orchestrator | Runs `start-session` with the kind `review` and sends its standard output to `result.txt` |
| 2 | The configuration script | Selects `review-agent` for the kind `review` |
| 3 | `review-agent` | Writes `review-notes.md` and sends `changes-needed` |
| 4 | The Ravel CLI | Completes cleanup, writes `changes-needed` to `result.txt` and exits with status 0 |
| 5 | The orchestrator | Checks the status first. The status is 0, so it reads `result.txt`. |
| 6 | The orchestrator | Finds `changes-needed`, writes a new prompt with the notes and requests a session of the kind `fix` |
| 7 | `fix-agent` | Sends `fixed`. Ravel returns it to the orchestrator after cleanup. |

The script reads `result.txt` only after status 0. The command `cmp` compares
the file with each permitted value byte for byte. Even one extra
newline after `approved` makes the review fail. A status other than 0 ends the script with an error. A
real orchestrator also keeps standard error and decides whether to request
the review again.

## Keep nested sessions separate

You may want the program of one session to start another session. For
example, an orchestrator can run as a harness and ask Ravel for a review
session as one step of its work. Then it uses the review's result in its own
work. The program that asks is the caller of the inner session. How does each
`end-session` reach the right session?

The answer is the path in `RAVEL_EXIT_FILE`.
[Chapter 1, “How `end-session` finds its session”](01-what-ravel-is-for.md#how-end-session-finds-its-session),
explains it, and this section restates it for nested sessions. Before each
launch, Ravel makes a
[result channel](02-actors-and-words.md#the-managed-process-and-its-result),
which is a private temporary directory with a path for one result file. Ravel
puts that path in the `RAVEL_EXIT_FILE` environment variable of the program
that it launches. The book calls this path the
[session-result context](02-actors-and-words.md#three-different-types-of-information).

A child process gets a copy of the environment of its parent. Thus, each
descendant of the managed process inherits the same path, unless its parent
changes the environment. `ravel end-session` finds the path in its own
environment. `end-session` takes
no session ID and no target argument. An inner `start-session` gives a new path
only to its own managed process:

| Process | Parent process | Its `RAVEL_EXIT_FILE` | What its `end-session` call sends |
|---|---|---|---|
| Outer `ravel start-session` | The caller | None, unless the caller itself runs in a session | It does not call `end-session` |
| Outer managed process | The outer Ravel CLI | The outer path | The result of the outer session |
| Inner `ravel start-session` | The outer managed process | The outer path, inherited | It does not call `end-session` |
| Inner managed process | The inner Ravel CLI | A new inner path | The result of the inner session. Ravel returns it to the outer process after the inner cleanup. |

The figure uses the paths of the separate run in chapter 1.

Each child inherits its parent's path unless its parent changes it.
Ravel sets a new path for the inner harness.

![A caller starts outer start-session without a result path, and its configuration worker has no path. Ravel gives the outer harness an outer path, which its shell and end-session inherit. The shell starts inner start-session with the outer path. The inner harness receives a new inner path, which its end-session inherits. Each end-session writes to its own path. An evaluation harness run gets a separate path and returns its result to the configuration script.](figures/inherited-result-path.svg)

*Figure: The nested run gives the children of each session a result path of their own.*

[Open the inherited result paths at full size](figures/inherited-result-path.svg).

Here is a real run of the nested example below. Each fake agent also printed
its own `RAVEL_EXIT_FILE` on standard error. The outer agent printed its value
before and after the inner session.

Fragment: standard error of a real nested session on macOS with
`TMPDIR=/tmp`. This block omits the cleanup reports. The random parts of each
path change in each run. macOS gives `/tmp` the real path `/private/tmp`.

```text
ravel: starting provider local, model fake, effort none for kind "outer"
outer: RAVEL_EXIT_FILE=/private/tmp/ravel-session-DW2gTg/signal-c8008b48ae03d4d4a5e671806d997d6a
ravel: starting provider local, model fake, effort none for kind "inner"
inner: RAVEL_EXIT_FILE=/private/tmp/ravel-session-47e8Ar/signal-803d525c20ad7bff18912ce6edb1d662
outer: RAVEL_EXIT_FILE=/private/tmp/ravel-session-DW2gTg/signal-c8008b48ae03d4d4a5e671806d997d6a
```

Ravel made a directory under `TMPDIR` for each session. The inner agent
received the new path. The outer agent kept its own path, also after the inner
session. Thus, each `end-session` goes to the session that encloses it.

When the inner invocation returns, the outer process decides what to send for
the outer session. Ravel does not change the inner result into an outer
result. The outer process does this itself. When the inner process sends its
result, the outer session does not finish.

An inner session with Lua makes its own
[skill selection](#give-the-agent-skills).
For that skill selection, Ravel copies the selected sources again.
Thus, the inner copies can include a change to a source after the
outer session made its copies.
If the inner session has skills,
its managed process gets the path of its own delivery record.
The outer process keeps its original paths and copies.

An evaluation
[harness run](02-actors-and-words.md#evaluation-and-supervision) is
different. A harness run is a program that the configuration script requests
with `ravel.run_harness` during evaluation, to ask a question before it
chooses. Ravel gives that run a result path of its own, so its result goes
back to the script, not to a caller. The harness entry in the settings names
its program. The script requests that entry by name.

Ravel also gives a harness run the
`RAVEL_CONFIG_RUN` marker, an environment variable. If a program in that run
calls `start-session`, Ravel refuses with `config_reentry_refused`, status 3.
The refusal occurs before Ravel reads the settings or the configuration script.

The final managed process receives no such marker and can start nested sessions.
Each nested session has its own
[evaluation budgets](02-actors-and-words.md#evaluation-and-supervision).

The marker does not protect against code that removes it. Such code avoids the refusal.
It can then leave a separate process group outside the outer cleanup.

Run the next example in the directory `nested`. Steps 1 and 2 are
`mkdir -p ~/ravel-chapter-5/nested/bin` and `cd ~/ravel-chapter-5/nested`.
You save `settings.json` and three other files. `config.lua` selects `outer` for the kind `outer` and
`inner` for every other kind. `bin/outer` is the outer fake agent, which runs
the inner session. `bin/inner` is the inner fake agent.

This example is different from `prompt-and-data`, because one configuration
script serves both sessions. The script gives `outer` the absolute path of
`config.lua` as its argument. `outer` then gives that path to the inner
`ravel start-session` with `--config`. The inner session inherits the private
`HOME`, `TMPDIR` and `PATH` from `outer`.

Complete example: the inner program sends `inner`, and the outer program
uses that result in `inner|outer`. These values have no trailing newlines, so
command substitution keeps them unchanged.

**`settings.json`**

```json
{"skills":{"schemaVersion":2,"defaults":false}}
```

**`config.lua`**

```lua
return {
    contract = 1, version = "nested-demo", kinds = {},
    otherwise = function(request)
        return {
            program = request.kind == "outer" and "outer" or "inner",
            args = { ravel.path_resolve(request.cwd, "config.lua") },
            provider = "local", model = "fake", effort = "none",
            reason = "Give each nested session its own result",
        }
    end,
}
```

**`bin/inner`**

```sh
#!/bin/sh
set -eu
ravel end-session -- "inner"
```

**`bin/outer`**

```sh
#!/bin/sh
set -eu
enclosing=$RAVEL_EXIT_FILE
result=$(ravel start-session --kind inner --config "$1" --prompt "Send inner.")
[ "$RAVEL_EXIT_FILE" = "$enclosing" ]
ravel end-session -- "$result|outer"
```

**Command**

```console
$ mkdir -p home/.config/ravel tmp && chmod +x bin/*
$ cp settings.json home/.config/ravel/settings.json
$ env -i HOME="$PWD/home" TMPDIR="$PWD/tmp" PATH="$PWD/bin:$PATH" ravel start-session --kind outer --config config.lua --prompt 'Run the inner session. Then add |outer to its result and send it.'
```

**Standard output, without a final newline**

```text
inner|outer
```

**Exit status**

```text
0
```

The table follows this example from the caller's command to the caller's
result:

| Order | Who acts | What happens in this example |
|---|---|---|
| 1 | The caller | Runs `start-session` with the kind `outer` |
| 2 | The outer Ravel CLI | Launches `outer` with the outer path in `RAVEL_EXIT_FILE` |
| 3 | `outer` | Keeps its path in `enclosing`, then runs `start-session` with the kind `inner` |
| 4 | The inner Ravel CLI | Launches `inner` with a new inner path |
| 5 | `inner` | Sends `inner` to the inner path |
| 6 | The inner Ravel CLI | Completes the inner cleanup and writes `inner` on its standard output, which `outer` captures |
| 7 | `outer` | Checks that its path did not change, then sends `inner|outer` to the outer path |
| 8 | The outer Ravel CLI | Completes the outer cleanup and writes `inner|outer` on the caller's standard output. It exits with status 0. |

Each layer's Ravel CLI supervises only the group of its own managed process,
and it does the cleanup only for that group. Thus, if an inner Ravel CLI stops
abruptly before it completes its cleanup, the group of its managed process can
remain. The outer Ravel CLI does not stop that group. The
[limits of the cleanup guarantee](#know-when-ravel-cannot-guarantee-cleanup)
apply at each layer.

The example checks that the results stay separate. It does not check
interactive job control for nested sessions.

## Know what the managed process receives

What can the selected program read, change and inherit?
Ravel launches it as an ordinary child process.

Ravel does not restrict the filesystem access of the managed process. The
process can read and write each path that your account permits, within the
limits of the harness sandbox. The configuration script selects that sandbox
through the arguments of the harness, such as `--sandbox workspace-write` for
Codex. Evaluation harness runs have the same rule. [Chapter 2](02-actors-and-words.md#trust-limits)
states this trust limit.

Ravel 2.x does not accept `--confine` or `--runtime-read`. When the rest of
the command line parses, either flag gives `confinement_withdrawn` and status 2. Ravel stops before it reads the settings
or starts the worker. Remove both flags, and select the harness sandbox
in the configuration script.

The managed process inherits the caller's environment, with the changes that
[Supply the prompt and caller data](#supply-the-prompt-and-caller-data) lists.
`--config-env` grants a variable to `ravel.env`, the environment helper of
the configuration script. It adds no variable to the managed process or to a
harness run. [Managed-process environment](06-reference.md#managed-process-environment)
gives each name.

Ravel puts the private result channel of the session in the caller's
temporary directory. That is `TMPDIR`, or `/tmp` when `TMPDIR` is not set.
`--exit-dir DIR` puts the channel in `DIR` instead. Name a writable directory
that exists. Before selection, Ravel refuses a path that is not a directory
with `exit_dir_unusable` and status 2. If Ravel cannot allocate the channel
after selection, it stops with `session_channel_unavailable` and status 5.

Ravel launches the managed process in a new process group in the caller's
POSIX session. A **POSIX session** is an operating-system set of process
groups that can share one controlling terminal. It is not a Ravel session.

To [lend](03-a-complete-session.md#launch-the-managed-job) the terminal, Ravel
makes the group of the managed process the foreground group of the terminal.
Then that group receives the keyboard input. Ravel lends the terminal only if
its own process group is the foreground group of the terminal. After the
session, Ravel attempts recovery if it lent the terminal. Recovery also
depends on which group holds the terminal then, as chapter 9 explains.

The managed process
can also read the caller's standard input. [Chapter 9](09-jobs-signals-and-the-terminal.md#lend-and-recover-the-terminal)
teaches the mechanism.

The table lists what the managed process receives:

| Property | Managed process |
|---|---|
| Filesystem access | Each path that your account and the harness sandbox permit. Ravel restricts no path. |
| Caller environment | Inherited, except for the controls, result path, skill paths and adapter changes above |
| Session-result context | New `RAVEL_EXIT_FILE`, beneath the temporary directory or `--exit-dir` |
| Process group | New process group in the caller's POSIX session |
| Caller terminal | Lent when Ravel's group is the foreground group of the terminal |
| Standard input | The caller's standard input |
| Network | Ravel restricts no network access |

## Read notices separately from results

Your program needs the result. It can also want to know what the
configuration script chose. For example, the orchestrator of the review can
record which provider, model and effort did each review. Ravel gives these two
types of information on two different streams. This section shows what each
stream carries and when Ravel writes to it.

In chapter 1's run of the review, the two streams had these lines:

| Stream | Line in the review | Who reads it |
|---|---|---|
| Standard output | `changes-needed`, with no newline | The orchestrator, as the result |
| Standard error | `ravel: starting provider local, model fake, effort low for kind "review"` | The person or the log that watches the session |

The line on standard error is the **routing notice**. Where do its values come
from? The Lua configuration script chooses a route, or refuses the request.
For the review it gives a program and its arguments. It also gives
`provider`, `model`, `effort` and `reason`. Their values are
`local`, `fake`, `low` and `Reviews go to the fake agent.`

On this command route the labels describe the choice. To change the
program's behaviour, change its arguments. On a harness route the adapter
uses the model and effort to make arguments. In both cases the provider
is the owner's label. Check the actual service and account separately.

The caller does not read the owner's configuration script. Thus, Ravel tells
the caller what the script chose in the routing notice:

- **Who writes it:** the Ravel CLI.
- **When:** in text form, after the configuration script selects a program
  and before Ravel launches it. In JSON form, after the supervision attempt and before the final cleanup, even if setup prevented a launch after Ravel prepared the notice.
- **Where:** the caller's standard error. Standard output carries only the
  result.
- **Who reads it:** the caller, or the person who watches the terminal.
- **Why:** this notice is the way in which Ravel tells the caller which
  provider, model and effort the configuration script chose.

The text form starts with `ravel: starting provider`. It
gives the selected provider, model, effort and kind. A label can contain a newline.
`--json` replaces the text notice with the JSON routing notice, a JSON document on one line. The document
gives more detail, such as the `reason` and the program file that Ravel found.
When Ravel cannot complete a session, `--json` also replaces the text
diagnostic with a JSON document, the failure document.

Run the next example in the directory `notices`. Steps 1 and 2 are
`mkdir -p ~/ravel-chapter-5/notices/bin` and `cd ~/ravel-chapter-5/notices`.
You save `settings.json` and three other files. `config.lua` selects `review-agent` for the kind
`review` and refuses every other kind. `bin/review-agent` is a fake harness
that writes one line, then sends `changes-needed`. `review-prompt.txt` is the
prompt of chapter 1's review, the same file as in `review-caller`.

This example is different from `prompt-and-data` in its three command blocks.
Only the first block makes `home` and `tmp`. The second block adds `--json`.
The third block uses the kind `deploy`, which the script refuses.

Complete example: run the review in text form, the same review with
`--json`, and a request that the configuration script refuses. The prompt
is that of chapter 1. The script gives the same provider, model, effort and
reason as chapter 1's script.

**`settings.json`**

```json
{"skills":{"schemaVersion":2,"defaults":false}}
```

**`config.lua`**

```lua
return {
    contract = 1, version = "notice-demo",
    kinds = {
        review = {
            program = "review-agent", args = { ravel.prompt },
            provider = "local", model = "fake", effort = "low",
            reason = "Reviews go to the fake agent.",
        },
    },
    otherwise = function(request)
        return ravel.refuse {
            code = "unknown_kind",
            message = "This configuration script has no rule for the kind " .. request.kind .. ".",
            remedy = "Use the kind review.",
        }
    end,
}
```

**`bin/review-agent`**

```sh
#!/bin/sh
set -eu
echo "review-agent: the review is complete"
ravel end-session -- "changes-needed"
```

**`review-prompt.txt`**

```text
Review the changes to src/parse.rs and tests/parse.rs in the last commit.
Check that the code is correct and that the tests cover each change.

When the review is complete, end this session with one command:
- If you found no problem, run: ravel end-session approved
- If you found a problem, write your findings to review-notes.md.
  Then run: ravel end-session changes-needed
```

**Command**

```console
$ mkdir -p home/.config/ravel tmp && chmod +x bin/*
$ cp settings.json home/.config/ravel/settings.json
$ env -i HOME="$PWD/home" TMPDIR="$PWD/tmp" PATH="$PWD/bin:$PATH" ravel start-session --kind review --config config.lua --prompt-file review-prompt.txt
```

**Standard output, without a final newline**

```text
changes-needed
```

**Standard error includes**

```text
ravel: starting provider local, model fake, effort low for kind "review"
review-agent: the review is complete
```

**Exit status**

```text
0
```

**Command**

```console
$ env -i HOME="$PWD/home" TMPDIR="$PWD/tmp" PATH="$PWD/bin:$PATH" ravel start-session --json --kind review --config config.lua --prompt-file review-prompt.txt
```

**Standard output, without a final newline**

```text
changes-needed
```

**Standard error includes**

```text
"schemaVersion":3,"selection":{"args":["<prompt>"],"effort":"low","form":"command","model":"fake","provider":"local","reason":"Reviews go to the fake agent."}
```

**Exit status**

```text
0
```

**Command**

```console
$ env -i HOME="$PWD/home" TMPDIR="$PWD/tmp" PATH="$PWD/bin:$PATH" ravel start-session --json --kind deploy --config config.lua --prompt 'Deploy the last commit.'
```

**Standard output**

```text
```

**Standard error**

```text
{"diagnostics":{"stderr":"","stdout":""},"error":{"code":"config_refused","configCode":"unknown_kind","exit":3,"input":"--kind deploy","message":"the configuration script <scratch>/work/config.lua refused the selection: This configuration script has no rule for the kind deploy.","remedy":"Use the kind review.","source":"<scratch>/work/config.lua","stage":"selection"},"schemaVersion":2}
```

**Exit status**

```text
3
```

Here `<scratch>/work` stands for the example's directory. In your shell, the
document shows the absolute path of your `notices` directory, for example
`/Users/you/ravel-chapter-5/notices/config.lua`. Ravel supplies the
diagnostic prefix. The configuration script
supplies the refusal code, message and remedy.

The table follows the three commands to what the caller receives:

| Command | What appears on standard error, in order | What the caller receives |
|---|---|---|
| Text form | The routing notice, then the line of the fake agent | `changes-needed` and status 0 |
| `--json` | The line of the fake agent, then the JSON routing notice | `changes-needed` and status 0 |
| `--json --kind deploy` | Only the failure document. The configuration script refused, so Ravel launched no program. | No result and status 3 |

In text form, the notice comes first, because Ravel writes it before the
launch. With `--json`, the notice comes last, because Ravel writes it after
the supervision attempt. The text form tells you the choice before Ravel
launches the program. The JSON form also records what happened during the session.

Fragment: the fields of the review notice that identify the choice.
This block omits the other fields and the fake agent's line.
Ravel writes the document on one line.

```json
{
  "schemaVersion": 3,
  "selection": {
    "args": ["<prompt>"],
    "effort": "low",
    "form": "command",
    "model": "fake",
    "provider": "local",
    "reason": "Reviews go to the fake agent."
  },
  "skills": null
}
```

`--json` changes the routing notice and the failure document of Ravel into
JSON on standard error. It does not change the result into JSON, and it does
not change other output on standard error. The managed process can still
write any text there. Keep standard error as a diagnostic stream, and do not
parse the full stream as one JSON document. The managed process can write a
line that looks like a Ravel notice. Thus, the form of a line does not prove
that Ravel wrote it.

Read standard output only as the result of a successful session. Keep standard error as a
mixed diagnostic stream, even with `--json`:

| Output | Destination | Effect of `--json` |
|---|---|---|
| Unchanged opaque result after a successful session | The caller's standard output, with no added newline | None |
| Standard output and standard error of the managed process | The caller's standard error | None. Any program text stays. |
| Standard output, standard error and optional result of an evaluation harness run | Return data for the configuration script | None. They reach a caller stream only if the script copies them into visible output. |
| Routing notice and failure document of Ravel | The caller's standard error | JSON documents replace their text form |

The JSON routing notice gives `selection`, `config`, `worker`,
`selectionMs`, the delivered `context` and the effective `bounds`. It also
gives `configEnvironment`, `resolution`, `promptSource`, the captured
`diagnostics` of the configuration script and `skills`.

Here `skills` is `null`. With Lua skills, read `skills.deliveryPath`,
the applied and available identifiers, hooks and limitations.
With Rhai, the notice uses version 2 and gives a directory descriptor
when the owner enables delivery. For the two shapes, see the
[JSON routing notice](06-reference.md#json-routing-notice).

The member `config` describes the configuration script. The member `context` is the selection context, not the
result channel.

A grant lets the configuration script read a variable from the caller's
environment. For each name in `configEnv` or `--config-env`, Ravel
lists `name` and `set` in `configEnvironment`. If that variable is in the
caller's environment, `set` is `true`, even for an empty value.
Ravel omits the value from this list.

The configuration script can still write the value of a variable in its own
diagnostics. Thus, keep these diagnostics with the care that those values need.

For a route that a model decision chose through `ravel.decide`, check `decision.outcome` and `decision.choice`.
If the model gave an invalid answer, the choice can be the fallback.
For a harness route, check `selection.accountWarnings` and the warnings
on each adapted run. See [model decisions](06-reference.md#model-decisions).

The notice also records what evaluation used:

| Field | Recorded data |
|---|---|
| `worker.luaVersion` | Version of the embedded Lua engine |
| `config.modules` | Entry first, then imported modules, each with its canonical name, byte count and SHA-256 digest |
| `reads` | Successful measured reads, with their operation, phase, canonical name, byte count and digest |
| `harnessRuns` | Each harness run, with its harness name, status, exit code or signal, elapsed time and whether it sent a result |
| `bounds.harnessRuns` | Effective run budget and its origin |

An unavailable call appears in `harnessRuns` even though no program started.
The run record contains no prompt, answer or token usage.
The configuration script can still expose that data through its own
diagnostics or selection context.

Ravel prepares the JSON notice after selection, after it reserves the
output and after it allocates the result channel. Setup can still fail, or a
cancellation can stop the launch. Ravel writes the notice before it chooses
the final result or failure to report.

The [runner](02-actors-and-words.md#evaluation-and-supervision) is the part
of the Ravel CLI that launches and supervises the managed process. If the
runner completes supervision and returns its record of how the job ended,
`operationReports` holds the operational reports that the runner kept. The
array is empty if there are no reports. If the runner returns no such
record, the Ravel CLI omits the field. For example, Ravel omits it when
supervision never starts.

Some reports, such as a failed stop attempt, stay visible even when later
checks confirm successful cleanup. A report alone does not decide success,
and the routing notice also does not. Check the final status.

The failure document has an `error` object with `code`, `stage`, `message`,
`remedy` and `exit`. It adds the fields that apply, such as `input`,
`source`, `location`, `configCode`, `bound` and `signal`. It also adds the
captured `diagnostics` of the configuration script when they are available.
The refused command of the example above shows `configCode`, the owner's own
code. Read the code and the stage together.
[Chapter 6, “JSON failure document”](06-reference.md#json-failure-document),
gives every field of the document and its values.

These example codes distinguish a decision of the configuration script from
failures before and after launch:

| Code | Stage | Meaning |
|---|---|---|
| `config_refused` | `selection` | The configuration script refused the request. |
| `worker_identity_mismatch` | `worker` | The re-executed Ravel binary reports another build. Ravel stops before it evaluates the configuration script. |
| `harness_budget_exhausted` | `evaluation` | The configuration script requested a run with no run budget left. Evaluation ends. |
| `harness_cleanup_failed` | `evaluation` | Ravel could not complete the cleanup of an evaluation harness run. Ravel launches no managed process. |
| `session_result_missing` | `exec` | The managed process ended without a sent result. |

The text form of each failure starts with `ravel: refused`, also when no
configuration script refused the request. The code and the status show the
difference between a
[refusal](02-actors-and-words.md#evaluation-and-supervision) and an
operational failure.

A `session_result_invalid` diagnostic need not mean that the result file
is not valid. If the process group remains or the runner reports an interruption,
Ravel stops before it reads the file.

On cancellation the original
failure can appear as text even with `--json`. The final failure
in that case is `session_cancelled`.

For worker teardown and final-session cleanup, an original failure keeps its
code and status if cleanup also fails. Ravel reports those cleanup problems
together with the original failure.

An evaluation harness run has an exception. If its cleanup fails after the
whole deadline expires, `harness_cleanup_failed` replaces `selection_timeout`.
The status is then 5, not 124. Cancellation has priority over both.

If cancellation occurs, Ravel sets the cancellation status, keeps the original
and cleanup diagnostics and returns no result to the caller. If required cleanup
fails, Ravel also returns no result to the caller, even when everything else
succeeds. Thus, keep the complete standard error stream, even after the caller
classifies the exit status.

## Interpret the exit status

Your program has the status of `start-session`. What does it mean, and what
does your program do next? This table gives the normal outcomes of the Ravel
CLI. It comes from the status constants of the Ravel CLI, its launch and
final-outcome code and its code for signals.

A caller checks the status of `start-session`. It does not use the status of
the managed process or the earlier status of `end-session`. For a session
result, accept standard output only with status 0 from `start-session`. A help
or version request is a separate invocation for information, and it sends no
result.

These sections teach the subject of each row:

- statuses 0 and 1: [Accept a result only after success](#accept-a-result-only-after-success)
- status 2: [Supply the prompt and caller data](#supply-the-prompt-and-caller-data)
  and [Know what the managed process receives](#know-what-the-managed-process-receives)
- status 3: chapter 4's [Select a command or refuse](04-write-a-configuration-script.md#select-a-command-or-refuse)
- status 5: [Read notices separately from results](#read-notices-separately-from-results)
- status 124: chapter 4's [Set bounds and environment grants in the settings](04-write-a-configuration-script.md#set-bounds-and-environment-grants-in-the-settings)
- statuses 126 and 127: program resolution, in
  [Supply the prompt and caller data](#supply-the-prompt-and-caller-data)
- statuses 129, 130 and 143: [Cancel during selection or supervision](#cancel-during-selection-or-supervision)

| Status | Meaning | What the caller does |
|---|---|---|
| `0` | `start-session` wrote the sent result unchanged to standard output after Ravel confirmed the reap, the absence of the group and the required cleanup. An explicitly empty result is valid. A later nonzero exit of the child does not make it invalid. For `end-session`, status 0 means that it sent the result, or that a valid first result was already present. A help or version request also exits with 0. | Interpret the result of a successful session with the caller's own convention. Ravel does not interpret it. Wait for `start-session`. The success of `end-session` alone does not confirm cleanup. |
| `1` | `start-session`: `session_result_missing`, even if the child exited with status 0. `end-session`: it could not send the result. For example, `RAVEL_EXIT_FILE` was missing, empty or stale, the result channel was not valid, or the value was larger than its limit. | Check that the managed process calls the installed `ravel end-session` with one result before it exits. Check also that it makes the call inside its live enclosing session. Keep any cleanup diagnostics too. Do not treat a missing result as an empty result. |
| `2` | Malformed command-line input or settings, invalid prompt or data flags, an unusable `--exit-dir`, or a withdrawn confinement flag. A missing subcommand shows the help with status 2. An argument-count error of `end-session` also uses 2. | Correct the named input or setting. Run the command again only after you apply the remedy of the diagnostic. |
| `3` | A refusal by the configuration script, or Ravel's refusal of the script. The script refused, or Ravel could not accept its entry, behaviour, shape, returned data or selection context. Script limits, the worker heap bound, exhausted evaluation budgets and a `start-session` from inside a harness run (`config_reentry_refused`) also use 3. Ravel tries no other route. Skill-source, resource and cache refusals also use 3. Read their `skills` stage and remedy. | Read `code`, `stage`, the location and the remedy. For `config_refused`, examine the owner's `configCode` and explanation. Change the request or the configuration script deliberately. Do not silently substitute a program. |
| `5` | A worker failed, or supervision failed after the runner reported the launch. The result data was not valid, or required cleanup or terminal recovery failed. A group survived, or the result output was unavailable or failed. A failed re-execution or worker identity mismatch also uses 5, as does `harness_cleanup_failed` during evaluation. | Keep the full diagnostics. Repair the installation, or the process or filesystem problem that the diagnostic names. Examine the unresolved processes or temporary directories that Ravel reports before you try again. Discard any partial result bytes. <!-- tc: depart synonym-rotation because repair restores a resource, while correct also describes a valid value --> |
| `124` | The whole evaluation deadline expired. It covers worker startup, module loads, the context loader, selection and every host call. Ravel launched no managed process. A failed harness cleanup replaces this outcome with status 5. Cancellation also has priority. Skill resolution has a separate deadline, `skills.resolutionTimeoutMs`, and reports `skill_resolution_timeout` with 124 after Lua evaluation or before Rhai evaluation. | Examine the work of the configuration script. Change `--timeout-ms` or the owner's `timeoutMs` only if you want that longer evaluation. A single harness run's `timed_out` status is data for the script. The evaluation deadline is not a time limit for the managed process. |
| `126` | Ravel could not execute the selected program, or the launch failed, before the runner reported that the program started. The cause is not ENOENT (no such file). | Check the execute permissions, the format, the interpreter, the platform and the execution environment. A launch failure before the start can also need terminal recovery. Keep those diagnostics. Ravel runs no substitute. |
| `127` | Program resolution found no executable, or a launch failed with ENOENT before the start. An executable script can exist while its interpreter is missing. | Check the caller's `PATH`, the selected path and its interpreter. Install or correct the program that you intended. |
| `129` | Cancellation by HUP (signal 1), during skill resolution, selection or supervision. Ravel returns no result to the caller, even if it already received one. | Treat the invocation as cancelled. Keep the cleanup reports. Try again only if the caller still wants the work. |
| `130` | Cancellation by INT (signal 2), during skill resolution, selection or supervision. Ravel returns no result to the caller, even if it already received one. | Treat the invocation as cancelled. Distinguish a signal to Ravel from a terminal signal to only the group of the managed process. [Cancel during selection or supervision](#cancel-during-selection-or-supervision) explains the difference. |
| `143` | Cancellation by TERM (signal 15), during skill resolution, selection or supervision. Ravel returns no result to the caller, even if it already received one. | Treat the invocation as cancelled. Keep the cleanup reports. Try again only if the termination was not intended. |

The last three numbers follow the shell convention: 128 plus the signal
number. Ravel reports the cancellation, attempts the cleanup and then raises
the signal again. Thus, a process API reports termination by that signal,
not a numeric exit. If the propagation of the signal fails, Ravel reports
that failure and exits with the same number as a fallback. A caller that
uses a process API handles both forms.

A signal such as KILL can stop the Ravel CLI at any point. The normal
procedure of Ravel does not apply to such a signal. Then the shell status
does not show that cleanup or result delivery occurred. Also, a new signal
that arrives after the final cancellation decision can interrupt the result
write. No atomic guarantee covers both the arrival of a signal and an
arbitrary write to standard output.

The following view expands one step of
[chapter 3's outcome state machine](03-a-complete-session.md#recognise-the-other-outcomes):
the step where Ravel decides the final outcome. Cancellation has priority over an
original failure. After evaluation decides its failure, the final cleanup
does not replace that failure's status. During evaluation, failed harness
cleanup can first replace a deadline with `harness_cleanup_failed`.
Only a valid result with confirmed cleanup reaches the final write.

The view shows the priority of outcomes, not the order of function calls.
Ravel attempts the applicable cleanup before it reports an outcome.

The view covers `start-session`. The table also covers `end-session` and the
help and version invocations.

![Ravel checks cancellation first and keeps any original failure with its status. Then it requires confirmed cleanup before it writes the result unchanged. Cancellation gives 129, 130 or 143 and returns no result to the caller. Original failures, which include skill refusals and the skill deadline, keep 1, 2, 3, 5, 124, 126 or 127. A cleanup or final-write failure gives 5. Only a successful write and flush gives 0.](figures/settled-exit-status.svg)

*Figure: A cleanup, recovery or write failure gives status 5. Only a write and flush that succeed give status 0.*

[Open the final-outcome view at full size](figures/settled-exit-status.svg).

## Cancel during selection or supervision

You may need to stop a session before it ends. For example, the person at the
terminal presses Ctrl-C, or your orchestrator stops its wait. A
**cancellation** is an INT, TERM or HUP signal that reaches the Ravel CLI.
Ravel then stops the work, attempts cleanup and returns no result to the
caller. What Ravel stops depends on the phase of the session:

| Phase | What runs | What Ravel does at a cancellation |
|---|---|---|
| Skill resolution | Ravel copies the sources after Lua evaluation or before Rhai evaluation. | Attempts to remove private temporary files. Launches no managed process. The diagnostic code is `skill_resolution_cancelled`. |
| Selection | The configuration worker, and any harness run that the configuration script started | Attempts to stop and reap the harness run, then the worker. Launches no managed process. |
| Supervision | The managed process and its process group | Attempts to stop the group, to reap the managed process and to recover the terminal. Returns no result, even after a sent result. |

A cancellation during selection stops evaluation and prevents the managed launch.
Ravel abandons a read in progress and does not wait for it.
If a harness run is in progress, Ravel first stops its group and attempts its reap.
Then it stops and reaps the worker and removes the private directories.
Ravel reports the cancellation with any cleanup problems.

The worker has no session-result
context. Thus, it cannot send a result for an enclosing session through the
usual `end-session` interface.

An evaluation harness run can need cleanup before any managed launch.
The example below uses a fake harness that sends INT to its parent, the Ravel CLI.
The configuration script itself cannot send a signal. The call uses
`ravel.array()` for an empty list of arguments. At this call a plain
`{}` has no type, so Ravel would refuse before the fake harness could run.

In these UML sequences, no lifetime ends with an X. Ravel attempts
cleanup, and a failed attempt does not confirm a reap or a removal.

The selection sequence shows that Ravel attempts harness cleanup before worker teardown.
The fake evaluation harness sends the signal directly to the Ravel CLI.
Its own result channel is separate from the channel of a final managed process.

![During selection, the Lua worker requests a harness run and waits for data. The Ravel CLI starts the fake evaluation harness cancel-selection with its own result channel. The harness sends INT to the Ravel CLI. Ravel attempts harness group shutdown, reap and directory cleanup within the stop bound, then worker teardown and private-directory cleanup. It retains cleanup problems and reports cancellation. It launches no final managed process and returns no result to the caller.](figures/selection-cancellation.svg)

*Figure: Ravel attempts harness cleanup before worker teardown, and the caller receives no result.*

[Open the selection cancellation sequence at full size](figures/selection-cancellation.svg).

Run the next example in the directory `cancel-selection`. Steps 1 and 2 are
`mkdir -p ~/ravel-chapter-5/cancel-selection/bin` and
`cd ~/ravel-chapter-5/cancel-selection`. You save three files:

| Path in `cancel-selection` | Purpose |
|---|---|
| `settings.json` | The settings. They name the harness entry `cancel` with the program `cancel-selection`, and they permit one harness run. |
| `config.lua` | The configuration script. It asks for a run of the harness entry `cancel` before it chooses. |
| `bin/cancel-selection` | The fake evaluation harness. It sends INT to the Ravel CLI, then waits. |

This example is different from `prompt-and-data` in its settings. They name a
harness entry and permit one harness run. As before, Ravel reads the settings from `.config/ravel/settings.json` in its home
directory. The first command line makes `home/.config/ravel` together with
`tmp`. The second line copies your `settings.json` into that directory. The
third line runs the session.

Complete example: a fake evaluation harness sends INT to the Ravel CLI.
The configuration script waits for the harness run. Ravel launches no final
managed process.

**`settings.json`**

```json
{"harnesses":{"cancel":{"program":"cancel-selection"}},"budgets":{"harnessRuns":1},"skills":{"schemaVersion":2,"defaults":false}}
```

**`config.lua`**

```lua
return {
    contract = 1, version = "cancel-selection", kinds = {},
    otherwise = function()
        ravel.run_harness { harness = "cancel", args = ravel.array() }
        return ravel.refuse {
            code = "unexpected_return",
            message = "The call returned without cancellation.",
            remedy = "Check that the fake harness sent INT.",
        }
    end,
}
```

**`bin/cancel-selection`**

```sh
#!/bin/sh
set -eu
kill -INT "$PPID"
while :; do sleep 1; done
```

**Command**

```console
$ mkdir -p home/.config/ravel tmp && chmod +x bin/*
$ cp settings.json home/.config/ravel/settings.json
$ env -i HOME="$PWD/home" TMPDIR="$PWD/tmp" PATH="$PWD/bin:$PATH" ravel start-session --kind check --config config.lua --prompt 'No managed process should launch.'
```

**Standard output**

```text
```

**Standard error includes**

```text
ravel: refused (selection_cancelled, stage evaluation): selection with the configuration script <scratch>/work/config.lua was cancelled by SIGINT: worker teardown was attempted and nothing was launched
```

**Exit status**

```text
130
```

Here `<scratch>/work` stands for the example's directory. In your shell, the
line shows the absolute path of your `cancel-selection` directory. The
details of worker teardown can change from run to run. Thus, the transcript
claims only the stable diagnostic line.
Here, the diagnostic's “nothing was launched” refers to the final managed process.
The evaluation harness did run before cancellation.

The owner enables this call in the settings, with a named harness entry and
a run budget of one.
The run has no terminal, so its signal does not depend on keyboard input.
[Chapter 4](04-write-a-configuration-script.md#run-a-harness-during-evaluation)
explains the call's inputs and output.

The table follows this example to what the caller receives:

| Order | Who acts | What happens in this example |
|---|---|---|
| 1 | The caller | Runs `start-session` with the kind `check` |
| 2 | The configuration script | Calls `ravel.run_harness` for the harness entry `cancel` and waits |
| 3 | The Ravel CLI | Starts `cancel-selection` as a harness run |
| 4 | `cancel-selection` | Sends INT to its parent, the Ravel CLI |
| 5 | The Ravel CLI | Attempts to stop and reap the harness run, then the worker. It launches no managed process. |
| 6 | The Ravel CLI | Writes `selection_cancelled` on standard error. The caller receives no result and status 130. |

The whole deadline uses the same stop order as cancellation.
Cleanup takes additional time. If the Ravel CLI consumes a cancellation
signal before its final decision, cancellation has priority over the deadline.
The Ravel CLI still reports the earlier failure.

When Ravel stops an LLM call, it ends only the local work. A model service can still complete
a request that it already accepted.

During supervision, a cancellation stops the group of the managed process.
Ravel attempts the reap, the terminal recovery and the temporary cleanup
before it reports the signal. Ravel returns no result to the caller, even when
it already received a result. A cleanup failure does not change the
cancellation into success. Ravel reports the failure together with the
cancellation.

The supervision sequence shows why a cancellation returns no result to the
caller, even after the managed process sent a result. The result reaches the
temporary result channel, but Ravel does not write it to standard output. The runner
runs inside the Ravel CLI. The group of the managed process includes the
descendants that stay in that group. The cleanup steps in the figure are
attempts, and Ravel keeps their failures as diagnostics.

![The managed process sends candidate through end-session. Then it sends INT to the Ravel CLI. The Ravel CLI attempts group shutdown, reap, terminal recovery and temporary cleanup. It returns no result to the caller and reports cancellation, even if cleanup fails.](figures/supervision-cancellation.svg)

*Figure: Cancellation suppresses the sent result, even when cleanup fails.*

[Open the supervision cancellation sequence at full size](figures/supervision-cancellation.svg).

Run the next example in the directory `cancel-session`. Steps 1 and 2 are
`mkdir -p ~/ravel-chapter-5/cancel-session/bin` and
`cd ~/ravel-chapter-5/cancel-session`. You save `settings.json` and two other files. `config.lua`
selects `cancel-after-result` for every request. `bin/cancel-after-result` is
the fake agent.

The command block prepares the directories and copies the settings, as in
`prompt-and-data`. Its final line gives the prompt with `--prompt` and gives
no caller data.

Complete example: the program sends a candidate result and sends INT
directly to the Ravel CLI. Then it runs until the Ravel CLI stops the
job.

**`settings.json`**

```json
{"skills":{"schemaVersion":2,"defaults":false}}
```

**`config.lua`**

```lua
return {
    contract = 1, version = "cancel-session", kinds = {},
    otherwise = {
        program = "cancel-after-result", args = {},
        provider = "local", model = "fake", effort = "none",
        reason = "Cancel after a sent result",
    },
}
```

**`bin/cancel-after-result`**

```sh
#!/bin/sh
set -eu
ravel end-session -- "candidate"
kill -INT "$PPID"
while :; do sleep 1; done
```

**Command**

```console
$ mkdir -p home/.config/ravel tmp && chmod +x bin/*
$ cp settings.json home/.config/ravel/settings.json
$ env -i HOME="$PWD/home" TMPDIR="$PWD/tmp" PATH="$PWD/bin:$PATH" ravel start-session --kind check --config config.lua --prompt 'Show cancellation after a sent result.'
```

**Standard output**

```text
```

**Standard error includes**

```text
ravel: refused (session_cancelled, stage exec): session selected by <scratch>/work/config.lua was cancelled by SIGINT
```

**Exit status**

```text
130
```

Here `<scratch>/work` stands for the example's directory. In your shell, the
line shows the absolute path of your `cancel-session` directory.

The program sent `candidate`, and Ravel received it. Then INT reached the
Ravel CLI. Ravel attempted to stop the group and to complete cleanup. Then it
wrote `session_cancelled` on standard error. The caller receives no result and
status 130, although a program sent a result.

A signal that you send to the Ravel CLI is different from Ctrl-C at the
terminal. After Ravel lends the terminal, the group of the managed process is
the foreground group of the terminal. Ctrl-C then makes the terminal send INT
to that group, not to the Ravel CLI. If only that group receives INT and
exits with no sent result, the Ravel CLI reports `session_result_missing`
with status 1. It does not report cancellation with status 130.

An interactive program can also handle or ignore the keyboard signal itself.
Use the status and the diagnostic of the Ravel CLI. Do not infer the outcome
from the key that you pressed. [Chapter 9](09-jobs-signals-and-the-terminal.md#preserve-the-entry-signal-state) explains signal inheritance and
[terminal recovery](09-jobs-signals-and-the-terminal.md#lend-and-recover-the-terminal).

Fragment: run an interactive route and press Ctrl-C at the terminal. This
fragment omits the configuration script, the interactive program and the physical
interaction with the terminal. It is not one of the complete examples of this
chapter and has no directory. The automated examples do not test keyboard
delivery or foreground recovery.

```sh
ravel start-session --kind interactive --config config.lua --prompt-file prompt.txt
```

## Know when Ravel cannot guarantee cleanup

What can an unsuccessful invocation leave behind? Ravel's cleanup guarantee
does not apply under the conditions in this table. Use the table to decide
what the caller examines after such an invocation:

| Condition | Consequence |
|---|---|
| Code that runs as the same user makes unauthorised changes to the result channel or the installation. | Private paths and the inherited session-result context keep ordinary sessions apart. They are not a defence against hostile code of the same user. The worker identity check confirms that the re-executed binary reports the expected build. It does not check a trusted signature. |
| The Ravel CLI stops abruptly, for example because of KILL. | It cannot complete supervision or cleanup. The group of the managed process and the temporary directories can remain. There is no successful completion and no persistent recovery record. |
| A managed descendant deliberately leaves its process group. | It is outside the cleanup guarantee of that group. The absence of the group does not prove that the detached process is gone. |
| An evaluation harness run starts a descendant that leaves its process group. | Cleanup of the run does not reach that descendant. The configuration worker itself starts no program. |
| Another process changes the foreground group of the terminal during recovery, or the system gives a recorded group ID to an unrelated group. | Recovery assumes two conditions between the runner's check and its handback. No other process or thread changes the foreground group. No unrelated group gets the recorded group ID. Ravel reports a failed handback. Do not treat a launch failure as proof that Ravel restored the terminal. [Chapter 9](09-jobs-signals-and-the-terminal.md#lend-and-recover-the-terminal) explains the conditions. |
| The host is different from the measured platforms. | The project measured how Ravel handles inherited signal settings, cancellation, cleanup and terminal recovery. It measured them on aarch64 macOS and aarch64 GNU/Linux. The project built Ravel for x86_64 GNU/Linux and ran it only under emulation. Native x86-64 qualification is not complete. These checks do not cover all combinations of kernel, libc and compiler. |

Chapter 2 explains these [trust limits](02-actors-and-words.md#trust-limits).
[Ravel issue 1](https://github.com/Linkuistics/Ravel/issues/1) tracks the
native x86-64 qualification.

The examples in this chapter check the choice
of command, the delivery of the result and the status. They do not show the
behaviour of real agents, interactive terminal operation or whether a new
reader can use the book.

## Check your caller before real use

In short, the caller runs `ravel start-session` with a kind, a prompt and
optional caller data. The configuration script selects a program, and the
Ravel CLI tells the caller about that choice in the routing notice on
standard error. Ravel launches the program with a new path in
`RAVEL_EXIT_FILE`. A program in the session sends one result to that path
with `ravel end-session`. Ravel stops the program and its process group,
completes cleanup and writes the result unchanged on standard output.

The status of `start-session` tells the caller whether it can use that
result. In the review, the orchestrator received `changes-needed` with
status 0. Thus, it read `review-notes.md` and requested a `fix` session. The
meaning of `changes-needed` came from the orchestrator's own prompt, not from
Ravel.

Before your program runs sessions with real harnesses, check each of these
points with fake agents:

| Point to check | What a good caller does |
|---|---|
| The prompt | Tells the LLM how and when to run `ravel end-session`, with the permitted result values |
| The status | Uses the result only after status 0 from `start-session` |
| The result bytes | Redirects standard output to a file when trailing newlines are important |
| A missing result | Treats status 1 as no result, not as an empty result |
| Standard error | Keeps it as a mixed diagnostic stream, and takes no line as proof of what Ravel wrote |
| A cancellation | Treats 129, 130, 143 and termination by a signal as no result |
| A nested session | Sends its own result after the inner session returns |
| The harness sandbox | Selects the sandbox of each harness in the configuration script, because Ravel restricts no path |

[Chapter 6, “Reference”](06-reference.md), gives the reference entries for the
inputs and outputs that this chapter teaches.
