# Session execution

Ravel routes a caller's request through the owner's configuration script and supervises the selected process.
Its public boundary is [start-session and end-session](../book/src/06-reference.md#command-line).
The source resolution command `skills resolve` of [skill discovery](skill-discovery.md#ravel-skills-resolve) is also public.
Caller prompts, result meanings, task conventions and durable provenance belong to callers.
This specification describes the active executable and identifies the
changes for Lua. The [glossary](../../CONTEXT.md) defines its terms.

The [configuration evaluation specification](configuration-evaluation.md) owns discovery, requests, selection context, selections, settings, evaluation and delivery.
The [completion specification](result-job-completion.md) owns detailed settlement and native-entry requirements.
The [skill discovery specification](skill-discovery.md) owns skill sources, the prepared prompt and the read access to skill resources.
The [component explanation](../book/src/07-the-parts-of-ravel.md) describes the participants.
These specifications remain the behavioural authority for that explanation.

## Installed boundary

The [installed layout and delivery contract](configuration-evaluation.md#installed-layout-and-delivery) owns the executable, examples, notices and installation checks.
The configuration worker is the Ravel executable in an internal role.

<!-- tc: depart synonym-rotation because launch names process admission while start describes creating the worker -->
It must finish evaluation and required cleanup before the managed launch.
The [worker contract](configuration-evaluation.md#the-configuration-worker) owns its protocol, identity, isolation and admission rules.

## Archives and platform floors

The [delivery contract](configuration-evaluation.md#installed-layout-and-delivery) owns archive contents, formula checks and measured platform floors.
The [delivery instructions](../book/src/11-deliver-ravel.md) describe prerequisites and publication procedures.

## Configuration authority and discovery

The [entry and discovery contract](configuration-evaluation.md#configuration-entry-and-discovery) owns configuration authority and file admission.
The [settings and environment rules](configuration-evaluation.md#settings-and-environment-grants) own settings and grants.

## Request, context and selection

The [request, context and selection contract](configuration-evaluation.md#request-context-and-selection) owns caller input checks and script results.
A successful selection identifies a command. The worker and every host call must finish before that command launches.
A refusal prevents the managed launch. Ravel substitutes no route after a failure.

With skills enabled, Rhai prepares the prompt before the worker runs.
[Lua delivery](skill-discovery.md#the-order-of-a-lua-launch) follows
evaluation. A skill refusal prevents the managed launch in both cases.

## Managed process and result

Each launch allocates a fresh private session directory and result path.
`RAVEL_EXIT_FILE` reaches only the managed process as its session-result context.
A nested session replaces that value only for its own child.
The caller must put `ravel` on the managed `PATH` or supply its absolute path in ending instructions.

The managed process otherwise receives the caller's environment.
Ravel scrubs these six exact launch controls before supplying the fresh result path:

- `HARNESS_DISPATCH_EXIT_FILE`
- `HARNESS_DISPATCH_RUN_ID`
- `HARNESS_DISPATCH_STATE_DIR`
- `RAVEL_EXIT_FILE`
- `RAVEL_RUN_ID`
- `RAVEL_STATE_DIR`

Ravel also sets or removes the skill variables for
[Rhai](skill-discovery.md#ravel_skill_directories) and
[Lua](skill-discovery.md#ravel_skill_delivery).
The [OpenCode job rule](configuration-evaluation.md#opencode-configuration-of-one-job)
removes a parent's marked settings before any Ravel job receives its own.
All other names in the launch control classes remain ordinary caller
variables.
The separate [re-entry rule](configuration-evaluation.md#re-entry-and-completion-authority) prevents an inherited `RAVEL_CONFIG_RUN` from reaching a managed launch.
Configuration environment grants have wider reserved classes, as the configuration spec states.

`end-session` takes exactly one opaque UTF-8 argument, reads no configuration and accepts no target. It writes a complete temporary regular file, then publishes with a hard link that cannot replace an existing file. The first value wins.

Repeated publication succeeds without replacing it. The bound is 1 MiB. Missing, empty or stale session-result context refuses.

An explicitly empty result remains distinct from no result.

Readers use a held directory and reject symlinks, FIFOs and other nonregular entries.
Cleanup checks directory identity. It preserves replacements and reports owned directories that moved and may need manual removal.
This is isolation by inherited context. It does not authenticate code of the same user.

Publication requests the supervisor's 2-second grace, then TERM, up to 5 seconds of kill-grace, then KILL when needed.
Descendant group cleanup occurs before reap, including on natural exit.
The runner preserves job control and recovers the terminal, as [the child is a job](../adr/the-launched-child-is-a-job.md) requires.
The [completion contract](result-job-completion.md) owns detailed cancellation, failure precedence, cleanup and native-entry obligations.

Only successful settlement permits the exact result bytes on stdout, with no added newline. Managed stdout goes to stderr before spawn. The runner retains stdin and terminal ownership.

Diagnostics and optional `--json` routing notices or refusals also go to stderr. Result stdout must be writable before launch. A write failure after reap remains an error and can leave a written prefix.

A supplied result succeeds regardless of the child's later status. Natural exit without a result is exit 1, even for status 0. Cancellation by INT, TERM or HUP suppresses the result and reports cleanup failures or group survivors.

Ravel propagates that signal after required cleanup attempts. A cleanup or supervision failure prevents result success. Ravel assigns no meaning to any result token.

| Outcome | Exit status |
|---|---|
| CLI input failure | 2 |
| Configuration refusal | 3 |
| Skill-source refusal, stage `skills` | 3 |
| Worker or supervision failure | 5 |
| Whole evaluation timeout | 124 |
| Skill resolution deadline | 124 |
| Selected program cannot start | 126 or 127 |

### No confinement

Ravel 2.0.0 does not confine the managed process or a harness run.
[Ravel does not confine a session](../adr/ravel-does-not-confine-a-session.md) records why.
The harness's own sandbox is the only boundary. The configuration script selects that sandbox through the arguments of the harness.

`start-session` refuses `--confine` and `--runtime-read` as `confinement_withdrawn`, stage `cli`, exit 2.
That holds for each flag alone, for both together, for the `=` form and for any position on the command line.
The refusal names the first of the two flags as its input.
A word that the command line takes as the value of another flag, such as the text of `--prompt --confine`, is caller data.

The check runs after the command line parses and before every other check of `start-session`.
Ravel then reads no settings, resolves no skill source, starts no worker and allocates no result channel.
With `--json`, the refusal is the failure document on stderr.
The remedy tells the caller to remove both flags and to select a harness sandbox in the configuration script.
It also states that Ravel 1.1 keeps `--confine`.

`--exit-dir` keeps its meaning. It names an existing writable directory, and Ravel allocates the private session channel beneath it.

The managed process and each harness run can read and write what the account of the owner and the harness sandbox permit.
[Read access and delegation](skill-discovery.md#read-access-and-delegation)
states how each language handles skill resources outside the working directory.

## Verification and scope

The Taskfile owns reusable checks. `task check` checks formatting, shell scripts, all Rust targets and the workspace tests with complete saved logs. It also checks the book-tool integrity, fake harness recipes and terminal recovery.

Private subprocess roles run through acceptance tests. `task smoke` verifies an installation. `task release:smoke` verifies archives on their target userlands.

The [configuration test seam](configuration-evaluation.md#test-seams) owns Rhai acceptance checks and opt-in real harness calls. Default checks need no models, owner credentials, personal configuration or old store.

Ravel has no session persistence, run identity, observation API, history API, importer, caller adapter or public direct-command bypass.
The retained skill-content cache of [skill discovery](skill-discovery.md#publication-concurrency-and-cleanup) is its one persistence surface. It holds no run identity or result.
Abrupt death can leave ephemeral debris.
The [retired-project retrieval record](../retired-project.md) remains independent.
