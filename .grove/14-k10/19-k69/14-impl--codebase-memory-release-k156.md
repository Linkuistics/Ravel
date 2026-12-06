# codebase-memory-release-k156

## Goal

Check `using-codebase-memory` against the installed release of
`codebase-memory-mcp`, as the owner approved in the engineering sitting.

## Context

- The proposal "Check the behaviour notes against the current release" in
  `skills/engineering/docs/semantics/proposals.md`, and the owner's decision
  in the running log of `engineering-decisions-k92`.
- The skill in `skills/engineering/plugins/engineering/craft/using-codebase-memory/`,
  and its record in `skills/engineering/docs/semantics/`.
- On 6 December 2026 the installed release was 0.10.6. Its list of tools had
  a fifteenth tool, `check_index_coverage`.

## Done when

- Each rule of `SKILL.md` and `references/reading-the-graph.md` holds for the
  installed release, and both notes name that release.
- The list of tools, each changed rule and the values of the examples match
  that release.
- "Invoking the CLI" names a source of the parameter names that a shell can
  reach. If the release has none, the text says so, and it gives the agent a
  next step.
- The record of intended semantics describes the new text, and the folder's
  checks pass.
- As the last act of the work, the task cuts a `review-impl` of its changes
  with `leaf-insert` on the next sibling entry.

## Notes

- The check needs the program installed and an indexed codebase.
- The regression screen does not test this skill.
