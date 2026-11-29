# looper-skills-k58

## Goal

Move Grove's six core skills from `looper/plugins/grove/` to `skills/looper/`,
with the source ID `looper`. Move the tools that several skill folders share to
the skills directory's own level. Point each check at the skills in this
repository.

## Context

- The running log of `grove-move-k54`: questions 1, 2 and 7.
- Grove's conformance check, which the check of each pack runs today from a
  fetched Grove commit.

## Done when

- `skills/looper/` holds Grove's six core skills, in the layout of the other
  skill folders. Their source ID is `looper`.
- The 53 Grove files that named `plugins/grove` name the new paths, and Grove's
  checks pass.
- Grove's conformance check lives in the skills directory's own `scripts/`.
  Each skill folder keeps its own conformance manifest.
- Each skill folder's check runs the conformance check from this repository.
  No pack Taskfile names `GROVE_COMMIT` any more.
- Grove's pack record and its pack check read the skill folders in this
  repository, not the archived pack repositories.
- The pack-form check covers `skills/looper/`, and the root `check` passes.

## Notes

- The skills keep their bare names, such as `grove` and `grove-planning`,
  because each session's prompt names them. Only their namespace changes, from
  `grove-core` to `looper`.
- The installed skills do not change here. `pack-shipping-k12` settles when
  users receive the source `looper`. That release must never install the core
  skills under two source IDs at once.
- The launcher's tests use `grove-core` as a fixture name. They need no
  change.

## Decisions (running log)

**The core folder has the layout of the other skill folders.** The six skills
and core's manifests moved to `skills/looper/plugins/looper/`. The plugin's
README became `skills/looper/README.md`, and the folder gained Grove's licence
and a Taskfile. The Claude Code plugin manifest went, as the five pack
manifests went in `pack-form-k28`. `check:pack-form` would fail on it.

**The runner finds core beside it.** `conformance.sh`, its engine and its
controls moved to `skills/scripts/`. Core's default directory is now
`../looper/plugins/looper` from the script, in place of the script's own
directory. The arguments and the reports did not change. The check of
`skills/looper` lints the runner, runs it over core and runs its controls.
The Looper's `scripts/check.sh` no longer runs them, so each check has one
owner. Its tasks `ravel:provenance` and `check:skills` still call the runner.

**Each pack's check reads this repository.** Each pack Taskfile lost
`GROVE_REPOSITORY`, `GROVE_COMMIT`, `grove:checkout` and the Git environment.
It runs `../scripts/conformance.sh` instead. The five `.cache/grove/` checkouts
and their ignore rules went, and `skills/mise.toml` no longer pins Git,
because no skill task calls it.

**The pack record names directories.** Each member of `plugins/packs.json`
now holds only `path`, relative to the root of the Ravel repository.
`check-packs.sh` checks each directory in place, and its `--cache` option
became `--root`. Its controls use plain directories, and all 19 pass.

**The release reads the same tree.** Grove's release scripts read the record
too, so a record without `url` and `sha` would have broken them. Every skill
source of the archive is now a directory of the Ravel repository, with the
file listing that core already used. The build makes no checkout. The
release tests use one fixture repository in the Ravel layout, and they pass.
`release-formula.test.sh` now checks out HEAD of the Ravel repository once.
It is an opt-in test, so this session only linted it. The source ID stays
`grove-core`, as the task requires.

**`candidate-keg.sh` stays unchanged.** It builds a keg from a Grove commit of
the closed workstream, in Grove's root layout. The snapshot leaf already moved
that layout under `looper/`, so the tool does not fit this repository.
`pack-shipping-k12` owns Grove's release tools.

**Paths outside the Looper are named from the Ravel root.** A comment or a
document in `looper/` names a moved file as `skills/looper/...` or
`skills/scripts/...`. A Markdown link uses the relative path that resolves.
The link test `every_repository_markdown_reference_resolves` checks each link.

