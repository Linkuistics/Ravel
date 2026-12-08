# configure-grove: intended semantics

This record states what the skill `configure-grove` makes an agent do, what it
forbids the agent, and what it leaves the agent free to do. The agent is any
session that installs, inspects, recommends or edits the owner's launch policy
for Grove. The skill is not the skill of a session kind. A review compares
each cleanup of the skill with this record. A change that would make the
record false is substantive, and the owner decides it.

The record states the rules of the snapshot text. The cleanup of
`looper-kinds-k99` converted the three files by the writing rules. Then it
added openings and explanations of Grove's names, and it repaired four
broken links. It changed no rule.

## Sources

- **The original text.** The snapshot commit `d6f362ff` on `main` holds it,
  at `looper/plugins/grove/skills/configure-grove/`: `SKILL.md`,
  `references/policy.md` and `references/model-selection.md`. That commit
  holds Grove's `main` at commit `a0e7825e`, the release commit of Grove
  v22.15.0. Commit `f8ca3a1d` moved the files to
  `skills/looper/plugins/looper/skills/configure-grove/`, and it changed no
  byte.
- **Upstream.** The skill adapts no upstream prose.
- **Changes before the cleanup.** None. The conversions are the first commits
  of `looper-kinds-k99` for these files.
- **Dependencies.** The skill describes the installed Ravel 2.0.0 and Grove.
  It names Grove's files outside the skill: the sample policy
  `assets/ravel-policy/sample/config.rhai`, the examples under
  `assets/ravel-policy/examples/`, the Taskfile target `ravel:review`,
  `docs/USAGE.md`, `docs/specs/codex-skill-provisioning.md` and
  `docs/grove-provider-evidence.md`. In this repository they are under
  `looper/`.

## Purpose and when the skill applies

The skill makes the agent configure the owner's launch policy from the work
that each task must perform. The launch policy decides, for each kind of Grove
session, the harness command, the model and the effort. The agent applies the
skill to install, inspect, recommend or edit that policy. It also applies it to
choose an arrangement for one checkout, or to remedy a refused launch.

The skill needs no selected leaf. It does not open, retire or complete a Grove
session.

## The model that the skill teaches

- Grove has no launch configuration. It finds `ravel` on PATH, and it runs
  `ravel start-session` for every session, a lifecycle session and
  `grove run KIND` alike.
- Ravel reads the owner's Rhai configuration. Three files decide the rest:
  - `~/.config/ravel/config.rhai`: the command of each kind and its labels.
  - `.ravel-choice` in a working-tree root: the options that one checkout
    uses.
  - `~/.config/ravel/settings.json`: the bounds, the grants and the skill
    sources.
- A `config.kdl` or `.grove.kdl` from an earlier release is never read.
- Grove admits stable Ravel 2.x from 2.0.0. An incompatible first executable on
  PATH refuses, and Grove does not fall through to another copy.
- Homebrew installs Grove's core skills and the five domain packs, and it links
  each into Ravel's default skill directory. Ravel adds the locations of those
  sources to each launch prompt. No native copy is necessary.
- A `skills` object with `sources` in the settings replaces the default
  sources. An empty list turns delivery off. Ravel 2.0.0 refuses a top-level
  `sources` key as `settings_invalid`. A missing source refuses as
  `skill_source_missing` before any configuration code runs, and the leaf
  stays live. Ravel runs no `git` command and makes no network request for a
  source.
- Ravel has no verb that inspects routing, and none that installs anything.
  `start-session` launches the selected process, and it is never a dry run.
- Selection runs trusted code. A Rhai selection can read files, but it writes
  none and launches no process. The next real launch evaluates the policy
  afresh. Tree commands consult no policy.

## What the skill makes the agent do

### Establish the effective policy

- Run `ravel --version` and `ravel start-session --help` with the PATH of the
  Grove invocation.
- Read `~/.config/ravel/config.rhai` and its imports. Read the selection code,
  the settings, the wrappers and the `.ravel-choice` of the relevant checkout.
- Run `ravel skills resolve` to see the sources that a launch receives.
- Inspect a wrapper or a harness profile that supplies the model or the
  effort. The labels are the owner's assertion, and the argv proves only the
  invocation.
- Read the installed `grove-<kind>` skills and their named family files for
  the kinds in question. For a project-specific recommendation, also read the
  task description, the brief chain, the acceptance criteria and the project
  instructions.
- For execution evidence without a paid model, use temporary fake agents on an
  isolated PATH.

### Install a missing policy

- A request to install a missing policy authorises two steps: copy Grove's
  readable sample into the personal path, then edit the copy.
- Explain the sample's arguments, which disable approvals and enable full
  access, when configuring a first launch. Keep the permission choices that the
  owner intends.

### Choose model and effort together

- Use `references/model-selection.md` for model-selection work.
- Infer the user's priorities of quality, time and usage from the request and
  the existing policy. Ask only where the unresolved trade-off would change the
  recommendation.
- Give more effort for higher abstraction, a higher cost of error or both.
  Account for downstream rework and the strength of verification.
