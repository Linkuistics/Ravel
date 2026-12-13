# agreement-without-restatement-k217

## Goal

Apply the approved addition to `asking-a-person-to-decide`. A person can
agree without restating the decision. The record must distinguish the
person's words from the summary that they accepted.

## Context

- The final section of `skills/communication/docs/semantics/proposals.md`
  holds the approved text. The running log of
  `agreement-without-restatement-k216` holds the owner's reply.
- Lesson L109 in `launcher/docs/documentation-lessons.md` gives the case
  of a person who replied "I agree with your recommendation".
- Apply the corpus brief's procedure for an approved proposal. The owner
  approved the text unchanged, so this addition needs no second review.

## Done when

- In `skills/communication/plugins/communication/craft/asking-a-person-to-decide/SKILL.md`,
  add the approved paragraph verbatim after the example in "Ask for the
  person's own sentence at an agreement point".
- Update `skills/communication/docs/semantics/asking-a-person-to-decide.md`
  in the same change. For an agreement without a restatement, the session
  quotes the reply exactly, says that the person gave no restatement and
  keeps the accepted summary beside the reply.
- Check the result against the example in L109 and the case where the
  person supplies a restatement. Keep the existing rule for that case and
  the instructions on how and when to ask for the sentence.
- Keep the pinned statement and its row `restate-agreement-point-decisions`
  in `skills/communication/plugins/communication/conformance/rules.tsv`
  byte for byte. Keep the screened reference
  `skills/communication/plugins/communication/craft/writing-in-controlled-english/references/decision-requests.md`
  byte for byte too.
- The communication folder's checks and the root `check` pass.

## Notes

The decision covers only what the session records when the person agrees
without a restatement. It adds no request for another reply.
