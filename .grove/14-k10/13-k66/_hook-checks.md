# hook-checks-k66 — brief

## Goal

Change the skill form so that a skill's hook can act on a tool event and can
block. Then build the two blocking checks of Linkuistics/Ravel#8 in the
writing pack.

## Done when

- The owner agreed the design of the form change, after its adversarial
  review.
- The form change works on every supported harness route that carries the
  hooks. The tests run at the command-line seam, and the specs, the book and
  the record `a-skill-has-one-form` match it.
- The check of the question dialog denies a question with its findings before
  the human sees it.
- The check at the stop blocks the stop above its threshold, with its
  findings, and the model then sends a plain correction.
- The record `documents-and-questions-are-gated-replies-are-measured-and-sent-back` matches what the
  owner decided in the writing sitting.
- The other hook changes that the writing sitting approved work.

## Decomposition

1. `hook-form` (`design`) designs the tool event and the blocking outcome. It
   gets the owner's agreement in its exchange.
2. `hook-form-adapters` (`impl`) implements the form change in the launcher and
   its adapters.
3. `reply-checks` (`impl`) builds the two checks and the other approved hook
   changes in the writing pack.

These leaves share the hook contract, the adapters and the writing sitting's
decisions, which the folder reviews do not need.

## Pointers

- The record `a-skill-has-one-form` in `launcher/docs/adr/`. This node reopens
  its hook contract.
- The spec `launcher/docs/specs/skill-discovery.md`.
- The record `documents-and-questions-are-gated-replies-are-measured-and-sent-back` in the writing folder.
- The section "Hooks" of Linkuistics/Ravel#8.
- The running log of the writing sitting, `writing-decisions`.

## Notes

- Full skill support needs a harness route that carries every hook of the
  applied skills. A hook that needs the new event refuses on a route that
  cannot carry it.
- A score for every text of a turn, and a gate on replies, both break the
  series of the reply log. The owner answered a question that named that cost.
