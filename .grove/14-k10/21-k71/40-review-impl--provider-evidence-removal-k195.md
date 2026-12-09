# provider-evidence-removal-k195

**Reviews:** provider-evidence-removal-k177

## Goal

Try to break the removal of Grove's provider evidence. Report findings, and do
not fix them.

## Context

- **The artifact.** The commit of `provider-evidence-removal-k177`. Find it by
  that handle in the commit messages, and read its whole diff against the
  current tree.
- **The contract.** The owner's decision is question 13 in the running log of
  `looper-decisions-k100`. These are the owner's words:

  <!-- tc: off because the owner's words are quoted verbatim -->
  > The rule and mechanism requiring a different model should be removed - it
  > is up to the user to configure ravel to ensure that the model is
  > different.
  <!-- tc: on -->

  The `Done when` list of the
  producer's task file states the acceptance. The `Notes` of that file state
  what must not change: historical records keep their text, and the installed
  Grove v22.15.0 keeps the mechanism.
- **The scope.** The change touches the skills `grove` and `configure-grove`,
  with the conformance manifest and its list of removed paraphrases. It
  touches Grove's policy assets under `looper/assets/ravel-policy/`. In the
  looper it touches the tests, the scripts, the formula template and the
  Taskfile. It also touches the decision records, the glossary, the specs,
  the guides, the design views and the walkthroughs. Last, it touches the
  records of intended semantics and the body of `release-k14`.

## The specific doubt

- **Behaviour that leaned on the removed text.** The Creator line was one of
  two reasons for the rule to cut a review before retiring. Check that the
  rule that stays still makes sense alone. Check also that each step of
  `references/retire.md`, `references/commit.md` and `references/decompose.md`
  keeps the reasons and the order that it needs.
- **The reach of the owner's words.** The owner removed a rule that required a
  different model. Judge whether `configure-grove` now says too much or too
  little about provider separation. Judge also whether a user still learns how
  to get a different model for a review.
- **Missed surfaces.** Find each skill, asset, script, test or current
  document that still names a receipt or a Creator line. Report each one that
  tells a session to record the line, or that needs it. Enumerate the
  candidates, and do not rely on one pattern. Tell current text apart from
  historical records.
- **The untested lane.** The Ravel 1.x policies in the release scripts, the
  smoke scripts and the formula test now select through `ravel/examples/static`.
  No Ravel 1.1 build ran them. Read them against that SDK's contract.
- **The environment variables.** `GROVE_PROVIDER_EVIDENCE` left the scrub
  lists, and `HARNESS_DISPATCH_RUN_ID` stayed. Check that each remaining
  mention serves a check that still exists.
- **The decision records.** One record is removed and another states the new
  decision. Check that the set is minimal, and that no citation dangles.

## Done when

- The findings are recorded with their evidence, each against a file and a
  line of the reviewed commit.

## Notes

- Read for the three axes of the corpus review too. They are clear for a
  person, effective for the model and good for the skill's purpose.
