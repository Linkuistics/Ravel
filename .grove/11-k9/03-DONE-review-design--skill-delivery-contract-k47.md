# skill-delivery-contract-k47

**Reviews:** skill-contract-k22, skill-delivery-contract-k46

## Goal

Try to break the whole skill design of Ravel 2.x before `skill-sources-k23`
builds on it. The design has two slices: the skill form, identifiers and
selection, then delivery and inspection. Report findings, not fixes.

## Context

The artifact is the commits of `skill-contract-k22` and
`skill-delivery-contract-k46`:

- The spec `launcher/docs/specs/skill-discovery.md`, and the parts of
  `launcher/docs/specs/lua-configuration.md` and
  `launcher/docs/specs/configuration-evaluation.md` that name skills,
  markers or the routing notice.
- The decision records `a-skill-has-one-form`,
  `every-skill-identifier-has-a-namespace`,
  `installed-skill-sources-are-the-default`,
  `skill-sources-are-local-directories`,
  `the-configuration-script-selects-skills`,
  `a-supported-harness-receives-skills-through-its-own-channels`,
  `skill-resources-outlive-sessions` and
  `ravel-builds-the-command-line-of-a-supported-harness`.
- The glossary `launcher/CONTEXT.md` and the views in
  `launcher/docs/design/skill-discovery/`.

The contract that the artifact must meet is the `Done when` list of each
producer and of the node brief `_skill-delivery.md`. The evidence is the
survey `launcher/docs/research/harness-delivery.md`, its two vendor surveys,
`launcher/docs/skill-discovery-design-evidence.md` and the code of Ravel 2.0.0
under `launcher/crates/ravel/`.

## Done when

Each question below has a finding or an explicit "no finding", with the
evidence for it.

- Can each adapter build its channels as the spec states? Check Claude Code
  2.1.322, Codex 0.172.0 and Gemini CLI 0.71.1 against their sources or
  documentation. Check `--plugin-dir`, `--settings` with inline JSON,
  `-c developer_instructions`, `-c hooks.EVENT` and `-c hooks.state`. Check
  `GEMINI_CLI_HOME` over a home of links.
- Does the Codex trust hash match what Codex computes for a declaration that
  arrives through `-c`? Can a hook run twice, or not at all, on any harness?
- Does each row of the hook table and of the hook-object table match the
  native events and payload names of each harness? Does any row hide a
  native event that cannot carry the form event?
- `pack-form-k28` requires the hooks of the writing rules to run on each
  supported harness. Map those hooks, in the four merged packs, onto the
  hook table. Does any of them refuse as `skill_hook_unsupported` on a
  supported harness?
- Do the bounds hold together? Compare the bound of one skill file, of the
  delivery record and of one argument on Linux and macOS. Find a realistic
  selection that passes one bound and breaks another.
- Can any channel carry the body of an available skill, or a caller byte, to
  a place that the spec says never holds it? Places include the record, the
  routing notice, the logs and the output of `inspect-config`.
- Can `inspect-config` show the skill selection and the limitations of a kind
  whose route comes from a function, without a call to that function?
- After compaction, in a fresh context and in a delegate, does the agent on
  each harness still receive the unconditional skills and the triggers? Name
  each path where it does not and where the spec names no gap.
- Does any sentence of the design change the 2.0.0 behaviour of a Rhai
  configuration? Is any rule stated twice, or does any link or anchor
  dangle?
- Do the two slices contradict each other, or the glossary? Does a Grove
  22.14.0 prompt need a change to work under the bare-name map?

## Notes

- Read the artifact before the running logs of the two producers. The logs
  record the producers' framing.
- The owner agreed each slice. A finding can still challenge an agreed rule.
  Name the rule, the evidence and the cost, so that the integration can take
  the finding to the owner.
- Do not sign in to a harness, and do not change a harness home. The real
  trials belong to the adapter leaves and to `gemini-cli-trial`.
- Never publish the owner's configuration or secrets. The translated
  mock-ups of `configuration-experience-k7` stay outside the repository.

## Decisions (running log)

- The review uses the committed artifact before the producers' running logs.
  It reads the sources of Codex `rust-v0.172.0` and Gemini CLI `v0.71.1`, the
  recorded Claude Code 2.1.322 observations and current vendor documentation.
  It runs no test, build, lint, format or authenticated harness command, and
  changes no harness home.
- Graph indexing refused because an unverified CBM generation is active.
  Direct source inspection supplies the evidence instead. No graph coverage
  or exhaustive graph result is claimed.
- Eight findings meet the material-risk threshold. They are recorded in
  `launcher/docs/skill-delivery-design-review.md`, with an answer to every
  question of this task. The integration must reconcile the writing-hook
  requirement with the agreed refusal on Gemini CLI; this review changes
  neither requirement nor design.
- Static inspection cannot know the result of an arbitrary route function.
  The specified conditional defaults are an explicit trade-off, and the
  evaluated preview owns the actual route. Crossing an argument bound after
  passing a file or record bound is also explicitly refused, not a missing
  refusal in the design.
- The owner added a required outcome during the review: “I see that our
  generic harness support doesn't handle hooks at all, which makes e.g. the
  writing skills, which are unconditional, unusable. Alternatively the generic
  harness is unusable. We need a solution to this.” The owner then proposed
  using API services through harnesses that provide hooks. Asked whether full
  support should require a hook-capable harness while arbitrary-command
  launches retain explicit limits, the owner answered “Yes—narrow the
  full-support promise”. The durable review records this settled boundary.
  A generic hook bridge is not required. The integration must align the
  design with this direction without demoting the unconditional writing skill.
- The eight material findings earn one integration leaf immediately before
  `skill-sources-k23`, so implementation does not move the reviewed artifact
  before triage. The new leaf also carries the owner's settled support boundary.
