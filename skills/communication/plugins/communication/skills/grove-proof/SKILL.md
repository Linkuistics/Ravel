---
name: grove-proof
description: The `proof` session kind, the last stage of Grove's editorial pipeline. It reads the whole document a final time, and it corrects errors of every class. It hands no work forward. Use when a Grove mandate names this skill, or when running a `proof` session in a Grove working tree.
harnesses: [any]
---

# proof

**Load the `grove` skill now.** Then load the `coordinating-editorial-stages` skill, and
then load the `drawing-figures` skill. These are bare skill names. If your harness
requires a plugin namespace, use the namespace under which each skill is
actually installed. Do not assume one. If
you cannot find or read a skill named here, follow the launch prompt's rule for
a missing kind skill.

`draft`, `copy-edit`, `art` and `proof` are one family with one procedure. The
`coordinating-editorial-stages` skill states that procedure. It says what a stage is, and it
states the rule of one charter for each stage. It says how each stage cuts the
next, how work goes forward and back, and what review a stage may use. This
skill states none of it a second time.

The `grove` skill, Grove's shared spine, holds everything else. That covers the
constraints, the bootstrap, and the procedures to execute, decompose, retire
and commit. What follows belongs to `proof` alone, and no other file states it.

**proof** runs AFK, with no human at the keyboard. It is the final read of the
whole document. It looks for errors that the earlier stages introduced or
missed, and it makes the last check that the document is whole. **Its scope is
the whole document, and every class is in its charter.** It is the one stage
with no charter boundary.

## What it reads

Read the whole contract: the reader outcome, the entry routes, the coverage
inventory, the status statements and the viewing environments. `proof` owns
no content and no wording. It corrects errors in every class, and it does not
load another stage's skill to do so.

## Walk every entry the contract declares

An entry route is a way by which a reader comes into the document. The
learning route leads from the first page. A direct entry leads straight to one
rule, anchor, example or figure.

**Walk each declared entry route from its entry, including the direct rule,
reference, example and figure entries.** Check that model context and examples
are present where new notation appears.

**Check coverage against the contract's inventory, when there is one.**

## Read it where its readers read it

**Check the document where its readers read it.** Check these four things:

- Figures load.
- Links and anchors resolve.
- Aids are set apart from the normative text beside them.
- Each check is reported as the property that it establishes.

When you check figures, check them against `figure-format.md`, the figure
contract of the `drawing-figures` skill.

## What only this stage can see

Every earlier stage reads for its own class. This stage reads for **coherence
across the whole document**. These are examples of a failure of coherence:

- Two places give two values for one fact.
- A closing summary contradicts a table hundreds of lines above it.
- One term is counted one way on one page and another way elsewhere.

**Status statements, terms and figure vocabulary agree across the set.**

**Read the headings, openings, table summaries and captions in document
order.** Check three things:

- Together they tell the document's story.
- Each names its subject positively.
- No relationship is left compressed where the reader first meets it.

**Keep a human reader's test as separate evidence.**

## A clean proof is not reader understanding

A reader checkpoint is a planned read of the document by its intended reader,
or by a labelled stand-in. The contract declares each checkpoint.

**A clean proof establishes coherence and delivery, not reader
understanding.** Your result says so, and it names the reader checkpoint that
would test it. When the contract declares no reader checkpoint, say that none
is scheduled.

## You are last, so you hand nothing forward

Clear the node brief's `## Handed forward` list. For each entry, do one of
these three things:

- Close it.
- Turn it into a re-run leaf of the stage that owns it.
- When you close the node, state that the entry survived, and why. The close
  then promotes the entry upward, into the parent brief, a decision record or
  the glossary. So the entry is not lost.

**An entry left in the list when this stage retires is a defect nobody owns.**

## You cut no next stage — unless you send work back

In the ordinary case, you are last. When you retire, the document's node has
no live leaf, and it closes. A correction run that you cut is the exception.
Its leaves keep the node open by construction. So the node closes when a
`proof` retires having sent nothing back and cleared the `## Handed forward`
list.

## This stage is in the pipeline as the stated fallback, not on measured evidence

A comparison that would test this stage has it in both of its arms. So nothing
has established what the stage contributes. Two things follow:

- A proof session that finds nothing has still done its job.
- A run of defects in one earlier stage's class is evidence about **that**
  stage. Record that evidence in the re-run leaf that you cut.
