# configure-grove-rewrite-k286

**Reviews:** configure-grove-rewrite-k180

## Goal

Try to break the Ravel 2.1 launch instructions as an operator or agent.
Work from the installed skill or its captured copy without a checkout.
Could a reader follow them faithfully and still change the wrong policy,
spend usage unexpectedly or launch without the intended skills?

## Context

Read the change for configure-grove-rewrite-k180 against its acceptance
criteria. Also read it against looper-decisions-k100 questions 15 and 16,
harness-contract-k221, the transition in package-upgrade-k241 and F3 in
combined-package-k272. Compare the skill and its references with three
sources. They are the intended semantics in
`skills/looper/docs/semantics/configuring-grove-session-launches.md`,
the installed policy assets and the launcher contracts for Lua and skill
discovery.

## Done when

- Assess whether a reader can identify the effective policy, preserve
  permissions and migrate the old examples, imports, wrapper, skill names
  and Gemini CLI route. Check how Lua and Rhai treat sources, trust,
  conflicts, inspection, evaluation and harness costs.
- Challenge the example routes and claims about subscriptions, direct
  adapters, dependencies and writing hooks. Distinguish what a preview,
  a capture and a live harness can demonstrate. Check the approved wording
  and whether the instructions are clear and effective for an agent.
- Assess what failures `skills/scripts/check-release-payload.py` can miss.
  Check the removal list in `launcher/scripts/rhai-module.paths` and the
  task markers in `launcher/Taskfile.yml`. Do they preserve the
  independent release checks and the intended isolation of Rhai?
- Report findings with concrete evidence and consequences for release.
  Place any warranted integration before release-k14.

## Notes

Use disposable homes and offline stand-ins. Leave live settings and
subscriptions alone. Review the artifacts independently and report
findings here. The integration session owns any repairs.

## Decisions (running log)

**The review read and probed, and it ran no check.** I read commit
`baab4a62` and the current skill, references, examples, semantics record,
policy README and release scripts. I compared them with the Lua, skill
discovery and configuration evaluation specs, the owner's decisions and
the trial evidence. No test, build, lint or release task ran.

**The probes used the producer's candidate in disposable homes.** I
extracted `ravel-v2.1.0-aarch64-apple-darwin.tar.xz` from
`launcher/target/candidate.l5EcVZ` into a private scratch directory. Its
SHA-256 has the prefix `58eb074f`, as in the producer's record. Each probe ran
with `env -i`, a disposable `HOME` and stand-ins on a private `PATH`. No
probe touched a live setting, a sign-in or a model service. The
candidate's skill sources predate the rewrite, so the probes used the
current example files.

**These claims hold.**

- The sentence on harness runs matches the owner's text from question 15
  word for word. F2 concerns its truth.
- The Gemini CLI remedy matches `launcher/crates/ravel/src/harness_entries.rs:156`.
  Each refusal code in the guide exists in the launcher source. The
  exception is `incomplete_mapping`, which the Rhai starter defines.
- The timeout range, the sample's permissions and choices, the README
  paths and the `ravel:policy` default match their sources.
- `launcher/scripts/release-upgrade.py:110` and `:236` test the documented
  Rhai import and the move from `writing` to `communication`.
- The 55 product skills have distinct bare names. So `design` can join the
  example with no bare-name conflict.
- The preview of the Lua example showed `openai/gpt-6.3-astra#high`, seven
  writing events, five OpenCode gaps and `service_selection`.
- Under a personal Rhai entry, Ravel ignored a `.ravel/config.lua` above
  the launch directory, as the guide says.
- The removal list and the Taskfile region keep `release:fresh`.
  `rhai-absent.sh` does not read the list. So the 2.1 release checks lose
  nothing now.

## Findings

The findings are in order of severity. F1 to F5 block the agreed
acceptance or carry a material risk. F6 is a risk for the later removal
of Rhai. F7 and F8 are optional.

### F1. The guide understates what the common skill needs

- Where: `references/policy.md:73-83` and `:133-135` of the skill, and
  the required set at `skills/scripts/check-release-payload.py:96-105`.
- Defect: The guide names `process` and `communication` as dependencies.
  It names `engineering` only as the home of `grove-impl`. The common
  skill `grove` needs engineering skills in every session. Its
  `references/execute.md:3` loads `maintaining-a-taskfile` at the first
  step of work. Its `references/execute.md:12` loads
  `supervising-delegated-work` before any delegation. Its `SKILL.md:136-139`
  loads `checking-a-repository-wide-claim` and `taking-a-measurement`.
- Scenario: A reader gives a `design` route its own `available` and
  `bare_names`, because a route field replaces its default in full. The
  reader lists `looper`, `design`, `communication` and `process`. Ravel
  launches the session. `maintaining-a-taskfile` answers no bare name, so
  the agent cannot load it. Nothing refuses, because Ravel does not read
  the prompt.
