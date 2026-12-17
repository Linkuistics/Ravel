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
- Try both orders on the terminal. In the command-line fixture,
  admit work before a verdict and check the combined texts with the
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

## Decisions (running log)

**Hold the operation open for Enter.** Use the same private terminal,
sign-in check, sender trace and applied writing rules as the terminal
trial. Pause Read before execution in the first correction. In the
next correction pause the reply handler itself. Pause a first reply
handler separately to try admission before its verdict.

Record the position of Enter inside each interval. Compare the actual prompt
callbacks and the next sender input with each block reason before
classifying the order. Keep the prior automatic summary evidence.

**One launch, 17 December.** Read absorbed Cedar into the correction.
The next three waits all ran a prompt hook before the reply handler
returned. Each queued message reached a new turn after settlement,
including the send-now attempt.

Cherry inherited Berry's spent
allowance. Dawn and Frost lost their blocks. Their texts reached
the checks for Echo and Gale. The native prompt ID stayed the same
during Read and changed at each queued reply.

**Cause to test.** Ravel treats every prompt callback as admission.
It changes the generation even when Claude Code only queues input.
Replay the callback overlap with native IDs. Keep the simulated
admission without a queue as the opposing control. One approved
launch remains for child settlement only.

**Respect the held verdict.** Compare new transcript entries with
the prompts that arrive during a Claude reply check. An enqueue alone leaves the verdict in
force. Keep the digest of the current prompt ID across any correction.

After the turn closes, a changed ID can then open the queued reply
without running the prompt handler again. A new user entry during
the check still invalidates the verdict. Keep Codex on the existing
path. The real prompt and transcript records distinguish these cases.

The shared hook test reproduced the spent Berry allowance on Cherry
before the change. After it, the test checks a fresh allowance and
the first block across the wait. A separate input admitted before
the verdict still combines the texts. The extra subscription launch
would need the owner's approval.

**Repeat with approval.** The owner replied “approved” on 17 December
to one more Sonnet launch with private tracing for the repair.
The remaining original launch belongs to the child trial.

**Send now after the block.** The repeat gave Cherry its own block
and kept the blocks on Dawn and Echo separate. Frost received
its block before Claude Code took Gale from the queue.

The trace has one request for that correction without a response. Another
request carried both the correction and Gale. No turn ended between
them. The final stop had a changed ID and a false native flag.

Ravel kept the allowance spent but gave the handler no text list.
The adapter reset the prompt count at the block. The transcript
reader therefore stopped at Gale before it found the feedback.
Count queued prompts when a changed ID arrives during correction.
Clear the queue record so a duplicate stop cannot reopen the turn.
Fail an incomplete sender index separately so that earlier checks
still report their results.

**Leave live confirmation with the combined verdict.** The remaining
approval covers children. The two terminal controls both reached
the sender too late to prove admission before a verdict.
The live sibling `claude-child-settlement-k252` already owns the
combined result and the unmet cases under the same root conditions.
It keeps the two outstanding observations together with that result.

## Verification

The [input timing evidence](../launcher/docs/skill-discovery-design-evidence.md#direct-claude-code-input-timing)
records steering and three queues in the first run. The transcript marks one
absorption during Read. The three dequeues followed settlement.
Neither Enter nor send-now during a first check produced admission
before the verdict. The direct command-line fixture exercises that
order with a new user entry while the handler waits.

Two offline replays of the captured callbacks and transcript around
Berry gave Cherry a fresh block. Both used the rebuilt binary,
a fake home and no model. Each ran two prompt handlers.
Cherry also received a fresh block on the live repeat.

The initial grader assumed an extra correction after Cherry and
the same number of replies each time. The revised grader locates each test
by the sender input. It requires the queue operations and the
turn times as well as the actual stop IDs. It still rejects the
saved run for the missing fresh allowance and both first checks.
It reports admission before the verdict as unproved.

Two passes rejected the same 110 changes to the first capture
and 116 to the repeat, one by one. They covered
the order of the keys, the probe requests, the queue records,
the tool and prompt events and the sender index and models.
The checksums matched for the input report, replay programs and
graders across their respective runs.

Before the repeat the launcher check passed. The build without Rhai passed 540 tests
and skipped 30. The workspace passed 944 and skipped 49. All three
fixture suites, lint and terminal recovery passed. The three shared
hook tests also passed with the communication pack. Ruff and
Pyright passed on the changed Python files.

The input digests matched before and after each live run and
the checks. These covered the crates, scripts, Cargo and nextest
configuration, manifest, lockfile, tool pins, task files and
communication plugin. The documentation links resolved. The writing
check flags only the required task titles as advisory.

The repeat failed the sender index, send now and admission before
a verdict. The native transcript put the feedback before the first
correction request, the dequeue and the combined request in that order.
The shared hook fixture reproduced the missing list and then passed.

Two offline replays through the rebuilt adapter used the saved Frost
and Gale events and transcript. Each returned the single text of the correction,
kept the allowance spent and ignored the duplicate stop. Each ran two
prompt handlers. The fixture supplies no live sender evidence.

After the final repair the workspace again passed 944 tests and
skipped 49. The three shared hook tests with the communication
pack and the Claude trial fixtures passed. Rust formatting, Clippy,
Ruff and Pyright passed. ShellCheck needed the shared sandbox source.
It passed with the full script set from the project check.
The 340 input digests matched across these runs.
