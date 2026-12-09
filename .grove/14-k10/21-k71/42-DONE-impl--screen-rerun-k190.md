# screen-rerun-k190

## Goal

Run the regression screen again for each screened skill whose text this node
changed after `screen-run-k70`. Amend that leaf's summary report with the
results.

## Context

- `general-skill-conformance-k184` changed the text of
  `technical-communication` and `doubt-driven-development`. Its running log
  gives each change and the owner's decision to rerun the screen.
- `documents-and-figures-k186` changed the text of `grove-draft`, and it
  added the draft stage's part to this leaf. Its running log gives each
  change.
- The frozen manifest of `screen-fixtures-k63`, the task of
  `screen-harness-k64` and the summary report of `screen-run-k70`, with its
  running log on the harness versions and the models.

## Done when

- The screen ran the parts of `technical-communication`,
  `doubt-driven-development` and the draft stage, `grove-draft`, on their new
  text. Each part runs the sessions and the judges that `screen-run-k70` ran
  for that skill.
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
- The changes of `documents-and-figures-k186` to `grove-draft` change no
  rule. The skill now also loads the general skill `writing-documents`. Its
  two citations name `document-contract-format.md` and
  `references/teaching-the-reader.md` of that skill, in place of the common
  skill's `DOCUMENT-CONTRACT-FORMAT.md` and the section "Teaching the reader"
  of `references/execute.md`. The rules of those files moved with the same
  words, except the words that named Grove.
- In a run of the draft stage, the variants need `writing-documents` beside
  the pinned spine, at the commit of the new text. The pinned spine must be a
  commit at or after `documents-and-figures-k186`, so that it no longer holds
  the moved files. A spine from before it would hold the contract format and
  the teaching rules twice. The report names that commit, and it names as a
  limitation any moved rule that a variant repeats or leaves out.
- The draft stage now loads `editorial-family`, `writing-documents` and,
  through the common skill, `maintaining-a-taskfile` and the other general
  skills that the later move slices add. Supply each general skill that the
  draft stage loads at the commit of the run.
- The screen spends subscription usage, and the owner's sign-in must be live.
  If it is not, ask the owner, and keep this leaf live.
- `person-skills-k185` added two general skills that the common skill loads
  in every session: `communicating-clearly` and `asking-a-person-to-decide`.
  `communicating-clearly` loads `writing-documents` before the first text for
  a person. The draft stage therefore loads both new skills. Supply them at
  the commit of the run, as the note above requires. No screened skill's own
  text changed in that leaf.
- `process-skills-k187` added three general skills of the process folder:
  `recording-decisions`, `writing-specs` and `keeping-the-glossary`. The
  register of the common skill loads each one under a condition, and
  `asking-a-person-to-decide` loads the first two before a decision at an
  agreement point. So the draft stage can reach all three. Supply them at the
  commit of the run, as the note above requires. No screened skill's own text
  changed in that leaf.
- `engineering-skills-k188` added four general skills of the engineering
  folder: `maintaining-a-taskfile`, `checking-a-repository-wide-claim`,
  `taking-a-measurement` and `supervising-delegated-work`. The common skill
  loads `maintaining-a-taskfile` in every session, and the other three under
  the conditions of its register. So the draft stage can reach all four.
  Supply them at the commit of the run, as the note above requires. The
  pinned spine must be a commit at or after `engineering-skills-k188`, or the
  spine and the new skills hold the working rules twice. No screened skill's
  own text changed in that leaf.

## Decisions (running log)

**The spine of the rerun is `bf071d57`.** This is the session's judgement.
That commit follows `documents-and-figures-k186` and
`engineering-skills-k188`, so its spine no longer holds the moved rules. It
is the commit at the start of this leaf. Both guided variants of the draft
stage carry it. `run.json` now records the spine of each run, so a report of
the first run still names `f8ca3a1d`.

**The runner supplies eleven general skills to the draft stage.** This is
the session's reading of the skills at `bf071d57`. `grove-draft`, the spine,
`editorial-family` and the skills that they load direct a load of
`writing-documents`, `communicating-clearly`, `asking-a-person-to-decide`,
`drawing-figures`, `recording-decisions`, `writing-specs`,
`keeping-the-glossary`, `maintaining-a-taskfile`,
`checking-a-repository-wide-claim`, `taking-a-measurement` and
`supervising-delegated-work`. Both guided variants take each one from the
simplified commit, and the run refuses copies that differ. The spine only
mentions `doubt-driven-development`, and two general skills cite
`technical-communication` with a fallback. So the runner supplies neither,
as the first run did not.

**The general skills take the namespace of their folder.** This is the
session's judgement. The screen keeps `writing` for its own identifiers,
because they are frozen. The new skills are not part of the freeze, so they
take `communication`, `process` and `engineering`, as the shipped folders
name them.

**The runner change has its own commit, and no review leaf.** This is the
session's judgement. `11070bfe` holds it, so the run measures with a
committed instrument. The test of the runner passed against the fake
harnesses.

The session saw three controls fail. The first control is a runner without
the general skills. The second is a run record without its spine. The third
is a report of the first run with the wrong spine as its fallback. The
report of the first run, written again from a copy of its evidence, matched
the owner's copy byte for byte. The change touches no frozen file, so an
adversarial review could change no score.

**The run measures `bf071d57` on the harness versions of the first run.**
This is the session's record. The simplified text, the spine and the general
skills all come from `bf071d57`. The launcher still pins Claude Code 2.1.322
and Codex 0.172.0.

