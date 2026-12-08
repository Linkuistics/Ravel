**review-\*** (all AFK). Each review kind makes a fresh-context adversarial read
of *one* artifact, and it only inspects.

Inspect the producer's committed changes, source, requirements or
specifications, and recorded verification evidence. A review does not run test, build, lint or format commands. It does
not edit production or test code, and it does not redo the implementation. Its
output is findings only. The paired `integrate-review-*` task owns every fix
and all verification after a fix.

The five reads look for different things:

- `review-requirements`: is anything missing? Is each requirement falsifiable?
  Does a requirement hide a solution inside it?
- `review-design`: does it satisfy the requirements? Are the ADRs a minimum
  coherent set? Are the seams at the right height and count?
- `review-planning`: are the slices vertical? Does each slice land with its
  checks passing, without waiting for a sibling? Is anything missing?
- `review-prototype`: does it probe the question that the producer built it
  for? This read is *not* a code review, and polish is a defect in a prototype.
- `review-impl`: correctness, security, tests and project conventions.

Judge the findings against the acceptance and material-risk threshold of
`references/integrate-review.md`. Separate optional improvements from the work
that meets that threshold. Do not use polish to widen the scope of the producer.
Record adverse evidence and necessary safety findings, even when they prevent
completion.

When the `codebase-design` skill is available, use it for `review-design`
findings about software interfaces, state or test seams. Apply its criteria to
the inspected artifact. The review still produces findings only. Grove's
procedure and artifact requirements bind when the skill is absent.
