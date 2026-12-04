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

## Decisions (running log)

**The evidence for the design.** This is the session's research, not a
decision. Three helpers read the pinned harness versions on 4 December 2026.
They read Codex at `rust-v0.172.0` and Gemini CLI at `v0.71.1` from source,
and Claude Code 2.1.322 from its documentation and its installed bundle. No
helper made a model call. The findings:

- Each harness has one tool that asks the human a structured question:
  `AskUserQuestion`, `request_user_input` and `ask_user`. Its pre-tool hook
  fires before the dialog, and a denial with a reason reaches the model as the
  failed result of the tool. No dialog appears. The denial holds in every
  permission or approval mode.
- Codex offers its question tool only in Plan mode by default. Claude Code and
  Codex give no delegate the question tool. A Gemini CLI delegate can receive
  it, and its hook payload does not mark the delegate.
- Each harness can block the end of a turn with a reason, which reaches the
  model as a new user message. The text on screen stays. Claude Code allows
  eight blocks in a row, Codex has no limit, and Gemini CLI stops at its bound
  of 100 turns.
- After a block, `stop_hook_active` stays true for the rest of the turn on
  Claude Code and Codex. On Gemini CLI it can read false when the retry calls
  tools.
- Only the transcript holds every text of a turn on each harness. Codex
  flushes it before the stop hook. Claude Code documents that it can lag at
  the stop. Gemini CLI removes HTML comments from each text there.

**The session's calls before the questions.** These are the session's
judgement, not the owner's decisions. The session told the owner each of them
before question 1.

- A handler that fails, times out or writes other output blocks nothing.
- Any `run` handler of a blocking event can block. The metadata gains no key
  for it, and inspection marks such handlers.
- Ravel sets no limit on question rewrites, because each rewrite is a new call
  of the model.

**Question 1: the shape of the tool event.** On 5 December 2026 the owner
chose "An event for questions (Recommended)". The question put two options:
an event for that one situation, and one event before any tool with a filter
of tool kinds.

- The form gains the event `question`. It runs before the harness shows a
  question dialog. Its handler receives the questions in one shape on every
  harness.
- A later need, such as a check before a write, adds its own event. The record
  `a-skill-has-one-form` already names that path.
- The question named the cost. Each later tool situation needs a new event.

**Question 2: where the limit of one block lives.** On 5 December 2026 the
owner chose "Ravel allows one block (Recommended)". The question put two
options: a limit in Ravel for every skill, and a guard in each skill.

- Ravel tells each handler of `reply` whether the turn already had a block.
  It ignores a second block in that turn.
- No skill can loop on any harness, and the writing hook needs no guard.
- The question named the cost. No skill can ask for a second correction in
  one turn.

**The agreement point: the whole design.** On 5 December 2026 the owner
agreed the design as the session summarised it, and answered "yes". The
design covers these parts:

- The event `question`, with the questions in one shape.
- A block by a `run` handler of `question` or `reply`, with one message for
  the model.
- Ravel's limit of one block of `reply` in each turn, and `afterBlock` for each
  handler.
- `texts`, read from the transcript of each harness.
- A handler that fails blocks nothing.
- Claude Code, Codex and Gemini CLI carry both blocks, and a command route
  refuses them. The gaps of each harness are in the spec.

The session named three open points for the real trials. Does `AfterAgent`
fire in a real Gemini CLI run? Does the Claude Code transcript hold every text
at `Stop`? What does each terminal show after a denied question? The owner's
restatement, in the owner's words:

> questions get checked before I see them, replies corrected once