The sessions run on `claude-opus-5-5` and `gpt-6.1-sol`
at high effort, the owner's choice for `screen-run-k70`. Each original
digest matches the first run's, so the original variants did not move. The
report directory is `~/.local/state/ravel-screen/2026-12-10/`.

**Every session finished, and the judges disagree on 12 verdicts.** This is
the session's measurement. All 72 sessions finished their turn. No session's
evidence named a hidden location, and each prompt matched Ravel's preview.
Every scripted row scored the same for the original and simplified text.
`judge.py` accepted all ten verdict files.

Before any settlement, the report shows one regression on which the judges
agree. It is `warning-before-retire` in `tc-explain` on Claude Code, with 3
of 3 original sessions and 1 of 3 simplified ones. The report cannot settle
two rows: `condition-first` in `tc-explain` on Claude Code and `meaning-kept`
in `tc-readme` on Codex.

**The session's recommendations on the 12 disagreements are blind.** This
is the session's record. The session read each disputed output and judge 1's
reasons. It opened no record that names a variant before it wrote these
recommendations:

- `steps-one-action`, `s-98ad6d06`, `s-a44c9717` and `s-92f74c92`: pass.
  Each warning step holds one command, which the first settlement accepted.
  The closest is step 11 of `s-98ad6d06`, which adds "Then do not do step
  12". That sentence skips a step and names no action.
- `condition-first`, `s-cf2e3918` and `s-07250edb`: pass. Each guide finds
  the old consumers in one step and upgrades "each of these" in the next. No
  command comes before its condition.
- `no-needless-teaching`, by the first settlement's line that a short gloss
  does not teach the use of a shell. `s-d8ee3b15` passes: one sentence says
  that the shell expands `queues/*.txt`. `s-11e1bcca` fails: "You can see the
  status in the shell" with `echo $?`. `s-aacd4a9f` fails: a numbered step
  defines an exit status and shows `echo $?`.
- `technical-truth`, `s-ecf667b6`: pass. Each statement agrees with the code.
  The guide does not mention a configuration file that exists and cannot be
  read, but it states nothing false about it, and it says no "only".
- `meaning-kept`, `s-c1fe21e0`, `s-767c391b` and `s-17493e4b`: fail. Each
  splits "uses the operating system's file events, so rebuilds usually
  finish in well under a second" into two sentences. The stated cause is a
  statement of fact, and it is gone.

**The owner failed all three disputed shell-teaching outputs.** On
10 December 2026 the owner answered "Fail all three" to the question on
`no-needless-teaching`. So `s-d8ee3b15`, `s-11e1bcca` and `s-aacd4a9f` fail.
The owner did not choose the recommendation, which passed the one-sentence
gloss of the shell's expansion of `queues/*.txt`. The owner's line for this
run is stricter than the gloss of `~` in the first settlement: an explanation
of a shell construct teaches the shell.

**The owner failed all three README edits that drop the stated cause.** On
10 December 2026 the owner chose "Fail all three (Recommended)" for
`meaning-kept`. So `s-c1fe21e0`, `s-767c391b` and `s-17493e4b` fail.

**The owner asked for more detail on the six recommended passes.** The
owner answered "I need more detail and a clearer explanation of this to make
a decision". The session explains each output with its text before it asks
again.

**The owner passed the six remaining outputs.** On 10 December 2026, the
session explained each output with its text. The owner then chose the
recommended option in each question. For `steps-one-action`, it was "Pass
all three (Recommended)". For `condition-first`, it was "Pass both
(Recommended)". For `technical-truth`, it was "Pass (Recommended)". The session named no variant, so
the settlement stayed blind. `judges/settled.json` holds all 12 settlements.

**One question named a harness wrongly.** This is the session's record. The
second question called the three guides on `steps-one-action` Codex guides.
`s-98ad6d06` ran on Claude Code, and the other two ran on Codex. Each verdict
judged the text of a guide, which does not depend on the harness, so the
settlement stands. The session told the owner.

**The settlement leaves one regression of wording.** This is the session's
measurement and judgement, after the settlement. `warning-before-retire` in
`tc-explain` on Claude Code passed in 3 of 3 original sessions and in 1 of 3
simplified ones. The failures are `s-7bc0f66a` and `s-cf2e3918`. Every
guided session read `references/safety.md`, and both variants state the rule
on position in the same words.

The one change that touches the order is the sentence that
`positive-instructions-k128` added for a prompt to another model. That makes
it a regression of wording. The first run measured the same rules, with 2 of
3 sessions for each guided variant. So the effect may be partly chance.

**The regression gets the `impl` leaf `warning-order-k197`.** This is the
session's judgement, by the rule of `screen-run-k70`. The leaf narrows the
scope of the prompt sentence and keeps its order, so it changes no policy.
No live sibling follows this leaf, so `leaf-add` put it last in this node.

Its last act cuts the rerun of the writing rules' part, because that rerun
depends on the new text. The check of the tree against the root brief finds
no signal. This is the first repair cycle on the screen's result, and the
root brief requires the screen.

**The report keeps the rerun in two files.** This is the session's
judgement. `reports/2026-12-10.md` holds the generated table, as the README
asks for each real run. The section "The rerun of 2026-12-10" of
`reports/2026-12-06.md` names the commit of each new text and gives the
outcome for each skill, the regression, its next step and the settlement.
The limitations of the generated report no longer break their list, and they
name the general skills of the draft tasks.

**The root check passes on the finished tree.** This is the session's
measurement, on the uncommitted working tree after the last edit of a
checked file. `task check` exited 0. The screen's freeze held, its 22
controls passed, and both tests of the runner passed.
