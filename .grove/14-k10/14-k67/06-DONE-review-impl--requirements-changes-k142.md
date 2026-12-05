# requirements-changes-k142

**Reviews:** requirements-changes-k85

## Goal

Challenge the application of the requirements sitting. The application put
the approved changes into the three requirements skills. By the owner's rule
on explicit words, it also replaced the coined terms of the skills. The owner
has not seen those new words. `grove-requirements` binds every
`requirements` session, so a lost rule or a misleading word changes how a
session questions the human.

## Context

- **The text before the application.** The parent of this task's producer
  commit, under `skills/requirements/plugins/requirements/skills/`:
  `grove-requirements/SKILL.md`, `grove-requirements/grilling.md`,
  `grove-requirements/reader-test.md`, `grove-review-requirements/SKILL.md`
  and `grove-integrate-review-requirements/SKILL.md`.
- **The text after the application.** The same skills in the producer
  commit. The interview file is now `grove-requirements/interview.md`.
- **The original text.** The snapshot commit `b0db3827`, under
  `packs/requirements/plugins/requirements/skills/`.
- **The decisions.** The running log of `requirements-decisions-k84` holds
  each decision in the owner's words, the owner's rule on explicit words and
  the approved description.
- **The proposals.** `skills/requirements/docs/semantics/proposals.md`.
- **The contract.** The three records of intended semantics in
  `skills/requirements/docs/semantics/`.
- **The rule on explicit words.** Lesson L132 of
  `launcher/docs/documentation-lessons.md`, and the cleanup protocol in
  `_corpus-review.md`.
- **The manifest.**
  `skills/requirements/plugins/requirements/conformance/rules.tsv`.
- **Other changed files.** `skills/requirements/README.md` and
  `skills/looper/README.md`.
- **Grove's core that the skills cite.** The `grove` skill in
  `skills/looper/plugins/looper/skills/grove/`, in particular
  `SPEC-FORMAT.md`, `DOCUMENT-CONTRACT-FORMAT.md`, `references/execute.md` and
  `references/retire.md`.
- **The shared instructions of the clarity reviewer.**
  `skills/writing/docs/clarity-reviewer.md`.

## Done when

- The review reports its findings, and it changes no file.
- The report judges the three axes: clear for a person, effective for the
  model and good for the purpose of each skill.
- Each finding names its file and passage, and the axis that it concerns.
- The report labels axis 1 as judged by a model that reads for a person, by
  lesson L41.

## Notes

The review answers these doubts.

1. **Each approved change.** Compare each change in the sitting's running log
   with the new text. Look for a missing change and a change that is not in
   the owner's text. Look also for a rejected or unapproved change. The approved
   description must match the running log word for word. The threshold must
   count a chain as one group, in the running log's sentence.
2. **The new words.** Judge each word that replaced a coined term. A person
   who has not read the skill must understand it without a definition. It
   must name the same thing as the old term. It must not collide with a name
   that Grove's core uses for something else. Judge also whether a
   coined term of the folder remains.
3. **Changed behaviour from a word.** A new word can change a rule without a
   change of intent. Look hardest at the early exit, the threshold and the
   seam check. Look also at the first leaf of a new grove and at the openings
   of the review skills.
4. **The renames.** The interview file and four rule IDs have new names.
   Look for a reference that still uses an old name. Search the folder and
   the rest of the repository. Records of the past may keep the old name.
5. **The records.** Check that each record describes the new text. Look for
   a rule that a record leaves out or misstates. Look also for a name pair
   that is wrong against the snapshot.
6. **The manifest.** Check the renamed rows, the new row of the rehearsal
   rule and its load. Judge whether a pinned phrase or a list of removed
   paraphrases is missing.

For axis 1, give a fresh subagent only two things, as the cleanup protocol in
`_corpus-review.md` states. They are one skill directory after the
application and the shared instructions of the clarity reviewer. Give each of
the three skills its own subagent. Compare each explanation with its record.

No skill of this folder is screened, so the review judges the text alone.

The integration, if the review cuts one, owns each correction.
