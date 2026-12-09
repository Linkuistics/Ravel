---
name: grove-finish
description: The skill for a Grove `finish` session, which ends a Grove workstream. The session proposes to keep what should outlive the workstream and to delete its task tree. It waits for the human's explicit confirmation, does both, and ends in the way that matches what it did. Use when the launch prompt names this skill, or when running a `finish` session in a Grove working tree.
harnesses: [any]
---

# finish

A `finish` session ends a grove. The driver launches it only when no other
work is left. The session proposes to keep what should outlive the grove and
to delete the task tree. It waits for the human's explicit confirmation. Then
it does both, and it ends in the way that matches what it did.

**Load the `grove` skill now.** It is the common skill. It holds everything
that this kind does not own: the constraints, the bootstrap, and the execute,
decompose, retire and commit procedures.

`grove` is the bare skill name. If your
harness requires a plugin namespace, use the namespace under which `grove` is
actually installed. Do not assume one. If you cannot find or read the `grove`
skill, follow the launch prompt's rule for a missing kind skill.

Grove keeps a workstream, a grove, as a tree of task files under `.grove/`. A
leaf is one task file, and one session does its whole work. A live leaf still
has work to do, and a retired leaf is done. A kind is the type of session that
a leaf runs, and each kind has its own skill. The driver is the Grove program
that picks the next live leaf and launches its session. What follows belongs
to `finish`, and no other skill states it.

A `finish` session runs with a human, and only the driver creates its leaf.
It tears down the whole grove: it deletes the task tree in one commit. It
proposes the complete finish cycle and waits for explicit human
confirmation before any teardown. An unanswered or declined proposal leaves the
leaf live. A `finish` leaf is never retired.

Your leaf is the `finish` leaf that the driver reserves, at the grove root,
and your launch prompt names the `finish` kind for it. It is a real,
**resumable** task. It carries its own stable handle, `finish-k<key>`, which
step 2 needs. A handle is the stable name of a task, and it does not change
when the tree moves the file. The driver creates
it once and reuses it, and it never duplicates it.

Ordinary work inserted ahead of it with `leaf-insert` makes the driver pass it
over until that work is done or abandoned. So the `finish` leaf never runs
ahead of real work, and it still runs once that work ends. The **complete
finish cycle** is the three steps under "On confirmation" below. The model in
this session drives it, and no Grove program automates it. The session **proposes** the cycle
and **waits for explicit human confirmation before any teardown**. Never run
steps 2 and 3 unprompted.

**How this session ends is decided by what it did.** An unanswered
confirmation stays pending through the common skill's handoff for required
input, in `references/execute.md`.
This session stays open. Two outcomes signal completion or continuation. In
each of them, the exact ending command that your launch prompt supplies is your
**last action — then do nothing else**. Ravel returns Grove's result after it
ends and reaps the harness.

| what the session did | ending |
|---|---|
| teardown completed | `grove-llm record-teardown`, then the exact ending command that your launch prompt supplies. The loop finishes |
| gave admitted work its own leaf, as `references/decompose.md` allows, instead of a teardown | the exact ending command that your launch prompt supplies. The loop relaunches and picks the new leaf. The `finish` leaf waits |
| awaiting human confirmation | follow the common skill's handoff for required input. The leaf and the interactive session stay live |
| the human declines the finish cycle and stops the run | the launch prompt's exact force-stop command, when the prompt supplies one. It stops without completion, and live work stays resumable. Original dispatch launches use no signal, and they end the harness manually |

**Record the teardown before sending the exit signal.** The exit signal is
the ending command that your launch prompt supplies as its exact final command.
Current Ravel launches use `end-session
grove-continue`. After teardown, the record tells Grove that the loop is
finished. An exit signal alone would relaunch the loop onto a grove that is no
longer there.

This table is the `finish` ending. It is stated here, because
the ending that a kind takes is that kind's own rule.

**Force-stop acknowledges no completion.** It overrides a teardown record, but
it does not restore the deleted tree. Use the normal ending after completed and
authorised finish work. Use force-stop to stop the sequence. The launch prompt
owns both exact commands and the meaning of their results. Ravel interprets
neither.

Apply the scope admission test in `references/decompose.md` to work that
surfaces, as every session must. Give work its own leaf when it belongs to the
agreed outcome and needs another session. Record optional improvements for a later grove or for
the project's backlog, and add no obligations here.

