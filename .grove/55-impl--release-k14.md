# release-k14

## Goal

Publish Ravel 2.1.0 with the tested migration for installed users.
Record how the outcome relates to issues 4, 5 and 7. The rest of issue 9
follows this release in the same grove.

## Context

- The running log of `pack-shipping-k12`, the combined release tasks of
  `combined-package-k269` and the rehearsal in `package-upgrade-k241`.
- The switch in `antigravity-switch-k165`, the contract in
  `harness-contract-k221` and the launcher's separate real trial evidence.
- The decision record `a-caller-transition-publishes-a-versioned-formula-first`.
- The existing Taskfile tasks under `release:`.
- The hooks of the skill form, with the event `question` and the blocks. No
  release holds the skill form yet, and the changelog holds no entry of it.
  `hook-form-adapters-k81` left the migration notes to this leaf.

## Done when

- Publish the combined release through unversioned `ravel`. Keep
  `ravel@2` at 2.0.0. In the same tap change disable the `grove` formula
  with an explanation, a replacement and a pointer to migration. Publish
  no further Grove release. Keep the commands and `.grove/` until issue 10.
- After the launch skill, its review and the regression screen, rerun the
  package checks and upgrade rehearsal on the final candidate. Verify
  published artifacts, digests and installed behaviour against that
  candidate. Include the migration and recovery steps with the release notes.
- Describe `design:decomposition-design` as experimental. A selection
  of `design:*` includes it. The trials ran and evaluation is incomplete.
  No effectiveness claim or trial content belongs in the release.
