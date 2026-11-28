# skill-delivery-contract-k48

**Integrates:** skill-delivery-contract-k47

## Goal

Triage the review of the whole skill design and repair the real issues before
`skill-sources-k23` builds on it. Align the design with the owner's settled
boundary for full skill support.

## Context

- Read the findings from the commit that retires
  `skill-delivery-contract-k47`. Its durable artifact is
  `launcher/docs/skill-delivery-design-review.md`; this body is a pointer, not
  a restatement of the findings.
- The reviewed producers are `skill-contract-k22` and
  `skill-delivery-contract-k46`. Their spec, ADRs, glossary and views are
  identified by the review.
- The owner settled a support trade-off during the review: full skill support
  requires a harness route that carries the hooks of its unconditional skills.
  API services should use such a harness where supported. Arbitrary-command
  launches remain available with explicit limits. The owner's answer was
  “Yes—narrow the full-support promise”. A generic hook bridge is not required,
  and moving the unconditional writing skill to available is not an equivalent
  solution.

## Done when

- Each of F1–F8 has a source-verified disposition: an unclear contract, a real
  issue, a visible trade-off or noise. Each accepted issue is repaired, or its
  finite substantial redesign is assigned through the producer/review route.
- The spec gives implementers a consistent delivery contract across the native
  channels, hook capabilities, size limits, inspection and retained resources.
- The spec, ADRs, glossary, views and relevant live task acceptance agree on
  the owner's narrowed support promise. They distinguish the model service
  from the harness and state which routes can carry the complete writing
  policy. Unsupported events and disabled hooks have explicit consequences
  and remedies. Skill meaning is preserved when a route is limited.
- The integration shows a concrete API-service route through an existing
  hook-capable harness where the intended service supports it, or records the
  exact remaining service-specific question without claiming it was tried.
- Rhai retains the Ravel 2.0.0 contract. Shared clauses and recovery links
  identify the correct language contract.
- Recorded verification distinguishes source/document checks, simulated
  acceptance and real harness trials. Existing adapter leaves retain the
  implementation and real-trial work appropriate to the repaired design.

## Notes

- Do not acquire a generic hook-bridge implementation obligation merely from
  the review's discussion of alternatives. The owner chose the narrower
  full-support promise.
- Substantial redesign belongs in a new bounded producer step when warranted,
  rather than entering the design unreviewed under integration.
- Do not sign in or change a harness home as part of reproducing this review.
  Never publish the owner's configuration or credentials.

## Decisions (running log)

- **The integration verified each finding against its source.** It read the
  review at `18af0dfc`. It fetched the cited files of Codex `rust-v0.172.0`
  and Gemini CLI `v0.71.1` from the vendor tags, and it read them as data in
  the session scratchpad. It read the writing pack's hook files and
  `tc_hook.py` in this repository. No harness ran, nobody signed in, and no
  harness home changed.
- **F1 is a real issue.** `hook_hash` hashes a normalised identity: the
  snake-case event label, the effective matcher and one normalised handler.
  It passes through TOML, and `version_for_toml` hashes key-sorted compact
  JSON with the prefix `sha256:`. `hook_key` builds the state key, and the
  session-flag layer uses `/<session-flags>/config.toml`. The spec states that
  recipe, and `codex-adapter-k26` pins one hash that Codex itself reports.
- **F2 is a real issue.** `homedir` returns `GEMINI_CLI_HOME`, and
  `getGlobalGeminiDir` appends `.gemini`. The research recorded the same
  level. The session home is now a root whose `.gemini` directory is the
  overlay, in the spec, the glossary, the view and the acceptance row.
