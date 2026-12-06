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

## Decisions (running log)

**No conversion change.** This is the session's measurement. Before any
edit, the checker found no hard finding in the changed skill files, the
folder's README or the records. So each edit lands in one change.

**No pinned statement changes.** This is the session's measurement. The
folder's manifest pins two phrases, both in `grove-impl/SKILL.md`. The
approved paragraph keeps both word for word. So no row changes, and no
retired wording needs a list of removed paraphrases. The folder has no such
list.

**The approved `grove-impl` paragraph splits in two.** This is the session's
judgement. The approved paragraph has seven sentences, and the checker's
limit is six. The split falls after "sends every adversarial review to such
a leaf", and it changes no word. The checker also reads "started" and the
skill's "launch prompt" as one action. The owner approved "started", and
"launch prompt" names a fixed input, so one marked departure accepts it.

**One approved description keeps two checker findings.** This is the
session's measurement. The description of `using-codebase-memory` has seven
sentences, and the owner's sentence on effects has 22 words. A
sample run showed again that no marker reaches front matter, as
`editorial-skills-k127` found. No project task runs the checker on a
description. The text is the owner's, so it stays word for word, and the
record states the two findings.

**The pointer in `doubt-driven-development` follows the new file.** This is
the session's text, as question 6 of the sitting directs. It reads:
"`references/harness-spawns.md` tells you how to start the reviewer on each
harness, including a reviewer on a different model."

**Two paragraphs of `doubt-driven-development` are wrapped again.** This is
the session's judgement. The approved texts made two lines longer than the
file's width. The new wrapping changes no word.

**The glossary of Grove's core stays as it is.** This is the session's
judgement. `looper/plugins/CONTEXT.md`, the entry "Personal-setup
assumption", says that `doubt-driven-development` carries the key for
`references/harness-spawns.md`. The cleanup `doubt-driven-k90` removed the
key, and the new file names no personal setup.

This task applies approved changes and nothing else, and the glossary
belongs to Grove's core. The review of Grove's core, `looper-review`, owns
that entry. The review of this
task gets the stale claim as a note.

**The README follows the approved descriptions.** This is the session's
judgement, as in the research application `research-changes-k88`. The two
tables of the folder's README repeat the old descriptions. They now say what
the approved descriptions say. The row for `proposals.md` says that the owner
decided the proposals.

**The records follow the research application's form.** This is the
session's judgement. Each of the 15 records now says that it states the text
after this application. Each gains a section "Changes that the owner
approved", and each closes the open points that the decisions settled.

The six style records gain an open point on the owner's rule and on
`current-coding-styles-k155`. The record of `using-codebase-memory` names
`codebase-memory-release-k156` for its two remaining points.
`proposals.md` gains a note on the decisions and on the texts that the
sitting changed, and it keeps the cleanup's texts.

**Each approved text is in place.** This is the session's measurement. A
script took 29 approved texts from the sitting's running log and from
`proposals.md`, with the sitting's changes to them. Each target file holds each
text, with whitespace and HTML comments ignored. A mutated text fails the
same script, so the clean result is evidence. The script is in the session's
scratchpad, and it is not a project task, because the comparison serves this
application alone.

**The retired wordings are gone.** This is the session's measurement. A
search for 13 retired wordings, such as "leaf-wide", "Cross-model review is"
and "Edition:** 2021", found none in the shipped files or the README. The
same search found each of them in the records, which quote them.

**The checks pass.** This is the session's measurement. The folder's check
passed after every edit was finished. It ran the doubt check's seven
assertions and their controls. Then it ran conformance alone and in the
aggregate with Grove's core.

The root `check` exited 0, and so did the root `check:pack-form`. The
checker finds no hard finding in the changed prose files, except the two in
the approved description above.

**The review leaf.** This is the session's judgement. `leaf-insert` places
the review `engineering-changes` before `current-coding-styles-k155`, so it
runs before the later edits of the styles. Its body names this task under
`**Reviews:**`, and it lists the seven texts that no review has read as its
first doubts. It has no `**Creator:**` line, because this session's
environment holds no provider evidence.

**The tree check trips no signal.** This is the session's judgement. The
session cuts the first step of a review chain, so it grows structure. The task body and the
corpus-review brief require a review of each approved text that the sitting
changed. The root brief's condition "Corpus review" asks for an adversarial
review of every cleanup. So the review traces to the root brief, and it is
not a chain that produces only more chain.
