# claude-acp-trial-k265

## Goal

Test how much of the direct Claude Code integration an ACP client
can replace without losing its existing controls.

## Context

Use the root ACP conditions, the preceding client trials and the
[direct Claude Code verdict](../launcher/docs/skill-discovery-design-evidence.md#direct-claude-code-verdict).
Check the [Claude Agent adapter](https://github.com/agentclientprotocol/claude-agent-acp)
and identify the actual SDK and executable. Compare with Claude
Code 2.1.322. An SDK or terminal change matters to the owner.

## Done when

- Use an isolated local service to exercise a real ACP session. Check
  question denial before display, answer delivery, reply correction,
  steering and late or cancelled delegates against direct evidence.
  Do not transfer exceptions for direct Claude Code to a different
  route. Establish any concrete obstacle to an account-free case.
- Compare compaction, pending write feedback and child instructions.
  Check decision permissions and account for the remaining rows,
  including inherited settings, isolation and cleanup.
- Show which effects rely on native hooks, client capabilities or
  SDK-specific behaviour. Record evidence of any authentication or
  interface change without using a subscription. Supply repeatable
  checks and the results to the delivery choice.

## Decisions (running log)

**Comparison boundary.** Use the verified macOS arm64 release of
claude-agent-acp 0.118.1. Check the direct executable override against
the default settings transport, then compare the bundled CLI with
the direct verdict. Use the shared ACP client, probe and writing
rules. Keep local provider requests, native hook events and client
updates separate. Use only synthetic answers and disposable homes.
Do not change a route, a release requirement or a service setting.

**Version control in the trial.** The default transport failed on
2.1.322 with unknown option `--initialize-fields=settings`. The
SDK's argument transports started that same executable. Exercise
both it and 2.1.347. Set the mode explicitly in the ACP configuration.
A permission mode in the metadata alone left auto selected in a
development run. Keep the decision profile separate and test the
inherited project hook with a positive control.

**Late work.** Hold a background request until the parent prompt
returns. Then either release it or cancel that specific child. Record
both the live follow-up and the native stops through close. The
steering trial uses the extension with idle fallback disabled. Test
injection against the receiver, and send the next input after the
result so that the client cannot cancel its own queued input.

**What the trial can establish.** In the fast 2.1.322 cancellation
the parent received a killed notification and its two Stop calls
reported Waiting and Returned. No portable reply ran. Add a paired
case with 600 ms before each parent response. It restored the check
in development. Report the ordered text arrays, including null and
stale entries, separately from the last answer and the spent flag.
Do not count a cancelled child as a successful one. For a client
that cannot clear in place, record the actual refusal.

**Decision control.** Reuse the question and allowed directory from
the direct decision driver. Test project startup with inherited
settings and with restricted SDK options. A valid answer after a
denied tool must remain distinguishable from a permitted decision.
The trial leaves the existing decision parser untouched.

**Reading the result.** A correct final word and spent allowance
can coexist with missing or stale ordered texts. Flag those arrays
as TEXT GAP and print them in full. Keep NO PARENT CHECK distinct.
A green task means the comparison ran and rejected damaged evidence.
It does not certify the route. The executable controls can remove
live follow-up, steering or correction while preserving the other
observations. They test the ordering claims more directly than a
second read. Leave the route decision to the delivery choice.

**Measured boundary.** Both final runs missed the 2.1.322 fast
cancellation check. The paced control restored it. The reported
lists differed between runs for the last correction after a late
child and after two foreground children. Both runs also showed
stale texts under steering on that version. All ordered lists
matched on 2.1.347. Both versions returned a prompt result before
child settlement. The remaining limits and login controls are in
the [comparison](../launcher/docs/skill-discovery-design-evidence.md#claude-agent-acp-comparison).
No subscription, route change, new exception or ADR follows.

**Verification.** The offline Claude task and Ruff checks passed.
The first launcher check stopped when the short control in
`a_pattern_that_never_yields_ends_at_the_deadline_and_the_worker_is_gone`
exceeded one second. It passed alone. With `NEXTEST_TEST_THREADS=3`,
`mise exec -- task check` passed 550 tests without Rhai and 954
workspace tests, with 30 and 49 skipped respectively. All 47 process
groups in the fixture stop warnings were absent afterwards.
