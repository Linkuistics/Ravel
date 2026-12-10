# tc-screen-rerun-k198

## Goal

Run the regression screen again for the part of `technical-communication`,
on the text that `warning-order-k197` changed. Amend the summary report of
`screen-run-k70` with the result.

## Context

- `warning-order-k197` changed `references/safety.md` and
  `references/procedures.md` of `technical-communication`. Its running log
  gives the diagnosis and each change. Commit `2ea35745` holds the new text.
- The regression was `warning-before-retire` in `tc-explain` on Claude Code.
  It passed in 3 of 3 original sessions and in 1 of 3 simplified ones in the
  rerun of 2026-12-10.
- The frozen manifest of `screen-fixtures-k63`, the task of
  `screen-harness-k64` and the summary report
  `skills/scripts/regression-screen/reports/2026-12-06.md`. Its section "The
  rerun of 2026-12-10" and the running log of `screen-rerun-k190` show how
  the last rerun ran.

## Done when

- The screen ran the part of `technical-communication`, `tc-explain` and
  `tc-readme`, on both harnesses, with the sessions and the judges that
  `screen-rerun-k190` ran for that skill.
- The run used the frozen manifest and the screen's task, with the screen's
  identifiers and frozen inputs.
- The summary report names the commit of the new text and gives the result
  for each criterion of the part. It says whether the regression of
  `warning-before-retire` remains.
- Each regression has a next step, as `screen-run-k70` states it. Each
  disagreement of the judges goes to the owner.

## Notes

- The simplified commit must be `2ea35745` or a later one. The screen refuses a working tree that changes a screened skill.
- The new example in `references/safety.md` drops a database table. It
  avoids the screen's domain, so it does not teach the fixture.
- Three sessions per variant cannot separate a weak effect of wording from
  chance. Across the two earlier runs, the simplified text passed 3 of 6 and
  the original text 5 of 6. Report the counts of all runs beside each other.
- The screen spends subscription usage, and the owner's sign-in must be live.
  If it is not, ask the owner, and keep this leaf live.
