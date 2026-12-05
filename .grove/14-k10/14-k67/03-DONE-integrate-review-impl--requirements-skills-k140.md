# requirements-skills-k140

**Integrates:** requirements-skills-k139

## Goal

Triage the findings of the review of `requirements-skills-k83`, and apply
accepted repairs or prepare proposals for the owner. Follow Grove's
integration procedure and the corpus cleanup protocol.

## Context

- Read the findings from the commit of `requirements-skills-k139`.
- The reviewed artifact is the requirements folder at producer commit
  `547afe40`, with the five conversion commits before it.
- The original is snapshot `b0db3827`, under
  `packs/requirements/plugins/requirements/skills/`.
- The semantic records and proposals are in
  `skills/requirements/docs/semantics/`.
- The owner sitting is `requirements-decisions-k84`. The application of its
  approved proposals is `requirements-changes-k85`.

## Done when

- Each finding is verified and classified under the integration procedure's
  acceptance and material-risk threshold.
- Accepted repairs are made and verified. Changes of policy remain proposals
  for the owner rather than being applied without a decision.
- The semantic records and proposals reflect the accepted outcome, and the
  next sitting can decide the remaining questions.
- Required checks appropriate to any edits pass, or adverse evidence and its
  bounded remaining work are recorded honestly.

## Notes

This leaf owns the corrections. The review changed no reviewed file. Read
its report in full, including the three-axis assessment, proposal critiques
and limits. The report is evidence to triage, not this task's list of required
repairs. No further review is implied by this integration.

## Decisions (running log)

**The findings come from commit `a74c9793`.** On 5 December 2026 this leaf
read the whole report of `requirements-skills-k139` from that commit. It
verified each finding against the snapshot `b0db3827`, the cleaned-up text
and the records. The skill files and records to edit passed the
repository's checker before any edit. This task file did not, so its body
converted first, as its own change.

**Finding 1, the count of the threshold: an unclear contract, for the
owner.** The two readings are real. Four questions in two separate pairs
meet the threshold under one reading and miss it under the other. That
choice decides whether the human gets the full interview, so it passes the
material-risk bar. A choice between the readings is policy. So a new
proposal puts both readings to the owner, and the skill keeps its rule.

One part is a repair: `grilling.md` said "Above it", which can leave out exactly
three questions. It now says "When the leaf meets the threshold", the phrase
of `SKILL.md`, whose rule says "three or more".

**Finding 2, the baseline of the records: a real issue in the contract.**
Each record said that it describes the skill after the cleanup. So a
changed reading could enter the contract that judges the same cleanup. The
writing folder's records use the same sentence. That folder's application
already ran, so this leaf leaves its records alone.

Each requirements
record now says that its rules are the rules of the snapshot text. This leaf
checked each statement of the three records against the snapshot. The two
review skills changed no rule and no name that their records use.

The main record now lists each name that the cleanup changed, with the original name.
The pair "bounded correction rule" and "rules of a correction run" is the
only one that points to a different owner. The review found that it grants
no new correction allowance. The introduction of `proposals.md` now says
the same about its quoted original texts.

**Finding 3, the agreement of readers: a real ambiguity, repaired.** Row
PR-12 of `looper/docs/research/documentation-evidence.md` is the basis of
the rule. It counts specific criticisms, and agreement across independent
readers shows that they are valid. Rows PR-15 and PR-28 keep a model proxy apart from
human comprehension and from acceptance. So `reader-test.md` now explains,
after the rule, what the agreement is about and what it does not show.

The pinned phrase and the bold rule stay word for word. The explanation selects
no new policy, so it needs no proposal. The record states the same and
cites the row.

**The proposal critiques: four repairs, two without change.**

- The rehearsal proposal now puts the exception for two failures beside the
  rule. After the second failure, the session asks the text that the second
  rehearsal tested. Its cost now says that a pass checks communication only.
  It also says that the number two is the owner's choice.
- The proposal for questions below the threshold now says that the
  paragraph on pre-decided questions stays.
- The proposal for "no fog" now shows the whole section, with the paragraph
  on the bare `grove` command. An application that copies the fenced text
  then loses nothing.
- The description proposal now names a reader checkpoint only for a leaf
  that holds one. Its phrase on dependent questions follows the owner's
  decision on the count.
- The seam proposal and the proposal on "commit decisions" stay as they
  are. The review found no defect in them, and the owner chooses between
  their readings.

**Later improvements, not obligations.** The fresh readers also marked
passages that do not pass the bar. These are the unnamed guideline in
`reader-test.md`, the undefined "route", and the opening of each skill with
the spine before its subject. They also include the way the review skill
locates its producer by "beside". A later wording pass can take them, and
this leaf changes none of them.

**The checks passed.** After the last edit, the repository's writing checker
found no hard finding in the edited files. Each fenced proposed text passed
it too, one block at a time. The folder's conformance check passed alone and
with Grove's core, so every pinned phrase is still present. One run of the
root `check` passed every step. No review names this leaf, and the session
environment holds no `GROVE_PROVIDER_EVIDENCE`, so no `**Creator:**` line
changes.
