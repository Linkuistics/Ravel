# opencode-trial-driver-k235

## Goal

Provide the isolated opt-in launch, decision and account trial that
opencode-trial-k229 will use.

## Context

Use the pinned program, the launcher trial scripts and the Lua harness
trials in the skill discovery specification. Read the account and event
requirements of opencode-trial-k229 before building the driver.

## Done when

- Supply the Taskfile trial and its offline test. Use private home and
  XDG roots with no links to real data. Report the version, model,
  service and observations outside the repository. Keep stand-in results
  separate. Give opencode-trial-k229 the command and outstanding observations.
- Exercise the subscription connections with substitutes, including the
  local Claude Code dependency, expired login, conflicting API settings,
  auxiliary requests on another service and an account change. Test a
  fault that each new check detects. Launcher checks pass without an account.
  The delivery cases and both blocks belong to opencode-trial-events-k239.

## Decisions (running log)

The private account lifecycle, Mini and headless decision can be exercised
through the real launcher independently of Mini's multi-turn controls.
The latter need their own fixtures, observation of the terminal and sender,
and a fault for each delivery case. Keep them in a flat sibling under the
same harness brief, before the real trial. Both contribute to the root's
real harness test seam.

Use a fresh login per trial. The other trial wrappers link a sign-in
store, which the OpenCode contract forbids. Keep a positive check of
the selected credential separate from the operator's comparison of
each request with sender traces and service usage. Missing evidence
leaves the fact unproved even on a successful launch.

OpenCode 2.5.1 reported its private roots through `debug paths` and
the effective reader permissions through `debug agents --standalone`.
Test these in addition to checking the filesystem. Compare the same
credential before and after use. Keep the operator's account comparison
separate from that identifier. Require separate approval for OpenRouter
and confirmation of terms for Google.

## Verification and limits

The launcher's `NEXTEST_TEST_THREADS=4 mise exec -- task check` passed.
The build without Rhai passed 539 tests and skipped 30. The default
build passed 943 and skipped 49. Each passing test from the first
build also passed by name in the second. SHA-256 matched before and
after for 3,924 regular files in launcher outside target and .ruff_cache,
including the scripts, fixtures, manifests and lockfile. Ruff and strict
Pyright passed on both Python files.

The offline trial ran 39 cases. All 36 earlier cases retained their
outcome. The new controls covered Google terms, changed arguments
and missing second input. The path and second-input faults each
produced a false success before the corresponding check was added.
The account-change control checked that the next run never started.
The executable faults test these claims directly. A fresh read cannot
establish sender receipt or billing, which need the real trial.

The pinned OpenCode reported the expected version, isolated paths and
reader permissions without a login. Synthetic credentials let me inspect
the listing shape. A synthetic Kimi entry did not appear in the listing.
Confirm the live integration ID and membership login in opencode-trial-k229.
Keep a refusal open. Claude Code's macOS sign-in, the sender traces and
each actual account remain unproved. No real sign-in or model call ran.
The launch and account steps are in launcher/scripts/opencode-trial.md.
The remaining delivery controls belong to opencode-trial-events-k239.
