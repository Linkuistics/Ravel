# harness-contract-k221

## Goal

Agree how the launcher meets the same requirements on OpenCode
across the selected services while keeping Claude Code and Codex.
Give each adapter and trial a checkable contract.

## Context

Read `harness-channels-k220` and the agreed test seams in the root brief.
The original skill design and its trials distinguish a route that can
carry a handler from a program that actually runs it.

## Done when

- Rework the existing configuration evaluation, Lua and skill discovery
  specs in place. Replace the initial adapter tables and remove their
  scope notes once the new contract is in place. Align the glossary,
  the four launcher decision records in the brief, their citations and
  the design views. Cite adopted research in both directions. Keep
  observations separate from requirements.
- Settle adapter identifiers, configuration and migration diagnostics,
  interactive launches, headless decisions, model and effort handling,
  additional directories, sign-in, trust, isolation, inspection and cleanup.
  Keep vendor credentials with the harness. Preserve the generic command
  route and the behaviour of Rhai 2.0.
- Specify how each harness carries the shared selection and each event,
  including context and both blocks. Give the tests observable outcomes
  and record which real runs establish them. Bring a demonstrated conflict
  to the owner before relaxing any requirement.

## Notes

Synthesize the decisions already made. Present the design for agreement
using the owner’s revised scope in the running log. A new spelling of the old program cannot
migrate its arguments, home or hooks. Check references in active content
and preserve dated evidence of earlier results.

**Subscription access.** The owner asked whether subscriptions
through OpenCode could remove the need for separate harnesses and whether
another program fits Grove better. Compare the
[account and hook evidence](../../launcher/docs/skill-discovery-design-evidence.md#subscription-access-through-one-harness)
with the earlier requirement for the five programs themselves.

## Decisions (running log)

**Original scope.** Keep the owner's five programs, the four agreed test seams
and all seven events. Use the launcher's three specifications and four
existing records for the design. Keep the observations of the
[three pinned programs](../../launcher/docs/research/harness-channels-a.md)
separate from release acceptance. The first model request after a change
of context and the last reply before a turn ends decide whether the
required checks acted in time. The owner has agreed the requirements.
The adapter design still needs agreement.

**Test OpenCode first.** The owner chose the proposed test of one harness
for multiple model services over pursuing five native integrations in
parallel. The owner replied on 13 December 2026 without a separate
restatement.

> Yes, let's go with OpenCode, although you did say Pi had particular benefit for our use case?

The accepted proposal keeps Claude Code and Codex available and defers
new native adapters. Test OpenCode against the full skill requirements.
Keep a separate decision before retiring a working route. This choice
authorises neither account use nor a relaxation of the checks. Pi can ask
for a continuation just before a turn ends. Its Claude connection would
add another component. OpenCode's plugin must enforce one correction
itself. The proposal did not settle future access to Gemini.

**OpenCode design and existing support.** The owner agreed to the design
on 13 December 2026 and stated the guarantee in their own words.

> Yes, I agree. I want to be able to use subscription accounts wherever possible via Ravel to avoid API charges (where available). I don't mind using Pi with an addition for Claude if that is better than the OpenCode situation (experiment API etc). We should not remove support we already have for Claude and Codex, because it does work.

Keep direct Claude Code and Codex support. Prefer subscriptions wherever
available. Test OpenCode first. If the experimental hook or a connection
falls short, compare Pi with its Claude extension on the same checks and
account terms. A successful OpenCode trial does not retire either working
route. No account use is authorised by this agreement.
