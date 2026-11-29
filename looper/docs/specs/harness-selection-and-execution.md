# Harness selection and execution — Grove caller contract

Grove launches independently installed Ravel through its public session CLI.
Grove owns its task tree, prompts, ending instructions, result meanings, teardown
and provider receipts. Ravel routes and supervises the selected process. Then it
returns the opaque argument that `ravel end-session RESULT` published.

This contract includes the skill-delivery adoption design. Grove admits Ravel
1.x from 1.1.0 and 2.x from 2.0.0, and it no longer provisions Codex skills.
Grove supports the native routes on 1.1 and on 2.0. It supports the directory
route on 2.0 through the lifecycle caller and the standalone caller.

The [delivery design](codex-skill-provisioning.md) owns the transition and its
[supported routes](codex-skill-provisioning.md#supported-routes). Process and
result contracts remain unchanged. Homebrew installs the skill sources, and
Ravel delivers them. Skill availability is not part of Grove's version
admission.

The [Ravel CLI](https://github.com/Linkuistics/Ravel/blob/v1.0.0/docs/session-cli.md),
[executable specification](https://github.com/Linkuistics/Ravel/blob/v1.1.0/docs/specs/session-execution.md),
[result transport](https://github.com/Linkuistics/Ravel/blob/v1.0.0/docs/session-channel.md)
and [authority boundaries](https://github.com/Linkuistics/Ravel/blob/v1.0.0/docs/authority.md)
own the executable behaviour. This document owns Grove's use of that interface.
The [visual views](../design/harness-selection-and-execution/README.md) show the
same caller boundary.

When Ravel delivers skills, it adds skill-directory paths and
loading instructions while preserving the caller's task and ending commands.
The agent locates skills. Neither executable resolves the skill Grove names.
Ravel interprets no result token. The
[integrated directory contract](../grove-skill-delivery-design-evidence.md#upstream-correction)
supplies the design input for caller adoption.

<a id="problem"></a>
## Ownership

The owner decides which command, model and effort performs a kind. Grove decides
which leaf needs work. The selection stays in personal policy. This makes the
router usable by independent callers and keeps model choices out of Grove
releases ([policy ownership](../adr/harness-selection-is-owned-by-policy.md)).

<a id="package-boundary"></a>
## Independent packages

| Owner | Contract |
|---|---|
| Grove | Selects one leaf, composes its mandate and holds launch admission. Runs Ravel as a job, captures its stdout result and interprets it after the reap. |
| Ravel | Adds configured skill-directory paths to the prompt on 2.0.0, evaluates the owner's configuration, supervises the selected process and isolates the enclosing ending context at launch. Returns a published argument after cleanup. |
| Owner policy | Constructs every selected command and its provider, model and effort labels, with any caller-specific routing or review rules. |
| Grove caller assets | Read the task and Creator conventions. Optionally wrap selection with caller-owned provider evidence through ordinary imports: TypeScript with `ravel/sdk` for 1.x, and Rhai modules by path for 2.x. |

Grove resolves the first executable regular `ravel` in an **absolute PATH
directory**. It canonicalises that path once and probes it with `--version`.
A relative or empty PATH entry adds no fallback to the current directory. Grove
never falls through to another installation.

Grove admits stable `ravel 1.x` from 1.1.0 and stable 2.x from 2.0.0. The
native route on 2.0 passes the same caller acceptance as 1.1, with the Rhai
assets. Grove refuses 1.0, prereleases, unknown majors such as 3.x, malformed
output and unsuccessful probes without trying another installation. The remedy
names both admitted majors with their configuration files, `policy.ts` and
`config.rhai`. It names the keg-only `ravel@2` prefix until promotion. It tells
the owner to put the matching `bin` directory first on the PATH of the
invocation, and it recommends no shared upgrade.

The probe decides admission only, and it selects no route. A launch on a
native route does not require Ravel 2.0.0. The
[supervision decision](../adr/dispatch-supervises-the-harness.md) records the
dependency and the trust in PATH that the probe costs.

Grove keeps no runner of its own. It launches `ravel` as an ordinary child
process, as a job-control shell launches a job (see [Jobs and
authority](#execution-contract)). Ravel keeps its own runner, front and compiled
worker. No Rust dependency, private worker protocol, shared version or shared
installation prefix crosses the project boundary
([supervision decision](../adr/dispatch-supervises-the-harness.md)).

<a id="command-interface"></a>
## Public invocation

Grove builds an argument vector directly. It joins each value to its flag, so a
leading dash stays data. It uses the already resolved Ravel path for the launch
and for the quoted ending command in the prompt.

| Caller | Public inputs |
|---|---|
| Lifecycle | `start-session --kind=KIND --prompt=MANDATE --exit-dir=LAUNCH_DIR --task-file=TASK_FILE --task-id=HANDLE` in the working-tree root. |
| Standalone | `start-session --kind=KIND --prompt=PROMPT --exit-dir=WORK_DIR`, in a private staged directory. It holds no `--confine` and no `--runtime-read`, and it is the same for Ravel 1.1 and 2.0. |
| Managed session | The exact canonical command of the launch prompt, equivalent to `ravel end-session grove-continue` or `ravel end-session grove-force-stop`. It has no session ID or target path. |

`--exit-dir` belongs to the mechanics of channel allocation. It
reaches no policy. Task identity is caller data. Grove supplies no `--param`, no
policy or configuration path, no record path and no private ending-file
argument. Ravel's generic `--param NAME=VALUE` is available to other callers,
without task-tree meaning.

Grove calls no skill-resolution operation and parses no skill metadata or
catalog. On Ravel 2.0, both callers receive directory delivery through
`start-session`. The sources come from Ravel's default skill directory or from
the settings. A launch on a native route receives no directory. On
both callers, the harness reads its native roots under its own sandbox, as the
[delivery contract](codex-skill-provisioning.md#installation-and-bootstrap)
states.

The mandate qualifies its "first" skill read with "after any mandatory
guidance", following Ravel's mandatory-before-caller read order. Its bare skill
target, or a caller's explicit plugin-qualified request, names guidance rather
than a native tool. The [delivery contract](codex-skill-provisioning.md#launch-and-compatibility)
owns namespace-neutral wording before packs move and its acceptance cases.
It also owns the mandate's explicit missing-skill rule: report, leave the leaf
live and use the launch's exact force-stop command. Ending commands remain exact.

Grove scaffolding and tree verbs consult no policy and
admit any well-formed kind. An unrouted kind refuses only when its leaf
launches.

<a id="policy-and-choice"></a>
<a id="sample"></a>
<a id="policy-authority"></a>
<a id="owner-settings"></a>
<a id="imports-alias"></a>
## Owner policy and caller assets

The personal configuration selects the command. Ravel 1.x reads
`~/.config/ravel/policy.ts`, and Ravel 2.x reads `~/.config/ravel/config.rhai`.
Ravel's settings at `~/.config/ravel/settings.json` supply bounds and explicit
environment grants. On 2.0.0 they can also name skill sources or turn off the
default sources.

Each release accepts only its own settings keys, as the
[delivery design](codex-skill-provisioning.md#settings-and-home) states.
`.ravel-choice` selects among the options of the owner's configuration when
that configuration reads it. Grove reads none of those files itself.

Ravel 1.x supplies the public TypeScript SDK `ravel/sdk`. Ravel 2.x has
built-in host functions and no SDK. Grove's [readable caller assets](../../assets/ravel-policy/README.md)
ship under its own `libexec/ravel-policy`, for each admitted major. Personal
configuration imports them explicitly. They are ordinary files, not embedded
Ravel modules.

The owner reads
and copies the sample explicitly and keeps an existing policy. Neither Grove nor
Ravel installs it automatically. Ravel has no init or inspection verb. The
[configure-grove skill](../../../skills/looper/plugins/looper/skills/configure-grove/SKILL.md)
owns the workflow for the owner. The Ravel specification owns import
resolution.

<a id="bounded-context"></a>
<a id="dynamic-dispatch"></a>
## Selection and context

Ravel owns the request schema its configuration receives. Grove's caller
assets and examples must be compatible with each admitted major. Each
identifies its target explicitly: schema 2 TypeScript for 1.x and schema 4 Rhai
for 2.x.
The owner's configuration forwards the launch prompt, including any directory
instructions. On 2.x, task-only analysis reads `request.originalPrompt`.
Grove's adapter reads task identity from `taskId`, `taskFile` and `context`,
which schema 4 leaves unchanged.

Grove depends on no skill descriptor or catalog.
Context and caller provider receipts retain their independent meanings.
There is no run lookup.
Grove's adapter reads only the supplied task file through the public context
host. It returns a refusal for invalid relationships.

An owner's policy can
compute from kind, prompt or context, but Grove ships no route to a deciding
agent. The owner constructs commands from choices that their code controls.

Selection runs before the launch, with owner grants and bounds. A refused selection launches no process and leaves the leaf live.
Fix the named policy, choice or Creator evidence and rerun Grove.

Configured source acquisition may also fail before launch. Preserve Ravel's
source, revision, limit or access remedy. The selected leaf remains live. No
inspection reservation or fallback selection takes part.

<a id="execution-contract"></a>
<a id="supervision"></a>
<a id="group-cleanup"></a>
## Jobs and authority

Grove launches `ravel` through one function that the lifecycle and standalone
callers share. Grove adds no completion channel, escalation, kill or group probe
of its own. Ravel makes the selected process its own job. Ravel alone gives the
cleanup assurance
([supervision decision](../adr/dispatch-supervises-the-harness.md)). A
successful Ravel status with an exact result is the only
evidence of cleanup that Grove uses
([Ravel's jobs, signals and terminal](https://github.com/Linkuistics/Ravel/blob/v1.1.0/docs/book/src/09-jobs-signals-and-the-terminal.md)).

Grove's [job decision](../adr/the-launched-child-is-a-job.md) records why the
caller makes `ravel` a job, and the alternatives that it rejected. Ravel's
[process decision](https://github.com/Linkuistics/Ravel/blob/v1.1.0/docs/adr/the-launched-child-is-a-job.md)
does the same for Ravel's side. This section states the procedures of the
caller.

The function has two shapes. The lifecycle uses the **foreground job**, and
`grove run` uses the **detached job**.

| Property | Foreground job | Detached job |
|---|---|---|
| Process group | `ravel` leads a new group in Grove's POSIX session | `ravel` leads a new POSIX session |
| Terminal | The group of `ravel` takes the foreground when Grove's group holds it | None. Grove keeps the terminal |
| Standard input | Inherited | End of file |
| Standard output | The held result file | The held result file |
| Standard error | Inherited | The transcript of the invocation |
| Inherited descriptors above standard error | Open, as the caller of Grove left them | Closed at the exec |
| `GROVE_LAUNCH_DIR` | The launch directory, granted after the scrub | Never granted |
| Repository selectors and multiplexer variables | Inherited | Removed after the scrub |

<a id="interruption"></a>
### Signals and interruption

While `ravel` runs, Grove catches INT, TERM and HUP in one latch. Grove leaves a
signal alone when its disposition is already the ignore. The driver ignores
SIGINT, so a typed Ctrl-C never ends the driver. `grove run` keeps the default
for SIGINT, so a Ctrl-C cancels it.

The function installs the handlers at its first call. They stay after the job
ends, so the loop also sees a signal between sessions. Before the first call,
each signal keeps the disposition that Grove inherited. So a TERM before the
first session ends the driver by the default action. A signal that Grove
catches after the first call belongs to the driver, even when the next spawn
fails.

Grove polls the job at a fixed interval. At each poll, Grove sends each caught
signal to the `ravel` process alone. It never signals a process group and never
sends KILL. It waits until `ravel` exits, however long that takes. Ravel then
cancels. It stops its policy worker or its managed job, returns no result and
re-raises the signal.

The spawn leaves the latch as it is. So a signal that arrives after the last
check of the loop and before the spawn goes to the new `ravel` at the first poll.
The first signal that Grove catches during the job is the interruption of that
job. At the reap, Grove takes each signal that the latch still holds into that
report. A later signal belongs to the caller.

A failed spawn or a failed wait keeps the interruption. The error of the
function carries it, as the end of a job does. At the failure, Grove takes each
signal that the latch still holds into that error. So a signal that Grove
caught before a failed spawn stays with the driver. A signal that Grove sent to
`ravel` before a failed wait also stays with the driver.

Between the fork and the exec, Grove sets INT, QUIT, TERM, HUP, TSTP, TTIN and
TTOU to their default dispositions in the child. So the ignored SIGINT of the
driver reaches neither `ravel` nor the harness. SIGCHLD gets the disposition
that Grove inherited. Each other disposition and the signal mask pass through
unchanged. When Grove inherited an ignored SIGCHLD, it restores the default for
itself, so that it can wait for `ravel`.

<a id="terminal"></a>
### Terminal

Only the foreground job lends the terminal. Grove acts only when it has a
controlling terminal and its own process group holds the foreground. It then
saves the terminal modes. The child makes its group the foreground before the
exec, and Grove does the same after the spawn. At each poll, Grove passes the
foreground on again when its own group holds it. This serves a driver that a
shell brings to the foreground after `grove &`.

After the reap, Grove takes the foreground back by three rules:

- After an ordinary exit, Grove takes it only from the group of `ravel`.
- After a death by signal, Grove takes it from any group except its own group
  and the group of the session leader. So Grove recovers a terminal that an
  orphaned harness holds after `ravel` died.
- After a failed wait the status is unknown. Grove then takes the foreground
  only from the group of `ravel`.

Grove restores the saved modes only when its own group then holds the
foreground. When its group holds the foreground, the loop then resets the
terminal to cooked mode, the main screen and a visible cursor. It clears Kitty
keyboard enhancement flags and nested mode stacks on both screens, so ordinary
text, Enter, Backspace and Ctrl-C retain their legacy encodings even when the
harness exits without cleanup. These emulator modes are separate from termios;
the [keyboard protocol](https://sw.kovidgoyal.net/kitty/keyboard-protocol/#progressive-enhancement)
maintains independent main-screen and alternate-screen stacks. This reset runs
after the Ravel job returns and before Grove interprets its result, including
force-stop and unexpected harness termination. Ravel lends and recovers the
terminal of its managed job by matching rules on its own side.

<a id="notices"></a>
### Launch notices

The function reports two notices to its caller. `Started` comes once, after a
successful spawn. `Reaped` comes once, after a successful wait and before the
terminal recovery. A failed spawn reports neither notice.

A failed wait reports no `Reaped`. Grove then sends no KILL, and its error names
the process ID of `ravel`. The lifecycle passes the notices to the driver lease.
The standalone caller ignores them.

<a id="environment"></a>
### Environment

Grove removes the loop control variables from the environment of each job, of
the version probe and of the terminal reset. These are `GROVE_SIGNAL_FILE`,
`GROVE_RUN_SIGNAL_FILE`, `GROVE_LAUNCH_DIR`, `HARNESS_DISPATCH_EXIT_FILE`,
`HARNESS_DISPATCH_RUN_ID`, `HARNESS_DISPATCH_STATE_DIR`, `RAVEL_EXIT_FILE`,
`GROVE_PROVIDER_EVIDENCE`, `GROVE_HARNESS_PID` and `GROVE_CLAUDE_PID`. One list
names them for every one of these spawns. After the scrub, the foreground job
alone receives `GROVE_LAUNCH_DIR` with its launch directory. So standalone
helpers inherit no tree authority.

The detached job also loses the repository selectors `GIT_DIR`,
`GIT_WORK_TREE`, `GIT_COMMON_DIR` and `GIT_INDEX_FILE`. It loses the
multiplexer variables `TMUX`, `TMUX_PANE`, `ZELLIJ`, `ZELLIJ_SESSION_NAME`
and `ZELLIJ_PANE_ID` too. Ravel confines no standalone run, so the caller's
environment reaches the harness, and these names would point it at the
caller's repository or multiplexer. The
[standalone contract](standalone-invocations.md#isolation-contract) states
the limit of that removal.

Ravel isolates policy from completion controls and gives the managed process a
fresh enclosing context. Neither inherited context nor same-user receipts
authenticate hostile local code.

<a id="job-limits"></a>
### Limits

An uncatchable death of `ravel` can orphan its managed job. Grove then gets no
supported result and stops. It takes the terminal back by the rule for a death
by signal. Processes that leave a managed group are outside Ravel's cleanup. An
uncatchable death of Grove can leave `ravel` running.

An exec can fail after the child took the foreground. The foreground then stays
with the group of the failed child. The driver reports the failed spawn and
exits, and its shell takes the terminal back.

<a id="exit-signal"></a>
<a id="run-ending"></a>
## Ending and returned result

Grove's lifecycle results are exactly `grove-continue` and `grove-force-stop`.
Ravel's first publication wins. Ravel returns it without a newline after the
cleanup of the managed process. Managed output and diagnostics are separate
from the result on stdout.

A published argument can succeed even when the
managed process later exits nonzero. A natural exit without a result supplies no
completion acknowledgement. A Ravel cancellation, or a failure of supervision or
cleanup, gives no successful result.

Grove captures stdout in a held unlinked file. It reads the supported value after
it reaps its own Ravel job. It neither reads an ending file nor looks up a run.

The result meanings belong to Grove. Continue advances ordinary work. Force-stop
stops without completion and leaves the remaining live work resumable. Ravel
adds no verb or interpretation rule. Standalone currently needs continuation to
publish outputs. Force-stop cannot acknowledge standalone completion.

<a id="grove-integration"></a>
<a id="lifecycle-launch"></a>
## Lifecycle interpretation

After the reap, Grove restores the terminal and invalidates session epoch
admission. Only then does it interpret the launch. A failed invalidation reads no
disposition and launches no next session. Once that gate passes, the driver
interprets in this order:

1. Driver interruption stops the loop with its signal.
2. A successful Ravel status with exactly `grove-force-stop` stops without
   completion. This holds even when the launch recorded teardown. The CLI exits
   1 and reports force-stop. It does not retire the live leaf.
3. Otherwise this launch's explicit teardown record finishes the loop, whatever
   the result or the supervisor status.
4. A successful Ravel status and exactly `grove-continue` advance to the next
   pick.
5. Anything else stops. A rerun of Grove resumes the remaining tree.

Grove checks no process group after the reap. A surviving group of `ravel` is
outside this order, because Ravel's successful status is the evidence of
cleanup.

**An error keeps a caught signal.** A failed spawn or a failed wait reads no
disposition either. Grove still restores the terminal and invalidates the epoch
after it, and then the loop stops with the error. A failed invalidation and each
other error of the loop also stop it.

In each case Grove reports the error first. When the launch error carries a
signal, or the latch holds one, `grove` then dies of that signal. Otherwise
`grove` exits with the error.

Only a successful supervisor status permits Grove to read the result. A failed or
interrupted supervisor cannot override teardown with bytes on stdout. A valid
force-stop overrides the completion disposition. It does not restore a tree that
the finish already tore down. Ordinary stops keep their existing CLI exit 0
behaviour. Grove re-raises a driver interruption as its original signal.

<!-- tc: depart synonym-rotation because confirmed names the human's approval of a finish, not a check by Grove -->
A finish session records teardown with `grove-llm record-teardown` after the
confirmed finish cycle. It does so before it executes the ending command of its
prompt as its last action. A missing `.grove/` alone attests no confirmed
teardown.

**Original live v22 sessions keep their launch contract.** Installed Grove 22.1.0
and its original dispatch executable drive the extraction. Such sessions still
end with `harness-dispatch exit`. They use the original admission and the
Creator-run convention. For a finish, they record teardown before that signal.

Never put a new Ravel command into a session that is already running. The
[legacy-driver transition](../legacy-driver-transition.md) keeps that complete
installation through the final finish signal.

## Standalone interpretation

`grove run KIND` stages the inputs. Its prompt supplies the output and
completion instructions. Grove requests no confinement. The harness sandbox
that the configuration of the owner selects is the only boundary, as the
[standalone contract](standalone-invocations.md#the-harness-sandbox) states.

Grove runs `ravel` as a detached job, so `grove run` keeps the terminal and a
typed Ctrl-C reaches Grove. Grove logs and streams the sanitised managed output.
It checks the cancellation and a successful Ravel status. Then it accepts
exactly `grove-continue`.

Only after that does it check the outputs and publish them through the held
descriptor of the work directory, without overwriting a destination. A refusal,
an absent or unsupported result, or invalid outputs publish nothing. An exact
`grove-force-stop` reports failure and publishes no outputs. The prompt supplies the canonical commands and both result meanings.
[Standalone invocations](standalone-invocations.md) owns that staging, output
and transcript contract.

<a id="identity-and-creator"></a>
<a id="review-policy"></a>
<a id="records-and-outcomes"></a>
## Caller-owned creator evidence

Ravel has no durable store, run identity, record or observation verb, or
historical lookup. Grove's opt-in provenance wrapper captures the evidence of
the selected provider in a canonical receipt. A finishing producer writes
`**Creator:** recorded <JSON>` from its own `GROVE_PROVIDER_EVIDENCE`. The line
goes directly under the review's `**Reviews:**` line.

Missing evidence requires
the owner's explicit `declared <provider>` form. A retry replaces the reference
only when it finishes the producer. A node's creator is the child that closes
it. Review retries read the committed reference.

The [provider evidence contract](../grove-provider-evidence.md) and the
[Creator decision](../adr/a-review-carries-its-creator-reference.md) own receipt
validation, association and policy refusal. The owner decides provider
diversity. Ravel enforces no rule for reviews. Current assets refuse legacy
`run <id>` references without opening old history. Only original live-v22
sessions use that form with their original policy. Existing dispatch history
stays with the old tool.

<a id="diagnostics"></a>
## Refusals and remedies

Ravel's public CLI diagnostics and exit codes belong to its specification.
Grove reports them and stops on an unsupported or missing result. A selection
refusal leaves the task live. The owner fixes an unrouted leaf in their policy,
never through an admission check in a tree verb. Grove's public loop outcome
and its process status are distinct. The [usage guide](../USAGE.md) shows
refusal recovery and interruption.

<a id="delivery"></a>
## Delivery

Homebrew's Grove formula depends on the independently versioned
`linkuistics/taps/ravel`. Grove archives contain its binaries and readable
caller assets. Archive users install Ravel separately. Keep the complete prefix
of each project. Grove assumes no matching Cellar version, no neighbouring
executable and no bundled worker.

The [release instructions](../RELEASING.md)
and the [delivery boundary](../grove-delivery-contraction.md) own Grove's
packaging. Ravel owns its [runtime evidence](https://github.com/Linkuistics/Ravel/blob/v1.0.0/docs/runtime-evidence.md)
and its [published installation evidence](https://github.com/Linkuistics/Ravel/blob/3916a4a1d17fef925db7e9c730bd4c23d6df3ac8/docs/publication-evidence.md).

<a id="test-seams"></a>
## Caller acceptance

| Claim | Witness |
|---|---|
| Absolute PATH resolution, stable 1.x from 1.1.0 and 2.x from 2.0.0, version refusal and independent prefixes | Resolver, activation and installed fixtures in `crates/grove/tests/` and `crates/grove/src/dispatch/ravel.rs`. |
| Literal public arguments and exact ending path | `crates/grove-loop/tests/session_command.rs` and real installed command fixtures. |
| Result capture and rejection | `crates/grove-loop/tests/session_result.rs` and installed result fixtures, through both job shapes. |
| Post-reap precedence, and a caught signal that outlives an error | Unit tests drive the lifecycle interpretation with an end value or a launch error that Grove owns. They need no process. |
| Lifecycle admission | Driver and epoch tests. |
| Job control, cancellation and terminal recovery of the foreground job | Loop-driver tests with the installed Ravel and fake agents, several under a pseudo-terminal. |
| Session isolation and cancellation of the detached job | Standalone tests with the installed Ravel and fake agents, including a Ctrl-C typed on a pseudo-terminal. |
| Caller policy, context and provider evidence | `task ravel:review`, `task ravel:provenance` and strict typechecking against an installed 1.1 SDK. For 2.x, public launches of the Rhai assets against an installed 2.0 build. One case table drives both, with the expected outcome for each runtime. |
| Staging and publication | Standalone tests and installed fixtures that use fake agents. |
| Independent delivery | Acceptance of the archive, formula and target in the delivery handoff. |
| Common skill delivery through both callers | The [delivery acceptance matrix](codex-skill-provisioning.md#test-seams), including source failures, intact caller bytes, no native writes and reads of retained resources outside cwd. |

Only the real Ravel checks job control. No test checks it with a stand-in child,
so the default suite does not check job control. The tasks that need `RAVEL` run
those cases.

`task check` runs the repository gate, including all source books and plugin
conformance. Explicit installed fixture tasks cover the named ignored cases. The
[caller acceptance](../ravel-caller-surface-audit.md) and the
[delivery acceptance](../grove-delivery-contraction.md) record their bounded
runs. Ravel checks its private worker and runtime controls, and this document
does not duplicate them.

<a id="out-of-scope"></a>
## Boundary limits

There is no direct-command bypass, no persistent Ravel history API and no Grove
policy fallback. Grove adds no daemon, agent-server, dashboard or storage
protocol. Its task tree and methodology remain ordinary artifacts that the
caller owns.
