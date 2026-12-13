# harness-tools-k219

## Goal

Remove Gemini CLI from the owner's machine setup. Make the three new
programs available at known versions for the delivery checks.

## Context

- Follow the owner's machine configuration manual and `machine-environment`.
  The global mise bootstrap declared `brew:gemini-cli` and
  `brew-cask:antigravity-cli` when the owner confirmed the switch.
- The launcher pins its own programs. The local mise registry names `agy`
  and `opencode`. For `kimi`, check Moonshot's
  [current distribution](https://www.kimi.com/code/docs/en/kimi-code-cli/guides/getting-started.html)
  (`@moonshot-ai/kimi-code`) and its
  [migration guide](https://github.com/MoonshotAI/kimi-code/blob/main/docs/en/guides/migration.md).
  The old Python package has a different contract.

## Done when

- The owner's bootstrap plan no longer installs Gemini CLI. Remove only
  its machine package. Check resolution of `gemini` outside the launcher
  environment and identify any other copy before acting on it. Keep
  Antigravity CLI and verify `agy`. Leave shared `~/.gemini` content,
  credentials and the owner's other settings intact. Update the machine
  notes and report the result of `mac-check`.
- Pin and verify Antigravity CLI, Kimi Code CLI and OpenCode through
  mise in the launcher. Show which executables and versions its tasks
  resolve. Check help without sending a prompt. Record what needs a sign-in.
  Leave the old project pin to the removal of its last consumer.

## Notes

Preview the targeted change. Never run a bulk package prune. The project
pins must suffice without global installs of OpenCode or Kimi Code CLI.
Do not change the owner's active routes or sign in on their behalf.

## Decisions (running log)

**Machine scope.** The dry run with Homebrew automatic removal disabled
listed only `gemini-cli` 0.73.0 and its link in `/opt/homebrew/bin`.
It depends on Node. No installed formula reported a dependency on it.
Remove that formula and its bootstrap entry only. At home the first
`gemini` on the search path is a mise shim. Mise reports it inactive.
The launcher selects a separate 0.71.1 through that tool manager, which
stays until the last trial consumer goes.

**Launcher pins.** Use the stable releases that mise resolved on
2026-12-13. Use [Moonshot's npm distribution](https://www.kimi.com/code/docs/en/kimi-code-cli/guides/getting-started.html)
for `kimi`. The [migration guide](https://github.com/MoonshotAI/kimi-code/blob/main/docs/en/guides/migration.md)
distinguishes it from the old Python CLI. The guide to installation
allows Node 22.19.0, but the published 2.10.0 manifest requires at least
24.15.0. Pin Node 26.15.0, the current LTS from mise. Before these pins,
the launcher found the Homebrew `agy`, neither `kimi` nor `opencode`,
and an inactive Node shim. Keep the version and help check separate from
the paid trials and run it in a temporary home.

**Machine verification.** The bootstrap plan no longer lists Gemini CLI
and proposes no change to Antigravity CLI. At home `gemini --version`
reported an inactive shim and exited 1. The cask still supplied
`agy` 1.5.29. The digest of its executable stayed the same. The digest
of the live mise configuration matched the one-line removal preview
immediately after removal. During the launcher checks the cask advanced
independently to 1.5.30 and the machine configuration gained an unrelated
package. A fresh plan against that configuration again omitted Gemini CLI
and kept the cask. The Homebrew command reported 1.5.30.
The machine notes now cover the change in AI Dev Tooling and the report
in Machine Status. `mac-check` returned 1. The declared setup, global
tools and skill formulae passed. The CCC backup command timed out again
on a separate retry. Tracked configuration and the owner skill switch
need attention. Leave those settings and backup work with the owner.

**Launcher verification.** From the product root run
`mise exec -C launcher -- task harness:tools`. With only mise and
`/usr/bin:/bin` on the incoming search path and automatic installs
disabled, the task found these programs under the mise installs directory.

| Program | Executable relative to the installs directory | Reported version |
| --- | --- | --- |
| Node | `node/26.15.0/bin/node` | v26.15.0 |
| Antigravity CLI | `agy/1.5.30/agy` | 1.5.30 |
| Kimi Code CLI | `npm-moonshot-ai-kimi-code/2.10.0/node_modules/.bin/kimi` | 2.10.0 |
| OpenCode | `opencode/2.5.1/opencode` | opencode v2.5.1 |

All four help commands exited 0. Antigravity printed usage on standard
error. The task rejected a shadowing Homebrew command and a deliberately
wrong Node version. SHA-256 digests of the launcher Taskfile, mise.toml
and these four executables matched before and after the check.

**Access for real trials.** No prompt or sign-in was part of this check.
The [Antigravity subscription](https://antigravity.google/docs/cli/headless/)
needs the owner's cached login. Kimi needs a Kimi Code sign-in or a Kimi
Platform API key for a model at K3 or later. For [OpenRouter in OpenCode](https://opencode.ai/docs/providers/#openrouter)
the owner connects an account or supplies an API key to OpenCode.
Model access and skill behaviour still need the approved trials.

**Regression checks.** The launcher's `task check` passed the configuration
checks, 518 tests without Rhai, formatting, script and trial checks,
lint and terminal recovery. The default suite stopped when
`a_cleanup_failure_is_reported_when_the_deadline_stops_the_run` in
`rhai_harness_run` reached the 1500 ms selection deadline and returned
124 instead of 5. It passed alone. With `NEXTEST_TEST_THREADS=4`,
`mise exec -C launcher -- task test` passed all 922 tests it ran,
including that case, with 49 skipped. No deadline or test changed.
