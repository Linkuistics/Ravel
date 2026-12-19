# combined-package-k271

**Reviews:** combined-package-k269

## Goal

Can any supported archive, install or publication retry deliver commands
and skills from different revisions, lose a required source or revive
independent Grove publication? Review the combined package here so
`package-upgrade-k241` can rehearse the switch against a reviewed build.

## Context

Read the combined changes from `combined-package-k240`,
`product-archives-k267`, `retire-grove-publication-k268` and
`combined-package-k269`. Compare them with `pack-shipping-k12`, the
[release decision](../docs/adr/the-programs-and-skills-ship-together.md),
the launcher's skill discovery and release channel specs and the
[Looper release guide](../looper/docs/RELEASING.md).

The local candidate is under
`launcher/target/candidate.E6sZf4/launcher/target/archives`. Its enclosing
private repository holds the revision in archive-checksums. The producer
gives the rebuild commands. Keep the candidate for the upgrade rehearsal.

## Done when

Trace one revision through both builds, all three targets, smoke checks,
formulae, fresh installation and retry. Challenge the checks for missing,
mixed or extra content, including the following obligations.

- Preserve command names, version admission, session ending, launcher
  assets and Lua and Rhai behaviour. Keep trial and build material out.
- Include the seven complete sources, resources, modes, links, licences,
  notices and policy imports. Each relative alias must reach its own keg.
  The record points to the shared default. The experimental design skill
  must remain discoverable via `design:*`.
- Change unversioned Ravel to 2.1.0 and disable Grove with a migration
  route together. Keep ravel@2 at 2.0.0. Check partial failures and
  recovery without a second cut or a separate pack publication.

## Notes

Report findings with evidence and the acceptance consequence. Leave
fixes for integration. Publish nothing, change no live installation
and leave the upgrade matrix to `package-upgrade-k241`.
