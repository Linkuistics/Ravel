---
name: grove-art
description: The `art` session kind, the third stage of Grove's editorial pipeline. It makes and corrects the document's figures, in the medium that the document's contract admits and in no other. Use when a Grove mandate names this skill, or when running an `art` session in a Grove working tree.
harnesses: [any]
---

# art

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
and commit. What follows belongs to `art` alone, and no other file states it.

**art** runs AFK, with no human at the keyboard. Its charter is the document's
figures. A figure here is a table, a list figure or a diagram. The charter
covers what such a figure can carry, and nothing else.

## What it reads

Read the contract's figure needs and the expertise it declares for each
representation. Read the admitted media and renderers, the viewing
environments and the prose contract's terms.

## Meet the figure contract, and own the figure's text

**Every figure drawn or kept meets `figure-format.md`, and `art` owns source
and rendering agreement.** That format file is the figure contract, and it is
part of the `drawing-figures` skill.

**Figure titles, labels, keys, captions, role statements and text
alternatives are `art`'s, written in the prose contract's terms and read with
the adjacent prose.**

## Work in the medium the document's contract admits, and no other

The contract can admit only the page's own bytes. Then a figure is a table, a
list figure or a drawing inside a fenced block of plain text. No file sits
beside the page. **Use only a medium that the contract names.**

## Prefer a shared renderer when diagrams need a unified look

The contract can admit generated figures. Different diagram tools can then
produce inconsistent fonts, line weights, colours or spacing. In that case,
prefer **Typst/CeTZ** for the final drawing. Typst is a typesetting language,
and CeTZ is its drawing package. This is a preference, not a requirement to
migrate every diagram.

Preserve the meaning of the notation. Under a common style, keep each
distinction of the notation, such as kinds of arrow, boundaries or the order of a
sequence.

Mermaid, PlantUML, Graphviz and similar tools may supply the layout. A
pipeline that adopts their coordinates is a pipeline to prove, not a
conversion to assume. Measure the labels with the final fonts and sizes before
the layout. Otherwise, compute the layout again when those measurements
change.

Share the typography, strokes, colours, padding and arrow styles in one
drawing module. [CeTZ](https://typst.app/universe/package/cetz/) provides the
drawing layer. Libraries for one notation, such as
[Fletcher](https://typst.app/universe/package/fletcher/), can build on it.

Before a broad migration, try representative diagrams of different notation
and density. An example pair is a dense architecture view and a sequence
diagram. Compare them at the width of the publication. Then lengthen a label,
and add a participant. Evaluate legibility, fidelity to the meaning,
regeneration and the effort of maintenance.

Before you choose a migration of the whole document, ask the owner. Ask as the execute procedure directs for a
question to a human. Give the trial, its evaluation and your recommendation.
Keep the existing figures until the owner answers.

Keep **one authoritative source for each figure**. Either generate the final
drawing from the layout source, or make the source of the final drawing
authoritative and retire the source that it replaces. Do not maintain two
independent copies that can both be edited. The figure contract states what a
rendered figure records and how a check examines it. Keep the existing figures
until the trial supports a change to the document's rendering contract.

## Two rules, and they are the whole charter

The other sections of this skill say how `art` works. These two rules name the
defects that it owns.

- Some relations the reader would otherwise have to hold in their head.
  Examples are a sequence, a partition, a comparison and a mapping over a set
  of members. Such a relation, **carried only by running prose where a figure
  would carry it, is a defect**.
- **Every figure states its role.** A sentence beside the figure says what the
  reader is to take from it, not merely what its subject is.

## Record a figure you declined to draw, and say which of three reasons it was

When you decline to draw a figure, record the reason. Three reasons are
possible, and each is a different finding:

1. An editorial judgement.
2. A rule in the contract that forbids the correction.
3. *The medium could not carry it.*

Only the third is evidence about the medium itself. Name it only when it is
true. When the real reason is one of the other two, give that reason. The reason
matters: a contract's medium is reopened by that record and by nothing else.
A host that cannot render the admitted notation is a case of *the medium could
not carry it*.

**Last act:** cut the `proof` leaf with `leaf-add`, under the rule of the
`coordinating-editorial-stages` skill. That rule has a condition. When a correction run
already queued `proof`, you cut nothing.