- **F3 is a real issue, and the owner's narrowed promise settles it.** The
  writing pack routes all six events through `tc-hook`, which checks the off
  switch. Its handlers of `SessionStart` and `SubagentStart` also call
  `log_start`. A mechanical conversion therefore
  has a `run` handler on each of the six events. Claude Code and Codex carry
  all six. Gemini CLI carries no `run` on `session-start` or
  `delegate-start`, and no `delegate-reply`. An earlier owner decision
  refuses such a handler, and the owner's later decision makes a capable
  harness route the remedy. So a kind that applies the writing rules routes
  to Claude Code or Codex. The remedy no longer offers `available`, because
  the owner said that it is not equivalent.
- **F4 is a real issue.** `inherited_developer_instructions` prefers
  `multi_agent_v2.subagent_developer_instructions`, and a role override can
  replace `developer_instructions`. Codex has a `SubagentStart` hook that
  adds context, so Codex now receives Ravel's own `SubagentStart` hook with
  the short preamble, as Claude Code does. Gemini CLI omits extension context
  for an agent with `includeExtensionContext: false`. The built-in
  extraction agent of the experimental auto memory is one. Gemini CLI has no
  delegate hook, so that path is a named gap.
- **F5 is a real issue.** Codex reads `features.hooks`, which is stable and on
  by default. Gemini CLI creates its hook system only when `enableHooks` holds,
  which is true by default, and it honours disabled hook names. Ravel reads
  no harness settings, and it must not override the owner's choice. The spec
  therefore names the disabled state as a precondition of full support, with
  its consequence and remedy, and inspection shows it.
- **F6 is a real risk.** The research recorded the documented listing budget
  of 1% of the context window, unmeasured on 2.1.322. The integration keeps
  the agreed session plugins. The Claude Code system file tells the agent to
  read the catalogue in the delivery record when the listing shows a skill
  without its description. A gap row and the Claude Code trial cover the
  budget.
- **F7 is a real issue.** `SessionStartSource` has `Clear` and `Fork`, and
  session initialisation reports both. Codex reports a new
  delegate as `SubagentStart` instead. The spec maps `clear` to `session-start`, gives a
  native `fork` the source `resume`, and gives any other native value
  `null`.
- **F8 is a real issue.** The default skill directory section kept Rhai-only
  clauses without a scope, and the shared read-access paragraph linked the
  Lua preamble. The integration scopes each clause and gives the two
  preambles distinct headings.
- **One more clause in the shared section needed a scope.** The read-access
  paragraph tells the configuration script to build sandbox access from
  `request.skills`, which a Lua request lacks. Under Lua, the script cannot
  name the snapshot roots, because capture follows the evaluation. The
  review did not raise this, and a mechanism would be new design. The spec
  now scopes the clause and states the open question. Each adapter trial
  reads an available skill outside the working directory, and the adapter
  leaf repairs or names a failure.
- **The owner's narrowed promise reaches every artifact.** The spec gains
  the section "Full skill support" with the route table and the API-service
  fragment. The native-channel record holds the decision and its rejected
  options. The glossary gains **Full skill support** and **Model service**.
  The view, the node brief, the root brief and the live leaves `k24` to
  `k28` state the same boundary. The root brief changes because the owner
  accepted the narrowing during `skill-delivery-contract-k47`.
- **The API-service route is concrete but untried.** A second Claude Code
  entry names a wrapper that sets `ANTHROPIC_API_KEY`. The current Claude
  Code documentation puts an approved key before the subscription sign-in.
  The owner has not named an intended service, so the spec records the two
  questions that only a real trial answers.
- **Verification was source and document checks only.** The checker passes
  each changed document. Ravel's `ste.sh` flags only the earlier term
  "Deciding model". 185 local links resolve, and a planted broken anchor
  fails. The manifest parses, and the channel view renders. No test, build,
  simulated case or real trial ran, because no Lua delivery code exists. The
  adapter leaves keep the simulated cases and the real trials.
- **No further review round and no producer step.** Each repair applies a
  finding inside the agreed design, and the owner decided the support
  boundary. No substantial redesign remains. The one open question, read
  access under Lua, goes to the adapter trials, which repair the adapter or
  name the gap. The node keeps its live leaves `k23` to `k28`, so it stays
  open.
