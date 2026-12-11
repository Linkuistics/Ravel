# design-changes-k107

## Goal

Apply the changes that the owner approved in the design sitting. Follow the
cleanup protocol in the corpus-review brief.

## Context

- The running log of the design sitting, `design-decisions-k106`. It records
  each decision in the owner's words. Its entry "The texts that the owner
  agreed" holds the sitting's own texts.
- `skills/design/docs/semantics/proposals.md` and the records beside it.

## Done when

- Each approved change is applied, in the owner's text where the owner
  changed it.
- No rejected proposal is applied.
- Each record of intended semantics describes the new text.
- Each reworded pinned statement has its new row in the conformance manifest,
  and its retired wording is in the list of removed paraphrases.
- The folder's checks and the root `check` pass.
- The task applies the sitting's own texts as the log's entry "The texts that
  the owner agreed" gives them:
  - the principle "Treat stored files as an interface"
  - the description of `codebase-design`
  - the wording on reopening
  - the section "The policy" of the naming record
- The skill names the source of the new principle, the decision record
  `project-data-has-one-naming-grammar`, as it names the source of the
  deletion test. Then the sentence "These rules apply `O1–O5` and `H1–H2`."
  no longer reads as the source of every principle.
- Step 5 of the merge also covers seven files that name `decision-records`
  today: `looper/README.md`, `looper/plugins/README.md`,
  `looper/CONTEXT-MAP.md`, `looper/docs/specs/external-pack-contract.md`,
  `looper/docs/specs/pack-membership.md`,
  `looper/docs/specs/owner-skill-delivery.md` and
  `looper/docs/adr/a-skill-states-what-binds-without-its-dependencies.md`.
  The mentions in history stay, such as the changelog, inventories, logs and
  fixtures.
- As the last act of the work, a `review-impl` with the slug
  `design-changes` is cut with `leaf-add` in this node. The sitting's own
  texts need that review, because no rewrite wrote them.

## Notes

- The open points that the records of intended semantics list stay open. The
  owner did not decide them in the sitting.
- The running log names one difference for the review. The new third sentence
  of the description says "files that other tools use directly". The
  principle says "files that people or other tools use directly".

## Decisions (running log)

**`owner-skill-delivery.md` keeps its two mentions.** This is the session's
judgement. The spec opens as a "Historical rollout plan" that "preserves the
original cutover's decisions". No commit changed it after the snapshot
`d6f362ff`, and the earlier moves of skills left its table of sources alone.
So its mentions are history, and this task's own rule keeps history. The
review weighs this departure from the list of seven files.

**The figure `membership-formats.mmd` changes too.** This is the session's
finding. The sitting's search named seven files, and this figure of the
external pack contract is a current eighth. It shows `decision-records` as a
DesignSkills node that deepens the formats. Its caption in `diagrams.json`
changes with it.

**The layering record and `pack-membership.md` take present-state notes.**
This is the session's judgement. Both state the merge as a future event.
`decision-record-format.md` asks every citation of a merged record to be
reconciled. The notes follow the pattern of `move-records-k189`, which added
one paragraph for the rule move.

**The design folder's `PROVENANCE.md` converts first.** This is a fact. It has
ten hard findings of the checker. The writing rules convert an existing
document as its own change before an edit. `looper/README.md` has one
semicolon, which the same change repairs.

**The description of `codebase-design` keeps a sentence of 26 words.** This is
the session's judgement. The checker reads its last sentence as an
instruction, with a limit of 20 words. The owner agreed the text word for
word, and meaning wins over a sentence rule. The checker blanks every line of
front matter except the description, so no marker can accept the finding.
The description of `using-codebase-memory` stands the same way, and no check
runs the checker over skill files.

**The source sentence of `codebase-design` names both exceptions first.** This
is the session's wording. It reads: "Two rules have their own sources." Then
it names the deletion test and the new principle, and then "The other rules
apply `O1–O5` and `H1–H2`." The skill names the decision record without a
link, because an installed skill has no path to Ravel's `docs/adr/`. The
design `PROVENANCE.md` gains the same fact under `codebase-design`.

**The guide's new paragraph follows the quoted first paragraph.** This is the
session's placement. The proposal quoted the first paragraph of "Present in a
browser" as three sentences that end "for diagrams or for hosting". The
cleaned-up text ran on into the lead-in of the viewer's steps. So the session
split the paragraph there, and the new paragraph sits between the two parts.

**The merged template asks for the minimal record.** This is the session's
wording. The template of `decision-records` asked for "the context, what was
decided, and why it binds". Under the owner's choice, every record names its
rejected alternative. So the template asks for the decision, the trade-off and
the rejected alternative with its specific reason. The review weighs this
adaptation of upstream text.

**The retired citation row gets no entry of removed wording.** This is the
session's judgement. The row pinned "What binds without it is stated here", a
generic sentence. Its rule cannot return, because `decision-records` no longer
exists. No pinned statement of the design or process folder changed its
words, so no manifest row changed except that removal.

**The bad example of a file name carries its directory.** This is a fact. The
conformance runner read `0007-event-sourced-write-model.md` as a reference to
a missing file. The example now reads
`docs/adr/0007-event-sourced-write-model.md`, as the good example does.

**Three further files changed with the merge.** This is the session's finding.
`looper/plugins/README.md` listed `decision-records` in a table of four craft
skills, so the table now lists `decomposition-design`, the fourth. The design
README counted five craft skills, and it now counts four. The design
`PROVENANCE.md` names the source of the new principle of `codebase-design`.

**The record `visual-design-discussion.md` gains an open point.** This is the
session's finding. The guide's new paragraph opens with a `design` session,
but its rule depends only on whether a person takes part. The skill
`visual-design-discussion` does not say whether it binds outside Grove.

**Two conformance controls take the new count.** This is a fact. The first
root `check` failed with status 201. The fixture of
`skills/scripts/conformance.test.sh` copies the process manifest, so the
retired citation row lowered the folder `documents` from 49 behavioural rows
to 48. The two expected totals of entry paths fell from 53 to 52 and from 54
to 53, and the comment that states the count changed with them.

**The screen needs no rerun.** This is the session's judgement. The merge
changes `recording-decisions`, which the regression screen carries as a shared
dependency of the screened skill `grove-draft`. Both guided variants carry it
with the same bytes, and the corpus brief asks for a rerun only when a leaf
changes the text of a screened skill. The screen's harness test refuses an
uncommitted change under those paths, so the root `check` runs again after
the task's commit.

**A launcher test failed once by timing.** This is a measurement. The second
root `check` failed in
`worker::admission_tests::worker_reap_admission_success_gate_wait_choice_missing`,
with `selection_timeout` where the test expected `worker_failed`. The task
changed no launcher file. The test passed in the first and third runs, and
three times alone.
