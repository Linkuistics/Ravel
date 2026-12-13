# opencode-trial-events-k239

## Goal

Extend the isolated launch and decision trial of opencode-trial-driver-k235
to exercise the skill delivery cases and both blocks before opencode-trial-k229.

## Context

Use the same Taskfile commands, private login, redacted report and account
checks. Read the Lua harness trials in launcher/docs/specs/skill-discovery.md,
the parent brief and opencode-trial-k229. The offline adapter tests in
launcher/crates/ravel/tests/opencode_adapter.rs exercise the generated package.
The trial needs observations from Mini, the model sender and the operator.

## Done when

Exercise every delivery row and both blocks in the Lua trial table with
the same selection across services. Include the writing switch, record,
available resource, permissions, successful and failed writes, startup,
resume, clear, compaction, two delegates, late and cancelled work, steering
and queued input. Check all seven handler events and retained context,
the question before display, the retry and answer, one correction through
a tool and a reset on the next turn. Check trust and effective plugin and
permission merge. Distinguish injection, receipt and model action.
Keep an unobservable fact unproved. Include the separate Claude Code
receipt and secondary request checks where observations are available.

For each check, make a corresponding fault fail in the offline trial.
Run the launcher checks without an account. Give opencode-trial-k229 the
complete command, operator steps and outstanding observations. Real
usage remains with that leaf.

## Decisions (running log)

Keep the two no-skill Mini controls and the two decisions. Add one
interactive route with the communication pack, an applied probe and
two available guides. Compare the probe's event stream with the real
writing log in the disposable home. Keep the sender, terminal and
model actions separate in the operator report. Only the account trial
can supply those observations. No transcript leaves the home.

Use actual hook dispatch in the substitute, including the switch on
the second prompt and its removal on the third. Break the captured
stream by deletion, duplication and payload changes. Test sender
evidence independently of the event stream. Executable faults test
these decisions directly. Only a trace on the approved connection can
settle receipt at the sender, so a separate code review cannot settle it.

Compare ordered marker suffixes in sender samples with the private
journal. The operator enters the samples from the trace, including
duplicates. The report keeps only the match result. The separate
confirmation of injection cannot supply these samples. Check the
project plugin refusal before login and leave a marker for the owner
plugin in the delivery run.

## Verification and limits

The offline trial ran the launcher and its hook command with the real
writing skill. The 39 route and account cases had the same results
by name in the focused run and the final check. The final checks also
rejected changes to the prepared prompt outside its nonce. They
rejected dropped and duplicated events, changed payloads, missing or
wrong sender samples, missing request stages, denied writes that
succeeded, plugin and cleanup faults and negative operator answers.
Ruff formatting and lint and strict Pyright passed on all four files.

With four threads the no-Rhai worker test
`worker_reap_admission_primary_reports_timeout_both` missed its one-second
startup deadline. It passed alone. The full launcher check passed with
`NEXTEST_TEST_THREADS=3 NEXTEST_RETRIES=1 mise exec -- task check`.
No retry appeared in the log. The build without Rhai passed 539 and
skipped 30. The default build passed 943 and skipped 49. Every test
that passed without Rhai also passed by name in the default build.
SHA-256 matched before and after both full attempts for 3,967 regular
files under launcher and the communication plugin, excluding target
and .ruff_cache. These included the scripts, fixtures and manifests.

macOS reported EPERM on some stop attempts. No affected OpenCode
simulation process group or delivery home remained after the check.
No real account ran. The model's action, sender receipt, Mini timing
and billing remain for opencode-trial-k229. Its notes link the procedure.
