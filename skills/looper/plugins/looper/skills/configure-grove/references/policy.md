# Policy mechanics

This file holds the mechanics of the launch policy. Each section covers one
of these subjects:

- What Grove passes to Ravel.
- How to install and select a policy.
- The owner's settings.
- How to verify choices without a model launch.
- How to remedy a refused launch.
- How a review is routed.

Sources: [Ravel 2.0.0 session CLI](https://github.com/Linkuistics/Ravel/blob/v2.0.0/docs/session-cli.md),
[Grove's supported routes](../../../../../../../looper/docs/specs/codex-skill-provisioning.md#supported-routes)
and [readable policy assets of Grove](../../../../../../../looper/assets/ravel-policy/README.md).
Run `ravel --version` and `ravel start-session --help` before you rely on flags.

## What Grove passes

Grove resolves the first executable regular `ravel` in an absolute PATH entry. It
canonicalises the path and verifies the version once. Then it uses that exact path for
launch and for the ending instructions of the prompt. Ravel need not share the
prefix or the version of Grove.

A missing Ravel names `brew install linkuistics/taps/ravel`. That remedy needs no
`brew trust` step, because a fully qualified name trusts the formula that it names, and
`ravel` loads no other formula from the tap. Grove admits stable Ravel 2.x from
2.0.0. Homebrew’s unversioned `ravel` supplies that runtime. An unsupported
version refuses without falling through to another installation.

For lifecycle work, the sessions that work on the leaves of Grove's task tree,
the public request runs in the working-tree root:

```text
ravel start-session --kind=KIND --task-file=TASK_FILE --task-id=HANDLE --prompt=MANDATE --exit-dir=LAUNCH_DIR
```

`select` receives the kind, the task file, the task identity, the unchanged prompt and
`request.cwd`. `request.prompt` is the prompt to pass to the harness, and
analysis of the task reads `request.originalPrompt`. Grove passes no parameter, no settings override and no record path. The
exit directory is supervision machinery, and it reaches no policy.

`grove run KIND` runs one standalone job of a kind. It uses the same public
verb in its staged cwd, the working directory that Grove prepares for it, with `--kind`, `--prompt`
and `--exit-dir`. It has no task file and no task identity. It sends no `--confine` and no
`--runtime-read`. Its selected command must be noninteractive. Grove grants no private
worker protocol.

Nothing confines a `grove run` harness. The harness sandbox in the selected arguments is
the only boundary, so choose it in the configuration for each standalone kind. The sample
runs the `release-notes` writer as Codex with `--sandbox workspace-write`. That sandbox must
permit writes in the system temporary directory, because the exit channel of Ravel is
there.

`grove run` gives the agent captured skill directories at absolute paths, as
lifecycle launches do.

The caller prompt supplies canonical `ravel end-session grove-continue` and
`ravel end-session grove-force-stop` commands. Neither takes a session ID. Grove
interprets continue as completion. Grove interprets force-stop as stopping without
completion. A standalone force-stop publishes no outputs.

Ravel returns the opaque result on stdout only after cleanup. Session output and
diagnostics remain separate. Grove interprets that result after its own authority
verification. A finish first records the teardown of Grove. Original installed-v22 sessions
keep their original ending command and channel. Installing new assets never changes a
running mandate.

## Installing and selecting a policy

The personal entry is `~/.config/ravel/config.rhai`. It exports
`SCHEMA_VERSION` 4 and defines `select(request, context)`. Ravel discovers no
repository configuration. Explicit `--config` or personal imports execute that
code with the authority of the owner. Authorise imported code before activation.

Ravel has no `init` or `inspect`. When asked to install, copy
`assets/ravel-policy/sample/config.rhai` to an absent personal entry, then edit
the copy. Preserve an existing configuration. Installing or upgrading Grove
writes none.

The sample disables approvals and enables full access for its concrete harness
commands. Configure those arguments according to the request of the owner.

The `ROUTES` map of the sample assigns roles and efforts to kinds. `ARRANGEMENTS` offer
`codex-led`, `claude-led`, `codex-design-claude-impl` and `claude-design-codex-impl`.
`MODIFIERS` offer `codex-sol` and `high-effort`. `DEFAULT` applies without a choice file.
A missing route refuses. A wrapper must exec its harness.

The readable `examples/grove-static.rhai` and `examples/grove-review.rhai`
import other assets by path, including Grove’s copy `examples/static.rhai`.
Ravel embeds no Grove module. Copy the required directory structure, or import
an explicitly authorised absolute file.

`.ravel-choice` in the launch cwd names offered options. Whitespace separates the names:

```sh
printf '%s\n' 'codex-led high-effort' > .ravel-choice
```

It replaces the sample default whole and must contain exactly one arrangement. It
introduces no program or argument. The sample reads it with a 4,096-byte bound. There is no parent search. Standalone work selects in its staged
cwd, so it sees no checkout choice file.

## Owner settings

`~/.config/ravel/settings.json` is optional. Its keys are `timeoutMs`
(1000–600000), `contextBytes`, `configEnv` (environment names), `harnesses`,
`budgets` and `skills`. `--config-env` adds grants. Flags override bounds.
Grove supplies none. Unknown keys refuse as `settings_invalid`, exit 2.

Ravel reads its default skill directory when the settings name no `sources`.

Homebrew links each installed skill source into that directory,
`$(brew --prefix)/share/ravel/skills/`. The optional `skills` object adds an ordered
`mandatory` list of files. Its `sources` array replaces the default sources with
local directories, each with `type` `local`, an absolute `path` and its search
`roots`. An empty `sources` array in the `skills` object turns delivery off:
`{"skills": {"schemaVersion": 1, "sources": []}}`. Ravel 2.0.0 refuses a top-level
`sources` key as `settings_invalid`.

Ravel captures each source at launch,
without `.git` and `.jj`. It runs no `git` command and makes no network request. A
missing source refuses as `skill_source_missing`. Reinstall the formula that
supplies it, restore the directory or change the settings deliberately. Do not
remove the source from the settings only to make a launch pass.

`stateDir` is an obsolete unknown key, not a Ravel store location. Raise the 30-second
default only when selection needs it.

Never grant `GROVE_LAUNCH_DIR` through `configEnv`, because it carries
session authority. Policy evaluation
runs with a minimal environment. It does not inherit the Grove, Ravel or legacy
controls. Grant only names that the selection code actually reads. Trusted policy code
is not a sandbox against a hostile same-user script.

## Verify choices without a model launch

Read the selection code and its actual wrapper and profile settings first. There is no
selection-only command. `start-session` executes its selected command.

For shipped assets, run `task ravel:policy RAVEL=/absolute/installed/ravel`.
It runs temporary configurations and fake agents through an independent
installation on a child PATH without Bun, Node or Grove. Ravel has no
typechecker, so these launches verify the Rhai assets. The task overwrites no
personal configuration, and it runs no model.

For an owner policy, build an isolated temporary HOME. Copy the complete policy and the
authorised imports, settings and choice file. Put executable fake agents on a private
PATH. Name them as the harnesses of the policy. Make them record argv and end through
the absolute installed Ravel with a fixture-only result. Cover every changed kind,
choice and provider pair.

A policy that uses absolute commands or wrappers requires an explicit fixture
adaptation. PATH alone cannot replace those programs. Do not pass production prompts.
Do not advertise this as an evaluation of the original policy unchanged.

If selection reads the prompt or context, verify the requested prompt and context too.
Selection reads trusted files, so inspect it before you run these fixtures.
Verify the actual selected command and arguments.

## Remedy a refused launch

Ravel reports routing refusals on stderr, exits 3 and launches no selected process.
Grove reports no supported result and stops. The leaf stays live.

Read the actual policy code and remedy. `config_missing` requires an owner configuration.
`incomplete_mapping` requires an explicit kind route. Invalid choice codes require a
choice among offered options. Do not add a catch-all to hide a missing owner decision.

Correct the source. Verify with safe fixtures. Then rerun `grove` to retry the same
leaf. No `inspect:` reproduction is available. A public `start-session` reproduction can
launch after the correction, and it needs its own ending instructions.

## Reviews

A review routes by its kind alone. The static sample sends each `review-*` kind to the
other provider by arrangement. Grove records nothing about which provider produced the
reviewed artifact, and no shipped asset reads one. To change a pairing, change the
routes of the review kinds, and keep the routes of the producer and its review in one
change.
