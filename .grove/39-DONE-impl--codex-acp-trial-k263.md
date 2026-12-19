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

## Decisions (running log)

**Comparison boundary.** Run the pinned npm bundle in a temporary
directory with the existing local provider, plans, Ravel launch and
native hooks. Record the adapter's app-server exchange independently
of ACP. Judge continuity by the original native thread and turn and
what reached the sender. Use the steering extension with idle fallback
disabled so that a retry cannot supply a false continuation.

**Control for steering.** A late child can reach an ACP client after
the prompt result. Wait for the child's idle update independently.
Compare a closed turn, a held Stop with empty input and the same hold
with explicit text. Keep the extra prompt failure visible in the last
case. Group child checks by native turn so that a synthetic input
cannot shift later measurements. Also compare live updates with
read-only history for the patch and delegate fixtures.

**False native flag.** In both development recordings with a real
steering message, the native flag was true at Silver after Copper,
then false at Amber. The Ravel reply on Amber still reported the
spent allowance and the second block did not act. Check that exact
sequence alongside the additional prompt, without treating the
experiment as a transparent continuation or a direct-route pass.

**Delivery evidence.** The [eight local ACP sessions](../launcher/docs/skill-discovery-design-evidence.md#codex-acp-comparison)
leave the final parent check unsatisfied. Both silent cancellations
still lacked a check. The pending result and delegate failures also
survived the change of client. Count assignment endpoints separately
from partial message links on replay. Keep the UI alternative distinct
from native enforcement and leave the route decision to the delivery
comparison. This trial changes no product path.
