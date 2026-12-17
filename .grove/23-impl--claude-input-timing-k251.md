# claude-input-timing-k251

## Goal

Determine when Claude Code admits another input during correction
and during a reply check. Preserve one correction per turn.

## Context

The [interactive trial](../launcher/docs/skill-discovery-design-evidence.md#direct-claude-code-terminal-trial)
used two settled turns. Its terminal recorder preserves the positional
prompt and records the position of Enter. The stream wrapper waits
for a result, so it cannot drive these timings. Apply the root brief's
direct trial conditions. Allow one launch and reserve one for
`claude-child-settlement-k252`. Count each launch in the root brief.

## Done when

- Exercise both input rows of the [command-line cases](../launcher/docs/specs/skill-discovery.md#cases-of-lua-delivery-and-inspection)
  on the pinned program. Show A, block it, show B, steer the correction
  and show C. Require only B and C in the check with the allowance
  spent. Repeat with the input queued until settlement. Check C alone
  with a fresh allowance. A message typed only after the turn ends
  cannot prove queuing.
- Admit work before a verdict and check the combined texts with the
  allowance intact. Reverse the order and preserve the issued block.
  Request a block on each reply. Check prompt counts, order, tools
  and settlement against sender and handler evidence. Distinguish a
  native queue or cancellation from an admission to ongoing work.
- Add offline failures, run the real checks and repair failures
  within approval. Record the outcomes beside the terminal evidence.
  Keep gaps live. Carry the results into the combined verdict.

## Notes

Reuse the correction across compaction from `claude-pending-write-k250`.
Establish the timing controls offline before spending the launch.
