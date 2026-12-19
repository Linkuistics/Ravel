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
