# person-skills-k185

## Goal

Create the general skills `communicating-clearly` and
`asking-a-person-to-decide` in the communication folder. Move their rules and
rows out of the common skill. Write the owner's approved texts of questions 1
to 4 and 7.

## Context

- The notes of `looper-changes-k101`. This leaf is the fifth slice of that
  leaf's flat split.
- The running log of `looper-decisions-k100`: questions 1 to 4 and 7, the
  follow-up on question 4 and follow-up A. They hold each approved text and
  say which rules each skill holds.
- The node brief, section "The rule move, row by row", the rows of the role
  **person** and the subsection "Text that no row pins".
- `docs/adr/skills-are-layered-by-subject.md`.

## Done when

- `communicating-clearly` holds the rules for every text for a person:
  replies, reports and the text of figures. It holds the section
  "Human-facing communication", with its citation of
  `technical-communication`. It holds the rule on explaining terms, and the
  rule on plain names with the teaching rules. It holds the house style for
  that prose, by pointing to `writing-documents`.
- `asking-a-person-to-decide` holds the rules for a question. It opens with
  the scope sentence of question 1. It holds the three-part request of
  handing a question back, and the problem and its cost before any option. It
  holds the restatement rule with the clause of question 2, and the rule of
  question 3. It holds the checklist of question 4 before the full rules. The
  checklist's first line is the follow-up's line on the order of a request.
- The rules on terms and plain names reach every text for a person, as
  follow-up A decided.
- The common skill loads both skills in every session, in place of
  "Human-facing communication". `references/execute.md` keeps the handoff for
  required input, and it directs the load of `asking-a-person-to-decide`.
  `references/decompose.md` directs that load when a new task holds questions
  for a person.
- `drawing-figures` gains the rule of question 7 and a directed load of
  `communicating-clearly` for the text of a figure.
- Neither skill names a Grove task, kind, file or command.
- Each moved row leaves the looper manifest and joins the communication
  manifest in the same change. The rule of question 3 gets a new row with its
  load predicate. The restatement rule's row takes its new wording, and the
  retired wording joins the list of removed paraphrases.
- The citation of `technical-communication` leaves the registry of
  `looper/crates/grove/tests/plugin_fallback.rs`. The communication manifest
  pins its binding sentence as a row.
- Each record of intended semantics describes the new text. Each new skill
  has a record in `skills/communication/docs/semantics/`.
- The checks of each touched folder and the root `check` pass.

## Notes

- The checklist's words may change only to match the rules. The review that
  `move-records-k189` cuts reads them.
- The running log records the content of the rule of question 7, and not a
  final wording. The content is this sentence of the log:

  > The text of a figure for a person follows the same rules for
  > communicating clearly as any other text for a person.

  Word the rule from that content. The owner approved the session's wording with the summary,
  but no file in the repository holds that wording. Record in the running log
  that the wording is this leaf's, so that the review reads it.
- The move design had `grove-requirements` and `grove-design` load the skill
  for a person. Follow-up A replaced that load. The common skill now loads
  both skills in every session. Record the reading in the running log.
- `documents-and-figures-k186` left the exchange section of
  `references/execute.md` in place for this leaf. The section now directs the
  load of `writing-documents` for the house style and the teaching rules,
  and it names `drawing-figures` for a view. When the section moves, its
  load moves with it, so that `grove-requirements` and `grove-design` still
  reach the teaching rules. `communicating-clearly` points to the house style
  and the teaching rules of `writing-documents`.
- The runner fails a general row whose trigger binds no kind in the run of
  core. A row that lists only the kinds `requirements` and `design` has its
  Grove half not checked there, and the aggregate with the requirements pack
  checks it. The running log of `documents-and-figures-k186` gives the
  reason.

## Decisions (running log)

**The leaf fits one session.** This is the session's judgement. The move
carries about 1,000 words that the cleanups already converted. The new text
is two entry files, four approved texts, the Grove parts and two records.

