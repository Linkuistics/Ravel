# grove-art: intended semantics

This record states what the skill `grove-art` makes an agent do, what it
forbids the agent, and what it leaves the agent free to do. The agent is a
session of the `art` kind, the third stage of the editorial pipeline. A review
compares each cleanup of the skill with this record. A change that would make
the record false is substantive, and the owner decides it.

The record describes the skill after the cleanup of `editorial-skills-k77`,
and after the application `writing-changes-k79` of the proposals that the
owner approved. The record `coordinating-editorial-stages.md` holds the procedure that the
four stages share.

## Sources

- **The original text.** The snapshot commit `bfe85a9e` on `main` holds it,
  at `packs/writing/plugins/writing/skills/grove-art/SKILL.md`. That commit
  holds the trunk of the WritingSkills repository at commit `c15934c3`,
  unchanged.
- **Grove.** The skill came from `plugins/grove/skills/grove-art/` in Grove
  commit `f45c5a53796f2a5bf634fec340cb0d7aef63e184`.
- **Upstream.** The skill adapts no upstream prose. It links to the package
  pages of CeTZ and Fletcher.
- **Changes before this cleanup.** The move from `packs/` to `skills/`
  renamed the file, and it changed no byte. Then `editorial-skills-k77`
  converted the text by the writing rules, in its own commit.
- **Dependencies.** The skill loads the `grove` skill, then the
  `coordinating-editorial-stages` skill and then the general skill `drawing-figures`. It
  cites the figure contract, `figure-format.md`, a file of `drawing-figures`.
  `documents-and-figures-k186` moved that file out of the `grove` skill and
  added the load.

## Purpose and when the skill applies

The skill makes an `art` session own the document's figures. A figure is a
table, a list figure or a diagram. The charter covers what such a figure can
carry, in the medium that the contract admits, and nothing else.

A session applies the skill when a Grove mandate names it, or when it runs an
`art` session in a Grove working tree. The session runs without a human. It
loads the `grove` skill, the `coordinating-editorial-stages` skill and the
`drawing-figures` skill, in that order.

The description in the front matter calls `art` the third stage of Grove's
editorial pipeline. It says that the stage makes and corrects the figures, in
the medium that the contract admits and in no other.

## What the skill makes the agent do

### Read the contract

The session reads the contract's figure needs, and the expertise that the
contract declares for each representation. It also reads the admitted media
and renderers, the viewing environments and the prose contract's terms.

### Meet the figure contract and own the figure text

- Every figure that the session draws or keeps meets `figure-format.md`.
- `art` owns the agreement between a figure's source and its rendering.
- `art` owns the figure titles, labels, keys, captions, role statements and
  text alternatives. It writes them in the prose contract's terms, and they
  read with the adjacent prose.

### Work in the admitted medium

- The contract can admit only the page's own bytes. Then a figure is a table,
  a list figure or a drawing inside a fenced block of plain text. No file sits
  beside the page.
- The session does not introduce a medium that the contract does not name.

### Prefer a shared renderer

- The contract can admit generated figures, and different diagram tools can
  produce inconsistent fonts, line weights, colours or spacing. Then the
  session prefers Typst with CeTZ for the final drawing.
- This is a preference. It does not require a migration of every diagram.
- A common style must not erase a distinction of the notation, such as kinds
  of arrow, boundaries or the order of a sequence.
- Mermaid, PlantUML, Graphviz and similar tools may supply the layout. A
  pipeline that adopts their coordinates needs proof. The session does not
  assume that the conversion works.
- The session measures labels with the final fonts and sizes before the
  layout, or computes the layout again when those measurements change.
- The session shares typography, strokes, colours, padding and arrow styles
  in one drawing module.

### Trial a migration first

- Before a broad migration, the session tries representative diagrams of
  different notation and density, such as a dense architecture view and a
  sequence diagram.
- It compares them at the width of the publication. Then it lengthens a label
  and adds a participant.
- It evaluates legibility, fidelity to the meaning, regeneration and the
  effort of maintenance.
- Before it chooses a migration of the whole document, it asks the owner. It
  asks as the spine's execute procedure directs for a question to a human,
  and it gives the trial, its evaluation and its recommendation. It keeps the
  existing figures until the owner answers.

### Keep one source for each figure

- Each figure has one authoritative source. Either the final drawing is
  generated from the layout source, or the source of the final drawing becomes
  authoritative and the older source retires.
- The session does not maintain two independent copies that can both be
  edited.
- The figure contract states what a rendered figure records and how a check
  examines it.
- The session keeps the existing figures until the trial supports a change to
  the document's rendering contract.

### The charter: two rules

- Some relations the reader would otherwise hold in their head. Such a
  relation is a defect when only running prose carries it, where a figure
  would carry it. Examples
  are a sequence, a partition, a comparison and a mapping over a set of
  members.
- Every figure states its role. A sentence beside it says what the reader is
  to take from it, not merely what its subject is.

### Record a declined figure

- When the session declines to draw a figure, it records one of three
  reasons. The reasons are an editorial judgement, a rule in the contract that
  forbids the correction, and "the medium could not carry it".
- Only the third reason is evidence about the medium. The session names it
  when it is true, and only then.
- That record, and nothing else, reopens a contract's medium.
- A host that cannot render the admitted notation is a case of the third
  reason.

### Last act

The session cuts the `proof` leaf with `leaf-add`, under the rule of the
`coordinating-editorial-stages` skill. When a correction run already queued `proof`, the
session cuts nothing.

## What the skill forbids

- A medium that the contract does not name.
- Two independent editable copies of one figure.
- The reason "the medium could not carry it" when the real reason is one of
  the other two.
- A migration of the whole document before the owner answers.

## What the skill leaves the agent free to do

- To use Typst with CeTZ or not, because the rule is a preference.
- To choose a layout tool, under the proof that the pipeline needs.
- To decide which relations a figure would carry, under the charter.

## Open points

None beyond the shared points of `coordinating-editorial-stages.md`.

## Pinned wording

The folder's conformance manifest, `plugins/communication/conformance/rules.tsv`,
pins one phrase of each rule of this skill. The cleanup kept each phrase word
for word, and it changed no row.
