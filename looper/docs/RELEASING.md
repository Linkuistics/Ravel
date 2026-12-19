# Releasing the Looper with Ravel

Grove 22.15.0 closed the standalone series. Starting with Ravel 2.1.0,
[one Ravel release](../../docs/adr/the-programs-and-skills-ship-together.md)
ships `ravel`, `grove`, `grove-llm`, the policy examples and the skills.
Grove's command versions identify the Looper build. Leave the component
manifests unpublished. Finishing a workstream does not start a release.

## A pack change

Edit `skills/ID/plugins/ID` at the repository root. The [payload
builder](../../launcher/scripts/release-payload.py) takes all seven sources
and their resources from the same revision as the programs.
[`packs.json`](../plugins/packs.json) names five domain folders for
`check:packs`. The check supplies core separately and can read general
skills from `process`. Changing that record cannot select release contents.
Check screened instructions under their evaluation protocol before release.

## Prerequisites

Use the repository's mise environments. From the repository root, with the
component prerequisites installed, verify a single revision without cutting it.

```sh
mise exec -- task check
mise exec -C launcher -- task release:test
mise exec -C launcher -- task release:smoke
mise exec -C launcher -- task release:formula
mise exec -C launcher -- task release:lifecycle:test
```

To rehearse 2.1.0 from the 2.0.0 workspace, run the following from the
product root on Apple silicon with Docker running. Set `ARCHIVES` to the
absolute directory printed by the first task.

```sh
mise exec -C launcher -- task release:candidate
mise exec -C launcher -- task release:upgrade ARCHIVES="$ARCHIVES"
```

