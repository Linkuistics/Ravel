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

## Decisions (running log)

**Keep the two replies distinct.** In a rehearsal before the edit, a
fresh agent wrote "Owner’s restatement pending." It flagged the missing
sentence for follow-up. For a reply that included a sentence,
it kept the sentence beside the choice. The approved addition covers
only the first case. Keep the rule for the second and cite the owner's
approval in the sources of the record.

## Verification

Five fresh agents used each version for a release handoff. For the
reply from L109, all five with the earlier text marked the sentence
as pending. All five with the new text quoted the reply, noted the
missing restatement and kept the accepted summary beside the reply.
All ten kept the supplied sentence beside the choice in the other case.

Only the approved paragraph changed the skill. The manifest and the
screened reference match the parent byte for byte. The communication
and root checks passed with `SCREEN_SIMPLIFIED_COMMIT` at `ce51e7de`.
SHA-256 digests of all 9,747 tracked files matched across the checks.

## Close of the corpus review

The 54 skills in scope have records and all 17 cleanups have reviews.
The six sittings, snapshots, screen reports and external findings remain
available. The rule move, blocking checks, clarity kind and names are
in place. The root brief carries the notes for later questions and edits.
