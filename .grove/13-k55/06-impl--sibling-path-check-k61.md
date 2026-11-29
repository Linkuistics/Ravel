# sibling-path-check-k61

## Goal

Restore the conformance runner's check of sibling paths. The workstream's line
lost it in a rebase. The design pack's decision record
`outside-grove-the-visual-guide-is-read-in-place` requires it.

## Context

- The running log of `decomposition-design-k59`, from "The line lost two more
  edits" onwards.
- Grove commit `2482666b456`, on the closed workstream's line. Its message
  states the intended check. Its diff of `plugins/grove/conformance.test.sh`
  holds the three controls under "Assertion 3: a sibling path into another
  skill of the plugin".
- The shared runner is `skills/scripts/conformance.sh`, with
  `conformance.awk`. Its function `classify` puts every token that starts with
  `.` into the grammar class, so no sibling path is checked today.
- The launcher's spec `launcher/docs/specs/skill-discovery.md`, "Supporting
  resources": a reference with `../` that stays inside the source works.

## Done when

- The runner classifies `../<skill>/<path>.md` as a sibling path.
- A sibling path that resolves inside the same skill source reads clean.
  `visual-design-discussion` in `skills/design/` is the real case.
- A sibling path that does not resolve fails, and a path that climbs out of
  the skill source fails.
- The three controls of `2482666b456` are in `skills/scripts/conformance.test.sh`,
  adapted to the skill folders. Each control is seen to fail against the old
  runner.
- The record `outside-grove-the-visual-guide-is-read-in-place` no longer says
  that the runner does not check sibling paths.
- Every pack's check and the root `check` pass. If the new class makes another
  pack's check fail, classify each such token, and fix it or record it.

## Notes

- Read only skill and runner files from the workstream's line, never its trial
  evidence. Issue 9 forbids anyone to show the owner trial results before the
  blind review ends.
- The record also says that `authoring-conventions` does not state the
  exception. That skill is in PersonalSkills, outside this grove. Report it to
  the owner, and do not change PersonalSkills.
