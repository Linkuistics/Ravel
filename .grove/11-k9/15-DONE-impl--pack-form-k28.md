# pack-form-k28

## Goal

Move the four merged skill packs to the one skill form. Their hooks, such as
those of the writing rules, move into the metadata form.

## Context

- The reworked spec `launcher/docs/specs/skill-discovery.md`.
- The packs that `skill-packs-merge-k16` brought into the Ravel repository.

## Done when

- Each skill of the four packs uses the one authoring form and, where it needs
  one, the metadata form. No harness-specific manifest remains in a pack.
- The hooks of the writing rules come from the metadata form. The conversion
  keeps all six events, the off switch and the logs, so each handler is
  `run`. The hooks run on Claude Code and Codex through Ravel's adapters. A
  Gemini CLI route and a command route refuse a session that applies them,
  as the spec section "Full skill support" states.
- Each converted skill keeps its text and meaning. Readability edits belong to
  the corpus review.
- The checks of each pack pass in Ravel.
- The bare names that Grove's prompts use still resolve to the converted
  skills.

## Notes

- This conversion is mechanical. Record each case where the form cannot carry
  what a skill needs. If the case changes behaviour, stop and ask.
- DesignSkills converts in `design-skills-merge`, after its merge. Grove's own
  skills stay in their current form in this grove.
- PersonalSkills keeps its own repository, so this leaf leaves it unchanged.
- For Gemini CLI, the command-line seam shows the refusal and its remedy.
  The root leaf `gemini-cli-trial` owns the real trial, and it does not gate
  this leaf.
- `tc_hook.py` reads the native payload of each harness today. A `run`
  handler of the form receives the hook object of the form, so the writing
  pack needs a reader for that object.

## Decisions (running log)

- **The native manifests go.** The conversion removes the four
  `.claude-plugin/plugin.json` files of the packs. It also removes the Claude
  Code and Codex manifests of the hooks plugin, `hooks/hooks.json` and
  `harnesses/codex/hooks.json`. Only the ignored Grove checkouts under
  `.cache` still hold manifests.
- **Each of the six events has `run: [scripts/tc-hook]`.** The timeouts stay
  as the native files had them: 5 seconds for `prompt`, 15 seconds for
  `after-write` and the default 10 seconds for the other events.
- **`tc-hook` has an execute bit.** The form runs a program directly, so the
  file mode changes from 644 to 755. The snapshot keeps the bit.
- **`tc_hook.py` reads the hook object.** With no argument, it reads the
  object and serves the event that the object names. Its output is
  `{"context": …}`. The readers of the Claude Code and Codex payloads go,
  because no declaration runs them now.
- **Keys outside the form stay.** `harnesses`, `paths` and
  `assumes-personal-setup` have no effect under Ravel, and inspection lists
  them as ignored. The conversion keeps the text of each skill. Grove's
  external pack contract also prescribes `harnesses: [any]`. The corpus
  review decides whether they go.
- **Case: a fork logs as a resume.** Ravel gives a `fork` source to a handler
  as `resume`, so the start record of a forked session says `resume`.
- **Ravel accepts the converted packs.** Static inspection of the four packs
  as configured sources lists 29 valid skills and no invalid entry. It shows
  the six hooks of `writing:technical-communication`.
- **Ravel reads the model of a Claude Code reply.** Claude Code names no
  model in `Stop` or `SubagentStop`, so a reply record would lose its model.
  The owner chose on 2026-11-28 that Ravel's Claude Code adapter reads the
  model from the tail of the transcript for `reply` and `delegate-reply`. The
  owner rejected a `null` model and a model cached from `session-start`.
- **The Pi extension goes.** Pi has no Ravel adapter, and Ravel refuses a Pi
  route that applies the writing rules. The owner chose on 2026-11-28 to
  remove the extension, its load check and the Pi reader of the hook core.
  Pi keeps the skill text through prompt delivery, without the layers. The
  owner rejected a Pi file that stays outside the form.
- **One root check replaces the native checks.** `task check:pack-form` at
  the root builds Ravel and runs `packs/scripts/pack-form.py`. Ravel reads
  the packs, so the check spans two components. It replaces
  `claude plugin validate`, `hook-count.py`, `hook-writes.py` and the Pi load
  check. It scans
  for manifests and reads every skill through `inspect-config`. It also
  checks the refusal and remedy of `preview-session` on Gemini CLI, and it
  runs each handler against a writable and a read-only copy. A session on a
  fake Claude Code runs the hooks that Ravel declares, and Ravel's Codex hook
  command runs with Codex payloads. Six mutation controls fail it.
- **The packs no longer pin `claude` or `pi`.** No pack task calls them now.
- **The `repository` fields need no update.** The root brief expected the
  pack conversion to update the `repository` field of five manifests. Those
  manifests no longer exist.
- **A later pack joins the check by name.** `design-skills-merge` adds
  `design` to `PACKS` in `packs/scripts/pack-form.py`. The scan for manifests
  and the inspection then cover it.
- **The documents follow the form.** The writing spec, the user guide, both
  design views, one ADR and the four READMEs now describe the hooks in the
  front matter. The spec first took a conversion change of its own, with
  pending regions for the sections that this leaf does not touch. The user
  guide gives the commands that uninstall an earlier hooks plugin, because a
  session would otherwise run each hook twice. The finished evaluation script
  `template-test.sh` and the review record
  `launcher/docs/skill-delivery-design-review.md` keep their bytes, although
  they name removed files.
- **No review leaf.** The conversion is mechanical, and `check:pack-form`
  verifies it end to end with six controls that each fail. The launcher
  change reads one field from the transcript, and a mutation fails its unit
  test. The adversarial review `skill-delivery-contract-k47` covered the
  design of delivery and hooks.
- **No real trial here.** The command-line seam covers this leaf. The
  opt-in trial tasks of Claude Code and Codex can run the writing rules on a
  real harness, and their reports stay separate.
- **Verification.** The final `task check` of the launcher passed, with 507
  tests of the build without Rhai and 911 workspace tests. An earlier run
  failed `worker_reap_admission_cancellation_timeout_overflow` at its
  one-second readiness bound under load. That test passed three times alone,
  and the next full run passed. The four pack checks passed. The root
  `check:pack-form` passed with its six controls. The working copy was the
  same before and after these final runs.
