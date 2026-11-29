# skills-directory-k56

## Goal

Rename `packs/` to `skills/`, so that one directory holds every skill of the
product. Rework the layout record for the whole intermediate layout that
`grove-move-k54` settled.

## Context

- The running log of `grove-move-k54`: questions 1, 2 and 7, and the owner's
  restatement of the layout.
- The record `the-product-components-are-peers`, which this leaf reworks in
  place.

## Done when

- `skills/` holds the four packs, `skills/mise.toml` and the pack-form script
  in `skills/scripts/`. `packs/` no longer exists.
- The root `Taskfile.yml` runs each check from `skills/`, and the root `check`
  passes.
- The root README names `skills/`. Each link into `packs/` from the
  launcher's documents resolves under `skills/`.
- `the-product-components-are-peers` states the intermediate layout and its
  reasons. `launcher/` and `looper/` hold their own crate structures. `skills/`
  holds every skill, with one folder for each skill source, named by its
  source ID. A tool lives at the lowest level that holds every skill that uses
  it. Linkuistics/Ravel#10 holds the later unification into `crates/`.
- The record names the rejected alternatives: the core skills inside
  `looper/`, a shared top-level `tools/` directory, and the name `packs/`.
- No live task file of this grove names `packs/` for a place in this
  repository.

## Notes

- No code depends on the old name. The launcher's matches for `/packs/` are
  test fixtures with invented paths, and they stay as they are.
- Leave the done task files and the running logs as they are. They are
  historical records.
- The four archived pack repositories still point to `packs/<name>`.
  `second-merge-landing-k60` updates those pointers, with the owner's
  approval.
- `looper/` does not exist yet. The record describes it as the place that
  `looper-snapshot-k57` fills.
