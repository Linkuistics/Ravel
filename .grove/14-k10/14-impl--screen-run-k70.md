# screen-run-k70

## Goal

Run the regression screen on the final text of the four screened skills. Have
the two judges score it, and put its summary report in the repository.

## Context

- The task of `screen-harness-k64` and the frozen manifest of
  `screen-fixtures-k63`.
- The running log of `review-method-k29`, questions 1, 4 and 6.
- The sittings and applications of the writing and engineering folders. The
  simplified variant is the text that they left.

## Done when

- The screen ran: Claude Code for all four skills and Codex for the writing
  rules, at three sessions for each variant. That is 90 sessions, plus about
  10 judge sessions.
- Two model judges scored the criteria that no script scores, separately and
  blind.
- The summary report is in the repository. It gives the counts, the counted
  criteria, the regressions, the judges' disagreements and the limitations.
  The raw transcripts stay outside the repository.
- The report labels the model that stood in for a reader, where it applies.
- Each disagreement of the judges goes to the owner, who settles it.
- Each regression has a next step. A regression of wording gets an `impl`
  leaf that edits the text again. A regression that needs a change of policy
  gets a `requirements` leaf with the owner. Insert each before the next live
  sibling entry.

## Notes

- The screen spends subscription usage, and the owner's sign-in must be live.
  If it is not, ask the owner, and keep this leaf live.
- A fix for a regression gets a new adversarial review only when the fix is
  substantial.
- The report names the commit of each screened text that it measured. The
  rule move of `looper-review` can put a rule into a screened skill after
  this leaf. `looper-changes` then cuts a run of that skill's part of the
  screen, and that run amends the report.
