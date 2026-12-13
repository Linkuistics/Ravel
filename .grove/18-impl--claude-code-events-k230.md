# claude-code-events-k230

## Goal

Prove that Claude Code carries the full writing rules, including
`after-write`, under the shared harness contract.

## Context

The launcher's skill discovery evidence records the real block trial
of `block-trials-k133`. The fixtures of `claude-code-trial.sh` exercise
six event names. The pack check includes `after-write` with constructed
input. A constructed input cannot establish that a real write runs it.

## Done when

- Add a controlled write in a temporary project to the opt-in trial.
  Check its path, handler and context, including what happens to the
  original tool result. Exercise the trial against its fake with a
  missing or wrong event that makes the check fail.
- Compare the existing evidence against `harness-contract-k221`. Cover
  any remaining gaps in compaction, delegation, available resources,
  all seven events and both blocks. Reuse evidence that still applies.
- Apply the trial cases of `harness-contract-k232`. Check decision
  permissions, context across turns, steering during correction and
  queued input. Check the parent after a late or cancelled child.
  Check reads outside the project. Separate evidence of receipt,
  model, effort and account. Report missing observations as unproved.
- With the owner's approval for usage, run the real checks in an
  isolated home. Record the program version, model and outcomes beside
  the earlier evidence. Repair failures and repeat the affected checks.

## Notes

Separate delivery to the model from the words it chooses. Keep the
report private. A simulated pass leaves the real question open.