**Historical records keep their text.** The changelog, the evidence and
acceptance records, the research, the inventories, the evaluation logs and
`owner-skill-delivery.md` describe past states. Their mentions of
`plugins/grove` stay. Where such a record links to a moved file, only the link
target changed. The pack READMEs keep their provenance paths, which name
Grove commits. Fixtures that model old layouts stay too: the harness trial
cases and their tests, and the old kegs in `native_skill_delivery.rs`.

**Live documents describe the new layout.** The Looper's README, glossary,
context map, architecture, usage guide, release guide, specs, decision
records and walkthrough name the new paths. "The checker without a copy" and
"The pack record and the release" were rewritten for one repository. The
walkthrough quotes `crates/grove-loop/src/prompt.rs`, so its quotation
changed with the comment.

**The engineering doubt check fails, and the cause is a policy conflict.**
EngineeringSkills pinned Grove `f45c5a53`. On 2026-11-14 and 2026-11-16, Grove
commits `f3af958b` and `53523559` rewrote "Review ownership inside a picked
leaf" in `references/execute.md`. The old text gave a producer one
fresh-context reviewer across the whole picked leaf. The new text has no
per-leaf quota for routine checks, and it requires a separate `review-*` leaf
for any adversarial review. `doubt-driven-development` still states the old
budget. The pin hid the conflict, and the in-repository check shows it. Three
phrases of `check:doubt` no longer match core.

**The owner chose to align the doubt skill in this leaf.** The session asked
whether to align `doubt-driven-development` now, leave the conflict to the
corpus review, or cut a separate leaf. It recommended the alignment, because
core's rule is the owner's settled decision and the pin left the skill stale.
On 2026-11-29 the owner chose "Align it now". The skill's "Composition with
Grove" therefore defers to core's `references/execute.md`, and `check:doubt`
asserts core's current phrases. The corpus review still judges the skill.

**The doubt skill now defers to core's routing.** Inside a Grove mandate,
routine checks stay in the session without a quota. A doubt need cuts a
`review-<producer>` leaf, and the skill forbids an in-session adversarial
reviewer. The bullets on scheduled review leaves and the research trio stay.
The integration bullet takes core's wording on substantial redesign. The
verification checklist no longer names a leaf-wide allowance.
`references/measured-workstream.md` keeps its text, because it measures a past
workstream. The assertion `yields_to_grove_review_routing` replaces
`yields_to_grove_review_allowance`. It also requires that the skill lacks the
old budget, and a new control appends that budget and fails.

**Two Rust tests walked `plugins/` directly.** `instructed_verbs.rs` now walks
every skill folder of the Ravel repository, both `skills/` and `craft/`, and
the plugins left in the Looper. Its verb set did not change. A planted
`grove-llm frobnicate` in a research skill failed it, and the file was then
restored. `native_skill_delivery.rs` links core's skills from the new folder.

**No adversarial review of this leaf.** This is the session's judgement. The
move is mechanical, and the checks, their controls and the link test prove
it. The record and the release changes have their own controls. The doubt
alignment applies a rule that the owner chose in this session. The corpus
review already gives every skill an adversarial review, so a review leaf here
would duplicate it.

**The task's count of 53 files was not reproducible.** The Looper held 110
tracked files that named `plugins/grove`, and no plain filter gave 53. This
session therefore classified every file, as the entries above state. Every
live file names the new paths. The historical records, the fixtures and the
provenance paths keep the old one by decision.

**The root check passes.** `mise exec -- task check` at the root exited 0. The
launcher passed 507 tests without Rhai and 911 workspace tests. The Looper
passed all 19 of its principal checks, with 1,399 nextest tests and the five
recorded packs. `skills/looper` passed its lint, the runner over core and 157
controls. Each pack check passed, with the doubt check's 7 assertions and 16
controls. `check:pack-form` passed for 42 skills of six packs, `looper`
included, with its controls. During the run, only this task file changed, and
no check reads it.
