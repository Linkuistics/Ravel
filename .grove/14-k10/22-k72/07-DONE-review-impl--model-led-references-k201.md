# model-led-references-k201

**Reviews:** model-led-references-k103

## Goal

Challenge the cleanup of the second half of `model-led-development`. The
skill makes an agent choose what can answer a question about a specification.
It then has the agent write a formal model whose result can be read, and
implement against it. The second half holds the routing table, a lookup from
each kind of question to the instrument that answered it. It also holds the
detail of the instruments that need no formal model. A lost rule here changes
which instrument a later session picks, and how far it trusts a clean result.

## Context

- **The original text.** The snapshot commit `0a294100`, under
  `skills/design/plugins/design/craft/model-led-development/`. Compare
  `references/routing-table.md` and `references/instruments.md`. Two commits
  of `model-led-references-conversion-k117` converted the two files first,
  one file each. Compare each conversion commit with the text before it too.
- **The cleaned-up text.** The same two files at the commit of
  `model-led-references-k103`. Read the whole skill, because the two halves
  share one record. `model-led-core-k102` cleaned up `SKILL.md` and
  `references/keeping-a-log.md`, and `model-led-core-k199` reviewed them.
- **The contract.** The record of intended semantics,
  `skills/design/docs/semantics/model-led-development.md`.
- **The proposals.** `skills/design/docs/semantics/proposals.md`, the section
  "model-led-development".
- **The evidence behind the skill.** `looper/docs/formalism-findings.md` and
  `looper/docs/candidate-lessons.md`. The skill links Grove's copies of these
  files on GitHub.
- **The skill that the pointer names.**
  `skills/engineering/plugins/engineering/craft/checking-a-repository-wide-claim/SKILL.md`
  and the engineering folder's conformance manifest.
- **The provenance.** `skills/design/plugins/design/PROVENANCE.md` and the
  design folder's `README.md`.
- **The method.** The running log of `model-led-references-k103`, and the
  cleanup protocol in `_corpus-review.md`. Question 9 of `review-method-k29`
  defines a substantive change. Lesson L132 of
  `launcher/docs/documentation-lessons.md` holds the owner's rule on explicit
  words.
- **The shared instructions of the clarity reviewer.**
  `skills/communication/docs/clarity-reviewer.md`. Give that file and the
  cleaned-up skill directory to a fresh subagent, and nothing else.

## Done when

- The review reports its findings, and it changes no file.
- The report judges the three axes: clear for a person, effective for the
  model and good for the purpose of the skill.
- Each finding names its file and passage, and the axis that it concerns.
- The report labels axis 1 as judged by a model that reads for a person, by
  lesson L41.

## Notes

The review answers these doubts.

1. **The library's words against the log.** The routing table has a new
   section. It states the two campaigns and the library's own words. The
   rows replaced coined words, such as the plan folded "in effect order", the
   "occupying name" and the "algebra". Check each explanation against the
   entry that the row cites. Look hardest at the reachability rows for code that
   uses a checked library. Look hard at the table in `instruments.md` too.
2. **The refusal that carries a kind.** The row on what a refusal may carry
   now speaks of a refused change of kind. Check that reading against entries
   013 and 016.
3. **The cost of the instruments.** The opening of `instruments.md` no longer
   says that every instrument costs minutes and needs no tooling. Check
   the new statement against the log. Decide whether the change corrects the
   evidence or changes what the agent expects.
4. **The inode.** The row on unchanged bytes now says what an unchanged inode
   shows, with a condition on Unix. Check it against entry 016.
5. **The pointer that replaced a pinned phrase.** `instruments.md` no longer
   repeats the sentence on clean-here and dirty-there. Check that the section
   "Enumerate, then classify" keeps every rule that the agent acts on. Check
   also that the pointer names what the other skill holds.
6. **Lean, the replay and the equivalence tests.** Lean is now a proof
   assistant, from general knowledge. The replay has a plain statement. The
   rule on equivalence tests now names the event that ends their use. Check
   each against the log, and check whether any adds a fact.
7. **The record.** The record now covers the second half. Check its two new
   sections and its new prohibitions. Each must state what the two files say,
   and no more.
8. **What the clarity reviewer finds.** The routing table is a dense lookup,
   with many figures and citation keys. Report where a person still stops,
   guesses or rereads.
