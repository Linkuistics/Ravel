# sentence-in-plain-message-k207

## Goal

Make `asking-a-person-to-decide` say how a session asks at an agreement
point. The session asks for the choice and the person's own sentence in one
plain message. Follow the cleanup protocol in the corpus-review brief.

## Context

- The running log of `design-decisions-k106`: its entries on the second side
  question, and the owner's answer to the summary of 12 December 2026.
- Lessons L144 and L150 of `launcher/docs/documentation-lessons.md`. In two
  sittings, a dialog with fixed options returned only the chosen option. A
  plain message brought the choice and the sentence in one reply.
- The section "Ask for the person's own sentence at an agreement point" of
  `skills/communication/plugins/communication/craft/asking-a-person-to-decide/SKILL.md`.

## Done when

- That section tells a session to ask for the choice and the sentence in one
  plain message. It also gives the reason: a dialog with fixed options
  returns only the chosen option.
- The pinned statement of that section, the row
  `restate-agreement-point-decisions` of the folder's conformance manifest,
  keeps its wording.
- The record of intended semantics,
  `skills/communication/docs/semantics/asking-a-person-to-decide.md`,
  describes the new text.
- The folder's checks and the root `check` pass.
- As the last act of the work, a `review-impl` with the slug
  `sentence-in-plain-message` is cut with `leaf-add` in this node. This task
  words the new text, and no rewrite wrote it, so it needs that review.

## Notes

- The owner chose this task over an issue on Linkuistics/Ravel.
- The reference `decision-requests.md` of `writing-in-controlled-english` says what
  the skill says today. It stays as it is. That skill is one of the four
  screened skills, so a change to it would rerun its part of the screen.
- A plain message makes the sentence possible, and it does not guarantee it.
  In `design-decisions-k106`, the last plain message brought the choice
  alone. By that session's reading, the owner's earlier reply already stated
  the intent.
