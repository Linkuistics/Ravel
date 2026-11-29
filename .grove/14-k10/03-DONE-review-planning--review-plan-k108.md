# review-plan-k108

**Reviews:** review-plan-k30

## Goal

Challenge the cut of the corpus review: the entries under `corpus-review-k10`
and the protocol in its brief.

## Context

- The artifact: every entry under `.grove/14-k10/` after `review-plan-k30`,
  and the brief `_corpus-review.md`, as the commit of `review-plan-k30` left
  them.
- The contract: the running log of `review-method-k29`, the running log of
  `grove-move-k54`, the `Done when` of `review-plan-k30` and the root brief's
  conditions "Corpus review", "Issue 8", "Clarity reviewer" and "Tests".

## Done when

- The review reports its findings, and it fixes nothing.
- Each finding names the entry or the decision of the contract that it
  concerns.

## Notes

The specific doubts:

- Does each decision of the method that binds the review have a leaf that
  owns it? Look in particular at the screen, the three axes, the fresh reader,
  the proposals and the provenance.
- Does each cleanup leaf fit one focused session?
- Does each cleanup review land before its folder's sitting, with Grove's
  verbs as they behave? Does each integration land there too?
- The method says that the planning leaf writes the screen's tasks, fixtures
  and criteria. Is their placement faithful to the owner's decision?
- Is the order of the nodes sound, and does each node earn its level?
- Does any leaf or node fail to trace to the root brief?

## Decisions (running log)

**Review boundary.** The reviewed artifact is planning commit
`38066e026e5f1ea9d9c21f301f6b53980363e747`, identified by `review-plan-k30`.
The working change was empty at entry. This session inspected the planned
subtree, the two requirements logs, issue 8 and the source of the insertion
verb. It changed no plan, production code or test code, and ran no test,
build, lint or format command.

**Findings require integration.** The whole-skill conversion boundary and
the final-text screen have unresolved conflicts with the cut. The allocation
of the screen fixtures is also an explicit departure from the agreed method,
although its earlier freeze preserves the protection against tailoring the
criteria to the cleanup. The integration must classify that departure
against the agreed contract, rather than assume the owner's silence approves
it.

## Findings

### F1 — Preserve the whole-skill conversion before cleanup edits (material)

**Entry:** `_corpus-review.md:74`, the split cleanups `tc-core-k75` /
`tc-references-k76`, `spine-loop-k95` through `spine-documents-k98`, and
`model-led-core-k102` / `model-led-references-k103`.

**Contract:** Question 13 of `review-method-k29` says each skill's conversion
is its own change before any other edit of that skill, and each skill
converts whole. This preserves a diff in which the later cleanup shows only
meaning.

The protocol instead makes each *file* the conversion boundary and declares
a shared skill whole only when its last leaf ends. For example, `tc-core`
converts its assigned files, then makes cleanup edits and cuts its review,
while the files assigned to `tc-references` remain unconverted. The same
ordering occurs in the spine and modelling skill. Thus the first cleanup
commit and review precede completion of the skill's conversion. Updating the
conformance rows and eventually completing the record do not restore the
agreed history boundary.

The cut needs either a whole-skill conversion before cleanup work begins, or
an owner-agreed change to that boundary. A split must preserve a reviewable
conversion artifact rather than quietly replace the unit that question 13
settled. This finding concerns the ordering of work, not a requirement to
fit an entire large skill's cleanup into one session.

### F2 — Settle the rule move before claiming the screen measures final text (material)

**Entries:** `review-plan-k30:62`, `screen-run-k70:5` and
`core-rules-move-k94:21`.

**Contract:** The screen measures the final text of the four skills, after
their reviews, integrations and approved changes. Question 3 of
`review-method-k29` also requires an unchanged Grove spine in both draft
variants.

The plan places the screen before the looper review on the premise that the
later work cannot change a screened skill. But `core-rules-move` has yet to
choose the Ravel skills that receive the four rules. It explicitly permits
a receiving folder whose sitting has already run, assigning its remaining
decisions to `looper-decisions`. Nothing excludes the writing rules or an
editorial skill. `looper-changes` can therefore change a screened skill after
the screen without violating its charter. The screen's result would then
describe an intermediate version while its task calls it final.

Settle the recipients early enough to establish the screen's dependencies,
or give later changes to screened text an explicit route back through the
screen. If the screen moves after the spine cleanup, its two draft variants
also need an explicitly pinned common spine; using whichever spine is live
would abandon the reason given for the current order. The present cut
guarantees neither final screened text nor that control under a reorder.

### F3 — Reconcile the reassignment of the frozen screen inputs (contract discrepancy)

**Entries:** `review-plan-k30:67` and `screen-fixtures-k63:48`.

**Contract:** Questions 3 and 4 of `review-method-k29` assign the exact task
texts, fixtures and binary criteria to the planning leaf, which freezes
them before the first session.

The producer records that assignment, but delegates it to a later `impl`
leaf and retires without those artifacts. No subsequent owner decision in
the supplied contract changes the assignment. Saying the owner can reverse
the placement does not itself establish agreement.

The proposed freeze before the first cleanup is stronger than the agreed
deadline, and this review found no dependency that makes that placement
intrinsically unsound. Integration should explicitly classify whether this
is a permissible decomposition or a change to the agreed method, and
reconcile the task kind and contract accordingly. This is not evidence that
the eight proposed tasks or their scoring choices are defective.

## Checks and limits

- The cleanup scopes enumerate the skills in all six folders, excluding
  `decomposition-design`. Each has a record, a cleanup review, a proposal
  sitting and an application owner. Issue 8's suggestions have named owners.
- The review and integration placement is sound. In
  `looper/crates/grove-loop/src/task_grow.rs:169`, `leaf_insert` finds the
  target's containing level and inserts at its position. Targeting the next
  sibling therefore puts the review before that sibling. The integration
  rule in the spine inserts before the next live sibling entry, so it also
  runs before the sitting. No scheduling defect was found in this mechanism.
- The six folder nodes share a completion condition and folder-specific
  context. The hook node shares the new hook contract and its consumers.
  Their purposes trace to the root's corpus review, issue 8, clarity reviewer
  and test conditions. This review found no unrelated branch to prune.
- File scopes and word sizes were inspected. Size alone does not prove a
  cleanup fits a session. The material defect in the large-skill splits is
  F1's conversion boundary; this review does not prescribe a word limit.
- The graph CLI failed at `list_projects` because an unverified or
  pre-coordination generation was active. No graph project, generation or
  coverage result was available. Source evidence for insertion came from
  direct reads of `task_grow.rs`, the CLI guidance in
  `looper/crates/grove-llm/src/cli.rs` and the recorded test source in
  `looper/crates/grove-llm/tests/composition_verbs.rs`; no test was executed.
