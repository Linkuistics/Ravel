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
