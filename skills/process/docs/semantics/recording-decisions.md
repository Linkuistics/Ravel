# recording-decisions: intended semantics

This record states what the general skill `recording-decisions` makes an
agent do, what it forbids the agent, and what it leaves the agent free to do.
The agent is any session that considers, writes or changes a decision record
of a project. It is also a session that brings a research finding into the
set of records. A review
compares each later change of the skill with this record. A change that would
make the record false is substantive, and the owner decides it.

The skill is new in `process-skills-k187`. That task moved its file out of
Grove's common skill, `grove`, by the design of `core-rules-move-k94` and the
owner's decisions in `looper-decisions-k100`. The owner named the skill in
follow-up B of that sitting. The move changed no rule. It replaced Grove's
words with words for any session, as
`docs/adr/skills-are-layered-by-subject.md` directs.

## Sources

- **The original text.** The snapshot commit `d6f362ff` on `main` holds it,
  at `looper/plugins/grove/skills/grove/ADR-FORMAT.md`. That commit holds
  Grove's `main` at commit `a0e7825e`, the release commit of Grove v22.15.0.
- **Upstream.** The file adapts no upstream text.
- **Changes before the move.** The conversion `spine-formats-conversion-k114`
  and the cleanup `spine-formats-k97` reworded the file by the writing rules.
  The record `skills/looper/docs/semantics/grove.md` gives their names that
  changed, such as "what keeps the set current".
- **The move.** `ADR-FORMAT.md` became `decision-record-format.md` in this
  skill.

## Purpose and when the skill applies

The skill lets a session record a decision of a project, so that a later
reader can find the decision and the reason for it. The session reads
`decision-record-format.md` before it decides whether a decision needs a
record. It reads it also before it writes, changes, merges, splits or deletes
a record, and before it brings a research finding into the set. The
description names the same occasions, the earliest first.

A Grove session reaches the skill through directed loads. The register of
Grove's common skill loads it when a session considers a record or changes a
recorded decision. `references/grove.md`, `references/retire.md` and
`references/integrate-review.md` load it at their own moments. The general
skill `asking-a-person-to-decide` loads it before a session asks for a
decision at an agreement point. Grove's common skill loads that skill in
every session.

## What the skill makes the agent do

- **Write a record only when all three conditions hold.** The decision is
  hard to reverse, surprising without context, and the result of a real
  trade-off. Otherwise the decision lands in the code, the spec or the
  commit. The test is an AND test, and a looser paraphrase is not the test.
- **Keep a record minimal.** It holds a slug title, the decision, the
  trade-off and the rejected alternative with its reason.
- **Place records in `docs/adr/<slug>.md`.** The slug is the identity, and a
  citation uses the slug or the title. The directory appears with the first
  record.
- **Split the set by the repository's shape.** In a repository with several
  contexts, the set splits only when the contexts are peers with their own
  subtrees. Otherwise it stays flat, and `CONTEXT-MAP.md` names each record's
  owning context. The slug is then unique across the repository.
- **Rework the set in place.** The session edits, merges, splits or deletes
  records, so the set stays the fewest records that explain the current
  design. It reconciles every citation of a merged or deleted record, in the
  notes that plan the work, the other records and `docs/`.
- **Bridge an adopted research finding both ways.** The survey names the
  records where its findings landed, and each record cites the survey. A
  finding that overturns a decision rewrites that record.

## What the skill forbids

- No record when one of the three conditions fails.
- No status line, date, number or empty template section in a record.
- No citation of a record by number.
- No superseding record, no `superseded by` line, and no rework that leaves
  the old record and a new one both live.
- No dangling citation of a merged or deleted record.

## What the skill leaves the agent free to do

- A flat set in a repository with several contexts. It serves when a split
  cannot give a partition that a reader can trust, or when the set is small.
- The depth of the philosophy and the template, which the `decision-records`
  skill adds. Without that skill, this file binds as it stands.

## What stays in Grove

The skill names no Grove task, kind, file or command, except in provenance
notes. Grove's part is the loads above, the bootstrap's read of the records
that the briefs cite, and the reconciliation at retirement. The row
`reconcile-records-at-retire` stays in `references/retire.md`.

## The overlap with `decision-records`

The craft skill `decision-records` in the design folder also states the
when-to-write test, the minimal template and the current-state rule. The two
skills overlap until the design folder's sitting. There `decision-records`
merges into this skill, and the merged skill keeps the name
`recording-decisions`, as follow-up B of `looper-decisions-k100` decided.
Until then, this file cites `decision-records` and states what binds without
it.

## Names that changed in the move

| Original name | Name now | Where |
|---|---|---|
| `ADR-FORMAT.md` | `decision-record-format.md` | the file |
| "ADR-FORMAT — when and where to record a decision" | "The decision record format — when and where to record a decision" | the title |
| "grove's own rules for ADRs" | "the rules for decision records" | the opening |
| "(`CONTEXT-FORMAT.md`)" | "The `keeping-the-glossary` skill states that file" | "Where ADRs live" |
| "A grove session reads only the ADRs that its brief chain cites", with a sentence on the brief chain | "A session reads only the ADRs that its task cites" | "The set is a minimum coherent set" |
| "The artifacts hold the present … That is constraint 1 of `SKILL.md`, "Artifacts, not state"" | "The records hold the present, and the version control system holds the past" | "Edit in place" |
| "in the briefs" | "in the notes that plan the work" | "Reconcile every citation" |

## Pinned wording

The process manifest pins seven rows of this skill. `adr-when-to-write`
pins "All three, not any one", `adr-set-is-minimum-coherent` pins "never
appends a superseding record", and `research-to-adr-bridge` pins "bridge
pointing both ways". The row
`decision-record-format-cites-decision-records-with-fallback` pins "What
binds without it is stated here". The rows `adr-minimal-template`,
`adr-placement-and-slug-identity` and
`adr-split-is-conditional-on-repo-shape` pin no phrase. Grove's test
`plugin_fallback.rs` pins "write one only when all three hold" in this file.
