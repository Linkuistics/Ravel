# retire-grove-publication-k268

## Goal

Retire the independent Grove publication path now that the product builds
its archives. Publish nothing and leave the owner's installation alone.

## Context

Read pack-shipping-k12, looper/docs/RELEASING.md, codex-skill-provisioning,
the Looper finish instructions and candidate-keg.sh. The old scripts
assume the Looper owns the repository root. Preserve historical evidence
and the useful isolated Homebrew checks needed for package-upgrade-k241.

## Done when

- No independent Grove or pack cut remains. Reconcile live instructions,
  manifests, examples, specs, release tasks, finish guidance, candidate
  keg and checks with one Ravel release. Distinguish the Looper's
  conformance record from the seven product sources. Follow the root
  brief's rule on changes to screened instructions.
- Preserve active readers and original session endings. Keep the release
  recovery and existing compatibility checks usable. Run the affected
  checks and give combined-package-k269 the tested paths.

## Decisions (running log)

Remove the Looper cut, publisher, version bump and candidate builder. Use
the product's existing payload and archive tasks and the unversioned
candidate in combined-package-k269. Keep the five-domain record solely
for conformance. Leave component version reporting and admission intact.

The old staging trials consume six-source candidate records. Keep those
as legacy inputs. Test the final Grove archive against its own formula
checksums and original writing source. Comparing it to today's checkout
would either reject the actual release or bless a product that never
shipped. Keep private-prefix, upgrade, public-runtime and reader probes.

The checkout's common skill still teaches separate installations.
A reader answered "Wait for a Grove release" on that text. Correct
the resource and insert looper-release-screen-k270 before release-k14.
That sibling covers the changed instructions under the root brief's
frozen protocol. The package review belongs to combined-package-k269.

Keep the runtime refusal accurate for the two channels and Lua. The
existing PATH and stable-version rules still decide admission. Retain
the common skill's pinned rebuild-and-install rule. Exercise digest
refusal before the native archive checks extract any file.

Keep the source-exact books and the independent inventory in their test
fixtures synchronized with the manifests and refusal text. The book
checks caught stale inventory rows and the missing jj manifest section.
Keep the historical decision about the 2.0 transition scoped to that
release. Remove the contrary packaging alternative from the policy
decision, which already points to the product record.

## Compatibility inputs for combined-package-k269

For macOS arm64 use `looper/testing/grove-22.15.0/grove.rb`, identical
to the installed formula from tap commit 14eec41. The original archive
is in the Homebrew download cache under `*--grove-v22.15.0-aarch64-apple-darwin.tar.xz`.
Check its digest against the formula. Copy or symlink it under the name
after `--`. The Ravel 2.0.0 archive is in the same cache. Use the original
formula at `/opt/homebrew/Cellar/ravel/2.0.0/.brew/ravel.rb`. Keep
these separate from the candidate. For the older active reader, tap
commit 77e034c's `Formula/grove.rb` pins the 22.8.0 archive. Extract the
verified archive into scratch and use its top directory for OLD.

Run from the product root with absolute inputs. Set TAP to a clean
historical checkout of linkuistics/homebrew-taps at f76a1c25, G to
the Grove 22.15.0 archive and R to the 2.0.0 archive. The check installs
under scratch and reads the tap. The tap states A to D describe the
1.1 to 2.0 transition. The combined upgrade still needs its own test.

```sh
base=/opt/homebrew/Cellar/ravel
mise exec -C looper -- task release:installed ARCHIVE="$G" \
  RAVEL_1_1_PREFIX="$base/1.1.0" RAVEL_2_0_PREFIX="$base/2.0.0"
mise exec -C looper -- task release:upgrade ARCHIVE="$G" OLD="$OLD" \
  RAVEL_1_1_PREFIX="$base/1.1.0"
mise exec -C looper -- task release:formula:test ARCHIVE="$G" OLD="$OLD" \
  RAVEL_1_1_PREFIX="$base/1.1.0" RAVEL_2_0_PREFIX="$base/2.0.0" \
  RAVEL_FORMULA="$base/2.0.0/.brew/ravel.rb" RAVEL_ARCHIVE="$R" TAP="$TAP"
```

Use the private linker in `looper/scripts/shared-directory-seam.rb`
and the cleanup controls for the old layout. The historical promotion
rehearsal remains in d6d071b6. Its standalone build and publication
assumptions no longer apply. The launcher owns the new candidate.

## Verification and limits

The tested jj snapshot was `37349fac6ec438ac932fffe87b57c5f2850841f6`,
Git tree `b692f536db6d5a090dad6129deae0011429ab122`. The entire tracked
tree stayed fixed through the final runs. Compared SHA-256 before and
after for the three Grove 22.15.0 and six Ravel archives, the native
22.8.0 reader archive, both installed Ravel front executables and
the formula inputs. The formula test also checked its subjects.

- `mise exec -C looper -- task check` passed all 17 checks. Nextest
  passed 1,361 tests and skipped 27. The same nine cases that caught
  inventory and link defects passed on rerun. Five walkthroughs reproduced
  the full source with no deferred lines.
- The `check` tasks in `skills/looper` and `skills/communication`,
  root `check:pack-form` and `check:release-payload` and the launcher's
  `release:test` passed. The latter tests archives without a cut.
- The three native commands above passed. A 22.8 reader completed
  with 282 monitored entries unchanged. The A to D installs and
  upgrades and ten shared-directory cases passed in private prefixes.
- With the directories below, the Looper's `release:registration:test`
  and `release:smoke` passed the published 22.15.0 inputs against both
  runtime lanes. macOS arm64 ran natively. Linux arm64 ran in Docker
  and under QEMU Cortex-A53. Linux x86-64 ran under QEMU Nehalem.
  These results cover the legacy starting point only.

The ignored `looper/target/k268-grove-compatibility/` contains
`finalgrove/` (ARCHIVES), `grove-v22.8.0-aarch64-apple-darwin` (OLD),
its archive and the final logs. `looper/target/ravel-archives/` and
`looper/target/ravel-archives-2.0/` hold the two pinned inputs for
RAVEL_ARCHIVES and RAVEL_ARCHIVES_2. Use absolute paths. Recover a
missing Grove archive from the URL and checksum in its original formula.
The Looper's `ravel:targets:prepare` can restore missing runtime inputs.

No product cut, publication, owner upgrade or live harness trial here.
The combined formula, fresh installation, recovery and package review
remain with combined-package-k269. The combined upgrade belongs to
package-upgrade-k241 and the common skill screen to looper-release-screen-k270.
