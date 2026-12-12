# corpus-review-k10 — brief

## Goal

Review every skill of the corpus for readability, so that the skillset is
consistent. The corpus is every skill under `skills/` except
`decomposition-design`. That is the four merged packs, DesignSkills and
Grove's six core skills. Record the intended semantics of each skill, simplify
its language and remove redundant machinery. The owner decides each
substantive change of policy.

## Done when

- Each skill of the corpus has a record of its intended semantics, in its
  pack's documentation.
- Each cleanup leaf had an adversarial review, with the clarity reviewer inside
  it. The evaluation covers three axes: clear for a person, effective for the
  LLM and good for the skill's purpose.
- The regression screen ran on the four agreed skills. Its summary report,
  with its limitations and regressions, is in the repository.
- The owner decided the proposals of each pack in a sitting.
- The review took on all of Linkuistics/Ravel#8, including the change of the
  skill form that its two hook checks need.
- A purpose-built kind carries the clarity reviewer, after the review.
- Each skill is named for the activity that it lets the model do, as the
  owner decided in `looper-decisions-k100`. The skill of each kind of session
  and the common skill keep their names.
- The original material and its provenance stay available.
- The review recorded its findings on TestAnyware, superpowers and Quint for a
  later stage, and it changed none of them.

## Decomposition

The review comes after the merge and after `pack-form`. It then edits one
repository, and it reads the skills in their final form. That form shows which
harness mechanics Ravel now owns, so the review can remove them from the text.

1. `review-method`: the owner settled the method. Its running log holds every
   decision in the owner's words.
2. `grove-move`, a requirements leaf at the grove root, settled the corpus.
   The second merge stage then brought Grove and DesignSkills in.
3. `review-plan`: a planning session cut the entries below. Its running log
   gives the reasons for the order and the sizes. An adversarial review of the
   cut follows it.
4. `clarity-reviewer` writes the shared instructions of the clarity reviewer.
   An adversarial review challenges them before the first cleanup.
5. `screen-fixtures` writes the screen's eight tasks, fixtures and binary
   criteria, and freezes them.
6. `screen-harness` builds the opt-in task that runs the screen and scores it.
   An adversarial review challenges it before the screen runs.
7. The node `writing-review` reviews the writing folder.
8. The node `hook-checks` changes the skill form for the two hook checks of
   Linkuistics/Ravel#8, and then builds the checks.
9. The nodes `requirements-review`, `research-review` and
   `engineering-review` review those folders, in that order. Between the
   first two, `explicit-terms` changes the clarity reviewer's instructions
   and the writing rule on project terms. It applies the owner's rule on
   explicit words.
10. `screen-run` runs the regression screen on the final text of the four
    screened skills, and reports. When the rule move of `looper-review`
    later changes a screened skill, `looper-changes` cuts a run of that
    skill's part of the screen.
11. The node `looper-review` reviews Grove's core skills. Its design leaf
    moves four rules out of them.
12. The node `design-review` reviews the design folder.
13. `skill-findings` records the findings on TestAnyware, superpowers and
    Quint, and edits none of them.
14. `clarity-kind` turns the clarity reviewer into a purpose-built kind.
15. `skill-renames` puts a new name for each existing skill to the owner, by
    the owner's rule for names. Then it applies the renames before the
    release. `looper-decisions-k100` holds the rule.

Three skills are too large for one session: `technical-communication`,
`grove` and `model-led-development`. In their folder nodes, conversion
leaves come before the cleanup leaves of the skill.

The six folder nodes are the working increments. Each folder's leaves share
its snapshot commit, its conformance manifest and its sitting. The screen's
leaves stay flat, because they sit at three points of the order.

## The cleanup protocol

Every folder node holds cleanup leaves, then one sitting, then one
application. These rules bind each of them.

**A cleanup leaf (`impl`)** makes its skills clear and easy for a person to
read and understand. Passing the sentence rules is not enough.

1. Read the shared instructions of the clarity reviewer before any edit.
2. Convert each skill whole, by the writing rules, before any other edit of
   that skill. Each file converts as its own change. The checker passes, or
   a marked departure accepts each finding. Conversion leaves convert a
   skill that is too large for one session. Its cleanup leaves start after
   the last of them, and they convert no file.
3. Keep the words of a quotation of a person and of a licence text. Convert
   upstream prose too, and change its provenance comment to "adapted".
   Merge upstream content into our own skills where it fits. A skill need
   not keep an upstream file, its name or its boundaries. Keep each licence
   notice and provenance comment, because each licence requires them. The
   writing sitting's running log holds the owner's direction.
4. When a reworded statement is pinned, change its row in the folder's
   conformance manifest in the same change. Add the retired wording to the
   folder's list of removed paraphrases.
5. Write the record of intended semantics of each skill, in
   `skills/<folder>/docs/semantics/<skill>.md`. The record states what the
   skill makes an agent do, not do and be free to do. It names the snapshot
   commit with the original path. It also names the Grove commit that the
   skill came from, and any upstream that it adapts.
