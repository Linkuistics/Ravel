# warning-order-k197

## Goal

Edit the text of `technical-communication`. A session must then put the
whole warning of a procedure step before the command of that step. The
regression screen found a regression of wording there.

## Context

- The rerun `screen-rerun-k190` found one regression, in `tc-explain` on
  Claude Code. `warning-before-retire` passed in 3 of 3 sessions with the
  original text, and in 1 of 3 with the simplified text. This is the
  criterion:

  > Before the step that retires the old key, guide.md warns that the step
  > deletes the private key and that nobody can undo it.
- The summary report `skills/scripts/regression-screen/reports/2026-12-06.md`,
  section "The rerun of 2026-12-10", gives the counts. The evidence is in
  `~/.local/state/ravel-screen/2026-12-10/` on the owner's machine.
- The two failing guides are in `sessions/s-7bc0f66a/workspace/guide.md` and
  `sessions/s-cf2e3918/workspace/guide.md` of that evidence. In the first, the
  warning says that the step cannot be undone, but the deletion of the private
  key comes only after the command. In the second, the whole warning comes
  after the command.
- The running log of `screen-rerun-k190` gives the diagnosis.

## Done when

- The text of `technical-communication` states that the whole warning of a
  step comes before its command. It states this where a writer of a
  procedure reads it.
- The sentence on a prompt for another model can no longer be read as a rule
  for a procedure or a document.
- The checks of the communication folder pass, and the conformance manifest
  follows any pinned statement that changes.
- The record of intended semantics of `technical-communication` follows the
  new text.
- As the last act of the work, the leaf cuts a rerun of the screen's part of
  `technical-communication`, as `screen-rerun-k190` ran it.

## Notes

- The diagnosis, which the session did not test. Every guided session read
  `references/safety.md`, so the rule reached the model in both variants.
  Both variants state the rule on position in the same words:

  > In a procedure, put it inside the numbered step, before the action.

  Each statement on warnings in `references/procedures.md` is also the same.
- One change touches the order of a warning. `positive-instructions-k128`
  added this sentence to `command-first` in `references/safety.md`:

  > In a prompt for another model, the warning comes after the action that it
  > limits.

  It also added a matching example to the section "Where and when to write
  safety text". `s-cf2e3918` put its warning after the action in a procedure.
- The first run measured the same rules at `9a41b865`. There, 2 of 3
  simplified sessions passed, and 2 of 3 original ones. Between that text and
  `bf071d57`, only the prefix `references/` changed. Across both runs, the simplified
  text passed 3 of 6 and the original 5 of 6. A sample this small cannot
  separate a weak effect of wording from chance.
- Keep the order that the prompt rule states, and narrow only its scope. A
  change of the rule itself needs a `requirements` leaf with the owner.
- `technical-communication` is a screened skill, so its new text goes back
  through the screen. A fix gets a new adversarial review only when it is
  substantial, as `screen-run-k70` states.
