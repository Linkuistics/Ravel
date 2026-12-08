# core-rules-move-k164

**Integrates:** core-rules-move-k163

## Goal

Triage the findings of `core-rules-move-k163` against the owner's agreed
design, and apply the findings that meet the acceptance or material-risk
threshold. Leave the design ready for the conversion and cleanup leaves.

## Context

- Read the findings from the commit that names `core-rules-move-k163`.
  This task's body does not restate them.
- The reviewed producer is `core-rules-move-k94`, commit `90450767`.
- That producer's running log holds the owner's decisions and restatement.
  Its design artifacts are `docs/adr/skills-are-layered-by-subject.md`,
  `docs/adr/project-data-has-one-naming-grammar.md` and the reworked
  dependency and placement records under `looper/docs/adr/`.
- The brief chain and `review-method-k29`, question 10 and its follow-up,
  state the acceptance contract.

## Done when

- Each finding is verified against its source and classified as an unclear
  contract, a valid issue, a visible trade-off or noise for want of context.
- The accepted findings are applied to the design and its downstream task
  notes. The records form a coherent current design, and their citations
  agree with it.
- Any remaining work has an explicit owner. Substantial redesign follows
  the integration procedure instead of being applied without review.

## Notes

This is design integration. The later application leaf owns the production
rule move, the rename and the conformance runner changes. Keep the owner's
agreed outcome and the scope of the conversion and cleanup leaves explicit.
