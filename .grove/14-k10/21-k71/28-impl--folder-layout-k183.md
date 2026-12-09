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
