# clarity-kind-k210

**Reviews:** clarity-kind-k74

## Goal

Try to break the new Grove kind `clarity-review`, which `clarity-kind-k74`
built from the shared instructions of the corpus review's clarity reviewer.
The owner called this reviewer "so important and difficult". Every later
judgement of clarity for a person depends on it.

## The artifact

The commit of `clarity-kind-k74` holds these files:

- The kind's skill:
  `skills/communication/plugins/communication/skills/grove-clarity-review/SKILL.md`,
  the procedure of the session.
- The reader instructions: `reader.md` in the same folder. A fresh subagent
  receives this file and the text under review, and nothing else.
- The maintainers' document: `skills/communication/docs/clarity-reviewer.md`.
  It holds the sources, the map from each lesson to a check and the evidence
  of the reviews.
- The pointer in Grove's review procedure:
  `skills/looper/plugins/looper/skills/grove/references/review.md`.
- The row of the kind table in
  `skills/looper/plugins/looper/skills/grove/task-format.md`, and the rows of
  both conformance manifests.
- The pack README, `skills/communication/README.md`, and the table of packs in
  `looper/README.md`.
- Lesson L155 and the changed application of L129 in
  `launcher/docs/documentation-lessons.md`.
- The citation row in `looper/crates/grove/tests/plugin_fallback.rs`.

## The original

The shared instructions are at commit `990e13d6`, in
`skills/communication/docs/clarity-reviewer.md`. Compare `reader.md` with the
part of that file before the heading "Sources".

## The contract

- The record of intended semantics:
  `skills/communication/docs/semantics/grove-clarity-review.md`.
- The owner's decisions in the running log of `clarity-kind-k74`. The kind
  lives in the communication pack, its name is `clarity-review`, and Grove's
  review procedure gains one pointer to it.
- Questions 7 and 8 of `review-method-k29`, and the entry "The clarity
  reviewer carries every lesson learnt", in
  `.grove/14-k10/01-DONE-requirements--review-method-k29.md`.
- The evidence that the kind must carry: the reports of the 30 reviews of
  this node, in their commits and task files. The five limits that
  `writing-changes-k130` left for the kind are in commit `05e46175`.

## The doubts

1. Does a session that follows `SKILL.md` keep the reader isolated? Can any
   step leak the task body, the record, the diff or the author's view into
   the reader's input?
2. Would a session that follows `SKILL.md` catch what the reader missed in
   the reviews? It missed narrowed and widened meanings and word swaps. It
   missed dropped exceptions and definitions that disagree with other files.
3. Do the new items of `reader.md` carry each lesson that they map, without
   new marks that a person would not need? Test the five settled limits in
   particular.
4. Does `reader.md` still work for a skill, now that it also covers a
   document for people?
5. Can the pointer in Grove's review procedure send work to a kind that the
   owner's configuration cannot launch? Does the integration find the
   findings of both the review and the `clarity-review` task?
6. Does the maintainers' document misstate any review that it cites?

The owner requires an adversarial review of each cleanup, and this leaf
applies that rule to the kind. If the route of the review allows it, give a
fresh subagent only `reader.md` and one invented skill with planted failures.
Record whether it marks each failure.

## Done when

- The report is in this session's commit, with findings and no fixes.
- The report labels axis 1 as judged by a model that reads for a person.
- An `integrate-review-impl` sibling follows, if any finding blocks
  acceptance.

## Decisions (running log)

**The review is inspection-only.** The artifact is commit `96f83ad7`, with
`990e13d6` as the earlier reader instructions. No test, build, lint, format,
writing checker or real harness trial ran. The graph CLI refused to start
because an incompatible active generation prevented coordination. Exact
source and committed history supply the evidence instead.

**Two fresh readers supplied bounded evidence.** One received the complete
new skill directory and its unchanged reader instructions. The other received
the same reader instructions and one invented, two-file skill. Each received
the mandatory Ravel delegate guidance separately, without the task tree,
contract, earlier version, diff or parent conclusions. The second reader
marked the planted contradictions, lost retention condition, retry reset and
question failures. It listed the unseen configuration example without
claiming to verify it. These are model reads, not human evidence or a trial
of a full session of the kind.

**Two source issues need triage.** The maintainers' default source revision
does not contain its added lessons or renamed source paths. Its attribution
of a warning about agreement between readers also exceeds the evidence of
the cited editorial review. The findings and their evidence are in this
session's commit description. The integration reads them there and can
reject them under the acceptance and material-risk threshold.

**One integration directly serves the existing acceptance.** It follows this
review before the naming sitting. It triages the source issues and owns any
repair and verification. No new evaluation campaign or adversarial round is
required. The corpus-review node and its ancestors retain live work, so this
retirement closes no parent.
