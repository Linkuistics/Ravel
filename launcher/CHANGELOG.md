# Changelog

## Unreleased

## v2.1.0

**If you have Grove installed, unlink it before upgrading Ravel.**
Otherwise Homebrew can leave you without a shared `ravel` command and
remove the old version even though the upgrade failed. If this has
already happened, start with **Recovery** below.

Ravel 2.1.0 brings `ravel`, `grove`, `grove-llm`, the policy examples
and seven skill sources into one Homebrew formula. Keep using the same
commands and `.grove/` trees. The standalone `grove` formula is disabled.
`ravel@2` stays at 2.0.0.

You can keep your Rhai configuration. To choose skills and hooks for
each kind of session, switch to the embedded Lua 5.5.1. You need no
separate Lua installation.

### Install or upgrade

Pause automatic upgrades and new launches. Let existing sessions and
drivers finish through their original executables and ending commands.
Wait for their supervisors to reap them. Use an independent terminal.
Save your settings, scripts, imports, registrations, package list and
link targets. Keep old versions, caches and snapshots until verification.

```sh
export HOMEBREW_NO_INSTALL_CLEANUP=1
prefix="$(brew --prefix)"
brew list --versions
brew list --installed-on-request
ls -l "$prefix/bin/"{ravel,grove,grove-llm} "$prefix/opt/"{ravel,grove}
ls -la "$prefix/share/ravel/skills"
```

Some paths may be absent. If a different package owns a required path,
stop and resolve ownership. Never overwrite a link.

| Starting point | What to do |
| --- | --- |
| Fresh installation | Run `brew install linkuistics/taps/ravel`. |
| Ravel 2.0.0 alone | Run `brew upgrade ravel`. |
| Ravel with Grove 22.15.0 | Complete the following steps in order. |

1. Keep unversioned Ravel in your Brewfile or mise package list and
   remove the Grove request. If Ravel came only as a dependency, run
   `brew tab --installed-on-request ravel` and check the requested list
   again. Leave Grove installed.
2. While the old files still exist, remove only the writing registrations
   you made. Uninstall each plugin before removing its marketplace.
   Check every scope you used. A cached plugin can still ask for the old
   skill or run the checks twice.

   ```sh
   claude plugin uninstall technical-communication-hooks@writing-hooks
   codex plugin remove technical-communication@writing-hooks
   claude plugin marketplace remove writing-hooks
   codex plugin marketplace remove writing-hooks
   ```

   Remove `~/.pi/agent/extensions/technical-communication.ts` only if
   it is your link to the old extension. Pi has no replacement extension.
   Keep the logs and `technical-communication/off` in the same state directory.
3. Run `brew unlink grove`. Check that both Grove commands and its six
   source links are free. Run `brew upgrade ravel`. Stop on any error.
4. Migrate and verify below before running `brew uninstall grove`.
   Repeat the checks after removal. Keep both Grove source checkouts.

### Recovery

Keep launches paused. Check versions and links as above. Leave unrelated
sources alone. You can recover without reinstalling the disabled formula.

- **Grove unlinked, Ravel still at 2.0.0.** Run `brew link grove` and
  verify the old route. Unlink Grove again before retrying.
- **2.1.0 installed but the shared command is missing.** Complete the
  preparation above. If Grove is still linked, run `brew unlink grove`.
  After clearing any other conflicts with their owners, run `brew link ravel`.
  An upgrade retry can report that Ravel is already current. Migrate and verify.
- **Verification interrupted with both old versions retained.** To go
  back temporarily, run `brew unlink ravel` and `brew link grove`.
  Restore the saved configuration and any needed old registrations.
  In a temporary shell put `$(brew --cellar)/ravel/2.0.0/bin` first
  on `PATH`. Check absolute paths because `opt/ravel` still points to
  2.1.0. To retry, leave that shell, remove the old registrations,
  unlink Grove and link Ravel. If 2.0.0 is gone, recover forward with
  the installed 2.1.0 keg.

