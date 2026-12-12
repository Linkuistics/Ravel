**review-\*** (all AFK). The five review kinds normally run alone, with no
person present: AFK means "away from keyboard". Like any kind, a review
session may still stop and ask a human. Each review session reads *one*
artifact that an earlier leaf or node, the producer, made. It starts with a fresh
context, so the producer's framing does not shape the read. It tries to break
the artifact, and it only inspects.

Inspect the producer's committed changes, source, requirements or
specifications, and recorded verification evidence. A review does not run
test, build, lint or format commands. It does not edit production or test
code, and it does not redo the implementation. Its output is findings only.
The paired `integrate-review-*` task, the integration that follows the review,
owns every fix and all verification after a fix.

The five reads look for different things:

- `review-requirements`: is anything missing? Is each requirement falsifiable?
  Does a requirement hide a solution inside it?
- `review-design`: does it satisfy the requirements? Are the ADRs, the
  decision records, a minimum coherent set? Are the test seams as high as
  they can go, and as few as the design allows? A seam is a place where a
  test can replace behaviour without an edit to the code under test.
- `review-planning`: is each slice vertical, a thin piece of the result that
  works from end to end? Does each slice land with its checks passing,
  without waiting for a sibling? Is anything missing?
- `review-prototype`: does it probe the question that the producer built it
  for? This read is *not* a code review, and polish is a defect in a prototype.
- `review-impl`: correctness, security, tests and project conventions.

When the artifact is a text that a person reads, a review can hand the read
for a person to a `clarity-review` task. Cut that task as the next sibling,
before the integration. Cut it only when the grove's brief or the owner says
that the owner's configuration routes the kind. Without a route, Ravel
refuses the session. Without that statement, or without the skill, the review
judges the read for a person itself.

The `grove-clarity-review` skill states what the body of a `clarity-review`
task names. The body of the integration then names both handles, and the
integration reads both commits.

Judge the findings against the acceptance and material-risk threshold of
`references/integrate-review.md`. Separate optional improvements from the work
that meets that threshold. Do not use polish to widen the scope of the producer.
Record adverse evidence and necessary safety findings, even when they prevent
completion.

When the `designing-code-structure-and-interfaces` skill is available, use it for `review-design`
findings about software interfaces, state or test seams. Apply its criteria to
the inspected artifact. The review still produces findings only. Grove's
procedure and artifact requirements bind when the skill is absent.
