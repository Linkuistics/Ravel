# explicit-terms-k144

**Reviews:** explicit-terms-k141

## Goal

Challenge the change that brings two shared texts into line with the owner's
rule on explicit words. The rule says that a text replaces an unclear term with
a more explicit word, and does not add a definition. The cleanup of the
research skills reads both texts next, and every later cleanup reads them too.
A wrong statement here reaches each of those cleanups.

## Context

- **The original text.** Commit `4a3b2b82`, at these paths:
  - `skills/writing/plugins/writing/craft/technical-communication/references/words.md`,
    the rule `domain-terms` and its row in the table. Also the fourth
    condition for a project verb, under `domain-verbs`.
  - `skills/writing/docs/clarity-reviewer.md`, in four parts:
    - the section "A project term stays only where the person needs it"
    - the question items in "Text that the agent passes on works for its
      receiver"
    - the sources list
    - the source maps
  - `skills/writing/docs/semantics/technical-communication.md`, its opening
    and the items on domain terms and project verbs.
- **The changed text.** The same paths, in the commit of
  `explicit-terms-k141`. Compare its whole diff.
- **The contract.** The goal and `Done when` of `explicit-terms-k141`. The
  owner's words are in the running log of `requirements-decisions-k84`, and
  lesson L132 of `launcher/docs/documentation-lessons.md` records the rule.
  The cleanup protocol in `.grove/14-k10/_corpus-review.md`, under "Explicit
  words instead of defined terms", states how the cleanups apply it.
- **The proposals.** None. The owner set this change in the requirements
  sitting, so it applies directly.
- **The shared instructions of the clarity reviewer.** The changed
  `skills/writing/docs/clarity-reviewer.md` is itself under review here. Give
  the fresh subagent the changed `references/words.md` and the changed
  clarity reviewer's instructions.

## The specific doubt

- The writing skill's scope puts skill files under text for other models.
  The new rule names text that a person reads, and it lists skill files in
  it. Check which rule a reader of the writing skill applies to a skill
  file. Check also whether the two statements conflict.
- The new rule keeps "prefer the name of the field to a description". Check
  whether a reader can tell a field name, which stays, from a defined
  project term, which gives way.
- The old test of need asked whether the reader could follow and act without
  the term at all. Check whether the new test still lets a writer leave out a
  term that the text does not need.
- The clarity reviewer's question items still follow Grove's rule for
  questions, which defines a term or asks about it. One sentence is new
  there. Check whether it and Grove's rule give two answers for one passage.
- Compare the rule in the record of intended semantics with the rule in the
  changed `words.md`. Check also that each renamed reference in the source
  maps names a heading that exists.

## Done when

- Each finding gives the passage, the reading that fails and the axis. The
  axes are clear for a person, effective for the LLM and good for the skill's
  purpose.
- The report labels axis 1 as judged by a model that reads for a person, by
  lesson L41.
- The report gives findings and no fixes.

## Decisions (running log)

**The review is inspection-only.** The producer is commit `d5428f1e`, directly
before this session's empty change. The review compares its complete diff,
the three changed texts and their surrounding rules with the owner's recorded
direction. It runs no test, build, lint or format command and edits no skill,
production code or test code.

**The clarity read is separate.** A fresh subagent receives the changed words
reference and the changed clarity instructions, without the original text,
the semantics record or the producer's conclusions. Its explanation is model
evidence, not evidence from a person. The parent compares it with the contract.

**Current prose is the evidence.** The graph project for this workspace is
ready at generation `2026-12-05T06:06:03Z`. Coverage reports no recorded gap
for the three changed texts and the lessons record, but their metadata has
changed. Direct reads of the current files and the committed diff therefore
supply the evidence. The root context map places the component glossaries;
there is no root `CONTEXT.md`.

**One interaction needs triage.** The fresh reader found that the new
replacement rule and the existing instruction that the code's word wins give
opposite answers for an unclear internal name in prose. This affects the
owner's rule, rather than optional polish. The review records it as F1 in its
commit description. The other marks concern inherited rules or the limits of
reading one reference without its enclosing skill; they do not earn repairs
in this change.

**The handoff stays beside this review.** A single integration task will run
before the research cleanup. It will triage this review's committed findings
against the owner's rule and perform any necessary repair and verification.
This directly serves the root brief's requirement for a reviewed, consistent
skill corpus. No new policy sitting or additional review round is prescribed.
