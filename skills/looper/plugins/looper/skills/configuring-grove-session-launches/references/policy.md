# Grove launch policy in Ravel 2.1

## Identify the request

Grove resolves the first executable regular `ravel` in an absolute PATH
entry. It verifies the version once and uses the canonical path for launch
and completion. For a fresh installation use
`brew install linkuistics/taps/ravel`. For a move from separate Grove,
finish active sessions through their original executables before switching
links. Keep the old installation until you verify its replacement.

For a lifecycle session Grove runs this request in the working-tree root.

```text
ravel start-session --kind=KIND --task-file=TASK_FILE --task-id=HANDLE --prompt=MANDATE --exit-dir=LAUNCH_DIR
```

The mandate is Grove's instruction to the session. It names the leaf and
its kind skill. The configuration receives the kind, working directory,
prompt and task details. Grove supplies no settings override, parameter
or record path. The exit directory belongs to supervision.

`grove run KIND` supplies the kind, mandate and exit directory in its
staged working directory. It has no task file or task ID. Use a
noninteractive command. Grove supplies neither `--confine` nor
`--runtime-read`. The harness sandbox must protect the work and allow
access to the captured skills and writes to the temporary result directory.

Keep the mandate intact. It supplies the exact `ravel end-session` commands
without a session ID. After cleanup and verification, Grove interprets
`grove-continue` as the signal to continue and `grove-force-stop` as a stop
without completion. A standalone force-stop publishes no outputs. A finish
session first records teardown. Never replace a running session's commands.

## Find the active files

Ravel reads personal settings from `~/.config/ravel/settings.json`.
Keep one default script beside it, `config.lua` or `config.rhai`. Save the
other script and its helpers elsewhere. An explicit `--config PATH` selects
one script for a check. It leaves personal settings in force. Grove passes
no such flag. Check the effective default again from the launch directory.

For Lua, Ravel checks every ancestor from that directory to the filesystem
root, across repositories. Each `.ravel` needs a parent at or below a
physical path in `trustedProjectRoots`. The list starts empty. Trust lets
all current and future descendants choose commands. On `project_untrusted`,
inspect the named directory and confirm that authority with the owner.

The nearest `.ravel/config.lua` replaces the entire personal Lua script.
The nearest definition of each inherited `.ravel/skills` name becomes
available and wins the bare name. Even `--config` retains these trust and
skill checks. Rhai keeps personal discovery only.

## Try one Lua route

This example routes only `impl`. Use an empty test home or merge the
entries into the owner's files. Verify the sign-in, model ID and effort
on the chosen connection before a launch. The model here is from the
ChatGPT trial. The example grants no extra directories or decision runs.
Make Python 3.9 or later available to the writing checker. Its hook
can return silently if Python is missing.

Copy both example files into `~/.config/ravel/` in the test home.

- [settings.json](examples/settings.json) maps the harness name to
  the OpenCode executable and adapter.
- [config.lua](examples/config.lua) sets the route and applies
  `writing-in-controlled-english`. Each skill identifier joins the source
  name and the bare skill name with a colon.

`applied` gives session instructions and enables their hooks. `available`
offers skills on demand. A pattern such as `communication:*` offers the
remaining skills after application. `bare_names` lets the mandate load
`grove-impl` and lets that skill load `grove`. Listing a namespace there
alone delivers nothing. Each route field replaces its corresponding
default in full. Omitted fields with no default select nothing beyond
inherited project skills.

Before using another kind, give it a route and include its skill and
dependencies in the selection and bare-name map. For example, include
`design:*` and `design` for design work. That pattern includes the
experimental `decomposition-design`. Add `clarity-review` explicitly
before offering that optional kind. The Rhai starter tables omit it.

## Choose the connection

Prefer a subscription. Verify sign-in and billing at the service, including
title, summary and delegate calls. Check `accountWarnings`. A provider label
or a zero cost display cannot identify the paying account. Ravel holds no
model credentials. Keep API use within the owner's authorisation.

