# configuring-grove-session-launches: intended semantics

The skill helps an operator install, inspect, recommend, change or repair
the policy that selects a harness, model, effort and skills for Grove.
It also covers a choice for one checkout. It needs no selected leaf and
does not start, retire or complete Grove work. The owner decides changes
to these rules.

## Sources

The original three files came from Grove v22.15.0 at `a0e7825e`. Snapshot
`d6f362ff` holds them under `looper/plugins/grove/skills/configure-grove/`.
Commit `f8ca3a1d` moved them without edits. They adapt no upstream prose.
`looper-kinds-k99` clarified the instructions. `looper-decisions-k100`
removed mandatory provider separation and approved the release rewrite
in questions 13, 15 and 16. The owner approved the revised harness-run
wording in `configure-grove-rewrite-k287`. The removal of provider
evidence and the rename precede this rewrite.

The [combined release](../../../../docs/adr/the-programs-and-skills-ship-together.md),
[upgrade rehearsal](../../../../launcher/docs/package-upgrade.md),
[Lua contract](../../../../launcher/docs/specs/lua-configuration.md),
[skill delivery contract](../../../../launcher/docs/specs/skill-discovery.md)
and [trials](../../../../launcher/docs/skill-discovery-design-evidence.md)
govern the 2.1 instructions. The skill and its two references must work
from a captured source without a checkout. The reader finds examples
through the installed formula prefix.

## Establish the effective policy

- Check `ravel --version` and `ravel start-session --help` on Grove's PATH.
  Grove verifies the first executable regular file in an absolute PATH
  entry and keeps its canonical path. Stable 2.x from 2.0.0 is admissible.
  The new features require 2.1. The unversioned formula supplies all three
  commands. Keep active readers and their original ending commands intact.
- A lifecycle request runs at the working-tree root with a kind, mandate,
  task file, task identity and exit directory. A standalone `grove run`
  has no leaf or task details. It needs a noninteractive command in the
  staged directory. Its harness sandbox must permit skill reads and
  temporary result writes. Keep the mandate intact. The caller interprets
  the opaque result after cleanup. A standalone force-stop gives no output.
- Use one personal entry. Lua is primary and Rhai keeps 2.0 behaviour.
  Both defaults give `config_conflict`. A Lua project can replace the
  complete script and inherit skills by nearest bare name. Check all
  ancestors and the trust granted to descendants. Explicit script checks
  still use personal settings and Lua project skill and trust checks.
  Only Lua accepts `trustedProjectRoots`. Rehearse the switch and rollback
  in a disposable home. Switch or restore the script, imports and matching
  settings together while launches are paused.
- Read the effective script, authorised imports, settings, wrappers,
  profiles and checkout choices. Check actual arguments separately from
  labels, account and service behaviour. Inspect the installed kind skills,
  family files, tasks, briefs, acceptance criteria and project instructions
  relevant to the recommendation.
- Read the Lua table with `ravel inspect-config`. Check invalid entries,
  refusals, warnings, adapter and selection even on exit 0. For Rhai use
  `ravel skills resolve` for directories and read `select` in the script.

## Install or migrate

- A request to install a missing policy authorises preparing and editing
  a copy of an example. Preserve existing files and explain the Rhai
  sample's Codex permissions and its grants in secondary jj workspaces.
- The Lua example pairs an OpenCode harness entry with a static `impl`
  route. It applies the writing rules. Keep the dependencies from
  `looper`, `communication`, `engineering` and `process` available by bare
  name for every kind. Check Python in the harness environment. Extend
  routes and dependencies together. A route replaces each selection
  field it supplies. Apply hooks only on a capable harness.
  A command route uses the prepared prompt and refuses applied hooks.
- Use the seven installed sources. Replace old source IDs and paths,
  selections, bare names and mandatory references. Use the name table
  for each new source, root and name. Include the process
  skills for decisions, specs and glossary work. Lua settings version 2
  adds sources and can exclude installed defaults. Owner and project
  skills remain distinct. Rhai version 1 replaces defaults on an explicit
  list and disables delivery on an empty list. Directory delivery alone
  runs no hooks.
- Locate the Rhai sample and static pair under
  `$(brew --prefix ravel)/libexec/ravel-policy`. Move imports from Grove,
  retain sibling imports and replace obsolete review wrappers with kind
  routes. Supply real models and wrappers for the static table. Preserve
  the prepared prompt and grant reads of captured sources. The sample
  offers four arrangements and two modifiers. Its checkout choice replaces
  the default whole. Standalone jobs do not inherit the checkout choice.
- Prefer subscription connections and check auxiliary use and account
  warnings. Check the OpenCode connection for ChatGPT OAuth before use,
  including decisions during preview. Verify account and billing separately.
  Keep OpenCode and direct Claude Code and Codex routes. State
  the trials' limits. Migrate obsolete Gemini CLI settings, decisions and
  direct commands together. Preserve shared Google data. A model name
  cannot prove sign-in, billing or effective service settings.

## What the skill makes the agent do

### Choose model and effort together

- Use `references/model-selection.md` for model-selection work.
- Infer the user's priorities of quality, time and usage from the request and
  the existing policy. Ask only where the unresolved trade-off would change the
  recommendation.
- Give more effort for higher abstraction, a higher cost of error or both.
  Account for downstream rework and the strength of verification.
