# practices-move-k176

## Goal

Design the move of Grove's general working rules into the engineering folder,
as practices that improve implementation work. Get the owner's agreement on
the design and on the names of the receiving skills.

## Context

- The running log of `looper-decisions-k100`, question 8, with the owner's
  words and the classifications that the session checked.
- The rules are in `references/execute.md` of the common skill. They are the
  Taskfile rule, `reusable-development-tasks`, and the six rules for checking
  a claim about the repository. They are also the three rules on the
  provenance of a measurement, and the general part of visible delegated
  work.
- `docs/adr/skills-are-layered-by-subject.md` shows how a rule splits into a
  general part and a Grove part. The map "The rule move, row by row" in the
  node brief shows the same split, row by row.
- The owner's rule for names, in the same running log. A skill is named for
  the activity that it lets the model do, as specifically as possible.

## Done when

- The design names each engineering skill that receives the rules, with a
  name of an activity. It names the Grove part that stays, its owner and its
  directed load.
- It cites SWEBOK, ISO/IEC/IEEE 12207 and Essence for the placement, after a
  bounded check of each citation.
- It names the conformance rows that move, and the manifests that change.
- It states whether a receiving skill is one of the screened skills, and the
  cost of that.
- The owner agreed the design and the names, and restated the design in the
  owner's own words.
- The decision record `skills-are-layered-by-subject` records the placement.
- When the design is load-bearing enough for an independent challenge, its
  last act cuts a `review-design` leaf with `leaf-insert` on the next sibling
  entry.

## Notes

- `looper-changes-k101` applies this design with the sitting's other
  decisions.
- The sentence on the owner's machine skill moves with the Taskfile rule, in
  the wording that the owner approved for question 10.
