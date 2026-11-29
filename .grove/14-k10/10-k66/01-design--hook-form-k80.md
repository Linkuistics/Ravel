# hook-form-k80

## Goal

Design the change of the skill form that the two blocking checks of
Linkuistics/Ravel#8 need. The form gains a tool event and a way for a hook to
block. Get the owner's agreement.

## Context

- The record `a-skill-has-one-form`, whose hook contract this design reopens.
- The spec `launcher/docs/specs/skill-discovery.md`.
- The running log of `writing-decisions`, which decided the checks.
- The combined research of `harness-delivery-k6`, on what each supported
  harness can carry.

## Done when

- The design states the new event, the blocking outcome and how each supported
  harness carries them.
- It states the refusal on a route that cannot carry them, with its remedy.
- It reworks the record `a-skill-has-one-form` and the affected specs.
- The owner agreed the design and restated it in their own words, as an
  agreement point requires.
- As the last act of the work, a `review-design` leaf is cut with
  `leaf-insert` on the next sibling entry. The owner required a review of this
  change.

## Notes

- The record `documents-are-gated-replies-are-measured` belongs to the writing
  pack. `reply-checks` changes it as the writing sitting decided.
