<!-- writing-specs reference file — the spec format -->
<!-- Provenance: this file is Grove's SPEC-FORMAT.md, moved here from Grove's
     common skill with its Grove words made general. -->

# The spec format — the spec

A **spec** is the design of one area of the system. It is written for people,
and a team can share it. It comes after the full interview that settles the
requirements with a person, and before the work is split into tasks. The
person reviews and agrees it.

## When one is written

A session writes a spec at a **genuine agreement point**, and nowhere else.
That is the point where a person approves the design's shape, before the work
is split into tasks. **Most increments write none**. An artifact is created
only when it earns its place. If nobody has to agree to anything before the
work is cut up, there is no agreement point. The design then stays in the
notes that the work's tasks share.

## The set is current-state

`docs/specs/` is a **minimum coherent set describing the design's current
state**. It is the same rule as for `docs/adr/`, at a coarser grain. Change the
set in place:

- Edit a spec in place as understanding changes.
- Merge two specs whose designs converged.
- Split a spec that turned out to cover two areas.
- Delete a spec that no longer describes anything.

Never date or number the filename, and never append a superseding spec. The
specs hold the present, and the version control system holds the past.

**The membership test.** *Would a session on an unrelated future task need to
read this?*

- **Yes** → it is a spec. It outlives the work that wrote it.
- **No** → it belongs in the notes of the work. Work-orders, keep/delete
  tables, and "the input for the next three tasks" are such notes, and they
  end with the work.

**The grain rule.** An ADR, a decision record, records *one decision and its
trade-off*. A spec describes *how an area works*. A spec **cites** the ADRs in
its area and never restates them. If a spec restates an ADR, the two sets will
disagree, and after that neither binds.

## Suggested shape

This shape is a guide, not a schema. Include a section only when it is worth
its cost. The example is complete.

```markdown
# <slug>

## Problem
What is wrong, and why now — in the reader's terms.

## Solution
The shape of the design — in the reader's terms.

## Decisions
The settled calls: the modules built or modified, their interfaces, technical
clarifications, architectural decisions, schema changes, API contracts.

## Test seams
The seams the work will be tested through, agreed with the person.

## Out of scope
The non-goals, and the deliberate non-actions with the reason each was rejected.
```

Optional: user stories, in the form `As an <actor>, I want <feature>, so that
<benefit>`. Add them where the area has distinct actors whose needs would
otherwise stay unstated.

<!-- The requirements language below is adapted from OpenSpec
     (Fission-AI/OpenSpec, <https://openspec.dev/>) — the requirement/scenario
     spec language only, none of its delta headers, validation, or
     change-folder machinery — MIT licensed; see LICENSES/openspec.LICENSE.
     Grove adapted it, and the text moved here with this file. -->

Optional: a `## Requirements` section. Add it where the area has a behavioural
surface whose acceptance criteria would otherwise stay vague. As with every
section, include it when it is worth its cost, not because the shape names it:

```markdown
## Requirements
### Requirement: <title>
The <system> SHALL <specific behavior>.

#### Scenario: <short description>
- **WHEN** <action or condition>
- **THEN** <expected outcome>
```

Write one `### Requirement:` for each behaviour, with a SHALL statement
specific enough to test. Each `#### Scenario:` is one acceptance case. The
pairing rule is this: the scenarios say *what must pass*, and `## Test seams`
says *where it is tested*.

## Three rules

**Synthesise. Never re-interview.** The full interview that settled the
requirements with the person *is* the interview, and it already happened,
before the spec. A spec synthesises the agreed requirements, their decision
log and the understanding of the codebase that the interview built. A session
that writes a spec by asking the questions again runs the full interview
twice.

**Behavioural, not procedural.** Describe interfaces, types and behavioural
contracts. Write no file paths, no line numbers and no code, because they go
stale faster than the decisions they illustrate.

*One exception:* a prototype produced a snippet that encodes a decision more
precisely than prose can. Examples are a state machine, a reducer, a schema and
a type shape. Put the snippet inline in the relevant decision, trimmed to the
part that holds the decision. Note that it came from a prototype. The snippet
is not a working demo.

**Speak the project's language.** Use the vocabulary of `CONTEXT.md`
throughout. Respect the ADRs in the area that you change.

## Test seams

A seam is a place where a test can replace behaviour without an edit to the code
under test.
Sketch the seams that the feature will be tested through. Then **check with the
person that they match expectations**. That check is a question of the
interview, made before the spec is written, not after. Three rules govern the seams:

- Prefer existing seams to new ones.
- Propose any new seam at the highest point you can.
- Use as few seams across the codebase as you can. The ideal number is one.

The `designing-code-structure-and-interfaces` skill goes deeper into what a seam *is* and how to judge
one. **Without that skill, these three rules and the definition of a seam
above bind as they stand.**

An increment can cover code that will be tested and still write **no** spec.
That is the common case. Then record the agreed seams in the notes that the
work's tasks share. Those notes bind the tasks without a new artifact. Once
the tests exist at the seam, the tests are the record.
