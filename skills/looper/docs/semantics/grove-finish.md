# grove-finish: intended semantics

This record states what the skill `grove-finish` makes an agent do, what it
forbids the agent, and what it leaves the agent free to do. The agent is a
session of the `finish` kind. A review compares each cleanup of the skill with
this record. A change that would make the record false is substantive, and the
owner decides it.

The record states the rules of the snapshot text. The cleanup of
`looper-kinds-k99` converted the text by the writing rules. Then it added an
opening and explanations of Grove's names, and it replaced coined names with
explicit words. It changed no rule.

## Sources

- **The original text.** The snapshot commit `d6f362ff` on `main` holds it,
  at `looper/plugins/grove/skills/grove-finish/SKILL.md`. That commit holds
  Grove's `main` at commit `a0e7825e`, the release commit of Grove v22.15.0.
  Commit `f8ca3a1d` moved the file to
  `skills/looper/plugins/looper/skills/grove-finish/SKILL.md`, and it changed
  no byte.
- **Upstream.** The skill adapts no upstream prose.
- **Changes before the cleanup.** None. The conversion is the first commit of
  `looper-kinds-k99` for this file.
- **Dependencies.** The skill loads the `grove` skill, Grove's common skill in
  `skills/looper`. It sends the session to `references/decompose.md` for the
  scope admission test, and to `references/execute.md` for the handoff of
  required input. It names `references/driver.md` for how Grove reads Ravel's
  result and its own teardown record. The ending commands come from the launch
  prompt.

## Purpose and when the skill applies

The skill makes a `finish` session end a grove. The session proposes the
complete finish cycle, and it waits for explicit human confirmation before any
teardown. On confirmation it promotes what should outlive the grove, and it
tears the task tree down. Then it ends on the row of its table that matches
what it did.

A session applies the skill when a grove mandate names it, or when it runs a
`finish` session in a grove working tree. The kind runs with a human. Only the
driver creates its leaf: the `finish` leaf at the grove root. The driver's
pick passes over that leaf while any other work is live, as
`references/decompose.md` states.

## What the skill makes the agent do

- **Load the common skill first.** The session loads `grove` by its bare
  name, or by the namespace under which it is actually installed. When it
  cannot find or read the skill, it follows the launch prompt's rule for a
  missing kind skill.
- **Treat the leaf as a resumable task.** The leaf carries its own stable
  handle, `finish-k<key>`, which step 2 needs. The driver creates it once and
  reuses it, and it is never duplicated. Ordinary work inserted ahead of it
  makes the driver pass it over until that work is terminal.
- **Propose, then wait.** The session proposes the complete finish cycle. It
  waits for explicit human confirmation before any teardown.
- **Leave the leaf live without a confirmation.** An unanswered or declined
  proposal leaves the leaf live. An unanswered confirmation stays pending
  through the common skill's handoff of required input, and the session stays
  open.
- **Apply the scope admission test** of `references/decompose.md` to surfaced
  work, as every session must. Work that belongs to the agreed outcome and
  needs another session gets its own leaf. Optional improvements go to a later
  grove or to the project's backlog, with no obligation added here.
- **On confirmation, run three steps.**
  1. **Promote** anything from the briefs that should outlive the grove: ADRs,
     docs and glossary entries. These are reviewable edits in the working
     tree.
  2. **Tear the tree down with `grove-llm finish-commit <finish-handle>`,**
     with the live `finish` leaf's stable handle. The helper checks the live
     finish leaf and the absence of new work under the tree lock. It refuses
     an untracked tree. Then it deletes `.grove/` and takes one path-scoped
     `jj commit`, so unrelated changes in the working copy stay uncommitted.
  3. **End on the matching row** of the table. For a completed teardown, the
     session first runs `grove-llm record-teardown` from inside its working
     tree. Then it sends the exit signal as its very last action.
- **On a failure in step 2, put the tree back.** The failure message names
  the command: `jj restore .grove` when the deletion failed, and `jj undo`
  when the commit failed. Once the tree is back, the session fixes what failed
  and reruns the same command with the same handle. When it cannot tell what
  failed, it stops and hands the diagnostic to the human.
