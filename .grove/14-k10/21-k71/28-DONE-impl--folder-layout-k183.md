# folder-layout-k183

## Goal

Prepare the folders and names that the rule move needs, and move no rule yet.
Rename the writing folder to `communication`, and add the empty folder
`process`. Give the files that stay in place the lower-case names of the
naming grammar.

## Context

- The notes of `looper-changes-k101`. They hold the whole design of the move,
  and this leaf is the second slice of that leaf's flat split.
- `docs/adr/project-data-has-one-naming-grammar.md`, sections "The specs" and
  "What the grammar changes".
- `docs/adr/the-product-components-are-peers.md`, for the place of a skill
  source.
- `looper/docs/specs/external-pack-contract.md`, its layout section.

## Done when

- `skills/communication/plugins/communication/` holds what
  `skills/writing/plugins/writing/` held. The source ID is `communication`,
  so each skill identifier of the folder takes that namespace.
- Every reader of the old folder names the new one. That covers the root
  `Taskfile.yml`, each `mise.toml`, `pack-form.py`, the packaging, the READMEs
  and the specs. A repository-wide claim that no old path remains has a
  positive control and a control that was seen to fail.
- The regression screen keeps its identifiers and its frozen inputs. Its
  configuration maps the renamed folder explicitly, so the old identifiers
  still name the screened skills.
- `skills/process/` has the shape of a skill folder: a README, a licence, a
  Taskfile with a `check` task, `plugins/process/craft/` and
  `plugins/process/conformance/` with a manifest that holds no row. The root
  `check` runs its check.
- `TASK-FORMAT.md` and `BRIEF-FORMAT.md` of the common skill are
  `task-format.md` and `brief-format.md`.
  `skills/writing/docs/TECHNICAL-COMMUNICATION.md` takes a lower-case name.
  Grove's code in `grove-loop/src/task_grow.rs`, Grove's tests, the
  conformance runner, the manifests and every citation read the new names, in
  the same commit as the renames.
- The layout section of the pack contract lists the fixed names, as the
  naming grammar states them. It keeps the task tree's structure as it is.
- The checks of each touched folder and the root `check` pass.

## Notes

- The five format files that move keep their names here. Each takes the name
  that its new skill gives it when a later sibling moves it. The naming
  record says so.
- The registry of `looper/crates/grove/tests/plugin_fallback.rs` already
  names `adr-format.md` in one entry. Check each entry against the files as
  they stand after this leaf.
- A renamed folder changes the identifiers that a harness lists, such as
  `communication:grove-draft`. The release's migration notes name the change.
  Tell `release-k14` through its body if no note exists yet.
- The root `check` takes more than ten minutes. Run it without a time limit.

## Decisions (running log)

**A reader is a file that acts on the folder's current place.** This is the
session's judgement. Code, configuration, Taskfiles, packaging, specs, READMEs,
records of intended semantics and relative links follow the rename. Dated
records keep the old path, because a rewrite would falsify them. They are the
evaluation evidence, run logs, the owner's cut-over captures, the moves
record, the reconciliation record, changelogs and dated reports. A record of
intended semantics keeps its snapshot path, because that path names the file
at the snapshot commit.

**External pins keep their paths.** This is the session's judgement. The trial
case `editorial-family-read` pins a WritingSkills commit, so its
`plugins/writing` names that repository's path.

**The owner's cut-over tools stay.** This is the session's judgement.
`owner_switch.py`, its probes and its rehearsal acted on the owner's installed
Grove v22.15.0. That keg's source is `writing`, so they describe the installed
state, not the folder.

**The hook marketplace keeps the name `writing-hooks`.** This is the session's
judgement. It names a marketplace that the owner's settings enable as
`technical-communication-hooks@writing-hooks`, and not the folder. A rename
would break that key on each installed machine. The keg paths inside it follow
the rename. `pack-shipping-k12` and the release decide whether the name
changes.

