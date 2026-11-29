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

## Decisions (running log)

**Grove's `main` had not moved.** On 2026-11-29 this session read Grove's
local and remote `main`. Both were at `a0e7825e50e7a72ddf380e215f5cacc7a0b2a6b1`,
so the snapshot proceeded without a question to the owner.

**The snapshot is byte-identical to Grove's tree.** `git archive` of that
commit wrote 3,192 files into `looper/`, without the 29 archives. Grove holds
no `.gitattributes`, so the archive dropped or rewrote nothing. The snapshot
commit has the blob ID and mode of each file in Grove's tree, and it changes
nothing outside `looper/`.

**Two large files needed an override.** jj refused to snapshot two files above its 1 MiB
limit for new files: the evidence README and `docs/owner-cutover/dry-run-result.json`.
A per-command override took them. The repository's jj configuration stays
unchanged, so a later new file above 1 MiB still needs a deliberate step.

**Each link to an archive opens it at the Grove commit.** The evidence README
gets a register of the 29 archives, with a GitHub link at `a0e7825e` for each.
The 34 relative links to archives, in the README and in 14 evidence records,
now point to the same GitHub links. Grove's repository is public, and an
archive on GitHub stays readable, so the links survive the archive and the
later move of the evidence into `skills/design/`. The register and the records
are Grove's text and historical records. So this session added prose only in
the new register, and it did not convert the existing text.

**`looper/mise.toml` pins every program that a task calls.** Grove pinned
only Bun. The file now also pins task, cargo-nextest, cargo-release, Zig,
cargo-zigbuild, shellcheck and jj. It pins git, bash, xz, jq, gh, Python, d2,
the Docker client, Claude Code, Codex and Rust too. Where the launcher pins the same tool,
the Looper takes the launcher's version, so mise installs nothing new.

Rust is
1.100.0, the machine default on which Grove's v22.15.0 checks ran, because
clippy and rustfmt findings depend on the release. The macOS system utilities,
mise and Homebrew stay outside the file, as in the launcher's pins. The line
`bun = "1.4.3"` keeps its exact form, because `scripts/pinned-bun.sh` reads it.

**The checks use the launcher's build of `ravel`.** A new task,
`ravel:build`, builds `ravel` in the launcher's directory and tool
environment. `check` and `check:skills` run it, and they pass that build as
`GROVE_TEST_RAVEL`. `scripts/check.sh` defaults to the same path, and it stops
with a remedy when the build is missing. No check falls back to a `ravel` from
`PATH`.

An exported `GROVE_TEST_RAVEL` still selects another build, as Grove's
documents describe. The Rhai module is a default feature of the launcher, so
the build has the 2.0 configuration runtime that Grove's tests select.

**The cargo guard still holds in `looper/`.** A probe program printed four of
the launch variables that `looper/.cargo/config.toml` clears. Run from
`looper/crates/` with each variable set to a dirty value, it printed empty
values. The same probe, run from a scratch directory outside `looper/` with
the same tools, printed the dirty values.

**The first run found two failures, and the move caused both.** Grove's full
check ran in `looper/` with a `PATH` of only mise and the macOS system
directories. 19 of its 21 checks passed. So no check relied on an undeclared
program.

- Two of the 1,399 nextest tests asserted the remedy that Ravel 2.0.0 gives
  for a missing configuration. This repository's launcher gives the remedy
  that `launcher/docs/specs/configuration-evaluation.md` prescribes, which
  names the book's chapter 4. The launcher is correct, so the fixture
  changed. `missing_remedies` in `looper/testing/ravel.rs` now lists both
  remedies, and the two tests accept either. Both tests passed against this
  launcher and against the installed Ravel 2.0.0.
- `scripts/check-blob-sizes.sh` took `looper/` as its jj repository by
  default. `looper/` is a directory inside Ravel's repository, so `jj -R`
  refused it. The script now finds its default with `jj root`.

**No review chain.** This is the session's judgement. The leaf imports Grove
unchanged, and checks prove the import byte for byte. Its edits are pins, a
build step, one fixture and one default path, and each has its own evidence
above. None is a load-bearing artifact in the sense of `decompose.md`, such as
a spec or a decomposition. The next three leaves of the node rework this
material anyway.

**The root check passed the Looper with a minimal `PATH`.** The whole root
`check` ran with only mise and the macOS system directories on `PATH`. The
launcher, the Looper with all 21 of Grove's checks, the five skill packs and
the pack-form check passed.

**UniversalGrammar relies on a global `node`.** In that run, UniversalGrammar's `typecheck` stopped with
exit status 127. Its `mise.toml` pins `npm:pyright` but not Node, and
pyright's launcher calls `node`. That component relies on a `node` from the
global `PATH`. The fault predates this leaf, so this session reports it and
leaves `universal-grammar/core/` unchanged. The root check then ran again with
the normal `PATH`, as the root README directs.

**The root check passes.** With the normal `PATH`, the root `check` ran every
component, the Looper included, and it exited 0. During the run, only this
task file changed, and no check reads it.
