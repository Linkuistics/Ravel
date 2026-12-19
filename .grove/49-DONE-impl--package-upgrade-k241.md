# package-upgrade-k241

## Goal

Rehearse the single switch to the combined package with real Homebrew.
Give the book and release a tested migration, a recovery procedure and a
repeatable check for the final artifacts. Change no live installation.

## Context

- The installed package checks in the root brief and `pack-shipping-k12`.
- Use the reviewed candidate from `combined-package-k272` in
  `launcher/target/candidate.l5EcVZ/launcher/target/archives`, revision
  `38d26d325aee302b7f535bfab6c35607cac4a977`. It replaces the candidate
  from `combined-package-k269`. Keep the enclosing private repository.
  Verify the shared directory has neither `grove-core` nor `writing`,
  including dangling links, and keep unrelated sources.
  `release-k14` lists the policy, hook, service and skill migrations.
- Adapt the private-prefix tests in the Looper's release guide and the
  launcher's release lifecycle fixtures. Use real Homebrew in isolation.
  A disposable home alone still reads the host's default sources.

## Done when

- Exercise a fresh install, Ravel 2.0.0 alone and Ravel 2.0.0 with Grove
  22.15.0. Include Ravel installed only as a dependency. Check ordinary
  upgrades with Grove still linked so a user who misses the instructions
  can recover. Test interruption between unlink and verification, retry,
  a conflicting source and coexistence with separately packaged sources.
- Rehearse the documented order in `release-k14`. Check that an old
  session can finish through its original executable. Verify recovery
  before discarding either old installation. Do not rely on installing
  the disabled Grove formula again or on overwriting another owner's link.
  Prove settings and unrelated sources survive success, failure and retry.
- Compare installed payloads with the candidate and follow each alias to
  its owner. Run the three commands through a disposable tree and homes.
  Exercise the real launcher with stand-in harnesses, the installed policy
  imports, default and explicit Rhai sources, Lua additions and opt-out,
  renamed selections and the experimental skill. Include failures and
  remedies for obsolete imports, duplicate selections and missing skills.
- Check the writing-hook transition from registered plugins and the old
  extension. Demonstrate one delivery where enabled, no stale registration,
  no dangling link and an actionable refusal on an unsupported route.
  Separate what the stand-ins prove from real harness observations.
- Put the reusable rehearsal behind a Taskfile entry. Record the tested
  sequence and failure recovery, inputs and versions, results and limits
  where `book-k13`, `configure-grove-rewrite-k180` and `release-k14` can
  use them. Fix failures and rerun the affected cases before publication.

## Notes

Use disposable package lists and configurations. Keep the owner's setup,
credentials and subscription out of these checks. Reuse the approved live
evidence for behaviour that needs a real harness.

## Decisions (running log)

**Inputs and isolation.** Reuse the fresh installer's private Homebrew
setup for each starting state. Pin the two previous formulae and use
their cached release archives. Use the installed harness CLIs only to
manage local plugins in empty homes. Stand-ins run the generated hooks.
Keep the current release session and its installation out of the test.

**Recovery test.** An out-of-order upgrade can install 2.1.0 and move
opt/ravel while leaving bin/ravel absent. Check the kegs and the command
links separately. Exercise the old executable by absolute path. Use an
empty private core tap so Homebrew need not clone the unrelated catalogue
during the upgrade and uninstall checks.

**Two different failures.** With cleanup suppressed, the old launcher
can still end a session after the shared command disappears. With default
cleanup, even an upgrade that fails at bin/grove removed the 2.0.0 keg.
Test both orders. The second requires forward recovery with the already
installed candidate. Do not promise a switch back to a missing keg.

## Verification and handoff

Use [the migration and recovery guide](../launcher/docs/package-upgrade.md)
for book-k13, configure-grove-rewrite-k180 and release-k14. Keep the
reviewed private repository at `launcher/target/candidate.l5EcVZ`.
No release or live change ran. Rerun the launcher's `release:upgrade`
with the final archives. The previous formula and download inputs must
survive until that run.

The launcher task passed on all six disposable installations. Each
formula test passed and each payload verified against the reviewed
revision. The before and after digests matched for the six candidate
files, two former formulae and macOS archives, launcher Taskfile and
mise configuration, rehearsal and verification scripts, formula template
and candidate release helpers. The tracked file IDs and modes under
launcher/crates and launcher/scripts and for the Cargo manifest, lock
and toolchain also matched. Separate controls rejected a dangling
writing link, an extra grove-core link and a foreign process owner.

The launcher test task passed 954 tests and skipped 49. ShellCheck,
Ruff, Pyright and the guide's local links and shell syntax passed.
The full product check did not run. The guide records the cleanup
warnings, the scope of the stand-ins and the limits of the real trials.
The machine's command links still point to Ravel 2.0.0 and Grove 22.15.0.
