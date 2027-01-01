---
name: configuring-grove-session-launches
description: Use when installing, inspecting, recommending or changing the harness, model, effort or skills for a Grove session kind, choosing a checkout arrangement, migrating a launch policy or diagnosing a refused launch.
harnesses: [any]
---

# Configure Grove session launches

Grove asks Ravel to start each session. The owner's launch policy chooses
the harness, model, effort and skills for the work that the session must do.
Use this skill to help the operator. It needs no selected task and does not
open, retire or complete a Grove session.

## Find the policy that decides this launch

Run `ravel --version` and `ravel start-session --help` with Grove's PATH.
Grove accepts stable Ravel 2.x from 2.0.0 and stops at the first incompatible
executable. These instructions cover **Ravel 2.1.0**. The unversioned
Homebrew formula installs `ravel`, `grove`, `grove-llm`, seven skill sources
and the policy examples together. `ravel@2` still supplies 2.0.0.

Start in the working-tree root for a lifecycle session. It works on one
task file, called a leaf. A standalone `grove run KIND` job starts in its
own staged directory without a leaf. Both use `ravel start-session`.

| Where to look | What to check |
|---|---|
| `~/.config/ravel/config.lua` | Lua is the primary language. Read the routes, skill selections and imported modules. |
| `~/.config/ravel/config.rhai` | Ravel still reads Rhai with 2.0 behaviour. Keep only one personal entry. With both, `config_conflict` stops discovery before either runs. |
| `~/.config/ravel/settings.json` | Check the harness entries, budgets and environment grants. Lua alone accepts project trust. The skill settings use version 2 for Lua and version 1 for Rhai. |
| Nearest trusted `.ravel/config.lua` | Replaces the whole personal Lua script. Check inherited project skills too. |
| `.ravel-choice` in the launch directory | Only a policy that reads it offers this choice. The checkout's file does not govern standalone jobs. |

Ignore obsolete `config.kdl` and `.grove.kdl` files. There is no converter.
Read [the policy guide](references/policy.md) for installation, migration,
examples, verification and remedies. Its instructions also work from a
captured skill directory.

For Lua, run `ravel inspect-config --json` first. Check the actual entry,
the harness adapter, invalid skills and predicted refusals even on success.
For Rhai, run `ravel skills resolve --json` to check the directories.
Read the `select` function in the script. Inspect the settings, choice
file, imports, wrappers and profiles. A provider label
states the owner's intent. Arguments show the invocation. Neither proves
the account, permissions or model the service used.

## Choose model and effort together

Read the installed `grove-<kind>` skills and the family files they name.
For a project, also read the task, ancestor briefs, acceptance criteria and
project instructions. A task name alone says little about difficulty.

Use [model selection](references/model-selection.md). Prefer subscription
connections wherever possible. Keep direct Claude Code and Codex available
alongside OpenCode. Infer the user's priorities for quality, time and usage.
Ask only when the answer would change the recommendation. Higher abstraction
or a costly error warrants more effort. Consider downstream rework and the
strength of verification. Do not cap effort at high or assume that every
task of one kind needs the same effort.

Grove routes a review by kind alone. It records no producer provider.
For separation, assign the review kinds to another model provider and
check each pairing. Two harnesses or models from one provider do not give
separation. Preserve deliberate diversity in research pairs.

Show each kind or task, current and proposed model and effort, the reason
and when a stronger choice would help. Separate published measurements,
reported experience and inference. Keep dated rankings in the recommendation.

## Make only the requested change

- For advice, show the mapping and exact edit without activating it.
- To install a missing policy, prepare and edit a copy of the chosen
  example. Preserve existing files. Explain the Rhai sample's full access
  and disabled Codex approvals before use.
- For a policy change, list every affected kind and checkout, including
  shared routes. Preserve program, sandbox, approval and permission choices
  when changing models or effort. Never relax them without authority.
- For one checkout, use offered choices. Keep any desired modifiers.
  Obtain authority before a wider policy edit. A project script can
  affect descendants. Never extend trust just to clear a refusal.
- For bounds and grants, edit personal settings. Never grant
  `GROVE_LAUNCH_DIR`. It carries session authority.

A request to apply a change authorises the scoped edit. Keep the original
bytes, follow symlinks to their targets and preserve permissions. Prepare
the complete change, including both sides of a provider pair. Publish each
file by atomic rename from the same directory. Refuse to overwrite concurrent
edits. Pause new launches during a change across files.

## Verify and report

Selection runs trusted code. The script can read files but cannot write
them directly. Lua can request a harness run through `ravel.run_harness`
or `ravel.decide`. Rhai uses `ravel::run_harness`. The setting
`budgets.harnessRuns` limits these runs and defaults to 0. Even during a
Lua preview, a harness can spend usage and use its permissions to write
files or run commands.

Before `ravel preview-session`, check for decisions that can use tools or
spend usage. Preview each affected Lua request when authorised. Check the
route, skills, limitations and prompt. Use isolated fake harnesses for Rhai
and for execution evidence. The optional checkout task `ravel:policy`
tests the Rhai assets. The [policy guide](references/policy.md) gives both
procedures. Tree commands prove nothing about routing.

Repair a failed change or restore only your edits. Report changed paths,
scope, effective mapping, checks, uncertainties, failures and how to undo
the change. The next launch evaluates afresh. A running session keeps its
model and its original ending instructions.
