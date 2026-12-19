# product-archives-k267

## Goal

Build and smoke the three target archives of the combined Ravel product
locally. Give the formula work a verified set of release inputs. Publish nothing.

## Context

Use the launcher's release tasks, its release channels and the payload
from combined-package-k240. Read pack-shipping-k12 and the product release
decision. The launcher's workspace is below the repository root and has
a different toolchain from the Looper. The old Looper release scripts
show its target and smoke requirements. Coordinate the archive change
with the existing formula renderer and fixtures so each check stays usable.

## Done when

- The repeatable build takes one source revision for all targets, the
  launcher and both Looper programs from their respective workspaces,
  the seven sources and policy examples. Keep the command names,
  version admission, .grove/ and session ending protocol.
- Verify each archive against that revision, including resources, links,
  modes, licences, third-party notices for both workspaces and the
  existing launcher assets. Reject stale or mixed inputs on retry.
  Exclude build caches, private trial material and authoring tools.
- Run the archive smoke without system Lua. Record the actual targets
  exercised and repeatable commands. Check the affected components.
  Keep Ravel recovery usable without a second cut.

## Decisions (running log)

Build in a fresh export of the full jj commit for local work or the
tagged Git commit for a release. Each workspace keeps its own mise
environment and Cargo lock. Keep a local record of the revision and
the verified archive hashes beside the files. Smoke, rendering and
publication retries must match that record. Promotion of the previously
published launcher uses its original layout and public digests.

The workspace scan of the Looper failed on the unlicensed book-validation
authoring crate. Running the same frozen cargo-about 0.8.4 scan on
each shipped manifest succeeded and included grove-loop in both and
grove-tui in the grove scan. Ship both reports. Keep the launcher's
existing report and include each component's licence with the notices.

Test the archive and retry checks with deliberately changed inputs.
The combined package review assigned to combined-package-k269 covers
the whole path through Homebrew.

Use the tag's original example tree and formula for promotion. The 2.0.0
tag predates the move of the launcher and includes harness-table, which
the current checkout lacks. Keep the old launcher manifest for this path.
Read the new product manifest directly from the revision. The normal
release and its retries require the local build hashes. The release
fixture stubs the whole component check because a partial stub stopped
on a missing module test before reaching its failed smoke control.

GNU tar 1.26 warned for every entry with the default epoch timestamp.
Use the source commit time for each member. The formula test counts the
archive and installed paths from the same root. Its Lua home disables
defaults with schema 2. The private default test now selects fixture:check
and checks the actual delivery because an empty Lua selection reports
no skills. Declare both Linux targets on the Looper Rust pin too.

## Verification and handoff

Run these tasks from the repository root. Keep the same jj revision
between the smoke run and the formula test.

```sh
mise exec -C launcher -- task release:test
mise exec -- task check:release-payload
mise exec -C launcher -- task release:smoke
mise exec -C launcher -- task release:formula
mise exec -C launcher -- task release:lifecycle:test
mise exec -C launcher -- task check
mise exec -C looper -- task check
```

The local build used 483e69f49587441dc4c0b567a04c91ead0c317d5,
Ravel 2.0.0 and Grove 22.15.0. The full tracked tree listing
(`git ls-tree -r` with object IDs and modes) matched before and after
the archive checks. The build records the revision and SHA-256 sums
in `launcher/target/archives/archive-checksums`. Each archive carries
`share/ravel/notices/REVISION`. Recording this evidence and retiring
the leaf change the revision. Rebuild for the candidate with
`release:smoke` before running `release:formula` again.

The smoke run passed on all three targets.

- `aarch64-apple-darwin` ran natively on macOS 27.2.1.
- `aarch64-unknown-linux-gnu` ran in an arm64 Docker container and
  under QEMU 10.2.2 with the Cortex-A53 model.
- `x86_64-unknown-linux-gnu` ran under QEMU 10.2.3 with the Nehalem model.

Both Linux targets used CentOS 7 with glibc 2.17. The CPU and glibc
controls rejected the newer instructions and glibc 2.25 probe.
None of the three commands loaded system Lua. Direct and symlink
launches exercised Lua, Rhai, the packaged policy import, the Grove
loop with a disposable agent and standalone `grove run`.

An independent archive read checked 2,422 entries per target, including
2,408 tracked files against Git blob IDs and modes. All non-binary
entries matched across targets. The notices covered the locked normal
and build dependencies from `cargo tree` for each command and target.
Smoke and rendering both refused scratch sets with the wrong revision
or a Linux archive substituted for the macOS archive.

Homebrew ran the install and test methods of both formulae in temporary
prefixes and wrote identical installation records. The macOS payload
and formula fixtures logged `Operation not permitted` during process
group cleanup and passed. Builds warned about the unused Grove
`serde_json` dependency and a deprecated linker optimisation setting.

The archive and payload checks passed. The release lifecycle fixtures
caught each of the 50 deliberate changes to the release channel rules.
The launcher checks passed with 550 tests run and 30 skipped without
Rhai, then 954 run and 49 skipped with Rhai. The Looper passed all 18
checks, including 1,361 workspace tests run and 27 skipped.

For recovery at a clean tagged release, keep the original channel.
From launcher, run `scripts/release-build.sh --channel CHANNEL` and
`scripts/release-smoke.sh --archives target/dist` for that tag if the
build needs repeating. Retain the original verified archives and
checksums for publication retries. Follow the book's release recovery
steps for `--book-only` and `--tap-only`. Never cut again or replace
published assets to retry a later step. The fixtures used local remotes.
This work made no release, tap change or upgrade.