**A fixture named `writing` in the launcher's tests stays.** This is the
session's judgement. `rhai_skills_default.rs` builds a synthetic keg under that
name, and it reads no folder of this repository.

**A change of a path or an identifier alone needs no conversion.** This is the
session's reading of `technical-communication`, whose scope leaves out file
names and identifiers. A document that this leaf only re-points keeps its
state. A sentence that this leaf rewrites passes the checker.

**Repository names stay.** This is the session's judgement. Text that names
the archived WritingSkills repository describes that repository, so it keeps
the name. The folder's own README takes the display name
`CommunicationSkills`, which the naming record uses as its example.

**The source ID changes wherever this tree builds a keg.** This is the
session's judgement. The pack record, the formula template, the keg's
marketplace paths, the release tests, the installed smoke, the tap states and
the promotion rehearsal name `communication`. The lists in byte order put it
first. The trial case `keg-craft-discovery` reads an installed keg, so it
keeps `writing`.

**The process folder checks its shape until the runner reads it.** This is
the session's judgement. The runner refuses a pack without `skills/`, and
`general-skill-conformance-k184` extends it. Until then, `task check` of the
folder tests that `craft/` exists and that the manifest holds no row.

A planted
row made it fail with exit status 1, and its removal made it pass. The empty
file `craft/.gitkeep` keeps the directory in version control. The folder
joins the pack record and the formula with its first skill.

**The two format files and the user guide take lower-case names.** This is
the session's record. `task-format.md`, `brief-format.md` and
`skills/communication/docs/technical-communication.md` replace the upper-case
names.

Every live citation follows, with Grove's tests, the comment in
`task_grow.rs` and its copy in the walkthrough, the conformance manifest and
its tests. The headings of the two format files follow too. No entry of the
registry in `plugin_fallback.rs` names either file, and each entry still
names a file that exists. The record that decides the rename keeps the old
names, because its subject is the rename.

**No old path remains in a live reader.** This is the session's measurement.
`old-path-sweep.sh` in the session's scratchpad lists every file that holds
`skills/writing`, `plugins/writing`, `TASK-FORMAT.md`, `BRIEF-FORMAT.md` or
`TECHNICAL-COMMUNICATION.md`, and classifies each by the rules above. It
exits 1 when a file fits no class.
- The first run found six unclassified files. One was a stale link in
  `looper/README.md`, which now names the user guide in the folder. Two were
  false matches of `skills/writing-code-walkthroughs`, so the pattern now
  requires a character after `writing` that is not a hyphen or a letter.
- Positive control: the clean run lists the moves record, the changelog and
  the naming record, which hold old paths.
- Control seen to fail: a scratch file in `skills/communication/` with each
  of `skills/writing/README.md`, `` `TASK-FORMAT.md` `` and
  `docs/TECHNICAL-COMMUNICATION.md` made the sweep exit 1. After its removal
  the sweep exited 0.

**The screen keeps its identifiers.** This is the session's record. The
constant `COMMUNICATION` in `harness.py` maps the identifiers of the namespace
`writing` to the renamed folder, and the screen's README says so. No file
that the freeze in `manifest.json` covers changed. No screened skill's text
changed, so no rerun of the screen is due.

**The release leaf holds the migration note.** This is the session's record.
`release-k14` names the new identifiers, the owner's configurations, the keg
path and the marketplace name that stays.

**The checks pass.** This is the session's measurement. The first root
`task check` failed at `check:regression-screen`. The screen refuses a run
while `git status` lists a change in a screened skill's folder. In this
colocated repository, git compares with the parent of jj's working-copy
change. So every moved file looked uncommitted.

With an empty change on top of this work, git listed no change, and both
tests of the screen passed. The whole root `task check` then exited 0 on commit `14682b4b`, the same before
and after the run, with all twelve component checks. The looper folder's
check passed 163 controls with none failed. Only the task tree changed after
that run, and no check reads it.
