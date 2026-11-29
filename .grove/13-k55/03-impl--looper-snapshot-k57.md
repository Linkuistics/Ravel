# looper-snapshot-k57

## Goal

Bring Grove's `main` into `looper/` as one snapshot, without its 29 archives
of catalogue evidence. Make Grove's checks pass there through the root
`check`.

## Context

- The running log of `grove-move-k54`: question 3, and the finding that
  Grove's local checkout stays.
- The node brief states the terms that every step of this stage shares.

## Warnings

- Warning: Do not delete or move the local Grove checkout,
  `~/Development/AgenticOrchestration/grove`. Its store holds the only copy of
  the closed workstream's history and trial evidence. Its secondary workspace,
  `grove.improve-initial-design-decomposition-skill`, depends on that store.

## Done when

- `looper/` holds the files of Grove's `main` at `a0e7825e`, in one commit
  whose message names the source repository and the commit.
- That commit leaves out the 29 files under `docs/catalogue-evidence/` whose
  names end in `.tar.gz` or `.tar.xz`. The evidence README names the Grove
  commit that holds each archive.
- `looper/mise.toml` declares every program that Grove's tasks call, and no
  task relies on a program from the global `PATH`. Grove's tests use a
  `ravel` that this repository's launcher builds.
- The root `check` runs `mise exec -C looper -- task check`, and it passes.
- Grove's `.cargo/config.toml` guard still clears the launch variables for
  each cargo run in `looper/`.
- The context map names the Looper and points to `looper/CONTEXT.md`.
- The root README lists `looper/` as a component.

## Notes

- Grove's `main` was at `a0e7825e` on 2026-11-29. If it has moved since, stop
  and ask the owner. The owner agreed that the repository takes no commit after
  the snapshot.
- The core skills stay at `looper/plugins/grove/` in this step.
  `looper-skills-k58` moves them. The method's material stays in `looper/`
  until `decomposition-design-k59` moves it.
- Grove's pack check still reads the archived pack repositories that its pack
  record names. `looper-skills-k58` points it at this repository.
- Grove's release tasks assume that Grove owns the root of its workspace. They
  need not pass in `looper/`. `pack-shipping-k12` settles how Grove ships.
- Grove's checks are long. If they do not fit one session, split this leaf at
  a point where the root `check` passes.
