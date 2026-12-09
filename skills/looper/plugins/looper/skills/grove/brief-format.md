<!-- grove reference file — the node-file and brief shape -->

# brief-format — the node briefing

Grove keeps a workstream as a tree of task files under `.grove/`. A leaf is one
task file, and one session does its work. `task-format.md` states the format of
a leaf. A node groups leaves that share a goal and its context. This file
states the format of a node and of its brief, the text that holds that shared
context.

Every node in a grove is a **directory** with exactly one regular **node file**.
The root's node file is `.grove/_BRIEF.md`. A positioned node is a directory
`NN-k<key>/` with the file `_<slug>.md` inside it. The directory name carries
the node's position and its permanent key. The node file's name supplies the
title, and the file's body is the **brief**. A node's handle combines that
filename's slug with the directory's key: `<slug>-k<key>`.

Titles always come from names, never from headings or other contents.
`_BRIEF.md` belongs only at the root, and `BRIEF` is reserved, not a slug.

The example below is a fragment of a tree. It shows the root and one node with
two leaves:

```text
.grove/
  _BRIEF.md
  01-k7/
    _extract.md
    01-impl--extract-k8.md
    02-DONE-review-impl--extract-k9.md
```

The brief is **process scaffolding**: it supports the work while the grove
lives, and it goes when the grove ends. It is neither the glossary
(`CONTEXT.md`) nor a decision log (`docs/adr/`). It exists so that a session
that executes a leaf can read *three* decision records (ADRs), not fifty. The
brief chain is the brief of each node from the root down to the leaf. It is the
curated path into the project's documented decisions.

**There is one node species, and it always has one node file.** That is, every
node is the same sort of thing. A node groups session-sized leaves that need a
distinct shared scope and context. The placement test in
`references/decompose.md` judges that need. The need for another session alone
does not justify another level.

Every node that grove writes gets a brief.
`leaf-decompose` moves the decomposed leaf's own body in as the brief, and
`root-init` scaffolds the root's brief.

No node exists only because its steps serve one artifact. A node needs the
shared context that the placement test asks for, whatever its steps serve. So
no sort of node means *these steps compose one artifact* and has no context
anyone could write.

A review chain's steps are flat siblings, and each session cuts the next step
as its last act. The research pair's steps are three flat siblings. A pass
series is a node, because its declarations give its passes shared context.
`references/decompose.md` states the three shapes, in "Choosing a composition
shape". `task-format.md` states the convention that relates the steps of a
chain and a pair.

A node's close therefore has
the same work at every node. There is a `Done when` to check against the
subtree, and a brief to promote upward. `references/retire.md` states the
close, in "Closing a node: the four steps".

<!-- tc: depart semicolon because the manifest pins this bold sentence whole, and a conformance control drops its line by that phrase -->
**The node file is mandatory; its body is freeform.** Missing, competing or
misplaced node files make a level malformed. Tree reads and mutations then
refuse the whole tree read, and they name that level and give the canonical
form. A `_`-prefixed entry belongs to this grammar even when it is malformed.
The node file arrives with its node, through `leaf-decompose` or the
`root-init` scaffold.

Sessions edit its body. They add brief sections only when the sections are
worth their cost. Constraints 3 and 4 of `SKILL.md` state that rule. A
suggested shape is not a schema, and an artifact must earn its place.

The session that creates a node writes its brief. That session is a `planning`
task that cuts the tree, or a leaf of any kind that proved bigger than its
brief and decomposed itself. In that case, `leaf-decompose` gives the new
node's first leaf the kind of the leaf that it decomposed, unless `--kind`
names another.

A brief is context, not a task, so it is **never** marked done. A node is done *implicitly*, when
no live leaf remains in its subtree, and its brief stays in place.

When a node is done, the session that closes it promotes anything still live in
the brief. To promote is to move the content up, to the parent brief, a
decision record or the glossary. `references/retire.md` states this step, in
"Closing a node: the four steps".

**Durable content.** A node's *identity* is durable: the permanent `-k<key>`
does not change when a renumber or a reorder moves the node. The same
durability should govern a node's *content*. State behavioural contracts and
named types: what a component does, and what it guarantees.

Do not state the
paths of code files or line numbers. They go stale within a session or two, as
the tree and the code around it both move. A pointer to a decision record, a
spec or the glossary is not such a path, and the shape below lists them.

