# skill-delivery-contract-k48

**Integrates:** skill-delivery-contract-k47

## Goal

Triage the review of the whole skill design and repair the real issues before
`skill-sources-k23` builds on it. Align the design with the owner's settled
boundary for full skill support.

## Context

- Read the findings from the commit that retires
  `skill-delivery-contract-k47`. Its durable artifact is
  `launcher/docs/skill-delivery-design-review.md`; this body is a pointer, not
  a restatement of the findings.
- The reviewed producers are `skill-contract-k22` and
  `skill-delivery-contract-k46`. Their spec, ADRs, glossary and views are
  identified by the review.
- The owner settled a support trade-off during the review: full skill support
  requires a harness route that carries the hooks of its unconditional skills.
  API services should use such a harness where supported. Arbitrary-command
  launches remain available with explicit limits. The owner's answer was
  “Yes—narrow the full-support promise”. A generic hook bridge is not required,
  and moving the unconditional writing skill to available is not an equivalent
  solution.

## Done when

- Each of F1–F8 has a source-verified disposition: an unclear contract, a real
  issue, a visible trade-off or noise. Each accepted issue is repaired, or its
  finite substantial redesign is assigned through the producer/review route.
- The spec gives implementers a consistent delivery contract across the native
  channels, hook capabilities, size limits, inspection and retained resources.
- The spec, ADRs, glossary, views and relevant live task acceptance agree on
  the owner's narrowed support promise. They distinguish the model service
  from the harness and state which routes can carry the complete writing
  policy. Unsupported events and disabled hooks have explicit consequences
  and remedies. Skill meaning is preserved when a route is limited.
- The integration shows a concrete API-service route through an existing
  hook-capable harness where the intended service supports it, or records the
  exact remaining service-specific question without claiming it was tried.
- Rhai retains the Ravel 2.0.0 contract. Shared clauses and recovery links
  identify the correct language contract.
- Recorded verification distinguishes source/document checks, simulated
  acceptance and real harness trials. Existing adapter leaves retain the
  implementation and real-trial work appropriate to the repaired design.

## Notes

- Do not acquire a generic hook-bridge implementation obligation merely from
  the review's discussion of alternatives. The owner chose the narrower
  full-support promise.
- Substantial redesign belongs in a new bounded producer step when warranted,
  rather than entering the design unreviewed under integration.
- Do not sign in or change a harness home as part of reproducing this review.
  Never publish the owner's configuration or credentials.
