# current-coding-styles-k160

## Goal

Triage the findings in the commit of `current-coding-styles-k159`, the review
of the six coding styles produced by `current-coding-styles-k155`. Read that
review from its commit. Classify each finding against the owner’s rule and
the agreed acceptance. Then apply the findings that are real.

## Context

- The review is `current-coding-styles-k159`. Its commit holds its findings,
  source evidence, clarity reads and verification limits.
- The producer is `current-coding-styles-k155`. Its commit holds the six
  styles and their records of intended semantics.
- The owner’s rule is in the running log of `engineering-decisions-k92`.
- The brief of `engineering-review-k69` requires the current coding styles
  and their review chain to settle before `screen-run`.
- The common skill’s integration procedure defines the acceptance and
  material-risk threshold. A finding can be rejected or accepted visibly as
  a trade-off. A substantive policy choice remains the owner’s decision.

## Done when

- Each finding of the review is classified with source evidence, and the
  real issues that meet the agreed bar are resolved within this task’s remit.
- The six styles, their records and any affected measurement contract agree
  with the settled decisions, and the appropriate checks pass.
- Any decision that needs the owner’s input is put to the owner before
  dependent work proceeds. Optional improvements do not widen acceptance.

## Notes

This next sibling serves the root brief’s corpus review. The present obstacle
is that the new style texts have review findings awaiting independent triage.
The finite handoff is reconciled guidance and recorded classifications, with
verification appropriate to any changes, before the regression screen reads it.

## Decisions (running log)

**The findings come from the review's commit.** This is the session's
method. Commit `a9122396` holds the eight findings of
`current-coding-styles-k159`. The session read each finding against the
producer's text at `0d4ab177`, its record and its official source.

**F1 is a real issue, and the session repaired it.** The shfmt manual
limits the EditorConfig rule to parser and printer flags. A search of the
manual pages finds the same sentence. The style and the record now forbid
only parser and printer flags, and they name `-d`, `-l` and `-w` as safe.

**F2 is a real issue, and the session repaired its honesty.** The criterion
`narrow-except` fails every `except Exception:`, and the new style allows it
in two cases. The manifest freezes the criterion, so the session did not
change it.

The screen's README, in "Limits of the scripted criteria", now states the
difference for F2. The report of `harness.py` points to that section. The
Python record points to the README. `screen.py verify` still passes.

**F3 is a real issue, and the session repaired it.** Apple's XCTest page and
its WWDC session keep XCTest for UI tests and performance tests. The style
now names Swift Testing for new unit tests and XCTest for those two kinds.

**F4 is a real issue, and the session narrowed the rule.** Node's page
supports the ban on transform syntax only where Node strips the types
itself. Bun, Deno, a loader and a compiled build run that syntax. The style
now sets `erasableSyntaxOnly` and forbids the syntax only when Node runs the
`.ts` files directly. A ban for every build would be a new policy. The
session proposes none, and the owner can raise it.

**F5 is a real issue, and the session repaired it.** The Phoenix guide on
scopes says: "If a default scope is defined in your application's config,
the generators will build scoped resources by default." The style now
explains a scope and applies the rule when a default scope exists, to
functions that reach scoped data.

**F6 is a contract stated unclearly, and the session repaired the record.**
Phoenix's generator, at tag v1.8.1, writes the alias
`precommit: ["compile --warning-as-errors", ...]` into every new project.
So failing on a compiler warning is the framework's own current practice,
within the owner's rule on best practices. The rule stays. The record now
cites the generator, and it says that the choice of CI is the style's own.

**F7 is a real issue, and the session repaired it.** SE-0413 limits its
second case to generic code that "never produces its own errors". It limits
its third case to dependency-free code that "will only ever produce its own
errors". The style and the record now carry both limits.

**F8 is a contract stated unclearly, and the session repaired the skill.**
The record already said that the ban does not forbid a `try` around one
operation that can fail. The skill now says so too, with a `KeyError`
example. No screen criterion reads this rule.

**The other judgements of the review need no repair.** The review called
the TypeScript "beside it" gap, the Swift toolchain and language mode, and
the Bash archive date useful clarification or provenance precision. None
blocks acceptance, so they stay as they are.

**The checks pass.** This is the session's measurement. The writing checker
finds no hard finding in the eleven changed files. `task check` of the
engineering folder, `task check:pack-form` and `screen.py verify` pass.

**No further review.** The repairs narrow each rule to its cited source, and
no repair redesigns a style. So the session cuts no new review round.
