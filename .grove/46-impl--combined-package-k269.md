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
