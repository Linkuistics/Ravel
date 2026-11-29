# editorial-skills-k127

**Integrates:** editorial-skills-k126

## Goal

Triage the findings of the review of the editorial skills and the walkthrough
skill. Apply the findings that meet Grove's acceptance and material-risk bar.
The findings are in the commit of `editorial-skills-k126`, not in this body.

## Context

- The producer is `editorial-skills-k77`, ending at commit `762faa88`.
- The original is snapshot `bfe85a9e`, under
  `packs/writing/plugins/writing/`.
- The six cleaned-up skills are under `skills/writing/plugins/writing/`.
  They are the editorial family, the four editorial stage skills and
  `writing-code-walkthroughs`.
- Their records and proposals are under `skills/writing/docs/semantics/`.
- The shared clarity instructions are `skills/writing/docs/clarity-reviewer.md`.
- The review commit separates material findings, proposed owner choices and
  optional clarity observations. Its evidence is inspection, not a new trial.

## Done when

- Each finding has a source-based disposition under the integration procedure.
- Each surviving correction is applied and verified. The skill text, its
  record and any pinned wording agree.
- Substantive choices remain proposals for `writing-decisions-k78`. No new
  policy is applied in the name of clarification.
- The relevant checks pass, and their evidence states what each establishes.

## Notes

This is one bounded integration before the writing sitting. It directly
serves the root's reviewed-corpus acceptance. Optional polish creates no new
review or evaluation campaign. The closed behavioural-acceptance decision for
the walkthrough skill remains outside this task's scope.

## Decisions (running log)

The findings are in the message of commit `e7f5fabc`. Each finding below was
checked against the producer text at `762faa88`, the snapshot `bfe85a9e`,
question 9 of `review-method-k29` and the spine in `skills/looper`.

- **F1 is a real issue.** The conversion `19c98740` split the second sentence
  of the walkthrough description, and it added the words "It applies".
  Question 9 counts a changed description as substantive. The cleanup did not
  propose the change. The walkthrough record also called it a change with the
  same words. The description is now the snapshot text again. A new proposal
  puts the split to the owner. The record now states what happened.
- **The restored description keeps one checker finding.** The checker reports
  `long-sentence` for its second sentence. A sample run showed that no marker
  accepts a finding in front matter. A marker before the front matter, inside
  it or after it changed nothing. No project task runs the checker on this
  file. The record and the proposal state the finding. A marker that reaches
  front matter would be an optional later change of the checker.
- **F2 is a real issue in a proposal.** The three destinations cover a defect
  of the next stage, of a later stage and of an earlier stage. None covers a
  doubt about the current stage's own class. `proof` also corrects every
  class, so "it may not correct your class" is false when the next stage is
  `proof`. Both gaps are inherited. The proposal now exposes the
  current-stage case as an owner choice, and it qualifies the claim about the
  next stage. The family record keeps the gap as an open point. The skill
  text does not change.
- **F3 is a real issue in a proposal.** The spine's execute procedure keeps
  the session open while it waits for required input, and it forbids both
  end signals while the session only waits. The stop proposal ended the
  session instead. Its reason claimed to restate the current procedure. The
  proposal now restates that handoff. Ending the session is no longer
  proposed.
- **F4 is a real issue in the record.** An orientation omits the fragments,
  and the claim ledger is conditional on a large walkthrough. The increment
  steps still compare bytes and update both ledgers without a condition. The
  conflict is inherited. The record now exposes it, and a new proposal puts
  one reading to the owner. The skill text does not change.
- **F5 is a real issue in the record.** The draft record said "current
  against the sources". The skill and the snapshot say "not stale without
  notice". The record now keeps that qualifier.
- **The draft's new sentence on settled charters is a real issue.** The
  conversion turned the snapshot's conditional into "A drafting session can
  treat these two charters as settled by the brief". That reads as a
  permission, and the next sentences condemn it. The sentence is now a
  condition again, as in the snapshot. The rule does not change, so no
  proposal is needed.
- **The other marked passages are optional polish or need no change.** "No
  leaf waits behind you" restates the snapshot's "nothing is queued behind
  you", and the exception for `leaf-insert` follows it. The other passages
  depend on the loaded `grove` and `editorial-family` skills, or they ask for
  more local explanation. None changes a rule or blocks acceptance. A later
  pass can take them from the review commit.
- **The other proposals stay as they are.** The review found that the
  correction-run proposal, the art proposal, the four descriptions and the
  two walkthrough proposals each expose their choice.
- **The walkthrough record now keeps the child's place.** The record said
  that the small case of notation has "one child". The skill says "one child
  inserted elsewhere in reader order", with its recursive expansion. The
  record now says the same, so a later review keeps what the case must show.
- **Verification before the commit.** `task check` in `skills/writing`
  passed: the checker's self-test, the hook lint and both conformance runs.
  The root `task check` passed each step through `check:pack-form` and the
  screen's own tests. Then `check:regression-screen` refused, because the
  working tree changed `grove-draft`, a screened skill, with no commit. The
  earlier integrations met the same prerequisite. That step and the two
  Universal Grammar checks run after the commit. The checker reports no hard
  finding in each edited file, except the documented `long-sentence` finding
  on the restored walkthrough description. These checks establish the form
  and the pinned wording. They do not measure clarity for a person or the
  effect on a model.
