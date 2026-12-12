# design-changes-k208

**Reviews:** design-changes-k107

## Goal

Challenge the application of the design sitting. `design-changes-k107`
applied the changes that the owner approved in `design-decisions-k106`. Some
of the applied texts came from the cleanups, and their reviews read them
then. Other texts are the sitting's own, and no review has read them yet. The
task also merged the design folder's skill `decision-records` into the
process folder's skill `recording-decisions`.

A wrong application changes what an agent does in five cases. The agent
designs code or files, audits a command-line tool, keeps a modelling log or
writes a decision record.
A lost rule of the merge removes guidance that a Grove session loads for every
decision record.

## Context

- **The text before the application.** Commit `de6bce8c`, the commit of the
  sitting. The original of `decision-records` is at that commit, under
  `skills/design/plugins/design/craft/decision-records/`.
- **The conversion.** Commit `cc37d28e` converted the design folder's
  `PROVENANCE.md` and one sentence of `looper/README.md` by the writing rules,
  before the application.
- **The applied text.** The same paths at the task commit of
  `design-changes-k107`. These files carry the applied changes:
  - the six descriptions of `model-led-development`, `cli-tool-design`,
    `codebase-design`, `grove-design`, `grove-review-design` and
    `grove-integrate-review-design`
  - `codebase-design/SKILL.md`, with the new principle, the sentence on the
    sources of the principles and the citation of `recording-decisions`
  - `model-led-development/references/keeping-a-log.md`
  - `cli-tool-design/references/auditing-and-refactoring.md`
  - `grove-design/references/visual-design-discussion.md`
  - `recording-decisions/decision-record-format.md`, `SKILL.md` and
    `LICENSES/mattpocock-skills.LICENSE` in `skills/process/plugins/process/craft/`
  - the provenance files of the design and process folders, and the process
    manifest
  - the decision records `docs/adr/project-data-has-one-naming-grammar.md`,
    `docs/adr/skills-are-layered-by-subject.md` and
    `looper/docs/adr/a-skill-states-what-binds-without-its-dependencies.md`
  - the citations in `simplify-project`, the READMEs of the design, process
    and looper folders, `looper/plugins/README.md`, `looper/CONTEXT-MAP.md`,
    `looper/docs/specs/external-pack-contract.md`,
    `looper/docs/specs/pack-membership.md` and the figure
    `looper/docs/design/external-pack-contract/membership-formats.mmd` with
    its caption and index row
- **The contract.** The running log of `design-decisions-k106`, which records
  each decision in the owner's words. Its entry "The texts that the owner
  agreed" holds the sitting's own texts. `skills/design/docs/semantics/proposals.md`
  holds the cleanups' texts. The records of intended semantics in
  `skills/design/docs/semantics/` and
  `skills/process/docs/semantics/recording-decisions.md` describe the applied
  text.
- **The method.** The cleanup protocol in `_corpus-review.md`, and the running
  log of `design-changes-k107`. Question 9 of `review-method-k29` defines a
  substantive change. Lesson L132 of `launcher/docs/documentation-lessons.md`
  holds the owner's rule on explicit words.
- **The shared instructions of the clarity reviewer.**
  `skills/communication/docs/clarity-reviewer.md`. Give that file and one
  skill directory to a fresh subagent, and nothing else. Run one subagent for
  `codebase-design` and one for `recording-decisions`.

## Done when

- The review reports its findings, and it changes no file.
- The report judges the three axes for each changed skill. They are clear
  for a person, effective for the model and good for the skill's purpose.
- Each finding names its file and passage, and the axis that it concerns.
- The report labels axis 1 as judged by a model that reads for a person, by
  lesson L41.
- A finding that would change a rule names the owner as its decider.

## Notes

The review answers these doubts.

1. **The sitting's own texts.** Compare each applied text with the log's entry
   "The texts that the owner agreed", word for word. These are the principle
   "Treat stored files as an interface" and the description of
   `codebase-design`. They are also the wording on reopening and the section
   "The policy" of the naming record. Judge each on the three axes, because
   no review has read them.
2. **Two conditions in one description.** Look at the third sentence of
   the description of `codebase-design`. It says "files that other tools use
   directly". The principle and the last case of use say "files that people
   or other tools use directly". The sitting's log names the difference for
   this review. Decide what each reading makes an agent do.
3. **The sources of the principles.** The skill said "These rules apply
   `O1–O5` and `H1–H2`" before the new principle. Check the new sentences
   that name the sources. Decide whether a reader can still take one source
   for every principle. Check the claim in the design `PROVENANCE.md`
   too.
4. **The merge.** List each rule of `decision-records` at `de6bce8c`. Find
   where the merged format states it, or decide that the format left it out.
   Check that the format keeps each pinned phrase of the process manifest,
   and the phrase that `looper/crates/grove/tests/plugin_fallback.rs` pins.
5. **The template.** The template of `decision-records` came from upstream
   text. Compare the merged template with it and with the minimal record.
   Check the provenance comment, the provenance files and the licence notice.
6. **The citations.** Search the repository for `decision-records`, outside
   `.grove/`, `target/` and the version-control folders. Classify each hit as
   current or history. `looper/docs/specs/owner-skill-delivery.md` names the
   skill twice and did not change. The sitting's log lists it among the
   current files, and the task's log gives a reason to keep it. Decide which
   reading holds.
7. **The placements.** The sentence on exceptions closes the scoping
   paragraph of the refactor. The paragraph on a discussion with no person
   present splits the first paragraph of "Present in a browser". Check each
   placement against the sitting's log and the proposal.
8. **The records.** Check that each record of intended semantics describes
   the applied text and claims nothing that the text does not hold. Check the
   open points that the records now list.
