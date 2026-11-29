# clarity-reviewer-k118

**Reviews:** clarity-reviewer-k62

## Goal

Challenge the shared instructions of the clarity reviewer before the first
cleanup uses them. Every review of a skill cleanup in this node gives these
instructions to a fresh subagent. A defect in them therefore reaches each of
the 29 reviews.

## Context

- The artifact: `skills/writing/docs/clarity-reviewer.md`, in the commit of
  `clarity-reviewer-k62`.
- Its contract: the `Done when` of `clarity-reviewer-k62`, and the running log
  of `review-method-k29`. Questions 7 and 8 and the entry "The clarity
  reviewer carries every lesson learnt" apply. The cleanup protocol in
  `_corpus-review.md` states how a review uses the subagent.
- The sources that the instructions draw on:
  - The record of lessons, `launcher/docs/documentation-lessons.md`.
  - Linkuistics/Ravel#8, with its findings and its reader checks.
  - Grove's teaching rules and exchange rules, in
    `skills/looper/plugins/looper/skills/grove/references/execute.md`.
  - Grove's house style, `references/house-style.md` beside it.
  - The writing rules, `skills/writing/plugins/writing/craft/technical-communication/`.
  - The procedure of a reader checkpoint,
    `skills/requirements/plugins/requirements/skills/grove-requirements/reader-test.md`.

## Done when

- The review reports its findings, and it changes no file.
- Each finding names the passage of the instructions, or the source, that it
  concerns.

## Notes

The review answers two doubts.

1. **Does a subagent that follows the instructions catch the failures that
   issue 8 records?** One example is a coded reference in a question. Others
   are a term that the decision does not need, and a code in a diagram box.
   A charter that forces codes on a person is a further example.
2. **Does such a subagent pass a text that a person reads easily?** A reviewer
   that marks too much costs each review time, and it hides the real findings.

Read the instructions as the subagent receives them, with no other file.
Compare each check with its sources. Look for a lesson that applies to a
skill but has no check.

One way to test the doubts is a trial read. Give the
instructions to a fresh subagent with a short passage that you write. Write
one passage with a planted failure from issue 8, and one plain passage.
Judge the instructions, not the subagent's prose.

The integration, if the review cuts one, owns each correction.