The first task exports the tracked product sources into a private jj
repository under `launcher/target/`. Only the launcher workspace version
and its lock entries change. It builds and smokes all targets and renders
`ravel.rb` and `grove.rb` beside the archives. Keep that repository with
the archives. The second task includes `release:fresh` and rehearses
the upgrade from the two separate releases. Save the
[previous inputs](../../launcher/docs/package-upgrade.md#repeat-the-rehearsal)
before switching. The Homebrew test runner may fetch its own Ruby
dependencies. Neither task publishes or installs into the owner's prefix.

Use a private Homebrew prefix for installation and upgrade trials. A private
HOME alone still shares the installed commands and default skill directory.
Keep the three archives under `launcher/target/archives` and the checksums
for this revision together. Run the [installation checks](#check-the-installation)
on the unversioned candidate and exercise rollback before publication.

## Release notes

Use the [Ravel changelog](../../launcher/CHANGELOG.md) and the launcher's
release tasks. The [standalone example](USAGE.md#usage-standalone) shows
how an owner can stage a helper for `grove run release-notes`. That example
has no role in the release.

## Publication and recovery

Only an authorized product release runs the launcher's `release:minor`
with `CHANNEL=unversioned` for 2.1.0 in the default colocated jj workspace.
Update the unversioned formula and the disabled Grove entry together.
The disabled entry must direct users to migration. Leave `ravel@2` at
2.0.0. Follow the [channel contract](../../launcher/docs/specs/release-channels.md).

If any version write succeeded, **do not repeat the cut**. Inspect the
saved jj change, manifests, tag, remote, assets, book and tap against
[Ravel's recovery table](../../launcher/docs/book/src/11-deliver-ravel.md#recover-a-partial-release-without-another-bump).
Resume the first incomplete step. Keep the original revision and checksums.
For a failed build, return to the clean tagged release as the table directs.
From `launcher/` use `scripts/release-build.sh --channel unversioned` and
`scripts/release-smoke.sh --archives target/dist`. Never mix candidate
archives with published assets. Verify the same three assets before retrying
the book or tap with `scripts/release-publish.sh --channel unversioned`
and the corresponding `--book-only` or `--tap-only` option. A digest mismatch
requires investigation before any tap change.

## Existing installations

Use the [tested switch and recovery steps](../../launcher/docs/package-upgrade.md).
An ordinary upgrade while Grove is linked can remove the shared
`ravel` command and the old Ravel keg even though linking failed.
If 2.1.0 is already installed, resolve the conflict and link that keg.
Do not overwrite Grove's links.

Inventory commands, source links, policy imports and active readers first.
Wait for readers to finish before changing any path they use. Preserve the
complete old kegs, links, settings, caches and snapshots through reap. Each
running driver keeps its original admission, teardown and ending commands.
No upgrade rewrites a task tree or the owner's configuration.

For an installation with separate Grove, save its link targets and the
working Ravel version. Prevent automatic cleanup. Unlink Grove before
linking the combined Ravel. Stop on a foreign owner or a collision. Never
force an overwrite. Update explicit source IDs and paths (`grove-core` to
`looper`, `writing` to `communication`) and include `process` where needed.
Point old policy imports at `$(brew --prefix ravel)/libexec/ravel-policy`,
keeping relative imports intact. Check [hooks and settings](USAGE.md#usage-hook-adapters).
Verify the replacement before removing anything. If a step fails, free
the new links, restore the saved versions, links and configuration, then
repeat the checks. Leave separately supplied sources alone.

### A release that changes how a tree is read meets every grove on the machine

Every live grove on this machine resolves the same `/opt/homebrew/bin` binaries,
so publishing is not scoped to the workstream that cut the release. If this
release changes how a task tree is **read** — the filename grammar, what `pick`
walks, what the driver accepts as a well-formed tree — run the new build
read-only against every other live grove's tree **before** publishing, and
confirm it picks what their drivers are already on. A build that refuses one of
those trees strands that workstream mid-run, and the fix is renaming it, which is
work to budget for in the release window rather than discover after the fact.

```sh
for t in ~/Development/*/.grove; do
  ( cd "$(dirname "$t")" && env -u GROVE_LAUNCH_DIR -u RAVEL_EXIT_FILE -u HARNESS_DISPATCH_EXIT_FILE -u HARNESS_DISPATCH_RUN_ID -u HARNESS_DISPATCH_STATE_DIR -u GROVE_SIGNAL_FILE -u GROVE_RUN_SIGNAL_FILE -u GROVE_HARNESS_PID -u GROVE_CLAUDE_PID ./path/to/new/grove-llm pick )
done
```

The authority removals matter: without them the probe inherits the calling
session's admission or ending. Current Ravel and original
dispatch/complete-channel controls are scrubbed together during a live cutover.
A session's own working-tree guard answers before the
tree is ever looked at, which is the other way to keep the probe honest.

This is not hypothetical. `v19.4.0` moved the filename grammar and refused four
other live groves — `Writegood`, `grove.gh-issue-12`,
`grove.code-walkthrough-for-ordinal-fs-tree` and `APIAnyware.add-ocaml-target` —
all of which `v19.3.0` drove. They were renamed onto the new grammar inside that
release window and pinned to `v19.4.0` or later. A release that does **not** move
how a tree is read owes no such check.

<a id="signal-contract-cutover"></a>
For the mid-grove **22.1.0 → independent Ravel** extraction checkpoint, use
[the complete-keg legacy-driver transition](legacy-driver-transition.md).
That live driver's ending remains `harness-dispatch exit`, and its original
`grove-llm` admission/teardown remains available through final finish.

<a id="4-check-the-installation"></a>
## Check the installation

Resolve all three commands and check their versions. Inspect the installation
record and `$(brew --prefix)/share/ravel/skills`. Each product ID leads to
the same Ravel keg, through `share/ravel/skills/ID` to
`../../../libexec/skill-sources/ID`. Verify all [seven](../README.md#skills),
their resources, modes and the policy imports. Check for duplicate core and
old aliases. Exercise the installed commands on a disposable tree and verify
that the session ends through the command in its own prompt.

## Installed smoke test

The Looper's remaining `release:` tasks test compatibility. Supply original
archives. [The frozen formula](../testing/grove-22.15.0/grove.rb) pins
their checksums and preserves old caveats as test data. Its six sources
include `grove-core` and `writing`. They belong only to the earlier layout.

```sh
mise exec -C looper -- task release:installed ARCHIVE="$GROVE_ARCHIVE" \
  RAVEL_1_1_PREFIX="$RAVEL_1_1_PREFIX" RAVEL_2_0_PREFIX="$RAVEL_2_0_PREFIX"
```

Use the native macOS arm64 archive and explicit runtime prefixes.
[The Looper Taskfile](../Taskfile.yml) also supplies `release:upgrade`
for a copy of a 22.8 installation, `release:smoke` for the target archives,
`release:formula:test` for the historical install and `seam:shared-directory`
for Homebrew link ownership. Supply the historical tap and runtime inputs
these tests name. Use the launcher's archives for the combined candidate.
A historical harness trial with `--keg` needs its retained `candidate.json`
and matching prepared commit.