- **A review routes by its kind alone.** Grove records nothing about which
  provider produced an artifact. When the user wants a review on another
  provider's model, the agent routes the review kinds to it. Different models
  or harnesses from one provider do not give that separation. The owner
  removed the hard rule of separation in `looper-decisions-k100`, question 13.
- Keep deliberate provider diversity in research pairs.
- Give a concrete comparison. It names the task or kind, the current and the
  proposed model and effort, the reason, and any condition for a stronger
  choice.
- Tell published measurements, reported experience and inference apart.

### Make the change at the right scope

- A recommendation presents the proposed mapping and the exact edit, and does
  not activate it.
- Show the affected kinds and checkouts for every policy edit. Keep
  existing sandbox, permission, approval and program choices for a change
  of model or effort. Use only offered checkout choices. Preserve desired
  modifiers. Obtain authority for any wider change.
- A scoped request authorises that edit. Change grants and bounds in the
  personal settings. Grant only the environment names the script reads.
  Preserve permissions, original bytes and concurrent edits. Follow
  symlinks. Publish each complete file by atomic rename in its directory.
  Keep provider pairs together and pause launches across multi-file edits.

### Verify and report

- Selection runs trusted code. The script can read files but cannot write
  them directly. Lua can request a harness run through `ravel.run_harness`
  or `ravel.decide`. Rhai uses `ravel::run_harness`. The setting
  `budgets.harnessRuns` limits these runs and defaults to 0. Even during a
  Lua preview, a harness can spend usage and use its permissions to write
  files or run commands.
- Use `ravel preview-session` for authorised Lua evaluations. It can run a
  deciding harness, use tools, spend usage and write captures. It starts
  no selected session. Check the effective route, delivery, hooks, limits
  and prompt for each affected kind, choice and pairing.
- For Rhai or execution evidence, use the installed launcher with a
  disposable home, authorised inputs and stand-ins on a private PATH.
  Record arguments and a test result. Adapt wrappers and absolute commands
  explicitly. The checkout's optional Looper task `ravel:policy` uses
  `RAVEL_RUNTIME=2.0` for the Rhai assets.
- Read the refusal and remedy. Correct and verify the source before retrying
  the live leaf. Repair failed changes or restore only the agent's edits.
  Report paths, scope, effective mapping, results, uncertainties, failures
  and how to undo the change. The next launch evaluates afresh.

### The method in `references/model-selection.md`

- Evaluate a combination of harness, model and effort, and record its date,
  model ID, effort spelling, tool access, context needs and costs.
- Consult official documentation and independent evaluations, and open the
  original reports. Record the facts of each comparison.
- Compare cost and time per accepted task, including retries, reviews, human
  repairs and downstream rework. Report missing comparative evidence.
- Tell the kinds of work apart from the installed skill's obligations. They
  are features of the work, not set tiers of models.
- Treat effort as a control that is specific to each model. Keep an existing
  allocation for demanding tasks unless evidence supports a change.
- Identify review relationships from the task contracts: `review-X` examines
  what `X` produced, including the integrations before it.
- When the user wants provider separation, verify each pairing of producer
  and review under every selection that a policy offers. Identify the
  underlying provider, not a gateway. Nothing else verifies the pairing.
- A selector that hands the prompt to a deciding agent must keep that agent
  from executing the task or changing the tree. That is the policy owner's
  job.
- A learned selector needs comparable outcomes and an approved menu. Its
  probability is a classification signal until held-out outcomes show
  calibration.
- A fallback says so in its `reason`, and it keeps any pairing of providers
  that the user asked for. When none does, the policy refuses with an
  actionable remedy.

## What the skill forbids

- Editing a `config.kdl` or `.grove.kdl`, or expecting a converter.
- Overwriting an existing policy with the sample.
- Imposing a ceiling of high on effort, or assuming that all tasks of one kind
  need equal reasoning.
- Putting dated model rankings into the reusable skill.
- An unauthorised relaxation of permission, approval or sandbox arguments.
- Granting `GROVE_LAUNCH_DIR`, because it carries session authority.
- Overwriting concurrent edits.
- Removing a source from the settings only to make a launch pass.
- Adding a catch-all route to hide a missing owner decision.
- Passing production prompts to fixtures, or presenting a fixture run as an
  evaluation of the unchanged original policy.
- Inventing a Grove hook or a task-file field for selection.
- Turning a pipeline's "Standard" or "Max" label into a single CLI flag.

## What the skill leaves the agent free to do

- To infer the user's priorities, and to ask only where the answer would
  change the recommendation.
- To recommend any supported effort, including settings above high.
- To choose fixtures and a verification route that fit the owner's policy.
- To run a paid model call as a separate smoke test, when model access is
  uncertain and the request allows it.
- To tailor a checkout's choice or a kind's route to the specific task.

## Reasons that the skill gives

- A task name alone is a weak indication of difficulty.
- The labels assert what a command runs, and the argv proves only the
  invocation.
- A table from kind to command proves only the planned pairing. It does not
  change the identity of a past producer.
- A half-published change can launch, because a running loop evaluates the
  policy afresh.
- Repeated summaries of one vendor chart are one source, not corroboration.
- Per-token price alone does not show which model is cheaper.

## Checks

The Looper's plugin fallback test uses `ravel:policy` in `SKILL.md` as
a task name. The root release payload check exercises both installed Rhai
examples, previews the documented Lua route, checks common dependencies
by bare name and checks inline file links in the installation and the
captured skill.
