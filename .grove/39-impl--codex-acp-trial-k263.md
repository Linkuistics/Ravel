# codex-acp-trial-k263

## Goal

Determine whether a client using ACP can check the parent before
Codex finishes and how much of the direct integration it can replace.

## Context

Start with the [idle control](../launcher/docs/skill-discovery-design-evidence.md#codex-acp-idle-control)
and the [held Stop comparison](../launcher/docs/skill-discovery-design-evidence.md#direct-codex-settlement-checks).
Use the root ACP conditions. The launcher tasks
`harness:trial:codex:children:local` and
`harness:trial:codex:children:held` supply the baseline. Keep the
native turn ID, sender requests and hook records alongside ACP events.

## Done when

- Run the pinned adapter against the loopback fixtures. Compare a late
  answer and cancellation without a wake before and after correction.
  Check parent text, response to the notification, final check, child
  counts, interruption and the spent allowance. Show where Codex
  actually ends. Reject a new prompt disguised as a continuation.
- Test the strongest available steering or completion control.
  Distinguish input acceptance from admission while a check waits.
  If a client could group native turns, identify what state it would
  own and which requirements it could still enforce. Keep that
  alternative distinct from holding the original turn open.
- Compare the pending write across one summary, delegate context and
  question handling with the direct verdict. Account for each remaining
  row and any limits on observable history. Show which controls still
  need the app-server or native hooks. Leave a reusable account-free
  trial and redacted results for the delivery choice.
