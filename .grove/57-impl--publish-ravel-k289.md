# publish-ravel-k289

## Goal

Publish and verify Ravel 2.1.0 and complete the agreed machine switch.
This release precedes decomposition-evaluation-k242 and does not finish this grove.

## Context

Read the publication decision in merge-terms-k15 **before a push**,
the owner agreement in pack-shipping-k12, the evidence from
release-candidate-k288, the [release contract](../launcher/docs/specs/release-channels.md#combined-release-at-210),
[release guide](../looper/docs/RELEASING.md), book chapter 11 and
[upgrade procedure](../launcher/docs/package-upgrade.md).
The [changelog](../launcher/CHANGELOG.md) carries the migration from release-k14.

## Done when

- Ask the owner to approve each publication step. Agree the real machine
  switch separately. Coordinate landing the tested source in the default
  colocated jj workspace. Preserve the live workstream and private inputs.
  Check for existing release state before any cut. Keep one tag and resume
  a partial release at its first incomplete step.
- Use the minor release workflow with CHANNEL=unversioned. Its ordinary
  sequence pushes and installs automatically. Separate the steps as needed
  to respect the approvals, the rehearsal and the handover. Before publishing,
  smoke the final tagged archives, render both formulae and repeat
  release:upgrade on those exact artifacts. Verify the tested sources,
  notices, digests and migration notes against the candidate, accounting
  for the cut and embedded revision. Keep the book checks and release version.
- Publish the source and tag, three archives with the complete notes and
  recovery steps, and book. Verify public bytes and the live book.
  One tap commit updates ravel and disables grove with an explanation,
  replacement and migration link. Keep ravel@2 at 2.0.0 and Grove at
  22.15.0. No further Grove release. Keep the commands and .grove/ until #10.
- Arrange a handover outside the installation in use. Stop new launches,
  wait for readers and reap, preserve old kegs and ending commands and
  coordinate driver stop and restart on this same tree at a safe boundary.
  Follow the tested switch, including the owner's mise declaration, old
  registrations, settings, imports and backups. Verify installed behaviour,
  revision, links and payload before uninstalling separate Grove and again
  afterwards. Retain both Grove source checkouts. Save release evidence.
- With approval, record results in #6 including #4, #5 and #7. Link the
  landing revision and migration results from #6 in #5 (separate owner
  parity from fixtures) and package and upgrade evidence in #24. Verify
  individual acceptance before closing each satisfied issue and no other.
  #7 already closed as absorbed. Keep #4 open for executable UI extensions,
  #9 for this grove's next step and #39 for the separate documentation grove.
  Preserve the unproved cases in #36, #37 and #38.

## Notes

The release does not authorise private trial disclosure, another subscription
run or a reader verdict. Keep the machine's active session out of the switch.