| Harness | Program and adapter | What to check |
|---|---|---|
| OpenCode | `opencode`, `opencode` | Give the full connection/model ID. Set any variant in `effort`. Check that the server loads the plugin and the experimental idle callback still permits a correction after upgrades. |
| Direct Claude Code | `claude`, `claude-code` | Keep hooks enabled and verify workspace trust. The trials left cancellation without a parent wake and input before the first verdict unproved. |
| Direct Codex | `codex`, `codex` | Check hook trust. After compaction confirm delegate instructions and access, pending write feedback and corrections. Check revised questions and final replies, particularly with late children or new input during a check. |

OpenCode 2.5.1 exercised all seven events with ChatGPT, Claude Agent and
Global Kimi Code. The latter two trials waited for the first delegate.
Claude Agent used a matching effort default and needs a signed-in local
Claude Code. These observations establish no per-request price. Mini
resume and in-place clear have only offline coverage. Keep direct routes
available. Direct Codex still has gaps even when preview accepts the hooks.

Rhai 2.0 used a command or wrapper for Gemini CLI. Replace its command
and arguments together. In an earlier Lua setup, remove an unused
`gemini-cli` adapter entry or change both program and adapter, for example
to OpenCode as above. Even an unused
obsolete adapter causes `settings_invalid`. Check every route, decision,
wrapper and explicit run. Replace old prompt, directory, extension and home
options. Check trust and the account again. Preserve shared Google data.
A Gemini model remains possible. Gemini and paid OpenRouter connections
lack live trial evidence here.

A Lua `program` route passes skills through the prompt, even if the program
is a supported harness. Pass `ravel.prompt` for the prepared prompt.
Applying hooks there gives `skill_hook_unsupported`. Use a `harness` route
with a capable adapter for required hooks. For text alone, make the skill
available. Remove duplicate legacy writing registrations with the owner.

## Move installed sources

Homebrew links sources at `$(brew --prefix)/share/ravel/skills/ID` to
`$(brew --prefix ravel)/libexec/skill-sources/ID`. The seven IDs are
`looper`, `communication`, `process`, `design`, `engineering`, `requirements`
and `research`. Preserve unrelated sources. Ravel captures local files
without fetching them. No native copy is necessary.

- Replace `grove-core` with `looper` and `writing` with `communication`.
  Update IDs, absolute paths, mandatory files, selections and bare names.
  Remove stale aliases. Inspect the installed names before reusing a list.
  In `looper`, replace `configure-grove` with `configuring-grove-session-launches`.
- Include `process` for `recording-decisions` (formerly `decision-records`),
  `writing-specs` and `maintaining-the-glossary`. Include communication for
  `communicating-clearly` and `asking-a-person-to-decide`. The old
  `technical-communication` is now `writing-in-controlled-english`.
- Under Lua, omit `skills` in settings for defaults or use
  `skills.schemaVersion` 2. Local `sources` **add** namespaces. An empty
  array keeps installed sources. Repeating an installed namespace causes a
  conflict. Set `defaults` to false to exclude installed
  sources. Real namespace directories in `~/.config/ravel/skills` and
  inherited project skills still count. Move mandatory reads to `applied`.
- Under Rhai, omit `skills.sources` for installed sources. With
  `skills.schemaVersion` 1 an explicit array **replaces** the whole list.
  An empty array disables delivery. Each local record needs `id`, `type`
  set to `local`, an absolute `path` and `roots`. Include the existing
  `skills` and `craft` roots as needed. For example, `process` uses
  `craft`. A mandatory writing file now has `source` set to `communication`
  and `path` set to `craft/writing-in-controlled-english/SKILL.md`.
  Rhai delivers directories and ordered mandatory reads without hooks.

## Keep or migrate a Rhai policy

Find the examples independently of the skill directory. A captured copy
contains only its source.

```sh
policy="$(brew --prefix ravel)/libexec/ravel-policy"
cat "$policy/README.md"
printf '%s\n' "$policy/examples/grove-static"
```

