# codex-pending-write-k261

## Goal

Check a real Codex compaction between a successful patch and the
next request that needs the result.

## Context

Use the direct Codex conditions in the root brief and the file
trial's probe. A manual summary between completed turns cannot
test a pending result. See the direct Claude Code pending write
control for the distinction.

## Done when

- Compare an ordinary write with one that crosses compaction.
  Match distinct input and write markers, native completion,
  portable events, summary and sender order. Check the original
  tool result and the joined context once on the first eligible
  request, after another tool and on a later turn.
- Require fresh session context and selection, no replay of
  retired events and no invented prompt. Verify that the summary
  actually fell inside the required interval.
- Exercise offline faults and record approved live results. Keep
  missing sender or service evidence explicit.
