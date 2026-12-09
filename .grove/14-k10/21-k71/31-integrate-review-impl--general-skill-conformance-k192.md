# general-skill-conformance-k192

**Integrates:** general-skill-conformance-k191

## Goal

Triage the committed review of the general-skill conformance extension. Apply
the repairs needed to meet the producer's agreed acceptance conditions, and
verify the resulting runner before the later leaves move their rules.

## Context

- Read the findings from the commit of `general-skill-conformance-k191`.
- The producer is `general-skill-conformance-k184`. Its completion conditions
  and recorded verification bound this integration.
- `docs/adr/skills-are-layered-by-subject.md`, sections "How a session
  reaches a general skill" and "Checks".
- `looper/docs/specs/external-pack-contract.md`, sections "References between
  skills" and "Conformance".

## Done when

- Every finding of the named review has a source-grounded classification
  against the acceptance and material-risk threshold.
- Necessary repairs and their regression controls are complete. The runner,
  its documentation and the producer's completion conditions agree.
- Appropriate folder and aggregate checks pass, through the repository's
  existing Taskfile entry points. The record distinguishes new verification
  from the producer's earlier evidence.

## Notes

This sibling runs immediately after the review because the following rule
moves consume the instrument being reviewed. Read the findings from that
review rather than treating them as obligations repeated here. The existing
`screen-rerun-k190` owns the real screen runs; this integration does not
duplicate them. Optional cleanup of unchanged skill prose does not enlarge
the runner repair.
