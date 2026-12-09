This file describes what the driver, the `grove` program, does before, around
and after a session. A session reads it when the way that the driver launched
the session matters to its work.

## How the pick walks

The driver makes **one authoritative pick** per session, in its own process,
before the session exists. The pick is the first live leaf in a depth-first
**pre-order** walk of `.grove/`.

The walk visits the positioned children of each directory in the order of
their number prefix. When it meets a node directory, it walks that directory
whole before it goes on to the next child. It skips node files, terminal leaves
(`DONE` and `ABANDONED` alike) and foreign files. A `finish` leaf belongs to
the driver. The walk passes over it while any ordinary work is live. The
`finish` leaf becomes eligible once it is the only live leaf.

The first character of a foreign file's name is neither a digit nor an
underscore, as in a README file. A name whose first character is a digit or an
underscore, but which breaks the grammar, is not foreign. It is malformed, and
it stops every tree operation, as `task-format.md` states.

Nothing else changes the walk: no priority, no grouping, and no set of leaves
that must finish before the walk considers another. The driver hands you the
**stable handle** of that leaf as your mandate.

**Why a second walk can disagree.** `grove-llm pick` remains a diagnostic
command of the tree's interface. You or a human use it to see the leaf that a
walk would pick now. That is the same leaf that a person finds by eye in the
output of `find .grove`. The command does not pick the leaf of this session.

A leaf inserted while the driver launched your session can move the *path* of
your leaf. That insertion would make a second walk disagree with your mandate.
The mandate wins. The inserted leaf is the work of the next iteration of the
loop.

## What launched this session

Grove has no launch configuration. The driver finds the installed `ravel`
program once, and it runs that program for every session. Ravel holds the
owner's policy: the owner's configuration that decides how each kind runs. The
policy returns the command: the executable or wrapper and every argument. Those
arguments carry the harness, the model, the reasoning effort, and the approval,
permission and sandbox policy. Grove neither knows nor infers which harness it
eventually reaches.

Grove reads the kind of the selected leaf from the filename. It passes that
kind, the task file, the handle and the prompt to Ravel. The current directory
(`cwd`) of the request is the working-tree root. Grove passes no named
parameter.

The launch also has an exit directory, and Grove holds the result
that the launch writes on standard output. Both serve only the run, and neither
reaches the policy. The prompt carries what Grove has to say to the session.

**Nothing else routes a session**: nothing else decides the harness, the model
or the settings of a session. Grove reads no environment variable, no
command-line flag and no field in a task file to choose them. Grove has no
implicit default for a kind, and no route for a family of kinds. What the
policy itself consults belongs to its owner.

**The policy runs when a leaf launches, and nowhere earlier.** No tree command
consults it. A command can write a leaf of a kind that the policy does not
route, and nothing complains. The launch of that leaf refuses. Nothing runs,
and the leaf stays live and resumable. The loop stops until the owner corrects
the policy and reruns `grove`.

Grove never creates or edits the policy, because it cannot choose a personal
model or wrapper policy. An edit of the policy takes effect in the next
session.

## The loop keeps no state, so a restart is a continuation

The command `grove` without arguments drives the **whole loop**, not one task.
It runs one new harness session in the foreground for each task. The session
owns the real terminal, so the full interview of a requirements session, a
resize of the window and Ctrl-C all work natively. Grove launches each session
with a fresh context. So every task has a clean context, and nobody has to
clear it with `/clear` and launch the harness again.

The loop holds no state of its own. On every iteration, it works out its
position from the tree again. So **restart ≡ continuation** by construction: a
restart of the loop continues the work where it stopped. When a session crashes
before it retires its leaf, the leaf stays live. The loop selects that leaf
again, and a new session redoes it. A crash after the retirement and before the
commit leaves the leaf retired but not committed. The loop does not select it
again, although its work has no commit.

