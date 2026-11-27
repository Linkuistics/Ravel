# configuration-contract-k36

**Reviews:** configuration-contract-k19

## Goal

Try to break the Lua configuration contract before `lua-routing-k20` builds
on it. Report findings, not fixes.

## Context

The artifact is the commit of `configuration-contract-k19`:

- The specs `launcher/docs/specs/lua-configuration.md`,
  `launcher/docs/specs/configuration-evaluation.md` and
  `launcher/docs/specs/rhai-configuration.md`.
- The decision records `the-configuration-script-uses-lua`,
  `ravel-builds-the-command-line-of-a-supported-harness`,
  `configuration-evaluation-precedes-the-launch` and
  `a-configuration-script-asks-a-model-through-a-harness-run`.
- The glossary `launcher/CONTEXT.md` and the views in
  `launcher/docs/design/lua-configuration/`.

The contract that the artifact must meet is the `Done when` list of
`configuration-contract-k19`. The evidence is the survey
`launcher/docs/research/lua-runtime-a.md`, the harness survey
`launcher/docs/research/harness-delivery.md` and the code of Ravel 2.0.0 under
`launcher/crates/ravel/`. The owner's decisions are in the running logs of
`configuration-contract-k19`, `configuration-experience-k7` and `plan-k1`.

## Done when

Each question below has a finding or an explicit "no finding", with the
evidence for it.

- Can `mlua` 0.12.3 with Lua 5.5.1 implement each rule as the spec states it?
  The rules include the records, the check on undefined globals, the field
  paths and line numbers, and the marks on empty tables. They also include the
  exit of the worker from inside the instruction hook.
- Does any path let a Lua script continue after a breach of the instruction or
  heap bound? Consider coroutines, `__close`, `__gc` and errors inside the hook.
- Does the reserve of `ravel.decide` keep its fallback reachable? Test it
  against the kill-grace of the runner and the composition of the deadlines.
- Are the adapter forms right for Claude Code 2.1.322, Codex 0.172.0 and Gemini
  CLI 0.71.1? Check the `--` before a prompt and the TOML string of the Codex
  effort. Check also how Gemini CLI appends `--prompt` to standard input.
- Can a later major remove Rhai by deleting its module and changing only the
  registry entry? List every other place that names Rhai today. Mark each
  place that the contract leaves out.
- Does any sentence of the three specs change the 2.0.0 behaviour of a Rhai
  script? Are any rules stated twice, or does any link or anchor dangle?
- Can a Lua configuration route every kind that a Rhai configuration can
  route? The Lua request has no `prompt`, and `ravel.prompt` stands for one
  whole argument.
- Can the skill contract add its selection fields without a change to the
  meaning of a field of contract 1?

## Notes

- Read the artifact before the running log of `configuration-contract-k19`.
  The log records the producer's framing.
- Never publish the owner's configuration or secrets. The translated mock-ups
  of `configuration-experience-k7` stay outside the repository.

## Decisions (running log)

- **The review has actionable findings.** The findings and the answers to all
  eight review questions are in
  `launcher/docs/design/lua-configuration/review-findings.md`, with the Rhai
  reference inventory beside it. They are anchored to the producer's commit.
  This session changes no implementation, test, spec or decision record.
- **The graph was unavailable.** Indexing refused because a pre-coordination
  or unverified CBM generation was active. Direct source reads and bounded
  searches supplied the evidence; the review makes no graph-coverage claim.
- **Integration precedes implementation.** The flat sibling
  `configuration-contract-k37` follows this review immediately, before
  `lua-routing-k20`. It reads this review's commit and triages the findings;
  its body does not turn the finding list into its charter.
