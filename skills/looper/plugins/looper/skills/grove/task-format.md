<!-- grove reference file — the task-file shape -->

# task-format — the leaf task file

Grove keeps a workstream as a tree of task files under `.grove/`. A **leaf** is
one task file, and one session does its work. A **node** is a directory that
groups leaves, and `brief-format.md` states its format. The **driver** is the
`grove` program. It picks the next live leaf and launches a session for it.

This file states the format of a leaf. It names the parts that Grove's programs
read, which are the fields of the filename. It also states the conventions that
sessions write by hand: the steps of a composed shape, the declaration lines
and the shape of the body. Each part says which of the two it is.

Three questions are about how a session acts, so this file leaves them out. They are
when to cut a leaf, how the steps of a composed shape relate, and what a
session may spend on doubt. `references/decompose.md` and
`references/execute.md` state each one where a session meets it.

## The name, field by field

A **leaf** in a grove is a single `.md` task file, named
`NN-[DONE-|ABANDONED-]<session-kind>--<slug>-k<key>.md`. Examples are
`01-requirements--plan-k1.md` and `03-impl--extract-k7.md`. The name has five
fields, all parsed and all structural:

| field | what it does |
|---|---|
| position `NN` | A number for each level, with at least two digits and no extra leading zero. It gives the leaf's place among its directory's children, and it orders the walk of `grove-llm pick`, which finds the next live leaf |
| outcome infix | Absent while the leaf is live. `DONE` marks retired work (`03-DONE-impl--extract-k7.md`), and `ABANDONED` marks a path decided against (`03-ABANDONED-impl--extract-k7.md`, `leaf-prune`). Either one keeps the leaf out of `pick`, marked in place |
| session kind | A kind whose `grove-<kind>` skill is installed. The table below describes the methodology's kinds, and it does not decide which kinds exist. The owner's launch policy selects a command for this token |
| slug | A human name for the **artifact**, not for the leaf's role |
| key `-k<key>` | A positive decimal with no leading zero. It is the stable identity and the terminal token. It is assigned once and never reused |

The slug and the key together are the **work-item handle** that `resolve`
finds. The next key is allocated above the highest key in the tree. A leaf's
title comes from its filename. A node's title and handle follow
`brief-format.md`. The file itself is freeform Markdown. A guide follows, not a
schema.

**What is convention rather than grammar** is everything that a name might
imply about *another* leaf. A composed shape is a set of leaves that work on
one artifact, such as a producer, its review and the integration of that
review. Three things relate those leaves:

- The shared stem that the steps of a composed shape carry. The stem is the
  producer's slug, without a key.
- The relative order of those steps.
- The two declaration lines in their bodies, `**Reviews:**` and
  `**Integrates:**`.

Each of those is written by hand and parsed by none of Grove's own code. That
code reconstructs no relationship from a filename, a position or a body.

That gives the test for a convention. A convention that *adds* what Grove does
not parse is legible. A convention that *duplicates* a parsed field can
disagree with that field. A bare stem passes the test, because it adds the
relationship and repeats no field.

With the kind in the name, `pick`, the driver's launch and your own eye can
read a session's discipline from `find .grove`. None of them needs to open a
file.

Reading is strict in both directions. Every task-shaped leaf name (live, `DONE`
or `ABANDONED`) must carry a well-formed kind and slug, separated by the first
`--`. A malformed name stops tree operations, which name the path and the
canonical form. The separator makes parsing unambiguous even when one kind is a
prefix of another. Foreign files in the tree that are not tasks stay ignored.

## The kinds

A kind names the procedure that a leaf's session follows. The set of kinds is
**partly parameterised, and no longer uniform**. It has these parts:

- Five producers, each with its own `review-` and `integrate-review-` step.
- A research pair, which one combine step unites.
- A four-stage editorial pipeline, whose stages take neither step.
- One step that the driver owns.

**It is this methodology's set, not grove's.** Grove's programs hold no list of
kinds and no count of them. A kind is any well-formed token: lowercase ASCII
letters, digits and single dashes, with no `--`. The kinds that exist are the
installed `grove-<kind>` skills. A kind exists **if and only if** a skill of
that name exists, and the next one is authored, not compiled. The table below
describes the methodology's kinds, and it does not decide which kinds exist.

Grove spells exactly two tokens itself, at the two places where it writes a
leaf with no session to delegate to:

- `requirements`, for the scaffolding of a new grove's root.
- `finish`, for the leaf of the teardown at the end of a grove.

| kind(s) | its review step | its integration step | pack |
|---|---|---|---|
| `requirements` | `review-requirements` | `integrate-review-requirements` | `RequirementsSkills` |
| `design` | `review-design` | `integrate-review-design` | `DesignSkills` |
| `planning` | `review-planning` | `integrate-review-planning` | `grove` |
| `prototype` | `review-prototype` | `integrate-review-prototype` | `EngineeringSkills` |
| `impl` | `review-impl` | `integrate-review-impl` | `EngineeringSkills` |
| `research-a` + `research-b` | — | `combine-research` | `ResearchSkills` |
| `draft` → `copy-edit` → `art` → `proof` | — | — | `WritingSkills` |
| `finish` — driver-reserved | — | — | `grove` |

