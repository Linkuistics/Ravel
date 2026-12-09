# process-skills-k187

## Goal

Create the general skills `recording-decisions`, `writing-specs` and
`keeping-the-glossary` in the process folder. Move their rules and rows out of
the common skill, and add the directed loads that the move design names.

## Context

- The notes of `looper-changes-k101`. This leaf is the sixth slice of that
  leaf's flat split.
- The node brief, section "The rule move, row by row", subsections
  "Process: 18 rows", "Rows that stay and change" and "Text that no row
  pins".
- The running log of `looper-decisions-k100`, follow-up B.
- `docs/adr/skills-are-layered-by-subject.md` and
  `docs/adr/project-data-has-one-naming-grammar.md`, section "The specs".

## Done when

- `recording-decisions` holds the decision record format. `writing-specs`
  holds the spec format, with the rules on test seams and their citation of
  `codebase-design`. `keeping-the-glossary` holds the glossary format. Each
  skill states where its record lives, by the naming record's section "The
  specs".
- Each moved file takes the lower-case name that its new skill gives it.
- The 18 rows of the map move from the looper manifest to the process
  manifest in the same change.
- Each Grove part stays at the owner that the map names, and that owner
  directs the load. `references/grove.md` keeps the short life of the task
  tree and the rule that a durable result lands in a durable record. It loads
  the process skills there, and the table of record locations leaves it.
- The flow line of the spec format, from requirements to execution, stays in
  `references/grove.md`.
- The pointers of `references/retire.md` to the decision record format, the
  set of decision records and the glossary each direct the load of the
  receiving skill. The row `reconcile-records-at-retire` stays in
  `retire.md`.
- The entries of `codebase-design` and `decision-records` leave the list of
  `plugin-prerequisite`, with their rules. Each citation that moves leaves the
  registry of `looper/crates/grove/tests/plugin_fallback.rs`. The process
  manifest pins its binding sentence as a row.
- No skill of the process folder names a Grove task, kind, file or command.
  A text that used a Grove example, or cited one of Grove's seven
  constraints, states its point in its own words.
- Each record of intended semantics describes the new text. Each new skill
  has a record in `skills/process/docs/semantics/`.
- The checks of each touched folder and the root `check` pass.

## Notes

- The existing skill `decision-records` stays in the design folder. It takes
  the name `recording-decisions` when it merges, at the design folder's
  sitting. Until then, the two skills overlap, and the record of
  `recording-decisions` says so.
- The owner's rule on explicit words, lesson L132, reaches the glossary rules
  of the glossary format. The cleanup applied it, so move the converted text.
- The spec format still says "grilling". The requirements skills say "the
  full interview". Use the explicit words of the requirements skills in the
  moved text.
- The node brief's map says that the restatement rule points to the skills
  for decision records and specs at an agreement point. `person-skills-k185`
  moved that rule to `asking-a-person-to-decide`, in its section "Ask for the
  person's own sentence at an agreement point". The two process skills did
  not exist then, so the pointer waits for this leaf. Add it there, in words
  for any session, and bring the record
  `skills/communication/docs/semantics/asking-a-person-to-decide.md` into
  line.