<!-- adapted (paraphrased into grove's voice, not bundled verbatim) from
     mattpocock/skills@d574778f94cf620fcc8ce741584093bc650a61d3
     (skills/engineering/triage/AGENT-BRIEF.md, "Durability over precision")
     — MIT licensed; see LICENSES/mattpocock-skills.LICENSE. -->

## Suggested shape

This shape is a guide to the body, not a schema (constraint 3). Nothing checks
its sections. Nothing breaks if a section is missing, reordered or renamed.
Include a section only when it is worth its cost (constraint 4).

```markdown
# <slug>-k<key> — brief        (the root brief is titled `# <grove name> — brief`)

## Goal
One or two sentences: what this subtree delivers, and why.

## Done when
The done-criteria rollup for the subtree — the conditions under which every
child is complete and the node is done.

## Decomposition
Why this scope needs a node rather than inline work or siblings under its parent,
what new context its children share, and what their ordering encodes. One line
per child is enough; retain only context new at this level.

## Pointers
- ADRs a session here must read: docs/adr/<slug>.md, …
- Glossary terms in play: <term>, <term> (see CONTEXT.md)
- Specs covering this area: docs/specs/<slug>.md
- Test seams this subtree's leaves share: <seam> (see the writing-specs skill)

## Series                                       (a pass series node only)
The step sequence, the exit condition, the cap, and what happens at the cap —
written before the first pass runs. Plus, if a pass reached the cap, which one
and what it left.

## On the horizon
Foreseen work too dim to leaf yet — a question you cannot yet state precisely,
even if you could not answer it (the fog-or-ticket test, in
references/decompose.md). Once precise, `leaf-add` it — with its `--kind` — and drop the line here.

## Notes
Anything a session needs that is not yet an ADR or a glossary entry. On
retirement, anything still live here is promoted upward (see
references/retire.md, "Closing a node: the four steps").
```

The example is complete. Each section in it is optional.

The fog-or-ticket test of `references/decompose.md` sorts foreseen work. Work
that you can only see dimly is fog, and a leaf is a ticket. A question that
you can already state precisely gets a leaf, even when nobody can answer it
yet. A question that is still too dim to state stays in "On the horizon".

## A series brief declares the repetition

A **pass series** is a node whose children are its *passes*. A pass is work
that was completed and is deliberately done again over one subject
(`references/decompose.md`). The series brief carries what nothing else in a
grove can carry, and it carries it **before the first pass runs**:

1. **The step sequence**: the kinds, in order, that one pass runs.
2. **The exit condition**: a fact that a session can check at the end of a
   pass.
3. **The cap**: how many passes, as a number.
4. **What happens at the cap**: the series stops, and the session says so.
   That is the only possible answer. The brief states it anyway. So the
   session at the cap does not decide, from inside the series, what a cap
   means.

A node whose children happen to repeat, with none of those four written down, is
not a series. Writing them down is the whole of the difference. Nothing parses
a brief, and nothing compares a declaration with what the passes did. So these
four are a discipline that this file records, not a shape that the tree
enforces.

**The exit condition is a fact about the subject, never a trend in what the
passes are finding.** A gate that passes, a threshold fixed in advance and a
checkable state are facts. A later session can check each one and get the same
answer as you. The rule *stop once a pass finds little* is not such a fact,
because it reads the series' own yield as its stopping rule. So a session
already inside the series chooses the number that ends it. The declaration of
the condition in advance exists to prevent exactly that.

**The cap bounds the series, not the work.** Exit means *this shape stops
here*. Work on the subject may go on as ordinary leaves somewhere, with no cap
over them. A brief that states its cap as a claim that the subject will be
finished promises something that the shape cannot deliver.

**A session that reaches the cap writes in the series brief what happened**:
which pass reached it, and what was still unfinished. It cuts no next pass.
Then it finishes its own step, and it retires and commits its leaf in the
ordinary way. The series stops, not the session. That entry is context, not a
log. It says what the series *is* now, stopped at its cap, and the tree does
not carry that state.

A satisfied exit and a reached cap both cut nothing. Without this entry, the
two leave a **byte-identical** tree. A stalled series then looks exactly like a
cleanly exited one, and nothing will detect it.

Say it in that session's commit message too. A brief is the durable place *in
the tree*, and `.grove/` itself does not outlive the finish cycle, which tears
the grove down.

## Each brief adds only what is new at its level

A session reads the **whole brief chain**, root→leaf. A child brief states only
what is *new* at its level. It does not repeat the parent. Pointers accumulate
down the chain.
