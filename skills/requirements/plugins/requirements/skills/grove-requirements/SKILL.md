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

The `grove` skill is the shared spine. It holds everything that this kind does
not own: the constraints, the bootstrap, and the execute, decompose, retire and
commit procedures. What follows belongs to `requirements`, and no other file
states it.

**requirements** (HITL) establishes *what* should be built, in the human's own
words. That aim is unconditional. The interview below is not.

## Whether the journey needs a map

If this session finds no real fog, say so and do the work directly. No real
fog means that the path to done is already clear, and that the whole work fits
one sitting. Do not wrap such work in a tree, a brief chain and a relaunch
cycle that it does not need. Bare `grove` scaffolds a tree and mints a first
leaf in any working tree without a root. That mechanical fact is not the signal
to keep a tree. The signal is fog from session to session: work whose shape
you cannot see past the next session or two.

## The threshold for a full grilling

`grilling.md` holds the **full procedure, one question at a time**. It runs
**only when three or more of this leaf's open questions have interdependent
answers**. Below that threshold, record the decisions and proceed.

An interrogation over settled ground costs a human's attention and returns
nothing. So a pre-decided question is not a grilling question. If you already
know the answer and only want it executed, record it and continue. If the
brief's questions are *all* pre-decided, say so. The work behind them is an
`impl` leaf.

When the leaf meets the threshold, `grilling.md` is the procedure. One move
makes that interview productive rather than ceremonial. **Never put two
questions in one prompt**, even closely related ones, because the answers
conflate. Where two questions truly interdepend, ask the *foundational* one
first, and wait. Then carry its answer into the *derived* one. The derived
question is only meaningful once the human settles the foundation.

## Agree the test seams while the human is here

When the increment covers code that tests will exercise, sketch the seams that
the tests will go through. Put them to the human *before* the design is
committed: "these are the seams — do they match what you expected?" That check
is a grilling move. This session has a human in the loop, so it makes the
check. `SPEC-FORMAT.md` says where to record the agreement.

## A leaf that holds a reader checkpoint

**When this leaf holds a reader checkpoint, `reader-test.md` is the
procedure.** A document contract declares the checkpoint. The session that
cut the document's leaf placed this leaf after the document's `proof`. In a
leaf without a reader checkpoint, do not read that file.

## The fresh grove's bootstrap leaf

The first leaf of a brand-new grove is a `requirements` leaf. The driver
minted it before any agent existed. Its only input is the human's own words,
because nothing else is on disk yet. The bootstrap session of a **small**
workstream may resolve requirements, design and planning in that one leaf, and
cut the leaves itself. The bootstrap session of a larger workstream records
what it settled. It then adds a `planning` leaf, which a fresh session
decomposes (`fresh-grove-start-contract`).
