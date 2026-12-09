---
name: grove
description: Grove's shared methodology spine. It holds the seven constraints, the bootstrap, the execution, decomposition, retirement and commit procedures, the review and integration family files and the format documents. Use it when a `grove-<kind>` skill directs you here. Use it also in any session inside a grove working tree. Use it to start, resume or continue a task tree under .grove/.
harnesses: [any]
---

# grove — the common skill of every Grove session

Grove runs one workstream as a tree of task files under `.grove/`, in a
working tree that a version control system (VCS) tracks. Such a workstream is
a **grove**. This skill is the common skill: the skill of every kind loads it
first. It holds the rules that each session follows, and it names the file to
read in each situation.

These names recur in every Grove skill:

- A **leaf** is one task file. One session does the whole work of one leaf.
- A **node** is a directory of leaves that share a goal. Its node file, the
  brief, states that goal. The root brief is `.grove/_BRIEF.md`.
- A **kind** is the type of session that a leaf runs, such as `impl` or
  `requirements`. The leaf's file name holds the kind, and each kind has its
  own `grove-<kind>` skill.
- A leaf is **live** until a session retires it. To **retire** a leaf is to
  mark it done or abandoned in its file name.
- The **driver** is the `grove` program. It runs the loop: it chooses the
  next live leaf and launches one session for it. <!-- tc: depart synonym-rotation because "launch" names the driver's act on a session, and "start" names other acts -->
- The **mandate** is the leaf that the driver chose for this session. The
  launch prompt names it by its **handle**, a stable name of the form
  `<slug>-k<key>`.

The files of the tree and their names are the only record of the work's
state. The VCS holds the history.

**One task is one session.** A leaf is one session's whole work. When a leaf
proves too big for one session, the session splits it into smaller leaves
instead of running long.

This skill holds each rule that kinds of more than one family share. A family
is a group of kinds that share one procedure, such as the five review kinds.
What one kind owns is inline in that kind's own `grove-<kind>` skill, and it is
stated **nowhere twice**. That covers the kind's goal, its deliverable, whether
it normally runs with a human, and whether it records a teardown before it
ends. A teardown is the record that ends the whole loop.

The rest of this file is mostly a register of **conditions**. Each condition
is a situation that calls for something other than what you are doing. Each
one names the file whose procedure answers it. Nothing here summarises those
files, so read the named file when its condition holds.

## Human-facing communication

Use a guided, explanatory style for **all communication with the human**. This
covers progress updates, reports, recommendations, questions and final replies.
Write connected prose. The reader must be able to follow the work without
decoding compressed technical shorthand.

Start with the concrete outcome or the question. Then explain what you tried and
why the step mattered. Say what you saw and what it means for the human's goal.
Build each idea on the one before.

When you first need a technical term, introduce it in plain words. Give the
reader enough context to form an opinion. State the practical consequence of
each material limitation or trade-off.

Keep the main explanation readable alone. Put detailed logs, identifiers,
checks and provenance in a linked technical section or a separate evidence
document. Before you ask for a decision, explain what accepting the
recommendation means and which questions stay open. What needs explaining sets
the length of an explanation. No word budget sets it.

When the `technical-communication` skill is on, its rules govern the words and
sentences. This section governs what to explain and in what order. The
human's explicit request for one output comes before both. Without the skill,
this section binds as it stands.

## Your kind's skill was named for you

**The driver chose your leaf and its kind before this session existed, so you
select nothing here.** Your launch prompt named one `grove-<kind>` skill. That
skill is your kind's procedure, and you open it before you act. For everything
that skill does not own, it directs you to this skill.

A kind exists **if and only if** a skill of that name exists. The table of
kinds in `task-format.md` describes the kinds of this methodology. That table
does not decide which kinds exist, and Grove's code holds no list of them.

## The seven constraints

These constraints are non-negotiable, and the Grove skills cite them by number.

1. **Artifacts, not state.** No phase file, no session log, no status file.
   The task files and the work's own outputs are the whole record.
2. **Read, don't run.** A session bootstraps by *reading markdown*. The
   read-only `grove-llm` commands that find those files, `resolve` and
   `brief-chain`, count as reading.
3. **Suggested shape, not enforced schema.** Task files and briefs are freeform.
   The format documents suggest a shape for their bodies, and nothing enforces
   it. The names of leaves, nodes and node files follow a strict grammar, which
   `task-format.md` states.
4. **Lazy and optional.** A session creates an artifact only when the artifact
   is worth its cost. The aim is to create it just in time, not to keep
   artifacts few.
5. **grove guides, it does not gate.** grove never refuses to proceed.
6. **Walk-away-able.** If you delete this skill, `.grove/` is still legible
   notes. A person can read them without Grove.
7. **One page of rules.** If the loop does not fit a page, cut until it does.

## What the driver settled before your session

