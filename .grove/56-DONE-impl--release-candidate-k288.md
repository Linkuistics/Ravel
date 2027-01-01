# release-candidate-k288

## Goal

Rehearse the combined Ravel 2.1.0 package with the final launch skill,
review fixes, screen and release notes. Give the publisher the tested
revision, archive digests, results and any limits. Change no live installation.

## Context

Use the [prerequisites](../looper/docs/RELEASING.md#prerequisites),
[upgrade checks and saved inputs](../launcher/docs/package-upgrade.md#repeat-the-rehearsal)
and [notes](../launcher/CHANGELOG.md). The earlier private build in
`package-upgrade-k241` predates the book and skill edits. Check disk space
and Docker first. The last complete root check used NEXTEST_TEST_THREADS=3.

## Done when

- Run the root and release checks, including the build without Rhai,
  lifecycle, book build and examples. Verify the instructions for installing,
  migrating, recovering and running the product. Check specs and decision
  records against the delivered contract except for the owner-approved
  deferrals in #39. Keep the proofed book from book-k283. Claim no reader
  verdict.
- Run release:candidate and release:upgrade on the same final source.
  Verify all targets, floors, digests, formulae, modes, licences, third-party
  notices, policy imports, seven sources and unrelated links. Confirm every
  upgrade and recovery case in the guide, including the old registered
  writing plugins and Pi link, single new startup on Claude Code and Codex,
  installed inspection, preview, and the disposable Grove launch.
  Reconcile the release notes with any change to the observations.
- Preserve the private export and the old package inputs. Record the
  evidence and exact commands for publish-ravel-k289. Resolve failures
  before handing off. Private archives cannot be published as the tag.

## Notes

Use stand-ins and disposable settings. No paid run, tag, publication,
change of managed packages or removal of either Grove checkout.

## Decisions (running log)

**Release inputs.** Use a private copy of the candidate task's inputs
while the product check runs on the unchanged workspace. Compare tracked
paths, modes and object IDs before copying the corrections back. Keep the
old formulae and both Homebrew downloads outside the tracked tree.

**Scope of corrections.** The old Lua example refused at `grove-core`,
then at the separate `superpowers` source. Use only bundled namespaces
plus the stated owner skill. Distinguish inherited project skills from an
explicit selection and the missing mandatory source from a normal Rhai
default. Distinguish the launcher's local install from the combined
archive. The [issue 39](https://github.com/Linkuistics/Ravel/issues/39)
findings and both reader checks remain separate. Leave the proofed
book alone.

**Migration.** The six cases reproduced the documented outcomes. Keep
the release notes. Update the rehearsal guide for the two new launch
guide examples. The package still supplies 55 skills. All 42 old skills
map to distinct installed destinations in all three archives, including
the 16 explicit renames and their roots.

## Handoff to publish-ravel-k289

These are **private builds**. Do not publish any of their files as the tag.
Keep both repositories under `launcher/target/rehearsal-k288.SaQ7Wi/source`,
including the candidate under its `launcher/target/candidate.mmOULQ`.
The source revision there is `afae6b62e24e88d5eb1214e59ac2a385b494f25f`.
Only the launcher version and two lock entries changed in the export.
The embedded revision is `55249e59fe9901275dfbd4bc57a5de661c598cf5`.

| File in the candidate's `launcher/target/archives` | SHA-256 |
| --- | --- |
| `ravel-v2.1.0-aarch64-apple-darwin.tar.xz` | `e737e4b1544ad334cbb492973599ed0a0afc99a592066b2999e576e4b05d41a0` |
| `ravel-v2.1.0-aarch64-unknown-linux-gnu.tar.xz` | `5816e302f9a50643847369171f0ab2f38443ee6f799456af4be249336a8c5625` |
| `ravel-v2.1.0-x86_64-unknown-linux-gnu.tar.xz` | `adcdbe18ed357443648b7b400ba5359789f4ccd5da5715f705ca1885f77a6a2b` |
| `archive-checksums` | `dcfb13c03b49273f1de6c4fb3197ece7e1f0dc1464317cbed6a4788b2688c30f` |
| `ravel.rb` | `f6a026983fc2d757d462ce43b3ca0c09cd034646c0c4a18a94aeb39558d950fd` |
| `grove.rb` | `56cb45295b3f0cb619749e3dd0568ad255402a8733237426d2162eda067a770e` |

Run from the product root. The directory below is in the issue workspace.
Preserve it before cleaning build output or changing workspaces.

```sh
export NEXTEST_TEST_THREADS=3
E="$PWD/launcher/target/rehearsal-k288.SaQ7Wi"
mise exec -- task check
mise exec -C launcher -- task docs:book:build docs:figures docs:excerpts docs:examples
CARGO_BUILD_JOBS=4 mise exec -C launcher -- task release:test release:smoke release:formula
mise exec -C launcher -- task release:lifecycle:test
export OLD_RAVEL_FORMULA="$E/old/ravel.rb" OLD_DOWNLOADS="$E/old/downloads"
shasum -a 256 -c "$E/old.sha256"
shasum -a 256 -c "$E/final.sha256"
(
  cd "$E/source"
  export MISE_TRUSTED_CONFIG_PATHS="$PWD" CARGO_BUILD_JOBS=6
  ARCHIVES="$PWD/launcher/target/candidate.mmOULQ/launcher/target/archives"
  mise exec -C launcher -- task release:upgrade ARCHIVES="$ARCHIVES"
)
```

To build another private candidate, run
`CARGO_BUILD_JOBS=6 mise exec -C launcher -- task release:candidate`
in the source root and use the new printed path. For publication follow
[chapter 11](../launcher/docs/book/src/11-deliver-ravel.md) with owner
approval at each step. Stop before pushing and run
`mise exec -C launcher -- task release:upgrade ARCHIVES="$PWD/launcher/target/dist"`
at the clean tag with the saved old inputs. The tagged revision, book
version, digests and formula renderings need their own verification.
Update the unversioned formula and disable Grove together. Leave
`ravel@2` at 2.0.0. Agree the live switch separately.

### Evidence and limits

On 2 January 2027 the root, book, release tests, smoke, formula and
lifecycle commands above passed on `867da89369f5879ebb164b2a8c1ee40afaaa28b0`.
The tracked revision stayed fixed across each run. The root check passed
550 selected tests without Rhai and 954 with it (30 and 49 skipped),
all 17 Looper checks (1,361 workspace tests passed, 27 skipped),
the seven packs, shared hooks, payload checks, regression fixtures and
both grammar components, including 45 browser cases. The book built.
All 21 figures, 24 excerpts and 27 runnable examples passed. The checker
skipped 91 fragments. Neither reader has a verdict.

The first private candidate and upgrade used that same workspace revision.
The five documentation corrections are the only release input changes
since those checks. In the private copy the final candidate and upgrade
tasks both passed on the corrected source. The workspace now matches
that input. Check from the product root with the same `E` as above.

```sh
revision="$(jj log --no-pager --no-graph -r @ -T commit_id)"
git ls-tree -r "$revision" -- launcher looper skills mise.toml | cmp - "$E/mirror.final"
shasum -a 256 "$E/mirror.final"
```

The list covers 8,800 paths, modes and object IDs. Its SHA-256 is
`44a020d590d34e28dc9687973f6ae50f3c976b3d1a59466a5641e26f77112734`.
The private export checked every path and the three version substitutions.
The graph service could not verify its active generation. Direct source,
test and installed command checks supplied the evidence.

- All three archives verified 2,424 entries apiece. The 2,414 regular
  files outside `bin` matched across targets. All three programs were
  executable. The nine licence copies, three notice inventories, revision,
  relative aliases, formula URLs and digests checked out. The disabled
  Grove entry retained its version and archive identities. Both Ravel
  formula classes passed private Homebrew tests.
- Direct and linked runs passed on macOS 27.3 arm64 and both Linux
  targets, including Lua without an external Lua library, Rhai, policy
  imports and the Grove lifecycle. Linux enforced glibc 2.17 and refused
  the 2.25 probe. Cortex-A53 and Nehalem rejected the newer instructions
  that the maximum CPU accepted. No kernel floor or Linux Homebrew claim.
- The [six cases](../launcher/docs/package-upgrade.md#candidate-observations)
  matched between runs, including the missing shared command, retained
  reader, loss of 2.0.0 with default cleanup and foreign source conflict.
  Each private install passed its formula test and verified 2,400 payload
  entries. Unrelated links survived. The old Claude Code and Codex
  registrations and Pi link were removed. Installed inspection, preview,
  Grove task resolution and single startup per stand-in passed, including
  the repeats after Grove removal. The corrected Lua fragment previewed
  all three routes in a disposable home. The two applied writing routes
  had seven events each. The third had only Ravel's delegate setup.
- The old inputs and six candidate file digests matched before and after
  the upgrade. Both sets of six temporary prefixes were gone. No group
  named by the candidate and upgrade cleanup warnings remained in a
  subsequent process listing. The permission errors remain unexplained.
  The builds also warned about an unused dependency and a deprecated
  linker setting. The live command, opt and skill link inventory matched.
  No paid run, publication, live installation change or checkout removal.
  The stand-ins establish no live timing, model behaviour or billing result.
