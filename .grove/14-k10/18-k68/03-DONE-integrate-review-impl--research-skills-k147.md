# research-skills-k147

**Integrates:** research-skills-k146


## Goal

<!-- tc: depart long-sentence because the review session wrote this charter, and the integration keeps its words -->
Triage the findings of `research-skills-k146` against the research cleanup's
contract. Apply the repairs that meet the acceptance and material risk
threshold, so the owner can decide the research proposals from a reviewed
cleanup.



## Context

- Read the findings from the commit that retires `research-skills-k146`.
  This task's body does not substitute for that report.
- The reviewed producer is `research-skills-k86`, commit `d4ca67025d02`.
  Its task and the research node's brief give the original snapshot, the
  cleaned-up files, the semantic records and the proposals.
- Follow the cleanup protocol of `corpus-review-k10` and the owner's test
  of a substantive change in `review-method-k29`.
- The sitting `research-decisions-k87` follows this integration. The owner
  decides changes of policy, and this integration does not approve them.

## Done when

- Each finding is verified against the source and classified as an unclear
  contract, a real issue, a visible trade-off or noise.
- Necessary repairs preserve the agreed semantics, and the skills, semantic
  records and proposals agree. Any intended substantive change stays a
  proposal for the owner. Optional polish creates no new obligation.
- The research folder's checks and root `check` pass, with the results
  recorded. Report adverse evidence and limits honestly.

## Notes

This is one bounded integration beside the review, before the sitting. Its
purpose is the root brief's consistent, reviewed skill corpus. Rejecting a
finding is an ordinary outcome. A further adversarial round needs a concrete
change or new evidence that warrants independent challenge.

## Decisions (running log)

- **F1 is a real issue, and this session repaired it.** The review's commit
  `9b41d4f9` holds one finding. The originals at `2136d0de` mark the research
  kinds and the combiner "AFK". Grove's glossary (`looper/CONTEXT.md`, "HITL /
  AFK") and the common skill say that this mark predicts and does not permit:
  any kind may stop and ask a person. The cleanup's sentence "no person
  answers the session's questions while it runs" made the prediction an
  absolute. No proposal flagged that change, so it was an unannounced change
  of behaviour.
- **The repair restores the original meaning, and it proposes nothing.** Both
  skills now say that the session normally runs without a human. They add
  that, like every Grove session, it may still stop and ask a person, as the
  `grove` skill allows. These words replace "AFK" under the owner's rule on
  explicit words, with the whole meaning of the term. The research-family
  paragraph keeps its last sentence unchanged, because option A and option B
  of proposal 2 replace that sentence.
- **The records and proposal 2 agree with the skills.** Both records now say
  "normally runs without a human". Each lists the permission under "What the
  skill leaves the agent free to do", and each table of changed names shows
  the new wording. The "Original text" quotation of proposal 2 shows the
  repaired paragraph.
- **Verification.** The writing checker reports no hard finding on the five
  edited files. Its one advisory finding, on line 102 of the research-family
  record, is outside the repair. A search for "no person answers" finds five
  copies in the producer's commit `d4ca6702` and none in the working copy.
  `task check` in `skills/research` passed, alone and with Grove's core. The
  root `task check` exited 0, after the last edit of a checked file.
- **Limits.** The review ran no checks, so these results are the first
  independent run on the repaired text. No fresh reader reread the repaired
  sentences. The repair restores the wording of an existing rule and changes
  no behaviour, so this session cuts no new adversarial round.
