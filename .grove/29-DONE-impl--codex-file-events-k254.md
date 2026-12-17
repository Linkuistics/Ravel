# codex-file-events-k254

## Goal

Prove that real Codex edits reach the shipped writing checker and
preserve the tool result.

## Context

The existing Codex trial selects read-only access and synthetic rules.
The pack test constructs the event. Neither exercises a successful
patch. See the direct Codex conditions in the root brief and the
[Claude file trial](../launcher/docs/skill-discovery-design-evidence.md#direct-claude-code-file-trial)
for the checker's temporary directory exclusions.

## Done when

- Add a disposable writable project and apply the communication pack
  alongside a probe. Check a successful patch, its destination paths,
  moves and multiple files. Toggle the writing switch between edits.
  Require the expected findings and no false event on a failed edit.
- Compare native input and portable events. Check the context and
  original result on the next request, after a tool and on a new turn.
  Use fresh markers. Check a denied write outside the grant.
- Run the offline faults and approved live cases. Record results and
  outstanding gaps under the root conditions. The history trial owns
  compaction while a write is pending.

## Decisions (running log)

**One opt-in file session.** Keep the four existing launches unchanged.
Use the same app-server client and a separate writable project under
`/var/tmp`. Compare the native patch and its destinations with the
probe, the files and the writing checker's output. Follow both edits
through a read and another turn. Keep the failed edit separate from
the attempt outside the project.

**Sender evidence.** Use the pinned program's local rollout trace and
its own reducer. Check the outgoing history, including continuations.
A local transcript alone cannot establish this. Keep the trace private
and require separate approval for a subscription run.

**Code mode.** In a rehearsal with a loopback service and an empty
sign-in file, the pinned Codex ran a patch inside a JavaScript call.
The patch had its own ID. The model received the enclosing call's
result. Match the two through the trace's code cell.

Check the file contents, native input and reported result separately from the model's
reply. Use a missing source for the failed edit and a private sibling
for the denied write.

**Independent control.** Keep a separate opt-in rehearsal with the real
pinned Codex, a loopback responder and an empty sign-in file. It can
compare the sender's trace with the requests that the responder read.
This tests the timing claim more directly than a second reading of
the grader. Keep the ordinary fault tests account-free and independent
of the installed Codex. A rehearsal cannot establish subscription use.

**Direct patch failure.** The local control also tried direct tool
calls. A failed direct patch has an error string in the trace. The
enclosing call of a failed nested patch has a response item instead.

Reading both as response items lost the direct error. Keep the
original call ID with a direct error and test both forms. This concerns
the grader only. The evidence showed no extra handler call.

**Subscription approval.** The owner replied "yes" to one live Codex
file trial with the ChatGPT subscription, private request tracing
and one targeted retry if needed. Use the prior model at medium effort,
the isolated home and no API keys. Keep all raw evidence private.

## Verification

The launcher's `mise exec -- task check` passed. The build without
Rhai passed 540 tests and skipped 30. The workspace passed 944 and
skipped 49. After that run I applied the separate direct-error fix
to the grader and its test. I repeated the affected Codex tests.

The final `harness:trial:codex:test` passed. All twelve checks passed
on the final `harness:trial:codex:write:local` and on the separate
direct-call control. The loopback responder received the ten recorded
requests in order. Ruff and Pyright passed on the three new scripts.

Before and after each set of checks, SHA-256 matched for the launcher
crates, scripts, Cargo files, toolchain, test configuration, Taskfile,
mise pins and communication plugin. The final set also covered the
private direct-call responder. The [evidence](../launcher/docs/skill-discovery-design-evidence.md#direct-codex-file-trial)
separates these controls from the subscription trial.

The earlier four-launch approval covered only the canary trial.
I used no subscription for the offline checks above.

**Live result.** All twelve checks passed on the first launch.
Codex 0.172.0 reported ChatGPT Pro. The ten recorded calls used
`gpt-6.3-astra` at medium effort. I matched the two fresh markers
to the next outgoing requests and checked each subsequent link to
the preceding response. The [subscription evidence](../launcher/docs/skill-discovery-design-evidence.md#chatgpt-subscription)
records the outcomes and the limits of the usage reports.

The same launcher and plugin inputs had matching SHA-256 digests
before and after the live trial. The temporary home, project and
delivery record were gone. No retry ran. This approval covers no
later trial. The history trial keeps the pending write case.
