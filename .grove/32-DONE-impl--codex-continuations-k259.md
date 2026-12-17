# codex-continuations-k259

## Goal

Check parent context and file access after direct Codex changes its history.

## Context

Use the direct Codex conditions in the root brief. The canary trial
already drives the app-server through these transitions. The write
trial shows how to compare fresh markers with outgoing history.

## Done when

- Check startup, successful compaction, clear, resume and fork.
  Match preview and sender. Require fresh session context and the
  selection before work. Compare native fork with portable resume.
- Mark each input separately, including identical consecutive texts.
  Check the first eligible request, another tool and another turn.
  Require one prompt event per admitted input, none for a summary or
  a continuation, no replay of replaced results and no old history
  after clear. A failed summary must add no fresh session event.
- Have the parent read the delivery record, available skill and
  resource outside the project without help. Repeat after compaction.
  Check denied neighbours and writes. Only applied hooks may run.
- Exercise offline faults and record approved live results. Keep
  missing sender, access or service evidence explicit.

## Decisions (running log)

**Owner approval, 18 December 2026.** The owner answered “Approve
these three launches and private traces” for the ChatGPT subscription
with gpt-6.3-astra at medium effort, ten inputs and one summary.
Use an isolated home without API keys and keep raw traces private
outside the repository. Exercise the failed summary offline only.

**Trial layout.** Use one launch for startup, compaction and clear.
Resume the original thread in a second launch and fork it in a third.
Use two turns per stage, including identical consecutive inputs.
Check the sender against a local responder before account use.
The writing switch already has a separate parent trial. Use a short
applied probe and put an observable trap on the available skill.

**Repository reference.** The owner requested a committed skill for
adding a harness or provider. Keep it in the checkout's .agents/skills
so it guides maintainers through the trial procedure without adding a
release source. The initial retrieval exercise found no local guide
and missed hook, continuation and block checks.

**Compaction and access.** The local responder received the two
summary requests. The reduced trace contained only ordinary requests.
Compare each of those with HTTP, and check summary outcomes through
the client and the responder separately. The local summary kept the
two human texts and dropped the old hook entries. Check the fresh
event sequence independently of that summary prefix. Read the skill
at the exact catalogue path. Use a private mode-000 neighbour and a
new file beside the record in a read-only session.

**Live grading.** All three launches ran. The first grade stopped at
plain text from pwd. Code mode also masked the private trial seal in
both record results. Check the literal read against the file and
the enclosing result against the next request. Accept exact stdout
for a successful command or the structured result with the exact
seal masked. Check the remote summary separately. Its encrypted
result must match the next primary request. Regrade saved data only.
The three launches exhaust the approval.

## Verification

The [continuation trial](../launcher/docs/skill-discovery-design-evidence.md#direct-codex-parent-continuations)
matched 28 ordinary requests plus both local summary attempts.
The live regrade passed all 54 checks. Its 28 ordinary requests and
one summary named gpt-6.3-astra. Summary effort, service-side settings
and billing remain unproved. No raw evidence entered the checkout.

In a private copy I removed a due marker from each of the 28 histories,
one at a time. Each change failed the right turn and wire comparison.
Changes to the native fork, its portable mapping, applied identity,
resume target, compaction status and duplicate input's turn each failed
the corresponding check. The restored copy passed. This independent
HTTP comparison and these mutations test the temporal claims directly.

A second reader found the repo-local skill, distinguished a service
change from a harness change and named the hook, history, isolation
and billing checks the first reader missed. Static inspection with a
disposable local source found the expected identifier, description and
no invalid entries. The guide's ten relative links resolved.

The launcher's `task check` passed. The build without Rhai passed
540 tests with 30 skipped. The workspace passed 944 with 49 skipped.
All three shared hook cases passed. The local write and decision
trials matched their loopback requests. Ruff and Pyright passed.

The separate before and after hash comparison flagged the grader
and its test. I corrected both during the Rust run without Rhai,
before `scripts/check.sh` started. I repeated the source isolation
scan on the final files. From before the local continuation repeat
through the end of the workspace run, SHA-256 matched for the launcher
scripts, crates, Cargo manifest and lock, Cargo and nextest settings,
Taskfile, Rust toolchain, both mise files and the communication plugin.
