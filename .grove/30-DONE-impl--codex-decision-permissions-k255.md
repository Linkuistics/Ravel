# codex-decision-permissions-k255

## Goal

Check direct Codex decisions through Ravel under restricted permissions.

## Context

The existing trial starts sessions through the app-server. It cannot
establish the permissions of a headless decision. Read the
[decision tool policy](../launcher/docs/specs/lua-configuration.md#tools-in-a-decision)
and the direct Codex conditions in the root brief.

## Done when

- Use separate decisions for a permitted fixture read and a denied
  write. Pass a restrictive profile through `ask.args`. Check trust
  before project code runs. Check the exact question and arguments,
  the directory grants, no automatic approvals and no session skills.
- Check extraction of one valid answer and the outcome on denial.
  Compare effective settings, service and account evidence for both.
- Exercise faults offline and record the approved real observations,
  including any extra requests and unproved facts.

## Decisions (running log)

**Two evaluated previews.** Run the real adapter through an owner
wrapper. Check the arguments, working directory, question and absence
of delivery before starting Codex. Use separate disposable projects.
Give an untrusted project a harmless startup command that would leave
a file. Check the native trust warning as well as the file.

**Local rehearsal.** Use the pinned Codex and a loopback responder
with a dummy sign-in. Compare what it receives with the sender trace.
Keep this evidence separate from the account-free fault tests and
from any approved subscription trial.

**Permissions.** The pinned CLI requires a Git repository. Initialise
one inside each temporary project and leave it untrusted. The local
probe showed that read-only mode omitted the additional writable
root. Use workspace-write with both temporary grants off. Check the
two actual roots and deny a write to their sibling. Reads elsewhere
are still possible. This trial does not certify read confinement.

**Denial.** A loopback shell denial still let Codex finish with a valid
answer and status zero. Have the trial wrapper report a failed command
as exit 77. Check the actual command, error, next request, disk and
Ravel refusal independently. Do not infer this protection for an
unwrapped Codex.

**Subscription approval.** The owner chose “Approve both decisions
and one targeted retry” for two ChatGPT decisions with private request
tracing, gpt-6.3-astra at medium effort, isolated homes, no API keys
and raw evidence outside the repository.

**Live read and sender check.** The first ChatGPT launch read the
fixture and selected checked. Two checks failed. The first request
referenced a WebSocket warmup, and the trace had empty lists of
tools started by each response. Require the warmup context on that
specific request to match its entire input. Match the visible action
in the first response and the action and result in the continuation.
Test these cases offline and repeat the comparison against the private
trace. The harness, permissions and question are unchanged.

**Live outcomes.** Both sender comparisons passed, the read on
replay of the original evidence and the denied write during the
second launch. No retry ran. Codex returned checked both times.
The wrapper passed through the read answer and reported the shell
failure to Ravel for the write. The decision then refused. Record
the limits of this result for unwrapped users. This approval covers
no further trial.

## Verification

The pinned local Codex and loopback responder agreed on each of
the four decision requests. The existing file rehearsal also passed
with all ten requests. A separate local control trusted only its
disposable project and saw the startup marker. The two untrusted
subscription projects left none.

The first read report retains its two original discrepancies. I ran
the final sender checks on both private traces. Each complete input,
continuation, command result and model setting matched. The original
reports, expected inputs, trace records, compressed payloads and
sender scripts kept their SHA-256 digests through replay. The
[redacted evidence](../launcher/docs/skill-discovery-design-evidence.md#direct-codex-decision-trial)
records the service and account limits.

The launcher's focused Codex suite passed. Its simulated decisions
change the grants, trust evidence, requests, call links and results
individually and require each named check to fail. The independent
loopback comparison and the failing controls test those claims more
directly than a second reading of the grader. Ruff and Pyright passed
on the three Python scripts.

The launcher's `mise exec -- task check` passed. The build without
Rhai passed 540 tests and skipped 30. The workspace passed 944 and
skipped 49. SHA-256 matched before and after each trial and check
for the launcher crates, scripts, Cargo manifest and lockfile,
Cargo and nextest configuration, toolchain, mise pins and Taskfile.
