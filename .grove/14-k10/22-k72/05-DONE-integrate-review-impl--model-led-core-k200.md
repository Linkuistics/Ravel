# model-led-core-k200

**Integrates:** model-led-core-k199


## Goal

Triage the findings of the review of model-led-core-k102. Apply the findings
that meet the agreed acceptance and material-risk threshold. Read the report
from the commit of model-led-core-k199, and verify each finding against the
artifact and its sources. Reject unsupported findings explicitly.



## Context

- The reviewed artifact is the first half of model-led-development, at the
  commit of model-led-core-k102. Its semantic contract and proposals are in
  skills/design/docs/semantics/.
- The review's commit contains its findings, the independent clarity read and
  the limits of the evidence. It distinguishes changes introduced by the
  cleanup from inherited issues and proposed policy changes.
- Follow the corpus-review cleanup protocol. The integration owns repairs
  and their verification. The owner decides substantive changes in the
  design folder's sitting.

## Done when

- Each review finding has a source-based disposition against the acceptance
  and material-risk threshold.
- Accepted repairs preserve the agreed policy. Any substantive change stays
  a proposal for the owner.
- The semantic record and proposals agree with the resulting artifact, and
  the required checks pass after any repair.

## Notes

This sibling precedes the next cleanup because it consumes findings anchored
to the review's commit. It serves the root brief's corpus-review acceptance;
it adds no new artifact or review round.

## Decisions (running log)

**The findings come from the review's commit.** The commit of
`model-led-core-k199` holds five findings, F1 to F5, and eleven passages
that the fresh reader marked, C1 to C11. This leaf read the cited passages of
`looper/docs/formalism-findings.md` and `looper/docs/candidate-lessons.md`,
and the snapshot `0a294100`, to check each one.

**F1 is a real issue, and the cleanup introduced it.** The log's second
distillation says that entries 044, 045 and 046 are one for each Quint
model: the task tree, the finish protocol and the system lifecycle. The
synthesis gives 6888 s and 1209 s for the task-tree models alone. The nine
untagged findings are in entries 034 to 039 of Alloy's finish model. "One
tool's models" names a family across scopes, so it is wrong in those three
places. The repair names each scope, and the record's row for "column" states
both uses.

**F2 is a real issue.** Entry 045 gives `(1/k)^20` and never defines `k`.
The skill now says so, and it states the assumption under which the formula
holds. It calls the formula an estimate, not a measurement.

**F3 is a real issue, from the snapshot.** Candidate lesson 2 names three
different claims: the antecedent of `FN-32`, the guard of `FN-24.a` and the
consequent of `FN-28`. The repair of the recursive cycle was the repair of
`FN-28` alone. The trap's row now says so. The count of four and the rule
stay.

**F4 is a real issue.** The second, fifth and sixth questions and the
promotion example now say in ordinary words what an entry's kind, a
positioned name, a distinguished name and a promotion are. The words come
from entries 001, 002, 005, 014, 015, 018 and 021. No rule changed.

**F5 is an unclear contract.** Entry 045 says that the dial removes no
behaviour from the unfocused world, where every property is checked. The
focused instances narrow the world. Candidate lesson 3 says that a violation
found narrow is a violation wide, and that reachability is what makes a green
mean anything. The text now separates the two, and it says that a narrowed
green never shows that the wide world is green.

**Two reader marks get a factual repair.** C5: the trap "Satisfied by
construction" now says that the violation is unreachable, not the invariant.
C8: the idealisation list gains one example from entry 009, the 32-bit key
against the models' unbounded integers.

**The other reader marks stay as they are.** C1 and C10 are covered by the
two proposals. C3, C6 and C7 are F4 and F5. C2, C4, C9 and C11 are inherited
wordings. Each repair would change a promise, a routing rule, a stop or the
scope of the experiment rules. That is a change of policy, and none blocks
the acceptance of this cleanup. A later sitting can take them from the
review's commit.

**The log-location proposal now states its reason correctly.** Its option A
ends with "no session rewrites an earlier entry". The proposal said that this
rule came from the file. It does not, and the source log revised entry 045 in
place. The reason now says that the sentence adds a rule, and it lets the
owner take option A without it. The proposed text is unchanged.

**The references cleanup gets a pointer.** The review marked passages in
`routing-table.md` and `instruments.md`, which belong to
`model-led-references-k103`. That leaf's body now points to the review's
commit. It adds no task.

**The checks pass after the repairs.** Both copies of the checker report no
hard finding on `SKILL.md`, `keeping-a-log.md`, the record and the proposals.
The record marks one departure: "repair" and "correct" name different
actions, as in the skill. After the last edit, the root `check` passed with
exit 0, and the design folder's conformance held alone and in the aggregate.
No review names this leaf, and the environment holds no
`GROVE_PROVIDER_EVIDENCE`, so no `**Creator:**` line is written. Live
siblings remain, so no node closes.
