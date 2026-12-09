# looper-changes-k193

**Reviews:** looper-changes-k101, folder-layout-k183, general-skill-conformance-k184, documents-and-figures-k186, person-skills-k185, process-skills-k187, engineering-skills-k188, move-records-k189

## Goal

Try to break the texts that the session of the looper sitting worded. The
slices of the application wrote them. Judge them on the three axes of the
corpus review: clear for a person, effective for the LLM and good for the
skill's purpose. Also try to break the two changes of the shared runner that
`documents-and-figures-k186` made. Report findings, and change no file.

## Context

- The cleanup protocol and "The review body" in the corpus-review brief,
  `.grove/14-k10/_corpus-review.md`.
- The producers' commits, found by their handles. The eight slices run from
  `looper-changes-k101` to `move-records-k189`.
- The original text: the Grove snapshot commit `d6f362ff`, under
  `looper/plugins/grove/skills/` at that commit. The node brief,
  `.grove/14-k10/21-k71/_looper-review.md`, names it.
- The contract: the approved texts and the owner's words in the running log
  of `looper-decisions-k100`. They are in questions 1 to 4, 7, 12, 17 and 18,
  and in the follow-ups on names. The descriptions of the four engineering skills are in
  the node brief, section "Engineering text that no row pins".
- The records of intended semantics:
  - `communicating-clearly.md`, `asking-a-person-to-decide.md` and
    `drawing-figures.md` in `skills/communication/docs/semantics/`
  - `grove.md`, `grove-planning.md` and `grove-finish.md` in
    `skills/looper/docs/semantics/`
  - the four records in `skills/engineering/docs/semantics/`
- The proposals of the folder, `skills/looper/docs/semantics/proposals.md`.
- The decision records `docs/adr/skills-are-layered-by-subject.md` and
  `docs/adr/project-data-has-one-naming-grammar.md`.

## The texts under review

Each text is the session's wording, as the slice wrote it.

| Question | Text | Where it is now |
|---|---|---|
| 1 | the scope sentence of the rules for asking | `skills/communication/plugins/communication/craft/asking-a-person-to-decide/SKILL.md`, the opening |
| 2 | the clause "in the same message that asks for the decision" | the same file, the section on an agreement point |
| 3 | the rule on questions for a later session | the same file, its last rule section, and the section "A task that holds questions for a person" of `skills/looper/plugins/looper/skills/grove/references/decompose.md` |
| 4 | the checklist of the rules for asking | the same skill, "Check a question against this list" |
| 7 | the rule on the text of a figure | `skills/communication/plugins/communication/craft/drawing-figures/figure-format.md` |
| 12 | the passage on a crash before and after retirement | `skills/looper/plugins/looper/skills/grove/references/driver.md`, "The loop keeps no state" |
| 17 | the changed phrases of two descriptions | the front matter of `grove-planning` and `grove-finish` in `skills/looper/plugins/looper/skills/` |
| 18 | the description of the common skill | the front matter of `skills/looper/plugins/looper/skills/grove/SKILL.md` |
| Question 8 | the descriptions of the four engineering skills | the front matter of each skill in `skills/engineering/plugins/engineering/craft/` |

The draft checklist of question 4 is in no repository file. The running log
of `person-skills-k185` quotes the draft that the owner saw. The owner's
limit allows changes of its words only to match the rules. The record of the
skill lists the changes.

The runner's changes are in `skills/scripts/conformance.sh`,
`skills/scripts/conformance.awk` and `skills/scripts/conformance.test.sh`.
The running log of `documents-and-figures-k186` gives the reasons.

## Done when

- Each doubt below has a finding or a stated reason that it holds, with the
  passage or the command that shows it.
- Each finding names the file and line, the failure and the input or reading
  that produces it.
- A fresh subagent receives only the cleaned-up texts and the shared
  instructions of the clarity reviewer,
  `skills/communication/docs/clarity-reviewer.md`. It explains each text in
  its own words and marks each passage that a person could misread. The
  report compares that explanation with the records and the approved texts.
- The report labels axis 1 as judged by a model that reads for a person, by
  lesson L41 of `launcher/docs/documentation-lessons.md`.

## Notes

The specific doubts:

- The scope sentence of question 1 binds "each exchange in which a session
  asks a person to decide". Find a question that asks a person to decide but
  escapes that wording. Find a reply that the wording catches although it
  asks for no decision.
- The clause of question 2 covers a choice between options and the approval
  of a spec. Find an agreement point where "the same message" cannot hold,
  such as a decision that settles over several messages.
- The rule of question 3 keeps codes out of a question, its header and an
  option's label or description. Find a part of a question that a person
  reads and the rule leaves out. Judge whether the load in `decompose.md`
  comes before a leaf with such questions is written.
- The checklist of question 4 may change the draft's words only to match the
  rules. Find a line that changed more than that, or that now says something
  the full rules do not. Its first line points to a file of the writing rules
  by a sibling path. Judge whether a session outside this repository reaches
  that file.
- The figure rule of question 7 keeps the owner's content as its bold
  statement. Judge whether the sentences around it add an obligation that
  the owner did not approve.
- The passage of question 12 separates a crash before retirement from one
  after it. Judge whether it states what the loop does, and whether it adds
  a recovery that the owner did not approve.
- The description of question 18 names the formats of a task file and a
  brief only. Find something that the common skill holds and the description
  leaves out. Find something that it names and the skill no longer holds. The
  front matter quotes the value, because the text holds ": ". Judge whether
  every harness that reads the front matter reads the quoted value.
- The description of each engineering skill must name the first moment of
  its rules. Find a rule that binds before the moment that its description
  names.
- Every Grove session now loads `communicating-clearly`, and through it
  `writing-documents`, with the teaching rules and the house style. The
  record `a-document-declares-its-contract` once relied on the absence of a
  documentation skill that every session loads, after the owner's ruling
  X-01. Judge whether the wider reach of follow-up A conflicts with that
  ruling, and whether the records state the cost.
- `documents-and-figures-k186` changed the runner. A general row that lists
  only kinds that the run lacks now has its Grove half not checked. Find a
  row that this change lets through although a kind of the run should reach
  it. The change also gave the controls a fixture general folder with copies
  of the general skills. Find a control that passes because the fixture
  copies a skill that the control should break.
- `move-records-k189` reconciled the records that named the old places. Find
  a record that still states an old place as current. Find one that now
  misstates where a rule lives or whom it binds.
