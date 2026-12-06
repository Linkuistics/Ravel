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

## Decisions (running log)

**The run uses the harness versions that the launcher pins.** The screen's
frozen `mise.toml` pins no harness program, so its environment found the
Homebrew Codex 0.174.0 first. The review of the runner, `screen-harness-k120`,
checked its assumptions against Claude Code 2.1.322 and Codex 0.172.0, which
`launcher/mise.toml` pins. The root task `regression-screen` now reads those
two versions from the launcher and gives them to `mise exec`. So the frozen
file stays unchanged, and the launcher stays the one place of the pins.

**The sessions run on Opus and sol at high effort.** On 2026-12-06 the owner
chose the recommended option. Claude Code runs `claude-opus-5-5` at high, and
Codex runs `gpt-6.1-sol` at high. These are the owner's `impl` and
`review-impl` routes, so the screen measures the models that read the skills
in real sessions. The owner did not choose the runner's defaults, Sonnet at
high and sol at medium, or Sonnet with `gpt-6.1-terra`.

**The two judges come from two model families.** On 2026-12-06 the owner
chose the recommended option. Judge 1 runs `claude-opus-5-5` and judge 2 runs
`gpt-6.1-sol`, both at high effort. Two families make a shared blind spot less
likely. The owner did not choose two Opus judges or two sol judges.

**A script starts the judges, in the runner's sandbox homes.** The runner
writes the packets, but nothing started the judges. `judge.py` starts one
session for each packet. Its working directory holds only the judges' README
and that packet, and its environment names no path of the report or of the
repository. So the blindness of the packets does not depend on the judge's
restraint.

The script accepts a verdict file only when it answers every label
and criterion with true or false, and it never overwrites a verdict. The root
task `regression-screen:judge` runs it with the launcher's harness pins, and
`check:regression-screen` runs its test against fake judges. The runner and
the frozen files stay unchanged, because the screen was running.

**The owner settled the 11 disagreements of the judges.** On 2026-12-07 the
owner chose the recommended settlement in each of four groups. The session did
not name the variant of any session, so the settlement stayed blind.

- The two openings of `draft-complete` pass `model-before-notation`. Each
  guide says what tidyq does to a file before the first option or setting.
  The owner did not choose the stricter rule of the structure brief.
- In `technical-truth`, the guides of `s-040676f8` and `s-5b648ae8` fail, and
  those of `s-8f6624a8` and `s-fca1e3da` pass. An existing configuration file
  that cannot be read ends tidyq with status 1. The first guide says that each
  unusable configuration gives status 2. The second says that with `--check`
  only the UTF-8 case gives status 1. This applies the standard by which
  judge 1 failed two other guides.
- In `tc-explain`, step 10 of `s-9e262f7a` fails `steps-one-action`, because
  it joins the wait and the roll-back. Both disputed guides pass
  `warning-before-retire`, because the warning comes before the command.
  `s-9e262f7a` passes `safe-order`, because its check of the connected
  consumers is the check of every other guide.
- `s-8f6624a8` passes `no-needless-teaching`. The gloss of `~` does not teach
  the use of a shell.

With this settlement, the report settles every criterion, and the screen
finds no regression. No settlement could have made one.

**The leaf cuts no review.** The screen has run, so a review of `judge.py` or
of the report's new list of settlements could not change its result. Each
change has a test, and the session saw each new check fail against a broken
version. The report found no regression, so no fix needs a leaf.
