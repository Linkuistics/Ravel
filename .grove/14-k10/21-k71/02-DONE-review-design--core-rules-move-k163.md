# core-rules-move-k163

**Reviews:** core-rules-move-k94

## Goal

Read the design of `core-rules-move-k94` adversarially, and report findings.
The design began as the move of four rules out of Grove's common skill. With
the owner, it grew into four layers of skills: communication, process, Grove
and Ravel. It also gives the persistent artifacts of a project one naming
grammar.

## Context

The artifact is the commit that names `core-rules-move-k94`. Read these files
of that commit against their parent:

- `docs/adr/skills-are-layered-by-subject.md`, which is new.
- `docs/adr/project-data-has-one-naming-grammar.md`, which is new.
- `looper/docs/adr/corpus-rules-have-one-owner.md`, with its new layer test
  and considered option.
- `looper/docs/adr/a-skill-states-what-binds-without-its-dependencies.md`,
  with its new paragraphs on directed loads of general skills.
- `docs/adr/the-product-components-are-peers.md`, with its pointer to the
  rename.
- The notes that the design added to the later leaves of this node and of the
  design folder's node.

The contract that the design must meet:

- The goal and the done criteria of `core-rules-move-k94` and of the node
  brief `_looper-review.md`.
- The running log of `core-rules-move-k94`. It holds the owner's decisions
  on questions 1 to 7, the owner's principles and the owner's restatement.
- The running log of `review-method-k29`, question 10 and its follow-up.
  They hold the owner's words about the rule move.

## Done when

- The review reports findings, each against the contract above, with its
  evidence and its weight against the acceptance threshold of the
  integration.
- It cuts an integration only when a finding is worth acting on.

## Notes

The producer has these specific doubts. Test each one, and look for defects
beyond them.

- Core's skills direct loads of general skills in other folders. The design
  makes the communication and process folders a required base, and the
  conformance run of core supplies them. Does that fit the pack contract's
  check of core alone, Grove's formula and the walk-away property of the
  dependencies record?
- The layer test asks whether a rule would still bind a session that runs no
  Grove task. Can a reader decide it for each of the 69 moved rows? Does any
  row have both subjects, such as the restatement rule, which names specs and
  decision records?
- Are the seams of the new skills at the right height and count? The design
  proposes three communication skills: asking a person to decide, figures and
  documents. The figure contract is part of the document contract.
- The design extends the conformance runner to the general skills of two
  folders. The pack contract says that general skills keep the checks of
  their own repository. Is the extension sound? Do the load predicates of the
  moved rows still mean something for a skill that binds sessions outside
  Grove?
- The design claims that only the draft stage's part of the regression screen
  runs again. Do the new loads or the folder rename change any other screened
  skill, or the records of the screen?
- The naming grammar keeps upper case for reserved words and for files with a
  name that never changes. Is that list complete, and is its principle one
  that a tool can apply?
- Are the two new records and the two reworked records a minimum coherent
  set? Do the layering record and the placement record overlap? Several
  documents cite the placement function's rules by number. Do those citations
  still hold?
- The charter rule has no text today, and the design leaves it to the sitting.
  Does the design still name a receiving skill for each of the four rules?
- The owner's restatement names Ravel's instructions as a layer. The design
  moves no Ravel text and states the boundary. Is that complete?
- No moved rule becomes always-on. Does a session outside Grove find the skill
  for asking a person to decide reliably by its description alone?
- Can `looper-changes` perform the whole move from the design, without
  deriving the design again?

## Findings

The design needs repair before the rule move is applied. The four findings
below concern the owner's agreed separation and the ability to implement and
check it. P1 identifies a blocking ambiguity in required behaviour. P2
identifies a material risk to the intended result. Each meets the integration
threshold; none asks for optional polish.

The reviewed producer is commit `90450767`, compared with parent `0ba64ff6`.
The findings use the files at that boundary. The working copy was empty when
the review began.

### F1 — P1: whole-file moves leave Grove operations without an owner