A stopped loop continues when you rerun `grove` from the same working tree. No
program wraps the terminal, and no background service runs. A plain shell
`while` loop could do the same job, as constraint 6 requires: the tree stays
usable without Grove.

## What ends the run and what continues the loop

The launch prompt supplies the exact `end-session grove-continue` and
`end-session grove-force-stop` commands, each with the path of the `ravel`
executable. When the session runs one of them, Ravel ends the session's managed
process group. Then Ravel reaps the group: it waits until each process of the
group exits. Then Ravel returns the result on standard output, and it does not
interpret the result. The output of the managed processes stays on standard
error.

Grove collects standard output in a separate unlinked regular file, a
file with no name in any directory. Grove never parses a private report or a
transcript.

After the reap, Grove restores the terminal and invalidates the session epoch.
The session epoch ties one launch to the live driver and to that launch's
directory. A `grove-llm` tree command checks it, so a stale session cannot act
on a later launch. An interruption of the driver, such as Ctrl-C, takes
precedence over each result below.

An exact `grove-force-stop` result from a successful Ravel invocation then stops
the loop without completion. This holds even if teardown was recorded. The
`grove` command exits with status 1. It does not retire work, and it does not
restore a removed tree.

Otherwise, a recorded teardown finishes the loop, whatever the status or the
result. Without a teardown, an unsuccessful Ravel status stops the loop. Only a
successful status and the exact bytes `grove-continue` launch the next session.
A missing, unsupported or unreadable result stops the loop with the live leaf
resumable. So do a refusal, a cancellation and the death of the supervisor.

A replacement driver invalidates the old epoch. Then it removes abandoned launch
directories without interpreting their contents.

Each launch has a fresh directory in the control area of the workspace, inside
the VCS's administration directory. Grove first removes the loop's control
variables from the session's environment, both those of an enclosing loop and
those of this launch. Then it grants the directory as `GROVE_LAUNCH_DIR`.

The policy sees the directory only when the owner grants it explicitly. Ravel
creates its temporary context below that writable exit area. The teardown
marker belongs to Grove. Grove holds the returned result outside the paths that
the managed processes write.

Sessions that Grove 22.1.0 launched through dispatch retain their original
`harness-dispatch exit` command. They also retain the inherited channel,
admission and teardown controls. New source or installed skills do not change a
running launch prompt.

## What the scaffold creates, and why it is not yours to create

A brand-new grove has a working tree but no `.grove/` yet, and every step of
the loop assumes that one exists. The driver resolves that circular dependency
before an agent exists. A tree with no root has no leaf to select, and the
commands that grow the tree need a root too.

<!-- tc: depart synonym-rotation because fresh-grove-start-contract is an identifier -->
The driver creates `.grove/`, the root `_BRIEF.md` stub and a first **requirements**
leaf `01-requirements--<slug>-k1.md` (default slug `plan`). Then it selects that leaf
and launches it. Creating the first leaf is load-bearing. A root that holds only its
node file is taskless. The driver refuses that root, and it does not select it for
finishing (fresh-grove-start-contract).

So a session **never scaffolds the tree itself**. Like every other session, its first
step is the bootstrap. Its own commit includes the scaffold as a working-tree
change.

## Deriving the session name yourself

The methodology names the session. Grove passes no session-name parameter, and it never
renames a session itself. If the session name does not already match, suggest
`/rename <repo-basename>: <name> grove` once per session, and then continue.

The skill can derive both names. Derive `<name>` from the basename of the working tree
(`jj workspace root`). Derive `<repo-basename>` from the basename of the **main repo**
(`jj workspace root --name default`). The main repo is the repo that a secondary
workspace belongs to. It is not the path of the working tree itself.

## A tree must satisfy the grammar before driving

**Grove performs no migration.** The driver opens only the grammar that `task-format.md`
and `brief-format.md` state. The driver refuses a malformed tree. It reports the
offending names and the canonical form. A read changes nothing. An operator, the
person who runs Grove, must resolve the refusal before rerunning `grove`.