**A `—` says that the kind takes no step of that column at all.** It does not
say that the step is still to be authored, or that review is skipped by
convention. The cell answers *what is this kind's review step*, and for three
of these rows the answer is that it has none.

The methodology's kinds ship in several packs, so this page keeps no count of
them. A pack is a set of skills that ships together. The last column names the
pack that ships each row's skills. `grove` is the plugin in Grove's repository,
and the README of each other pack lists its kinds.

Each kind's own `grove-<kind>` skill carries the discipline that it runs under,
inline or by a directed load of its family's file. A family is a group of kinds
that share one procedure, such as the five review kinds. A family whose kinds
all ship in one external pack keeps that file in a family skill of that pack.
Any other family keeps it in this common skill, `grove`. Whether a kind runs
with a human present or alone is stated on its own page.

The research row holds **two** kinds, not one kind run twice. `research-a` and
`research-b` share a discipline, but they are separate kinds. So the tree
always records two separate surveys. The owner's policy can send the two kinds
to different commands, and so to models that draw on different sources. Whether
the two surveys draw on two independent corpora depends on that policy. The
tree makes no forecast about it.

The editorial row holds **four** kinds, and its arrow is pipeline order, not a
chain of reviews. Each stage is a producer that reads the whole document and
*fixes* within its own charter. So the stage after it is not a review of it,
and it takes no `review-`/`integrate-review-` pair. The stages are also
mandatory, not lazy: each of the four runs, and no stage waits to earn its
place. A measurement settled which stages exist.

The four share one family file, the family skill `editorial-family` of
WritingSkills. Each of their skills directs a load of that skill by name.

`finish` is the leaf that the driver reserves for the complete finish cycle,
which tears the grove down. The grow verbs, the commands that add leaves,
refuse to create one. Retire, prune and decompose refuse it as an operand.
`leaf-insert` may target it only to put ordinary work *before* teardown.

## Suggested shape

```markdown
# <slug>-k<key>

## Goal
What this one session must deliver.

## Context
Pointers *beyond* the brief chain — specific files, prior leaves, ADRs — that
this task in particular needs. The brief chain and glossary are read anyway;
list only the extras.

## Done when
Concrete, checkable completion conditions for this task.

## Notes
Anything else the executing session should know.
```

The example is complete. The brief chain is the brief of each node from the
root down to the leaf. An ADR is a decision record, and the
`recording-decisions` skill states its format.

A sixth section appears when a session is keeping one: **`## Decisions (running
log)`**, with one paragraph for each settled question. It is part of the body's
shape. `references/execute.md` says *when* to append to it.

The first-line header is the **position-free handle** `# <slug>-k<key>`. The
mutable position `NN` and the kind both live only in the filename, never in the
body. So a reorder or an insert is a pure file move, with no rewrite of
content. It is also the same stable handle that you cite in commit messages.
Grove's architecture document states that rule as task-tree-scheme §5. When
this leaf is decomposed into a node, the handle gains the suffix ` — brief`
(`# <slug>-k<key> — brief`), and nothing else changes.

A review or an integration adds one line that declares what it composes with.
That line is written by hand and parsed by none of Grove's binaries:

```markdown
# sync-design-k14

**Reviews:** sync-design-k13
```

**The body carries nothing that routes its own session**: no kind, no harness
and no model. A generated leaf is the header plus those four empty sections.
Every `**…:**` line that a leaf ever carries is written by hand. Two of them
are the composition relationships that the *creating session* writes,
`**Reviews:**` and `**Integrates:**`. They describe how artifacts compose, not
how a session is launched.

The third is a review's alone. It is one `**Creator:**` line, directly under
`**Reviews:**`, and it is **the only record of a past session any body
carries**:

```markdown
**Reviews:** sync-design-k13
**Creator:** recorded <canonical JSON receipt>
```

The line carries the selected provider evidence of the session that finished
the reviewed producer. Provider evidence is a receipt of the owner's policy
selection for that session. The caller-owned policy wrapper supplies the
versioned, canonical receipt, not a Ravel run lookup. `references/retire.md`
states who writes the line, when, and when it is removed instead. For an
artifact finished without evidence, the owner's `**Creator:** declared
<provider>` takes its place.

Only an explicitly original installed-v22 driver session retains
`**Creator:** run <run-id>`, for its legacy policy. New consumers refuse that
form without access to the old store. None of Grove's binaries reads the line.
Its reader is the Grove caller adapter that the owner's policy explicitly
imports. Everything about the launch still comes from the filename's kind and
from what the owner's policy returns for it (`references/driver.md`).
