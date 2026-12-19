# Deliver Ravel

Suppose that you have Ravel and [Grove](https://github.com/Linkuistics/grove)
on your Mac. You upgrade Ravel, and Homebrew stops when it links `bin/grove`.
Your shell can no longer find `ravel`. Did the new version install?

In a private test of a candidate package, it did. The separate Grove
installation still owned that link. Homebrew installed the new files but
could not link them into the shared commands. For that case, follow
[Recover the links](03-a-complete-session.md#recover-the-links).
Do not overwrite the other program's links.

Why does a Ravel upgrade write `bin/grove`? From Ravel 2.1, one release
supplies all three commands, the configuration examples and the skills.

Grove drives a tree of tasks in `.grove/`. It calls the Ravel CLI,
`ravel`, to run one session at a time. A
[session](02-actors-and-words.md#caller-and-owner) is one
`ravel start-session` run. It supervises one program, usually an agent
program, until that program sends its result or the session fails.
Grove's helper, `grove-llm`, works with that tree. The
commands and the task directory keep their names.

| What you want to check | Where to start |
|---|---|
| The launcher alone, on your host | [Install a local build](10-develop-ravel.md#install-and-test-the-installed-files) |
| The three programs and the files they share, on each target | [Build archives](#build-archives-before-a-release) |
| A new installation, a link conflict or a return to the old version | [Rehearse the upgrade](#rehearse-the-upgrade) |
| A release for users | [Prepare a version cut](#prepare-a-version-cut) |
| An interrupted release | [Find the first incomplete step](#recover-a-partial-release-without-another-bump) |

A change to one skill can require a new launcher feature or a skill
from another source. A single release lets you test that combination.
Even a change to one skill now needs a Ravel release to reach users.
There is no separate Grove or skill release.

Run the tasks below in `launcher/` with the
[checkout tools](10-develop-ravel.md#prepare-a-checkout) active.
Relative paths start there unless the text names another directory.

## Keep the version and executable together

Before you build or deliver anything, you need to know which build a
command comes from. For the combined package, `ravel --version` identifies the product
version. Both `grove --version` and `grove-llm --version` report the
looper build. For the first combined release both say `22.15.0`,
just as the last separate Grove commands do. A version check alone
cannot tell you which package owns the command.

| Identity | How to check it | What it tells you |
|---|---|---|
| Product version | Compare `launcher/Cargo.toml` at the repository root, the tag and the version line of chapter 3 ([how a release writes it](#keep-the-book-with-its-release)). | Both launcher packages take the workspace version. A checkout between cuts still reports the previous version. |
| Source revision | Compare `share/ravel/notices/REVISION` with the commit of the tag. | The two workspaces, the configuration examples and the skill sources come from that revision. |
| Archive bytes | Compare the SHA-256 digest of each target file with `archive-checksums`. | A different build with the same version can have different bytes. |

The [configuration worker](07-the-parts-of-ravel.md#the-installed-executable-supplies-both-roles)
is a second copy of `bin/ravel`. It evaluates the owner's configuration
script, in Lua or Rhai, in a separate process. Thus, the Ravel CLI can
enforce a deadline. The worker gives the Ravel CLI a build identity in its
first message. A mismatch gives `worker_identity_mismatch` and exit status 5
before evaluation.

That identity check concerns `ravel` alone. It cannot check the other
programs or the skills.

<!-- tc: depart synonym-rotation because launch names the creation of the managed process, while start names another process or step -->
The [runner](07-the-parts-of-ravel.md#the-runner-owns-the-local-job-mechanics),
the library code that launches and supervises the managed job, remains
private to the Ravel CLI. Other programs invoke `ravel` as a child process.

## Build archives before a release

Before a release, you can build archives from your checkout and examine
them. `task release:archives` builds these local archives without a
[version cut](#prepare-a-version-cut), the step that selects the next
version and creates its tag. With no `TARGETS` argument, it builds these
targets:

| Target | Archive contents run on |
|---|---|
| `aarch64-apple-darwin` | Apple silicon macOS |
| `aarch64-unknown-linux-gnu` | Arm64 GNU/Linux |
| `x86_64-unknown-linux-gnu` | x86-64 GNU/Linux |

The target names spell arm64 as `aarch64` and x86-64 as `x86_64`. This
chapter uses the target spelling only in target names and in the support
statement.

Install the tools of `looper/` through mise as well as those of `launcher/`. The full workflow needs an Apple
silicon Mac, Bash 4 or later, Task, rustup, curl, tar with xz and ShellCheck.
The Linux builds also need Zig, cargo-zigbuild 0.23.3 or later and both Linux
Rust target libraries. The Linux smoke tests need an available `linux/arm64`
Docker daemon with kernel 6.7 or later.

The kernel requirement comes from the emulated routes. They register QEMU in a
private `binfmt_misc` instance, which Linux 6.7 and later gives each user
namespace. Thus, the registration does not change the Docker host's own
registrations. The
requirement applies to the test environment. It is not Ravel's minimum
kernel.

`task setup` supplies the book tools of the checkout. Each workspace has its own
Rust dependencies and tools. The launcher embeds Lua and keeps Rhai
for the 2.x transition. No separate language installation supplies either
engine.

The release build puts rustup's tools first on `PATH` when its shims exist.
Those shims read `rust-toolchain.toml`, which selects Rust 1.99.1 with the
three target libraries. An explicit `RUSTC` override can still select another
compiler. [The release doctor](#prepare-a-version-cut) checks the compiler
that the build will use and its target libraries.

Fragment: prepare the target libraries and build local archives. This recipe
omits tool installation and the command output.

```sh
rustup toolchain install
task setup
task release:archives
```

For an unreleased build, `scripts/release-build.sh` reads the commit
that the version-control tool Jujutsu (`jj`) calls `@`. That commit
includes your tracked edits. The build for a tagged release uses the clean
tagged commit. Both builds export source into a fresh directory, then
build the launcher and the two looper programs there.

The local task clears `target/archives` before the build. It puts
`ravel-v<VERSION>-<TARGET>.tar.xz` for each selected target there
with `archive-checksums`. The first line of `archive-checksums` holds the
source revision. Each later line pairs an archive digest with its file
name. Keep the files together. A change to the revision or the archive
bytes can make a later check of these files fail.

For a local macOS check, select only the native target. The task then
replaces the contents of the archive directory and does not check Linux.

Fragment: build only the macOS archive. This recipe omits setup and output.

```sh
task release:archives TARGETS=aarch64-apple-darwin
```

If an unreleased build fails, correct the reported cause and run the task
again. It creates no release tag or GitHub release. The later release
procedure builds fresh artifacts from the release tag into `target/dist`.

## Check the archive contents

After the build, check what each archive holds. Open its top directory,
`ravel-v<VERSION>-<TARGET>/`. The files below it depend on each other. For
example, a configuration script can import `examples/grove-static` from
`libexec/ravel-policy`. That module needs the other files in that
directory. If you move the directory, copy all of it.

| Path below the top directory | What the build puts there |
|---|---|
| `bin/ravel`, `bin/grove` and `bin/grove-llm` | Executables for one target |
| `share/ravel/examples/` | `static`, `sample` and `llm` in both Lua and Rhai |
| `libexec/ravel-policy/` | The files from `looper/assets/ravel-policy/` at the repository root |
| `libexec/skill-sources/ID/` | The complete tracked tree of `skills/ID/plugins/ID/` at the repository root, with resources, links and executable permissions |
| `share/ravel/skills/ID` | A relative [link to that source](#package-a-skill-source-for-the-default-directory) |
| `share/ravel/notices/` | `REVISION`, the launcher and looper licences, the skill licences and the dependency notices |
| `README.md` and `LICENSE` | The launcher's introduction and licence |

The seven values of `ID` are `communication`, `design`, `engineering`,
`looper`, `process`, `requirements` and `research`.
The build takes this list from `scripts/release-payload.py`.
The looper's own checks use `plugins/packs.json` in `looper/` to choose
the groups of skills that they check. That file does not control the archive contents.

The build generates `THIRD-PARTY-NOTICES.md` for the launcher and
`grove.md` and `grove-llm.md` for the two looper commands. Separate scans
keep dependencies of tools for book authors out of the looper notices.

The deployment view below shows this tree after a Homebrew installation,
with the links of the shared prefix.

![The three commands share one prefix. Each skill link leads to a private source. Homebrew adds the installation record and links the commands and sources into the shared prefix.](figures/installed-files.svg)

*Figure: The three commands and the skill sources come from one keg.*

[Open the installed-file view at full size](figures/installed-files.svg).

Compare the archive with [the installed layout](06-reference.md#installed-layout).
Homebrew adds `share/ravel/installation.json` when it knows the shared
prefix. The archive itself has no such record.

The packer compares the files, modes and link targets with the expected
contents before extraction. It also checks the links in a temporary
installation. A duplicate member cannot hide an incorrect file.

`task release:test` checks the manifest with damaged archives and
tests the product layout with stand-in programs and notices. It also
checks the Rhai examples. The metadata checks need macOS tools.

Fragment: test the manifest check. This recipe omits setup and output.

```sh
task release:test
```

The manifest check examines layout, types and execute permission. It does not
show that the executable behaves correctly. The installed smoke test does
that.

## Test the installed archive

`task release:smoke` builds the selected archives again, then tests them. With
no `TARGETS` argument, the task tests every target. A missing tool, a failed target or a selected
target that did not run fails the task. A skipped target never lets the
task pass.

Fragment: build and test all target archives. This recipe omits setup and the
output of each target.

```sh
task release:smoke
```

Each environment extracts its archive with its own tar into a fresh prefix.
It checks the version of the Ravel CLI and runs `scripts/installed-smoke.sh`, the same
script that [chapter 10's `task install`](10-develop-ravel.md#install-and-test-the-installed-files)
runs. That script tests both the direct path to the Ravel CLI and a relative symlink from
another prefix. Its private utility `PATH` has no Bun, Node or Grove. It
supplies a fresh home and temporary directory through a cleared environment.

The target check runs all three commands with `--version`. It checks
the libraries that the system loads for each command. The list must
include the C library and must contain no Lua library. On Linux,
the same check finds a Lua library for `rpm`. Thus, the check can find a
Lua library when one loads.

The launcher tests use shell programs in place of agents.
A program in a [session](02-actors-and-words.md#caller-and-owner)
sends one value with `end-session`. The Ravel CLI returns that
[opaque result](02-actors-and-words.md#the-managed-process-and-its-result)
unchanged after cleanup. The tests compare the result with the expected
file, down to its last byte.

| Check | What the test compares |
|---|---|
| Lua and Rhai | Each sample uses the copy of its static module beside it. Separate scripts check relative imports, measured reads and `--param`. |
| Result and diagnostics | Ordinary, empty, multiline and option-like results stay intact. The child's standard output goes to diagnostics. |
| Failures | A retired `policy.ts` entry gives `config_format_retired` and status 3. Without its inherited result path, `end-session` fails. |
| Grove | The installed driver uses the `grove-static` example from `libexec/ravel-policy` and a fake agent in a disposable task tree. Both direct and linked paths work. |
| Temporary resources | The sessions leave their temporary directory empty. |

No model or personal configuration script runs. The test does not exercise an
interactive terminal or all lifecycle failures.
[Chapter 9](09-jobs-signals-and-the-terminal.md) explains the terminal and
failure behaviour that this test does not cover.

## Read the platform checks correctly

A platform floor is the oldest library or CPU capability that a check
exercises. The Linux executable builds against glibc 2.17 through Zig. The
archive smoke test then runs it at each floor.

| Route | Environment and check |
|---|---|
| macOS arm64 | Native execution on the Mac that runs the task |
| Linux arm64, native CPU | Pinned CentOS 7.9 userland in arm64 Docker, with glibc 2.17 |
| Linux arm64, CPU floor | The same userland under QEMU 10.2.2 with the Cortex-A53 model |
| Linux x86-64, CPU floor | CentOS 7.9 under QEMU 10.2.3 with the Nehalem model |

Each Linux route checks that the userland reports glibc 2.17. A probe built
for that floor runs. A second probe needs `GLIBC_2.25`, and the userland
refuses it. The two probes show that the environment both runs valid programs
and refuses a newer library requirement.

The CPU controls use an instruction above each floor: an Armv8.1 LSE atomic
operation for arm64, and AVX2 for x86-64. At the floor, the instruction
causes SIGILL. The same probe runs under the same emulator with `-cpu max`.
Thus, the failure at the floor comes from the CPU model, not from a defective
probe.

Each emulated route checks that the Linux executables `ravel`,
`grove` and `grove-llm` match its emulator registration. Thus, QEMU runs all three programs. The routes also check the guest address
bounds and the presence of the vDSO, an interface that the kernel maps into a
process. The test programs run without network access, as an unprivileged
user, with read-only test inputs.

These checks show different limits:

| Observation | Limit |
|---|---|
| Native macOS smoke passed | It checks the host macOS version, not an older macOS floor |
| glibc and CPU controls passed | They check these userlands and CPU models, not every distribution or processor |
| Linux container or user-mode QEMU passed | It uses the host kernel and does not measure a minimum kernel version |
| Archive smoke passed | It checks the installed workflow, not the full process and terminal campaign |

The native-entry campaign measured aarch64 macOS and aarch64 Linux. x86_64
Linux is built and run only under emulation. Native x86-64 Linux remains
unqualified, with qualification tracked in
[Linkuistics/Ravel#1](https://github.com/Linkuistics/Ravel/issues/1). An
archive smoke pass does not change that support statement.

[Chapter 10's evidence map](10-develop-ravel.md#read-the-evidence-for-a-change)
names the separate archive and native-entry records. Those records name their
source revisions and measured environments. After a source change, run
`task release:smoke` again. It builds the archives again before it tests
them.

## Choose a formula channel

A Homebrew formula tells Homebrew which archive to download and how
to install and test it. A tap is a repository of formulae.
A keg is the directory for an installed version of a formula.
The combined release 2.1.0 is the switch from a separate Grove formula to
one Ravel formula. It changes two files of the tap `linkuistics/taps` in
one commit.

| File in the tap | What happens at the switch |
|---|---|
| `Formula/ravel.rb` | Move from 2.0.0 to 2.1.0. This formula now installs all three programs and the seven sources. |
| `Formula/grove.rb` | Keep the last version and checksums. Disable installation and direct the user to `linkuistics/taps/ravel` and the migration notes. |
| `Formula/ravel@2.rb` | Leave this transition formula at 2.0.0. |

A **channel** selects the Ravel formula for a release. Each cut needs
`CHANNEL`. Use `CHANNEL=unversioned` after the
[2.0.0 promotion](#promote-a-versioned-release), which made 2.0.0 the
unversioned `ravel` formula.
The task refuses `CHANNEL=versioned-2`, because the unversioned
formula now has major version 2. Both names describe delivery of the
same archives. They do not select different builds.

The switch also changes which package owns the shared links.
The disabled entry stops a new separate installation. It does not
remove an old keg, release its links or change a user's configuration.

## Package a skill source for the default directory

The Ravel formula writes the
[installation record](06-reference.md#default-skill-directory),
the file `share/ravel/installation.json`, into its keg. The record names
`$(brew --prefix)/share/ravel/skills`, the default skill directory. All
users of that installation share it. A Lua configuration script adds the
configured sources to that set, unless `defaults` is `false`. During the
Rhai transition, an explicit `sources` array replaces the set.

Another formula can put a skill source into that directory. It does not
install a real source directory there. Homebrew can replace a directory link
of one keg with a real directory when a second keg links into the same
directory. It then links each file of the first source separately. Each such
file link leaves the source boundary, and Ravel refuses the whole resolution
as `skill_resource_invalid`.

Thus, a formula installs each source as a private payload and exposes it
through a relative directory symlink, the **source alias**:

| Path in the keg | Content |
|---|---|
| `libexec/skill-sources/ID/` | The payload: the source directory, with its executable bits and its links |
| `share/ravel/skills/ID` | The source alias: the relative directory symlink `../../../libexec/skill-sources/ID` |

Homebrew links each source alias as one entry into
`$(brew --prefix)/share/ravel/skills/ID`, and it never links the files
inside a payload. Ravel's own `examples`, `notices` and `installation.json`
are in `share/ravel`, outside the skill directory. They are not sources and
need no alias. The specification `docs/specs/skill-discovery.md` gives the
rule in its section on a default source. `docs/skill-discovery-design-evidence.md`
gives its measurement against Homebrew's own link code.

## Prepare and test the Homebrew formula

Before a release puts a formula in the tap, you can render the formula and
test it against your local archives. Ravel's formula template is
`scripts/templates/ravel.rb.tmpl`. One template gives the formula of both
channels. The two texts differ only in the class line and the
`keg_only` line. Each selects one of the three target archives, installs
all three commands and the files under `libexec` and `share/ravel`, and writes the installation
record. The template has no Grove dependency.

`task release:formula` requires all three current-version archives in
`target/archives`. It checks each archive against the manifest. It renders
both formulae with the version and the archive digests, and it fails on a
placeholder that it did not replace. It also renders the deprecated `ravel@2.rb` that promotion puts in the tap.

Fragment: after the full archive smoke task, test the formulae. This recipe
omits setup, archive construction and output.

```sh
task release:formula
```

The task needs Homebrew on Apple silicon macOS. It loads each rendered
formula through Homebrew's Ruby library and calls its actual install and test
methods. Only the installation prefix and the test directory change to
private temporary directories. The task creates no Homebrew keg and edits no
tap.

| Formula check | What it shows |
|---|---|
| Two channels from one template | `ravel.rb` and `ravel@2.rb` differ only in the class line and the `keg_only` line |
| Installed paths | The prefix holds the three commands, the examples, the `ravel-policy` files, the skill files and the installation record |
| Installation record | The record names `$(brew --prefix)/share/ravel/skills`. A copy of the installed executable, with a private record, resolves a fixture source with no settings and reports its directory |
| Real configuration script and shell fake agent | The static example works through a symlink to the installed Ravel CLI |
| Result comparisons | Ordinary, empty, multiline and option-like results return unchanged |
| Cleared environment | The sessions use private home and temporary directories |
| Temporary resources | The formula's sessions leave their temporary directory empty |
| Deprecated `ravel@2.rb` | Homebrew's own loader accepts the file that promotion renders |

The formulae in `target/archives` test only your local build. Their URLs use the
checkout's version, but their digests describe the local archives. Those bytes
can differ from the assets at the release URLs, even when the version agrees.
Do not copy these formulae into a tap or upload these archives as a release.

The version-cut task builds fresh archives from the tag. It renders and tests both formulae, and keeps the selected Ravel formula.
For the combined switch it also keeps the disabled `grove.rb`.
The renderer reads the final separate Grove formula at the same
revision. It takes the date in the formula from that commit, at UTC−12.
Thus, each retry renders the same date.

The final installation uses the tap `linkuistics/taps`. Its `brew test`
checks the real installed keg. Then `scripts/installed-record.sh` compares the
bytes of the installed record with the record that the formula writes. The
temporary-prefix check above does not replace that final check.

## Rehearse the upgrade

Before a tagged release reaches users, you can rehearse the upgrade with a
private candidate package. For example, you want to check that a user with
separate Grove can return to the old commands after a link conflict. A private home
alone still uses the machine's shared commands and skill directory.
Use a separate Homebrew prefix for each test.

### Prepare the private package

For the move from 2.0.0 to 2.1.0, run `task release:candidate` in
`launcher/` on Apple silicon with Docker available. It exports the
current revision into a private jj repository under `target/`.
Only the launcher version and its two lock entries change there.
The task builds and tests the candidate archives for all targets and
renders `ravel.rb` and `grove.rb`. Keep the private repository. The later
checks of the candidate need its revision.

Use the absolute archive directory on the last line of the task's report
as `ARCHIVES`. Save the old inputs in the table below before any real upgrade.

| Input | Default or source |
|---|---|
| `OLD_RAVEL_FORMULA` | `$(brew --cellar)/ravel/2.0.0/.brew/ravel.rb` |
| Grove formula | `looper/testing/grove-22.15.0/grove.rb` at the repository root |
| `OLD_DOWNLOADS` | `$(brew --cache)/downloads` with both original macOS arm64 archives. Keep the full cache names with the URL hash and `--`. |

If you saved the old formula or downloads elsewhere, export the
variable for each one with its absolute path. The checks compare
the formula digests and Homebrew checks the downloads.

### Exercise the switch

Fragment of the private rehearsal. It omits the candidate build,
the old inputs and the report. Set `ARCHIVES` as above first.

```sh
task release:upgrade ARCHIVES="$ARCHIVES"
```

The task includes `release:fresh`. Run `task release:fresh ARCHIVES="$ARCHIVES"`
alone for a first installation. Both use disposable homes, caches and
prefixes. Homebrew can download Ruby dependencies. Neither task changes
your normal installation.

| Initial state | What to check |
|---|---|
| Empty prefix | The Grove entry refuses and gives the migration link. Ravel supplies the three commands and seven sources. |
| Ravel alone | An upgrade adds both Grove commands. |
| Grove with Ravel as a dependency | Mark Ravel as requested. Unlink Grove, upgrade Ravel, check the installation and only then remove Grove. Check that you can restore the old route before removal. |
| Grove still linked | A failed link can leave the new keg installed and the shared `ravel` absent. With normal cleanup even the old keg can disappear. Free Grove's links and link the new Ravel. |
| Another formula owns `process` | Keep its link. Resolve ownership before you retry. |

The [private rehearsal](#understand-what-the-release-checks-establish)
of the candidate package covered these cases on macOS. It checked
interruptions between commands. It did not test a crash inside Homebrew or
a Linux Homebrew installation. Stand-in programs checked the hook
instructions at startup. That check shows only what the stand-ins received.
It cannot show how a model responds.

## Prepare a version cut

After the rehearsal, you can make the release itself. A version cut selects
the next version and creates its source commit and tag. The stable Ravel CLI uses semantic versions: compatible changes use patch
or minor releases, and incompatible changes need a major release.

| Task | Effect |
|---|---|
| `release:doctor` | Check tools, target libraries, the smoke hosts, GitHub authentication, the book tools, the book version line and the Pages setting |
| `release:notes` | Fill empty Unreleased notes, or replace them with an explicit reviewed body |
| `release:lifecycle:test` | Test release order, refusals, notes, book delivery, the channels, promotion and recovery in isolated repositories |
| `release:patch CHANNEL=…` | Cut, deliver and install the next patch release through the channel |
| `release:minor CHANNEL=…` | Cut, deliver and install the next minor release through the channel |
| `release:major CHANNEL=…` | Cut, deliver and install the next major release through the channel |
| `release:promote VERSION=…` | Deliver a complete `ravel@2` release as unversioned `ravel`. [Promote a versioned release](#promote-a-versioned-release) explains it |

The three version-cut tasks have public effects. They push source and a tag,
create a GitHub release, put the book on the Pages branch and update the tap.
They also install or upgrade the channel's formula on the local machine.
Choose one task for the intended change. Do not run them as a sequence. Each
refuses an unknown or absent `CHANNEL` before it changes anything.

In addition to the archive tools, delivery needs jj, Git, jq, Homebrew and
cargo-release 1.1.2. It also needs authenticated `gh` access to
`Linkuistics/Ravel` and a clean, synchronised clone of `linkuistics/taps`.

`task setup` supplies the pinned mdBook 0.5.4 and the Bun of the book tools. The lifecycle
suite needs that setup, because it builds books in its fixtures. The tap path
defaults to `~/Development/homebrew-taps`. If the clone is elsewhere, set
`RAVEL_TAP_DIR` to its path. Put Homebrew's Bash before `/bin` on `PATH`, so
the scripts use Bash 4 or later.

The release procedure uses jj (Jujutsu), a version-control tool that can
share a repository with Git. In jj, each change has a stable change ID and a
description, which `jj describe` sets. A bookmark, such as `main`, is jj's
name for a branch. A colocated workspace has both `.jj` and `.git` in one
directory.

Run the cut in the `launcher/` directory of Ravel's default colocated jj
workspace. The release task refuses every other workspace.

First, give each intended change a description and put it on local `main`. The preparation step of the release task saves the
current change ID, then creates a clean child of `main`. Unrelated work stays
at the saved ID. Later, `jj edit SAVED_CHANGE_ID` returns to that work.

A run can stop before any version write, and you can start the task again.
The second run then saves the empty child that the first run made. Your work is then at the ID that the
first run printed.

Fragment: check release prerequisites and remote tags. This recipe omits tool
installation, notes review and the version cut. The tap check fetches its
remote.

```sh
task release:doctor
scripts/release-publish.sh --check-tap
scripts/release-book.sh check-remote
git ls-remote --tags origin
task release:lifecycle:test
```

Run the lifecycle suite in a shell without `HOMEBREW_NO_INSTALL_CLEANUP`.
The suite's fake `brew` reads that variable from its environment. The suite
also tests itself with mutants, which are copies of a script with one
deliberate defect. An exported
value therefore hides the mutant that removes the setting from
`scripts/release-install.sh`, and the suite fails at that mutant.

The doctor reports missing prerequisites and their remedies. It checks the
pinned mdBook and reads the repository's GitHub Pages setting. Disabled Pages
produces a note, because an administrator enables it after the first book
reaches the branch. A different branch, folder or deployment mode fails the
check.

The separate `check-remote` command checks that Git can read `origin`, the
remote that holds the Pages branch. Neither check changes the remote.
`--check-tap` reads the tap state alone. Thus, it is the only mode of
`scripts/release-publish.sh` without a channel.

The doctor does not test tap synchronisation or the prior release.
Preparation makes those separate checks. It fetches origin and
refuses conflicts, divergence from origin, undescribed new changes on `main`,
and version work outside `main`.

The current version is the baseline for the cut. Preparation requires
local and remote tags that agree, a complete non-draft GitHub release
and the baseline formula's version line on the remote tap. It also
requires new commits after the baseline tag.

Thus, a prior release without its tags, its GitHub release or its formula
leads to recovery, not another version cut. Preparation does not check the
prior release's installation, evidence or `live` check. Finish those steps
before the next cut.

Only the first release can proceed without a baseline. The workspace
version must be `0.0.0`, and neither the local repository nor `origin`
can have a tag that matches `v[0-9]*`. In that case, preparation checks
the channel but skips the checks for a prior release. The historical
`structured-plan-migration` tag does not match that pattern.

Write the release notes for users under the single `## Unreleased` heading in
`CHANGELOG.md`. For the combined package, include the
[upgrade and recovery steps](03-a-complete-session.md#prepare-the-upgrade).
The disabled Grove entry points directly to these release notes.
Name the new imports, source names and mandatory files. Explain how
to replace the old hook registrations. Describe the experimental skill
that `design:*` includes and the
[limits of each adapter](06-reference.md#adapter-limits).

Preparation keeps a nonempty body byte
for byte. For an empty body, it uses the first lines of the nonempty,
described commits since the current version tag. Then it commits those notes
to `main` through jj. Review generated notes, because commit descriptions can
contain internal details.

Fragment: replace the notes with reviewed prose. This recipe omits the
creation of the input file and the later jj commit. The changelog must match
`main` first.

```sh
task release:notes -- --to main --from-file /absolute/path/reviewed-body.md
```

Without arguments, `release:notes` uses the current jj revision and fills
only an empty body. `--from-file` deliberately replaces a nonempty body too.
The input file holds the body of the section, with no level-two heading. The
script keeps the versioned sections and refuses missing, empty or invalid
input. It also refuses missing or duplicate Unreleased headings, an
ambiguous revision, or a changelog that differs from the selected revision.

Commit reviewed notes through jj before the cut. This procedure runs no
[harness](02-actors-and-words.md#the-managed-process-and-its-result), the
agent program such as Claude Code or Codex, and no model.

## Cut and deliver a release

For the first combined release, the owner of the Ravel project selects
`release:minor`.
It moves the launcher from 2.0.0 to 2.1.0. It makes no separate cut
in `looper/`. First, run the product checks and
[rehearse the upgrade](#rehearse-the-upgrade) with the private candidate
package.

The version-cut task runs from the local cut through the push and
installation without a pause. It runs only the launcher's `task check`.
It does not run `release:upgrade` between the smoke test and the push.

For the 2.1.0 switch, run the commands of the internal `release` task
in `Taskfile.yml` yourself. Stop at the first failure. Do not start a
second cut.

The internal task uses a lock, the `.jj/release-lock` directory. While
the lock exists, a second release task or a promotion stops.

1. In the default colocated jj workspace, run `cd launcher` from the repository root.
2. Create the lock with the task's `mkdir` command. If the command fails, stop.
3. In the task commands, replace `{{.LEVEL}}` with `minor` and `{{.CHANNEL}}` with `unversioned`.
4. Run the commands after the `defer` entry in order, from `scripts/release-doctor.sh` through `scripts/release-smoke.sh --archives target/dist`.
   At the nested `task: check` entry, run `task check`.
5. Before the first push, run the manual upgrade check below on the tagged archives.
6. If the check passes, continue from the push of `main` through the tap update.
7. Before installation, [prepare the links](#keep-each-old-keg-for-its-active-readers).
8. Run the commands from installation through the final `live` check.
9. When you finish or stop, use the `defer` entry's `rmdir` command to remove only the lock you created.

Fragment of the automatic interface. The task omits the manual upgrade
check and the link preparation of step 7. This command can change the public release and your installation.
Do not run it for the switch that needs the manual upgrade check.

```sh
task release:minor CHANNEL=unversioned
```

Each version-cut task calls the internal `release` task.
The internal task first creates the `.jj/release-lock` directory.
While it exists, a second release task or a promotion stops. A `defer`
command in the task removes the lock when the task succeeds or fails.

The table shows the sequence of the internal task. It also shows where you
must insert the manual upgrade check, which the task does not run.

| Step | What it changes or checks |
|---|---|
| Check prerequisites | Run the doctor, the tap preflight and the Pages remote check |
| Prepare `main` | Keep unrelated work. Check the prior release in its channel's formula and check that the channel accepts the new version. Prepare notes |
| Check the tap and source again | Repeat the tap preflight, then run `task check` |
| Preview and cut | Run cargo-release first as a preview without `--execute`, then with `--execute --no-confirm` |
| Check the tagged book | Require the tag's chapter 3 version line to match the cut |
| Record and build the book | Move `main` to the release commit, then build the tag's book into `target/book-release/vX.Y.Z/` |
| Build the archives | Build all archives, checksums and the formula files into a fresh `target/dist` |
| Test the archives | Run the smoke test for every target at its floors |
| Manual upgrade check for the switch | The task does not run this check. For the 2.1.0 switch, stop here and rehearse the upgrade on these same files before you send the source |
| Send the source | Push `main`, then push the tag |
| Deliver | Create the GitHub release. Put the book on the Pages branch and check it with `verify`. Then update the channel's formula in the tap |
| Install | Install or upgrade the channel's formula with cleanup suppressed, run its test, and check its keg and installation record |
| Record the evidence | Write `target/release-evidence/vX.Y.Z.json` |
| Check the book on GitHub Pages | Run `scripts/release-book.sh live vX.Y.Z` against the pages that GitHub Pages serves |

Fragment of the manual upgrade check in `launcher/`. It omits the local cut,
the old inputs and all public steps.

```sh
mise exec -- task release:upgrade ARCHIVES="$PWD/target/dist"
```

Compare the revision in `archive-checksums` with the tag.
Keep the three archives, checksums and both formula files together.
If the rehearsal fails, keep the cut local and
[recover that version](#recover-a-partial-release-without-another-bump).
Before the installation step, prepare the machine for the
[change of links](#keep-each-old-keg-for-its-active-readers).

The activity diagram below shows which checks come before the first public
write and where each failure resumes. It shows the steps of the task. A
separate partition shows the manual upgrade check, which the task does not
run. After a version write, recovery keeps the selected version.

The exits to recovery refer to the
[recovery table](#recover-a-partial-release-without-another-bump). Each
decision summarises the checks since the previous decision. A failure stops
at its own step, before the later actions in that group. The book build stays
local. The Pages branch check comes before the tap update. The check of the
book on GitHub Pages comes last.

![The local cut, tagged-book checks, book and archive builds, formula test and every-target smoke test precede the push of main. The GitHub release precedes the Pages branch push and check, then the tap update, installation and release evidence. For the 2.1.0 switch, a manual upgrade check outside the task comes between the smoke test and the push. Recovery branches cover failures through the final Pages check. At the combined switch, one tap commit changes ravel.rb and the disabled grove.rb. After a version write, none starts another version cut.](figures/release-delivery.svg)

*Figure: Each check of the tagged build precedes the first push, and a failure stops at its own step.*

[Open the release activity at full size.](figures/release-delivery.svg)

`release.toml` disables cargo-release pushes and crates.io uploads.
Cargo-release creates the local version commit and tag through Git. The
procedure otherwise uses jj. This commit and the tag operations are its Git
exceptions. The [runner](07-the-parts-of-ravel.md#the-runner-owns-the-local-job-mechanics)
package, `keyed-launch`, sets `release = false`, so cargo-release does not
release it separately. The changelog and book replacements are in the workspace's `release.toml`.

The changelog replacement requires exactly one whole-line Unreleased heading.
It inserts the version heading below a fresh Unreleased heading. Thus, the
notes become that version's notes. The same release commit updates the
manifests, the lockfile and the book version line.

| Before which action? | What must pass? |
|---|---|
| Clear `target/dist` | The archive build checks the clean source, the exact release tag and the workspace version. |
| Test the archives | Build all three targets. Render and test both Ravel formulae and the deprecated `ravel@2.rb`. For 2.1.0 test the disabled `grove.rb` too. Keep `ravel.rb` and `grove.rb` for the switch. |
| Push the source | Run the smoke test for each target from `target/dist`. For 2.1.0, also pass the manual upgrade check, which you run yourself. |
| Create the GitHub release | `scripts/release-publish.sh` checks the tap, the channel, the archive manifests and the formula again. It requires exactly three archives and a formula that matches their version and digests. |

The GitHub release takes its notes from that version's changelog section.
For 2.1.0 the script checks the two Ravel versions in the tap
and the final Grove formula against its frozen copy. It compares the
new formula files with fresh copies from the release revision.
One tap commit changes `Formula/ravel.rb` and `Formula/grove.rb`.
Keep `Formula/ravel@2.rb` at 2.0.0. Later ordinary cuts change
only `Formula/ravel.rb`.

### Keep each old keg for its active readers

An agent can still need the old keg's `ravel` command to send its
result with `end-session`. Any process that still needs the keg is
an active reader. The Ravel CLI supervises
and reaps the managed process. The Grove driver waits for the Ravel CLI
to exit. The driver can still need files in the old keg after that exit.

<!-- tc: depart synonym-rotation because launch names the creation of the managed process, while start names another process or step -->
Keep the complete old installations, imported files, settings,
caches and snapshots until all active readers finish.
Stop new launches. Wait for each driver to finish with its original
commands before you change the links of those commands. Use a separate terminal.

If separate Grove owns the links, follow
[Prepare the upgrade](03-a-complete-session.md#prepare-the-upgrade)
and [Release Grove's links](03-a-complete-session.md#release-groves-links)
before the automatic install step. Keep Ravel in the requested package
list. Remove only the old hook registrations that you added.

Run `brew unlink grove`. Then check that its commands and six source
links are free. Leave the old keg in place. The release script upgrades
Ravel itself. It cannot decide who owns a link for you.

`brew install` and `brew upgrade` normally run Homebrew's cleanup, which
removes old versions. The environment variable `HOMEBREW_NO_INSTALL_CLEANUP=1`
turns off that cleanup for one command. `scripts/release-install.sh` sets it
on each Homebrew command that changes an installation. It never runs
`brew cleanup`, an uninstall or a reinstall.

Before its first change, the script records each `ravel` and `ravel@2` keg.
The record holds each path, its type and the target of each link. It also
holds the executable bit and the SHA-256 of each file. After the installation, it compares them again and refuses if
any earlier keg changed. Homebrew's own `INSTALL_RECEIPT.json` must stay, but
Homebrew can change its content, and Ravel does not read it.

| Variable | Effect | Where it is set |
|---|---|---|
| `HOMEBREW_NO_INSTALL_CLEANUP=1` | One install or upgrade removes no old version | On each command of `scripts/release-install.sh` |
| `HOMEBREW_NO_CLEANUP_FORMULAE=ravel` | No cleanup removes an old keg of `ravel` | In Homebrew's user `brew.env` file, by you, until the last reader of the old keg ends |

`HOMEBREW_NO_INSTALL_CLEANUP` protects only the commands that set it. Any other install,
upgrade or reinstall on the machine can run Homebrew's periodic cleanup.
After the upgrade of unversioned `ravel` to 2.1.0, the 2.0.0 keg is such an
old version.

From that upgrade until its last reader ends, add `ravel` to `HOMEBREW_NO_CLEANUP_FORMULAE` and keep its current entries. Set it where
every Homebrew command on the machine reads it, such as Homebrew's user
`brew.env` file. The [Homebrew manual](https://docs.brew.sh/Manpage#environment)
describes both variables. Neither protects a keg from an explicit uninstall or
cleanup.

### Check the installation and record the evidence

The installation step checks class, keg-only state, destination and prefix
together:

| Check | `versioned-2` | `unversioned` |
|---|---|---|
| Install command | `brew install --skip-link` the first time, then `brew upgrade` | `brew install`, or `brew upgrade` |
| Homebrew's record of the formula | Keg-only for `:versioned_formula`, with no linked keg | Not keg-only, and the release version is the linked keg |
| Shared command | Unversioned `ravel`, its keg and its links stay unchanged | `$(brew --prefix)/bin/ravel` is the command of the new keg |
| Both | `brew test`, the installation record, the prefix that resolves to the keg, and `bin/ravel --version` of the keg | The same |

In both cases, the keg's own `bin/ravel` must report the release version. The check uses that executable, not the first `ravel` on
`PATH`, because a local `task install` can put another copy earlier on
`PATH`.

`scripts/release-evidence.sh` then writes `target/release-evidence/vX.Y.Z.json`. It changes nothing outside that directory. It reads the public tag, assets, book and tap, the archives in `target/dist` and the installed keg. The record names the channel, its formula and
its class. It names the tag's commit, the SHA-256 of each asset and the book
commit on the Pages branch. It also names the tap commit, the installed keg
and its prefix, version and installation record.

For the combined release, the installation script checks all three
shared commands against the new keg. It compares `REVISION` with
the tag commit and checks the `ravel-policy` files, sources and links.
It refuses any entry named `grove-core` or `writing` in the default
skill directory, even a broken link.

Then [move the configuration](03-a-complete-session.md#move-your-configuration)
and [check the new routes](03-a-complete-session.md#check-the-installation).
The installation script leaves these steps to the owner.

Check unrelated sources against their saved targets. Check imports,
mandatory files and a session with a fake agent. Remove separate Grove
only after these checks pass, then repeat the checks. If a link failed,
[recover the installed version](03-a-complete-session.md#recover-the-links)
before you retry. Keep the evidence file and the build and smoke logs.

## Promote a versioned release

The promotion of 2.0.0 is complete, but `release:promote` still appears in
the task list. This section explains why. The earlier Grove required Ravel 1.x.
A separate formula, `ravel@2`, let users try 2.0.0 from its own keg
while the shared command stayed at 1.1.0.

The contributor who made the 2.0.0 release first used
`release:major CHANNEL=versioned-2`. The first installation used
`brew install --skip-link` to protect the shared command. When a compatible
caller was available, the same contributor used `release:promote VERSION=2.0.0`.

| Input or action | Purpose |
|---|---|
| `EVIDENCE` | Identify the original tag, three asset digests and book commit. |
| `READINESS` | Identify the compatible caller, its formula and the installed checks. |
| Promotion | Check both records and the remote files. Use the same archives for `ravel.rb` and mark `ravel@2.rb` as deprecated in one tap commit. Check the installation. |

Promotion makes no new tag, archive or book. A retry checks what
already agrees before it continues. See the
[release channel contract](https://github.com/Linkuistics/Ravel/blob/main/launcher/docs/specs/release-channels.md)
for the fields of the `EVIDENCE` and `READINESS` receipts. This procedure has no part in the combined switch.

## Recognise a retired configuration script

An owner who still has only the old TypeScript file cannot start a session.
Ravel 1.x read `~/.config/ravel/policy.ts`. Ravel 2.0.0 replaced it with
`config.rhai`. From 2.1, write new scripts in Lua and save your own
configuration script as `~/.config/ravel/config.lua`. You can keep a Rhai script during
the 2.x transition. Keep only one of the two default files.

The example below shows how Ravel refuses the old TypeScript file. Its directory holds one file,
`home/.config/ravel/policy.ts`. The command gives Ravel that `home` as its
`HOME` and no `--config` option. Thus, Ravel looks for the default entry,
finds neither `config.lua` nor `config.rhai` and detects `policy.ts`.
Ravel refuses before it reads the contents of the old file.

Complete example: a `HOME` that holds only the retired TypeScript entry. Ravel
refuses with `config_format_retired` and exit status 3.

**`home/.config/ravel/policy.ts`**

```ts
export default {};
```

**Command**

```console
$ mkdir -p tmp
$ env -i HOME="$PWD/home" TMPDIR="$PWD/tmp" PATH="$PATH" ravel start-session --kind review --prompt "Review the change."
```

**Standard output, without a final newline**

```text
```

**Standard error**

```text
ravel: refused (config_format_retired, stage authority): the selected configuration entry <scratch>/work/home/.config/ravel/policy.ts is TypeScript or JavaScript, which this release no longer evaluates
  source: <scratch>/work/home/.config/ravel/policy.ts
  remedy: write config.lua (or keep a config.rhai) using chapter 4 of the book, "Write a configuration script", and name a .lua or a .rhai file with --config PATH if it is elsewhere
```

**Exit status**

```text
3
```

Ravel checks the configuration entry before it prepares skills or starts the
configuration worker. Thus, the refusal is the same for an installation with a
default skill directory. The remedy names
[chapter 4, “Write a configuration script”](04-write-a-configuration-script.md).
The decision record `docs/adr/the-configuration-script-uses-lua.md` gives the
reason for the change. The 2.0.0 release notes name this refusal and that
chapter. The [diagnostic codes in chapter 6](06-reference.md#diagnostic-codes)
list `config_format_retired` with the other refusals of the authority stage.

## Keep the book with its release

[Chapter 3's version line](03-a-complete-session.md#install-ravel-and-check-its-version)
lets a reader compare the book with `ravel --version`. A checkout between
releases shows the placeholder `@RAVEL_BOOK_VERSION@` or the version of the
last release. Its other text can contain later changes.

The second replacement in `release.toml` finds the whole version line in
`docs/book/src/03-a-complete-session.md`. It accepts the placeholder or an
`X.Y.Z` version and requires exactly one match. Cargo-release writes the new
version into the same commit and tag as the product. Thus, the line at a
release tag is `ravel X.Y.Z`. The line is ordinary Markdown text, so the raw
file, GitHub and mdBook show the same value.

| Guard | What it reads and refuses |
|---|---|
| `scripts/release-book-version.sh ready` | Read the checkout page. Refuse a missing page, or any count other than one line of the form `ravel <version or placeholder>` |
| `scripts/release-book-version.sh released vX.Y.Z` | Read the page at the tag. Refuse an unreadable tag or page, a different version, duplicate or absent lines, or a placeholder anywhere in the page |

The doctor runs `ready` before the cut. The task runs `released` after the
cut and before the archive build. `ready` checks that the replacement is
possible. It does not require the current line to agree with the workspace
version. The second guard checks the line that the tag carries. If it
refuses, the cut stays local, and the task pushes nothing.

If `ready` refuses, edit chapter 3 until it has exactly one version line.
Then run `task release:doctor` again. If `released` refuses, the local tag
exists already. Use the local-cut rows of
[the recovery table](#recover-a-partial-release-without-another-bump), and do
not start another version cut.

### Build and deliver the tagged book

The release procedure puts each book at
`https://linkuistics.github.io/Ravel/vX.Y.Z/`, where `X.Y.Z` is the release
version. The root page lists releases, newest first. Ravel 1.1.0 was the
first release that carried the book. Its tag holds `docs/book`, and GitHub
Pages serves its book at `https://linkuistics.github.io/Ravel/v1.1.0/`.

The Pages branch, `gh-pages`, holds one `vX.Y.Z/` directory for each release,
a root `index.html` and an empty `.nojekyll` file. A release directory is
final. The script refuses different bytes in a release directory that already
holds a book. A retry with the same bytes adds no commit to the branch.

This branch keeps earlier books when a new release adds its directory. A
custom workflow would need to keep them in its site artifact too. An artifact
with only the newest book would lose those earlier books. Ravel needs no
custom workflow file. GitHub uses its own deployment workflow for the branch
and recognises `.nojekyll` for prebuilt content.
[GitHub's source settings](https://docs.github.com/en/pages/getting-started-with-github-pages/configuring-a-publishing-source-for-your-github-pages-site)
explain this branch mode.

`scripts/release-book.sh` divides the work into four modes:

| Mode | Work and refusals |
|---|---|
| `build vX.Y.Z` | Export the tag's book and build it into the stage with pinned mdBook. Refuse an absent tag, a wrong source version or export file count, and mdBook `ERROR` or `WARN` output. Refuse missing output pages, a wrong rendered version, a chapter 3 placeholder, or symlinks in the output |
| `publish vX.Y.Z` | Put the staged book on `gh-pages`. Refuse an absent stage, a changed tag commit or changed staged files. Require the same tag commit on the remote and a complete non-draft GitHub release. Refuse a release directory that already holds different bytes, or branch files that reach the script's size threshold |
| `verify vX.Y.Z` | Check the remote branch against the stage. Refuse an absent or changed stage, an absent branch, root `.nojekyll` or release directory, different book contents, or an index that omits the release |
| `live vX.Y.Z` | Read the served chapter 3 and root page. Refuse a wrong version code block or an absent release link after the last attempt |

`build` uses `git archive` on the tag's commit. Changes to the book text of
the checkout cannot enter that export. After the tag and version checks pass,
the build removes the old stage before it exports and builds the book again.
The stage is `target/book-release/vX.Y.Z/`. Beside it, `vX.Y.Z.identity`
records the commit, the mdBook version and a digest of the staged files. The
script does not put the identity file on the Pages branch.

The `publish` mode uses a temporary clone and a push without force. It does
not change the checkout or its jj state. Before the push, the script requires
a GitHub release with exactly the three expected, nonempty archive assets.
`verify` then checks the branch contents, not the pages that GitHub Pages
serves. `live`
makes up to 30 attempts by default, with ten seconds between attempts.

`release-publish.sh` puts the book on the Pages branch after the GitHub
release. It updates the tap only after the book's `verify` step passes. Thus,
the Pages branch holds a release's book before the tap offers that release.
Pages can still take time to serve the new files, so the task checks the
served pages last.

The script refuses Pages branch files that total 1,000,000 KB or more,
as `du` reports it. Each release adds another directory. Check the
[Pages limits](https://docs.github.com/en/pages/getting-started-with-github-pages/github-pages-limits)
before the branch files approach that size.

The book stays outside the product archives and the source identity of the
executable. The local `docs:book:build` task writes `target/book`, and
`docs:book` serves it locally. Neither task sends files to Pages.

### Set up Pages for the first release

A repository administrator enables Pages one time. The release script creates
the branch but does not change the Pages setting. For Ravel, this one-time
setup took place at the 1.1.0 release. The steps apply again only if an
administrator disables Pages later.

1. Run a version cut. Its `publish` step creates `gh-pages` if it is absent.
2. In the repository's Settings → Pages, select “Deploy from a branch”.
3. Select the `gh-pages` branch and the `/ (root)` folder.
4. Save the setting.
5. After Pages is enabled, run `scripts/release-book.sh live vX.Y.Z` for that release.

The branch must exist before step 2. If Pages is disabled during a release,
the release task stops at its final `live` check. Earlier successful release
steps stay complete. After an administrator enables Pages, repeat only
`live`.

An administrator can use the
[Pages REST endpoint](https://docs.github.com/en/rest/pages/pages#create-a-github-pages-site)
instead of the settings page. The endpoint needs suitable repository rights.

Fragment: enable Pages after the branch exists. This recipe omits the release
and the final `live` check.

```sh
gh api -X POST repos/Linkuistics/Ravel/pages \
  -f build_type=legacy -f 'source[branch]=gh-pages' -f 'source[path]=/'
```

The lifecycle suite's fixtures build books with pinned mdBook and use a local
bare remote, replaced GitHub responses and a loopback web server. They cannot
show the served public address, an administrator's call to the create
endpoint, the Pages delay or GitHub's view of the book. An organisation domain
setting can change the address.

## Recover a partial release without another bump

After any cut step partly succeeds, do not repeat `release:patch`,
`release:minor` or `release:major`. Another version cut, a **bump**, selects a
new version and leaves the unfinished release incomplete under the old one.
First, inspect the source, the local and remote tags, the GitHub assets and
the tap.

Every recovery command below that writes or reads a formula takes the channel
that the cut selected. For the cut of 2.0.0, that was
`--channel versioned-2`. For each later cut, it is `--channel unversioned`.
No resume mode has a default channel. A resume with the other channel
refuses at its channel check or writes the wrong formula. Thus, name the
cut's channel each time.

Fragment: inspect a partial release. Replace `vX.Y.Z` with its selected tag.
This recipe omits the tap inspection and every correction.

```sh
jj status
jj log --no-pager
git status --short
git tag --list 'v*'
git ls-remote --tags origin
gh release view vX.Y.Z --repo Linkuistics/Ravel --json isDraft,assets
```

If Task stopped abruptly, its lock can remain. Before you remove
`.jj/release-lock` with `rmdir`, check that no release or promotion process
remains. Keep the saved jj change and each partial release write.

In the table below, choose the row for the step that did not complete.
Each command uses `CHANNEL` for the cut's channel, such as `unversioned`.

The scripts of a resume run at the release commit. Each reads the tag from
Git's `HEAD` and refuses a dirty source tree. In the colocated workspace,
`jj new RELEASE_COMMIT` sets Git's `HEAD` to the release commit, with no
change. `jj edit RELEASE_COMMIT` does not, because Git's `HEAD` is then the
parent and the release's changes show as uncommitted. Run `jj new RELEASE_COMMIT` before each resume command.

| Failure point | Next action |
|---|---|
| Before any version write | Correct prerequisites, notes, synchronisation or the channel. Check that manifests and tags have no new version. Then start the task again |
| During the local cut | Complete the selected version as described below. Do not start another version cut |
| Tagged cut, but the book build, archive build, formula or smoke test failed | Correct the environment. Then build the book again and run `scripts/release-build.sh --channel CHANNEL` and the smoke test for the same release source |
| Push of `main` or of the tag failed | After the build and smoke checks pass, retry only the missing push |
| GitHub release, asset upload or book step failed | Complete that release and its three assets. Then run `scripts/release-publish.sh --channel CHANNEL --book-only` and `--tap-only` |
| Tap copy, commit or push failed | Keep the local tap work. For the 2.1.0 switch compare and complete the pair as described below |
| Local installation or its check failed | Correct the cause. If the script reported a changed earlier keg, restore that keg first. Then finish from the installation step. Make no new version |
| Release evidence failed | Correct the cause, then finish from the evidence step. The script compares the public assets with the archives in `target/dist` |
| Pages does not show the book | Check the branch and the Pages setting, then repeat only `live` |
| A promotion stopped before its tap write | Correct the reported cause, such as an incomplete cut. Then run `task release:promote VERSION=X.Y.Z` again. Nothing in the tap changed |
| A promotion stopped after its tap write | Run `task release:promote VERSION=X.Y.Z` again. It keeps the formulae on the remote, pushes a local promotion commit and finishes the installation |

The last two rows cover only the [promotion of 2.0.0](#promote-a-versioned-release).
A retry of a promotion uses the original release evidence and a current receipt for
the compatible caller. A change to the caller's version requires
a new receipt. A failed installation or push needs no new release.

For a version cut, after the row's action, finish the later
steps of the task in their order. After the tap update, those steps are the
installation, the release evidence and the `live` check.

For 2.1.0, repeat the manual upgrade check on the tagged files
after a rebuild.

If a formula file alone is missing, keep the original
three archives and `archive-checksums`. At the clean tag, run
`bash scripts/release-formula.sh target/dist unversioned`.
Check each rendered formula file against the release before a retry.

Fragment: finish a release from the installation step. Replace `CHANNEL` with
the cut's channel and `vX.Y.Z` with its tag. This recipe omits the correction
of the cause and the output.

```sh
jj new RELEASE_COMMIT
scripts/release-install.sh --channel CHANNEL
bash scripts/release-evidence.sh --channel CHANNEL
scripts/release-book.sh live vX.Y.Z
```

To finish from the evidence step, omit the installation. The evidence script
compares each public asset with the archive of the same name in `target/dist`.
If `target/dist` no longer holds the archives that the smoke test checked,
build them again from the tag with `scripts/release-build.sh --channel CHANNEL`.

The build is reproducible only if the source and the tools are the
same. Thus, if the evidence then reports a different asset, stop. Do not
replace a public asset to make the comparison pass.

For a partial local cut, inspect the cargo-release preview and log. Set the
workspace manifests and `Cargo.lock` to the selected version. If its changelog
heading is absent and Unreleased still holds its notes, run
`cargo release replace --execute --no-confirm` one time. Do not repeat that
replacement after the version heading exists. If only the book line needs a
correction, correct that line without another changelog replacement.

When the manifests and lockfile agree, check them. Then describe the release
change in jj. Move `main` to that commit and create its empty successor.

Create only a missing local tag at the intended commit. The release procedure
uses an annotated Git tag for this operation. Inspect any tag that already
exists. Never overwrite a tag to hide a source mismatch.

For a failed build or smoke test, return to a clean child of the release
commit with `jj new RELEASE_COMMIT`. If the cut did not move `main`, set it to
that commit with `jj bookmark set main -r RELEASE_COMMIT`.

Fragment: check the tag's book line, build its book, then build and test the
release archives again. Replace `vX.Y.Z` with the selected tag and `CHANNEL`
with the cut's channel. This recipe omits source corrections and pushes.

```sh
scripts/release-book-version.sh released vX.Y.Z
scripts/release-book.sh build vX.Y.Z
scripts/release-build.sh --channel CHANNEL
scripts/release-smoke.sh --archives target/dist
```

If the release source itself needs a correction, give the correction its own
described change. Then decide which version and tag carry it. Do not move a
tag that is already public. A correction in the checkout alone cannot correct
the book page that `released` reads at the tag. If the source and the tag
disagree, stop until you decide which version and tag carry the correction.

After all smoke routes pass, retry only a missing
`jj git push --remote origin -b main` or `git push origin vX.Y.Z`. Before you
continue, check that the remote tag resolves to the release commit. Do not
force a public tag.

If GitHub has no release for the tag, run
`scripts/release-publish.sh --channel CHANNEL` after the smoke test passes.
That command creates the release, then runs the book and tap steps.

If the release exists, upload only missing current archives with `gh release upload`.
Inspect assets that already exist. Do not overwrite them. If the release is a
draft, remove its draft status with `gh release edit` after all three assets
are complete. Both `gh` commands take the selected tag and
`--repo Linkuistics/Ravel`.

Fragment: resume the book and tap steps after the GitHub assets are complete.
Replace `CHANNEL` with the cut's channel. This recipe omits asset inspection,
the book build and the earlier smoke checks.

```sh
scripts/release-publish.sh --channel CHANNEL --book-only
scripts/release-publish.sh --channel CHANNEL --tap-only
```

`--book-only` resumes the book step without a second GitHub release or a tap
change. If the stage is missing, first run
`scripts/release-book.sh build vX.Y.Z`. If the push fails, the branch on the
remote stays unchanged. A retry sends the same staged bytes and adds no commit
if the branch already holds them. Different bytes in the same release
directory fail. Never replace that directory by hand to hide a mismatch.

`--tap-only` requires a non-draft GitHub release with exactly the three
nonempty assets. It downloads them and compares each with the local archive
that the smoke test checked. A mismatch stops before a tap change.
`--tap-only` also runs the book's `verify` mode and the channel check before it changes the tap. It creates no second GitHub release.

The script does not run the smoke test. Thus, use this mode only after the
smoke test passes for the same archives.

For 2.1.0, `--tap-only` keeps the remote pair if both files match.
Preserve local changes. The script needs a clean tap.

Otherwise, complete the pair in your tap clone.

1. Compare `Formula/ravel.rb` and `Formula/grove.rb` with the two files in `target/dist`.
2. Complete a missing copy only after you check the original owner and version.
3. Stop on any mismatch or unrelated change. This includes a change to `Formula/ravel@2.rb`.
4. Commit the pair together. In a jj tap, describe the change, move `main` to it and create an empty successor.
5. Push `main` to `origin`. If the commit already exists locally, check both files and retry only the push.

Check both remote files before installation. If Homebrew installed the
new keg but lost the shared command, another upgrade can leave the
command absent. Follow [Recover the links](03-a-complete-session.md#recover-the-links).
Do not overwrite a link or reinstall the disabled formula.

If only the local installation failed, finish from the installation step,
as the fragment above shows. The installation script runs `brew update`, then installs or upgrades the channel's
formula with cleanup suppressed. It installs `ravel@2` for the first time
with `--skip-link`. Then it runs `brew test`, checks the installation record,
the keg and the version, and checks that no earlier keg changed. A missing local installation needs
no new cut.

The script records the earlier kegs again at the start of each run. Thus, a
rerun after its refusal “the earlier keg … changed” records the changed keg
and passes. Restore that keg first, as the refusal says, before you run the
script again.

If only the `live` check failed, keep the release and tap unchanged. Check
the branch, then the Pages setting.

Fragment: check the book's branch and the Pages setting, then repeat the
`live` check. Replace `vX.Y.Z` with the tag. This recipe omits
the output.

```sh
scripts/release-book.sh verify vX.Y.Z
scripts/release-book.sh check-pages
scripts/release-book.sh live vX.Y.Z
```

If Pages is disabled, complete
[the Pages setup](#set-up-pages-for-the-first-release). After the setting
is correct, repeat only the `live` check.

## Understand what the release checks establish

The private installation and upgrade tests used the candidate package, not
a tagged release. See “Candidate observations” in `docs/package-upgrade.md`
in `launcher/`. The tests found the link conflict at the start
of this chapter. The old `ravel` command still returned the result of its
session when the original keg survived.

Some cleanup attempts reported permission errors.
A later process check found none of the process groups that the errors
named. The cause of the errors remains unknown.

The [earlier release checks](https://github.com/Linkuistics/Ravel/blob/main/launcher/docs/evidence/develop-ravel-k308/README.md)
cover the separate launcher and channel fixtures. Neither set of
checks examines the public tag, downloads, tap or book of a later
release. Check those for the tagged release.

These observations add no evidence for native x86-64 Linux, an interactive
terminal, a real agent or reader comprehension. The platform limits above
still apply.
