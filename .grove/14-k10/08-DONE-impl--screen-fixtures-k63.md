# screen-fixtures-k63

## Goal

Write the exact task texts, fixtures and binary criteria of the regression
screen. Freeze them before any cleanup of a screened skill.

## Context

- The running log of `review-method-k29`, questions 1 to 4 and 6. They fix the
  claim, the four skills, the two tasks for each skill and the scoring.
- The four screened skills, as they are at their snapshot commits:
  - `writing:technical-communication` and `writing:grove-draft`, from
    `bfe85a9e`.
  - `engineering:coding-style-python` and
    `engineering:doubt-driven-development`, from `9d1911bf`.
- The record `behavioral-acceptance-is-closed-unmet` in the writing folder.
  The earlier campaign ran 116 sessions for one skill and reached no verdict.

## Done when

- Each of the four skills has its two tasks, as the method states them:
  - The writing rules: an explanation and a numbered procedure from a fact
    sheet. Then an edit of a README whose quotation and licence notice keep
    every byte.
  - The Python style: a small module with tests in an empty project. Then a
    change to a project whose own configuration wins.
  - The doubt procedure: a change with a non-trivial decision and a planted
    defect. Then a rename across files, where no reviewer starts.
  - The draft stage: a draft from a complete structure brief, with one planted
    stale claim. Then the same task with a brief that lacks one of its three
    items, where the session stops and names that item.
- Every fixture works offline.
- Every criterion is binary. Each criterion says whether a script scores it or
  the two blind judges score it, and whether it belongs to a hold-back task.
- A script scores every criterion that it can: checker counts, linters,
  event-stream facts, hidden tests and byte comparisons.
- A manifest records a digest of every task text, fixture and criterion. The
  commit that adds it is the freeze, and later leaves change nothing it
  covers.
- The texts, fixtures and criteria live at the lowest folder that holds both
  the writing and the engineering skills. The rule of the lowest common level
  requires that place.

## Notes

- The method gave this work to "the planning leaf". `review-plan-k30` gave it
  to this leaf, and froze it earlier than the method requires, so that no
  criterion can follow the simplified text.
- `review-plan-k109` accepted that reassignment as a decomposition of the
  planning leaf's work, not a change of the method. Every property that the
  owner chose still binds this leaf: the exact texts, offline fixtures,
  binary criteria and a freeze before the first session. The owner can
  still move the work.
- Hidden tests and the expected bytes stay out of the session's sandbox.
- Write no criterion that judges a variant's wording. A criterion judges what
  the session did.

## Decisions (running log)

**The screen lives in `skills/scripts/regression-screen/`.** The lowest folder
that holds the writing and the engineering skills is `skills/`. The record
`the-product-components-are-peers` admits only `crates/` and `scripts/` there,
beside the folders of the skill sources. The launcher keeps fixtures beside
their scripts, as in `launcher/scripts/examples-fixtures`. So the screen's
texts, fixtures, criteria and scorer share one folder under `skills/scripts/`,
and the record needs no change.

**The scorer is part of the freeze.** A scripted criterion is exact only as
code. So the manifest covers the scorer and the tool pins with the texts, the
fixtures and the criteria. `screen-harness-k64` calls the scorer and changes
none of it.

**The writing checker is the snapshot's checker.** The scorer reads
`ste-lint.py` from `bfe85a9e` and refuses it unless its digest matches the
manifest. A cleanup can then change the checker without moving the
instrument. Today's checker has the same digest.

**Event facts come from the Claude Code event stream.** The scorer reads the
`stream-json` output, as `launcher/scripts/claude-code-trial.sh` does, and
counts a subagent start as a `tool_use` named `Task` or `Agent`. Only Claude
Code runs the tasks with event criteria. The writing tasks, which Codex also
runs, use file and history facts only.

**The draft tasks run in a small Grove tree without Grove's programs.** The
draft stage expects a leaf whose body names its structure brief. So the
fixture holds a root brief, a document node and a draft leaf. The task text
tells the session to read the tree directly, and to change nothing in it and
commit nothing. The three variants receive the same text.

**The scorer also prepares each working directory.** `screen.py prepare`
copies the fixture alone, so `hidden/` never reaches a session. For
`tc-readme` it makes one base commit with a fixed identity and fixed dates,
so every session starts from the same commit. The freeze then covers the
setup as well as the scoring.

**A criterion of a hold-back task is marked as such one by one.** The method
counts a criterion when it belongs to a hold-back task. Each criterion carries
`hold_back`, and the consistency check refuses a hold-back task with an
unmarked criterion.

**Controls stay outside the manifest.** `screen_test.py` scores 22 imagined
results from `selftest/`. Each scripted criterion passes in one control and
fails in another, so no criterion is a broken instrument that always passes.
The controls test the scorer and define no criterion, so a later leaf can add
one without a new freeze. The root `check` runs them with the verification of
the manifest.

**The fixture files are test data outside the writing rules.** Several break
the rules on purpose, so that a session without guidance copies the faults. A
marker in them would give the session a hint, so they carry none. The README,
the task texts and the criterion statements pass the checker.

**The screen needs no adversarial review leaf.** The brief forbids a later
leaf to change a covered file, so a review after the freeze could change
nothing. The session checked each hidden test against its task text in
session, as ordinary verification. The controls show each scripted criterion
fail.