**Your mandate is authoritative.** The driver picked one leaf before this
session existed, and nothing changes that pick.

**Do not pick again.** `grove-llm pick` is a diagnostic, not this session's
dispatcher. It shows a person the leaf that a walk of the tree would choose
now. It does not choose this session's leaf. Where a second walk disagrees,
the mandate wins.

**The stated VCS is definitive.** The launch prompt states which version
control system this working tree uses, such as jj. Do not re-derive it.
Disregard a harness banner that disagrees.

**Whether a kind runs with a human is a prediction, not a permission.** Each
kind's skill says whether the kind normally runs with a human. Some Grove files
call this mark HITL, human in the loop, or AFK, away from the keyboard.
`requirements`, `prototype` and `finish` normally run with a person who
answers the session while it runs. The driver runs every other kind without a
person. But any kind may stop and ask a human, and to do so is always
legitimate.

## Bootstrap

The bootstrap is the first step of every session. Resolve the mandated handle:
turn it into the current path of its task file, as `references/bootstrap.md`
describes. Then read the glossary, the decision records (ADRs) that the briefs
cite, the brief chain from the root to the leaf and the task file. Read nothing
else by default. Read more only when the work needs it.

## The loop

Each line below names a situation and the file whose procedure answers it.
When the situation holds, read that file and follow it.

- When starting or continuing work in any project, follow the reusable
  development tasks procedure in `references/execute.md`.
- When how this session was launched matters, read `references/driver.md`. <!-- tc: depart synonym-rotation because "launch" names the driver's act on a session, and "start" names other acts -->
- When the mandated handle resolves to nothing or to a leaf that is already
  done or abandoned, stop as `references/bootstrap.md` directs.
- When considering a review, choose its route in
  `references/execute.md`.
- When about to make a claim about the whole repository, check it as
  `references/execute.md` requires.
- When a decision settles, record it as `references/execute.md` directs.
- When handing a question back to a human or awaiting required input, follow
  `references/execute.md`.
- When new work surfaces or acceptance keeps returning unchanged, apply
  `references/decompose.md` before growing the tree.
- When this leaf proves bigger than its brief, split it into smaller leaves as
  `references/decompose.md` directs.
- When an artifact may need review, decide it as `references/decompose.md`
  directs.
- When a question may need two independent surveys, decide it as
  `references/decompose.md` directs.
- When cutting an integration step, place it by the rule in
  `references/decompose.md`.
- When this work is to be done again on a declared sequence with a declared
  bound, shape it as a series, as `references/decompose.md` directs.
- When you are the last step of a declared pass of a series, close or continue
  the series as `references/decompose.md` directs.
- When you meet a defect an earlier step owns, tell a repair from a repetition by
  the test in `references/decompose.md`.
- When you foresee work you cannot yet state precisely, follow
  `references/decompose.md`.
- When a session grows or closes structure, compare the tree with the root brief
  as `references/decompose.md` directs. That covers a decomposition, a review
  chain's first step, a node's close and a series' next pass.
- When a design needs lessons this codebase cannot show, follow
  `references/decompose.md`.
- When the work is done, retire the leaf as `references/retire.md` directs,
  before committing.
- When this leaf's path looks decided against, stop and ask, as
  `references/retire.md` directs.
- When a leaf's place in the tree is in doubt, choose the command that
  `references/retire.md` names.
- When a node has no live leaf left, close it as `references/retire.md` directs.
- When the last live leaf retires, leave finishing to the driver, as
  `references/retire.md` directs.
- When the leaf is retired, commit it as `references/commit.md` directs.

## The family files

These files of this skill belong to a **family** of kinds, not to one kind. You
load one because a member's skill directed you to it **by name**, never because
you chose between them.

- `references/review.md` — the procedure of the five review kinds, `review-*`.
- `references/integrate-review.md` — the procedure of the five integration
  kinds, `integrate-review-*`.

## Artifacts

An artifact is a file that a session produces, such as code, a document or a
record.

- When deciding where a durable artifact belongs, follow `references/grove.md`.
  A durable artifact is one that outlives the grove.
- When a rule cites a craft skill, read what binds without it in
  `references/grove.md`. A craft skill is a skill outside Grove, such as
  `codebase-design`.
- When considering a decision record (ADR), apply the test in
  `ADR-FORMAT.md`.
- When changing a recorded decision, rework the set as `ADR-FORMAT.md` directs.
- When this increment may be an agreement point, consult `SPEC-FORMAT.md`. An
  agreement point is a decision that a spec or a decision record will hold.
- When changing a spec, keep its set current as `SPEC-FORMAT.md` directs.
- When the meaning of a term is settled, record it as `CONTEXT-FORMAT.md`
  directs.
- When writing or reading a document contract, load the `writing-documents`
  skill and follow its `document-contract-format.md`. A document contract
  states a document's reader, structure, prose style and format.