- **Resume from the repository's state.** When the session loses the result of
  step 2, it reruns `grove-llm finish-commit` with the same handle. With
  `.grove/` already gone, the command verifies the VCS result. Success means
  that step 2 is done, and the session goes to step 3. A refusal means that
  the teardown did not complete. The session reports it and stops.
- **End by the table.**

  | What the session did | Ending |
  |---|---|
  | Completed the teardown | `grove-llm record-teardown`, then the exact ending command of the launch prompt. The loop finishes |
  | Gave admitted work its own leaf instead | The exact ending command of the launch prompt. The loop relaunches and picks the new leaf, and the `finish` leaf waits |
  | Awaits human confirmation | The common skill's handoff of required input. The leaf and the interactive session stay live |
  | The human declines and stops the run | The launch prompt's exact force-stop command, when it supplies one. Original dispatch launches use no signal and end the harness manually |

- **Make the ending command the last action** in the two outcomes that signal
  completion or continuation. Nothing follows it.
- **Record the teardown before the exit signal.** After teardown, the record
  tells Grove that the loop finished.
- **Keep a legacy session's command.** A session that Grove 22.1.0 launched
  through dispatch keeps the exact `harness-dispatch exit` command of its
  original launch prompt. Current Ravel sessions use the canonical
  `ravel end-session grove-continue` command of their own prompt. Neither
  command takes a session ID.

## What the skill forbids

- Running steps 2 and 3 unprompted, before explicit human confirmation.
- Retiring a `finish` leaf.
- Deleting `.grove/` by hand and committing it, instead of with
  `finish-commit`.
- Writing a transaction around the teardown. The version control system owns
  it, through its operation log.
- Rewriting history to clear a failure.
- Sending the exit signal before the teardown is recorded, or before the
  authorised finish work is done.
- Any step after the ending command.
- A marker file for resume. The session checks the repository's state, never
  the absence of the task root.
- Treating a later bare `grove` into a tree without `.grove/` as a resumed
  finish. It is an ordinary fresh grove.
- Tearing down while it gave admitted work its own leaf. Ordinary work is then
  live.
- Integrating the grove's branch or tearing down the working tree as grove
  workflow.

## What the skill leaves the agent free to do

- To judge what in the briefs should outlive the grove.
- To judge which surfaced work belongs to the agreed outcome, by the
  admission test.
- To stop and hand a diagnostic to the human when it cannot tell what failed.
- To leave integration to jj, `gh` or the user's own workspace tooling, after
  step 2.

## Reasons that the skill gives

- The driver passes the `finish` leaf over while other work is live, so the
  leaf can neither starve nor preempt real work.
- An exit signal alone would relaunch the loop onto a grove that is no longer
  there. So the teardown record comes first.
- The ending table is stated in this skill, because the ending that a kind
  takes is that kind's own rule.
- A path-scoped commit keeps unrelated working-copy changes uncommitted, which
  a `jj commit` by hand would not guarantee.
- jj snapshots the working copy before every command, and its operation log is
  the transaction record. So Grove writes no transaction of its own.
- The supervisor watches for the exit signal, so an earlier signal would cut
  the remaining work short.
- Whoever integrates does so after step 2, so the integrated history never
  carries `.grove/`.
- The proof of a resumed teardown is bound to the launch. So only the
  session that ran the command, while the human's confirmation holds, can use
  it.

## Behaviour that the skill describes

These statements describe what Grove and Ravel do, and the session relies on
them.

- Ravel returns Grove's result after it ends and reaps the harness.
- Force-stop acknowledges no completion. It overrides a teardown record, but
  it does not restore the deleted tree. The launch prompt owns both exact
  commands and the meaning of their results. Ravel interprets neither.
- A relaunch after work gets its own leaf is not a failure. It banks no
  confirmation, so the next `finish` session proposes the cycle and waits for
  a confirmation of its own. After an explicit decision to stop, the leaf
  stays live and next, so the next bare `grove` proposes the cycle again.
- `grove-llm record-teardown` verifies the live session epoch, which stays
  valid after `.grove/` is deleted. It refuses while the tree still exists. It
  records the teardown in the launch's directory, and a second recording
  succeeds. Without a launch directory it records nothing, and it says so.
- `finish-commit` on a tree without `.grove/` reports idempotent success only
  for an exact commit that names the handle and the attempt, whose sole change
  deletes `.grove/`.
