# codex-trial-canaries-k136

## Goal

Make the two canary checks of the Codex trial measure the delivery again.
Cover the writing rules under the shared harness contract.
Then run the Codex trial with the owner's sign-in.

## Context

- The real run of `codex-block-trial-k134` on 2026-12-05 failed the checks
  `hook-context-reaches-model` and `delegate-preamble`. Its other 16 checks
  passed. The "Codex block trial record" of
  `launcher/docs/skill-discovery-design-evidence.md` holds the evidence.
- Each canary reached a developer message of the model. The parent replied
  that the canaries "are private hook values" and did not quote them. The
  delegate of the role `auditor` answered only `391`.
- `codex-trial-k52` passed both checks on 2026-11-28, with the same model
  `gpt-6.2-sol` and the effort `medium`. The model gave no summary of its
  reasoning.
- Each check measures the delivery through a quotation by the model. Lesson
  L126 of `launcher/docs/documentation-lessons.md` asks a passing check to
  state what its evidence isolates.
- The Claude Code trial uses the same canaries in
  `launcher/scripts/claude-code-trial.sh`. Its real run on 2026-12-05 passed.
- The fixtures in `launcher/scripts/codex-trial.sh` declare six of the
  seven events. The pack check constructs an `after-write` payload. It
  cannot establish what a real Codex write sends.

## Done when

- Each of the two checks separates two facts: the context reached the model,
  and the model used it. The report records both, and the check states which
  fact its status needs.
- The test of the Codex trial against its fake Codex passes in the launcher's
  `check`. A fault fails each changed check.
- A controlled write in a temporary project proves that `after-write`
  receives the right paths and that the model gets the context and tool
  result. Check the other events, both blocks, compaction, delegation and
  available resources against `harness-contract-k221`. Reuse valid evidence
  and cover any missing cases.
- Apply the trial cases of `harness-contract-k232`. Check decision
  permissions, context across turns, steering during correction and
  queued input. Check the parent after a late or cancelled child.
  Check reads outside the project. Separate evidence of receipt,
  model, effort and account. Report missing observations as unproved.
- A real Codex run passes every check, or each remaining failure has a
  recorded cause that is not Ravel's. The evidence document summarises it.
  An external cause cannot close a gap in the agreed behaviour. Bring
  that gap to the owner before changing the standard.

## Notes

- A real trial spends subscription usage. Ask the owner before the run.
- One candidate repair frames the canaries as test values that the task asks
  the model to repeat. Another reads the rollout for the delivery and keeps
  the quotation as a separate observation. The leaf chooses with the owner if
  the choice weakens what a check proves.