- Contract: The review asks whether a reader can launch without the
  intended skills. `launcher/docs/specs/skill-discovery.md:686` says that
  "A bare name outside the map names no skill of the session".
- Consequence: A session can run without required guidance, and no
  refusal warns the owner. This is a material risk to the intended
  result. State each namespace that the common skill needs. Derive the
  required set of the release check from the delivered skills, or check
  each skill that `grove` names.
- Verdict: `CONFIRMED` by reading. I observed no model session. The
  silent outcome follows from the spec.

### F2. The approved sentence on harness runs is false for a Lua decision

- Where: `SKILL.md:92-95`, `references/model-selection.md:96-98` and the
  semantics record at
  `skills/looper/docs/semantics/configuring-grove-session-launches.md:123-126`.
- Defect: The sentence says that Lua launches a harness "only through
  `ravel.run_harness`". It also says that a selection "writes none".
  `ravel.decide` requests its own adapted harness run
  (`launcher/docs/specs/lua-configuration.md:773` and `:835`). The
  deciding harness can read, write or run a command in `request.cwd`,
  "even during a preview" (`lua-configuration.md:387-400`).
  `model-selection.md` says that `ravel.decide` uses the budget. So the
  skill contradicts its own reference.
- Scenario: An agent searches a script for `run_harness` to find spend,
  and it finds none. The owner raised `budgets.harnessRuns` for another
  kind. The agent previews a kind with a decision. The deciding harness
  uses a run, can use tools and can incur a charge.
- Contract: The owner approved this text in `looper-decisions-k100`,
  question 15, and asked a review to read it. The root brief requires a
  check of secondary requests for unexpected billing.
- Consequence: The central safety sentence gives a false assurance about
  spend and writes. The budget clause stays true, and its default of 0
  limits the risk. The wording is the owner's, so the integration brings
  a new sentence to the owner. One form names `ravel.run_harness`
  and `ravel.decide`, and it says that a deciding harness can use tools.
- Verdict: `CONFIRMED` by reading.

### F3. One settings file serves two languages, and each refuses keys of the other

- Where: `SKILL.md:29-31` and `:104-106`, and `references/policy.md:37-41`
  and `:137-150`.
- Defect: The guide lists project trust and skill sources as settings
  with no language. It says that `--config` checks one script with the
  personal settings. It does not say that each language refuses keys of
  the other. With the candidate, a personal Rhai entry refused
  `trustedProjectRoots`, even an empty array, as `settings_invalid`, exit 2.
  It also refused `skills.schemaVersion` 2. A Lua script named with
  `--config` refused `skills.schemaVersion` 1. Rhai accepted `harnesses`
  with an adapter, and `budgets`.
- Scenario: An owner with `config.rhai` and a version 1 `mandatory` list
  prepares a Lua script. The check with `--config` refuses. An agent then
  changes the live settings to version 2, and every Grove launch refuses.
  A rollback that restores `config.rhai` and keeps `trustedProjectRoots`
  has the same result. The Rhai remedy lists the accepted keys, but it
  does not say that trust belongs to Lua.
- Contract: The root brief requires tested migration and recovery
  instructions. The skill asks for the undo steps of each change.
- Consequence: Each failure is loud and leaves the leaf live, but it
  stops every launch. This blocks the agreed migration and recovery
  guidance. Say which keys each language reads. Say that a switch or a
  rollback changes the script and the settings together. Test that
  change in a disposable home first.
- Verdict: `CONFIRMED` by probes with the candidate.

### F4. No step of the guide tells the ChatGPT sign-in from an API key

- Where: `references/policy.md:56-59` and `:85-90`, and the route at
  `references/examples/config.lua:7-8`.
- Defect: The example uses the OpenCode connection `openai`. That
  connection offers "ChatGPT OAuth, legacy Codex options and an API key"
  (`launcher/docs/skill-discovery-design-evidence.md:3849`).
  `accountWarnings` reports only environment variables. An empty list
  "proves nothing about a login"
  (`launcher/docs/specs/configuration-evaluation.md:917`). The preview of
  the example in a clean environment gave only `service_selection`. The
  guide says "Verify sign-in and billing at the service". It names no
  place or command for this connection.
- Scenario: The OpenCode sign-in store holds an API key for `openai`. The
  agent previews the example and sees no credential warning. Each launch
  of `impl` then bills the API at high effort. OpenCode also sends title
  requests to another model (`skill-discovery-design-evidence.md:4121-4122`).
- Contract: The root brief prefers subscriptions wherever possible to
  avoid API charges.
- Consequence: This is a material risk of unexpected spend on the route
  that the guide recommends. Name where OpenCode shows the sign-in method
  of a connection. Tell the reader to check that the connection uses
  OAuth before the first launch.
