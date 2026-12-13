# opencode-trial-driver-k235

## Goal

Provide the isolated opt-in trial that opencode-trial-k229 will use.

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
  fault that each new check detects, including the delivery cases and
  both blocks. Launcher checks pass without an account.
