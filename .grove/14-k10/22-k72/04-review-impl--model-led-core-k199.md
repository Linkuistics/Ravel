# model-led-core-k199

**Reviews:** model-led-core-k102

## Goal

Challenge the cleanup of the first half of `model-led-development`. The skill
makes an agent choose what can answer a question about a specification. It
then has the agent write a formal model whose result can be read, and
implement against it. It also
tells the agent to log each modelling session, and it states what its
evidence does not support. A lost rule here changes how later sessions decide
whether to model, and how far they trust a green result.

## Context

- **The original text.** The snapshot commit `0a294100`, under
  `skills/design/plugins/design/craft/model-led-development/`. Compare
  `SKILL.md` and `references/keeping-a-log.md`. Two commits of
  `model-led-core-conversion-k116` converted the two files first, one file
  each. Compare each conversion commit with the text before it too.
- **The cleaned-up text.** The same two files at the commit of
  `model-led-core-k102`. The other two reference files are outside this
  review. `model-led-references-k103` cleans them up.
- **The contract.** The record of intended semantics,
  `skills/design/docs/semantics/model-led-development.md`.
- **The proposals.** `skills/design/docs/semantics/proposals.md`, the section
  "model-led-development".
- **The evidence behind the skill.** `looper/docs/formalism-findings.md` and
  `looper/docs/candidate-lessons.md`. The skill links Grove's copies of these
  files on GitHub.
- **The provenance.** `skills/design/plugins/design/PROVENANCE.md` and the
  design folder's `README.md`.
- **The method.** The running log of `model-led-core-k102`, and the cleanup
  protocol in `_corpus-review.md`. Question 9 of `review-method-k29` defines
  a substantive change. Lesson L132 of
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

1. **The new explanations against the log.** The cleanup explained terms of
   the log in plain words: "species", "argument surface", "column", "slice",
   "replay", "node", "handoff block", "world" and "depth". Check each
   explanation against the log entry that the passage cites. Look hardest at
   the second, fifth and sixth free questions. Look hard at the finding
   counts too.
2. **The symbol `k`.** `SKILL.md` now says that `k` in `(1/k)^20` is the
   number of actions enabled at each step. Entry 045 of the log does not
   define it. Check whether that reading holds.
3. **"Leaf" became "task".** The log counts evidence in Grove's leaves.
   Check that each count still names the same unit. Check also that "one
   group of related tasks" names what `[c2]` calls a node.
4. **"Corpus" became several words.** The skill said "this corpus" for the
   evidence of one campaign or of both. Check that each replacement names the
   right campaign. One example is "Late in the first campaign" in
   `keeping-a-log.md`.
5. **The pointer to the log in the opening.** The opening of `SKILL.md` now
   restates the duty to log. A session that reaches for a modelling tool or
   runs one adds an entry before it ends. Check that it says no more and no less than
   `keeping-a-log.md`. Check also whether it counts as a new rule, by
   question 9.
6. **The routing table's caveats.** The opening now summarises the skill.
   Check that it does not present the state-count table as better supported
   than the section on counting states says.
7. **The proposals.** Check that the proposed description keeps every case
   of use. Check whether the proposed location of the log fits a project
   outside Grove.
8. **What the clarity reviewer finds.** The skill is dense with figures and
   citation keys. Report where a person still stops, guesses or rereads.
