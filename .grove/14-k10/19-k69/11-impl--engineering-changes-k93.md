# engineering-changes-k93

## Goal

Apply the changes that the owner approved in the engineering sitting. Follow the
cleanup protocol in the corpus-review brief.

## Context

- The running log of the engineering sitting.
- `skills/engineering/docs/semantics/proposals.md` and the records beside it.

## Done when

- Each approved change is applied, in the owner's text where the owner
  changed it.
- No rejected proposal is applied.
- Each record of intended semantics describes the new text.
- Each reworded pinned statement has its new row in the conformance manifest,
  and its retired wording is in the list of removed paraphrases.
- The folder's checks and the root `check` pass.
- The application lands before `screen-run`, so the screen measures the final
  text.

## Notes

- The running log of `engineering-decisions-k92` holds every approved text,
  each beside the owner's decision. Take each text from there.
- These approved texts differ from the cleanup's proposed texts, so a review
  reads them after this task writes them:
  - The sentence in `grove-impl/SKILL.md` on a session that no Grove driver
    started (question 1).
  - The two review descriptions with "without the conversation that produced
    it" (question 2).
  - The Python item on `from __future__ import annotations` (question 4).
  - The six style descriptions without "for a repository that has not chosen
    its own", with "writing tests first" for Rust (question 5).
  - The two sentences of the session in `references/harness-spawns.md`, and
    the sentence in `SKILL.md` of `doubt-driven-development` that points to
    that file (question 6).
  - The heading and the first paragraph of the section on the session that
    runs the skill (question 7).
  - The sentence on direct and indirect effects in the description of
    `using-codebase-memory` (question 16).
- Two later tasks make the other changes that the sitting approved:
  `current-coding-styles-k155` and `codebase-memory-release-k156`. This task
  makes neither change.
- As the last act of the work, cut the review with `leaf-insert` on the next
  sibling entry. Its kind is `review-impl`, and its slug is
  `engineering-changes`. Its body names this task under `**Reviews:**`, and it
  lists the texts above as the texts to review.