6. Make the edits that are not substantive. Question 9 of
   `review-method-k29` defines a substantive change.
7. List each substantive change as a proposal, and do not apply it. Write it
   in `skills/<folder>/docs/semantics/proposals.md`. A proposal gives the
   original text, the proposed text, the reason and the axis that it serves.
8. As the last act of the work, cut the review with `leaf-insert` on the next
   sibling entry. The review then runs before the sitting. Its kind is
   `review-impl`, and its slug is the cleanup's slug.

Meaning wins over a rule. Meaning includes the behaviour that the skill
produces. Where a rule would weaken that behaviour, keep the wording and mark
a departure.

**Explicit words instead of defined terms.** The owner's general rule of
5 December 2026 binds every cleanup. When a term is unclear, a cleanup
replaces it with a more explicit word, and it does not add a definition. It
keeps a coined term only when no explicit word does the job, and the record
states the reason. Names that Grove's core uses in its commands, such as
"leaf" and "node", change only in the cleanup of Grove's core. Lesson L132 of
`launcher/docs/documentation-lessons.md` holds the rule and the owner's words.

**The review body** names the cleanup's handle under `**Reviews:**`. It gives
the original text (the snapshot commit and path), the cleaned-up text, the
record of intended semantics as the contract, and the proposals. It states
the specific doubt. It gives no conclusion of the producer: no claim that the
meaning survived, and no list of the changes that the producer judged not
substantive.

**The review (`review-impl`)** judges the three axes: clear for a person,
effective for the LLM and good for the skill's purpose. It looks for changed
behaviour and for intended semantics that the new text no longer carries. It
also looks for a record that misstates the original, new ambiguity, and broken
references, resources, provenance or licences.

A fresh subagent receives only
the cleaned-up skill and the shared instructions. It explains the skill in its
own words and marks each passage that a person could misread. The reviewer
compares that explanation with the record. An unflagged substantive change
joins the proposals. Its report labels axis 1 as judged by a model that reads
for a person, by lesson L41.

**The sitting (`requirements`)** puts every proposal of the folder to the
owner in one sitting, after every review of the folder. Its running log
records each decision in the owner's words.

**The application (`impl`)** applies the approved changes, and nothing else.
It brings each record of intended semantics into line with them, and the
folder's checks pass. An approved proposal needs no second review unless the
owner changed its text.

## Pointers

- Issue 6, step 7 and its acceptance criterion on representative skills.
- The running log of `review-method-k29` holds the method.
- The running log of `review-plan-k30` holds the reasons for this cut. The
  running log of `review-plan-k109` holds the changes that its review caused.
- The clarity reviewer draws on `launcher/docs/documentation-lessons.md`,
  Linkuistics/Ravel#8, Grove's teaching and exchange rules and the writing
  rules.
- This review covers the language review of Linkuistics/Ravel#7, for Grove's
  core and for DesignSkills. Issue 7 can close when the review finishes.
- `decomposition-design` stays out of the review. Linkuistics/Ravel#9 applies
  the review's rules when it revises the skill.
- PersonalSkills keeps its own repository, and this node does not review it.

## Notes

- The owner's word for Grove's spine, the skill `grove`, is "the common
  skill". The running log of `requirements-decisions-k84` holds the owner's
  words. `looper-review-k71` promoted this note when it closed.
- Questions 5 and 9 of `review-method-k29` make the screen measure the final
  text. So a later leaf that changes the text of a screened skill cuts a run
  of that skill's part of the screen. `screen-rerun-k190` and
  `tc-screen-rerun-k198` show how such a run goes, and each amends the
  report of `screen-run-k70`. The screen keeps its frozen identifiers. A
  renamed folder or skill maps to them in `harness.py`, as the constant
  `COMMUNICATION` does.
- **One exception for the names agreed in `skill-renames-k178`.** Skip
  the real rerun for a screened skill only when both checks pass. In a
  comparison copy, reversing just the approved name and path substitutions
  restores that skill's files byte for byte. Ravel delivers the same skills
  under their new names and each load reaches the same target. Keep the
  automated checks and the adversarial review. A broken load needs repair.
  For any further change to a screened skill's instructions, the usual
  rerun rule above applies. The checks cannot show whether a name alone
  changes a model's behaviour.
- When a decision record or a spec will hold a decision, a sitting asks for
  the choice and the owner's sentence in one plain message. A dialog with
  options returns only the chosen option. Lessons L144 and L150 of
  `launcher/docs/documentation-lessons.md` hold the evidence.
  `sentence-in-plain-message-k207` adds the rule to
  `asking-a-person-to-decide`. `design-decisions-k106` added this note.
- The shared instructions of the clarity reviewer are now `reader.md` in
  `skills/communication/plugins/communication/skills/grove-clarity-review/`.
  The protocol above means that file. `docs/clarity-reviewer.md` in the same
  folder now holds only the sources and the evidence, for maintainers.
  `clarity-kind-k74` moved the instructions and added this note.
