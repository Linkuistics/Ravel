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