- **Every review uses a model from a different provider than the producer of
  the reviewed artifact.** This is a hard eligibility constraint, including
  for explicit model choices. Different models or harnesses from one provider
  do not satisfy it.
- Before a provider change, establish the actual creator of each affected
  pending review, from its `**Creator:**` line or from the human. Resolve
  unknown provenance first.
- Keep deliberate provider diversity in research pairs.
- Give a concrete comparison. It names the task or kind, the current and the
  proposed model and effort, the reason, and any condition for a stronger
  choice.
- Tell published measurements, reported experience and inference apart.

### Make the change at the right scope

- A recommendation presents the proposed mapping and the exact edit, and does
  not activate it.
- A change for every checkout edits the policy file. When only models and
  effort change, the agent keeps the program, permission, approval and
  sandbox arguments. It shows every kind that the edit affects.
- A change for one checkout writes `.ravel-choice` in that working-tree root.
  It names options that the policy already offers. The file replaces the
  policy's default selection whole, so it names again any default modifier to
  keep. The choice is kind-wide and persistent for that checkout. A selection
  that the policy does not offer needs a policy edit first, and that edit
  needs authorisation for every checkout.
- A change for every launch edits the settings file.
- A request to apply or create a change authorises that scoped edit. The agent
  reports the affected scope and how to undo it.

### Verify and report

- Keep the original bytes. Compose the complete candidate, write a temporary
  file in the same directory and rename it atomically. Keep file permissions.
  Edit the target of a symbolic link.
- Keep the changes to a provider pair together, because a running loop
  evaluates the policy afresh at its next launch.
- Exercise every affected kind and checkout through the real installed Ravel,
  with temporary fake agents. Compare the actual argv and route with the
  intended mapping.
- Use `task ravel:review RAVEL=/absolute/installed/ravel` for Grove's shipped
  assets. An owner policy needs fixtures for its own imports and wrappers.
- When verification fails, repair the change or restore only the agent's own
  edits. Report any remaining failure.
- Return the changed paths, the effective mapping from kind to model and
  effort, the verification results and the remaining uncertainties. State
  that the next launch takes the new policy, and that a running session keeps
  its model.

### The mechanics in `references/policy.md`

- Grove resolves the first executable regular `ravel` in an absolute PATH
  entry, canonicalises it and verifies its version once. A missing Ravel names
  `brew install linkuistics/taps/ravel`.
- The file states the public request of a lifecycle session and of
  `grove run KIND`, what `select` receives, and that `grove run` passes no
  `--confine` and no `--runtime-read`. A `grove run` command must be
  noninteractive. The harness sandbox is its only boundary, and it must permit
  writes in the system temporary directory.
- The ending commands are `ravel end-session grove-continue` and
  `ravel end-session grove-force-stop`. Neither takes a session ID. Grove reads
  continue as completion and force-stop as a stop without completion.
- The agent installs a policy by a copy of the sample to an absent personal
  entry, and keeps an existing configuration. The file names the sample's
  routes, arrangements, modifiers and default. A missing route refuses, and a
  wrapper must exec its harness.
- `.ravel-choice` names offered options, separated by whitespace. It must hold
  exactly one arrangement, and it introduces no program or argument.
- Explicit `--config` and personal imports run with the owner's authority.
  The agent authorises imported code before activation.
- The file names the keys of `settings.json`. Unknown keys refuse as
  `settings_invalid`, exit 2. `stateDir` is an obsolete unknown key.
- Policy evaluation runs with a minimal environment. The agent grants through
  `configEnv` only the names that the selection code actually reads.
- To verify an owner policy, the agent builds an isolated temporary HOME with
  the complete policy, its authorised imports, settings and choice file. It
  puts fake agents on a private PATH that record argv and end through the
  installed Ravel. It covers every changed kind, choice and provider pair.
- A policy that uses absolute commands or wrappers needs an explicit fixture
  adaptation, because PATH alone cannot replace those programs.
- When selection reads the prompt or the context, the agent verifies the
  requested prompt and context too. It inspects the selection before the
  fixtures run, because selection reads trusted files. It verifies the actual
  selected command and arguments.
- A refused launch exits 3, and the leaf stays live. The agent reads the
  policy code and the remedy, and it repairs the source. Then it verifies
  with fixtures and reruns `grove`.
- For the five `review-*` kinds, the example `grove-review.rhai` parses one
  `**Reviews:**` line and its adjacent `**Creator:**` line. It selects a
  provider that differs from the finishing creator's origin. The line has two
  current forms: `recorded <canonical JSON>` and `declared <provider>`. The
  legacy form `run <HARNESS_DISPATCH_RUN_ID>` belongs to the original v22
  driver alone.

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
- Verify each pairing of producer and review under every selection that a
  policy offers. Verify pending reviews against their `**Creator:**` lines.
- A policy that enforces the pairing at launch needs the reviewed artifact's
  creator and that creator's actual model provider. It identifies the
  underlying provider, not a gateway.
- A selector that hands the prompt to a deciding agent must keep that agent
  from executing the task or changing the tree. That is the policy owner's
  job.
- A learned selector needs comparable outcomes and an approved menu. Its
  probability is a classification signal until held-out outcomes show
  calibration.
