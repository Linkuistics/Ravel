# spine-formats-k171

**Integrates:** spine-formats-k170

## Goal

Triage the findings of the review of the format part of Grove's common skill,
and apply the repairs that meet the agreed acceptance bar.

## Context

- Read the findings from the commit of `spine-formats-k170`, not from this
  task's body. The reviewed cleanup is `spine-formats-k97`, commit `e30d6621`.
- The five reviewed formats live in
  `skills/looper/plugins/looper/skills/grove/`. Their snapshot is `d6f362ff`,
  under `looper/plugins/grove/skills/grove/`.
- The contract is "The formats" in `skills/looper/docs/semantics/grove.md`.
  The proposals are in `skills/looper/docs/semantics/proposals.md`.
- The node brief and `docs/adr/skills-are-layered-by-subject.md` state the
  later rule move. `docs/adr/project-data-has-one-naming-grammar.md` states
  its naming changes. This integration does not perform that move.

## Done when

- Each finding has been checked against its source and classified under the
  integration procedure. The task records accepted repairs, rejected findings
  and visible trade-offs, with the reason for each.
- Accepted repairs preserve the snapshot's intended behaviour. Substantive
  choices stay unapplied as proposals for `looper-decisions-k100`.
- The record of intended semantics agrees with the repaired contract, and
  pointers and pinned statements remain consistent with their consumers.
- Observations owned by the later documents cleanup or earlier parts keep
  their ownership. They do not silently enlarge this task's acceptance.
- The required folder and project checks pass after the accepted repairs,
  or adverse evidence and its necessary remaining work are recorded honestly.

## Notes

The review was inspection-only and ran no tests, builds, linters, formatters
or conformance checks. Its observations from a model reading for a person
are labelled as such. They are evidence to assess, not proof of human
comprehension or new policy. This is the finite acceptance handoff required
by the corpus-review brief, not another independent review round.