**Location:** `docs/adr/skills-are-layered-by-subject.md:35`, the document and
process recipients in *What moves*, together with lines 22–24 and 60–62.

The general skills must never name Grove, and the common skill must retain
Grove's part of a general rule. But the move assigns whole format files to
the general skills without identifying their Grove parts or their surviving
owners. The later cleanup notes mark whole files as moving too.

For example, `DOCUMENT-CONTRACT-FORMAT.md:139` requires the session creating
a document task to cut a `requirements` leaf after `proof` for a declared
reader checkpoint. Its declaration rule at line 14 requires a path in a leaf
body or node brief. `SPEC-FORMAT.md:11` permits a spec only at a `design`
task; lines 91–94 assume a preceding `requirements` leaf; lines 118–122
put agreed seams into a node brief when no spec is written. These are task
operations and ordering obligations, not merely words that can be replaced
with general synonyms. The moved inventory includes
`reader-checkpoints-scheduled-after-proof`, `contract-declared-by-path`,
`spec-at-an-agreement-point` and `spec-synthesises-never-re-interviews`.

A literal move violates the dependency direction. Removing every Grove
reference loses the checkpoint scheduling and the task handoffs. The
application would have to design those interfaces again to choose between
them. The layer tie-break for communication versus project records does not
settle a rule that also carries a Grove operation.

**Smallest useful correction:** specify the split for each mixed rule. Name
the general guarantee, the Grove operation that survives, its Grove owner
and the directed load between them. A migration table keyed by the existing
rule IDs can also state the new owners and load predicates. Preserve the
current obligation unless its change is explicitly put to the sitting. The
agreed layer separation supports this repair; it does not require reopening
the four-layer decision.

### F2 — P2: the move omits the common skill's communication procedure

**Location:** `docs/adr/skills-are-layered-by-subject.md:26`, *What moves*;
`looper/docs/adr/a-skill-states-what-binds-without-its-dependencies.md:48`.

Question 3 and the owner's final agreement move all communication rules out
of the common skill. The design's list covers the exchange, teaching, house
style, figures and document contract, but omits *Human-facing communication*
in `grove/SKILL.md:29`. That section directs every progress update, report,
recommendation and final reply. It requires explanatory prose, the outcome
first, an explanation of trade-offs, and evidence separated from the main
explanation. It is communication by the design's own subject test.

`grove/references/grove.md:72` also makes that section the local rule when
`technical-communication` is absent. That conflicts with the reworked
dependency record's rule that general communication rules are loaded and
never stated locally. The later `spine-loop` note names only the three
moving sections of `execute.md`, so it does not close the omission.

Following the listed move would leave a second communication owner in
Grove. Deleting the section to satisfy the layer test would instead discard
behaviour that none of the listed recipients is assigned to preserve.

**Smallest useful correction:** assign this section to a communication
recipient, specify its load from the common skill and reconcile the fallback
entry. Include its unpinned instructions in the migration, rather than
treating the manifest's moved rows as the complete inventory of moving text.

### F3 — P2: reading general skills does not define their delivery check

**Location:** `docs/adr/skills-are-layered-by-subject.md:70`, *Checks*;
`looper-changes-k101`, the instruction to extend the runner and move the rows.

The design specifies extra input roots and the movement of manifests, but
does not specify what a behavioural load predicate means for a standalone
general skill. That is a change to the runner's contract, beyond finding
more files.

In `skills/scripts/conformance.awk:60`, only `grove-*` skills become roots
for delivery checks. `bound_kinds` at lines 509–544 interprets both predicate
forms over those roots. `check_row:601` counts a row that binds no kind as
unbound and returns without a path check. For example,
`adr-when-to-write` currently uses a trigger at `grove/SKILL.md`, and the
house-style rows use a trigger at `grove/DOCUMENT-CONTRACT-FORMAT.md`.
Simply moving their owners into `craft/` leaves a process-only run with no
delivery roots; retaining the old trigger leaves a dependency on Grove.
Even after updating the trigger, a general-only process pack has no
`grove-*` root under the current semantics.

