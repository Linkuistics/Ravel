# reply-checks-k82

## Goal

Build the two blocking checks of Linkuistics/Ravel#8 in the writing pack.
Build the other hook changes that the writing sitting approved too.

## Context

- The running log of `writing-decisions` and of `writing-changes`.
- The new hook form from `hook-form-adapters-k81`.
- The hook scripts of `technical-communication`.

## Done when

- The check of the question dialog runs the reader checks on the question,
  the header, the labels, the descriptions and the previews. It denies the
  call with its findings, so that the model rewrites before the human sees it.
- Above its threshold, the check at the stop blocks the stop with its findings.
- Each other approved hook change works.
- The record `documents-are-gated-replies-are-measured` matches the owner's
  decision.
- The record of intended semantics of `technical-communication` describes the
  hooks as they now behave.
- Tests cover each check, and the writing folder's checks and the root `check`
  pass.

## Notes

- Where you can, replay the evidence of issue 8 as a test. The check must deny
  the dialog with 16 option codes, and the plain rewrite must pass.
