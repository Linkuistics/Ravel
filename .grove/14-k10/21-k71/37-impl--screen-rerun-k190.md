# screen-rerun-k190

## Goal

Run the regression screen again for each screened skill whose text this node
changed after `screen-run-k70`. Amend that leaf's summary report with the
results.

## Context

- `general-skill-conformance-k184` changed the text of
  `technical-communication` and `doubt-driven-development`. Its running log
  gives each change and the owner's decision to rerun the screen.
- `documents-and-figures-k186` changes the text of `grove-draft`. It adds
  the draft stage's part to this leaf, instead of cutting a second rerun.
- The frozen manifest of `screen-fixtures-k63`, the task of
  `screen-harness-k64` and the summary report of `screen-run-k70`, with its
  running log on the harness versions and the models.

## Done when

- The screen ran the parts of `technical-communication` and
  `doubt-driven-development` on their new text. It ran the draft stage's part
  too, if `documents-and-figures-k186` added it here. Each part runs the
  sessions and the judges that `screen-run-k70` ran for that skill.
- The run used the frozen manifest of `screen-fixtures-k63` and the task of
  `screen-harness-k64`, with the screen's identifiers and frozen inputs.
- The summary report of `screen-run-k70` names the commit of each new text
  that it measured, and its results for each part.
- Each regression has a next step, as `screen-run-k70` states it. Each
  disagreement of the judges goes to the owner.

## Notes

- The changes of `general-skill-conformance-k184` change no rule. In
  `technical-communication`, each bare name of a reference file gained the
  prefix `references/`. In `doubt-driven-development`, two sentences name
  Grove's procedures in words instead of by path, and the provenance link
  lost its code span. The screen still measures the final text, as questions
  5 and 9 of `review-method-k29` require.
- The notes of `looper-changes-k101` on the screen bind this run. The
  original and simplified variants of the draft stage hold one Grove spine,
  pinned by commit, and the report names that commit. The run maps the
  renamed folder explicitly: `packs/writing` became `skills/communication`,
  and `packs/engineering` became `skills/engineering`. It supplies the
  general skills that the draft stage loads when the run happens.
- The screen spends subscription usage, and the owner's sign-in must be live.
  If it is not, ask the owner, and keep this leaf live.
