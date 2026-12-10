# decision-records: intended semantics

This record states what the skill `decision-records` makes an agent do, what
it forbids the agent, and what it leaves the agent free to do. The agent is
any session that writes, revises, prunes, cites or reviews the decision
records of a project. A review compares each cleanup of the skill with this
record. A change that would make the record false is substantive, and the
owner decides it.

The skill has one file of prose, `SKILL.md`, and a licence file. The cleanup
`design-crafts-k104` converted `SKILL.md` by the writing rules, as its own
change. It then added an opening, explained the slug and replaced two
metaphors and an abbreviation with explicit words. The section "Names that
changed" lists them. The cleanup changed no rule. Its proposal is in
`proposals.md`, in the section "decision-records".

## Sources

- **The original text.** The snapshot commit `0a294100` holds it, at
  `skills/design/plugins/design/craft/decision-records/`. The directory holds
  `SKILL.md` and `LICENSES/mattpocock-skills.LICENSE`. That commit is the
  second merge stage's snapshot of DesignSkills.
- **Grove.** The skill came from
  `plugins/linkuistics/skills/decision-records/` in Grove commit
  `c800d311a541b02237f06b5a9b5ddba4c2993765`. The pack's `README.md` names
  that commit. The move added the licence file, a copy of the file in Grove's
  spine.
- **Upstream.** The skill adapts the minimal template, the three-part test of
  when to write a record and the qualifying examples from
  [mattpocock/skills](https://github.com/mattpocock/skills) at `b8be62ff`.
  That source uses the MIT licence. The framing of the set as the fewest records that
  explain the current design is original. So are the rework in place and the
  identity by slug. `plugins/design/PROVENANCE.md` states the same. The
  conversion rewrote the skill's provenance note in controlled English. Its
  facts and its link are unchanged, and the licence file is unchanged.
- **Dependencies.** The skill names no other skill and no Grove command. It
  names `docs/adr/` as the place of the records.

## Purpose and when the skill applies

The skill applies when the agent writes, revises, prunes, cites or reviews the
decision records of a project. A decision record, an ADR, captures one design
decision: what was decided, and why it binds. The set under `docs/adr/` is the
minimum coherent set that describes the current state of the design. It holds
as few records as coherently explain what the design is today, its binding
constraints, and the alternatives rejected for a reason. The records hold the
present, and the history of the version control system holds the past.

## What the skill makes the agent do

### Keep the set as the current state

- The agent prefers a few self-contained records over many that refer to each
  other. A record that a reader must chase through three predecessors is one
  record that pretends to be four. The target is the smallest set that
  explains the current design, not every decision ever taken.
- A record states what is, and why it binds. A decision that the project
  changed is gone from the set. The commit that edited or deleted its record
  is the audit trail.

### Write one record

A record holds the distilled lesson, not the minutes of a meeting:

1. The decision, as a present-tense fact about what the design does.
2. Why it binds: the constraint that makes it non-obvious and costly to
   reverse.
3. The alternative rejected for a reason, only when the rejection is not
   obvious and someone would otherwise propose it again.

The agent leaves out how the team arrived there: who argued what, which
options came up, and the order of the reasoning.

### Rework the set in place

The agent reworks the set in place as understanding changes, as normal
maintenance. It edits a record when a decision shifts, and it never appends a
superseding record. It merges two records when one decision absorbed the
other. It splits a record that grew two independent decisions. It deletes a
record whose decision no longer describes the design.

After any rework, the agent reconciles every citation with the surviving
records. A merge or a deletion that leaves a dangling reference is a defect.

### Name a record by its slug

The identity of a record is its slug or its title. The slug is the short
hyphenated name in the filename. Filenames carry the slug only, such as
`docs/adr/event-sourced-write-model.md`, with no number. Slugs are unique
within a `docs/adr/` directory. Citations name the slug or the title, so that
they survive a rework of the set.

### Write a record only when the test holds

The agent writes a record only when all three conditions hold:

1. The decision is hard to reverse.
2. It is surprising without context, so that a future reader would ask why.
3. It is the result of a real trade-off, with genuine alternatives.

When any one fails, there is no record to write. The skill lists kinds of
decision that typically pass: architectural shape, integration patterns
between contexts, and technology choices with real lock-in. Boundary and
scope decisions pass, and so do deliberate deviations from the obvious path
and constraints that the code does not show.

### Use the minimal template

A record can be a single paragraph: a short title, then one to three
sentences on the context, the decision and why it binds. The agent adds a
section only when it pays for itself, and most records need none:

- **Considered options**, when the rejected alternatives are worth
  remembering. Each option names what would reopen it. A future reader then
  tests that trigger against present conditions. "Nothing would reopen this"
  is a legitimate answer, and the point is to ask.
- **Consequences**, when non-obvious downstream effects need to be stated.

## What the skill forbids

- A `superseded by` line, a `Status: deprecated` chain, or a record of a
  changed decision.
- A superseding record appended instead of an edit.
- A dangling citation after a merge or a deletion.
- A number in a filename, or a citation by number.
- A record for a decision that fails any one of the three conditions.
- A `Status` line. A record that exists is the current decision. A record
  that no longer describes the design is edited or deleted, not marked
  "superseded".
- The story of the deliberation inside a record.

## What the skill leaves the agent free to do

- Write a record as one paragraph.
- Add the sections on considered options and on consequences, or neither.
- Answer that nothing would reopen a rejection, such as a naming call or a
  dead technology.
- Leave out the rejected alternative when its rejection is obvious.

## Reasons that the skill gives

- A number encodes the order of creation, which the current-state rule
  discards. A merge makes every later number state a wrong position.
- An easy reversal will just be reversed, an unsurprising choice raises no
  question, and a choice without an alternative has nothing to record.
- A deliberate deviation in a record stops the next engineer from "fixing"
  something intentional.
- A trigger on a considered option lets a future reader test it against
  present conditions, instead of arguing the decision again.

## Names that changed

The conversion and the cleanup replaced these words. Each later name has the
meaning of the earlier one.

| Original name | Name now | Where |
|---|---|---|
| "the VCS" | "the history of the version control system" | the first section and "What one ADR holds" |
| "a lie about position" | "states a wrong position" | "Cite by slug, never by number" |
| "a **tombstone**", "a **gate with a key**" | "a future reader cannot tell when the rejection stops holding", and the test of the trigger | "The template" |
| "re-litigating from scratch" | "arguing the decision again from the start" | "The template" |
| "Status framing is changelog machinery" | "A status line belongs to a changelog" | "The template" |
| "earns its place" | "pays for itself" | "The template" |
| "need calling out" | "need to be stated" | "The template" |

## Open points

- **The merge into `recording-decisions`.** The record
  `skills-are-layered-by-subject` moves this skill to the process folder at
  this folder's sitting, where it merges with `recording-decisions`. A
  proposal states the move. Until then, `recording-decisions` cites this
  skill, and the process manifest pins that citation.
- **The rejected alternative.** This skill names the rejected alternative
  only when its rejection is not obvious. The format of `recording-decisions`
  requires it in every record. The proposal asks the owner to settle the
  conflict.
- **Slug uniqueness.** This skill makes a slug unique within a `docs/adr/`
  directory. The format of `recording-decisions` makes it unique across the
  repository in a flat set with several contexts. The format is the narrower
  case, and the two texts do not conflict.

## Pinned wording

No conformance manifest pins a phrase of this skill. The process manifest's
row `decision-record-format-cites-decision-records-with-fallback` pins "What
binds without it is stated here", a phrase of
`recording-decisions/decision-record-format.md` that cites this skill.
