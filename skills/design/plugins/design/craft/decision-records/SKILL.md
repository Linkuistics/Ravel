---
name: decision-records
description: Decision records (ADRs) as a minimum coherent set describing the design's current state. It covers current-state over changelog, edit/merge/split/delete in place, identity by slug not number, the when-to-write test and a minimal template. Use when writing, revising, pruning, citing, or reviewing ADRs / decision records under docs/adr/.
harnesses: [any]
---

# Decision Records

This skill applies when you write, revise, prune, cite or review the decision
records of a project. It says what the set of records holds, what one record
holds, and when a decision justifies a record.

An **Architecture Decision Record (ADR)** captures one design decision: what
was decided, and why it binds. The set under `docs/adr/` is **the minimum
coherent set describing the design's current state**. It holds as few records
as coherently explain three things. They are what the design *is* today, its
still-binding constraints, and the alternatives rejected for a reason. **ADRs
hold the present. The history of the version control system holds the
past.**

> This skill distils its minimal template, its three-part when-to-write test
> and its qualifying examples from the ADR-format material in
> `mattpocock/skills` (MIT) at `b8be62ff`.
> [`../../PROVENANCE.md`](../../PROVENANCE.md) holds the full attribution. The
> minimum-coherent-set framing is original to this skill. That framing covers
> current state over a changelog, rework that edits in place, and identity by
> slug rather than by number.

## The set is the state

Treat the ADR set the way a well-run codebase treats its source tree. The set
describes what exists **now**, not the sequence of edits that produced it.

- **Minimum coherent set.** Prefer a few self-contained ADRs over many that
  cross-reference each other. An ADR that a reader must chase through three
  predecessors to understand is one ADR that pretends to be four. The target
  is the *smallest* set that explains the current design, not the *complete*
  set of decisions ever taken.
- **Current-state, not a changelog.** An ADR states what *is*, and why it
  binds. There is no `superseded by`, no `Status: deprecated` chain, and no
  record of a decision that you changed your mind about. That decision is
  simply *gone from the current design*. The commit that edited or deleted it
  is the audit trail.

## What one ADR holds

One ADR holds the **distilled lesson**, not the meeting minutes:

1. **The decision**: what the design does, as a present-tense fact. An example
   is "the write model is event-sourced; the read model is projected into Postgres".
2. **Why it binds**: the constraint that makes the decision non-obvious and
   costly to reverse.
3. **The alternative rejected for a reason**: only when the rejection is
   non-obvious and someone will otherwise propose it again.

Discard how the team arrived there: who argued what, which options were
floated, and the order of the reasoning. That story belongs to the history of
the version control system.

## Keep the set minimal and coherent

Rework the set **in place** as understanding changes. That is normal
maintenance, not an exceptional event.

- **Edit** when a decision shifts. Never append a superseding record.
- **Merge** when one decision has absorbed another.
- **Split** when a record has quietly grown two independent decisions.
- **Delete** when a decision no longer describes the current design.

After any rework, **reconcile every citation** to the surviving records. A
merge or a deletion that leaves a dangling reference is a defect.

## Cite by slug, never by number

The identity of an ADR is its **slug / title**. The slug is the short
hyphenated name in the filename, such as `event-sourced-write-model`. A number
encodes the order of creation. That order is chronology, the thing that the
current-state rule discards. A number also fights the rework above. Merge two
ADRs, and every later number then states a wrong position.

- Filenames are slug-only: `docs/adr/event-sourced-write-model.md`, not
  `0007-event-sourced-write-model.md`.
- Slugs are unique within a `docs/adr/` directory. The slug is the handle.
- Citations name the slug or the title, so they survive a rework of the set.

## When to write one

Write an ADR only when **all three** hold:

1. **Hard to reverse**: a later change of mind costs something meaningful.
2. **Surprising without context**: a future reader will look at the code and
   wonder "why on earth did they do it this way?"
3. **The result of a real trade-off**: genuine alternatives existed, and you
   picked one for specific reasons.

If any one is missing, there is no ADR to write. An easy reversal will just be
reversed. An unsurprising choice raises no question. Where there was no
alternative, there is nothing to record beyond "we did the obvious thing."

These kinds of decision typically clear all three:

- Architectural shape ("we use a monorepo").
- Integration patterns between contexts ("Ordering and Billing communicate via domain events, not synchronous HTTP").
- Technology choices that carry real lock-in, such as the database, the
  message bus or the auth provider, but not every library.
- Boundary and scope decisions, where the explicit *no*s matter as much as the
  *yes*es.
- Deliberate deviations from the obvious path ("manual SQL instead of an ORM because X"). They stop the next engineer from "fixing" something intentional.
- Constraints that are invisible in the code ("response times must stay under 200ms because of the partner API contract").

## The template

An ADR can be a single paragraph. The value is in recording *that* a decision
was made and *why*. It is not in a full set of sections.

```md
# {Short title of the decision}

{1–3 sentences: the context, what was decided, and why it binds.}
```

Add a section only when it pays for itself. Most ADRs need none:

- **Considered options**, when the rejected alternatives are worth
  remembering. Each option should name **what would reopen it**. Without such
  a trigger, a future reader cannot tell when the rejection stops holding. With
  a trigger, a future reader tests it against present conditions, instead of
  arguing the decision again from the start. Some rejections are closed
  forever, such as a naming call or a dead technology. "Nothing would reopen
  this" is then a legitimate answer. The point is to ask.
- **Consequences**, when non-obvious downstream effects need to be stated.

Do **not** add a `Status` line. A status line belongs to a changelog. An ADR
that exists *is* the current decision. An ADR that no longer describes the
design is edited or deleted, not marked "superseded."
