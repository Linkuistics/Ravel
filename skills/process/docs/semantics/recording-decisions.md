# recording-decisions: intended semantics

This record states what the general skill `recording-decisions` makes an
agent do, what it forbids the agent, and what it leaves the agent free to do.
The agent is any session that considers, writes or changes a decision record
of a project. It is also a session that brings a research finding into the
set of records, or cites or reviews records. A review
compares each later change of the skill with this record. A change that would
make the record false is substantive, and the owner decides it.

The skill is new in `process-skills-k187`. That task moved its file out of
Grove's common skill, `grove`, by the design of `core-rules-move-k94` and the
owner's decisions in `looper-decisions-k100`. The owner named the skill in
follow-up B of that sitting. The move changed no rule. It replaced Grove's
words with words for any session, as
`docs/adr/skills-are-layered-by-subject.md` directs.

The owner then decided to merge the design folder's craft skill
`decision-records` into this skill, in the sitting `design-decisions-k106`.
`design-changes-k107` applied the merge. The format took the content that only
`decision-records` held. The owner also settled where the two texts conflicted
on the rejected alternative, and agreed the wording on reopening a rejection.

The review `design-changes-k208` found three parts of `decision-records` that
the merge lost. On 12 December 2026 the owner restored them, and
`design-changes-k209` applied them. They are the uses for citing and
reviewing, why a decision binds, and the preference for records that stand
alone.

## Sources

- **The original text.** The snapshot commit `d6f362ff` on `main` holds it,
  at `looper/plugins/grove/skills/grove/ADR-FORMAT.md`. That commit holds
  Grove's `main` at commit `a0e7825e`, the release commit of Grove v22.15.0.
- **The original of the merged content.** The snapshot commit `0a294100`
  holds `decision-records`, at
  `skills/design/plugins/design/craft/decision-records/`. It came from
  `plugins/linkuistics/skills/decision-records/` in Grove commit
  `c800d311a541b02237f06b5a9b5ddba4c2993765`. The cleanup
  `design-crafts-k104` converted it, and its record of intended semantics was
  `skills/design/docs/semantics/decision-records.md` until the merge.
- **Upstream.** Grove's `ADR-FORMAT.md` adapted no upstream text. The merged
  content adapts the template and the examples of decisions from
  `mattpocock/skills` at `b8be62ff`, under the MIT licence.
  `decision-records` credited its three-part test to the same source.
  `LICENSES/mattpocock-skills.LICENSE` holds the notice, and
  `plugins/process/PROVENANCE.md` states the source.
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
a record, and before it brings a research finding into the set. It reads it
before it cites a record, or reviews a record or the set, too. The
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
  A list of six kinds of decision that usually pass the test helps the agent
  judge it.
- **Keep a record minimal.** It holds a slug title, the decision, the
  trade-off and the rejected alternative with the specific reason for its
  rejection. Every record names its rejected alternative. The decision comes
  with why it binds: the constraint that makes it non-obvious and costly to
  reverse.
- **State each reason for a rejection specifically.** A reader can then tell
  when the reason stops holding. Any change that makes the reason false
  reopens the alternative, and a later decision can reject it again. The
  writer need not foresee the changes that would reopen it.
- **Keep the lesson, not the story.** A record leaves out who argued what,
  which options came up and the order of the reasoning. The history of the
  version control system holds that story.
- **Start from the template.** A record can be one paragraph: a title, then
  the decision and why it binds, the trade-off and the rejected alternative
  with its reason.
- **Add a section only when it pays for itself.** "Considered options" serves
  when more than one rejected alternative is worth remembering. Each option
  gets the specific reason for its rejection, and a change already known to
  reopen it. "Consequences" serves when the decision has effects elsewhere
  that a reader would not expect.
- **Place records in `docs/adr/<slug>.md`.** The slug is the identity, and a
  citation uses the slug or the title. A number would encode chronology, and
  it would state a wrong position after a merge. The directory appears with
  the first record.
