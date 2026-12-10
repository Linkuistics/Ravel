# design-crafts-k204

**Integrates:** design-crafts-k203


## Goal

Triage the review of the three design craft skills from `design-crafts-k104`.
Apply the findings that meet the agreed acceptance bar, and record policy
choices for the design folder's sitting.



## Context

- Read the findings from the commit of `design-crafts-k203`. Its report holds
  the three fresh clarity reads and their limits.
- The producer's commit is `ca54ae7f`. The review task names its original
  files, semantics records, proposals, provenance and process-layer context.
- The cleanup protocol in the corpus-review brief and question 9 of
  `review-method-k29` govern which changes need the owner's decision.

## Done when

- Each review finding is independently verified and classified as an unclear
  contract, a real issue, an accepted trade-off or noise.
- Necessary repairs are made, and substantive policy choices are proposals
  for the already-planned sitting rather than silently applied rules.
- The semantics records agree with the resulting skills, and the appropriate
  project checks pass.
- Optional reader improvements are distinguished from work required for
  acceptance.

## Notes

This is the first integration of this cleanup. It directly serves the root's
corpus-review acceptance. The flat sibling placement keeps triage ahead of
intervening edits to the reviewed text. A fresh adversarial review is needed
only for a concrete change that warrants independent challenge again.

## Decisions (running log)

**The findings come from the review's commit.** The commit `c6b15aaa` of
`design-crafts-k203` holds four findings, F1 to F4, and 18 passages that the
three fresh readers marked, C1 to C18. This leaf checked each one against the
skill files at `ca54ae7f`, the three records and `proposals.md`. Question 9
of `review-method-k29` decides which corrections need the owner. A change to the
text of a skill that changes what an agent must do, must not do or may do is
a proposal. A correction that makes a record describe the unchanged skill is not.

**F1 is a real issue, inherited from the snapshot.** The audit line
"Destructive commands support `--yes` or `--force`" accepts `--force` as the
way to run without a prompt. Item 4 of `SKILL.md` gives `--force` a
different job: it overrides safety checks. A tool with only `--force` passes
the audit, although unattended use then turns off its safety checks. A change
of the line changes which findings an audit records. So it is a proposal for
the sitting, and the record lists it as an open point.

**F2 is a real issue, inherited from the snapshot.** Six short lines of the
audit reference leave out an exception or an option of `SKILL.md`. They are
the rule that each "no" is a finding, the line on colour and the line on a
remedy. The anti-pattern on exit codes and steps 1 and 4 of the refactor
complete the six. The anti-pattern on bare integers is the seventh, and the
identifier proposal takes it.

Each change changes which findings an audit records, so
one proposal for the sitting lists them. The record's audit section now says
that the short lines and the detailed rules differ.

**F3 is a contract stated inaccurately.** The record of `cli-tool-design`
turned two preferences and one "should" of item 1 into plain rules. It also
left out the condition of item 3, "for a program that reads the errors". The
record of `codebase-design` turned two preferences into rules, and it listed
"An architecture exercise for a short fix" as forbidden. The skill says only
"A short fix does not need an architecture exercise".

Each record now has the force and the scope of its source. The skill text
does not change, so this correction is not substantive.

**F4 is a real issue in the proposal itself.** The proposed audit line said "The
tool's own identifiers carry a prefix". Item 10 prefers a prefix, and an
unambiguous, stable UUID without one obeys it. The proposal now keeps the
preference as option A, and it offers a compulsory prefix as option B. It
also takes the anti-pattern on bare integers, and its reason no longer claims
a full agreement for option B.

**The reader marks of the audit reference join the proposals.** C4, C5 and
C7 to C10 are cases of F1, F2 and F4. C6 marks the line "Common errors name
their remedy" and step 3 of the refactor. Item 3 of `SKILL.md` lets an error
say that it has no remedy. So the F2 proposal takes both lines. The example
of a vague error in the anti-patterns is not a conflict, and it stays.

**Four reader marks become open points in a record.** C1 marks two orders of
priority in `cli-tool-design`, and C3 marks one spelling beside the aliases
of the refactor. C15 marks the dependency categories of `codebase-design`,
which overlap. Each is an inherited ambiguity of the original. None blocks
the acceptance of the cleanup, and this leaf derives no answer from the text.
So each record now names its ambiguity, and the sitting can take it up.

**The other reader marks stay as they are.** C11 is the existing proposal
for the description of `codebase-design`. C16 is answered by the merge
proposal, which keeps the placement rules of the process format. C2, C12,
C13, C14, C17 and C18 are optional improvements for a reader. In each, the
fresh reader still explained the rule correctly, and the source holds the
rule that prevents the misreading. They are not obligations of this
cleanup.

**The checks pass after the repairs.** The checker reports no hard finding on
the two records, `proposals.md` and this log. A script showed that the
proposals quote each original line of the audit reference word for word. Two
lines that they do not quote came back as not quoted. After the last edit,
the root `check` passed with exit 0, which includes the design folder's
conformance check, alone and in the aggregate, and `check:pack-form`. A
digest of every file under `skills/design/`, `target/` excepted, was the
same before and after the run.

No review names this leaf, and the environment holds no
`GROVE_PROVIDER_EVIDENCE`, so no `**Creator:**` line is written. Live
siblings remain, so no node closes.