Use the printed absolute path in the import below. Keep
`examples/static.rhai` beside `examples/grove-static.rhai`. Relative imports
resolve from the importing file. Replace paths into the separate Grove
installation. Remove the old provenance and review wrappers, including
imports of `provenance`, `grove`, `examples/review` or `examples/grove-review`.
They can cause `config_import_failed`. Route each `review-*` by kind.
Old creator lines have no effect.

```rhai
import "/absolute/path/to/examples/grove-static" as grove;
export const SCHEMA_VERSION = 4;
export const VERSION = "my-config 1";
fn select(request, context) { grove::select(request, context) }
```

The static table needs wrappers and models that the owner supplies.
Copy both files to edit the routes. Each wrapper must exec its harness,
pass `request.prompt` intact and allow reads of the selected snapshot
roots. Use `request.originalPrompt` for task analysis.

Alternatively, copy `sample/config.rhai` from that policy directory to an
absent personal entry and edit the copy. It imports nothing. Review Codex
`--ask-for-approval never` and `default_permissions=:danger-full-access`.
Both interactive harnesses gain the main repository in a secondary jj
workspace. The standalone `release-notes` route needs a caller-supplied
`codex-headless.sh` input. Its helper uses `--sandbox workspace-write`.

The sample maps kinds to roles and efforts in `ROUTES`. Without
`.ravel-choice` it uses `claude-led codex-sol`. In the checkout root, a
file containing `codex-led high-effort` replaces that default for every
lifecycle launch until changed. Use exactly one of `codex-led`,
`claude-led`, `codex-design-claude-impl` or `claude-design-codex-impl`.
Repeat any desired `codex-sol` or `high-effort` modifiers. Separate names
with whitespace. The file offers no new command or argument. The sample
reads up to 4,096 bytes in the launch directory only.

## Verify routing and repair failures

Read trusted code and imports before use. Personal settings also control
`timeoutMs` (1,000 to 600,000, default 30,000), `contextBytes`,
`configEnv` and `budgets`. Keep the minimal environment. Grant only names
the script reads. Never grant `GROVE_LAUNCH_DIR`. Unknown settings such
as `stateDir`, a top-level `sources` or the wrong skills schema give
`settings_invalid`, exit 2.

For the Lua example, run these commands in the target directory.

```sh
ravel inspect-config --kind impl --json
ravel preview-session --kind impl --prompt probe --json
```

Inspection loads the table without calling route functions or harnesses.
Preview evaluates one request. It writes snapshots and a delivery record
and can run deciding harnesses, use tools and incur charges. It never
starts the selected session. Use representative task, prompt and context
inputs where selection needs them. Keep the exact prompt in the report
private. Check the command, applied writing skill, available skills,
bare names, seven hooks and limitations. A preview cannot prove runtime
behaviour. Check every affected kind, choice and provider pair.

For Rhai the Lua commands give `command_language_unsupported`. Check
`ravel skills resolve --json` for directories. To verify execution for
either language, use a disposable HOME with authorised imports, settings,
choice files and test inputs. The installation's shared sources remain
visible. Put executable stand-ins on a private PATH. Have each record its
arguments and finish through the absolute installed `ravel end-session`
with a test result. Adapt absolute commands and wrappers explicitly.
Never use production prompts. Identify fixture changes in the report.
`start-session` really launches the command. A live model test needs
separate authority.

With a Ravel source checkout, the optional command from its root is
`mise exec -C looper -- task ravel:policy RAVEL=/absolute/path/to/ravel RAVEL_RUNTIME=2.0`.
It checks the Rhai assets with stand-ins. The installed checks above
need no checkout.

A routing refusal exits 3 and leaves the leaf live. Read the code and
remedy. Supply an absent policy for `config_missing`. Correct an unoffered
choice or add the intended route for `kind_not_routed` or the Rhai
starter's `incomplete_mapping`. Never hide a missing decision with a
catch-all. Restore a missing directory for `skill_source_missing`. Correct
the identifier or restore its source for `skill_not_found`. Resolve
`skill_bare_name_conflict` by narrowing the names that answer. Never
drop a required source to make a launch pass. Verify the repaired policy
before rerunning `grove` on the live leaf.
