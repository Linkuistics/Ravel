# screen-harness-k64

## Goal

Build the opt-in task that runs the regression screen and scores it, and test
it against fake harnesses.

## Context

- The running log of `review-method-k29`, questions 3, 4 and 6.
- The frozen manifest of `screen-fixtures-k63`.
- The trial tasks of the launcher, such as `harness:trial:claude` and
  `harness:trial:codex`, and their scripts. They show the seam of real harness
  trials.
- The root brief's test seams.

## Done when

- One opt-in Taskfile task runs the screen. It starts each session in a
  sandbox home with the owner's sign-in, and it writes its raw transcripts and
  report outside the repository.
- It runs three variants: original, simplified and no guidance. Each variant
  is one skill selection, and Ravel's preview records its exact text.
- It builds the original variant from the snapshot commits `bfe85a9e` and
  `9d1911bf`.
- The task, the fixture, the model and the effort stay identical across the
  variants.
- The draft stage's original and simplified variants carry the Grove spine
  unchanged. The no-guidance variant gets no skill, and the report names that
  difference.
- It runs Claude Code for all four skills and Codex for the writing rules, at
  three sessions for each variant.
- It scores the scripted criteria. It prepares the other criteria for two
  model judges, with shuffled outputs and hidden variant labels.
- Its summary report applies the method's rule. A criterion counts when the
  original beat no guidance by at least two sessions, or when it belongs to a
  hold-back task. A regression is a counted criterion where the simplified
  text scored at least two sessions below the original.
- The report states its limitations. No provider proves what reached the
  model, and a small sample catches only large regressions.
- A test of the task runs against fake harnesses at the command-line seam, and
  the root `check` runs that test.
- The task verifies the frozen manifest before the first session, and it
  refuses a changed fixture.

## Notes

- Every tool comes from mise.
- This leaf runs no real session.

## Decisions (running log)

**The original variant is the snapshot text in Ravel's skill form.** Ravel
reads the snapshot directories of four skills as they are. The writing rules
at `bfe85a9e` still carry the plugin form of each harness, so Ravel cannot run
their hooks. Their original variant takes the snapshot directory and removes
the four plugin parts. It then takes three files from `f854ecfe`, the commit
of the pack form. They are the front matter of `SKILL.md`, `scripts/tc-hook`
and `scripts/tc_hook.py`.

The build refuses a result where the body of `SKILL.md` or any other file
differs from the snapshot. The hook reads its text from `always-on/`, which is
the snapshot's text.

**The Grove spine comes from `f8ca3a1d` in both guided variants.** That
commit put Grove's core skills into `skills/looper`, before any review. The
rule move of `looper-review` can change the spine later, and the pin keeps
the spine the same in the original and simplified variants.
`writing:editorial-family` follows its variant, because it belongs to the
writing folder that the cleanup changes.

**Each variant applies the screened skill, and makes the draft stage's two
dependencies available.** The task texts do not name a skill, so only an applied skill
reaches the session. `writing:grove-draft` loads the spine and
`writing:editorial-family` by name, so they are available skills, as when
Grove starts a session.

**Each session gets a fresh sandbox home with an opaque name.** A Claude Code
home keeps history and memory, so one home for every session could carry one
session into the next. The working directory, the run directory and the
sandbox carry a random name, not the task or the variant. The runner copies
Ravel into the sandbox, because each hook command names Ravel's binary by its
path, and the development build lives in this repository.

**The environment of a session holds no path of the repository or of the
report.** The runner removes every variable whose value holds one of them,
and each `PATH` entry inside the repository. It also removes the variables of
an outer Ravel, Grove or dispatch session. It refuses the same inherited
names as `launcher/scripts/harness-sandbox.sh`.

**The runner is Python, and it reuses the launcher's Codex client.** The
scoring, the shuffling for the judges and the report need data structures,
and `screen.py` is Python. The sandbox library is a sourced shell file that
sets shell variables, so the runner implements its contract again, after
`docs/specs/configuration-evaluation.md`. The Codex client of the launcher
speaks the app-server protocol and carries the hooks, so the runner runs it.
The root task passes its path and the path of Ravel's build, as
`check:pack-form` does.

**Each harness can write and run commands without a question.** Claude Code
runs in print mode with `acceptEdits` and an allowed list that includes
`Bash`. Codex runs with `approval_policy="never"` and
`sandbox_mode="danger-full-access"`, so that the commit of `tc-readme`
works on both harnesses. The sandbox home isolates the configuration and the
sign-in, not the file system.

**Each judge gets one packet for each task, with its own order and its own
labels.** The method's ten judge sessions fit five tasks and two judges.
Separate orders keep the order from affecting both judges in one way. The key
from label to session lives apart from the packets.

**A disputed or missing verdict gives a range.** The report counts each
variant with an unknown verdict as a failure and as a pass. A criterion is
counted, or a regression, only when both ends agree. Otherwise the report
marks it unsettled. The owner settles a disagreement in `judges/settled.json`.

**An incomplete session leaves the counts.** A session whose harness did not
finish its turn has no result to compare. The report lists it, and the count
of its variant has fewer sessions.
