# claude-settlement-verification-k253

## Goal

Verify the repaired Claude Code adapter under live timing before
packaging. Establish what the pinned program can actually do
when cancellation has no wake and when input arrives during a check.

## Context

Read the [combined verdict](../launcher/docs/skill-discovery-design-evidence.md#direct-claude-code-verdict)
and the child and input timing sections above it. The root brief
governs approval. No approved launch remains. Ask before another
real launch, including usage and private tracing. Keep reports private.

The [trial procedures](../launcher/docs/specs/skill-discovery.md#evidence-by-program)
use the terminal recorder. The command-line controls in
`launcher/crates/ravel/tests/support/direct.py` supply transcript
entries before callbacks. A real transcript can lag those callbacks.

## Done when

- Check when the child tool result and system origin become readable.
  Repeat the late child, correction and cancellation checks with approval.
  Compare each handler with its sender response and native stop.
  Require one child answer per completed agent, none on cancellation,
  one prompt per human input, ordered parent texts and one effective
  block per turn. Keep the correction spent across a false flag.
  Exercise cancellation in correction too. Check duplicate and late
  callbacks and rule out a reply after interruption.
- Establish a way to cancel without waking the parent. The stop
  shortcut in the child trial did wake it. Check that the earlier
  parent text alone reaches a final check even without a wake.
  If the program can end without that check, record the failure and
  keep it open. A constructed final callback does not prove it.
- Establish a path for admission before the first verdict before
  repeating the input case. Enter and send now both reached the
  sender too late. Check that work admitted before the verdict
  invalidates it and both texts reach the check with a fresh allowance.
  Repeat send now after a block. Require only the correction texts
  and a spent allowance despite a false native flag. Account for
  an interrupted request separately from its replacement.
- Test ordinary session permissions alongside the trial and cleanup
  after interruption. Check the unmatched summary event in the
  history trial against the rule for control messages. Use failing
  offline controls, repair defects and update the combined verdict.
  Keep unobserved delivery, request identity and charges distinct
  from verified results. Keep unmet requirements live.

## Notes

Preserve the [shared contract](../launcher/docs/specs/skill-discovery.md#lua-harness-trials).
If the pinned interface cannot provide an observation, document
the concrete limit before asking the owner how to proceed.
