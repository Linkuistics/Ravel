# review-plan-k109

**Integrates:** review-plan-k108

## Goal

Triage the findings of the corpus-review planning review, and reconcile the
planned subtree with its agreed contract. Apply findings that meet Grove's
acceptance and material-risk threshold.

## Context

- Read the findings from the commit of `review-plan-k108`, not a restatement
  in this task. It reviews planning commit
  `38066e026e5f1ea9d9c21f301f6b53980363e747`, produced by `review-plan-k30`.
- The running logs of `review-method-k29` and `grove-move-k54`, and the
  completion conditions of `review-plan-k30`, are the contract.
- The corpus-review brief and its subtree are the artifact to reconcile.

## Done when

- Each finding is verified against its cited source and classified as an
  unclear contract, a real issue, a visible trade-off or noise.
- Actionable findings are resolved in the plan within this session's remit.
  The running log states the disposition and evidence for every finding.
- Any decision that needs the owner follows Grove's human-input procedure;
  existing agreed acceptance stays binding until the owner changes it.
- The resulting order and leaf boundaries are checked against the root brief.

## Notes

- This leaf changes the plan. It does not perform the planned skill cleanups
  or run the real regression screen.
- Preserve the reviewed artifact in history. The review findings remain in
  the review's own commit.

## Decisions (running log)

**F1 is a real issue, and the plan restores the agreed boundary.** Question
13 of `review-method-k29` states that a skill's conversion is its own change,
before any other edit of that skill. Step 2 of the protocol made the file the
boundary instead. So `tc-core` would edit the skill while the files of
`tc-references` were still unconverted. A non-substantive cleanup edit can
also cross files, for example when it removes a repeated statement. Such an
edit would mix a change of meaning into unconverted text.

The three split
skills hold about 14,000, 24,000 and 12,500 words, so no session converts one
whole. Eight `impl` conversion leaves now come before the split cleanup
leaves, with the same file sets. They are `tc-core-conversion-k110`,
`tc-references-conversion-k111`, `spine-loop-conversion-k112` to
`spine-documents-conversion-k115`, `model-led-core-conversion-k116` and
`model-led-references-conversion-k117`. Step 2 of the protocol, the three
node briefs and the eight cleanup leaves now state the order.

This session reads "its own change" as conversion-only changes that all
precede the other edits. A single change is impossible at these sizes, and
lesson L51's reason holds for this reading. The plan restores the owner's
decision, so it needs no owner input. The cost is eight sessions. The
cleanup's review compares the snapshot text with the cleaned-up text. So it
covers the conversion, and a conversion leaf cuts no review.

**F2 is a real issue, and later changes go back through the screen.**
`core-rules-move-k94` sets no limit on the receiving skill.
`writing:grove-draft` and `writing:technical-communication` are both
plausible recipients of the figure rule or the exchange rules.
`looper-changes-k101` performs the move after `screen-run-k70`. So the
screen could report an intermediate text as final, against questions 5 and 9.

The fix keeps the order and adds an explicit route back. The design states
whether a recipient is screened and what the re-run costs. When the
application changes a screened skill, it cuts a `screen-rerun` leaf, which
amends the report.

A run of the draft stage pins one Grove spine for both
variants, as question 3 requires. The report names that commit and any moved
rule that the pin repeats or leaves out. Limiting the recipients instead
would narrow a design that the owner agrees. Moving the screen after the
looper node would spend the screen's control on an unchanged spine.

**F3 is a visible trade-off, accepted.** Questions 3 and 4 give the screen's
texts, fixtures and criteria to the planning leaf. `review-plan-k30` gave
them to `screen-fixtures-k63`, which runs before any cleanup. Grove lets a
leaf hand a session-sized slice to a sibling. The agreed acceptance is
unchanged: exact texts, offline fixtures, binary criteria and a freeze before
the first session. The freeze is earlier than the method requires.

The
`impl` kind fits the work, because it writes fixtures and scoring scripts. So
the change concerns which leaf writes the inputs, not what the owner chose.
The leaf now records this classification, and the owner can still move the
work.

**The tree passes the check against the root brief.** The conversion leaves
serve the root condition "Corpus review", through question 13. Each produces
converted text that its cleanup leaf consumes, so no chain produces only
more chain. The screen's re-run serves the same condition. It exists only
when a screened text changes after the screen. The order stays writing, hook
checks, requirements, research, engineering, screen, looper, design, then the
findings and the kind.

**This integration gets no review of its own.** The changes restore an
agreed boundary and add a conditional route. Neither is a redesign that
needs an independent challenge.
