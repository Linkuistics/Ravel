# reply-checks-k138

**Integrates:** `reply-checks-k137`

## Goal

Triage the implementation review of `reply-checks-k82` and apply the findings
that meet the agreed acceptance and material-risk threshold.

## Context

- Read the findings from the commit of `reply-checks-k137`, then inspect the
  artifact and the owner's decisions. The review body carries the source
  coordinates and the limits of its evidence.
- The producer is `reply-checks-k82`, commit `905c3c18`, with its preceding
  conversion `7de77d21`, against `cae056d1`.
- The writing sitting is `writing-decisions-k78`. The hook contract is in
  `launcher/docs/specs/skill-discovery.md`.

## Done when

- Each review finding is classified against the source and agreed contract.
- Valid, actionable findings are repaired. Accepted trade-offs and rejected
  findings have their reasons recorded.
- The implementation, skill, spec and semantics record agree with the settled
  outcome. Any substantive departure from the owner's decisions goes to the
  owner as a proposal rather than taking effect silently.
- Appropriate counterexamples and the required writing-pack and root checks
  have executable verification evidence.

## Notes

The review was inspection-only and ran no test, build, lint or format command.
Its concrete inputs are source-derived cases for this session to assess.
Its supplementary clarity observations do not enlarge the acceptance bar.

## Decisions (running log)

**Each of the four findings reproduces, and each is a real issue.** A script
ran the inputs of the review against `ste-lint.py` at `f9ef6cbb`. The state
diagram `A1 --> B2` and the lone state `A1` gave no finding. The flowchart
label `x["Use ] before A1"]` gave no finding. The D2 class label `A1` gave no
finding, and the hidden key `B2` gave one.

The log failed too. The script logged a turn of a prose text and a text of
four equal code spans. The log wrote one record, and the correction after the
block took `seq` 2, not 3. So each finding breaks an owner decision: question
7 for the log, and question 12 for the three diagram cases. None of them asks
for a redesign, so this session repairs all four.

**Finding 1: a text that the human sees always gets a record.** Question 7
says that the hook scores each text that the model showed the human. Each
text gets its own record. A text that holds only code is such a text. It now
gets a record with `words` 0, `hard` 0 and `per_100` 0.0. Only a text that is
empty or holds only white space writes no record, because the human sees
nothing.

This repair follows the owner's decision, so it needs no proposal. Version 1
wrote no record for a reply without prose words. So an analysis that follows
the series of version 1 keeps the marked records with prose words.

**Findings 2 to 4: the reader of labels now reads what the box shows.** The
reader gained a reader for Mermaid state diagrams. A state shows its name,
unless a description, an alias or the shape of a choice, a fork or a join
replaces it. The start and the end, `[*]`, show nothing.

A quoted flowchart label now ends at its closing quote. A D2 box without its own label shows the
label of the last class that it applies, and an unused class shows nothing.
The statement cut of the D2 reader now skips a `;` inside square brackets, so
`class: [a; b]` stays one statement.

These repairs follow question 12, so they need no proposal. The review cites
Mermaid's reference for the rule that a description replaces the name of a
state. This session follows that citation and did not render a diagram.

**The repairs add no false alarm in the repository.** A script ran the old and
the new reader over 138 diagram sources and fenced diagrams. Only the review's
own examples gained findings. The other changes of labels were corrections.
The state reader no longer reads `[*]` as text, and the D2 reader no longer
reads `start]` out of `class: [leaf; start]`.

**The documents now match the repairs.** The spec, the user guide, the record
of intended semantics and the skill's punctuation reference described the old
omission of a text without prose words. Each now states the record with 0
words. The spec and the record of intended semantics describe the new diagram
readers. The skill's own text already promised one record for each text, so it
did not change.

**The clarity observations stay optional.** The review marks them as
supplementary. The docstring of `log_turn` changed in the repair, so it now
says that the stop held the end of the turn. The other observations stay for
later wording work.

**Verification.** The checker's self-test holds a case for each finding, and
the reproduction showed that the old reader fails those inputs. The writing
pack's check and the root task `check:pack-form` pass. Each stage of the root
check passes alone, the launcher with 922 tests.

Two full runs of the root check failed in launcher timing tests, a different
test in each run, while the load average was near 17. The first failed test
passed alone five times, and the launcher's whole suite then passed. The root
regression-screen test refuses a working tree that changes a screened skill,
so it runs after the commit.