See the [upgrade rehearsal and checks](https://github.com/Linkuistics/Ravel/blob/v2.1.0/launcher/docs/package-upgrade.md)
for the tested cases and their limits.

### Move configuration and policy files

The formula leaves your files alone. In `~/.config/ravel` keep one
default script. With both `config.lua` and `config.rhai`, Ravel opens
neither. Inspection reports `config_conflict`. Preview and launch
can report `settings_invalid` first if you already switched to Lua
settings. Back up the script and `settings.json` together. Test the
new pair in a disposable home. Move the unused script out of the
directory and restore the old pair together if needed.

- **Rhai** retains the 2.0 contract. Use script schema 4 and
  `skills.schemaVersion` 1. Omit `skills.sources` for installed sources.
  An explicit list replaces the entire set. An empty list disables
  delivery. Update each local ID, absolute path, root and mandatory
  file. Directory delivery alone activates no hooks.
- **Lua** uses `contract = 1` and `skills.schemaVersion` 2. Configured
  sources add to the installed ones. An empty list keeps the defaults.
  Remove duplicate namespaces or set `skills.defaults` to `false` to
  exclude installed sources. Each directory in `~/.config/ravel/skills`
  gives your own skills a namespace. Move mandatory reads to `applied`.
- **Project trust** applies to Lua. An untrusted `.ravel` on the path
  stops discovery. Grant `trustedProjectRoots` only where you trust
  every descendant, including future checkouts, to choose commands
  under your account. The nearest `.ravel/config.lua` replaces the
  personal script. Project skills in `.ravel/skills` inherit individually.
  The nearest wins a bare name. A qualified identifier keeps its meaning.

Move imports to `$(brew --prefix ravel)/libexec/ravel-policy`.
Use the expanded absolute path. Keep `examples/grove-static.rhai`
and `examples/static.rhai` together. Replace placeholder wrappers and
models and check their permissions. The sample can grant full access.

The bundled Grove drops the provenance wrapper. Imports of `provenance`,
`grove`, `examples/review` or `examples/grove-review` fail in the new
folder. Replace them with `examples/grove-static` or a local copy.
Route each `review-*` kind explicitly. The skills no longer write
`**Creator:**` lines. The policy examples ignore existing lines.
Remove any reliance on Grove clearing `GROVE_PROVIDER_EVIDENCE`.
For maintainers, `ravel:policy` checks the remaining examples.
`ravel:review`, `ravel:provenance` and `typecheck/review.ts` are gone.

### Update skill names

Change `grove-core` to `looper` and `writing` to `communication`.
Keep `design`, `engineering`, `requirements` and `research`.
Include `process` for decisions, specifications and glossary work.
Update explicit selections, `bare_names`, mandatory paths and prompts.
For a Rhai mandatory file use the new source and `ROOT/NAME/SKILL.md`,
for example `communication` and `craft/writing-in-controlled-english/SKILL.md`.

The table uses the names as installed by Grove 22.15.0. Names absent
from the table retain their bare names.

| Grove 22.15.0 | Ravel 2.1.0 | Root |
| --- | --- | --- |
| `design:decision-records` | `process:recording-decisions` | `craft` |
| `writing:technical-communication` | `communication:writing-in-controlled-english` | `craft` |
| `writing:editorial-family` | `communication:coordinating-editorial-stages` | `skills` |
| `design:cli-tool-design` | `design:designing-command-line-tools-for-ai-agents` | `craft` |
| `design:codebase-design` | `design:designing-code-structure-and-interfaces` | `craft` |
| `design:model-led-development` | `design:choosing-design-checks-and-implementing-from-checked-models` | `craft` |
| `engineering:coding-style-bash` | `engineering:applying-bash-coding-conventions` | `craft` |
| `engineering:coding-style-elixir` | `engineering:applying-elixir-coding-conventions` | `craft` |
| `engineering:coding-style-python` | `engineering:applying-python-coding-conventions` | `craft` |
| `engineering:coding-style-rust` | `engineering:applying-rust-coding-conventions` | `craft` |
| `engineering:coding-style-swift` | `engineering:applying-swift-coding-conventions` | `craft` |
| `engineering:coding-style-typescript` | `engineering:applying-typescript-coding-conventions` | `craft` |
| `engineering:doubt-driven-development` | `engineering:challenging-decisions-during-development` | `craft` |
| `engineering:simplify-project` | `engineering:simplifying-a-repository-while-preserving-its-contracts` | `craft` |
| `grove-core:configure-grove` | `looper:configuring-grove-session-launches` | `skills` |
| `research:research-family` | `research:surveying-literature-and-prior-art` | `skills` |

Two interim checkout names also changed. Use
`design:discussing-designs-with-diagrams` for `design:visual-design-discussion`
and `process:maintaining-the-glossary` for `process:keeping-the-glossary`.
`design:*` includes the experimental `design:decomposition-design`.
Trials ran and [evaluation is incomplete](https://github.com/Linkuistics/Ravel/issues/9).

For the optional `communication:grove-clarity-review`, which checks
whether a reader can understand a text, add a
`clarity-review` route before creating such a task. The starter tables
omit it. Give the fresh reader `reader.md` in that skill directory.
The former `docs/clarity-reviewer.md` is for maintainers.

### Select skills and hooks in Lua

Use `NAME.md` for text or `NAME/SKILL.md` with resources. The optional
YAML metadata supplies a description. Without one, inspection uses
the first paragraph. List required instructions in `applied` and
optional reading in `available`. A missing selection refuses the launch.

To activate the writing checks, apply
`communication:writing-in-controlled-english` on a harness route.
Directory skills can declare `session-start`, `delegate-start`, `prompt`,
`after-write`, `question`, `reply` and `delegate-reply` hooks. Shell edits
can bypass file events. Only applied skills run hooks.

- A `question` handler checks `questions`. A successful handler can
  return `{"block":"Explain the recovery step."}` to stop the structured
  dialog and ask for a revision. The mode must offer the question tool.
- A `reply` handler can use the same response to allow one correction
  in the turn. The first text remains visible. Check ordered `texts`,
  including text before tool calls. After a block they cover only the
  correction. Fall back to `reply` if `texts` is null. When `afterBlock`
  is true, handlers still run but another block has no effect.
  A failed handler, timeout or invalid output blocks nothing.

A Lua `program` route, including Pi, delivers text through `ravel.prompt`.
Give delegates access to the delivery record and reread it after
compaction. Offer a skill as available for its text alone. Applying
hooks on a command route gives `skill_hook_unsupported`.

### Replace a Gemini CLI command

Ravel 2.0 ran Gemini CLI as an explicit Rhai command or wrapper.
Check every command, wrapper, route and decision. In an interim Lua
setup, even an unused `gemini-cli` adapter gives `settings_invalid`.
Remove it or replace both fields in `settings.json`. For example,
merge this entry into `harnesses`, keeping its old name if needed.

```json
{"reviewer":{"program":"opencode","adapter":"opencode"}}
```

Install OpenCode. For ChatGPT, run `opencode auth login openai`
and choose the subscription sign-in. Check `opencode models --standalone`.
A Lua route in `kinds` can then use the following selection.

```lua
review = { harness = "reviewer", provider = "openai",
           model = "openai/gpt-6.3-astra", effort = "high" },
```

Let the adapter build the arguments. For a Rhai command, replace the
program with `opencode` and the interactive argument list with
`["mini", "--standalone", "--model", "openai/gpt-6.3-astra#high", "--prompt=" + request.prompt]`.
Remove Gemini CLI flags, home overrides and extensions. Keep shared
Google data. Changing a program does not convert its options or credentials.
The [worked example](https://github.com/Linkuistics/Ravel/blob/v2.1.0/launcher/docs/book/src/04-write-a-configuration-script.md#replace-a-gemini-cli-entry-with-opencode)
tests both a decision and a session with a stand-in.

### Check the route before relying on it

The harness uses your sign-in. Ravel holds no model credentials.
Check the account and plan that pay for the main request, titles,
summaries and delegates. A provider label cannot settle billing.
The trials did not establish charges per request.

**OpenCode Mini 2.5.1** exercised all seven events and both blocks
on macOS with three subscriptions. To change service, keep the
`opencode` adapter and change the connection, model and effort.

| Connection | Tested choice and limits |
| --- | --- |
| ChatGPT | `openai/gpt-6.3-astra` at high effort. The interrupted delegate had an outstanding request. |
| Claude Agent | Run `claude auth login` with the Claude plan, then `opencode auth login claude-agent`. `claude-agent/opus` reached Opus 5.5. Mini can lose the explicit effort between turns. The trial also set the provider default to high. |
| Global Kimi Code | Use `opencode auth login` with the regional membership connection and key. Choose K3 or later. The trial used `kimi-code-plan-global/k3.1-pro` at default effort. The China connection remains untested. |

The Claude Agent and Kimi trials added a wait for the first delegate.
Ordinary launches omit that wait. Only offline checks cover Mini resume
and in-place clear. Recheck plugin loading and the experimental idle
callback, including the order of late answers and corrections, on upgrades.
[Gemini subscription access](https://github.com/Linkuistics/Ravel/issues/36)
remains unproved. [OpenRouter](https://github.com/Linkuistics/Ravel/issues/37)
is a separate service with its own key and charges. Both paid model
families await live trials.

**Direct Claude Code 2.1.322** used Sonnet 5.5. Use `claude auth login`,
program `claude` and adapter `claude-code`. Enable hooks and check
workspace trust. The interactive session, decisions, seven events,
both blocks and automatic summary checks ran live. Only offline checks
cover cancellation without waking the parent and new work admitted
before the first reply verdict.

**Direct Codex 0.172.0** used ChatGPT with `gpt-6.3-astra` at medium
effort on ordinary requests. Use `codex login` and `codex` for both
program and adapter. Check hook trust. Interactive launches, decisions,
parent context and successful file changes worked. Check these
[remaining limits](https://github.com/Linkuistics/Ravel/issues/38)
even if preview accepts the handlers.

- Final parent checks were missing after late delegate answers and
  silent cancellations. Starting new work during a pending check and
  discarding the old verdict remain unproved.
- After compaction the next ordinary request lost a pending write
  result and feedback. A local run lost part of a correction that
  survived on ChatGPT. Delegates missed fresh instructions and an
  auditor lost the selection. Unaided recovery remains unproved.
  Other readable neighbouring files remained accessible.
- Plan mode delivered the rejection reason. The subscription client
  supplied its own answer. The native terminal showing only the revised
  dialog and returning the person's answer remains unproved.

See the trials for [OpenCode](https://github.com/Linkuistics/Ravel/blob/v2.1.0/launcher/docs/skill-discovery-design-evidence.md#subscription-results-through-17-december-2026),
[direct Claude Code](https://github.com/Linkuistics/Ravel/blob/v2.1.0/launcher/docs/skill-discovery-design-evidence.md#direct-claude-code-verdict)
and [direct Codex](https://github.com/Linkuistics/Ravel/blob/v2.1.0/launcher/docs/skill-discovery-design-evidence.md#direct-codex-verdict).
Package tests use stand-ins.

### Verify the installation

```sh
brew test linkuistics/taps/ravel
keg="$(realpath "$(brew --prefix ravel)")"
cat "$keg/share/ravel/notices/REVISION"
for command in ravel grove grove-llm; do
  realpath "$prefix/bin/$command"
  "$prefix/bin/$command" --version
done
shared="$prefix/share/ravel/skills"
ls -la "$shared"
for source in communication design engineering looper process requirements research; do
  realpath "$shared/$source"
done
```

Match the revision to the release tag. All three commands must resolve
under `$keg/bin`. Both Grove builds report 22.15.0 despite changes to
admission messages and review policy. Each product source must lead to
`$keg/libexec/skill-sources/ID`. Check that no `writing` or `grove-core`
link remains, even a broken one. Check unrelated sources against your backup.

Use stand-ins in a disposable home. For Rhai run
`ravel skills resolve --json` and test the imported policy.
For Lua, configure a static `review` route with the writing skill applied.
Run `ravel inspect-config --json`, then
`ravel preview-session --kind review --prompt probe --json`.
Inspect the selection, limitations, hooks and exact prompt. Keep the
report private. Preview can run a deciding harness and spend usage
even though it skips the final program. Check one writing instruction
at startup on each direct harness you use. Test a launch in a disposable
Grove tree. Only then uninstall standalone Grove and repeat the checks.

### Work covered by this release

[Issue 6](https://github.com/Linkuistics/Ravel/issues/6) brings together
the [Lua transition](https://github.com/Linkuistics/Ravel/issues/5),
portable skill delivery and the [Looper and Design review](https://github.com/Linkuistics/Ravel/issues/7).
[Executable UI extensions](https://github.com/Linkuistics/Ravel/issues/4)
remain open. [Issue 10](https://github.com/Linkuistics/Ravel/issues/10)
covers combining the commands and retiring Rhai. The book includes
the migration examples. Its [two reader checks](https://github.com/Linkuistics/Ravel/issues/39)
are still pending.

## v2.0.0

Ravel 2.0.0 changes the configuration format from TypeScript to Rhai. A
`policy.ts` entry refuses as `config_format_retired`, exit 3, and its remedy
names chapter 4 of the book, "Write a configuration script". The settings file
gains the keys `configEnv`, `harnesses`, `budgets` and `skills`. Scripts call
the host functions of the `ravel` namespace and export schema 4. The release
removes the Bun worker, and Ravel withdraws operating-system confinement.

Ravel 2.0.0 also delivers skill directories to the session. Homebrew publishes
2.0.0 first as the keg-only `ravel@2`, and unversioned `ravel` stays at 1.1.0.

When Homebrew promotes 2.0.0 to unversioned `ravel`, upgrade Grove with Ravel.
Run `brew upgrade` with no formula name, or run `brew upgrade grove` first. A
lone `brew upgrade ravel` leaves Grove 22.8.0 or earlier. Homebrew upgrades a
dependent only when the dependent and each of its dependencies have a bottle,
and neither formula has one.

That Grove refuses Ravel 2.0.0 before any launch. Its message names
`brew upgrade ravel`, which is the wrong remedy after that upgrade. Run
`brew upgrade grove` instead. The Grove task stays live, and the next `grove`
run continues it.

After the upgrade, each launch receives the skill sources that compatible
Grove installs in the default skill directory, with no settings change. A
native installation that remains still loads beside them. To keep only the
native route, put the off value in `~/.config/ravel/settings.json`:
`{"skills": {"schemaVersion": 1, "sources": []}}`. Ravel refuses a top-level
`sources` key as `settings_invalid`, exit 2.

- Change the configuration format to Rhai. Ravel reads
  `~/.config/ravel/config.rhai`, and it evaluates no TypeScript or
  JavaScript. When the default Rhai entry is absent and `policy.ts` exists,
  `start-session` refuses as `config_format_retired`, stage `authority`,
  exit 3. A `--config` entry that names a `.ts`, `.mts`, `.cts`, `.js`, `.mjs`
  or `.cjs` file refuses the same way. The remedy names `config.rhai` and
  chapter 4, "Write a configuration script", which teaches the Rhai format.
  No conversion tool exists, so convert each configuration by hand. The
  shipped examples are `static.rhai`, `sample.rhai` and `llm.rhai`.
- Add the settings keys `configEnv`, `harnesses` and `budgets`. `configEnv`
  replaces `policyEnv`, and `--config-env` replaces `--policy-env`. Both grant
  environment names to `ravel::env`. Ravel refuses `policyEnv` as
  `settings_invalid`, exit 2, and `--policy-env` as an unknown option. Neither
  is an alias. `harnesses` maps a name to a harness `program` and optional
  `capabilities`. `budgets.harnessRuns` sets the harness runs of one
  evaluation, from 0 to 16. The default is 0, so a script runs no harness
  until the owner sets a budget. The entries below describe the `skills` key.
- Add the host functions of the `ravel` namespace: `read_text`, `read_json`,
  `json_parse`, `json_encode`, `json_check`, `uuid_v4`, `path_resolve`,
  `path_parent`, `env`, `harnesses`, `remaining` and `run_harness`. Each one
  is available in `load_context`, in `select` and at the top level of a
  module. An LLM call is a harness run of Claude Code or Codex with the
  owner's sign-in. Ravel makes no request to a model API itself.
- Carry one explicit release channel through the release tasks.
  `release:patch`, `release:minor` and `release:major` require
  `CHANNEL=versioned-2` or `CHANNEL=unversioned`, with no default. The
  `versioned-2` channel publishes the keg-only `ravel@2`. Add
  `task release:promote VERSION=X.Y.Z`. It publishes a complete `ravel@2`
  release as unversioned `ravel`, with no cut, build, tag or book change.
  `task release:lifecycle:test` tests the channels and the promotion with
  their mutants.
- Keep watching after a group stop answers `EPERM`. On macOS, the TERM of a
  sent result can meet the child's own exit. During the exit teardown, the
  group refuses the signal, but the exit is not visible yet. Ravel 1.1 then
  ended the session as `supervision_failed`, exit 5, without the result. The
  report now waits for the reap, terminal recovery and a checked group
  absence, as a report after the exit does. A refused stop to the direct
  child, or another error, still fails at once.
- Read the default skill directory. When the settings name no
  `skills.sources`, Ravel reads the installation record
  `share/ravel/installation.json` two levels above its canonical executable.
  The record names the default skill directory, and each entry there is a
  source, with the roots `skills` and `craft` where each exists. The sources
  follow the byte order of their IDs. `sources` and `mandatory` are optional.
  The off value `{"skills": {"schemaVersion": 1, "sources": []}}` turns the
  default off. An absent record or directory
  supplies no source. A malformed record, or an entry that is not a source,
  refuses as `skill_directory_invalid`, stage `skills`, exit 3, and names the
  entry. The `skills` object of the JSON routing notice gains
  `defaultDirectory`. The release archives and `task install` write no record.
- Write the installation record from the Homebrew formula. Installation
  writes `share/ravel/installation.json`, which names
  `HOMEBREW_PREFIX/share/ravel/skills`, so the keg-only `ravel@2` names the
  same directory as `ravel`. The formula test reads the record and resolves
  a fixture source through a private copy of the executable. The release
  checks the installed record with `scripts/installed-record.sh`.
- Remove operating-system confinement. `start-session` refuses `--confine`
  and `--runtime-read` as `confinement_withdrawn`, stage `cli`, exit 2. The
  refusal comes before Ravel reads the settings or runs the worker. Its
  remedy tells the caller to remove both flags and to select the sandbox of
  the harness in the configuration script. Ravel 1.1 keeps `--confine`. The
  macOS `sandbox-exec` backend and the Linux bubblewrap backend go, with the
  codes `confinement_unusable` and `confinement_overlap`. The managed process
  and each harness run receive the caller's environment, less the launch
  controls. The harness sandbox is their only boundary.
- Deliver Ravel as one executable with three Rhai examples and Rust dependency
  notices under `share/ravel/`. Remove the retired Bun worker, TypeScript SDK
  and their delivery tooling. Installation, archives and the Homebrew formula
  now exercise Rhai directly.

- Remove retired TypeScript worker prerequisites from development setup, builds,
  checks and native-entry checks. Keep the checkout-local Bun for book tools.
- Retire the frozen native-entry campaign drivers and their Linux Git-object
  staging. Preserve historical receipts and current Rust, Rhai and native-entry
  checks.
- Move configuration scripts and their request to schema 4. The request gains
  `originalPrompt`, the caller's prompt unchanged, and `skills`, which is `()`.
  `prompt` holds the same bytes as `originalPrompt`. A script that exports
  `SCHEMA_VERSION` 3 refuses as `unsupported_version`, exit 3. Export 4, and
  read `request.originalPrompt` where the script analyses the task. The
  shipped `llm.rhai` sends `originalPrompt` to its classifier. The JSON routing
  notice gains the member `skills`, which is `null`.
- Check the evaluate frame before the worker receives it. The frame bound is
  38,541,312 bytes, and every request within the public bounds fits it. A
  larger frame refuses as `malformed_input`, stage `cli`, exit 2, and the
  refusal names the largest members. Only a very long kind, working directory
  or task-file path can pass the bound.
- Add `ravel skills resolve` for local skill sources. The settings file accepts
  a `skills` object, with `schemaVersion` 1, `sources`, `mandatory` and
  `resolutionTimeoutMs`. Ravel copies each local source into an immutable
  snapshot under `~/.cache/ravel/skills/v1`, publishes a directory descriptor
  and prints the loading instructions. `--json` prints one object. With
  delivery disabled, the command prints nothing and creates no cache. The
  snapshots and descriptors stay after the session, after a change or removal
  of the source and after a change of the settings. Ravel has no collector
  and no prune command. A source is a local directory, and its `type` is
  `local`. Another `type` refuses as `settings_invalid`, exit 2, at
  `skills.sources[N].type`. The remedy tells the owner to make any checkout
  with a tool outside Ravel. Ravel runs no VCS command and makes no network
  request for a source.
  Two mandatory references that reach one retained file refuse as
  `skill_mandatory_invalid`. A link to another spelling of `.git` or `.jj`
  refuses as `skill_resource_invalid`. A source that holds the cache path
  refuses as `skill_access_unavailable`, also before the cache exists.
- Deliver skill directories in `start-session`. With delivery enabled, Ravel
  resolves the sources after it reads the settings, the inputs and the entry,
  and before the worker. `request.prompt` holds the discovery
  instructions, the line `Caller task` and the caller's bytes, unchanged,
  between two delimiter lines with a random nonce. `request.originalPrompt`
  keeps the caller's prompt, and `request.skills` holds `descriptorPath`,
  `sources`, `directories` and `mandatory`. The managed process and each
  harness run receive `RAVEL_SKILL_DIRECTORIES`. That value replaces an
  inherited one, and a nested `start-session` gives its own value only to its
  own managed process. The JSON routing notice gives the `skills` object
  with prompt byte counts and digests. A prepared
  prompt over 1 MiB refuses as `skill_limit_exceeded`. A source that overlaps
  the directory of the configuration entry refuses as
  `skill_access_unavailable`. So does a source that holds the inherited
  `RAVEL_EXIT_FILE`, before capture and also in `skills resolve`. The example
  `harness-table.rhai` gives its lead harness each snapshot root.
- Check each local capture and each cache object. A source that changes while
  Ravel copies it refuses as `skill_source_changed`, with a remedy to try
  again. Ravel reads back each copy, and names that the filesystem of the cache
  cannot keep apart or spell exactly refuse as `skill_resource_invalid`. A run
  that finds an object with the same name reads it again in full, and a
  tampered object refuses as `skill_cache_corrupt`. Ravel examines each
  directory on the path to the cache and keeps the cache open while it writes.
  An unsafe or changed path refuses as `skill_cache_unavailable`. A failed removal of its own
  temporary directory after a successful run refuses as
  `skill_cleanup_failed`, exit 5. A cache directory or a temporary directory
  that another writer replaces during the run refuses as
  `skill_cache_unavailable`, and cleanup leaves the replacement in place. A
  link that the source filesystem resolves and the cache filesystem does not
  refuses as `skill_resource_invalid`.
- Bound each skill resolution. At most 16 sources, 256 search directories and
  256 mandatory files can be configured. A mandatory file has at most 65,536
  bytes, and a regular file 16 MiB. One source has at most 128 MiB and 20,000
  entries, and all sources together 512 MiB. The descriptor and the discovery instructions
  each have at most 1 MiB. A larger value refuses as `skill_limit_exceeded`,
  exit 3, with the value, the bound and the subject. Ravel never truncates or
  omits guidance to meet a bound.
- Enforce `skills.resolutionTimeoutMs` for capture, checks and publication. A
  resolution that passes it refuses as `skill_resolution_timeout`, exit 124,
  with the deadline and the active source and operation. INT, TERM or HUP
  during a resolution refuses as `skill_resolution_cancelled`, exit 128 plus
  the signal number. Ravel removes its staging and raises the same signal
  again. The signal wins over another refusal, which the report keeps. Both
  `skills resolve` and `start-session` apply these rules.
- Flush the copied files of a snapshot with one device flush before
  publication. On macOS each file had its own full flush, at about 5 ms for
  each file. A resolution of 2,000 small files took 10 seconds and now takes
  less than 1 second.
- Refuse a settings file that repeats a member name in any object, as
  `settings_invalid`, stage `cli`, exit 2. The `location` names the repeated
  member.
- Narrow the sandbox home of `task harness:smoke:claude` and
  `task harness:smoke:codex`. The home links one sign-in path from the real
  home: `Library/Keychains` for Claude Code on macOS,
  `.claude/.credentials.json` on Linux and `.codex/auth.json` for Codex. A
  Codex run sets `CODEX_HOME` to the sandbox `.codex`. A Claude Code run
  refuses before any launch of the harness when the environment holds
  `CLAUDE_CONFIG_DIR`, `CLAUDE_SECURESTORAGE_CONFIG_DIR`,
  `CLAUDE_CODE_PLUGIN_CACHE_DIR`, `CLAUDE_CODE_PLUGIN_DIRS` or
  `CLAUDE_CODE_PLUGIN_SEED_DIR`. A Codex run refuses a `CODEX_HOME` in the
  real home.
- List the links and the configuration directory of each smoke run. Fail the
  run when the harness replaces the sign-in link. `task harness:smoke:test`
  proves each refusal with fake harnesses in a fake real home.
- Add `task smoke:pair OLD=<executable> NEW=<prefix>` for macOS. It runs an
  installed Ravel 1.1 release and the installation under `NEW` at the same
  time, with fake managed programs. The 1.1 release makes a native-only
  launch, and the new installation makes a directory launch. Each run has its
  own temporary home, and `sandbox-exec` denies both runs the real home. The
  task also checks that 1.1 refuses settings with `skills` with status 2. It
  fails when the installations or the real Ravel settings and cache change.

## v1.1.0

<!-- tc: off because the notes of published releases stay as they were published -->

- Correct five failure paths. Only the behaviour after a failure changes. The
  command-line arguments, the owner configuration and the results of a
  successful session stay the same.
  - Ravel keeps a cancellation when the wait for the managed process fails.
    It also keeps the cancellation when the reap of that process fails.
  - If Ravel cannot check that it reaped the policy worker, the session stops
    before the managed process starts.
  - After Ravel acquires only some of the resources for a session, it reports
    each failure of the cleanup that follows.
  - The terminal recovers after the exec of the managed process fails.
  - When its process starts, Ravel checks each signal and terminal
    transition.
- Add the field `operationReports` to the JSON notice that `--json` prints. The
  field is an array of the reports that Ravel kept while it supervised the
  managed process. The array is empty when Ravel kept no report.
- Reword the help text of `ravel end-session`. The LLM sends the result, and
  Ravel keeps the first result that it receives. The behaviour does not change.
- Describe `--policy-env` in the help text of `ravel start-session`.
- Add the book, a user guide for Ravel. Each release publishes it on GitHub
  Pages.
- Measure Ravel on aarch64 macOS and aarch64 GNU/Linux. The x86-64 GNU/Linux
  target runs only under emulation. The measurements of that target come from
  the emulation.

## v1.0.0

- Declare the two-verb public CLI stable: `ravel start-session` and
  `ravel end-session RESULT`, with opaque caller-owned results, owner policy
  routing and confinement behaving exactly as released in 0.1.0.
- Commit to semantic versioning for that CLI: compatible changes arrive in minor
  and patch releases; incompatible changes require a new major version.
- Ship the same matching front and private worker, generic SDK/examples and
  runtime notices as 0.1.0, with no source or behavior change.

## v0.1.0

- Introduce the independent Ravel session process manager with `start-session`
  and `end-session RESULT`, preserving opaque results and owner policy routing.
- Ship a matching front and private worker, generic SDK/examples and runtime
  notices without a Grove or host TypeScript runtime dependency.
- Add independent release tasks, exact three-target archives, installed-layout
  smoke checks, Linux glibc/CPU-floor controls and a tested Homebrew formula.
