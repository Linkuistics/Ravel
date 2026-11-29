# screen-harness-k121

**Integrates:** screen-harness-k120


## Goal

Triage the findings of `screen-harness-k120` and repair the runner where they
meet the acceptance and material-risk bar. This step unblocks the regression
screen before it spends subscription usage.



## Context

- Read the findings from the commit that names `screen-harness-k120`.
- The reviewed implementation is commit `5ebea4b91c21067cc6955014586f943900698754`,
  from `screen-harness-k64`.
- The producer's `Done when` and the running log of `review-method-k29`,
  questions 1, 3, 4 and 6, remain the contract.
- The runner, its fake test and its instructions live in
  `skills/scripts/regression-screen/`. The root `Taskfile.yml` owns their tasks.

## Done when

- Each finding has a source-backed classification against the agreed bar.
- The valid findings are repaired, with checks that exercise the failing
  conditions. The runner's existing fake-harness task and relevant checks pass.
- The frozen `screen.py`, tasks and `manifest.json` remain unchanged. Any
  acceptance question that needs the owner's decision stays explicit.
- No real model session is started by this integration.

## Notes

This leaf owns the fixes and their verification. Its review's findings are
in the review commit, rather than repeated in this body. The work stays a
flat sibling in the corpus-review node, immediately after the review, so no
cleanup can move its evidence before triage. It directly serves the root
brief's regression-screen condition.
