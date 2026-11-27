# configuration-contract-k37

**Integrates:** configuration-contract-k36

## Goal

Triage the findings of the review `configuration-contract-k36` against the
agreed Lua configuration contract, and apply the real repairs before
`lua-routing-k20` implements it.

## Context

- Read the review's own commit for its findings and evidence. Its durable
  artifact is `launcher/docs/design/lua-configuration/review-findings.md`, with
  the Rhai reference inventory beside it.
- The producer is `configuration-contract-k19`. Its commit, the three
  configuration specs and the four decision records define the artifact.
- The owner's agreement and the existing parity conditions stay binding.

## Done when

- Each finding has been checked against the source and classified as an
  unclear contract, a real issue, an accepted trade-off or noise.
- Repairs needed for agreed acceptance or a material risk are applied within
  the integration remit. Accepted trade-offs and rejected findings have their
  reasons recorded.
- The specs, decision records, glossary and design views remain coherent, and
  the implementation leaf has the contract and evidence it needs.
- Any executable verification appropriate to a repair is recorded, with its
  limits. Substantial redesign follows the Grove producer/review route rather
  than entering through an unreviewed integration change.

## Notes

- The review is inspection-only. It ran no implementation test or real model
  call. This session owns repair verification.
- Preserve the owner's configuration and secrets outside the repository.
