# drawing-figures: intended semantics

This record states what the general skill `drawing-figures` makes an agent
do, what it forbids the agent, and what it leaves the agent free to do. The
agent is any session that draws, keeps or checks a figure for a person. It
is also a session that sketches a view in an exchange with a person. A review compares each
later change of the skill with this record. A change that would make the
record false is substantive, and the owner decides it.

The skill is new in `documents-and-figures-k186`. That task moved its file
out of Grove's common skill, `grove`, by the design of `core-rules-move-k94`
and the owner's decisions in `looper-decisions-k100`. The owner named the
skill in question 5 of that sitting. The move changed no rule. It replaced
Grove's words with words for any session, as
`docs/adr/skills-are-layered-by-subject.md` directs.

## Sources

- **The original text.** The snapshot commit `d6f362ff` on `main` holds it,
  at `looper/plugins/grove/skills/grove/FIGURE-FORMAT.md`. That commit holds
  Grove's `main` at commit `a0e7825e`, the release commit of Grove v22.15.0.
- **Upstream.** `figure-format.md` adapts the levels of the C4 model by Simon
  Brown, <https://c4model.com>, under CC BY 4.0.
  `LICENSES/c4-model.LICENSE` holds the notice.
- **Changes before the move.** The conversion `spine-documents-conversion-k115`
  and the cleanup `spine-documents-k98` reworded the file by the writing
  rules. The record `skills/looper/docs/semantics/grove.md` gives their
  readings, such as the reading of C4 and "below it".
- **The move.** `FIGURE-FORMAT.md` became `figure-format.md` in this skill.

## Purpose and when the skill applies

The skill lets a session draw a figure that a person can read and trust. A
figure is a diagram, a chart or a sketch, and it answers one reader question.
The session reads `figure-format.md` before it draws, keeps or checks a
figure, and before it sketches a view in an exchange with a person. The
description names the same occasions.

A Grove session reaches the skill through directed loads. `grove-art`,
`grove-proof`, `grove-design` and `grove-requirements` load it. The general
skill `asking-a-person-to-decide` loads it before a session draws a view for
a question, and Grove's common skill loads that skill in every session.

`person-skills-k185` added the rule of question 7 of `looper-decisions-k100`.
The owner approved its content, which the running log of that sitting states
in this sentence:

<!-- tc: off because the sentence is quoted verbatim from the running log -->
> The text of a figure for a person follows the same rules for communicating
> clearly as any other text for a person.
<!-- tc: on -->

The wording in `figure-format.md` is the work of `person-skills-k185`, and a
review reads it.

## What the skill makes the agent do


- **Keep notation, model and renderer apart.** The notation gives symbols
  their meaning, the model is the subject, and the renderer draws.
- **Choose the view by the reader's question and level.** The levels are
  model, structure, sequence, state, timing, grammar or a concrete snippet.
  Before a renderer choice turns on a dated capability fact, the session
  rechecks the fact and cites it with its date. The dated facts are in the
  `writing-documents` skill, and the session loads that skill to read them.
- **Run from context to detail through only the levels that add value.** C4
  serves where the subject is a software system or an ecosystem, and other
  views serve below it. A page links back to an overview where that orients
  the reader, and it does not repeat the overview on every page.
- **Make the figure state its scope and its entry.** The title states the
  figure's type and scope, and the figure says what it omits. It has an
  identifiable reading entry. Labels sit on the elements that they name. Each
  one-way arrow carries a specific verb, on the arrow or through a line style
  that the key names.
- **Make each convention identifiable.** Each symbol, colour, line style or
  abbreviation that the figure chooses is identifiable on or beside it. The
  declared reader decides whether the figure teaches the notation itself.
  Colour never carries meaning alone.
- **Keep one visual vocabulary per set.** A set keeps one symbol and colour
  per concept, the prose's names and one legend convention. It adds a diagram
  kind only when the question changes, and no decoration without meaning.
- **Make the information reachable in text.** Prose, an equivalent textual
  form such as the grammar, and a text alternative reach it. They do not
  narrate notation that a fluent reader reads.
- **Write the text of a figure by the rules for any text for a person.** The
  title, the labels, the key and the text alternative follow the rules of the
  general skill `communicating-clearly`. The session loads that skill before
  it writes that text.
- **Place a figure where its question is asked.** A semantic relationship sits
  with its explanation. A lookup view sits at its lookup destination, with
  links from elsewhere.
- **Check a figure against its formal source.** A figure drawn from a grammar,
  a schema or a model is checked against it. What the notation cannot show is
  stated beside the figure, with links to the rules.
- **Commit a tool-rendered figure with its source.** The editable source and
  the tool-generated SVG go in together, with the tool version, the layout
  settings and the regeneration command recorded. A repeatable recipe checks
  regeneration. Drift after a tool upgrade is regenerated and reviewed. A
  figure in the page's own bytes is its own source, and a contract that admits
  only the page's own bytes never fires this rule.
- **Keep three results apart.** Agreement of source and SVG, inspection in the
  declared environment and reader understanding are separate results. None
  stands in for another.
- **Sketch simply in a live exchange.** An exchange that settles requirements
  or a design sketches in the simplest dialect that answers the question. The content
  rules bind the sketch, and the delivery rule binds once someone commits it.
  A session that keeps an agreed exchange view commits its SVG export under
  that rule. A sketch that nobody commits keeps its live rendering.

## What the skill forbids

- Colour never carries meaning alone.
- A set adds no decoration without meaning.
- No result among source agreement, inspection and reader understanding stands
  in for another.
- The text that reaches a figure's information does not narrate notation
  that a fluent reader reads.

## What the skill leaves the agent free to do

- A figure teaches its notation as the declared reader needs.
- A line style that the key names may carry a verb that many arrows share.
- A sketch in a live exchange may use a simpler dialect than the document's
  figures. A sketch that nobody commits needs no SVG.

## What stays in Grove

The skill names no Grove task, kind, file or command, except in provenance
notes. The four kind skills that load it are Grove's part. `grove-art` owns
each figure of a document, and `grove-proof` checks figures. A `design`
session draws views, and a `requirements` or `design` session sketches in its
exchange.

## Names that changed in the move

| Original name | Name now | Where |
|---|---|---|
| `FIGURE-FORMAT.md` | `figure-format.md` | the file |
| "FIGURE-FORMAT — what a figure promises its reader" | "The figure format — what a figure promises its reader" | the title |
| the list of the sessions `art`, `proof`, `design` and `requirements` | each figure that a session draws, keeps or checks, and a sketch in an exchange | the scope |
| "In a live requirements or design exchange" | "In a live exchange that settles requirements or a design" | the sketch rule |
| "`references/documentation-toolchain.md`" | the toolchain file of the `writing-documents` skill, with a directed load | "Choosing the view" |

## Pinned wording

The communication manifest pins the eleven figure rows. Each keeps its phrase
and its list of kinds. Ten bind `art`, `proof`, `requirements` and `design`,
and `sketch-clauses` binds `requirements` and `design`. The run of core ships
neither of those two kinds. So that run lists the Grove half of
`sketch-clauses` as not checked, and the aggregate with the requirements or
design pack checks it.
