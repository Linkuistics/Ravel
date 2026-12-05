# research-skills-k146

**Reviews:** research-skills-k86

## Goal

Challenge the cleanup of the four skills of the research folder.
`research-family` holds the procedure of every `research-a` and `research-b`
session: what a survey must contain, how the two surveys of a pair relate,
and where each writes. `grove-research-a` and `grove-research-b` point to it.
`grove-combine-research` merges a pair and challenges its agreements. A lost
rule here weakens the evidence that later designs and decision records build
on.

## Context

- **The original text.** The snapshot commit `2136d0de`, under
  `packs/research/plugins/research/skills/`. Compare these files:
  - `research-family/SKILL.md`
  - `grove-research-a/SKILL.md` and `grove-research-b/SKILL.md`
  - `grove-combine-research/SKILL.md`
- **The cleaned-up text.** The same files under
  `skills/research/plugins/research/skills/`. Four commits of
  `research-skills-k86` convert one file each, and the leaf's last commit
  holds the other edits. Compare each conversion commit with the snapshot
  too.
- **The contract.** The four records of intended semantics in
  `skills/research/docs/semantics/`: `research-family.md`,
  `grove-research-a.md`, `grove-research-b.md` and
  `grove-combine-research.md`.
- **The proposals.** `skills/research/docs/semantics/proposals.md`.
- **The rules of the folder.**
  `skills/research/plugins/research/conformance/rules.tsv`.
- **The common skill that the skills cite.** Grove's `grove` skill in
  `skills/looper/plugins/looper/skills/grove/`, chiefly
  `references/decompose.md` on the research pair and `references/execute.md`.
  The skill `grove-planning` in `skills/looper/plugins/looper/skills/` is
  cited by proposal 2.
- **The evidence that two proposals cite.** The surveys and combined
  documents in `launcher/docs/research/` and `looper/docs/research/`, and
  lesson L90 of `launcher/docs/documentation-lessons.md`.
- **The method.** The running log of `research-skills-k86`, and the cleanup
  protocol in `_corpus-review.md`. Lesson L132 holds the owner's rule on
  explicit words.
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

1. **A changed rule.** Look for a rule, a restriction, a reason or a path
   that changed. Compare each file of the original with its cleaned-up form,
   sentence by sentence. Look hardest where the text changed shape:
   - the bullet of the original `research-family` that became the section
     "What the two kinds do",
   - the paragraphs on the pair, now under "How the two surveys of a pair
     relate",
   - the opening and the two new headings of `grove-combine-research`.
2. **The explicit words.** The cleanup replaced coined words. Examples are
   "corpus", "brief", "union", "the adversarial move", "a red flag" and
   "AFK". Judge whether each new word names the same thing, with the same
   force. Judge also each word that stayed coined, such as "slug".
3. **The new explanations.** Check each explanation that the cleanup added.
   Compare it with Grove's common skill, or with the skill that owns the
   term. The terms are a grove, a leaf, a kind, a pair, the common skill and
   the placeholder `<slug>`. The
   combiner's explanation of `<slug>` comes from `research-family`, which the
   combiner does not load.
4. **The openings.** Each skill now opens with one sentence on what its
   session does, before the load instruction. Judge whether that order
   changes when or whether a session loads the `grove` skill.
5. **The records.** Check that each record states the original. Look for a
   rule that a record leaves out or misstates. Look also for a statement that
   is true of the cleaned-up text but not of the original. Check each row of
   the tables "Names that changed".
6. **The proposals.** Challenge each one, and check each reading that it
   takes against the common skill. Proposal 2 reads the rule against tree
   growth from one phrase of `grove-planning`. Proposals 4 and 5 rest on the
   practice of the surveys in this repository. Proposal 3 rests on the order
   in which the two halves of a pair run.
7. **An unflagged change.** A substantive change that the cleanup made
   without a proposal joins the proposals, for the owner.

For axis 1, give a fresh subagent only two things, as the cleanup protocol in
`_corpus-review.md` states. They are one cleaned-up skill directory and the
shared instructions of the clarity reviewer. Give each of the four skills its
own subagent. Compare each explanation with its record.

No skill of this folder is screened, so the review judges the text alone.

The integration, if the review cuts one, owns each correction.

## Decisions (running log)

**The findings belong to this review's commit.** The review compared the four
original files at `2136d0de` with the four conversion commits and the cleanup
at `d4ca6702`. It read each record of intended semantics and each proposal.
It ran no test, build, lint, format or sentence checker, and it changed no
skill, record or proposal.

**Each skill had its own fresh reader.** Four subagents each received one
cleaned-up skill directory and the shared clarity instructions. They also
received the pinned Ravel descriptor and mandatory operating guidance. They
received no original, semantic record, proposal or conclusion of the parent.
Each directory held one file. All four readers returned an explanation and
marked passages. Their reports are model judgments for a person, not evidence
from a person.

**One interaction earns integration.** The new statements about human input
can turn the usual unattended path into an absolute restriction. Grove's
common skill expressly lets any kind stop and ask a person. The commit
records the passages, the consequence and the related semantic records.
The integration must classify the finding against the agreed contract; it
need not accept the review's reading. An intended change of permission belongs
among the owner's proposals rather than in a cleanup.

**The other marks do not create repair obligations.** The commit separates
the inherited gaps, the five pending proposals and the dependencies that the
fresh readers left unopened. The report judges all three axes and records
the limits of the producer's verification evidence.

**The handoff stays beside the review.** One integration before the research
sitting lets that sitting use the reviewed cleanup. It serves the root's
requirement for a consistent corpus with owner decisions on policy changes.
The research node and its ancestors still contain live work, so no node closes.
