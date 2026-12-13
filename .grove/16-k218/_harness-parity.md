# harness-parity-k218 — brief

## Goal

Give a caller the same skill behaviour on OpenCode across the model
services in the root brief. Prefer subscriptions to avoid API charges.
Preserve direct Claude Code and Codex launches independently of the trial
results. Remove Gemini CLI. Give the owner a way to check that behaviour on the
real programs.

## Done when

- The machine and project have the tools they need. Neither installs
  Gemini CLI. A user can find and replace an obsolete configuration.
- The launcher accepts the same skill selection and writing rules on
  all three harnesses. A change of model service keeps the harness and its
  obligations. The configuration script can ask a model a question without
  launching an interactive session. Inspection agrees with the launch.
- Tests of real Ravel with substitute programs exercise the contract on
  all three. They check both blocks, the seven events and loss of a required
  event. A refusal protects a user from a broken route. That refusal cannot
  count as support.
- The skill packs and their checks agree with the adapters. The root
  `check` passes. OpenCode has a repeatable, opt-in trial whose
  checks can fail when its stand-in misbehaves. With the owner's approval,
  exercise the OpenCode connections and record what remains unproved.
  Obtain the owner's decision on the deferred native adapters before
  implementing or pruning them. Any retained adapter owes the same
  contract, design, shared checks and its own real trial.
- OpenCode launches Mini and makes headless decisions through the same
  public commands as the direct routes. The command, plugin and trial
  driver together meet the launcher specifications and offline checks.

## Decomposition

The OpenCode hook command (opencode-delivery-k234) handles each event
from the server. The private plugin (opencode-context-k236) delivers
instructions and grants reads. Its callbacks (opencode-events-k237)
must then demonstrate the seven events and both blocks. Check the shared
delivery cases below on all three adapters in shared-hook-delivery-k238
before the trial driver can rely on them.

The trial driver needs both isolated launch and account controls
(opencode-trial-driver-k235) and the multi-turn delivery cases and
both blocks (opencode-trial-events-k239). Each check must catch its
own fault offline. Both steps precede opencode-trial-k229.

Gemini CLI removal, OpenCode and the pack checks share the same
contract and tests. Place the OpenCode trial after the offline checks
and before either deferred adapter. The owner's decision depends on
the account evidence and the reliability of the experimental reply
callback. Include Pi with its Claude extension in that comparison
if OpenCode falls short. Even after a pass, ask whether relying on the
experimental callback warrants the comparison.

Keep the trial and decision here so the next native implementation
must wait for that decision. Direct Claude Code and Codex trials
remain at the root.

## Pointers

- Read `harness-contract-k221` for the owner's change of direction.
  Apply the clarifications of `harness-contract-k232` to all three routes.
- Read the running log of `antigravity-switch-k165` for the owner's words,
  the differences between the programs and what remains unproved.
- The launcher decisions are `ravel-builds-the-command-line-of-a-supported-harness`,
  `a-configuration-script-asks-a-model-through-a-harness-run`,
  `a-skill-has-one-form` and
  `a-supported-harness-receives-skills-through-its-own-channels`.
- Read the Lua contract in the root specs. The first adapters relied
  on a prompt, a declaration or a model's quotation alone. The earlier
  research and the launcher's skill discovery evidence show what failed.

## Notes

Check the contract through a real launch, a preview and a model decision
on standard input. Use private homes, a private program search path and
synthetic accounts. Keep a generic command as a control. No ordinary
check may call a paid service or need the owner's sign-in.

Exercise the same applied and available skills, including resources and
two namespaces with the same bare name. Follow the selected versions
through compaction and into a fresh delegate. Only applied skills run
handlers.

Check `session-start`, `delegate-start`, `prompt`, `after-write`,
`question`, `reply` and `delegate-reply`. Check the reason the model
receives and the order of the turn's texts. Check the limit of one
reply block even if a correction uses a tool. A new turn can block again.

Test steering during a correction and input held for the next turn.
Check earlier parent text after a late or cancelled child. Follow
each event's context through tools and turns until compaction.
Check the record and snapshot reads outside the project.

Check the deciding harness with restricted tools, also in preview.
Keep each job's settings separate through a nested launch. Check
account warnings without exposing values. Check the service, effort
and account of each request independently of the route and notice.
Leave missing evidence explicit.

Preserve ordinary user sessions, trust decisions, credentials and shared
data. Keep the session's temporary files private and check cleanup on
failure. If a vendor cannot deliver a requirement, show the owner a
reproducible case. Explain the consequence before accepting any
change of scope. Do not substitute a prompt, a weaker skill or an unproved claim.
