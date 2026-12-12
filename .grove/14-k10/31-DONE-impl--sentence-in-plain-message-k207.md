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

## Decisions (running log)

**The checklist and the full rule both name the plain message.** The owner
chose this change in the second side question of `design-decisions-k106`.
The checklist can guide a session on its own. In a rehearsal with the
original skill, a session chose a dialog for the approval of a spec.
The session gave this reason.

> The skill requires the same message to ask for both the decision and the
> person’s own sentence. The dialog can do both.

The rule governs the request. It cannot guarantee a sentence in the reply.
The session can still discuss the options before it asks for a decision.

**The review belongs beside this task.** The root brief requires an
independent review of each cleanup. This wording needs the same review and
the same context as the other changes in the corpus review.

**Evidence from the rehearsals.** Five sessions each drafted one request
with the original skill. Three chose a dialog that let the person add a
note. Five fresh sessions tried the same cases with the revised skill.
Each used one plain message to ask for both parts. The drafts tell us
nothing about how a person would reply.

**Checks.** The communication folder and the root passed. The first root
run stopped when a launcher test found no process IDs after a timeout.
That test passed alone and in both runs with `NEXTEST_TEST_THREADS=6`.
The second run stopped because the regression runner used the parent of
the jj working copy for a shared skill. The final run set `SCREEN_SIMPLIFIED_COMMIT`
to the jj working copy's commit ID, as in `skill-renames-k179`.

The SHA-256 digests of the files in `jj file list` matched before and
after the checks. The pinned statement, manifest and screened writing
reference matched the parent byte for byte.