- Ending the harness after step 2 but before the teardown record stops the
  loop. Grove never treats a deleted `.grove/` as the record. Once the
  teardown is recorded, the driver finishes, even if the harness exits without
  the exit signal. The driver's own interruption takes precedence.
- The current skill never changes the authority of a legacy session over its
  exit, admission and teardown.

## Readings that the cleanup settled

- **"The LLM drives the complete finish cycle".** The text now says that the
  complete finish cycle is the three steps under "On confirmation", and that
  the model in this session drives it. No Grove program automates it. The
  original said "no Rust automation".
- **"Until that work is terminal".** The text now says "until that work is
  done or abandoned". `grove/references/retire.md` names the two terminal
  states.
- **"Banks no confirmation".** The text now says that the human's
  confirmation does not carry over to a later session. The next sentence of
  the original says the same: the next `finish` session waits for a
  confirmation of its own.
- **"Neither starve nor preempt".** The text now says that the `finish` leaf
  never runs ahead of real work, and that it still runs once that work ends.
- **The pointer "(user-owned-worktrees)".** The original named a decision of
  Grove's earlier corpus in parentheses. No file of the repository holds a
  record by that name today. So the pointer reaches nothing, and the cleanup
  deleted it. The rule beside it stays.
- **The exit signal.** The pinned sentence "Record the teardown before sending
  the exit signal" stays. The text now says that the exit signal is the ending
  command of the launch prompt, as the original's next sentence implies.
- **The opening.** The new opening says that the driver launches the session
  only when no other work is left. `grove/references/decompose.md` and
  `grove/references/driver.md` say that the pick passes over the `finish` leaf
  while any other work is live.

## Names that changed

| Original name | Name now | Where |
|---|---|---|
| "the shared spine" | "the common skill" | The load paragraph, and the handoff in the table |
| "(HITL, driver-reserved)" | "runs with a human, and only the driver creates its leaf" | The paragraph on the kind |
| "the driver-owned `finish` sentinel" and "the sentinel" | "the `finish` leaf that the driver reserves" and "the `finish` leaf" | Throughout |
| "mandated under the `finish` session kind" | "your launch prompt names the `finish` kind for it" | The paragraph on the leaf |
| "the shared spine's human-input handoff" | "the common skill's handoff for required input, in `references/execute.md`" | The ending paragraph and the table |
| "Externalise work" and "externalised work" | "Give work its own leaf" and "gave admitted work its own leaf" | The table and the admission paragraph |
| "`pick`" | "`grove-llm pick`" | The admission paragraph |
| "revalidates" | "checks again" | Step 2 |
| "a rootless tree" | "a working tree without `.grove/`" | The resume paragraph |
| "Legacy live-driver compatibility" | "Sessions that an older Grove launched" | A heading |

The cleanup also added an opening paragraph that says what the session does.
It explains a grove, a leaf, a live and a retired leaf, a kind and the
driver. It also explains a handle, the supervisor, the session epoch,
promotion and a teardown. It names
constraint 1, "artifacts, not state". It kept "leaf", "kind", "grove",
"retire" and "handle", the names that Grove's programs use in their commands.

## The rule move

The design of `core-rules-move-k164` moves no text of this skill.

## Open points

- The owner approved plain descriptions for the four kind skills of this
  folder in `looper-decisions-k100`, with the phrases that the session
  changed. `looper-changes-k101` wrote them into the front matter.

## Pinned wording

- The folder's conformance manifest pins "**How this session ends is decided
  by what it did**", row `finish-three-endings`, and "**Record the teardown
  before sending the exit signal.**", row `finish-records-teardown-before-exit`.
  Both still match.
- `looper/crates/grove/tests/retire_guidance.rs` pins "waits for explicit
  human confirmation before any teardown". It still matches.
- `looper/crates/grove-loop/tests/prompt.rs` pins "`grove-llm
  record-teardown`", "`harness-dispatch exit`", "no signal" and "Record the
  teardown before sending the exit signal". Each still matches.
- `looper/crates/grove/tests/plugin_fallback.rs` pins the bare-name text, from
  "grove is the bare skill name" to "a missing kind skill". It also requires
  that the file cites no craft skill. Both still hold.
