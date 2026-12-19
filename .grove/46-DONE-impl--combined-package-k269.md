# combined-package-k269

## Goal

Build the Ravel 2.1.0 candidate as one installable product. Give the
upgrade rehearsal a tested package, a tap change it can try locally and
the exact commands to reproduce them. Publish nothing here.

## Context

- `pack-shipping-k12` sets the contract. Use the launcher's `release:`
  tasks, release channels, archive smoke and installation record. The
  Looper's [release guide](../looper/docs/RELEASING.md) points to Ravel's
  recovery procedure. The remaining Looper release checks target the
  published standalone archives. Use the tested inputs in
  `retire-grove-publication-k268` to reconstruct that starting state.
- `looper/plugins/packs.json` checks the five domain folders. Use the
  launcher's `scripts/release-payload.py` for the full seven-source
  inventory. Compare `check:pack-form` and the runtime payload.
- The delivery decision `homebrew-installs-skills-and-ravel-delivers-them`
  and the launcher's `skill-discovery` specify the source layout.
  `looper/assets/ravel-policy/` holds the caller examples.

## Done when

- The repeatable product release uses one source revision and one set of
  Ravel archives. It builds the launcher and both Looper programs from
  their respective workspaces. Preserve the public command names, version
  admission, `.grove/` and session ending protocol. Retire the independent
  Grove publication path and its obsolete assumptions. Keep the Ravel
  recovery procedure usable without another cut.
- For each target verify the contents against the source revision, including
  the complete seven `skills/ID/plugins/ID` trees, resources, executable
  modes, links, policy examples, licences and third-party notices. Preserve
  the launcher's existing installed assets. Exclude build caches, private
  trial material and authoring-only tools. Run the archive smoke checks
  without system Lua. Record which actual targets were exercised.
- A fresh installation from the local candidate provides the three
  commands. The installation record points to the shared default directory.
  Each product source is a relative directory link in the keg at
  `share/ravel/skills/ID` to its private `libexec/skill-sources/ID` copy.
  Test that a missing source, duplicate core, changed resource or broken
  link is detected. Keep imports within `libexec/ravel-policy` working.
- Prepare the unversioned Ravel formula and disabled Grove entry together.
  The latter explains the replacement and points to migration instructions.
  Leave `ravel@2` at 2.0.0. No separate Grove or pack cut.
- Make the experimental status of `design:decomposition-design` visible in
  its description, inspection and pack README. Confirm `design:*` includes
  it. Preserve the method pending issue 9. Align live package instructions,
  manifests, examples, specs and release tasks with the product. Reconcile
  the old Looper finish instructions, `candidate-keg.sh` and the checks
  that assume a separate Grove cut. Preserve historical evidence. Check
  the affected components and the root product.

## Notes

The book needs real install paths. The upgrade rehearsal needs a built
candidate. Keep both as later siblings. Before that rehearsal, insert a
`review-impl` of the package using the same stem. Ask whether any supported
archive or retry can deliver commands and skills from different revisions,
lose a required source or revive an independent Grove publication.

This is the final integration and tap change. Reuse the payload of
combined-package-k240, archives of product-archives-k267 and retirement
of retire-grove-publication-k268. Verify their combined result against
the criteria above. Include all four handles in the review scope.
Exercise the unversioned formula and disabled entry together through
local release, retry and recovery checks. Use a private Homebrew prefix
for the fresh installation. Keep the built candidate and reproducible
instructions available for package-upgrade-k241.

## Decisions (running log)

Use the unversioned 2.1.0 release to change both tap files in one
commit. Derive the disabled entry from the frozen 22.15.0 formula,
with the source date and a link to the 2.1.0 migration notes. Refuse
an unexpected baseline. Keep ravel@2 outside the change. Test this
through local remotes and an isolated 2.1.0 snapshot so the working
workspace stays at 2.0.0 until the authorized cut.

The export comparison caught two documents over jj's default snapshot
limit. Disable that limit for the private snapshot command only. Keep
the comparison of every exported path and blob, except the workspace
version and its two lock entries. Use a private Homebrew copy under
the cache. A prefix under /tmp failed Homebrew's sandbox check. With
the cache prefix the real installer accepted the pinned 2.0.0 archive.

The older retry fixture caught an empty diff when a tap already had
the requested formula. Compare the remote bytes first and return
without making an empty commit, for either kind of publication.

Check the private installation with the real Homebrew CLI. Seed only
the macOS archive in the private download cache. Keep the two formulae
identical to publication inputs. Run the existing discovery and import
exercise through the shared prefix and keep its wrapper outside the keg.
A launcher-only fixture passed the old installer verification. Require
the shared Looper commands and the tagged payload on the combined release.

