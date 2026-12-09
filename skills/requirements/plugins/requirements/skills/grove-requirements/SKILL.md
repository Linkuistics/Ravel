---
name: grove-requirements
description: The skill for a Grove `requirements` session. The session works with a human to establish what should be built, in the human's own words. It interviews the human one question at a time when the answers to three or more open questions are linked in one group. When its task asks for it, it tests a finished document with the document's intended reader. Use when the launch prompt names this skill, or when running a `requirements` session in a Grove working tree.
harnesses: [any]
---

<!-- adapted (paraphrased into grove's voice, not bundled verbatim) from
     mattpocock/skills@d574778f94cf620fcc8ce741584093bc650a61d3
     (skills/engineering/wayfinder/SKILL.md, "Chart the map" step 2's no-fog
     early exit) — MIT licensed; see LICENSES/mattpocock-skills.LICENSE. -->

# requirements

**Load the `grove` skill now.** `grove` is the bare skill name. If your
harness requires a plugin namespace, use the namespace under which `grove` is
actually installed. Do not assume one. If you cannot find or read the `grove`
skill, follow the launch prompt's rule for a missing kind skill.

Then load the `drawing-figures` skill in the same way. Its rules bind each
view that this session draws in its exchange with the human.

Grove drives a workstream, a grove, as a tree of task files. A leaf is one
task file, and one session does its whole work. A node is a directory of
leaves that share a goal, and its brief states that goal. A kind is the type
of session that a leaf runs, and each kind has its own skill.

The `grove` skill is the common skill: the skill of every kind loads it
first. It holds everything that this kind does not own: the constraints, the
bootstrap, and the execute, decompose, retire and commit procedures. What
follows belongs to `requirements`, and no other file states it.

A **requirements** session runs with a human: a person answers the session's
questions while it runs. The session establishes *what* should be built, in
the human's own words. That aim is unconditional. The interview that the
sections below describe is not.

## Whether the work needs a task tree

This section applies to the first leaf of a new grove. In a later leaf, the
tree already exists, and this section does not apply.

If this session finds that the shape of the work is already clear, say so and
do the work directly. The shape is clear when the path to done is already
clear, and when the whole work fits one session. Such work does not need a
tree, a chain of briefs or a fresh session for each leaf. Do not wrap it in
them.

Running `grove` with no arguments scaffolds a tree in any working tree that
has no tree yet, and it creates a first leaf. That mechanical fact is not the
signal to keep a tree. The signal is uncertainty about the shape of the work
from session to session. That is work whose shape you cannot see past the next
session or two.

<!-- tc: depart synonym-rotation because "launch prompt" is the fixed name of the prompt that the driver writes, not a verb for starting -->
When you finish the work, retire this leaf. The driver then starts the session
that finishes the grove, because no live leaf remains.

## When to run the full interview

The full interview questions the human one question at a time.
`interview.md` holds its **full procedure**. It runs **only when three or
more of this leaf's open questions have interdependent answers**. Two answers
are interdependent when the answer to one changes the answer to the other.

The three or more questions form one group that such answers link together.
When A links to B, and B links to C, the three form one group. Two separate
pairs of linked questions do not meet the threshold.

Below that threshold, put each open question to the human without the full
procedure. Record the human's decisions, and proceed.

An interrogation over settled ground costs a human's attention and returns
nothing. So a pre-decided question, whose answer is already decided, is not an
interview question. If you already know the answer and only want it executed,
record it and continue. If the brief's questions are *all* pre-decided, say
so. The work behind them is an `impl` leaf, a task that produces code,
documents or tests.

When the leaf meets the threshold, `interview.md` is the procedure. One rule
makes that interview useful rather than a formality. **Never put two questions
in one prompt**, even closely related ones. The answers conflate: one reply
mixes the two answers.

Where two questions truly interdepend, ask the *foundational* one first, and
wait. Then carry its answer into the *derived* one. The derived question is
only meaningful once the human settles the foundation.

## Rehearse each question before you ask it

Before the human sees a question that asks for a decision, rehearse it with a
fresh subagent. Give the subagent only the question and its options, and no
other context. The subagent states the decision and the consequences of each
option in its own words.

Compare that statement with what you mean the question to ask. The rehearsal
fails when the statement misses the decision, or misses or changes a
consequence of an option. After the first failed rehearsal, rewrite the
question. Then rehearse the new text with another fresh subagent.

Ask the human after a rehearsal passes, or after the second failed rehearsal
of one question. After the second failure, do not rewrite the question again.
Ask the text that the second rehearsal tested, and tell the human which part
the rehearsals misread. If the harness cannot start a subagent, ask the
question, and tell the human that it had no rehearsal.

## Agree the test seams while the human is here

A seam is a place where a test can replace behaviour without an edit to the
code under test. When the work that this session specifies covers code that
tests will exercise, sketch the seams that the tests will go through. Put them
to the human *before* the design is committed: "these are the seams — do they
match what you expected?" That check is one of the interview's questions, but
it does not wait for the threshold. Make it in every `requirements` session
whose work covers code that tests will exercise. Before you sketch the seams,
load the `writing-specs` skill. Its `spec-format.md` holds the rules for
choosing seams, and it says where to record the agreement.

## A leaf that holds a reader checkpoint

A reader checkpoint is a read of a finished document by its intended reader,
or by a stand-in with a label that says so. **When this leaf holds a reader
checkpoint, `reader-test.md` is the procedure.** A document contract declares
the checkpoint. The contract records the decisions that the document's text
must serve, such as its reader and its structure. The session that created the
document's leaf placed this leaf after the document's `proof`, the last
editorial stage. Read `reader-test.md` only in a leaf that holds a reader
checkpoint.

## The first leaf of a new grove

The driver is Grove's program that picks each leaf and starts a session
for it. The first leaf of a new grove is a `requirements` leaf. The driver
created it before any agent existed. Its only input is the human's own words,
because nothing else is on disk yet.

For a **small** workstream, the session of the first leaf may resolve
requirements, design and planning in that one leaf. It may also create the
later leaves itself. For a larger workstream, the session of the first leaf records
what it settled. It then adds a `planning` leaf, in which a fresh session
splits the work into leaves. Grove's architecture document states the rules
for a new grove, under the name `fresh-grove-start-contract`.
