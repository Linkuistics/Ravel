# move-records-k189

## Goal

Finish the application of the looper sitting. Write the last approved text,
and reconcile every record that names an old place. Then cut the review of
the texts that the sitting worded.

## Context

- The notes of `looper-changes-k101`. This leaf is the last slice of that
  leaf's flat split. Its running log maps each original completion condition
  to its owner.
- The running log of `looper-decisions-k100`, questions 1, 3, 5, 8 and 18 and
  the follow-ups on names.
- The running logs of the slices `folder-layout-k183` to
  `engineering-skills-k188`.

## Done when

- The front matter of `grove/SKILL.md` takes the description of question 18,
  in the session's approved words. The record `grove.md` describes it.
- `docs/adr/skills-are-layered-by-subject.md` states the four communication
  skills and their names, the process skills' names and the wider reach of
  question 1. It drops the condition "if the sitting adopts it" from the rule
  of question 3. The row map in the node brief agrees with it.
- `docs/adr/project-data-has-one-naming-grammar.md` states the owner's rule
  for names: a skill's name names the activity that the skill lets the model
  do, as specifically as possible.
- Rule 3 of `corpus-rules-have-one-owner` and its `artifact:` domain agree
  with the format files that remain in the common skill.
- The records that name the old places agree with the move. They include the
  pack contract, `pack-membership.md`, `documentation-guidance.md`, Grove's
  glossary, the READMEs and the records of intended semantics. The sections
  "Where the rule move draws its boundary" of the record `grove.md` state the
  move as done.
- A repository-wide claim that no old place remains has a positive control
  and a control that was seen to fail. The claim's scope is the claim, and
  not a list of files.
- The conformance manifests of every folder that the move touched match the
  move. The checks of each folder and the root `check` pass.
- As the last act of the work, this leaf cuts a `review-impl` leaf with
  `leaf-insert` on the next sibling entry, so that the review runs before
  `provider-evidence-removal-k177`. Its slug is `looper-changes`.

## Notes

- The review reads the texts that the sitting's session worded, after the
  slices wrote them:
  - the scope sentence of question 1
  - the clause of question 2
  - the rule of question 3
  - the checklist of question 4
  - the figure rule of question 7
  - the passage of question 12
  - the changed phrases of question 17
  - the description of question 18
  - the descriptions of the four engineering skills
- The review body follows "The review body" in the corpus-review brief. It
  names the handles of all eight slices under `**Reviews:**`. It gives the
  approved texts as the contract and states the specific doubt. It gives no
  conclusion of the producer.
- Until `provider-evidence-removal-k177` runs, `references/retire.md` still
  asks for the provider evidence on a review. Follow it as it stands when you
  cut the review.
- Leave the provider evidence alone here. Leave the sentence of question 15
  to `configure-grove-rewrite-k180`.
- `documents-and-figures-k186` changed the shared runner: a general row that
  lists only kinds that the run lacks has its Grove half not checked. It also
  gave the controls a fixture general folder with the two general skills that
  the spine loads. The review that this leaf cuts reads both changes too.
- `documents-and-figures-k186` changed "the six format documents" in the
  common skill's description to "the format documents". The approved text of
  question 18 replaces the description.
- `documents-and-figures-k186` left the remaining records that name the old
  places of the moved files to this leaf. They include
  `looper/docs/specs/documentation-guidance.md`, `looper/CONTEXT.md`, the
  decision records `a-document-declares-its-contract` and
  `a-rendered-figure-ships-with-its-source`, the design views of
  documentation guidance and `skills/communication/docs/clarity-reviewer.md`.
- The draft checklist of question 4 is in no repository file except the
  running log of `person-skills-k185`, which quotes it verbatim. The review
  compares the checklist of `asking-a-person-to-decide` with that draft. The
  record of the skill lists the three changes that match the rules.
- `person-skills-k185` left two records that name the old places of the
  moved communication rules. `skills/communication/docs/specs/technical-communication.md`
  names Grove's section "Human-facing communication". The source table of
  `skills/communication/docs/clarity-reviewer.md` lists Grove's exchange
  rules. The reviewer's list of sources already names the new skills.
- `process-skills-k187` moved `ADR-FORMAT.md`, `SPEC-FORMAT.md` and
  `CONTEXT-FORMAT.md` to `recording-decisions`, `writing-specs` and
  `keeping-the-glossary`, as `decision-record-format.md`, `spec-format.md`
  and `glossary-format.md`. It changed the live readers: the skills, the
  tests, the runner's controls, the pack contract's paragraph on format
  files, three READMEs and the records of intended semantics. These records
  still name the old places:
  - `docs/adr/skills-are-layered-by-subject.md`, "What moves", and the
    option text of `docs/adr/project-data-has-one-naming-grammar.md`
  - `looper/plugins/README.md`, `looper/docs/specs/pack-membership.md`,
    `looper/docs/specs/documentation-guidance.md` and the design view
    `looper/docs/design/external-pack-contract/membership-formats.mmd`
  - `looper/CONTEXT.md`, `looper/CONTEXT-MAP.md` and
    `looper/docs/ARCHITECTURE.md`
  - `looper/docs/ordinal-fs-tree/CLI.md`,
    `looper/docs/adr/obligations-follow-context-not-artifact.md`,
    `looper/docs/research/specification-capture.md` and
    `looper/docs/ravel-caller-surface-inventory.tsv`

  The changelog, the evaluation logs, the acceptance records and the two
  folders' `proposals.md` are dated records, and they keep the old names.
- `engineering-skills-k188` moved the working rules of
  `references/execute.md` to `maintaining-a-taskfile`,
  `checking-a-repository-wide-claim`, `taking-a-measurement` and
  `supervising-delegated-work` in the engineering folder. It changed the live
  readers. They are the skills, the tests, the runner's controls and the pack
  contract's paragraph on the fixture folder. They are also the engineering
  README, its provenance file and the records of intended semantics. These
  records still name the old places:
  - `looper/docs/driving-a-checkable-loop.md`, section "B · The provenance
    of a measurement", which links the rule to its own section of
    `references/execute.md`
  - `looper/docs/formalism-findings.md` and the design folder's
    `model-led-development/references/routing-table.md`, which name "a claim
    about the repo itself" as a situation. Check whether each names the old
    section or only the situation.

  The changelog and `looper/docs/candidate-lessons.md` are dated records,
  and they keep the old places.
