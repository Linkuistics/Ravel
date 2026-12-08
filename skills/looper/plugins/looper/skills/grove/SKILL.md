---
name: grove
description: Grove's shared methodology spine. It holds the seven constraints, the bootstrap, the execution, decomposition, retirement and commit procedures, the review and integration family files and the six format documents. Use it when a `grove-<kind>` skill directs you here. Use it also in any session inside a grove working tree. Use it to start, resume or continue a task tree under .grove/.
harnesses: [any]
---

# grove — hierarchical, self-extending workstreams

A **grove** is one workstream driven as a VCS-tracked tree of task files under
`.grove/`. The tree's shape is the only state, and the VCS holds the history.

**One task is one session.** A leaf is one session's whole work, and a leaf that
proves too big for that decomposes instead of running long.

This file is the **shared spine**: every rule that holds across families. What
one kind owns is inline in that kind's own `grove-<kind>` skill, and it is
stated **nowhere twice**. That covers its goal, its deliverable, its
human-in-the-loop mark and whether it records a teardown before it ends.

The rest of this file is a register of **conditions**. Each condition is a
situation that calls for something other than what you are doing. Each one
names the file whose procedure answers it. Nothing here summarises those files.
A procedure you need is one read away.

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

**The driver resolved your leaf and its kind before this session existed, so you
select nothing here.** Your prompt named one `grove-<kind>` skill. That skill is
your kind's procedure, and you open it before you act. For everything that
skill does not own, it directs you to this spine.

A kind exists **if and only if** a skill of that name exists. There is no list
of kinds here, and nothing in this corpus enumerates them.

## The spine — seven constraints

These constraints are non-negotiable, and this corpus cites them by number.

1. **Artifacts, not state.** No phase file, no session log, no status file.
2. **Read, don't run.** A session bootstraps by *reading markdown*.
3. **Suggested shape, not enforced schema.** Task files and briefs are freeform.
4. **Lazy and optional.** A session creates an artifact only when the artifact
   is worth its cost. The aim is to create it just in time, not to keep
   artifacts few.
5. **grove guides, it does not gate.** grove never refuses to proceed.
6. **Walk-away-able.** If you delete this skill, `.grove/` is still legible
   notes.
7. **One page of rules.** If the loop does not fit a page, cut until it does.

## What the driver settled before your session

**Your mandate is authoritative.** The driver picked one leaf before this
session existed, and nothing modulates that pick.

**Do not pick again.** `grove-llm pick` is a diagnostic, not this session's
dispatcher. Where a second walk disagrees, the mandate wins.

**The stated VCS is definitive.** Do not re-derive which lane this working tree
is on. Disregard a harness banner that disagrees.

**The HITL mark predicts, it does not permit.** `requirements`, `prototype` and
`finish` normally resolve through a live human, and the driver runs every other
kind alone. But any kind may stop and ask a human, and to do so is always
legitimate.

## Bootstrap

Resolve the mandated handle. Then read the glossary, the ADRs that the briefs
cite, the brief chain root→leaf and the task file. Read nothing else by reflex.

## The loop

- When starting or continuing work in any project, follow the reusable
  development tasks procedure in `references/execute.md`.
- When how this session was launched matters, read `references/driver.md`. <!-- tc: depart synonym-rotation because "launch" names the driver's act on a session, and "start" names other acts -->
- When the mandated handle resolves to nothing or to a terminal leaf, stop as
  `references/bootstrap.md` directs.
- When considering a review, choose its route in
  `references/execute.md`.
- When about to make a repo-wide claim, check it as `references/execute.md`
  requires.
- When a decision settles, record it as `references/execute.md` directs.
- When handing a question back to a human or awaiting required input, follow
  `references/execute.md`.
- When new work surfaces or acceptance keeps returning unchanged, apply
  `references/decompose.md` before growing the tree.
- When this leaf proves bigger than its brief, decompose it through
  `references/decompose.md`.
- When an artifact may need review, decide it as `references/decompose.md`
  directs.
- When a question may need two independent surveys, decide it as
  `references/decompose.md` directs.
- When cutting an integration step, place it by the rule in
  `references/decompose.md`.
- When this work is to be done again on a declared sequence with a declared
  bound, shape it as `references/decompose.md` directs.
- When you are the last step of a declared pass, close or continue the series as
  `references/decompose.md` directs.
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
- When a leaf's place is in doubt, choose the verb `references/retire.md` names.
- When a node has no live leaf left, close it as `references/retire.md` directs.
- When the last live leaf retires, leave finishing to the driver, as
  `references/retire.md` directs.
- When the leaf is retired, commit it as `references/commit.md` directs.

## The family files

These files in this spine belong to a **family** of kinds, not to one kind. You
load one because a member's skill directed you to it **by name**, never because
you chose between them.

- `references/review.md` — the five `review-*` kinds.
- `references/integrate-review.md` — the five `integrate-review-*` kinds.

## Artifacts

- When deciding where a durable artifact belongs, follow `references/grove.md`.
- When a rule cites a craft skill, read what binds without it in
  `references/grove.md`.
- When considering an ADR, apply the test in `ADR-FORMAT.md`.
- When changing a recorded decision, rework the set as `ADR-FORMAT.md` directs.
- When this increment may be an agreement point, consult `SPEC-FORMAT.md`.
- When changing a spec, keep its set current as `SPEC-FORMAT.md` directs.
- When a term is resolved, record it as `CONTEXT-FORMAT.md` directs.
- When writing or reading a document contract, follow
  `DOCUMENT-CONTRACT-FORMAT.md`.