**The draft checklist came from the sitting's scratch file.** This is the
session's record. No file in the repository held the draft of question 4.
The sitting's session wrote it in its scratch file `q04-plain.md`, which
still existed. The owner saw this draft, quoted verbatim:

<!-- tc: off because the draft is quoted verbatim from the sitting's question -->
> - Explain each term or fact that the choice depends on, unless the person
>   already knows it. For example: "the regression screen, a test that runs
>   four skills in real sessions".
> - State the problem and what it costs before any option.
> - Name each thing in plain words first. Do it in every part that the person
>   reads: the message, the header, each option and any diagram. A code or
>   file name follows only as a pointer. For example: "the review of the loop
>   part (`spine-loop-k166`)", not "k166 found".
> - Keep the name that the person uses for a thing.
> - Follow the house style and the rules for teaching the reader.
> - When a decision record or a spec will keep the decision, ask for the
>   person's own sentence. Ask in the same message as the request to decide.
> - When you write questions for a later session to ask a person, word them
>   plainly, and keep codes in a separate table.
<!-- tc: on -->

The first line is the follow-up's line, in the words of the sitting's log.
The scratch file `q04-followup.md` held an earlier wording of that line. The
log's wording is the one that the owner agreed with the summary.

**Three words of the checklist change to match the rules.** This is the
session's judgement, within the owner's limit for the draft.

- "already knows it" becomes "has shown that they know it", as the rule on
  terms says.
- "any diagram" becomes "any figure", as the rule on plain names says.
- The example names a Grove task, `spine-loop-k166`. A general skill names no
  Grove task, by the record on layers. So the example becomes "the review of
  the start-up code (`PROJ-166`)", not "PROJ-166 found".

**The new skills say "the person".** This is the session's judgement. The
owner's names of the skills say "a person", and so do the approved texts. So
"the human" of the moved text becomes "the person". Two pinned phrases change
with it, and their retired wordings join the communication folder's list of
removed paraphrases.

**The wider reach of follow-up A is applied.** This is the session's reading.
The rules on terms and plain names bind every text for a person. The rule on
plain names carries the teaching rules, and the skill holds the house style
for that prose. So all four now reach every text for a person.

- `communicating-clearly` loads `writing-documents` before the first text for
  a person, for the teaching rules and the house style.
- The scope sentences of `writing-documents` and
  `references/teaching-the-reader.md` now name each text for a person, in
  place of an exchange that settles requirements or a design.
- The three rows of `communicating-clearly` take the trigger "writing a text
  for a person" in place of "handing a question back to a human". The file
  of the trigger stays `grove/SKILL.md`. The runner reads no trigger words,
  so no check changes.
- The nine teaching rows keep their lists of kinds. Every kind now reaches
  them through the common skill, and a list of four kinds still holds.

**The common skill loads both skills in every session.** This is the
session's reading of follow-up A. The move design had `grove-requirements`
and `grove-design` load the skill for a person. Follow-up A replaced that
load, so neither kind skill changes. They reach both skills through the
common skill.

**The pointer to the decision requests is a path, not a load.** This is the
session's judgement. The checklist's first line names the writing rules'
file on decision requests. A directed load of `technical-communication`
would apply the writing rules when a person has turned them off with the
switch. So the skill names the file by the sibling path
`../technical-communication/references/decision-requests.md`. The runner
resolves it in the communication folder.

**A view for a question loads `drawing-figures`.** This is the session's
judgement. The exchange section named `drawing-figures` for a view, as the
skill that the kinds of an exchange load. A general skill cannot name those
kinds. So `asking-a-person-to-decide` loads `drawing-figures` before a view
for a question. Every kind now reaches the figure rules through that load.

**The restatement rule does not name the process skills yet.** This is the
session's judgement. The node brief's map says that the restatement rule
points to the skills for decision records and specs. Those skills do not
exist until `process-skills-k187`. A load of a missing skill fails the
runner. So that leaf adds the pointer, and its body now says so.

