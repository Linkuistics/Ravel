# design-changes-k209

**Integrates:** design-changes-k208

## Goal

Triage the findings of the review of the design sitting's application, and
apply the real ones. Read the findings from the commit of
`design-changes-k208`, rather than treating this task as a list of required
fixes. Follow the cleanup protocol of the corpus-review brief.

## Context

- The reviewed application is `design-changes-k107`, commit `d4f407ef`.
- The sitting `design-decisions-k106` records each decision in the owner's
  words. Its entry "The texts that the owner agreed" is authoritative.
- The review commit carries the findings, the rule-by-rule merge account,
  the three-axis judgements and the fresh clarity readers' results and limits.
- The current intended-semantics records are under
  `skills/design/docs/semantics/` and
  `skills/process/docs/semantics/recording-decisions.md`.

## Done when

- Each finding is verified against the source and classified under the
  integration procedure's acceptance and material-risk threshold.
- Real issues within the agreed application are repaired, and any trade-off
  accepted instead is recorded visibly.
- A repair that would change what an agent must do, must not do or may do
  goes to the owner for a decision. The owner's agreed text changes only with
  that authority.
- The affected records of intended semantics describe the resulting text.
- The appropriate folder checks and the root `check` pass after fixes.

## Notes

This task is a sibling in the existing design-review node because it settles
that node's application review. It adds no new scope or independent redesign.
Optional clarity improvements and inherited open points do not become new
completion obligations merely because the report records them.
