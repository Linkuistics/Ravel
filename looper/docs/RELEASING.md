<!-- tc: pending because the conversion has not reached this part of the document -->

# Releasing Grove

Grove releases are published in two repositories:

- `Linkuistics/grove` carries the release commit, version tag, GitHub Release,
  and binary archives.
- `Linkuistics/homebrew-taps` carries the generated Homebrew formula that
  installs those archives.

The release scripts build and connect those pieces. Run them from Grove's
default, colocated Jujutsu workspace, where both `.jj/` and `.git/` exist.

Grove uses independently installed Ravel 2 and its public Rhai configuration.
The procedures below describe Grove’s release machinery; they do not publish
or promote Ravel.

## Release tasks

Use [Task](https://taskfile.dev/) to run the complete release:

```sh
task release:patch   # point release, e.g. 21.8.0 → 21.8.1
task release:minor   # e.g. 21.8.0 → 21.9.0
task release:major   # e.g. 21.8.0 → 22.0.0
```

Put the changes intended for release on `main`, with descriptions on each jj
change. The task snapshots and preserves unrelated working-copy changes in jj,
prints their change ID, fetches `origin`, refuses divergent or conflicted
`main`, and starts a clean release change on the fetched `main`. It leaves the
workspace on the release when finished; use the printed `jj edit` command to
return to saved work.

Existing `## Unreleased` notes are preserved. When that section is empty, the
task generates it through `scripts/release-notes.sh --to main`, the same path as
`task release:notes` below, and commits the changelog through jj. The evidence
runs from the current version's tag to `main`. An already tagged `main` is refused, so
an interrupted cut is not silently bumped again. The GitHub Release uses the
resulting versioned changelog section as its notes. A jj tap must be clean and
its `main` must agree with `main@origin`; its state is checked before the cut
and again before publication.
For a Git-only tap, the current branch must be attached, have an upstream, and
agree with it after fetching.

Each task runs the checks below, dry-runs and executes the version cut, builds
all three archives, smoke-tests each one on its target, pushes `main` and the
tag, publishes the release and tap, then upgrades or installs Grove and
verifies it. Nothing is pushed or published until every archive has passed its
[installed smoke test](#installed-smoke-test). Invoking the task authorizes
that whole sequence. `task --dry release:patch` checks the preconditions and previews
the commands without running them. Install Task with `brew install go-task` if
needed; preparation also uses `jq`. A lock under `.jj/release-lock` prevents
concurrent release tasks. If a killed process leaves it behind, confirm that
release has stopped before removing the lock.

The tasks stop on the first failure. After a version has been cut, **resume at
the unfinished step below rather than restarting the version cut**. An unchanged
tagged `main` is refused on a rerun. Tree-format and session-signal changes still
require the concrete cutover preparation described below before running a task.

<!-- tc: on -->

### A pack change

Grove's formula installs core and the five domain packs. Each pack is a skill
folder of the Ravel repository, and Grove's pack record, `plugins/packs.json`,
names its directory. A change to a pack therefore reaches users in three
steps:

1. Commit the change in the pack's skill folder.
2. Run `task check:packs`. It checks the pack alone and with core, and the
   change must pass.
3. Run `task release:patch` to publish Grove.

The release then copies each source directory of the built tree into each
archive, at `share/ravel/skills/<source-id>/`. `brew upgrade` installs the new
keg, and Ravel delivers the new skills to each later session. A pack change
that breaks core changes core in the same commit, as the
[external pack contract](specs/external-pack-contract.md#the-checker-without-a-copy)
states. Grove v22.15.0 is the last Grove release, so this procedure applies
only until `pack-shipping-k12` settles how Ravel ships the skills. The
[delivery design](specs/codex-skill-provisioning.md#the-pack-record-and-the-release)
owns this procedure.

### Release notes

`task release:notes` refreshes `## Unreleased` and publishes nothing. Run it
from any jj workspace of this repository, colocated or not:

```sh
task release:notes
```

The task snapshots the current change (`@`) as the endpoint and fixes that
revision for the run. It supplies the whole interval from the release tag of
the current version. The interval holds the full description of each nonempty
commit and the complete net source diff. It also holds the existing Unreleased
text and the changelog at that tag. So unreleased ancestors of `@` contribute
as much as the working copy does.

The generated body replaces the Unreleased section. The task keeps the
versioned sections and all other content byte for byte. The existing text is an
input, so the writer carries entries forward and does not duplicate them. Run
the task again when more changes land.

The command does not fetch, change parents, move bookmarks, commit, cut a
version or publish. A tag that is not an ancestor of the endpoint reports
`missing baseline`. An interval with no nonempty commit reports
`no changes to describe`. Neither case calls the runner.

These failures leave the changelog unchanged: a failed build, a failed
invocation, an empty body, a `##` heading, and an edit of `CHANGELOG.md` during
the run. `scripts/release-notes.sh --to <revset>` selects another endpoint.
The `CHANGELOG.md` of the working copy must then match the one of that
revision.

The full release preparation calls the same script only when Unreleased is
empty. So a release never generates notes again that you already reviewed. To
refresh the notes, run the explicit task.

The writing instructions are one file, `scripts/release-notes/SKILL.md`. Grove
stages it into each invocation as an input beside the evidence. The prompt
tells the harness to read the file and follow it. The file is outside
`plugins/` on purpose. It is not a session kind and has no task-tree
lifecycle. The writer must not depend on the discovery of an installed skill.

Both paths need an independent installed Ravel and your owner configuration.
Ravel reads `~/.config/ravel/config.rhai`. The configuration must route `release-notes` to a
noninteractive command that keeps its writable state in the scratch directory.
The headless route of Grove’s sample runs the staged Codex helper.

Install Ravel. Copy the sample only if no owner configuration
exists:

```sh
brew install linkuistics/taps/ravel
mkdir -p ~/.config/ravel
# Preserve an existing configuration; read and edit this copy before launching.
cp assets/ravel-policy/sample/config.rhai ~/.config/ravel/config.rhai
```

That Ravel install needs no `brew trust` step. A fully qualified name trusts the
formula that it names, and `ravel` loads no other formula from the tap.

A release with existing Unreleased notes generates nothing. The generation
builds only `grove` and `grove-llm`. It resolves Ravel on PATH and uses its
supported public CLI version. The release task selects no harness, no model and
no permission policy. It builds no Ravel executable or worker.

The skill asks for a short Markdown section body that rests on the supplied
changes. `grove run` copies the input files into a private working directory.
The inputs are `SKILL.md`, `previous-changelog.md`, `current-unreleased.md`,
`changes.txt`, `changes.diff` and the optional headless helper
`codex-headless.sh`. Grove then runs `ravel start-session` in that directory.
Ravel selects the command and supervises the harness.

The harness follows the completion instructions of the invocation and writes
`release-notes.md`. An empty body or a `##` heading fails before any change to
the changelog or to `main`. The task uses `--ui auto` to show the invocation.
Its host build runs `cargo build --locked -p grove -p grove-llm` only when the
task generates notes. During a release, existing notes skip that build and the
LLM call.

#### The harness sandbox

Grove does not confine the writer. The harness sandbox that your Ravel
configuration selects is the only boundary. The writer can read each file that
your account and that sandbox permit, the parent project included.
[Standalone invocations](specs/standalone-invocations.md#the-harness-sandbox)
states the contract.

The staged Codex helper runs Codex with `--sandbox workspace-write`. That mode
permits writes in the working directory and in `TMPDIR`. The exit channel of
Ravel is in the system temporary directory, so the ending command reaches
Ravel. The helper uses your own Codex home. A token refresh therefore changes
your own sign-in file.

The helper checks the sign-in with `codex login status` before it calls a
model. If Codex has no sign-in, the helper stops and names the remedy
`codex login`. A route to Claude Code needs its own headless sign-in and its
own sandbox. The release task does not require or inspect the credentials of
another harness.

`GROVE_RELEASE_RUNTIME_READ` has no effect, and the release task sends no
`--runtime-read`. When a writer fails, the shared script keeps the error and the
transcript. It then names the sign-in and the sandbox of the release-notes kind
as the two causes to examine.

A missing or refusing policy stops the release before its version cut. A failed
build, a failed invocation or an invalid output stops it too. Fix the cause,
or write the Unreleased notes yourself, before you retry the preparation. The
tests of the release preparation use a deterministic runner fixture and make no
paid LLM calls.

<!-- tc: pending because the conversion has not reached this part of the document -->

## Prerequisites

Install `cargo-release`, authenticate the GitHub CLI, and keep a clone of the
Homebrew tap at `~/Development/homebrew-taps`:

```sh
cargo install cargo-release
gh auth login
git clone https://github.com/Linkuistics/homebrew-taps.git ~/Development/homebrew-taps
```

Set `GROVE_TAP_DIR` if the tap clone lives elsewhere. The tap checkout must be
clean and on the branch you intend to push. Check all build and publishing
prerequisites before starting:

```sh
scripts/release-doctor.sh
git -C "${GROVE_TAP_DIR:-$HOME/Development/homebrew-taps}" status --short --branch
```

The doctor checks the pinned Rust toolchain, all release targets, Zig,
`cargo-zigbuild`, GitHub authentication, and the development Bun that the
root `mise.toml` pins.

<!-- tc: on -->

The asset gate runs the Rhai caller assets through Ravel's public
`start-session`. `task check` resolves Ravel from PATH, and
`GROVE_TEST_RAVEL=/absolute/path/to/ravel` selects another installation.
Ravel 2 uses `config.rhai` with schema 4; it has no SDK or typechecker.

Before a release, check the assets against the installed public runtime:

- Run `task ravel:policy RAVEL=/absolute/path/to/ravel`.
- Run `task release:formula:test` and `task release:installed` against the
  published Ravel 2 installation. The checks use `config.rhai` and resolve
  the six keg sources with no settings.
- Give `task release:formula:test` the published Grove keg in `OLD`. The
  test compares the `resourceDigest` of each installed source with that of
  the plain checkout of the same commit. For core, that checkout is `HEAD`, so
  commit `skills/looper/plugins/looper` first. The test then installs and upgrades the keg
  in a private Homebrew-shaped prefix and checks the installed skill sources.
- `task release:formula:test` also needs `claude` on PATH. It checks that
  each marketplace file at the keg root names a plugin in the keg. It then
  runs `claude plugin validate` on the installed keg in a scratch HOME.
- Give `task release:formula:test` the tap working copy in `TAP`, Ravel's
  formula or template in `RAVEL_FORMULA` and its archive in `RAVEL_ARCHIVE`.
  It then runs the shared directory seam. Homebrew's own linker links the
  keg beside Ravel's keg and the tap's skill formulae, in private prefixes.
  The archive must be admitted by `scripts/ravel_target_inputs.py`. The
  test downloads the archive of each tap formula. `task tap:formula:test`
  takes the same two Ravel inputs and runs the seam for its formula, beside
  the other skill formulae of the tap. It checks the layout that
  `scripts/skill-formulae.json` declares for its formula. It compares each
  native-only plugin and marketplace file with the keg of the formula on
  the tap's `origin/main`. Set `TAP_BASE` to compare with another revision.
- `bash scripts/check.sh` does not run the seam, because the seam needs
  Homebrew and a recorded Ravel 2.0 archive. Run `task seam:shared-directory`
  after a change to Homebrew or to a skill formula. The section "Shared
  default directory acceptance" of `docs/specs/codex-skill-provisioning.md`
  states its cases and repeat conditions.
- Run `task release:upgrade` with the old installation in `OLD`. It upgrades a
  scratch copy of a Grove 22.8 installation, as Homebrew does. Each native
  entry, link, mode, pointer and byte must stay the same, and an active 22.8
  session must complete.

The installed checks verify Ravel's public executable and its archive layout.
Host Bun and Node are not runtime dependencies of either installed project.

<!-- tc: pending because the conversion has not reached the rest of this document -->

The doctor also checks an Apple silicon Mac and running arm64 Docker with a
kernel of 6.7 or later, before cutting a version. It installs nothing.
`task release:archives` rehearses all three builds without a tag. Installed
smoke fetches the independently released Ravel target archives, validates their
pinned digests/targets/exact layouts, and never builds a bundled worker. See
[ravel-target-inputs.md](ravel-target-inputs.md) for offline inputs and refusals.

### Installed smoke test

On each Linux target, the general runner uses the floor container and the
[QEMU floor route](linux-floor-qemu.md). Their emulator and probes are
test-only resources, outside the production archives.

A matching archive is not evidence until it has executed on its target. The
release task runs `scripts/release-smoke.sh --archives target/dist` after the
build and before anything is pushed or published. `task release:smoke` runs the
same test on archives it rebuilds from the working copy, as a rehearsal or a
regression check. `TARGETS=aarch64-unknown-linux-gnu` limits it to one target,
as for `task release:archives`.

<!-- tc: on -->

Each Grove archive must match the exact manifest. Before any executable runs,
the independent Ravel inputs pass the archive admission checks. Admission
uses the published Ravel 2.0.0 archives and downloads each missing target
archive into its default directory. Grove and Ravel unpack into separate
prefixes with independent versions.

On each target, the caller cases run the Rhai assets against the Ravel prefix
with an isolated HOME. On Linux, the smoke also runs the directory case,
`scripts/grove-floor-directory-case.sh`. It is the check that publishes
skill snapshots from the release archive at the glibc 2.17 floor.

At the end, the smoke records every target, including any target it could not
run and the reason. [ravel-target-inputs.md](ravel-target-inputs.md)
records the pinned archives and admission requirements.

The child PATH holds only selected system utilities and Ravel. The cases exercise
these subjects: Grove lifecycle, standalone output publication, public result
consumption, readable caller imports and direct or symlinked Grove fronts. The
cases assume no host Bun or Node, no shared Cellar and no equal version. The
lifecycle fake supplies a teardown marker and retires no real work. Rust fixtures
check the jj and lifecycle operations. [The delivery boundary](grove-delivery-contraction.md)
names each retained caller fixture and the retired package behaviours.

<!-- tc: pending because the conversion has not reached the rest of this document -->

- **macOS arm64** runs natively, so it needs an Apple silicon Mac.
- **Each Linux target** runs in the CentOS 7 userland of its architecture, the
  glibc 2.17 floor, pinned by digest. It runs there under a pinned user-mode
  QEMU that emulates the target's CPU floor: Nehalem for x64, the Cortex-A53
  for arm64. Linux arm64 first runs natively too, as an ordinary container of
  that image. Two controls must fire on every run. A binary built against
  glibc 2.25 must be refused, or the userland is not enforcing its floor. A
  probe that executes one instruction beyond the CPU model, AVX2 on x64 or an
  Armv8.1 atomic on arm64, must be killed by SIGILL under that model, and must
  run under the same QEMU with `-cpu max`. Every ELF file in both project archives must
  also match the emulator's registration, so automatic kernel exec follows the
  pinned CPU model. A direct invocation of the emulator is outside this
  deterministic test claim.
- **The emulated runs** pivot into the userland inside an ordinary arm64
  helper container and drop all bounding capabilities/groups to uid/gid 1000
  with no-new-privileges before target execution. The emulator is registered in a binfmt_misc instance private to
  that container's user namespace, so Docker's settings and global
  registrations are untouched. The helper uses a pinned
  default-deny seccomp allowlist. It adds only the mounts and the private
  user and mount namespaces of the set-up, and it keeps Docker's masked
  system paths. It adds no outer capability, and has no network and
  read-only inputs. x64 uses a pinned QEMU 10.2.3 from
  `tonistiigi/binfmt`, because Docker Desktop's own QEMU crashes CentOS 7's
  x86-64 userland. arm64 uses the `qemu-aarch64` of Debian's `qemu-user`
  10.2.2, because that image leaves out its own architecture's emulator. The
  run pulls the pinned `centos:7`, `tonistiigi/binfmt` and `ubuntu:24.04`
  images. It downloads the Debian package from snapshot.debian.org once, into
  `target/qemu-user/`, and refuses it unless its SHA-256 is the pinned one.
  Zig builds the probes and the emulators' small interpreters. Docker must be
  arm64, as Docker Desktop is on Apple silicon, with a kernel of 6.7 or later
  and addresses at least 48 bits wide. Any other Docker is refused.

Neither a container nor user-mode emulation observes the kernel floor. Ravel
owns the pinned Bun runtime's supported kernel/CPU contract and its notices;
Grove consumes the public release pins. Existing emulator/floor rationale is
recorded in the historical [runtime evidence](design/harness-selection-and-execution/runtime-evidence.md#installed-smoke).
Rerun `task release:smoke` after changing caller assets, either installed layout,
Grove native dependencies or admitted Ravel release inputs. Final all-target
acceptance is required before publication.

<!-- tc: on -->

<a id="one-release-eight-packages-one-tag"></a>
## One release, six product packages, one tag

Grove's product crates take `version.workspace = true`. They share one workspace release
version, one changelog and one tag (`docs/specs/module-decomposition.md`, decision 1).
Only `crates/grove` has a release. The other product packages carry
`[package.metadata.release] release = false`. The separately versioned
`book-validation` authoring tool also disables release.

Ravel is outside this workspace. The Ravel project releases it independently, and it is a Homebrew runtime dependency.

**The `book-validation` crate needs a `release = false` line, and until v20.2.0 it did not have one.**
This page used to say the opposite. It said that a version of its own was enough to
keep the crate out of a cut. The cut of v20.2.0 measured that claim as false.

`publish = false` stops `cargo publish` and nothing else. Without the line, the crate
is a released package like any other. A cut bumps it from `0.1.0` to `0.2.0` and tags
against it. The cut also runs `pre-release-replacements` a second time against the one
`CHANGELOG.md`. That run writes a `## v0.2.0` heading into the changelog of Grove, beside
the real one.

The version of `book-validation` has no relation to the version of Grove. That makes the
second heading absurd, and not only a duplicate.

The exclusion also lets the cut run at all. cargo-release forces
`consolidate-commits = true` on every package in a `shared-version` group. The six
inheriting crates form that group. `book-validation` carries its own version, so it is
not in the group.

A `release.toml` that asked for `false` therefore reached only that one crate. The cut
refused with `error: inconsistent `consolidate-commits` setting` and released nothing.
`release.toml` records the measurement and the command that prints the resolved value
per package.

**That line answers a question. It does not defer one.** `release = false` means no tag,
no changelog section and no publish of its own. It does **not** mean a frozen version.

The line settles whether an extracted crate is ever published on its own.
`ordinal-fs-tree` is the main case. It is not published on its own. The library crates
ship inside the cut of Grove, with the version of Grove. None has a release lane of its
own.

A crate published separately owes consumers a version they can pin and a changelog they
can read. A crate consumed in-tree gains nothing from a second lane. A second lane is
ceremony.

Removing the line from a member does not open the question. It corrupts the cut. A
throwaway workspace fixture measured this against cargo-release 1.1.2. Dropping the line
from `crates/ordinal-fs-tree` makes the cut release two packages.

The cut then runs `pre-release-replacements` **twice** against the one repository-wide
`CHANGELOG.md`. That leaves two `## v<version>` headings. The first heading is empty,
and the entries of the release sit under the second. The cut also attempts the same
`v<version>` tag twice.

The `exactly = 1` guard does not catch this, because each replacement sees a freshly
re-seeded `## Unreleased`. A library crate needs its own tag shape and its own changelog
before it can have its own lane. Those are the real cost of *published on its own*.

<!-- tc: pending because the conversion has not reached this part of the document -->

## 1. Prepare the release

Record the shipped behavior under `## Unreleased` in
[`CHANGELOG.md`](../CHANGELOG.md). If the release adds, removes, or renames a
session kind, say so explicitly there. A kind is selected for
[when its leaf launches](specs/harness-selection-and-execution.md#diagnostics),
so an added kind breaks no owner's policy on upgrade — it stops the
first task of that kind, in the middle of a workstream, until the policy routes
it, and the release note is what lets an owner add the route ahead of it.

For a tree-grammar release, prepare converted scratch copies and verify them
with the release candidate before installation. Obtain the human's approval
for the concrete cutover and confirm that other Grove drivers are stopped.
Install the matching binary and plugin together, convert the intended live
trees only under that approved cutover, and verify each with the installed
reader before restarting its driver. A driver already in memory keeps its
parser; do not relaunch it after converting its tree. Include both the source
workspace and any release-created copy of its tracked `.grove/` in verification.

For a session-signal release, carry out the [signal-contract cutover](#signal-contract-cutover)
before starting the release task. The releasing finish must preserve the helper
its current driver understands before installation replaces it.

Then run the normal checks as one command:

```sh
bash scripts/check.sh
```

The list lives in the script and nowhere else. It used to be spelled out here
*and* in [`ARCHITECTURE.md`](ARCHITECTURE.md#verification), and the two copies
had already diverged: only this one ran `shellcheck`. A check that has to be
retyped is a check that gets partially retyped, which is how `cargo fmt --all
--check` came to sit in both lists while drifting red.

Describe the finished change and move `main` to it. A change already based
directly on `main` needs no merge commit:

```sh
jj describe -m "<change description>"
jj bookmark set main -r @
```

Inspect `jj status` and `jj log` before continuing. Keep unrelated working-copy
changes out of the release.

<!-- tc: on -->

## 2. Cut the version

Start an empty change on `main`. `cargo-release` drives Git, so it must commit on the
intended parent:

```sh
jj new main
cargo release patch
cargo release patch --execute
```

The first `cargo release` is a dry run. The executed command does these things:

- It bumps `[workspace.package] version` in the root `Cargo.toml`. All six product
  crates inherit that one field, so they move together.
- It updates `Cargo.lock`.
- It closes the `## Unreleased` section of the changelog.
- It creates a `chore: release v<version>` commit.
- It creates the corresponding `v<version>` tag.

Use `minor` or `major` instead of `patch` when appropriate.

Inspect the imported release change. Then move and push the bookmark:

```sh
jj log -r 'main::@'
jj bookmark set main -r <release-change>
jj git push -b main
```

Jujutsu does not push tags, so pushing the release tag is the one intentional Git
mutation of the repository:

```sh
git push origin v<version>
```

Do not omit the tag. The GitHub Release created below is attached to it.

### If an agent session's classifier refuses `cargo release`

`release.toml` records that the refusal is not inherent to these invocations. It depends
on the harness and the permission configuration of the session. `release.toml` says to
fall back to the constituent commands.

Step 3 names the commands for the publish step. The commands for the cut are below.
They were used for the v19.0.0 cut, when `cargo release major --execute --no-confirm`
was refused.

Make the three edits that `cargo release` would have made. Then let jj and git make the
two artifacts that it would have created:


```sh
# 1. the version — ONE field, the workspace's. All six product crates take
#    `version.workspace = true`, so editing `[workspace.package] version` in the
#    root `Cargo.toml` moves all six together; no member manifest is touched.
#    Edit `version = "<old>"` → "<new>" there, then:
cargo check                                  # rewrites Cargo.lock's product entries
# 2. close the changelog heading, exactly as pre-release-replacements would:
#    insert `## v<new>` two lines under the standing `## Unreleased`
# 3. the release change, the bookmark, and git's HEAD
jj describe -m "chore: release v<new>"
jj bookmark set main -r @
jj new                                       # parks git HEAD on the release commit
git tag -a v<new> -m "Release v<new>"
git describe --tags --exact-match HEAD       # the precondition release-build.sh checks
```

Before tagging, inspect the change. It must be exactly the root `Cargo.toml`, `Cargo.lock`
and two added `CHANGELOG.md` lines. That is the whole of what the automated cut
produces. The `jj new` is not optional. A colocated `HEAD` follows the **parent** of the
working copy. Without `jj new`, the tag lands on the wrong commit and `release-build.sh`
refuses.

<!-- tc: pending because the conversion has not reached this part of the document -->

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
  ( cd "$(dirname "$t")" && env -u GROVE_LAUNCH_DIR -u RAVEL_EXIT_FILE -u GROVE_PROVIDER_EVIDENCE -u HARNESS_DISPATCH_EXIT_FILE -u HARNESS_DISPATCH_RUN_ID -u HARNESS_DISPATCH_STATE_DIR -u GROVE_SIGNAL_FILE -u GROVE_RUN_SIGNAL_FILE -u GROVE_HARNESS_PID -u GROVE_CLAUDE_PID ./path/to/new/grove-llm pick )
done
```

The authority removals matter: without them the probe inherits the calling
session's admission, ending or provider evidence. Current Ravel and original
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

### Historical v22.0 complete-channel to v22.1 dispatch cutover

The sequence below records the earlier complete-channel transition. It is not
the current independent-Ravel upgrade recipe. For this extraction use the
[complete-keg transition](legacy-driver-transition.md), retaining the original
driver and ending command through final finish. New Ravel launches receive
Grove's exact canonical end-session instructions and returned-result convention;
Ravel adds neither itself.

The v22 → supervised-dispatch release removes `grove-llm complete`. A v22
session sends its disposition through `GROVE_SIGNAL_FILE`; the candidate's
session sends `harness-dispatch exit` and a finish separately records teardown.
The binaries and skills must cross that boundary together. A driver already
running in memory does not acquire the new contract when PATH changes.

1. Inventory every live grove, including secondary jj workspaces and locations
   outside `~/Development`. Identify its running driver, current session and
   launch contract. Review the concrete cutover with the owner before publishing.
   Stop the other drivers and their sessions deliberately, let their supervision
   cleanup finish, and retain their trees and workspaces for restart. Do not
   retire their current leaves merely to stop them. The releasing finish is the
   sole exception: it stays under its original driver until its final signal.
2. Prepare the owner policy before replacing binaries. Remove reliance on
   `request.params.repo` and `request.params.session_name`, keep the owner's
   harness/model choices, and derive any secondary-workspace grant from
   `request.cwd/.jj/repo`, as the [sample policy](../assets/ravel-policy/sample/policy.ts)
   shows. Ignore old parameters rather than rejecting their presence: v22 still
   supplies them. Draft and inspect the edit under both versions, then obtain
   the owner's confirmation before applying a personal policy change. If the
   policy is already migrated, inspect and record that fact; no rewrite is needed.
3. Rehearse with the candidate binaries and matching skills in a scratch prefix,
   a scratch grove and a **temporary HOME and CODEX_HOME**. Copy only the owner
   policy and the harness configuration/credentials the trial needs, with private
   permissions. A candidate writes no skills, but Grove 22.8 and earlier
   provision Codex skills on bare launch, and the trial harness reads its skills
   and configuration from HOME. A scratch binary prefix alone isolates neither
   from live sessions. Scrub
   `GROVE_SIGNAL_FILE`, `GROVE_RUN_SIGNAL_FILE`, `GROVE_LAUNCH_DIR` and
   `HARNESS_DISPATCH_EXIT_FILE` before launching the scratch driver, and place the
   scratch `bin` first on its PATH. Offer an attended real-harness trial and
   record whether it ran or was declined, its observed endings and any limits.
   Keep trial credentials out of artifacts and remove their scratch copies once
   all trial processes have stopped.
4. If the releasing finish was launched by v22, preserve its **v22** helper
   outside the Homebrew keg, from the original session workspace, before the
   release task. Verify the version and byte identity:

   ```sh
   mkdir -p .jj/v22-cutover
   cp -p /opt/homebrew/Cellar/grove/22.0.0/bin/grove-llm .jj/v22-cutover/grove-llm
   .jj/v22-cutover/grove-llm --version
   shasum -a 256 /opt/homebrew/Cellar/grove/22.0.0/bin/grove-llm .jj/v22-cutover/grove-llm
   ```

   Adapt the source to the actual installed v22 keg. Keep the preserved helper's
   absolute path available when moving to the default workspace for release.
   [Homebrew removes old versions during upgrade](https://docs.brew.sh/FAQ),
   unless cleanup is disabled; do not assume the v22 keg will remain. A symlink
   into that keg is not preservation. The checked macOS v22 helper links only
   system libraries and still writes `done\n` after relocation.
5. Integrate and verify the intended change, then run `task release:major` from
   the default colocated workspace under the authorized finish sequence.
   Complete publication, installation and the release's verification before
   signalling success. Grove's keg carries the skills with the binaries, so the
   installed release updates both. Keep other
   groves stopped until their binaries, skills and policy agree. After a partial
   release, resume the unfinished step rather than cutting another version.
6. Return to the original finish workspace. A finish launched under v22 ends
   with its preserved helper, **as its last action**, retaining its original
   `GROVE_SIGNAL_FILE` environment:

   ```sh
   /absolute/original/workspace/.jj/v22-cutover/grove-llm complete --done
   ```

   Invoke it directly, never through cargo, whose environment guard clears the
   authority. Do not scrub the live channel here, redirect it to the trial
   channel, or substitute the newly installed `record-teardown` / dispatch exit.
   This v22 driver knows neither of those new ending operations. It has already
   resolved dispatch beside its canonical executable in the old keg, so a
   relaunch after cleanup would try the removed path. `complete --done` finishes
   the existing driver without another launch. A finish launched under the new
   driver instead runs `grove-llm record-teardown`, then `harness-dispatch exit`.
7. After the releasing driver has ended, restart each retained live grove from
   its own working-tree root under the new installed pair and matching skills.
   Its live leaf is selected again with a fresh launch directory. Verify that
   the owner policy selects without parameters, its prompt names dispatch exit,
   and its next successful task ends and relaunches through that signal. Do not
   restart a torn-down releasing grove, which would scaffold a new workstream.

The v22 lookup is recorded in `v22.0.0:crates/grove/src/dispatch.rs`: it
canonicalizes `current_exe` once and passes its sibling dispatch path into the
loop. Its `grove-llm` admits the active session before `complete` and requires
the original signal path; relocation changes neither check. The release
preparation must verify this with the installed binaries rather than infer it
from the candidate's source.

<!-- tc: on -->

## 3. Build and publish

Build the three platform archives and render their checksums into a Homebrew
formula:

```sh
scripts/release-build.sh
```

Neither binary embeds or installs skills. Each archive carries core and the
five domain packs in `share/ravel/skills/`, one Ravel source each. The formula
moves them into `libexec/skill-sources/` and creates relative directory
symlinks at their former paths. Homebrew links those entries into Ravel's
default skill directory, and only Ravel delivers them
to a session. Startup and upgrade leave existing native installations,
including snapshots written by Grove 22.8 and earlier, unchanged.

Grove ships no manual installer. A release that changes an instructed verb
must deliver the methodology and CLI together.
`crates/grove-llm/tests/instructed_verbs.rs` verifies that contract. An existing
native skill installation can still differ from the installed CLI.
Describe changes to the instructed verbs in the changelog.

Each archive unpacks to one directory, `grove-v<version>-<target>/`, laid out
as an installation prefix. The following listing describes the archive.
The formula relocates its skill sources as stated below.

```text
bin/grove
bin/grove-llm
libexec/ravel-policy/README.md                   readable caller documentation
libexec/ravel-policy/grove.rhai                  Grove task/context adapter
libexec/ravel-policy/provenance.rhai             caller-owned provider receipts
libexec/ravel-policy/examples/                   readable Rhai examples
libexec/ravel-policy/sample/config.rhai          owner-editable configuration, schema 4
share/ravel/skills/grove-core/                   skills/looper/plugins/looper of the built tree
share/ravel/skills/<pack>/                       each pack of plugins/packs.json
LICENSE
README.md
```

The installed keg keeps the caller assets and marketplace files at their
archive paths. Each source becomes `libexec/skill-sources/<source-id>/`, with
a relative directory symlink at `share/ravel/skills/<source-id>`. The
[delivery specification](specs/codex-skill-provisioning.md#shared-default-directory-acceptance)
requires actual Homebrew linking beside other skill formulae and Ravel.
Formula validation and release acceptance run that seam. A resolution that
names only one keg cannot establish the shared-directory guarantee.

The `*.rhai` files are caller assets for Ravel 2. Grove resolves independently
installed Ravel from PATH. The formula installs `libexec/ravel-policy` and
depends on the unversioned `linkuistics/taps/ravel`.

An archive user must independently install Ravel and keep each project's whole
prefix intact.
The build copies `skills/looper/plugins/looper` of the built tree to
`share/ravel/skills/grove-core/`. It copies each pack's source directory from
the same tree. `task check:packs` read those directories, so the keg holds the
bytes that the check accepted.
Each copy keeps executable bits and links.

`archive_manifest` in `scripts/release-common.sh` lists every file with its
Git mode. The build checks each archive against it as soon as it packs the
archive. Four faults stop the build before it renders the formula. They are a
missing or unexpected entry, an entry with another Git mode, an extra
directory, and a pack record that cannot be read. The build then
removes the failed archive.

Archives are
packed without macOS extended attributes. They hold none of the AppleDouble
`._*` files that macOS's `tar` would otherwise add and hide when it reads them
again. The check reads them as GNU `tar` would.

A change that ships another file adds it to that list.
`scripts/check.sh` runs `bash scripts/release.test.sh` before any cut.
It fails when the list disagrees with the complete caller asset tree or the
formula. A failure at this step is therefore a build fault, not a stale list.
Fix the fault and rerun `scripts/release-build.sh`.

Do not cut the tagged version again. The build also refuses a tag that differs
from the workspace version.

Then smoke-test exactly the archives about to be published, as the release task
does:

```sh
scripts/release-smoke.sh --archives target/dist
```

<!-- tc: pending because the conversion has not reached this part of the document -->

### If the installed smoke test fails

At this step the version is cut on this machine only. The release commit, with
`main` moved to it, and the `v<version>` tag exist locally; nothing has been
pushed or published. Each failure names its target and the check that failed,
so read it before choosing a path.

- **The environment failed**: Docker stopped, an image or the Debian package
  could not be fetched, or the host slept. The archives are not in question.
  Correct the cause and rerun `scripts/release-smoke.sh --archives target/dist`
  until it passes. Then resume at the release task's next step: `jj git push -b
  main`, `git push origin v<version>`, `scripts/release-publish.sh`, and §4.
  Do not rerun the release task, which refuses a tagged `main`.
- **An archive failed a floor or a case.** Do not publish it. Nothing has left
  this machine, so undo the cut rather than resuming it. `main` must still name
  the release commit; abandoning it moves `main` back to its parent:

  ```sh
  jj log -r main                      # must be "chore: release v<version>"
  git tag -d v<version>
  jj abandon --retain-bookmarks main
  ```

  Fix the defect on `main`, then run the release task again; it cuts the same
  version. If the failure shows that the compiled worker cannot meet a floor,
  that is the reopen condition of the
  [worker decision](adr/policy-evaluation-precedes-the-launch.md):
  stop and escalate with the evidence. Do not weaken the floor or the test.

Inspect `target/dist/`, which should contain three `.tar.xz` archives and
`grove.rb`. Then publish both repositories:

```sh
scripts/release-publish.sh
```

The publish script performs these operations in order:

1. Creates the `Linkuistics/grove` GitHub Release and uploads the archives.
2. Copies `target/dist/grove.rb` to the tap's `Formula/grove.rb`.
3. Commits `grove v<version>` in the Homebrew tap and pushes that repository.

If the first operation succeeds but the tap push fails, do not rerun the whole
script: the GitHub Release already exists. Fix the tap checkout, copy the
generated formula, and commit and push it from the tap repository.

<!-- tc: on -->

## 4. Check the installation

Refresh Homebrew, and install or upgrade Grove:

```sh
brew update
brew upgrade grove
grove --version
```

If Grove is not installed yet, use `brew install linkuistics/taps/grove` in
place of `brew upgrade grove`. Run `brew trust linkuistics/taps` before that
first install. A fully qualified name trusts only Grove, and Homebrew refuses
Grove's dependency `ravel` from a tap that is not trusted. The release task
runs that trust step before its own first install.
[Homebrew's Tap Trust page](https://docs.brew.sh/Tap-Trust#installing-from-a-tap)
gives the rules.

Make sure that the reported version matches the tag. Make sure that the GitHub
Release holds all three archives. `grove-llm --version` must match the tag of
Grove. `ravel --version` has its own version.

`brew test grove` checks the two Grove commands and the installed Rhai caller
assets. It also runs a fake lifecycle through the public CLI of Ravel, without
Bun or Node on the host. Homebrew runs that test inside its own sandbox. The
release task also checks the publication of a standalone output outside that
sandbox:

```sh
bash scripts/grove-installed-smoke.sh "$(brew --prefix grove)" \
  "<released-version>" "$(brew --prefix ravel)"
```

The formula test and installed smoke use the unversioned Ravel dependency.
They exercise Rhai configuration through its installed public CLI with fake
agents and no model launch.

<!-- tc: pending because the conversion has not reached the rest of this document -->

Both checks are required during recovery too. If a published formula's test
fails because of the test itself, correct the formula's test, commit/push the same-version tap correction through jj, refresh the
tap, then run `brew test grove` and the installed-smoke command above. Preserve
the existing tag and tested archives; resume verification without another cut.

The formula’s caveats show `config.rhai`, Ravel’s default skill directory and
the commands of the hook adapters. They copy the sample from the installed
caller assets only when the owner has no configuration. The off value belongs
in the `skills` object of the settings. Preserve an existing configuration,
read/edit a new one before running, and keep relative helpers together.
Installation and upgrade never write an owner configuration. Earlier
`config.kdl` and `.grove.kdl` files are ignored.

The read-only monitor ships inside `grove`, not as a command of its own. Check
`grove view --help` from the installed binaries,
then run `grove view /path/to/worktree` in a terminal and edit a scratch tree
externally to check automatic updates. The viewer needs no launch policy,
jj workspace or skill installation. Its binary PTY regression tests cover live
edits, wide Markdown, resize, recovery and terminal restoration.