Use the release notes as the migration URL. They exist before the tap
changes. Release-k14 owns that text and package-upgrade-k241 tests the
instructions. Rebuild the private candidate after correcting its README.

## Verification and handoff

Keep the whole ignored `launcher/target/candidate.E6sZf4` repository
for `package-upgrade-k241`. Its revision is
`79982b4d82506ac2bea5464fcbb3a5640311949c`. The export of
`042dbbfdfe672a3bd0e0abf37911416dcd824d7d` matched the tracked files
in launcher, looper, skills and mise.toml except the launcher workspace
version and the two corresponding lock entries. The product workspace
remains at 2.0.0. From the product root on Apple silicon, reuse this build
with Docker available for rebuilding.

```sh
ARCHIVES="$PWD/launcher/target/candidate.E6sZf4/launcher/target/archives"
mise exec -C launcher -- task release:fresh ARCHIVES="$ARCHIVES"
```

To rebuild from the current revision, run
`mise exec -C launcher -- task release:candidate` and use its printed
absolute path as ARCHIVES above. Keep the three archives, archive-checksums,
ravel.rb and grove.rb together. Use the private revision with its own
repository for payload verification. Never upload these rehearsal assets.

### Archive and installation checks

The candidate ran release:smoke and the unversioned formula check.
Each archive had 2,422 entries. An independent comparison with the
private revision matched 2,408 tracked entries per archive, including
the skill resources and modes. The 2,419 entries other than the commands
agreed across targets. Direct and linked Lua, Rhai, policy and Grove
lifecycle checks passed without a system Lua dependency.

- Apple silicon ran the Darwin archive on macOS 27.2.1.
- Linux arm64 ran in Docker and under QEMU 10.2.2 with Cortex-A53.
  Linux x86_64 ran under QEMU 10.2.3 with Nehalem. The CentOS 7
  environments provided glibc 2.17. The newer instruction and glibc
  2.25 probes failed as required.

A private copy of Homebrew 7.0.21-36-g9e3fd98 refused Grove with the
replacement and migration URL. With the Darwin archive in its private
cache it installed and tested Ravel using the unchanged formula. The
three linked programs matched the archive byte for byte and reported
Ravel 2.1.0 and Grove 22.15.0 for both Looper commands. The record,
seven relative aliases and 2,398 payload entries verified. The installed
launcher found 55 skills, selected the experimental skill via `design:*`
and imported the sibling policy with a stand-in harness. Homebrew warned
about the Tier 3 prefix. Two group stop attempts reported permission
errors during cleanup. The exercise returned success. The upgrade and
interrupted handover remain with `package-upgrade-k241`.

### Recovery and limits

The launcher release:test and the release, release-prepare, release-build,
release-doctor, release-book-version, release-book and release-channel
shell test scripts passed. I did not repeat the optional channel mutation
loop. A second rehearsal used the actual candidate, private local remotes,
copies of the installed tap formulae, a fixture book and simulated GitHub
asset downloads. Missing Pages content blocked the tap. After book
recovery a changed x86_64 download blocked it again. Restoring the
original asset and retrying twice produced one tap commit for the pair
and left ravel@2 and ravel-lite intact. SHA-256 checks of the six
candidate files, four installed formulae and local rehearsal script
matched before and after. Nothing was published.

For the authorized release, `release-k14` must put the tested migration
and recovery instructions in the v2.1.0 release notes before changing
the tap. At the clean tag in launcher, regenerate missing formulae from
the original archives and checksums with
`bash scripts/release-formula.sh target/dist unversioned`. Resume with
`scripts/release-publish.sh --channel unversioned --book-only` or
`--tap-only` as appropriate. Investigate mismatched bytes before retry.
See the [channel contract](../launcher/docs/specs/release-channels.md).

### Product check

`mise exec -- task check` passed the launcher checks through terminal
recovery, including 550 tests without Rhai. The standard suite stopped
at worker_reap_admission_success_gate_wait_choice_valid with a one-second
selection timeout. It passed alone and in the complete rerun via
`mise exec -C launcher -- task test` with no edits or deadline changes.
All 954 selected cases passed, including the 17 previously unrun.
The cause of the first timeout is unconfirmed. The remaining 15 commands
of the root check passed in order, including all 17 principal Looper
checks, pack form, the six payload damage controls and 45 browser tests.
The full tracked tree listing with object IDs and modes matched before
and after the runs. Harness checks here used fixtures.