- A fallback says so in its `reason`, and it satisfies the same provider
  constraint. When none does, the policy refuses with an actionable remedy.

## What the skill forbids

- Editing a `config.kdl` or `.grove.kdl`, or expecting a converter.
- Overwriting an existing policy with the sample.
- Imposing a ceiling of high on effort, or assuming that all tasks of one kind
  need equal reasoning.
- Activating a change that would violate provider separation for a review.
- Putting dated model rankings into the reusable skill.
- An unauthorised relaxation of permission, approval or sandbox arguments.
- Granting `GROVE_LAUNCH_DIR`, because it carries session authority.
- Overwriting concurrent edits.
- Removing a source from the settings only to make a launch pass.
- Adding a catch-all route to hide a missing owner decision.
- Writing a `**Creator:** declared` line on behalf of the owner, or inferring a
  missing creator from today's producer route or an earlier attempt.
- Copying legacy run IDs or receipts from other reviews, history or a store.
- Passing production prompts to fixtures, or presenting a fixture run as an
  evaluation of the unchanged original policy.
- Inventing a Grove hook or a task-file field for selection.
- Turning a pipeline's "Standard" or "Max" label into a single CLI flag.
- Applying an explicit review choice that conflicts with provider separation.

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

## Readings that the cleanup settled

- **The four broken links.** The links to `docs/USAGE.md`,
  `docs/specs/codex-skill-provisioning.md`, `assets/ravel-policy/README.md`
  and `docs/grove-provider-evidence.md` climbed to Grove's repository root.
  After the move to `skills/looper/`, they reached nothing. They now climb to
  the repository root and enter `looper/`. Each target exists, and the anchor
  `usage-directory-route` exists in `looper/docs/USAGE.md`.
- **A lifecycle session and `grove run`.** The text now says that a lifecycle
  session works on a leaf of Grove's task tree. It also says that
  `grove run KIND` runs one standalone job of a kind, with no leaf. `references/policy.md` says that
  `grove run` has no task file and no task identity.
- **The mandate.** The text now explains it as Grove's instruction to the
  session. In a lifecycle session, the mandate names the session's leaf, as
  the common skill says. A `grove run` job has no leaf, so its mandate names
  none. `looper/docs/USAGE.md` calls the prompt of every route the mandate.
  The integration `looper-kinds-k175` scoped the leaf to a lifecycle session.
- **The example for review routing.** `model-selection.md` named
  `examples/grove-review.ts`, the example for Ravel 1.x. The skill admits only
  Ravel 2.x, and `policy.md` names `examples/grove-review.rhai`. The
  integration `looper-kinds-k175` repaired the reference.
- **The `proof` and `copy-edit` kinds.** The text now names them as kinds of
  the writing pack, with what each does.

## Names that changed

| Original name | Name now | Where |
|---|---|---|
| "an operator skill, not a task kind" | "for the person who operates Grove, and it is not the skill of a kind" | `SKILL.md`, the opening |
| "resolves the independently installed `ravel`" | "finds `ravel`, which is installed apart from Grove" | `SKILL.md` |
| "the PATH of the Grove invocation" | "the same PATH that Grove runs with" | `SKILL.md` |
| "core and the five domain packs" | "Grove's core skills and its five domain packs of skills" | `SKILL.md` |
| "argv" | "the argument list (argv)" | `SKILL.md` |
| "their named family files" | "the family files that they name", with what a family file holds | `SKILL.md` |
| "that seam" | "that test setup", with what a producer and a reviewer are | `SKILL.md` |
| "Tree verbs" | "Grove's tree commands" | `SKILL.md` |
| "staged cwd" | "staged cwd, the working directory that Grove prepares for it" | `policy.md` |
| "fixed model tiers" | "set tiers of models" | `model-selection.md`, by `synonym-rotation` |

The cleanup also added an opening to each file. The opening of `SKILL.md`
says what the launch policy decides and when the skill applies. The opening of
`policy.md` lists its sections. The opening of `model-selection.md` says what
it guides, and which section sends the agent there.

## The rule move

The design of `core-rules-move-k164` moves no text of this skill. The skill
puts questions to the human, as the design noted. The receiving skill for
talking with a person may bind it later. `looper-decisions-k100` can decide
whether the skill loads it.

## Open points

- **The skill no longer matches the launcher in this repository.**
  `proposals.md` gives the points and a recommendation. The launcher now
  embeds Lua and has two inspection commands, unreleased. Rhai 2.0.0 already
  has `ravel::run_harness`, so a selection can launch a harness within a
  budget.
- **Paths outside the skill.** The skill names Grove's assets and Taskfile
  target by paths relative to Grove's repository root. In this repository
  they are under `looper/`. How Ravel ships them is the decision of
  `pack-shipping-k12`.

## Pinned wording

- The folder's conformance manifest pins no rule of this skill.
- `looper/crates/grove/tests/plugin_fallback.rs` requires the token
  `ravel:review` in `SKILL.md`, as a known name that is not a skill. It is
  still there.
- No other test reads a phrase from these files. The scan of quoted literals
  reported only common words lost.
