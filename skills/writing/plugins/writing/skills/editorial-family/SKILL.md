---
name: editorial-family
description: The procedure that the draft, copy-edit, art and proof session kinds share. It states what a stage is, the one-charter rule, how the chain is cut and how work moves forward or back. Use when the grove-draft, grove-copy-edit, grove-art or grove-proof skill directs you here.
harnesses: [any]
---

**Load the `grove` skill now** if this session has not loaded it. This is a
bare skill name. If your harness requires a plugin namespace, use the
namespace under which the skill is actually installed. Do not assume one. If
you cannot find or read the skill, follow the launch prompt's rule for a
missing kind skill.

This skill holds the procedure that four Grove session kinds share: **draft**,
**copy-edit**, **art** and **proof**. They are the four stages of a document's
publishing pipeline, in that order. Each stage runs AFK, with no human at the
keyboard.

Grove keeps a workstream as a tree of task files. A leaf is one task, and one
session runs it. A node is a directory of leaves, and its brief holds the
context that its leaves share. Each stage runs as a leaf, and a session cuts
(creates) the leaf of the next stage.

Each stage is a **producer, not a reviewer**. It reads the whole document as
the stage before it left it, and it corrects what it finds. A review session,
of a `review-*` kind, only reports its findings.

Each stage has a charter: the classes of defect that the stage
owns. The document declares a contract, which holds its specification, its
prose rules and its validator. That contract supplies every class that a
charter names. The stage supplies the discipline of reading for that class.

The `grove` skill holds the format of a document contract, in its file
`DOCUMENT-CONTRACT-FORMAT.md`. A document declares its contract as
`DOCUMENT-CONTRACT-FORMAT.md` directs. Each stage's skill names the
parts of the contract that the stage reads.

## Whole document, one charter

A stage reads the whole document and changes only what its own charter owns.
Work outside the charter is recorded and passed on, **never absorbed**. The
sections "Handing work forward" and "Send work back with new leaves" below say where the
stage records it.

Suppose that a stage quietly does the work of another stage. The other stage
then finds nothing to do. Nobody can tell whether it *found nothing* or
whether the earlier stage *pre-empted* it. So its empty result tells the
reader nothing.

## Each stage cuts the next one, and no stage is optional

A session creates the pipeline when it turns the document's leaf into a node with
`grove-llm leaf-decompose <leaf> <slug> --kind draft`. The node is a directory,
and its first leaf is the `draft` stage.

Each stage's **last act** is `grove-llm leaf-add <node> <stem> --kind <next>`,
which adds the leaf of the next stage, **unless a live later sibling under
this node already holds that stage**. In that case, cut nothing. An earlier
stage's correction run already queued that stage. The section "Send work back
with new leaves" describes a correction run.

Read that condition from the live entries of the node. No flag and no field
records it. A stage that cuts its successor in every case grows the tail of
the pipeline again at every step. `proof` cuts nothing in the ordinary case.
Each stage cuts its successor late, as its last act. So it can write into the
body of the new leaf the specific case that it just met.

**Do not skip a stage because you judge it will find nothing.** A measurement
decided which stages exist. A session that skips a stage grades that stage
again, after the measurement already graded it. In this one point, the family
differs from a review chain. In a review chain, the producer decides whether
the next step is necessary.

To skip a stage differs from *finding it already queued*. Grove picks each
session's leaf by a walk of the tree in order. A queued stage already stands
ahead of you in that walk, and it runs in its turn.

**Every stage leaf under a document's node carries the document's bare stem as
its whole slug**, with no stage word and no suffix. The slug is the name part
of a leaf's file name, as in `02-copy-edit--install-guide-k41.md`. The kind
field beside it states which stage the leaf is. Grove already parses that
field and routes on it. A slug that restated the stage would be a second copy
of that fact, and nothing would check it.

## Handing work forward

You can find a defect that a *later* stage's charter owns. Record it in the
brief of the document's node. Put it under a running `## Handed forward` list
naming the owning stage and the location.

Every later stage reads that list. Each session reads the chain of briefs from
the root of the tree down to its own leaf. The body of the next leaf cannot
reach a stage two steps later, but the node's brief can. A stage **clears**
each entry that it closes. A brief holds the current state, not a log.

## Send work back with new leaves, in one ordered run

Grove's driver picks the next leaf with `pick`, a depth-first walk of the tree
in pre-order. The walk cannot enter a retired leaf again. No leaf state means
*reopened*. So work goes back to an earlier stage only through new leaves.

<!-- tc: depart synonym-rotation because "launch prompt" above is a Grove term, not a verb, and this sentence is pinned -->
You can find a defect that an **earlier** stage's charter owns, and that you
may not correct. That defect becomes a **re-run leaf of that stage**. One leaf
is never enough, because every stage after it reads again the material that it
changes. So cut, with `leaf-add` and in pipeline order, a **contiguous run**
that begins at the owning stage and ends at `proof`. This run is a correction
run, and these rules shape it:

- The run always contains the stage that would otherwise run next after you.
  It always ends at `proof`.
- Omit a stage lying between the owning stage and you only where the changed
  material cannot reach its charter. Say why in the body of the run's first
  leaf.
- The run **replaces** your ordinary last act. Do not cut your normal
  successor a second time beside it.

Each stage cuts its successor late, so no leaf waits behind you. The order
of your calls is then the order of the walk. `leaf-add` appends a leaf at the
end of the node. Use `leaf-insert` only where a later sibling entry already
holds live work. Write the specific defect into the body of the re-run leaf.

Every leaf of the run then finds its successor already in place, and it cuts
nothing. So the correction comes to an end, and it does not grow itself again.

**A second re-run of one stage against one document is an escalation, not a
third leaf.** Stop and say so. A rule that allowed any number of re-runs would
let an unattended pipeline swing between stages without end. Each swing spends
a session.

## Your review allowance is the ordinary producer's

No stage takes a `review-*` leaf. So no stage is the case of the spine where a
producer *already has a review beside it*. Every stage, `proof` included, is a
plain producer. It has the ordinary allowance of one in-session reviewer for
the whole leaf, spent under the four-step pass of that procedure.

**The next stage is not that review.** It reads the whole document against a
*different* charter, and it may not correct your class. So it does not look
for the defects that an adversarial read of your own obligations would report.
It may not act on them either.

A **second** need for review can appear. The escalation that the execute
procedure names for it has no kind in this family. Finish to a coherent
boundary. Then send the doubt through the means that exist:

- The next stage's body, when the defect is in that stage's class.
- The node brief's `## Handed forward` list, when a later stage owns it.
- A correction run, when an earlier stage owns it.

## Leave the document passing its checks

A stage ends with the document passing whatever gate the repository runs over
it. Like any other task, the stage lands its work in one focused commit.