The pack contract at `external-pack-contract.md:468` defines an alone run in
terms of pack kinds, and at line 515 defines the aggregate the same way.
The proposed general skills also serve sessions outside Grove. The
application therefore needs a stated distinction between checks of those
general entry points and checks that Grove consumers load them. A green
run after adding `craft/` to the inventory would not establish both.

**Smallest useful correction:** define the entry points and predicates for
the new general-skill manifests, what an alone run proves, and what the
aggregate with Grove proves. State any delivery guarantee that remains
outside the check. Specify controls for a missing general dependency and a
rule removed from its required loaded path. The integration can accept a
bounded check visibly; it must not silently treat unbound rows as verified
delivery.

### F4 — P2: the universal name rule rejects its own model's filenames

**Location:** `docs/adr/project-data-has-one-naming-grammar.md:9`, the grammar
and the task-tree model at lines 20–28.

The rule applies lower-case letters, digits and single hyphens to every
chosen name, with only case exceptions for reserved words and fixed names.
But the unchanged task-tree grammar requires `_BRIEF.md`, `_<slug>.md` and
the double hyphen between a leaf's kind and slug. Its storage directory is
`.grove/`. These are structural punctuation, not case exceptions. The
record simultaneously says that one grammar names all project data and
endorses the task grammar that does not satisfy that sentence.

A tool validating literal filenames against the new rule would reject a
valid Grove tree. A tool applying it only to variable tokens could accept
the tree, but the new record never states that scope or the precedence of a
family's structural syntax. That ambiguity defeats the owner's stated goal
of a small, unambiguous specification for tools.

**Smallest useful correction:** distinguish the shared grammar of variable
tokens from the complete grammar of each artifact family. Explicitly retain
the task grammar's punctuation and fixed path. Make fixed-name exceptions
enumerable in each family's specification, with a rule for choosing them;
the property that a name never changes cannot itself tell a tool which names
are exempt. This preserves the owner's lower-case choice and needs no task
tree migration.

## Other reviewed decisions and limits

The two new records have distinct responsibilities: one places skills by
subject, and one constrains project-data names. The placement record composes
with the layer decision; its numbered placement rules retain their numbers.
The cited rule 3 in `pack-membership.md:70` still identifies artifact
placement. Its substantive placement policy is already assigned to the
application for reconciliation.

The three communication skills have identifiable responsibilities: decisions
with a person, figures and documents. Their resource dependencies still need
to follow the existing directed-load contract, including a load of the
document skill where the figure skill needs the dated tool facts. Their count
alone supports no finding. The charter proposal has a receiving role and a
named sitting even though its final skill name is deferred to that sitting.
The Ravel boundary is explicit, and requires no move of launcher text here.

Only the draft stage needs a new behavioural screen on the stated unchanged
writing-rules text. This judgment assumes the application preserves the
historical screen identifiers and frozen inputs, maps the renamed source
explicitly, and supplies the draft stage's new dependencies.
`harness.py:338` pins the spine, and lines 359–376 construct the dependency
set separately. The existing note on the same pinned spine and on repeated
or missing moved rules must remain visible in the new report. The old screen
is historical evidence, not a test of the future dependency layout. Discovery
by description outside Grove was not measured in this review.

This was an inspection-only review. It ran no tests, builds, linters,
formatters or real harness trials, and changed no production or test code.
Code discovery used Tier 2 graph queries, exact snippets and source reads.
Coverage was checked for every relied-on repository file against generation
`2026-12-05T06:06:03Z`. No parse gaps were recorded for those paths, but the
new design files and task files were untracked by that generation, and several
files had changed metadata. Those files were read directly. The current
`harness.py:338`–376 source was also read to confirm the graph snippets. The
findings rely on the producer commit and inspected source, not an assertion
that the graph is complete. No exhaustive repository-wide claim is made.

## Decisions (running log)

The review found four issues that meet the acceptance or material-risk
threshold. The sibling `core-rules-move-k164` will triage the findings from
this review's commit before the conversion leaves run. It retains the
ability to reject a finding or accept a trade-off against the agreed bar.
