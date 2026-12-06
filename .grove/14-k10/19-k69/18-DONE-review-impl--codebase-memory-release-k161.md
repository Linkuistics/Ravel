# codebase-memory-release-k161

**Reviews:** codebase-memory-release-k156

## Goal

Challenge the new text of `using-codebase-memory`. In the sitting
`engineering-decisions-k92`, the owner approved a check of the skill against
the installed release of `codebase-memory-mcp`. The task
`codebase-memory-release-k156` made that check against release 0.10.6, and it
changed both files of the skill. The owner has not seen the new text. It
changes how a session calls the program and how it reads each answer.

## Context

- **The text before the task.** The parent of this task's producer commit, in
  `skills/engineering/plugins/engineering/craft/using-codebase-memory/`.
- **The text after the task.** The same directory in the producer commit:
  `SKILL.md` and `references/reading-the-graph.md`.
- **The original text.** The snapshot commit `9d1911bf`, under
  `packs/engineering/plugins/engineering/craft/using-codebase-memory/`.
- **The contract.** The record of intended semantics,
  `skills/engineering/docs/semantics/using-codebase-memory.md`. Its section
  "Changes for release 0.10.6" states what the task changed, and its section
  "Open points" states what stays open.
- **The owner's approval.** The running log of `engineering-decisions-k92`,
  question 14.
- **The task's running log.** The leaf `codebase-memory-release-k156` in this
  directory. It gives the method of the measurement and each decision.
- **The proposal.** "Check the behaviour notes against the current release",
  in `skills/engineering/docs/semantics/proposals.md`.
- **The lesson.** L139 in `launcher/docs/documentation-lessons.md`.
- **The shared instructions of the clarity reviewer.**
  `skills/writing/docs/clarity-reviewer.md`.

## Done when

- The review reports its findings, and it changes no file.
- The report judges the three axes: clear for a person, effective for the
  model and good for the purpose of the skill.
- A fresh subagent receives only the new skill and the shared instructions of
  the clarity reviewer. It explains the skill in its own words, and it marks
  each passage that a person could misread. The report labels axis 1 as judged
  by a model that reads for a person, by lesson L41.
- The report compares that explanation with the record.

## The specific doubt

- **The facts about the release.** Each changed rule claims a behaviour of
  0.10.6. Test the claims that a script would rely on, with real calls. The
  running log gives a way to build a frozen index, and it gives the export's
  commit and node count. A rule that is false for 0.10.6 is a defect.
- **The values of the examples.** Run each example of both files as written.
  Check that each value in a comment matches the output.
- **The calling form.** The skill sends JSON on stdin, and it rejects the flag
  form. Judge whether the reasons that it gives hold, and whether the agent
  can still follow every example.
- **The added rules.** The record lists the rules that the check added, in
  "Rules that the check added". Judge
  whether each one serves the purpose of the skill, or whether it adds text
  that an agent does not need. The owner approved changes to each rule that
  changed. Judge whether each added rule fits that approval, or whether it is
  a substantive change for the owner.
- **The finding that stays unexplained.** The reference file says that the
  default of `trace_path` dropped callers that are not tests, for a reason
  that it does not know. Judge whether the text states that finding as
  strongly as its evidence allows, and no stronger.
- **The history of 0.8.1.** The text compares two rules with release 0.8.1.
  Judge whether the agent acts on each comparison, or whether it is history
  that a person must skip.
- **The record.** Find each statement of the record that misstates the new
  text. Find each rule of the new text that the record leaves out. Compare
  the table "Names that changed" with the new text too.
- **The description.** The front matter did not change. Judge whether it
  still fits the new text.
