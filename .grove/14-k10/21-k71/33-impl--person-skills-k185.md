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