- Verdict: `PLAUSIBLE`. The text has the gap, as I read it. The charge is an
  inference from the connection table. I did not observe it.

### F5. The rename list omits most of the approved renames

- Where: `references/policy.md:129-136`.
- Defect: The guide gives `technical-communication`, `configure-grove`
  and `decision-records`. `skill-renames-k178` approved 17 renames, and
  the guide gives two of them. It omits, for example,
  `keeping-the-glossary`, `codebase-design`, the six `coding-style-*`
  skills, `editorial-family` and `research-family`. That record says that
  a configuration that selects an old name "must update it or the launch
  can fail" (lines 90-91).
- Scenario: A Rhai `mandatory` record names
  `craft/coding-style-rust/SKILL.md`, or a Lua route applies
  `engineering:codebase-design`. The reader follows the guide, and the
  launch refuses.
- Contract: The review asks whether a reader can migrate the old skill
  names. The root brief requires migration notes for installed users.
  The installed reader cannot read the task record.
- Consequence: The refusal is loud. "Inspect the installed names" lets a
  careful reader recover. A faithful migration from the guide alone still
  fails. Give the complete table in `policy.md`.
- Verdict: `CONFIRMED` by reading. I did not observe the refusal code for
  a stale path in an installed source.

### F6. `release:fresh` depends on Rhai outside the isolation check

- Where: `launcher/scripts/rhai-module.paths:19-21`,
  `launcher/scripts/release-fresh.sh:59-65` and `:78-80`, and
  `skills/scripts/check-release-payload.py:169` and `:178-189`.
- Defect: The new comment says that "The independent release:fresh check
  stays". `release:fresh` runs the product payload check. That check
  runs `grove-static.rhai`, and this change added `sample/config.rhai`.
  The isolation check reads only files under `launcher/`
  (`launcher/scripts/rhai-isolation.sh:9-10`), so it cannot see this
  dependency. `launcher/docs/specs/configuration-evaluation.md:211` defines
  the module as the Rhai source, tests, examples and tasks. Line 234 says
  that the scripts of the release "name no language". The change adds a
  release script to the module and leaves the spec unchanged.
- Scenario: A later major follows the four removal steps. `release:fresh`
  then fails in the payload check. The scenario branch of
  `release-fresh.sh` still calls the deleted `release-upgrade.py`. The
  book, `launcher/docs/package-upgrade.md` and `looper/docs/RELEASING.md`
  still describe `release:upgrade`.
- Contract: The review asks whether the list and the markers preserve the
  independent release checks and the intended isolation of Rhai.
- Consequence: The 2.1 release checks are intact, so this does not block
  2.1.0. It is a material risk for the later removal, and the spec no
  longer states the module. Change the comment. Record the product
  checks that use Rhai, and update the module definition in the spec.
- Verdict: `CONFIRMED` by reading.

### F7. The link check of the launch guide misses some failure classes

- Where: `skills/scripts/check-release-payload.py:66-122`.
- Defect: I put links in scratch copies of the guide and ran
  `check_guide_links`. A reference-style link to a file outside the skill
  passed. A link to a missing heading passed. A checkout path in a code
  span, such as `looper/docs/USAGE.md`, passed. The check refused a link
  with a title and a link in angle brackets only because their targets
  did not resolve. The preview check asserts the mode and the hook
  events. It does not assert the model, the effort or the applied
  skills. The stand-in `opencode` is `/usr/bin/false`, and the check's
  `PATH` holds no `python3`. So the check proves nothing about the hooks
  at run time.
- Scenario: A later edit adds a reference-style link to
  `../../../../docs/USAGE.md`. Both link checks pass, and the installed
  reader meets a dead link.
- Contract: The review asks what failures the check can miss. F3 in
  `combined-package-k272` was a link out of the shipped source.
- Consequence: The current guide uses only inline links, and each one
  resolves. So these gaps do not block 2.1.0. The required set belongs to
  F1. The rest is optional hardening for a later release.
- Verdict: `CONFIRMED` by scratch probes.

### F8. Optional improvements for the agent reader

- `SKILL.md:41` says to run `ravel skills resolve --json` "and read the
  selector". That command evaluates no script, and its output has no
  selector. The sentence means the Rhai `select` function. Line 53 of the
  semantics record has the same wording.
- The section "Keep or migrate a Rhai policy" moves Rhai imports. An
  installed owner who moves from Rhai to Lua gets one `impl` route and no
  correspondence table. The table is at
  `launcher/docs/specs/lua-configuration.md:1035-1055`, outside the
  shipped source.
- `policy.md:60-61` says that the writing hook can return silently
  without Python. A preview still lists all seven events. The guide gives
  no check of the Python that the harness will find.

None of these blocks the agreed acceptance. The integration can accept
each one visibly or defer it.
