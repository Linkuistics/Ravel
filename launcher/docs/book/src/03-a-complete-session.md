# A complete session, end to end

In this chapter, you run one
[session](02-actors-and-words.md#caller-and-owner), one run of
`ravel start-session`, on your own computer. The session uses a small
[configuration script](02-actors-and-words.md#caller-and-owner), the Lua file
that chooses the program, and a fake agent. Then you follow the request
through selection, launch, the sent result and cleanup. During
**selection**, the script chooses what to run or refuses the request.

You act as both [owner and caller](02-actors-and-words.md#caller-and-owner).
The owner controls the configuration of Ravel, and the caller requests the
session and interprets its result. You write the rule in the configuration
script, supply the prompt and choose the result that you expect. The fake is
an ordinary shell program. It needs no model service or agent account.

The fake is the **managed process**, the program that the configuration script
selects.
Its **process group** holds it and the descendants that stay in that group.
Ravel can signal all members together. To **reap** its child, Ravel collects
the child's exit status from the operating system.

The example returns `finished`. In chapter 1, the review prompt permitted
`approved` and `changes-needed`, and the orchestrator had an action for each
value. Here, the prompt permits one value, and your action as the caller is to
check the exit status and read `finished`. That word is your convention, not a
Ravel command to continue or stop other work. Ravel returns this word only after it
reaps the [managed process](02-actors-and-words.md#the-managed-process-and-its-result),
the whole process group is gone and cleanup succeeds. `start-session` exits
with status 0 only if its final write to standard output also succeeds.

## Install Ravel and check its version

These instructions cover the combined package from Ravel 2.1.
If you read a checkout before the release, check that Homebrew offers
that version before you change any links.

Ravel 2.1 supplies three commands. Use `ravel` to run a session.
[Grove](https://github.com/Linkuistics/grove) is a caller that manages a tree of tasks. Its driver, `grove`,
and its task tool, `grove-llm`, come with Ravel.

Keep your `.grove/` task directory. The disabled Homebrew entry for `grove` directs you
to Ravel. It prevents a new installation of the separate package.

Use Homebrew on aarch64 macOS, aarch64 GNU/Linux or x86_64 GNU/Linux.
Homebrew puts links to the programs in a shared directory on your
`PATH`, for example `/opt/homebrew/bin` on aarch64 macOS. Only one
package can own each link. If the old Grove still owns `bin/grove`,
an upgrade can leave you without a shared `ravel` command.

The [platform evidence in chapter 1](01-what-ravel-is-for.md#see-what-we-tested-and-what-remains-unchecked)
separates the measured aarch64 macOS and aarch64 GNU/Linux targets from
x86_64 GNU/Linux. For x86_64 GNU/Linux, the only execution evidence comes from
emulation. [Chapter 11, “Deliver Ravel”](11-deliver-ravel.md), gives the installation and target
details.

| What you have | Section to read |
|---|---|
| Neither package | [Install the three commands](#install-the-three-commands) |
| Ravel 2.0 alone or with separate Grove | [Prepare the upgrade](#prepare-the-upgrade) |
| An incomplete upgrade | [Recover the links](#recover-the-links) |

### Install the three commands

Fragment for a fresh installation. This block omits Homebrew setup and
the installation output.

```sh
HOMEBREW_NO_INSTALL_CLEANUP=1 brew install linkuistics/taps/ravel
ravel --version
```

The full name tells Homebrew to add the tap `linkuistics/taps` if
necessary. A tap supplies formulae, the instructions that Homebrew runs to
install packages. With the full name, you trust only the named formula.
Homebrew records that choice for later upgrades. See Homebrew's
[Tap Trust](https://docs.brew.sh/Tap-Trust#installing-from-a-tap) rules.

Go to [Check the installation](#check-the-installation). You need no
personal configuration for the first session.

### Prepare the upgrade

Pause automatic upgrades and new launches. Let all drivers and sessions
finish. Wait for their supervisors to reap them. Each session needs
its original executable to end. Use a separate terminal for the upgrade.
Keep all old versions, snapshots and caches until the checks pass.

Save your settings, the values in `settings.json`, and your scripts,
imports and plugin registrations. Record the package list and where the
links point. Use the same shell for the rest of the upgrade. The first
command of the fragment below stops automatic cleanup for Homebrew commands
in that shell.
[Chapter 11](11-deliver-ravel.md#keep-each-old-keg-for-its-active-readers)
explains how to protect old versions from later cleanup.

Fragment for the inventory. This block omits the backup of your files.

```sh
export HOMEBREW_NO_INSTALL_CLEANUP=1
prefix="$(brew --prefix)"
brew list --versions
brew list --installed-on-request
ls -l "$prefix/bin/ravel" "$prefix/bin/grove" "$prefix/bin/grove-llm"
ls -l "$prefix/opt/ravel" "$prefix/opt/grove"
ls -la "$prefix/share/ravel/skills"
```

Some paths can be absent. If another package owns a required name,
stop. Never overwrite its links.

Use the unversioned `ravel` formula. The old `ravel@2` stays at 2.0.0.
If you used that formula, remove its directory from `PATH`. If you lack
unversioned Ravel and have no separate Grove, install unversioned Ravel.

| Installed packages | Next action |
|---|---|
| Unversioned Ravel alone | Run `brew upgrade ravel`. On success, [move your configuration](#move-your-configuration). |
| Ravel and separate Grove | [Release Grove's links](#release-groves-links) first. |

### Release Grove's links

Keep the separate package for recovery. Remove the request for Grove
from your Brewfile or mise package list. Keep Ravel there.
If Grove installed Ravel as a dependency, run
`brew tab --installed-on-request ravel`. Check that
`brew list --installed-on-request` now includes Ravel.

Remove only the old `writing` plugins that you registered. Do this while
their files still exist. A harness is an agent program, such as Claude Code
or Codex, in which an LLM works on a prompt. For each harness, remove the
plugin before its marketplace. Check each scope in which you installed it.

Fragment for the old registrations. This block omits checks for other
scopes. Run only the commands for your registrations.

```sh
claude plugin uninstall technical-communication-hooks@writing-hooks
codex plugin remove technical-communication@writing-hooks
claude plugin marketplace remove writing-hooks
codex plugin marketplace remove writing-hooks
```

If you linked `~/.pi/agent/extensions/technical-communication.ts`,
remove that link only if it points to the old `writing` skill source.
A skill source is a directory of skills, which supply instructions to a
harness. Pi has no replacement extension. Keep your logs and off switch.

Run `brew unlink grove`. Check that both Grove command names and its six
skill links are free. Then run `brew upgrade ravel`. On any error, stop
and [recover the links](#recover-the-links). Keep launches paused until
you check the complete set of skills.

### Move your configuration

Homebrew leaves your scripts and settings to you. Keep one default
script in `~/.config/ravel`. If both `config.lua` and `config.rhai` are
there and the command has no `--config`, Ravel refuses with
`config_conflict`. Save the other script and
its helpers outside that directory. Keep relative imports together.

Rhai is the script language of Ravel 2.0. You can keep a Rhai script
in 2.x and move to Lua before a later major release removes Rhai.
[Chapter 4](04-write-a-configuration-script.md) covers the change of
language. Check the `skills` object in `settings.json` for your script.

| Script | What to change |
|---|---|
| `config.rhai` | Keep script schema 4 and `skills.schemaVersion` 1. Omit `sources` for installed sources. An explicit array replaces them all. An empty array disables them. Update source IDs and absolute paths together. |
| `config.lua` | Use `skills.schemaVersion` 2. Configured sources add to installed defaults. Set `defaults` to `false` to exclude the installed defaults. |

For a Rhai import, expand `$(brew --prefix ravel)/libexec/ravel-policy`
in your shell and use the absolute path in the script. The old review
examples and provenance wrapper are gone. An import from
`examples/grove-review` gives `config_import_failed`. Use
`examples/grove-static`, replace its example wrappers and models and
select the review command for each kind.

A skill supplies instructions to a harness. Its skill identifier names its
source, a colon and its bare name, for example `process:recording-decisions`.
Check mandatory files in Rhai. In Lua, check skill selections and lists of
bare names, the names without the source.

| Earlier reference | Replacement |
|---|---|
| `grove-core` and `writing` | Use `looper` and `communication` respectively. Include `process` for skills such as `process:recording-decisions`. |
| Mandatory file for controlled English under `writing` | Use source `communication` and path `craft/writing-in-controlled-english/SKILL.md`. |
| `configure-grove` | Use `looper:configuring-grove-session-launches`. |
| `design:*` | This selects the experimental skill `design:decomposition-design` too. Its evaluation is incomplete. Name individual skills to omit it. |

A hook runs a check at an event such as a question. To request the
checks, apply `communication:writing-in-controlled-english` in Lua.
The route, the choice of program and how to run it, determines whether
Ravel can deliver those hooks.

| Route | What happens when you apply the skill |
|---|---|
| Harness route to Claude Code | Ravel builds the command and supplies the hooks. Check that the harness runs them. |
| Command route to Pi | Your script supplies the command and arguments. Ravel cannot supply hooks on a command route. It refuses with `skill_hook_unsupported`. |

To offer the text alone, make the skill available. Rhai directory
delivery alone activates no hooks.

For `config_invalid`, check for a repeated reference in one field.
For `skill_not_found`, correct the name or restore its source.

### Check the installation

Check that all three commands come from the same installed version,
which Homebrew calls a keg. A version number alone cannot prove this.
Both the separate and bundled Grove commands report 22.15.0.

The directory that `brew --prefix ravel` prints contains the
[Ravel CLI](02-actors-and-words.md#evaluation-and-supervision), `bin/ravel`.
That executable contains the Lua and Rhai engines. Ravel runs
a second copy of that executable as a separate
[configuration worker](02-actors-and-words.md#evaluation-and-supervision).
It evaluates your script. You install no separate worker or language runtime.

Fragment for the package checks. This block omits the comparison with
the release and the tests of your routes.

```sh
brew test linkuistics/taps/ravel
prefix="$(brew --prefix)"
keg="$(realpath "$(brew --prefix ravel)")"
cat "$keg/share/ravel/notices/REVISION"
for command in ravel grove grove-llm; do
  command -v "$command"
  realpath "$prefix/bin/$command"
  "$prefix/bin/$command" --version
done
shared="$prefix/share/ravel/skills"
ls -la "$shared"
for source in communication design engineering looper process requirements research; do
  realpath "$shared/$source"
done
```

Compare `REVISION` with the revision of the release. Each shell command
must use the shared link to its program in `$keg/bin`. Each of the seven
source links must point to `$keg/libexec/skill-sources/ID`, where `ID`
is the source name. Check for obsolete `grove-core` and `writing` links,
even broken ones. Other packages must keep their original sources.

If you moved a configuration, test it with stand-ins for the real
harnesses. Use a static route, one that chooses a command without
an LLM call, a question to a model. Replace `impl` with a kind in your script.

| Configuration | Check before you resume |
|---|---|
| Rhai | Run `ravel skills resolve --json`. Test the route that uses the import. |
| Lua | Run `ravel inspect-config --json` and `ravel preview-session --kind impl --prompt probe --json`. Check the command, skills, limitations and hook handlers. Preview cannot prove that a hook stops a question. |
| Grove | Use stand-ins in a disposable task tree. Check that the driver starts a session and the stand-in can resolve its task. <!-- tc: depart synonym-rotation because launch names the creation of the managed process, while start names another process or step --> |

A driver or session can still need files from the old Grove keg.
Wait until each such process exits and its supervisor reaps it.
After all checks pass, run `brew uninstall grove` if you still have
the separate package.
Repeat the checks. Keep your source checkouts and `.grove/` intact.
Continue with [Check the book version](#check-the-book-version).

### Recover the links

Pause launches and follow the [upgrade precautions](#prepare-the-upgrade).
Check which versions remain and which package owns each link. The project tested
these cases between Homebrew commands on a private macOS candidate.
The tests did not interrupt Homebrew inside a command.

| What you find | How to recover |
|---|---|
| Grove has no links and Ravel is still at 2.0.0 | Run `brew link grove` and check the old route. Unlink Grove again before another attempt. |
| Homebrew installed 2.1.0 but `bin/ravel` is absent and Grove still has links | Check the package requests and plugin registrations. Run `brew unlink grove`, then `brew link ravel`. A second `brew upgrade ravel` can report that 2.1.0 is current and leave the link absent. |
| Another package owns a required path | Leave its link intact. Resolve the conflict with its owner before you retry `brew link ravel`. |
| Ravel 2.1.0 has links but verification stopped | If you kept both old packages, use the temporary return procedure below. Otherwise complete the switch to 2.1.0. |

For a temporary return, run `brew unlink ravel`, then `brew link grove`.
Restore the saved configuration. Put `$(brew --cellar)/ravel/2.0.0/bin`
first on `PATH` in this shell only. Check absolute paths separately.
The link `opt/ravel` still names 2.1.0. If necessary, restore the saved
plugin registrations against the old Grove keg.

To resume, remove those registrations again and restore `PATH`.
Unlink Grove and link Ravel. If 2.0.0 is gone, use the installed 2.1.0
keg. You need no new installation of Grove. After you restore the new
links, [move your configuration](#move-your-configuration) and repeat
the checks.

### Check the book version

Before you use the examples in a release, compare the output of
`ravel --version` with the version line below. In a checkout between
releases, this line can still name the last release. The combined
package and Lua examples require Ravel 2.1 or later.

```text
ravel 2.0.0
```

The release procedure writes the version of the release into that line. If
the line has a placeholder, this copy of the book is not from a release. If
the two versions are different, open the book for your installed version from
[the release list on GitHub Pages](https://linkuistics.github.io/Ravel/).
The release procedure keeps each release's book in its own directory there.

Ravel 1.1.0 was the first release that carried the book. A copy of the book
from a checkout between releases has the placeholder or the version of the
last release. Its text can describe changes that no release has yet.
[Chapter 11](11-deliver-ravel.md#keep-the-book-with-its-release) explains the
version line and the address of each release's book.

## Run the first session

The example of this chapter is the first session. Its directory is
`~/ravel-first-session`, in your home directory. It holds a configuration script that selects one fake
agent for the kind `demo`. The fake prints the prompt that it receives and
sends the result `finished`.

When you finish the steps, the directory holds these paths:

```text
~/ravel-first-session/
├── config.lua         you save it
├── bin/               you make it
│   └── fake-agent     you save it
├── home/              you make it
│   └── .config/ravel/settings.json  you save it
└── tmp/               the command makes it
```

Each path has one purpose in the session:

| Path | Who makes it | Purpose |
|---|---|---|
| `config.lua` | You | The configuration script. The option `--config config.lua` selects it. |
| `bin/fake-agent` | You | The fake agent, a shell script that the configuration script selects. It takes the place of a harness. |
| `home/.config/ravel/settings.json` | You | Settings for this example. The example excludes installed skill sources and selects no skills. The fake receives only your prompt. |
| `tmp/` | The command | A private temporary directory. Ravel makes the result channel of the session here. |

Choose a new directory for this example. Check for a `.ravel` directory
there and in each parent up to the filesystem root. Ravel looks for
project skills even when you name the script with `--config`. The
example trusts no projects. Even an empty `.ravel` causes
`project_untrusted` in this case. If you find one, choose another
location and change both paths below.

Do these steps in the shell where `ravel --version` succeeded:

1. Make the example directory, `bin` and `home/.config/ravel`. Then `cd` into
   the example directory. The fragment after these steps gives the two commands.
2. Save the three files of the complete example at their labelled paths. Each
   label is a path in `ravel-first-session`.
3. Type the command of the complete example without its first `$ `, which
   stands for the prompt of your shell.
4. Run `echo "$?"` immediately after the command to see its exit status.
   Compare the output and the status with the example.

Fragment: make the example directory and `cd` into it. This block omits the
three files, which you save next. The book checker makes its own directory for
each example and does not run this block.

```sh
mkdir -p ~/ravel-first-session/bin ~/ravel-first-session/home/.config/ravel
cd ~/ravel-first-session
```

The `~` stands for your home directory, so these commands work from any
current directory.

Complete example: pass a prompt through a small configuration script to a
fake agent. The fake prints the prompt and sends `finished`.

**`home/.config/ravel/settings.json`**

```json
{"skills":{"schemaVersion":2,"defaults":false}}
```

**`config.lua`**

```lua
return {
    contract = 1,
    version = "first-session",
    kinds = {
        demo = {
            program = "fake-agent",
            args = { ravel.prompt },
            provider = "local",
            model = "fake",
            effort = "none",
            reason = "Learn the session protocol without a model service.",
        },
    },
}
```

**`bin/fake-agent`**

```sh
#!/bin/sh
set -eu
printf 'fake-agent received: %s\n' "$1"
ravel end-session -- "finished"
```

**Command**

```console
$ mkdir -p home tmp && chmod +x bin/fake-agent && env -i HOME="$PWD/home" TMPDIR="$PWD/tmp" PATH="$PWD/bin:$PATH" ravel start-session --kind demo --config config.lua --prompt 'Print this prompt, then call ravel end-session -- "finished".'
```

**Standard output, without a final newline**

```text
finished
```

**Standard error includes**

```text
ravel: starting provider local, model fake, effort none for kind "demo"
fake-agent received: Print this prompt, then call ravel end-session -- "finished".
```

**Exit status**

```text
0
```

In your terminal, the lines of standard output and standard error appear
together. The book shows each stream in its own block. Ravel writes the
lines of the second block before the result.

What did the command do? It is one line with three commands, joined by `&&`.
Each command runs only if the command before it succeeded. These are its
parts:

| Part of the command | What it does in `ravel-first-session` |
|---|---|
| `mkdir -p home tmp` | Makes `home` and `tmp`. With `-p`, `mkdir` gives no error when they exist already. |
| `chmod +x bin/fake-agent` | Makes the fake executable, so that Ravel can run it as a program |
| `env -i` | Runs the rest of the line with an empty environment. Your own variables, such as a `RAVEL_EXIT_FILE` of an enclosing session, do not enter the session. |
| `HOME="$PWD/home"` and `TMPDIR="$PWD/tmp"` | Give Ravel the private directories. Your shell expands `$PWD` before `env` runs, so each value is an absolute path. |
| `PATH="$PWD/bin:$PATH"` | Puts `bin` first on the search path. Your shell expands `$PATH` before `env -i` clears the environment, so your installed `ravel` stays on the path. |
| `ravel start-session` | Asks Ravel for one session |
| `--kind demo` | Selects the `demo` entry in `kinds` |
| `--config config.lua` | Selects the configuration script of the example, relative to the current directory |
| `--prompt '…'` | Gives the caller's prompt. The script passes it unchanged to the fake. |

With the private home, Ravel does not read your usual settings. The
`skills` object uses version 2 for Lua. Its `defaults` field excludes
the installed sources here. The private home contains no owner skills.
The script selects no skills, so Ravel adds no instructions to the prompt.

The option `--config` tells Ravel to use the file in the example directory.
Without it, Ravel finds no script in this private home or in a project.
It reports `config_missing` and exits with status 3.

<!-- tc: depart synonym-rotation because the start of a shell prompt is a text position, not a process launch -->
Ravel writes the result unchanged to standard output. Here, the output is
the eight bytes `finished`. Ravel does not interpret the result and adds no
newline. Thus, in an interactive shell, the next prompt starts on the same
line, unless the shell itself marks or supplies the missing newline.

The standard-error block shows the two stable lines. It does not promise
that the stream contains only those lines. Ravel can also report cleanup operations
with details, such as process IDs, that are different in each run.

<!-- tc: depart synonym-rotation because confirmation establishes completed cleanup, while the caller checks an exit status -->
On macOS, an attempt to stop a group whose members already exited can report
`Operation not permitted`. Ravel writes that report to standard error. It
allows success only after it confirms the reap, the terminal recovery and the
absence of the group. A report alone does not prove success or failure. Check
the exit status of `start-session`.

The fake's `printf` writes to its own standard output, but the line appears
on the caller's standard error. Ravel uses the caller's standard output only
for the [opaque result](02-actors-and-words.md#the-managed-process-and-its-result).
Before the launch, Ravel redirects the standard output of the managed process
to the caller's standard error.

The fake does not interpret the prompt. Its
author wrote the fake to run `end-session`, which is the action that the
prompt requests. Ravel does not understand that instruction and does not add it.

The caller's [kind](02-actors-and-words.md#caller-and-owner) names the
sort of work. Here it is `demo`. The entry for `demo` tells Ravel to run
the fake. This script has only one entry.

What did the configuration script choose? Look at the first line on standard
error. This line is the **routing notice**. The Ravel CLI writes it on your
standard error after the script selects a program and before the launch. It
tells you, the caller, which provider, model and effort the script chose, and
for which kind. The values come from the labels of the command route.

The program, its arguments and the labels together form a
**command route**. Ravel gets them from the entry for `demo`.

| Field | Value in this example | Effect |
|---|---|---|
| `program` | `fake-agent` | Names the program to execute |
| `args` | `{ ravel.prompt }` | Passes the unchanged prompt as one argument |
| `provider` | `local` | Describes the provider in the routing notice |
| `model` | `fake` | Describes the model in the routing notice |
| `effort` | `none` | Describes the effort in the routing notice |
| `reason` | `"Learn the session protocol without a model service."` | Explains the choice in the JSON form of the routing notice |

On this command route, `provider`, `model` and `effort` only report
the choice. Put any program options in `args`. On a harness route,
Ravel builds the arguments for the model and effort.

Lua is the script language that Ravel includes. The braces in
`return { ... }` enclose a table, a set of fields. The field
`contract = 1` identifies the interface that Ravel must use.
The field `version` names this revision of your script.
The table `kinds` holds a table for each kind that you define.

In `args`, the braces give a list with one item. The marker
`ravel.prompt` tells Ravel where to put the prompt after it prepares
any skill instructions. Here the fake gets the exact text that you typed.
[Chapter 4](04-write-a-configuration-script.md) teaches the other fields.

## Check the request and evaluate the configuration script

The Ravel CLI first reads the settings and the command-line inputs and checks
the configuration script. `--config config.lua` names a file relative to the
caller's working directory. Ravel resolves its real path and requires a
readable regular file. It does not search the caller's repository for a
different configuration script. Settings still come from `$HOME/.config/ravel/settings.json`, even
when `--config` is present.

The other settings use their defaults. Ravel still checks project trust.

The Ravel CLI starts a second copy of its own executable, the Lua worker, in
the worker's empty private directory. The Lua worker is the configuration
worker that evaluates a Lua configuration script. At the deadline, the Ravel
CLI ends evaluation and can signal the separate worker. A kernel stall can
delay the worker's exit. A memory or stack failure in the script ends only
the worker.

The Ravel CLI checks the identity of the worker before it sends the evaluation
request. The worker receives an empty environment and no
[session-result context](02-actors-and-words.md#three-different-types-of-information),
the `RAVEL_EXIT_FILE` path with which a program sends the session result.

The Ravel CLI reads `config.lua` and sends the source to the worker.
The worker evaluates the script and finds the entry for `demo`.
The caller supplies no
[selection context](02-actors-and-words.md#three-different-types-of-information),
the optional JSON data that can inform the choice.
This script needs no files or advice from a model.

The worker sends its response through a private socket. The Ravel CLI
checks the metadata of the script and the selected command. It prepares
the arguments for the fake.

The worker and the managed process have different roles in this example:

| Property | Lua worker | Managed process |
|---|---|---|
| Purpose | Evaluate the configuration script | Execute the selected command |
| Working directory | Starts in a private directory. The script cannot read files directly or change that directory. | Starts in the caller's working directory |
| Session-result context | None | Receives its own `RAVEL_EXIT_FILE` path |
| Response to Ravel | Route or refusal through a private socket | Opaque result through the [result channel](02-actors-and-words.md#the-managed-process-and-its-result) |

After the response, the Ravel CLI confirms that the worker ended and that the
Ravel CLI reaped it. It also removes the private directory of the worker.

Next it checks the Lua skill selection. This example needs no skills.
Then it finds the selected executable and can launch it.
Any host call also ends before that launch. If
the worker cleanup fails, Ravel does not launch, even after a valid response.

Here, Ravel searches the caller's `PATH` for `fake-agent`. The first directory
in that `PATH` is the `bin` directory of the example. The selected program
starts in the caller's working directory. Ravel executes the selected program
and argument list directly. It does not use shell expansion, and it does not
split the prompt into words. The fake still runs in a shell, because its
first line, `#!/bin/sh`, tells the operating system to run the file with
`/bin/sh`.

## Launch the managed job

After selection, Ravel makes a new
[result channel](02-actors-and-words.md#the-managed-process-and-its-result).
This channel is a private temporary directory and a path where a program can
send a result. Ravel puts that path in the `RAVEL_EXIT_FILE` environment
variable of the managed process. This path is the session-result context of
the managed process. Here, the managed process is the fake agent.

How does `end-session` find that path later? Each child process gets a copy
of the environment of its parent, unless the parent changes it. The fake
starts `ravel end-session` as its child, so that command inherits the same
`RAVEL_EXIT_FILE`. In a real run on macOS with `TMPDIR=/tmp`, the path was
`/private/tmp/ravel-session-mlcN86/signal-c7d5f2eed4198eb768996f7b4868bbcc`.
The random parts change in each run. The `PATH` of the example also lets the
fake find the same installed `ravel` for `end-session`.

The [runner](02-actors-and-words.md#evaluation-and-supervision) in
Ravel launches the managed process in a process group of its own. A
**process group** is a set of processes. A program can send one signal to all
processes in the group. A child inherits the group of its parent unless it moves to another group.
Thus, with one signal to the group, Ravel can stop the fake and each
descendant that stays in that group.

The managed process and the members of its group form the **job** that Ravel
supervises. Here, “job” has its job-control meaning: a process group that a
program controls as one unit. Ravel stays the parent of the managed process
while it supervises the process. `start-session` does not replace itself with
the selected program.

The new process group does not make a new Ravel session or a new POSIX
session. It also does not make a new login. The table compares the
group with the two sessions:

| Unit | What it means | In this example |
|---|---|---|
| Ravel session | One `start-session` invocation | Covers selection, the managed job and cleanup |
| Process group | Processes that can receive a signal as one group | The managed process leads a new group |
| POSIX session | An operating-system unit that job control uses | The managed process stays in the caller's POSIX session |

This chapter writes INT, TERM, HUP and KILL without the SIG prefix.
Other signal names keep that prefix. Code and diagnostic text keep their literal names.

If you start Ravel from an interactive terminal, one more group is important: the
**foreground process group** of the terminal. The controlling terminal sends
keyboard input to that group. It also sends the signals that the terminal
makes, such as INT from Ctrl-C, to that group.

If Ravel's own process group is the foreground group, Ravel saves the
terminal modes. Then it makes the group of the managed process the foreground
group. Ravel does these two steps before the managed process executes the
selected program. This book says that Ravel lends the terminal. The selected
program can then read from the terminal as a foreground job. If a different
job has the foreground, Ravel launches the program and does not lend the
terminal.

If Ravel lent the terminal, it checks the foreground group after the
fake exits normally.

| Group in the foreground | What Ravel does |
|---|---|
| The fake's group | Ravel takes the terminal back. |
| Ravel's group | Ravel already has the terminal. |
| Any other group | Ravel leaves that group in the foreground. It does not restore the terminal's saved modes. |

Ravel restores the saved modes only after it confirms that its own
group has the foreground.

The modes include options, such
as whether the terminal shows typed characters. This recovery is important
when a program changes the modes. The fake does not read input or change
terminal modes. The automatic example check runs without a terminal. Thus,
its transcript shows the choice of command and the delivery of the result,
not a change of the foreground group.

[Chapter 9, “Jobs, signals and the terminal”](09-jobs-signals-and-the-terminal.md#lend-and-recover-the-terminal), gives the terminal rules. These
rules include, for each case, the process group from which Ravel recovers the
terminal. [Chapter 9](09-jobs-signals-and-the-terminal.md#preserve-the-entry-signal-state) also gives signal masks and [failure guarantees](09-jobs-signals-and-the-terminal.md#know-the-guarantees-and-their-limits).

## Send the result and finish the job

The fake prints its argument and calls `ravel end-session -- "finished"`.
That command reads the inherited `RAVEL_EXIT_FILE` path. It reads no
configuration and needs no session ID. It writes the complete value into a
temporary file. Then it sends the value into the result channel, but it does
not replace a result that is already there. Ravel keeps the first complete
result that it receives.

Follow that command to its result. When `end-session` sends the result, it
asks the Ravel CLI to end the session. Ravel then stops the fake and the rest
of its process group. After cleanup, `finished` becomes the result of
`ravel start-session`.

The request does not mean that the job already ended. Also,
`end-session` does not wait for the cleanup of the enclosing session. In this
fake, the shell script has no more commands, so it exits.

A managed process can continue to run after it sends the result. The runner
then uses these stages. [Chapter 9](09-jobs-signals-and-the-terminal.md#follow-the-escalation-after-a-result) gives the exact times.

| Stage | When it starts | Runner action |
|---|---|---|
| Grace period | The runner detects the sent result | Allows time for the managed process to exit |
| TERM | The managed process still runs after the grace period | Sends TERM to the process group, then allows a second grace period |
| KILL | The managed process still runs after the second grace period | Sends KILL to the process group |

The exit of the managed process does not complete the cleanup. Before it
reaps the direct child, Ravel stops the members of the process group that
still run. To **reap** a finished child, the parent collects its exit status. This
action also releases the last record of that child in the operating system.

The managed process leads its group. Thus, the ID of the group is the PID of
the managed process. The operating system does not use that PID again until
Ravel reaps the process. Thus, Ravel sends the last group signals before the
reap, so that they cannot go to an unrelated group that took the same ID.

Then, if the runner lent the terminal, it recovers the terminal. It also
confirms that the process group is gone. The Ravel CLI checks and reads the
sent result. It removes the temporary directory of the result channel. Then,
before it writes to the caller's standard output, it checks the outcomes of
cancellation and cleanup. The appearance of the result file does not remove
any of these steps.

Success means that the result reaches the caller only after Ravel reaps the
managed process, the whole process group is gone and cleanup succeeds.
`start-session` exits with status 0 only if the final write also succeeds. If
the write fails, the caller can receive only the start of the result, and
the invocation fails. Thus, bytes on standard output alone do not prove success.

That guarantee is for the process group of the managed process. It does not
include these three cases:

- a descendant that leaves the group
- a descendant of an evaluation harness run that leaves its group
- a KILL that stops the Ravel CLI (the Ravel CLI cannot catch KILL)

The [trust limits in chapter 2](02-actors-and-words.md#trust-limits)
also explain why code that runs as the same user can change files or
launch unrelated processes. A
successful session shows that Ravel delivered a sent result after it confirmed
the cleanup. It does not show that the work that the prompt requests is
correct.

The sequence below shows two orders that Ravel guarantees. Worker
cleanup comes before the managed launch, and job cleanup comes before the
delivery of the result. The figure follows the successful path of this
chapter.

In this UML sequence, an X ends the pictured lifetime after confirmed reap or
removal, not at the instant that a process exits. The runner shares the Ravel
CLI's lifeline because it runs inside that process.

![The caller requests a session. The Ravel CLI checks the request, evaluates the configuration script in its Lua worker and confirms the cleanup of the worker. Then it launches the managed process, which sends the result to the temporary result channel. The Ravel CLI stops the group before it reaps the direct child, and recovers the terminal if it lent it. It confirms that the group is gone, reads the result, removes the temporary files and decides the final outcome. Then it returns the result unchanged to the caller.](figures/successful-session.svg)

*Figure: The sent result requests the end of the session. The final write of the
result requires successful cleanup and no cancellation.*

[Open the successful-session sequence at full size](figures/successful-session.svg).

In words, the Ravel CLI checks the request, the identity of the worker and
the response of the configuration script. Then it confirms the reap of the worker and the removal
of the private directory of the worker. It resolves the executable, makes
the result channel and launches the managed process. `end-session` sends the
value into that channel. It does not return the value to the caller.

The Ravel CLI stops the group of the managed process before the reap. It
recovers a lent terminal and confirms that the group is gone. It reads the
value and removes the temporary directory of the channel. Then it decides the
outcome. That decision uses any cancellation or cleanup problem. Then it
writes the value unchanged to standard output and flushes it.

The text above explains each stage. The figure does not show times or
individual system calls.

## Recognise the other outcomes

Refusal, cancellation, natural exit without a result and failure are normal
outcomes. Each one is different from the successful example and from the
others. A caller needs to recognise each one.

- A [refusal](02-actors-and-words.md#evaluation-and-supervision) occurs
  before the final managed launch. It occurs when the configuration script
  refuses the request, or when Ravel cannot accept the file, behaviour or
  data of the script. Evaluation harness runs can occur before the refusal.
  Ravel does not try a different route and returns no result to the caller.
- Cancellation by an INT, TERM or HUP signal can occur during selection or
  supervision. The session then returns no result to the caller, even if a
  program already sent a value.
- A natural exit without a sent result also returns no result to the caller,
  even when the managed process exits with status 0. An empty sent result is
  different. A program sent an empty value, and the session can succeed after
  cleanup.
- A failure of the worker, of supervision or of cleanup prevents success. A
  failure of the final write of the result also makes the invocation fail
  after cleanup.

Also, a managed process can send a result and later exit with a nonzero
status. That exit does not make the result invalid. Ravel checks the sent
result, cancellation and cleanup separately from the exit status of the
program. [Chapter 5](05-running-sessions.md#interpret-the-exit-status) teaches
the outcomes and their exit codes with examples.

The state machine below shows why a session with a sent value can end
without a successful result. It separates the phase in which work stops from
the outcome that the caller receives after the cleanup attempts.

![Selection allows a managed launch or stops before the launch. After selection or supervision, Ravel does the cleanup and decides the final outcome. Cancellation returns no result to the caller. Otherwise, a refusal, a natural exit without a sent result or a failure can stay the primary outcome. Only a valid result with a confirmed reap, the absence of the group and cleanup reaches the final write. A successful write and flush complete the session, and a failed write makes the session fail.](figures/session-outcomes.svg)

*Figure: The sent result, cleanup and the final write are separate
conditions of success. Cancellation returns no result to the caller, even after a program sends a value.*

[Open the outcome state machine at full size](figures/session-outcomes.svg).

In words, a refusal stops selection before the launch. Cancellation and
failure can stop selection or supervision. A natural exit without a sent
result is part of supervision, even if the managed process exits with status
0. On each path, Ravel attempts the necessary cleanup.

Then Ravel decides the final outcome, and cancellation has priority. If no
cancellation occurred, the outcome is the original refusal or failure. A
missing result is one of these failures. Ravel reports any further cleanup problems
next to that outcome. A cleanup failure
prevents success, even when everything else succeeds.

Only a valid sent value with no cancellation, a confirmed reap, confirmed
absence of the group and confirmed cleanup reaches the final write and flush. An
empty sent result is a value. A later nonzero exit of the managed process
does not, by itself, make the value invalid.

The machine shows the cleanup operations above as a group. It does not mean
that a failed cleanup completed. Its cancellation conditions apply until
Ravel decides the final outcome, and also at that decision. A signal that
arrives after that decision can still stop the Ravel CLI while it writes the
result. A failed write can leave only the start of the result on standard
output. [Chapter 8](08-follow-a-session-through-the-code.md#choose-the-final-outcome)
gives the full outcome decision.

To write rules in the configuration script beyond this single fake, continue with
[chapter 4, “Write a configuration script”](04-write-a-configuration-script.md).
To invoke Ravel from your own tool, continue with
[chapter 5, “Run sessions”](05-running-sessions.md).
[Chapter 8, “Follow a session through the code”](08-follow-a-session-through-the-code.md), follows this
same sequence into the implementation.
