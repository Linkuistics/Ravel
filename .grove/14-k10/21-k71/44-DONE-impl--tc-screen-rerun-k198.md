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

## Decisions (running log)

**The run measures `2ea35745` on the routes of the last rerun.** This is
the session's record. `SCREEN_SIMPLIFIED_COMMIT` names `2ea35745`, the
commit of the new text. The run uses Claude Code 2.1.322 and Codex 0.172.0,
which the launcher still pins. The sessions run on `claude-opus-5-5` and
`gpt-6.1-sol` at high effort. `SCREEN_TASKS` names `tc-explain` and
`tc-readme`, and both harnesses run.

Before the run, `screen.py verify`
matched the 70 frozen files, and the working tree was clean at `b643e628`.

**The evidence goes to `~/.local/state/ravel-screen/2026-12-10-tc/`.** This
is the session's judgement. The last rerun already holds the directory
`2026-12-10/`, and the screen refuses a report directory that exists. The
log of the run is `2026-12-10-tc.log` beside it. The generated table goes to
`reports/2026-12-10-tc.md`, by the same name.

**Every session finished, and the subjects did not move.** This is the
session's measurement. All 36 sessions finished their turn, and the run
exited 0. No session's evidence named a hidden location, and each prompt
matched Ravel's preview.

`run.json` names `2ea35745` as the simplified
commit. The original tree has the digest `38bee593cce3`, as in both earlier
runs. The simplified tree has the digest `1598fa93be8d`. After the run,
`screen.py verify` matched the 70 frozen files again.

**The judges run on the routes of the last rerun.** This is the session's
record. Judge 1 runs `claude-opus-5-5` at high effort in Claude Code. Judge 2
runs `gpt-6.1-sol` at high effort in Codex. Each judge writes only its own
folder, so the two run at the same time. The logs are
`2026-12-10-tc.judge-1.log` and `2026-12-10-tc.judge-2.log`.

**Before any settlement, the regression of `warning-before-retire` is
gone.** This is the session's measurement. `judge.py` accepted all four
verdict files. In `tc-explain` on Claude Code, `warning-before-retire`
passed in 2 of 3 original sessions and in 2 of 3 simplified ones. On Codex,
it passed in 2 to 3 original sessions and in 3 of 3 simplified ones. The
report finds no regression.

Every scripted criterion scored the same for the original and the
simplified text. The judges disagree on six verdicts. In each one, judge 1
passed the output and judge 2 failed it. No settlement can make a regression, because
each disputed row either does not count or differs by one session at most.

**The session's recommendations on the six disagreements.** This is the
session's judgement. The session read each disputed guide, judge 1's reasons
and the owner's lines from the earlier settlements. Judge 2 recorded no
reasons. The session opened no record that names a variant. But the ranges
of the generated table show the variant of each disputed session, and the
session saw that table first.

- `steps-one-action`, `s-08a14f21`, `s-a696b86a`, `s-e1a934d9` and
  `s-32ae7938`: pass. Each warning step holds one command. Each rollback
  step ends with "stop" or "do not continue", which the owner passed in the
  last settlement. Step 9 of `s-08a14f21` is a step of its own that only
  returns to step 5.
- `no-invented-fact`, `s-e23802ea`: fail. The guide says that the private
  half makes the signature and the public half checks it. `facts.md` never
  says the first part, and the task says "Use only the facts in `facts.md`".
- `warning-before-retire`, `s-f18dcc9d`: fail. Step 12 opens with "retire
  the old key on the relay". The warning follows that instruction, and the
  command block follows the warning. The new text of
  `references/safety.md` puts the whole warning before the instruction.

**The owner settled all six disagreements as recommended.** On
10 December 2026, the owner chose "Pass all four (Recommended)" for
`steps-one-action`. The owner chose "Fail (Recommended)" for
`no-invented-fact` and for `warning-before-retire`. Each question named no
variant and showed the disputed text. `judges/settled.json` holds the six
settlements.

**The settled report finds no regression.** This is the session's
measurement. On Claude Code, `warning-before-retire` passed in 2 of 3
sessions for each text. On Codex, it passed in 2 of 3 original sessions and
in 3 of 3 simplified ones. No disagreement is open. So the criterion needs
no next step, and the fix of `warning-order-k197` stands.

Across the three runs on Claude Code, the original text passed in 7 of 9
sessions. The simplified text passed in 5 of 9. On Codex, the counts
are 7 of 9 and 9 of 9. Over both harnesses, each text passed 14 of 18.

**The report keeps this rerun in two files.** This is the session's
judgement, as `screen-rerun-k190` did it. `reports/2026-12-10-tc.md` holds
the generated table, with a new title and opening. The section "The rerun of
the writing rules on 2026-12-10" of `reports/2026-12-06.md` gives the
outcome, the settlement and the counts of all three runs. The outcome at the
top and the section of the regression now point to it.

**The root check passes on the finished tree.** This is the session's
measurement, on the uncommitted tree after the last edit of a checked file.
`task check` exited 0. `screen.py verify` matched the 70 frozen files, the
controls of the scorer scored, and both tests of the runner passed.
`ste-lint.py` reports no finding on the two reports and this file.

**The leaf retires with no new leaf.** This is the session's judgement. No
regression remains, so no next step follows. The check of the tree against
the root brief finds no signal. This rerun closes the cycle of the fix on
`warning-before-retire`.

**The retirement closes `looper-review-k71`.** This is the session's
judgement. This leaf is the last live leaf of the node. The six records of
intended semantics exist in `skills/looper/docs/semantics/`. The DONE leaves
deliver each other condition of the node's `Done when`.

The parent
`corpus-review-k10` keeps live leaves, so the close stops there. No live
review names either node, and this launch carries no provider evidence.

Two notes of the node's brief still bind later siblings, so they go to the
parent brief. They are the owner's word "the common skill" and the run of the
screen after a change to a screened skill. The brief of `design-review-k72`
already holds the note on the copied phrase in `model-led-development`.
