# opencode-acp-trial-k264

## Goal

Test whether OpenCode's own ACP server can replace Ravel's current
OpenCode connection while preserving the writing checks.

## Context

Use the root ACP conditions, the client from `codex-acp-trial-k263`
where applicable and the [existing results](../launcher/docs/skill-discovery-design-evidence.md#subscription-results-through-17-december-2026).
Compare the pinned Mini route with `opencode acp`. The local
`harness:trial:opencode:timing` and `harness:trial:opencode:ordering`
tasks provide inputs. Keep the experimental callback visible.

## Done when

- Exercise the same model fixture through ACP. Check late completion,
  cancellation, steering and queued input, including a correction.
  Identify which checks require the plugin or experimental callback
  and whether the client alone can block before completion.
- Compare skill delivery across delegation and compaction, file
  feedback, question denial before display and the restricted decision.
  Account for the remaining rows including resume and clear.
- Record which Mini, plugin and client duties could be removed or
  would remain. Distinguish the protocol from the model service.
  Preserve the limits on billing and subscription evidence. Supply
  repeatable checks and the results to the delivery choice.