- **Split the set by the repository's shape.** In a repository with several
  contexts, the set splits only when the contexts are peers with their own
  subtrees. Otherwise it stays flat, and `CONTEXT-MAP.md` names each record's
  owning context. The slug is then unique across the repository.
- **Rework the set in place.** The session edits, merges, splits or deletes
  records, so the set stays the fewest records that explain the current
  design. The agent prefers a few records that each make sense alone over many
  that depend on each other. It reconciles every citation of a merged or deleted record, in the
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
- The sections "Considered options" and "Consequences", which most records
  do not need.
- A record that exists today keeps its form until a session revises it. The
  rule on specific reasons binds a record that a session writes or changes.

## What stays in Grove

The skill names no Grove task, kind, file or command, except in provenance
notes. Grove's part is the loads above, the bootstrap's read of the records
that the briefs cite, and the reconciliation at retirement. The row
`reconcile-records-at-retire` stays in `references/retire.md`.

## The merge of `decision-records`

The craft skill `decision-records` stated the when-to-write test, the minimal
record and the rework in place in other words. The merge kept each rule that
both texts stated once, in the words of the format, and it added the content
that only `decision-records` held:

- the reason not to number records
- what a record leaves out
- the kinds of decision that usually pass the test
- the template
- the section on considered options
- the section on consequences

The merge settled two conflicts, by the owner's decisions in
`design-decisions-k106`:

- `decision-records` named the rejected alternative "only when the rejection
  is non-obvious". The format's rule stands: every record names it.
- `decision-records` called some rejections "closed forever", with "Nothing
  would reopen this" as a legitimate answer. Under the owner's wording, a
  rejection stays closed only while its specific reason holds.

The format no longer cites a craft skill, and the process manifest lost the
row that pinned that citation.

The first application kept each shared rule in the words of the format. So
three parts of the wording of `decision-records` did not survive it. The
review `design-changes-k208` found them, and the owner restored each one:

- The description of `decision-records` named citing and reviewing records.
  The description of this skill and its list of moments now name both.
- `decision-records` asked each record to say why it binds: "the constraint
  that makes the decision non-obvious and costly to reverse". The minimal
  record's second entry and the template now ask for it.
- `decision-records` preferred "a few self-contained ADRs over many that
  cross-reference each other". The section on the minimum set now prefers a
  few records that each make sense alone.

The template of `decision-records` asked for "the context, what was decided,
and why it binds". The merged template asks for the decision and why it
binds, the trade-off, and the rejected alternative with its specific reason.
That follows the minimal record. The context has no entry of its own.

## Names that changed in the move

| Original name | Name now | Where |
|---|---|---|
| `ADR-FORMAT.md` | `decision-record-format.md` | the file |
| "ADR-FORMAT — when and where to record a decision" | "The decision record format — when and where to record a decision" | the title |
| "grove's own rules for ADRs" | "the rules for decision records" | the opening |
| "(`CONTEXT-FORMAT.md`)" | "The `maintaining-the-glossary` skill states that file" | "Where ADRs live" |
| "A grove session reads only the ADRs that its brief chain cites", with a sentence on the brief chain | "A session reads only the ADRs that its task cites" | "The set is a minimum coherent set" |
| "The artifacts hold the present … That is constraint 1 of `SKILL.md`, "Artifacts, not state"" | "The records hold the present, and the version control system holds the past" | "Edit in place" |
| "in the briefs" | "in the notes that plan the work" | "Reconcile every citation" |

## Pinned wording

The process manifest pins six rows of this skill. `adr-when-to-write`
pins "All three, not any one", `adr-set-is-minimum-coherent` pins "never
appends a superseding record", and `research-to-adr-bridge` pins "bridge
pointing both ways". The merge deleted the row
`decision-record-format-cites-decision-records-with-fallback`, with the
citation that it pinned. The rows `adr-minimal-template`,
`adr-placement-and-slug-identity` and
`adr-split-is-conditional-on-repo-shape` pin no phrase. Grove's test
`plugin_fallback.rs` pins "write one only when all three hold" in this file.
