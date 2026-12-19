# combined-package-k272

**Integrates:** combined-package-k271

## Goal

Triage the findings of the review of the combined package. Read the
findings from the commit of `combined-package-k271`, not from this body.
Apply the corrections that meet the acceptance or material-risk
threshold before `package-upgrade-k241` rehearses the switch.

## Context

- The implementation is in the commits `44178205`, `d6d071b6`,
  `5cff8a34` and `44840639`. They belong to `combined-package-k240`,
  `product-archives-k267`, `retire-grove-publication-k268` and
  `combined-package-k269`.
- The review was inspection evidence. It ran no test, build, smoke,
  formula test or installation.
- `combined-package-k269` keeps a candidate under
  `launcher/target/candidate.E6sZf4` for `package-upgrade-k241`. A change
  to a shipped skill or to the build revision makes that candidate stale.

## Done when

- Each finding has a disposition that its source supports, under the
  integration procedure.
- The affected checks run again after each correction. The report keeps
  their results apart from predictions about Homebrew.
- `package-upgrade-k241` gets a candidate from the corrected revision,
  or a record of why the kept candidate still applies.

## Notes

Publish nothing and change no live installation. Leave the upgrade
matrix to `package-upgrade-k241`.

## Decisions (running log)

**F1 is an acceptance failure.** The old installer accepted a linked
product with `grove-core` beside the seven correct aliases in a fixture
prefix. The keg verifier only owns the keg. Check the shared directory
for both retired names, including dangling links. Leave unrelated sources
alone. The fixture constructs the bad state directly. The sequence that
might produce it during a Homebrew upgrade remains a prediction.

**F2 is a repeatability defect.** The channel fixture accepted a
launcher alone at 2.1.1. Check the combined product for unversioned
releases from 2.1.0 onwards. Compare numeric components, leaving 2.0
and the keg-only channel alone. Only the tap handover belongs to the
exact 2.1.0 release.

**F4 is a real coverage gap.** Both Homebrew formula tests accepted a
private copy of the Darwin archive with `ravel` substituted for
`grove-llm`. Run each Looper command from the keg and check its exact
report against the same contract as release-smoke-target.sh. Keep full
discovery and imports in the separate installed checks, which use
disposable settings. Rebuild the private candidate so the formula matches
its revision.

**F3 is a real documentation defect.** In the extracted candidate the
configuration skill's links to USAGE.md, codex-skill-provisioning.md and
the policy README all miss their targets. Give their repair and an
installed check to the already scheduled rewrite, configure-grove-rewrite-k180.
That step replaces the guidance before release and has its own review.
The upgrade rehearsal can use the examples directly. Accept the three
repository-relative references in communication's PROVENANCE.md as
source history. They are not steps in the installed instructions.

**F5 is an accepted compatibility trade-off.** Both Looper commands
still report 22.15.0. Compared with d6f362ff the admission remedy changed
and CONTROL_ENV stopped *scrubbing* GROVE_PROVIDER_EVIDENCE. The latter
does not establish that the child stops receiving the variable. Keep the
agreed version reports and require the release notes to explain how to
identify the supplying keg and product revision.

**F6 is an accepted packaging trade-off.** The conformance TSV files
are small tracked data inside the seven plugin trees. The Looper inventory
defines the rule ownership records. Keeping them respects the complete
tree contract and includes no executable authoring tool. The payload
verifier compares their bytes and modes along with the other resources.

## Verification and handoff

Use `launcher/target/candidate.l5EcVZ/launcher/target/archives` for
package-upgrade-k241. This replaces candidate.E6sZf4. Keep the private
repository with its three archives, archive-checksums and two formulae.
Do not publish these files. The private revision is
`38d26d325aee302b7f535bfab6c35607cac4a977`. The candidate task compared
the export with the corrected working tree, allowing only the 2.1.0
workspace and lock versions. The main workspace stays at 2.0.0.

From the product root on Apple silicon, the commands to rebuild and to
exercise the kept candidate are below. After rebuilding, use the new
path printed by the first command for the second.

```sh
mise exec -C launcher -- task release:candidate
mise exec -C launcher -- task release:fresh ARCHIVES="$PWD/launcher/target/candidate.l5EcVZ/launcher/target/archives"
```

- ShellCheck passed on both changed scripts. The release-channel.test.sh
  controls passed, including the two retired names, a dangling link, an
  unrelated source, missing Grove at 2.1.0, 2.1.1, 2.2.0, 2.10.0 and 3.0.0,
  promotion and retries. The optional mutation loop was not run.
  The launcher test task passed 954 tests and skipped 49. The launcher's
  release:test and the root check:release-payload passed, including the
  six payload damage controls. The whole root check was not repeated.
- Each candidate archive verified 2,422 entries and matched its checksum.
  Direct and linked smoke tests passed on macOS arm64, Linux arm64 in
  Docker and under QEMU Cortex-A53, and Linux x86_64 under QEMU Nehalem.
  The Linux probes rejected the newer instructions and glibc 2.25.
  Both Homebrew formula tests passed. In separate damaged copies,
  substituting the launcher for either Looper command failed its version
  assertion.
- Real Homebrew in a private macOS prefix refused standalone Grove with
  the migration link. Installation and brew test passed for Ravel.
  The three linked commands matched the archive, the installation
  record named the shared directory, and 2,398 payload entries verified.
  Discovery found 55 skills, including the experimental selection through
  `design:*`. The policy import selected the stand-in. The tracked file
  IDs and modes in launcher, looper, skills, mise.toml and Taskfile.yml
  stayed fixed during verification. All six candidate file digests
  matched before and after the fresh install.
- Homebrew warned about its temporary prefix and source installation.
  Some fixture sessions reported permission errors on process group
  cleanup. A subsequent process listing found no member of the reported
  groups, and the disposable prefix was gone. No Linux Homebrew install,
  real harness trial or upgrade ran. The out-of-order upgrade and recovery
  remain for package-upgrade-k241.