- The packaging and the third-party notices match the delivered contract.
- Check each harness against the root acceptance conditions using the
  real trial evidence. The owner kept direct Codex and moved its
  [outstanding checks](https://github.com/Linkuistics/Ravel/issues/38)
  beyond 2.1. Name the failed and unproved cases in the release notes.
  Check that inspection and preview expose the relevant limits. Test
  the migration below with disposable settings and scripts.
- Ship the book from proof `book-k283`. Keep its release version, example
  checks and publication steps. Verify the instructions and examples
  people need to install, migrate, recover and run the product. Record
  known limits and any deferred work. Keep the specs and decision records
  aligned with the delivered contract except for the documentation
  findings in [issue 39](https://github.com/Linkuistics/Ravel/issues/39).
  The owner moved both reads and further documentation improvements there
  in `book-owner-read-k284`. Do not wait for a reader verdict or claim one.
- A record states how the outcome relates to Linkuistics/Ravel#4, #5 and #7.
  Leave #4 open for executable UI extensions. Generic commands receive
  prompt delivery only. Link the landing revision and migration results
  from #6 in #5 and the package and upgrade evidence in #24.
- Each issue whose acceptance criteria are met is closed, and no other.
  Leave issue 9 open for `decomposition-evaluation-k242` and issue 39
  open for the separate documentation grove. The release does not finish
  this grove.

## Notes

- A push of the Ravel repository publishes the merged histories. First, read
  the owner's publication decision in `merge-terms-k15`.
- A release is outward-facing and hard to reverse. Ask the owner to approve
  each publication step.
- The migration notes also cover two decisions of `looper-decisions-k100`.
  Grove's provider evidence is gone, which changes the review policies of
  users of the provenance wrapper. `provider-evidence-removal-k177` records
  the change here. The existing skills take new names, and
  `skill-renames-k179` lists each rename here.
- **The change for users of the provenance wrapper.** `provider-evidence-removal-k177`
  removed these caller assets of Grove: `provenance.ts`, `provenance.rhai`,
  the review adapter `grove.ts` and `grove.rhai`, `examples/review.*`,
  `examples/grove-review.*` and `typecheck/review.ts`. A configuration that
  imports one of them stops loading, so each launch refuses until the owner
  edits it. The remedy is to import `examples/grove-static.*` or to copy the
  sample, and to route each `review-*` kind to the model that the owner wants.
  The review policy now routes by kind alone. No session writes a
  `**Creator:**` line, and no shipped asset reads one. Lines in finished task
  files are inert history. The Taskfile tasks `ravel:review` and
  `ravel:provenance` are gone, and `ravel:policy` checks the remaining
  assets. Grove no longer scrubs `GROVE_PROVIDER_EVIDENCE` from a child's
  environment, because nothing reads it. The installed Grove v22.15.0 keeps
  the mechanism until a Ravel release ships these skills.
- The migration notes also cover the renamed skill folder.
  `folder-layout-k183` renamed the source `writing` to `communication`. So
  each skill identifier of that folder takes the new namespace, such as
  `communication:grove-draft` and `communication:writing-in-controlled-english`.
  A Lua configuration that applies or makes available a `writing:` skill
  must name the new identifier. Check any explicit source paths and
  mandatory files under Rhai too. The new source is at
  `share/ravel/skills/communication`. The old Pi extension is gone. See
  the hook migration below.
- **The new kind `clarity-review`.** `clarity-kind-k74` added it to the
  communication folder, as the skill `communication:grove-clarity-review`. A
  session of the kind judges whether a person can read and understand one
  text. A fresh subagent reads the text alone, and the session compares its
  explanation with the record of the text. The kind is opt-in. A
  configuration refuses a kind that it does not list. So the notes tell each
  user to add a route before a grove cuts a task of the kind. In the owner's
  Lua translation, the line `["clarity-review"] = review("high"),` beside
  the other reviewer kinds does it. The README of `skills/communication`, in
  "The route of `clarity-review`", gives the same line. Grove's review
  procedure lets a review cut a `clarity-review` task only when the grove's
  brief or the owner says that the route exists. Grove's starter route tables
  in `looper/assets/ravel-policy` do not list the kind.
- **The reader instructions moved.** `skills/communication/docs/clarity-reviewer.md`
  no longer holds the instructions that a fresh reader follows. They are
  `reader.md` in the kind's skill folder. A process that gave the old file
  to a subagent must give `reader.md` instead. The old file is now the
  maintainers' document, with the sources and the evidence.

## Switch an existing installation

Publish the steps and recovery sequence that `package-upgrade-k241`
proved. Distinguish a fresh install, Ravel alone and Grove with Ravel.

1. Check installed versions, requested packages and link ownership.
   Preserve settings, scripts and existing imports. Pause new launches
   and let dependent sessions and drivers finish. Preserve the original
   executable, ending command and old kegs through reap. Suppress cleanup
   during the switch. Plan the running release session's own handoff
   outside the installation it needs.
   Explain that standalone and bundled `grove` and `grove-llm` all
   report 22.15.0 despite the changes to provider evidence and admission
   messages. Show how to follow the command links to their owning keg
   and identify the bundled build by Ravel's `share/ravel/notices/REVISION`.
2. Ensure Ravel is explicitly requested if Grove installed it as a
   dependency. Update managed package lists, including the owner's mise
   declaration, so they retain Ravel and stop requesting Grove. Remove
   the old hook registrations below while their files are available.
3. Unlink Grove to free both commands and its source links. Upgrade
   unversioned Ravel. Keep unrelated links intact. Never force an
   overwrite. Explain how to recover an interrupted or out-of-order
   upgrade without a fresh install of the disabled formula.
4. Move policy imports to `$(brew --prefix ravel)/libexec/ravel-policy`.
   Keep relative imports together. Update explicit sources, selections,
   scripts and mandatory paths. Replace `grove-core` with `looper` and
   `writing` with `communication`. Include the new `process` dependencies.
   Retain `design`, `engineering`, `requirements` and `research`. Cover
   Lua's additive defaults and Rhai's replacement lists, the refusal with
   both default scripts, and how to choose just one. Explain the hooks,
   including `question`, `texts`, `afterBlock` and both blocks.
5. Verify all three commands, imports, routes and unique source links.
   Check inspection, preview and a disposable Grove launch before
   uninstalling the separate Grove package. Verify again afterwards.
   Keep the original settings and rollback route until verification.
   Never remove either Grove source checkout as part of this upgrade.

The formula edits no user settings. Agree the actual machine switch
with the owner. If the old driver is still running, coordinate its stop
and restart from the same tree at a safe session boundary. Preserve every
active session's original launch instructions and completion channel.

## Harnesses for the migration notes

Explain Gemini CLI removal and the tested OpenCode migration. Cover an installed
user's direct command or wrapper in a Rhai script and an earlier Lua
configuration with a `gemini-cli` adapter. Distinguish what actually
shipped. Show how to find an obsolete entry even if no active route
selects it. Show the new program, adapter, arguments, model, sign-in and
checks with inspection and preview. Preserve shared Google data. Avoid
any suggestion that a program rename converts flags or extensions.

Cover the verified subscription routes, Kimi K3 or newer and changes
of service in OpenCode. Include direct Claude Code and Codex launches.
Name OpenRouter as a separate service. Explain who provides the
credentials and pays for use. Cite the tested versions and results.
Keep Gemini and the two paid OpenRouter families outside the verified
routes. The owner deferred those trials to Linkuistics/Ravel#36 and #37.

## Skill names for the migration notes

Update each explicit selection, mandatory file path and instruction to load
a skill. An old name can make a launch fail. For an identifier that still
starts with `writing:`, also change the namespace to `communication:`.
The common skill `grove` and the session kinds keep their names. The switch
`technical-communication/off` and the logs stay in the same state directory.

### Users who registered Grove's writing hooks

When you switch to the new pack, remove each registration you made.
Follow "An earlier registration" in
`skills/communication/docs/technical-communication.md`. Uninstall
`technical-communication-hooks@writing-hooks` in Claude Code and
`technical-communication@writing-hooks` in Codex, then remove the
`writing-hooks` marketplace in each. Codex can keep running a cached copy
that asks for the old skill. A surviving plugin can also run hooks twice.
In Pi, remove the old `technical-communication.ts` extension link. The new
pack has no replacement target.

For the always-on hooks, apply `communication:writing-in-controlled-english`
in the Lua configuration on a supported harness. Rhai directory
delivery alone does not activate these hooks. On a Pi route under Lua,
offer the skill as available for its text. Applying it there refuses the
launch because a command route carries no hooks. The owner skipped the
Pi comparison. No Pi adapter ships here.

At release, check an upgrade from Grove v22.15.0 with the old registrations
in place. Verify the removal steps, including their order relative to the
package upgrade. Check that Claude Code and Codex each receive one start
instruction with the new name and that Pi has no broken link. The earlier
Claude Code trial kept the same path inside the keg. It gives no evidence
for a move or removal. Reconcile the old marketplace and formula instructions
in `looper/` with the packaging decision before publication.

### Identifier changes

Translate the source name first, then apply the table. The merged
decision-records skill also changes source. The visual discussion and
glossary rows cover interim checkouts. Compare the actual previous and
new installations so the notes distinguish released and interim names.

| Previous identifier | New identifier |
| --- | --- |
| `design:decision-records` | `process:recording-decisions` |
| `communication:technical-communication` | `communication:writing-in-controlled-english` |
| `communication:editorial-family` | `communication:coordinating-editorial-stages` |
| `design:cli-tool-design` | `design:designing-command-line-tools-for-ai-agents` |
| `design:codebase-design` | `design:designing-code-structure-and-interfaces` |
| `design:model-led-development` | `design:choosing-design-checks-and-implementing-from-checked-models` |
| `design:visual-design-discussion` | `design:discussing-designs-with-diagrams` |
| `engineering:coding-style-bash` | `engineering:applying-bash-coding-conventions` |
| `engineering:coding-style-elixir` | `engineering:applying-elixir-coding-conventions` |
| `engineering:coding-style-python` | `engineering:applying-python-coding-conventions` |
| `engineering:coding-style-rust` | `engineering:applying-rust-coding-conventions` |
| `engineering:coding-style-swift` | `engineering:applying-swift-coding-conventions` |
| `engineering:coding-style-typescript` | `engineering:applying-typescript-coding-conventions` |
| `engineering:doubt-driven-development` | `engineering:challenging-decisions-during-development` |
| `engineering:simplify-project` | `engineering:simplifying-a-repository-while-preserving-its-contracts` |
| `looper:configure-grove` | `looper:configuring-grove-session-launches` |
| `process:keeping-the-glossary` | `process:maintaining-the-glossary` |
| `research:research-family` | `research:surveying-literature-and-prior-art` |
