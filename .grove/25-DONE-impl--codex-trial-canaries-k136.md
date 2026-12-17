# codex-trial-canaries-k136

## Goal

Make the two canary checks of the Codex trial measure the delivery again.
Run the repaired four-launch trial with the owner's sign-in.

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
- Each original check inferred delivery from a quotation by the model. Lesson
  L126 of `launcher/docs/documentation-lessons.md` asks a passing check to
  state what its evidence isolates.
- The Claude Code trial uses the same canaries in
  `launcher/scripts/claude-code-trial.sh`. Its real run on 2026-12-05 passed.
- The fixtures in `launcher/scripts/codex-trial.sh` declare six of the
  seven events. The pack check constructs an `after-write` payload. It
  cannot establish what a real Codex write sends.

## Done when

- Each check grades recorded developer input and reports the model's
  quotation separately. State the limits of each observation.
- The test of the Codex trial against its fake Codex passes in the launcher's
  `check`. A fault fails each changed check.
- Compare the trial with the shared contract. The root brief assigns
  the remaining real cases to the direct Codex trials.
- A real Codex run passes every check, or each remaining failure has a
  recorded cause that is not Ravel's. The evidence document summarises it.
  An external cause cannot close a gap in the agreed behaviour. Bring
  that gap to the owner before changing the standard.

## Notes

- A real trial spends subscription usage. Ask the owner before the run.
- Keep the agreed acceptance of sender evidence in the root brief.

## Decisions (running log)

**Separate evidence by thread.** The existing checks read the first
parent answer and the auditor's answer. The hook notification records
production of the context. Neither answer nor notification identifies
the input. Check developer input in the sandbox rollouts by thread ID
before the first model action. Require the auditor's preamble, the
delivery path and its marker together. Keep the quotation observations
and the independent checks of the applied rule. A rollout cannot prove
which channel prompted a read or what the service received.

**Split by mechanism.** This session repairs the two checks and tests
them against the fake. The current wrapper fixes the sandbox to
read-only and drives each turn to completion before taking more input.
It cannot exercise a successful write, a decision through ask.args,
steering or cancellation. Keep those cases as flat siblings under
the same direct trial contract, before packaging. The root owns the
combined real verdict. The earlier approval covered only 5 December.

**Owner's choices on 17 December 2026.** The owner answered
"Grade recorded delivery and report quotations separately" and
"Approve one four-launch Codex trial". Use the existing ChatGPT
subscription, the default model and medium effort, with two delegates,
compaction, resume, fork and the block probe. Use no API keys.
Keep the reports private outside the repository. No retry or other
trial has approval.

**Live evidence and a grading error.** The approved four launches
completed with Codex 0.172.0 and the default gpt-6.3-astra at medium.
That exhausts the approval. Sixteen checks passed. Both canary checks
failed despite quotations. The rollouts begin with an additional_tools
entry and the delegates inherit parent messages, including earlier
assistant output. Match the first parent turn from the client and each
delegate turn from its own SubagentStart. Recheck the saved rollouts
offline and keep both results. No second live trial.

**Offline replay.** I copied the private report and ran the corrected
input extraction and grading sections with the recorded settings.
The same runs and check IDs produced 18 passes. Only the two canary
statuses changed. The two delegate seal checks also gained the turn
IDs in their observations. The original report remains intact.

**Controls.** Six changes to separate copies of the saved evidence
each failed only the intended check. They removed a marker or the
record path, changed the role to user or moved the auditor's marker
to the inherited turn. The [trial record](../launcher/docs/skill-discovery-design-evidence.md#codex-canary-trial)
keeps these controls apart from the live observations.

## Verification

The launcher's `mise exec -- task check` passed. The build without
Rhai passed 540 tests and skipped 30. The workspace passed 944 and
skipped 49. The updated fake reproduced the original grader error
before the turn fix. It passed in the final check. I interrupted an
earlier suite when the scripts changed and discarded that run.

SHA-256 matched before and after the final check for the launcher
scripts, crates, Cargo manifest and lockfile, nextest configuration,
toolchain, Taskfile, root and launcher mise pins and communication
plugin files. The original live trial and offline replay each had
stable inputs. The prose checker found no hard errors in the added
trial sections, root conditions and follow-up tasks. It flagged
the five required task titles as possible coded references.

This repair measures the existing contract. It changes no adapter
decision. The root retains the full direct Codex acceptance before
packaging. The private report and the regrade remain outside the
repository.
