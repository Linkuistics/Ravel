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

## Decisions (running log)

**The description of question 18 is a double-quoted YAML string.** This is
the session's judgement. The approved text holds ": " after "every Grove
session", and YAML does not allow that sequence in a plain value. Ravel reads
the front matter with a full YAML parser. A double-quoted value keeps every
approved word, because the text holds no double quote and no backslash. A
YAML parser read the value back as the approved text.

**The record `grove.md` states the move as done.** This is the session's
record. Its four sections "Where the rule move draws its boundary" now say
"moved" and name the slices. The growth part gains the load of question 3
in `decompose.md`. The sentence that the other parts still said "spine" is
gone, because no file of the skill says it now.

**The layering record states the move as decided and applied.** This is the
session's record. "What moves" names the four communication skills and the
three process skills, and the new names of the five format files. The
example of a wider reach now says that the sitting adopted it.

The table replaces the row on the exchange with a row for
`asking-a-person-to-decide`, and the row on human-facing communication with a
row for `communicating-clearly`. The section on checks counts the five new rows of
the general folders and the two new rows of core. The trade-off counts the
four general skills that every session loads. "Why" quotes the owner's
restatement of question 1. Two considered options record the narrow reach
and the single skill for a person, which the owner rejected.

**The node brief's map names the skills.** This is the session's record.
Each role becomes its skill.

The rows of the person role split between
`communicating-clearly` and `asking-a-person-to-decide`, with the reach of
question 1 and follow-up A. The four new rows of the general folders join
the map. Two notes named `CONTEXT-FORMAT.md` and `SPEC-FORMAT.md`. The note
on "grilling" was false, because Grove's core no longer says it, so it now
states the current place.

**The naming record states the owner's rule for names.** This is the
session's record. A new section holds the rule, its examples, the names
that stay and the owner's words. Its section on renames names the five new
format files. The option text says "Grove's former `ADR-FORMAT.md`", so that
the example reads as a past name. Two considered options record the names
of subjects and the rule for new skills only.

**Rule 3 names the format file in the common skill.** This is the session's
record. The `artifact:` domain is now the task file and the brief. The
record names the general skills that own the five other formats.

**A record that names an old place is classified before it changes.** This
is the session's judgement, by the classes of `folder-layout-k183`.

- A dated record keeps the old name. Examples are the changelog, evaluation
  logs and evidence, acceptance and move records, and the two `proposals.md`
  files. A finding about the old `content/` tree is dated too.
- A text that names an old place as the origin of a new place keeps it.
  Examples are provenance comments, `PROVENANCE.md`, the "became" lines and
  the tables of changed names in the records of intended semantics.
- A text that names a situation keeps it. The formalism findings and the
  routing table of `model-led-development` name "a claim about the repo
  itself" so. Neither links the old section.
- A text that states an old place as current changes. It names the new
  place, and it names the old one only where the history matters.

**The guide to a checkable loop links the engineering skills.** This is the
session's record. Its sections A′ and B linked `references/execute.md`,
which no longer holds those rules. The quotation of A′ is the wording before
the conversion. So its label now says that the rule shipped that way when
the section was written.

**No record states an old place as current.** This is the session's
measurement. `old-place-sweep.py` in the session's scratchpad lists every
line of the repository that names an old place, hidden directories included.
The old places are the moved format files, the moved files of `references/`
and the moved sections of the common skill. The script classifies each line:

- dated
- origin
- a section name that the receiving skill keeps
- a line after the map of the documentation guidance spec
- this task's notes

It exits 1 when a line fits no class.

- The first runs found 41 and then 7 unclassified lines. Most were gaps of
  the classifier: an origin marker on the next line, a kept section name,
  this task's notes. Two lines needed an edit. The live task
  `antigravity-switch-k165` named `ADR-FORMAT.md` as current. A line of the
  record `grove.md` gained the current name of `FIGURE-FORMAT.md`.
- Every line of the origin class was read, because its markers are broad.
  Each names an old place as an origin, a past name or a rule's name.
- Positive control: the clean run classified 271 lines of dated records,
  14 of them in `looper/CHANGELOG.md`.
- Control seen to fail: the session planted three stale lines in a scratch
  file under `looper/docs/specs/`, and one under `.grove/`. The sweep exited
  1, with all four unclassified. After their removal it exited 0.
- A second sweep looked for the provisional role names, such as "the skill
  for talking with a person". It found only a rejected option of the naming
  record. The same pattern found 13 lines in the running log of the sitting.

**Four listed records stay as they are.** This is the session's judgement.
`looper/docs/ravel-caller-surface-inventory.tsv` is generated baseline
evidence of an earlier tree, with a digest per file, and the moves record
keeps it so. `a-rendered-figure-ships-with-its-source` names no old place.
The view `teaching-options.d2` compares the options of 30 September 2026.
The formalism findings and the routing table name a situation only.

**Two design views show the current homes.** This is the session's record.
`membership-formats.mmd` draws the process folder that holds the two
formats. `owners.d2` draws the general skills that own the documentation
rules, and the pinned D2 0.9.0 rendered `owners.svg`. The title and caption
of each view, and the README line of the owner view, follow.

**The documentation guidance spec maps its old names.** This is the
session's judgement. The spec states its whole design in the names of 2026,
across about 1,400 lines, and a rewrite would risk recorded decisions. Its
owner table now gives the current homes. A new table maps each old name that
the decisions keep to its current place, and a paragraph states the two
wider reaches.

**The contract record states the wider reach and its cost.** This is the
session's record. `a-document-declares-its-contract` said that no
documentation skill loads in every session, after the owner's ruling X-01.
Since follow-up A, `communicating-clearly` loads `writing-documents` before
each session's first text for a person. A new paragraph states that change
and its cause. The review that this leaf cuts carries the possible conflict
with X-01 as a doubt.

**The changed prose passes the writing rules.** This is the session's
measurement. The checker reports no hard finding in this leaf's text. Each
changed file of the repository has the same hard findings as before, or
fewer. The documentation guidance spec dropped from 394 to 391, because two
copied table rows lost their semicolons.

**The check of the tree against the root brief finds no signal.** This is
the session's reading. The review that this leaf cuts is the one review of
the application, which `looper-changes-k101` planned. The root brief asks
for an adversarial review of every cleanup.

**The checks pass on the finished tree.** This is the session's
measurement, on the uncommitted working tree after the last edit of a
subject file. The root `task check` exited 0. Its parts included 215
controls of the conformance runner, with none failed, and 1,368 tests of the
looper's Rust crates. The digests of 12,980 subject files matched before
and after the run. The files were everything under `skills/`, `looper/`,
`launcher/`, `universal-grammar/` and `docs/`, without build output, and the
root `Taskfile.yml`. Only the task tree changed after the run, and no check
reads it. No manifest changed, because no pinned phrase changed.