**The wording of the figure rule is this leaf's.** This is the session's
record, as the task's notes require. The running log of the sitting holds
only the content of question 7. The rule in `figure-format.md` keeps the
words of that content as its bold statement, and the wording around it is
the session's.

Two sentences follow the statement. They name the text of a figure and
direct the load of `communicating-clearly`. The review that
`move-records-k189` cuts reads the wording.

**The figure rule gets no row.** This is the session's judgement. The rule
directs the text of a figure to the rules of `communicating-clearly`, and
those rules have their own rows. The task's conditions ask for a new row
only for the rule of question 3.

**The handoff keeps its heading.** This is the session's judgement. The
section "Handing a question back to a human" in `references/execute.md` now
loads `asking-a-person-to-decide` and keeps the handoff for required input.
Its register line in `SKILL.md` does not change. Step 1 of the handoff names
the recommendation and evidence that the skill requires, in place of "above".

**A register line points to the new section of `decompose.md`.** This is the
session's judgement. A session that writes a leaf with questions for a person
reads `references/decompose.md` first. The new register line names that
moment, so that the load comes before the leaf is written.

**Each load names the first moment of its rules.** This is the session's
reading, because the runner reads no trigger.

- The common skill loads both skills before the first text for a person.
- `references/execute.md` loads `asking-a-person-to-decide` before a
  question is handed back.
- `references/decompose.md` loads it before a leaf with questions for a
  person is written.
- `figure-format.md` loads `communicating-clearly` before the text of a
  figure is written.
- Each description names the earliest occasion of its skill's rules first.

**The citation of the writing rules moved.** This is the session's record.
The two entries of `technical-communication` left the registry of
`plugin_fallback.rs`: one for `grove/SKILL.md` and one for the hub. The
entry left the hub's list in `references/grove.md` too. The communication
manifest pins the binding sentence as the row
`clear-communication-cites-technical-communication-with-fallback`. The
registry now holds eleven citations across seven files.

**The controls follow the move.** This is the session's record.

- Each core fixture's folder `documents` now holds the four general skills
  of the move and `technical-communication`.
- The eight rows of the two skills run in the alone run of that folder.
- The control on the contract also cuts the loads of `writing-documents` in
  `communicating-clearly` and `figure-format.md`.
- The control on an exchange checks the edge from `communicating-clearly` to
  `writing-documents`. A second fixture shows that the load of
  `asking-a-person-to-decide` alone reaches the figure contract.
- Two counts of the general fixture changed: 8 general skills, with 22 and
  23 rows whose entry half is checked.

**The new control route was seen to fail.** This is the session's
measurement, on a scratch copy of the controls. Without the cuts in the
general skills, the contract control failed: 214 passed and 1 failed. The
shipped controls passed, 215 in all.

**The records follow the move.** This is the session's record. The new
records are `skills/communication/docs/semantics/communicating-clearly.md`
and `asking-a-person-to-decide.md`. The records of `drawing-figures`,
`writing-documents` and `grove` describe the new text. The communication
README, its provenance file, the pack contract's list of controls and the
clarity reviewer's list of sources name the new skills.

**The check of the tree against the root brief finds no signal.** This is
the session's reading. The leaf grew no structure. It added notes to three
sibling leaves: `process-skills-k187`, `move-records-k189` and
`screen-rerun-k190`.

**The checks pass on the finished tree.** This is the session's
measurement, on the uncommitted working tree after the last edit of a skill
file. The root `task check` exited 0. Its parts included 215 controls of the
conformance runner, with none failed, and 1,368 tests of the looper's Rust
crates.

The digests of 4,223 subject files matched before and after the run.
The files were everything under `skills/`, `looper/crates/` and
`looper/docs/specs/`, and the root `Taskfile.yml`. Only the task tree
changed after the run, and no check reads it.
