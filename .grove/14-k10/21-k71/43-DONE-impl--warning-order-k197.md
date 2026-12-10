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

## Decisions (running log)

**The failing guides confirm two readings of the text.** This is the
session's reading of the evidence. In `s-7bc0f66a`, the warning of step 13
says that the step cannot be undone. The deletion of the private key comes
after the command, as a description of the command. In `s-cf2e3918`, the
whole warning follows the command of step 12. Two sentences of
`references/safety.md` allow these orders. The rule `state-the-risk` opens
with "After the command, say what goes wrong", and a writer can read "the
command" as the command of the step. The sentence of `command-first` on a
prompt says that a warning comes after the action that it limits, and it
names no reader.

**The fix names the whole warning and the reader of each order.** This is
the session's judgement, inside the scope of the leaf. `safety.md` states
that the whole warning, with its risk, comes before the command of the step.
It shows a step that moves the risk after its command, and the repair. The
prompt order now covers a prohibition that limits the work of another model.
The text says that a reply, a procedure and a document keep the whole
warning before the step. `state-the-risk` opens with the order of the
warning, not "the command". `procedures.md` states the position where its
rule `one-action-per-step` allows a second sentence in a step. The order for
a prompt does not change. The session decides no order for a warning on a
step inside a prompt, because that is a change of the rule.

**The example avoids the domain of the screen.** This is the session's
judgement. The screen's task rotates a signing key, so the new example drops
a database table. An example in the screen's domain would teach its fixture.

**The fix gets no adversarial review.** This is the session's judgement, by
the rule of `screen-run-k70`. The change adds one example and four sentences
of position, and it narrows the scope of one sentence. It changes no rule
and no pinned statement. The rerun of the screen measures its effect.

**The checks pass on the edited text.** This is the session's measurement,
after the last edit of each file. `ste-lint.py` reports no finding on
`references/safety.md` and `references/procedures.md`. On the record, it
reports three advisory findings, on lines that this task did not touch.
`task check` in `skills/communication` exited 0, and no row of the
conformance manifest pins the changed text.

**The new text has its own commit.** This is the session's judgement. The
root check failed only in two tests of the screen's harness. Each refuses a
run while the working tree changes a screened skill, which is the screen's
guard. So the change of the skill and of its record lands first in its own
commit, and the root check runs again on a clean tree. `screen-rerun-k190`
committed its runner change the same way.

**The root check passes on the committed text.** This is the session's
measurement, at `2ea35745` with only this task file changed. `task check`
exited 0. The screen's 22 controls passed, and every test of the harness
passed. The digests of the three changed files did not move during the
earlier run.

**The rerun of the part of `technical-communication` is the leaf
`tc-screen-rerun-k198`.** This is the session's judgement, by the leaf's
`Done when`. No live sibling follows this leaf. The check of the tree
against the root brief finds no signal. The root brief requires the screen,
and this is the second repair cycle on one criterion of a skill that every
session already uses.
