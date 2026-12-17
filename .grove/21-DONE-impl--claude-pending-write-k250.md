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

## Decisions (running log)

**Measure the interval at the sender.** Use the existing isolated
stream wrapper with one human input and a first block that asks for
a Write. Compare the control with a lower automatic threshold on
the same profile. Match the native result to the indexed requests
and check the entire joined hook output separately from the summary
and the model's words. Keep any local calibration separate from
the two subscription observations. Use failures on altered evidence
to test what the grader can detect.

**Keep native summaries out of the prompt count.** A loopback
service drove the pinned program through the real hooks with a
synthetic usage value. At ordinary response latency the summary
entry reached the transcript before the final stop. The correction
then lost both texts. Claude Code marks this user entry with
`isCompactSummary`. Skip that entry in the backward search so
the actual feedback remains the boundary. Keep ordinary user
entries, even ones with summary-like text. This local reproduction
uses no subscription and establishes no service result.

**Control, 17 December.** One Sonnet launch used three primary
requests. The grader rejected a difference in the call. The
response has a direct-caller annotation that the next request
omits. Compare the call type, name, identifier and input. Keep
the entire result comparison. Replay the same evidence. Four
launches remain. The first two responses reported 11,440 and
15,159 tokens including cache and output. Use eight percent of
the pinned program's 180,000 effective window (14,400 tokens).
This leaves room for the feedback before the correction call.

**Automatic summary, 17 December.** The second launch used five
requests. The first compact response requested the same Write.
The second supplied the summary. The sender changed the summary
instruction between them. The tool record, file event and next
primary request show one executed call. Check each attempt between
the same two primary requests and link the final summary to the
stop and continuation. Grade both saved captures without spending
another launch. Three remain for the turn trial.

## Verification

The [pending write evidence](../launcher/docs/skill-discovery-design-evidence.md#direct-claude-code-pending-write-trial)
records the live comparison and the separate local reproduction.
Both previews and all eight sender requests matched. The automatic
continuation carried the result once, its context and a new
session context. The earlier markers retired. One prompt, one
write and two reply checks ran in each launch. The correction
kept Writing and Finished and excluded Ready. The second block
had no effect. Per-request billing remains unproved.

Two offline passes rejected the same 26 altered control captures
and 36 altered automatic captures. The faults included a late
summary, a missing preserved message, a truncated result,
duplicated context, an extra prompt, replay of an old marker,
lost texts and a restored allowance. A regression test also
distinguishes a real prompt from a summary with the same words.
These tests can falsify the delivery claim directly. Another read
of the public record cannot exercise the private evidence. The
change implements the existing contract and needs no new decision
record. The turn trial remains live with three approved launches.

The launcher's `task check` passed. Without Rhai, 540 tests passed
and 30 were skipped. The workspace passed 944 and skipped 49.
The fake harness suites, Ruff, Pyright and the writing check of
both new passages passed. The local links resolved.

The SHA-256 lists matched before and after each live run and the
launcher check. They covered the crates, scripts, Cargo and nextest
configuration, manifest, lockfile, pins, Taskfile and communication
plugin. The private inputs, mutation script, graders and writing
instructions also matched before and after replay.
