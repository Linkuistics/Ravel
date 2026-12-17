# claude-pending-write-k250

## Goal

Verify a write that still needs to reach the next model request when
Claude Code compacts an open turn.

## Context

The [direct history trial](../launcher/docs/skill-discovery-design-evidence.md#direct-claude-code-history-trial)
sent the result before the manual summary. Its wrapper waits for the
turn to end. The [Lua harness trials](../launcher/docs/specs/skill-discovery.md#lua-harness-trials)
also require an automatic continuation. The same interval can test
the correction across compaction for `claude-turn-settlement-k249`.
Use the shared conditions and remaining approval in the root brief.

## Done when

- Run the pinned Claude Code through Ravel. Trigger a summary after
  a successful write during a correction and before the next primary
  request. Verify this order at the sender. Contrast a control in
  which no summary intervenes.
- Check one complete pending result and its unique context on the
  continuation. Verify the selection, fresh session context, retirement
  of old events and no extra prompt. Check the correction texts and
  spent block allowance across that boundary.
- Pair the checks with faults offline. Run the affected real cases,
  repair failures within approval and record the results beside the
  history evidence. Update the allowance for the turn trial.

## Notes

The [Mini timing trial](../launcher/docs/skill-discovery-design-evidence.md#automatic-compaction-with-a-simulated-provider)
used a local usage signal. Keep simulated and subscription evidence
separate. The owner's exception for Mini applies only to Mini. Keep
unproved requirements live. Avoid a large paid prompt to force a summary.
