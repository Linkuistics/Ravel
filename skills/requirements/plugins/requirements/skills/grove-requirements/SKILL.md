---
name: grove-requirements
description: The `requirements` session kind. It establishes what should be built, in the human's own words. It decides whether the open questions meet the threshold for a full grilling. Use when a grove mandate names this skill, or when running a `requirements` session in a grove working tree.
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

Grove drives a workstream, a grove, as a tree of task files. A leaf is one
task file, and one session does its whole work. A node is a directory of
leaves that share a goal, and its brief states that goal. A kind is the type
of session that a leaf runs, and each kind has its own skill.

The `grove` skill is the shared spine. It holds everything that this kind does
not own: the constraints, the bootstrap, and the execute, decompose, retire and
commit procedures. What follows belongs to `requirements`, and no other file
states it.

**requirements** runs HITL, with a human in the loop: a person answers the
session's questions while it runs. The session establishes *what* should be
built, in the human's own words. That aim is unconditional. The interview that
the sections below describe is not.

## Whether the work needs a task tree

Fog is uncertainty about the shape of the work. If this session finds no real
fog, say so and do the work directly. No real fog means that the path to done
is already clear, and that the whole work fits one sitting. Such work does not
need a tree, a chain of briefs or a fresh session for each leaf. Do not wrap it
in them.

Running `grove` with no arguments scaffolds a tree and creates a first leaf in
any working tree that has no tree yet. That mechanical fact is not the signal
to keep a tree. The signal is fog from session to session: work whose shape
you cannot see past the next session or two.

## When to run a full grilling

A grilling is an interview of the human, one question at a time.
`grilling.md` holds its **full procedure**. It runs **only when three or more
of this leaf's open questions have interdependent answers**. Two answers are
interdependent when the answer to one changes the answer to the other. Below
that threshold, record the decisions and proceed.

An interrogation over settled ground costs a human's attention and returns
nothing. So a pre-decided question, whose answer is already decided, is not a
grilling question. If you already know the answer and only want it executed,
record it and continue. If the brief's questions are *all* pre-decided, say so.
The work behind them is an `impl` leaf, a task that produces code, documents
or tests.

When the leaf meets the threshold, `grilling.md` is the procedure. One rule
makes that interview useful rather than a formality. **Never put two questions
in one prompt**, even closely related ones. The answers conflate: one reply
mixes the two answers.

Where two questions truly interdepend, ask the *foundational* one first, and
wait. Then carry its answer into the *derived* one. The derived question is
only meaningful once the human settles the foundation.

## Agree the test seams while the human is here

A seam is a place where a test can replace behaviour without an edit to the
code under test. When the work that this session specifies covers code that
tests will exercise, sketch the seams that the tests will go through. Put them
to the human *before* the design is committed: "these are the seams — do they
match what you expected?" That check is a grilling move. This session has a
human in the loop, so it makes the check. `SPEC-FORMAT.md` says where to
record the agreement.

## A leaf that holds a reader checkpoint

A reader checkpoint is a read of a finished document by its intended reader,
or by a stand-in with a label that says so. **When this leaf holds a reader
checkpoint, `reader-test.md` is the procedure.** A document contract declares
the checkpoint. The contract records the decisions that the document's text
must serve, such as its reader and its structure. The session that created the
document's leaf placed this leaf after the document's `proof`, the last
editorial stage. Read `reader-test.md` only in a leaf that holds a reader
checkpoint.

## The bootstrap leaf of a fresh grove

The driver is Grove's program that picks each leaf and launches a session
for it. The first leaf of a brand-new grove is a `requirements` leaf. The driver
created it before any agent existed. Its only input is the human's own words,
because nothing else is on disk yet.

The bootstrap session of a **small** workstream may resolve requirements,
design and planning in that one leaf, and create the later leaves itself. The
bootstrap session of a larger workstream records what it settled. It then adds
a `planning` leaf, in which a fresh session splits the work into leaves.
Grove's architecture document states the rules for a fresh grove, under the name
`fresh-grove-start-contract`.