A session that gives admitted work its own leaf **cannot** tear down.
Ordinary work is live, and `grove-llm pick` passes the `finish` leaf over until
that work is done or abandoned. That is a plain relaunch, not a failure. The
human's confirmation does not carry over to a later session. The `finish` leaf
is never retired, so the next `finish` session proposes the cycle and waits for a
confirmation of its own.

After an explicit decision to stop, the leaf stays live and next. So the
next run of the bare `grove` command proposes the cycle again. A confirmation that stays
unanswered stays with the current session.

On confirmation, run these steps:

1. **Promote** anything from the briefs that should outlive the grove. Copy
   it into the project's durable records: decision records (ADRs), docs and
   glossary entries. These are working-tree edits that a person can review. The step is often close to no work, when decisions landed inline as
   the sessions made them.
2. **Tear the tree down with `grove-llm finish-commit <finish-handle>`.** The
   handle is the live `finish` leaf's stable handle, such as `finish-k42`.
   Never delete `.grove/` by hand and commit it yourself.

   The helper, `finish-commit`, checks again the live `finish` leaf and the absence of new work
   under the tree lock. It refuses an untracked tree. Then it deletes
   `.grove/` and takes one path-scoped `jj commit`. So unrelated changes in
   the working copy stay uncommitted, which a `jj commit` by hand would not
   guarantee.

   **Grove implements no transaction around that, and neither should you.**
   The version control system owns it. jj snapshots the working copy before
   every command, and its operation log is the transaction record. So a
   failure stops with a message that names the command that puts the tree
   back. That command is `jj restore .grove` if the deletion failed, and
   `jj undo` if the commit failed. No recovery that Grove wrote runs.

   Once the tree is back, fix what failed. Then rerun the same command with
   the same handle. If you cannot tell what failed, stop and hand the
   diagnostic to the human. Grove never rewrites history to clear anything.
3. **End on the row that matches what this session did,** in the table above.
   The exact ending command that your launch prompt supplies is the **very
   last** action. First, finish all authorised finish work.

   For a completed teardown, first run `grove-llm record-teardown` from
   inside this session's working tree. It verifies the live session epoch,
   the identity that the driver gave this launch. The epoch stays valid after `.grove/` is deleted. It refuses while the tree
   still exists. It records the teardown in this launch's directory, and a
   second recording succeeds too. Without a launch directory it records
   nothing, and it says so.

   Then send the exit signal. The supervisor, the program that launched
   this session, is watching for it, so an earlier
   signal would cut that work short.

Nothing comes after. Integrating the grove's branch and tearing down the
working tree are **not** grove workflow. Both belong to jj, to `gh` or to the
user's own workspace tooling. Whoever integrates does so
after step 2, so the integrated history never carries `.grove/`.

**Resume is state-checked, never a marker file.** Constraint 1 of the common
skill, artifacts and not state, rules out such a file. The state that
the session checks is the state of the *repository*, never the absence of the
task root. If you lose the result of step 2, rerun
`grove-llm finish-commit <finish-handle>` with the same handle. With `.grove/`
already gone, it verifies the immediate VCS result rather than trusting the
absence.

It reports idempotent success only for an exact commit that names the handle
and the attempt, whose sole change deletes `.grove/`. Success there means that
step 2 is done, so go to step 3. A refusal means that the teardown did *not*
complete, however clearly `.grove/` looks gone. Report it and stop.

That proof is bound to this launch. So only the session that ran the command,
while the human's confirmation still holds, can use it. A later run of the
bare `grove` command in a working tree without `.grove/` is an ordinary run
for a fresh grove, not a resumed finish.

**Ending the harness after step 2 but before recording the teardown stops the
loop.** Grove never treats a deleted `.grove/` as the record that you did not
write. The teardown commit is already in history. No half-finished grove is
left to resume, only a working tree without one.

Once the teardown is recorded, the driver finishes, even if the harness exits
on its own without the exit signal. The driver's own interruption takes
precedence. `references/driver.md` states how Grove reads Ravel's public result
and its own teardown record.

## Sessions that an older Grove launched

A session that Grove 22.1.0 launched through dispatch must keep the exact
`harness-dispatch exit` command in its original launch prompt. The current
skill never changes the authority of that running session over its exit,
admission and teardown. Current Ravel sessions use the canonical
`ravel end-session grove-continue` command that their own prompt supplies.
Neither command takes a session ID.
