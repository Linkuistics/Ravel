# reply-checks-k137

**Reviews:** `reply-checks-k82`

## Goal

Try to break the hooks that the leaf `reply-checks-k82` built in the writing
pack. Judge the three axes of the corpus review: clear for a person, effective
for the model and good for the skill's purpose.

## Context

- **The artifact.** The commit of `reply-checks-k82`, against its parent
  `cae056d1`. It changes these files:
  - `skills/writing/plugins/writing/craft/technical-communication/scripts/ste-lint.py`:
    the section "the reader checks of the hooks", the log of version 2 and
    the self-test `_selftest_hooks`.
  - `skills/writing/plugins/writing/craft/technical-communication/scripts/tc_hook.py`.
  - The front matter and the sections "The always-on layers" and "The
    checker" of the skill's `SKILL.md`.
  - `skills/scripts/pack-form.py`, the root task `check:pack-form`.
  - The record
    `skills/writing/docs/adr/documents-and-questions-are-gated-replies-are-measured-and-sent-back.md`.
  - The spec `skills/writing/docs/specs/technical-communication.md`, the user
    guide, the record of intended semantics and the design views.
- **The contract.** The owner's decisions in the running log of
  `writing-decisions-k78`: questions 7, 8, 9, 10 (the messages), 12 and 27.
  The hook form in `launcher/docs/specs/skill-discovery.md`, sections
  "Hooks", "Blocks", "The question event" and "The texts of a turn".
- **The record of intended semantics** in
  `skills/writing/docs/semantics/technical-communication.md`, section "The
  hooks", and the list "What the agent must do".
- Read the shared instructions of the clarity reviewer in
  `skills/writing/docs/clarity-reviewer.md` before the read for a person.

## Done when

- Each finding names its file and line, the decision or the passage of the
  contract that it breaks, and a concrete input that shows it.
- The report labels axis 1 as judged by a model that reads for a person, by
  lesson L41.
- The review cuts an integration step only if it has findings worth acting
  on, as `references/integrate-review.md` directs.

## Notes

The specific doubts:

- **What the question check counts.** Does it count each task handle and
  option code that the owner meant, and nothing else? Look at the masking of
  code spans, link targets and quotations. Look at previews, and at names of
  the same shape as an option code.
- **The count at the stop.** Does the count match question 9 on texts across a
  tool call, on a repeated code span, on an exempt text, and after a block?
  Does the fallback to the reply alone change what counts?
- **The reader of diagram labels.** Find D2 or Mermaid sources whose box or
  arrow text it misses. Find sources whose keys, attributes or comments it
  reports as text. The owner's words were "diagrams I read stay plain".
- **The messages.** Does each message say what to write instead, by question
  10? Can the model act on it at once? A model could put a code in code font
  instead of plain words. Does the message invite that?
- **The log of version 2.** Can an analysis follow the series of version 1
  through the marked records? Do `seq`, `since_start`, `last` and
  `after_block` hold for a turn with texts that have no prose words?
- **The new text of the skill.** The owner narrowed the proposals of
  questions 7 and 8, so the sentences in `SKILL.md` are not the approved text.
  Does a fresh reader of the skill alone take from them what the hooks do?
