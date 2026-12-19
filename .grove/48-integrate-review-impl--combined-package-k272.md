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
