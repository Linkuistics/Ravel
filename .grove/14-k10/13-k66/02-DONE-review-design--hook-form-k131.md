# hook-form-k131

**Reviews:** hook-form-k80

## Goal

Read the design of `hook-form-k80` adversarially, and report findings. The
design changes the skill form of the launcher so that a hook can act before a
question dialog and can block. The owner required this review before the
implementation.

## Context

The artifact is the commit that names `hook-form-k80`. Read these files of
that commit against their parent:

- `launcher/docs/specs/skill-discovery.md`, mainly the sections "Hooks",
  "Blocks", "The question event", "The texts of a turn", "Hooks on each
  harness", "Gaps of each harness", the inspection sections, the test cases
  and "Out of scope".
- `launcher/docs/adr/a-skill-has-one-form.md` and
  `launcher/docs/adr/a-supported-harness-receives-skills-through-its-own-channels.md`.
- The terms "Skill hook", "Turn" and "Block" in `launcher/CONTEXT.md`.
- The "Hook form record" in `launcher/docs/skill-discovery-design-evidence.md`.
- The views in `launcher/docs/design/skill-discovery/`. Run
  `task docs:skills` in `launcher/` to serve them.

The contract that the design must meet:

- The goal and the done criteria of `hook-form-k80` and of the node brief
  `_hook-checks.md`.
- The decisions of questions 7, 8, 9 and 12 in the running log of
  `writing-decisions-k78`. They decide what the two checks read and do.
- The running log of `hook-form-k80`, with the owner's decisions and
  restatement.
- The earlier hook contract, which the owner settled on 2026-11-27 and
  2026-11-28. It has one form for every harness. A handler that the route
  cannot carry refuses the session. Full skill support needs a capable
  harness route.

## Done when

- The review reports findings, each against the contract above, with its
  evidence and its weight against the acceptance threshold of the
  integration.
- It cuts an integration only when a finding is worth acting on.

## Notes

The producer has these specific doubts. Test each one, and look for defects
beyond them.

- The limit of one block on Gemini CLI rests on an inference from source.
  After a block, Ravel recognises its own line in the `prompt` of a retry
  that called a tool. Does the evidence support that?
- `texts` comes from three transcript formats. Are the rules for the first
  entry of a turn exact on each harness, also after a block and when the
  Claude Code transcript lags?
- The question tool exists only in some modes: Plan mode on Codex, and the
  interactive mode on Claude Code and Gemini CLI. Is the gap enough, or does
  the design leave the question check without effect where it matters?
- A failing handler blocks nothing. Does that conflict with the owner's rule
  of 2026-11-28 that no hook goes missing in silence?
- The design adds no metadata key that marks a handler that can block. Does
  that weaken the static refusal on a later harness that carries an event but
  not its block?
- `afterBlock` follows `stop_hook_active`, so a stop hook of the owner outside
  Ravel can use up the one block. Is that acceptable for the writing checks?
- Ravel puts a line of its own before each block message. Does that line
  serve the model, and is it a sound key for recognition?
- Are the two decision records still a minimum coherent set, or does the
  block need a record of its own?
- Are the test cases at the right seam, and do they cover each decision of
  the writing sitting that the form must carry?

## Decisions (running log)

**The Gemini retry needs repair.** Reading the pinned Gemini CLI source
shows that a stop-hook retry retains the first request in its hook state.
The payload therefore keeps the human's prompt, including when the retry
calls a tool and loses its retry flag. This contradicts the proposed rule
for the one-block limit and for the texts after a block. The review records
this as a material finding against the agreed hook contract.

**The native declarations need reconciliation.** The adapter sections still
say that only the post-tool event has a matcher. The Gemini section also
allows a question-only skill to produce no native hook. These statements
conflict with the new event table and acceptance cases. The review records
one finding covering these related omissions.

**The findings earn an integration.** Both findings directly affect the
hook contract that the adapter implementation consumes. A sibling integration
will triage them before that implementation. The review adds no second
review round and changes no production code, test code or agreed design.

The findings are in the section "Hook form design review" of
`launcher/docs/skill-discovery-design-evidence.md`. The integration is
`hook-form-k132`, placed before `hook-form-adapters-k81`.
