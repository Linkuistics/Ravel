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

## Decisions (running log)

**The review inspects and does not run checks.** It read the commits
`44178205`, `d6d071b6`, `5cff8a34` and `44840639`, the current scripts
and the installed source of Homebrew 7.0.21. No test, build, smoke,
formula test or installation ran. The candidate stayed untouched.

**One revision reaches every archive.** `release-build.sh` exports one
commit and builds the three programs in that export. The payload comes
from the same commit. `release-payload.py pack` checks each archive
before it renames it.

`archive-checksums` records the revision and the
digests. Each formula render and each publication step requires that
record. A `--tap-only` retry compares the uploaded bytes with the record.
The review found no supported path that mixes revisions.

**The handover baseline holds.** The frozen formula
`looper/testing/grove-22.15.0/grove.rb` is identical to `Formula/grove.rb`
of the installed tap, from tap commit `14eec41`. One tap commit changes
both files. A retry finds the pair complete or refuses an unexpected
baseline. `ravel@2` stays outside the change.

**No standalone Grove publication path remains.** A search of `looper/`,
the launcher scripts and the Taskfiles found no Grove upload, cut or tap
writer. The same search found the Ravel publisher, which is the control.

## Findings

The findings are in order of severity.

### F1. The install check accepts the retired Grove sources

- Where: the 2.1.0 block of `launcher/scripts/release-install.sh:175`
  and the control at `skills/scripts/check-release-payload.py:149`.
- Defect: After a 2.1.0 installation, the script checks that each of
  the seven aliases of Ravel is in the shared directory. It does not
  refuse `grove-core` or `writing` there.
- Scenario: A user with Grove 22.15.0 linked runs `brew upgrade`. The
  link fails on `bin/grove` and four shared aliases. Homebrew then
  suggests `brew link --overwrite ravel`, which replaces only the
  conflicting links. `grove-core` and `writing` still point into the
  Grove keg. Ravel reads nine sources, with the old core skills beside
  `looper`, and the install check passes.
- Contract: The root brief requires one switch without duplicate skills.
  The task of the producer requires the detection of a duplicate core.
  The current control damages an alias inside the keg, never the shared
  directory.
- Consequence: This blocks the agreed acceptance of the switch. Refuse
  the two retired identifiers in the shared directory. A check of the
  exact set would remove the survival of unrelated sources.
- Verdict: `CONFIRMED` by reading. The behaviour of Homebrew in the
  scenario is a prediction from its source, not an observation.

### F2. The product checks after installation run only for 2.1.0

- Where: `launcher/scripts/release-install.sh:175`.
- Defect: The checks of the Looper command links, the `REVISION` notice,
  the payload and the aliases run only for the exact version 2.1.0.
- Scenario: A later 2.1.1 or 2.2.0 release installs. The script checks
  only `bin/ravel`, its version and the installation record, and it
  reports success.
- Contract: The task of the producer asks for a repeatable product
  release from one revision. The handover steps at
  `release-formula.sh:91` and `release-publish.sh:78` occur one time,
  and they are sound as they are. The installation check is not a
  one-time step.
- Consequence: This is a material risk for each later release. It does
  not block 2.1.0. Apply the block to each product release from 2.1.0.
- Verdict: `CONFIRMED` by reading.

### F3. A shipped skill links to files outside its source

- Where: `SKILL.md:71` and `references/policy.md:14-15` of
  `skills/looper/plugins/looper/skills/configuring-grove-session-launches`.
- Defect: The links leave `plugins/looper` for `looper/docs/USAGE.md`,
  `looper/docs/specs/codex-skill-provisioning.md` and
  `looper/assets/ravel-policy/README.md`. In the keg, the same relative
  paths leave `libexec/skill-sources/looper` and reach no file.
- Consequence: A reader of the installed skill cannot open these three
  references. The policy README ships as `libexec/ravel-policy/README.md`,
  but no link reaches it. `configure-grove-rewrite-k180` rewrites this
  skill, but its task does not name these links. Give that leaf the
  defect, or fix the links in integration.
- Other links: Three links in the `PROVENANCE.md` of the communication
  source also leave the source. They record provenance, so their risk
  is low.
- Verdict: `CONFIRMED`. A scan of each Markdown link in the seven trees
  found six links that leave a tree, and this finding names each of them.

### F4. `brew test ravel` checks only the launcher

- Where: the `test do` block at `launcher/scripts/templates/ravel.rb.tmpl:51`.
- Defect: The formula test runs `ravel` alone. It does not run `grove`
  or `grove-llm`, and it does not check the seven sources or a policy
  import. The retired Grove formula test ran a complete Grove lifecycle.
- Consequence: No Homebrew installation on Linux ran in this work. On
  Linux, `brew test ravel` is the only installed check that a user runs.
  An installation with broken Looper commands passes it. This is a gap
  in coverage, not a defect in the behaviour of 2.1.0. Accept it
  visibly, or add the version checks of the Looper commands.
- Verdict: `CONFIRMED` by reading.

### F5. Two different builds report `grove 22.15.0`

- Where: `looper/Cargo.toml:69`.
- Defect: The Looper programs of 2.1.0 report 22.15.0, but their code
  differs from the published 22.15.0. `grove-loop/src/ravel_job.rs` no
  longer passes `GROVE_PROVIDER_EVIDENCE`, and the refusal text in
  `grove/src/dispatch/ravel.rs` changed.
- Consequence: A version report or a session prompt cannot tell the
  standalone build from the bundled build. `retire-grove-publication-k268`
  kept the version reporting. Accept this trade-off visibly, for example
  in the 2.1.0 release notes. It does not block acceptance.
- Verdict: `CONFIRMED` by a comparison with the snapshot commit `d6f362ff`.

### F6. The sources ship their conformance inventories

- Where: `conformance/rules.tsv` and `conformance/removed-paraphrases.tsv`
  in the `plugins/ID` trees.
- Defect: These files are inputs of the authoring checks. Only the tests
  of Grove and the conformance runner read them. No installed program
  or skill reads them.
- Consequence: The task asks to keep build material out. The files are
  small data and do no harm. Accept them visibly, or exclude them in
  `release-payload.py` and the pack-form contract together. This does
  not block acceptance.
- Verdict: `CONFIRMED` by a search of the Looper programs and the skill text.

## For package-upgrade-k241

This section adds no finding. The task of `package-upgrade-k241` already
covers an ordinary upgrade with Grove still linked. The source of
Homebrew 7.0.21 predicts this sequence for that case:

- `brew upgrade` unlinks Ravel 2.0.0 and installs 2.1.0, in
  `Library/Homebrew/install.rb:671-690`.
- The link of 2.1.0 meets `bin/grove` of Grove and fails. `Keg#link`
  removes its partial links, in `Library/Homebrew/keg.rb:630-638`.
- Homebrew does not link 2.0.0 again, because the 2.1.0 keg exists. No
  `ravel` stays in the shared `bin`, and `opt/ravel` names 2.1.0.
- Homebrew suggests `brew link --overwrite ravel`, which produces the
  state of F1.

## Limits

- The review read the recorded results of the producer and did not
  repeat them. These include the archive entry counts, the smokes of the
  three targets and the private Homebrew installation.
- The behaviour of Homebrew in F1 and in the section above comes from
  its installed source. No upgrade ran.
