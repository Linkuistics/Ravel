# requirements-skills-k139

**Reviews:** requirements-skills-k83

## Goal

Challenge the cleanup of the three skills of the requirements folder.
`grove-requirements` binds every `requirements` session, which runs with a
human in the loop. Its two resources, the interview of `grilling.md` and the
reader checkpoint of `reader-test.md`, run on conditions.
`grove-review-requirements` and `grove-integrate-review-requirements` point
to the family procedures in Grove's spine. A lost rule here changes how a
session questions the human.

## Context

- **The original text.** The snapshot commit `b0db3827`, under
  `packs/requirements/plugins/requirements/skills/`. Compare these files:
  - `grove-requirements/SKILL.md`, `grove-requirements/grilling.md` and
    `grove-requirements/reader-test.md`
  - `grove-review-requirements/SKILL.md`
  - `grove-integrate-review-requirements/SKILL.md`
- **The cleaned-up text.** The same files under
  `skills/requirements/plugins/requirements/skills/`. Five commits of
  `requirements-skills-k83` convert one file each, and the leaf's last commit
  holds the other edits. Compare each conversion commit with the snapshot
  too.
- **The contract.** The three records of intended semantics in
  `skills/requirements/docs/semantics/`: `grove-requirements.md`,
  `grove-review-requirements.md` and `grove-integrate-review-requirements.md`.
- **The proposals.** `skills/requirements/docs/semantics/proposals.md`.
- **The pinned wording.**
  `skills/requirements/plugins/requirements/conformance/rules.tsv`.
- **Upstream.** mattpocock/skills at commit
  `d574778f94cf620fcc8ce741584093bc650a61d3`: the files that the provenance
  comments of `SKILL.md` and `grilling.md` name. The licence is
  `grove-requirements/LICENSES/mattpocock-skills.LICENSE`.
- **The spine that the skills cite.** Grove's `grove` skill in
  `skills/looper/plugins/looper/skills/grove/`: `SPEC-FORMAT.md`,
  `CONTEXT-FORMAT.md`, `ADR-FORMAT.md`, `DOCUMENT-CONTRACT-FORMAT.md`,
  `references/review.md`, `references/integrate-review.md`,
  `references/execute.md` and `references/retire.md`. The rules of a
  correction run are in the writing folder's `editorial-family` skill.
- **The method.** The running log of `requirements-skills-k83`, and the
  cleanup protocol in `_corpus-review.md`. Question 13 of
  `writing-decisions-k78` holds the owner's direction on upstream prose.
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

1. **A changed rule.** Look for a rule, an exception, a threshold, a stop or
   a human checkpoint that changed. Compare each file of the original with its
   cleaned-up form, sentence by sentence. Look hardest where the text changed
   shape:
   - the section on fog and the threshold section of `SKILL.md`,
   - the interview block of `grilling.md`,
   - the split statements and the correction run of `reader-test.md`.
2. **The upstream conversion.** The interview block of `grilling.md` spoke in
   the first person, as the human, inside the wrappers `<what-to-do>`. The
   new text speaks to the agent about the human, without the wrappers. Judge
   whether each instruction keeps its force, its persistence and its
   restriction. Check the provenance comments and the licence notice against
   the licence.
3. **The new explanations.** Check each explanation that the cleanup added
   against the spine, or against the skill that owns the term:
   - a grove, a leaf, a node, a kind, the spine, a handle and the driver,
   - fog, a grilling, interdependent answers and a seam,
   - a reader checkpoint, a document contract, a stand-in and an entry
     surface,
   - a paraphrase, plus–minus marking, a model proxy and a probe,
   - the editorial stages and the owner of a class.
4. **A renamed reference.** `reader-test.md` named "the bounded correction
   rule". The editorial skills now call that mechanism a correction run.
   Judge whether the new name points to the same rules.
5. **The split description.** The description of `grove-requirements` became
   three sentences with the same words. Question 9 of `review-method-k29`
   counts a changed description as substantive. Judge which rule governs this
   split.
6. **The records.** Check that each record states the original. Look for a
   rule that a record leaves out or misstates. Look also for a statement that
   is true of the cleaned-up text but not of the original.
7. **The proposals.** Challenge each one, and check each reading that it
   takes against the spine. The proposal on the rehearsal before a question
   comes from Linkuistics/Ravel#8. Weigh its limit of two failed rehearsals,
   its fallback without a subagent and its cost.
8. **An unflagged change.** A substantive change that the cleanup made
   without a proposal joins the proposals, for the owner.

For axis 1, give a fresh subagent only two things, as the cleanup protocol in
`_corpus-review.md` states. They are one cleaned-up skill directory and the
shared instructions of the clarity reviewer. Give each of the three skills its
own subagent. Compare each explanation with its record.

No skill of this folder is screened, so the review judges the text alone.

The integration, if the review cuts one, owns each correction.
