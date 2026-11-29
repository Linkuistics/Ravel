# tc-core-k123

**Integrates:** tc-core-k122


## Goal

Triage the findings of the review of the first half of
`technical-communication`. Apply the corrections that meet the acceptance
and material-risk bar. The writing sitting then has an accurate record and
proposals to decide.



## Context

- Read the findings from the commit that names `tc-core-k122`. The report
  includes the fresh clarity reader's explanation and marked passages.
- The reviewed producer is `tc-core-k75`, commit
  `79acd6fd241dcabc36b8244defe45d006b3a5833`.
- Its seven prose files are in
  `skills/writing/plugins/writing/craft/technical-communication/`.
- The record and proposals are in `skills/writing/docs/semantics/`.
- The original is commit `bfe85a9e`, under
  `packs/writing/plugins/writing/craft/technical-communication/`.
- The producer's `Done when`, issue 8 and questions 9 and 13 of
  `review-method-k29` remain the contract.

## Done when

- Each finding has a source-backed classification against the agreed bar.
- The surviving corrections are applied and verified through the relevant
  project tasks. The record describes the original behaviour faithfully.
- Each substantive change remains a proposal for the owner. No proposed
  policy or hook change is applied before the sitting.
- Observations about the five other reference files are passed to the
  existing `tc-references-k76` cleanup, with their source pointers.
- Optional improvements remain optional, and any unresolved owner choice
  stays explicit in the proposals.

## Notes

The review commit carries the findings. This body does not repeat them.
This leaf owns each accepted correction and its verification. It is a flat
sibling immediately after the review, before any cleanup can move the
evidence. It directly serves the root brief's corpus-review acceptance.

## Decisions (running log)

The findings are in the message of commit `8b0b8d97`. Each finding below was
checked against the cleaned text at `79acd6fd`, the snapshot `bfe85a9e` and
the hook and checker code. Every defect in the skill text is inherited from
the snapshot.

- **F1 is a real issue in the record.** The record's conversion bullet omits
  the exit of step 1 in "Existing documents": a clean check, or departures
  for each finding, allows the edit with no conversion. The record also says
  that the switch removes the instruction, but `SKILL.md` keeps text that a
  running session holds until it ends. The record now states both.
- **F2 is a real issue in the record, and an open owner choice.** The record
  dropped the condition of the second sentence in `procedures.md`, "when the
  result of the action follows at once". The record now keeps the condition,
  its unclear meaning and the broader statement in `sentences.md`. A new
  proposal puts the resolution to the owner.
- **F3 is a contract stated unclearly, and a gap in the record.** `SKILL.md`
  calls a marker with no reason invalid, but `on` takes no reason, and the
  checker accepts a bare `on`. The marker paragraph now states that
  exception, which is not substantive. The record now gives the effect of
  each marker, from `SKILL.md` and `analyse` in the checker.
- **F4 is a real issue in a proposal.** The proposal on upstream prose kept a
  directory exemption and called it agreement with question 13. The owner's
  question 13 has no such exemption. The proposal now removes upstream text
  from the list, and it offers the directory exemption as an explicit
  departure for the owner.
- **F5 is a real issue in a proposal.** `gate_message` returns nothing for a
  clean check. So "When no hook reports findings after a write" would ask for
  a rerun after each clean gated write. The proposal now recommends the
  predicate of `SKILL.md`, a session with no gate message, and it states the
  per-write option with its cost.
- **F6 is a real issue in a proposal.** The proposed scope of "After the step"
  dropped irreversible steps outside the four classes, such as a payment,
  which `safety.md` names. The proposal now keeps irreversible steps and adds
  the four classes.
- **F7 is a real issue in two examples.** "Read the failing test, then list
  its inputs" joins two actions in sequence, which `one-action-per-step`
  forbids. The long-sentence example drops "about" from "about 30 seconds",
  which costs a hedge. Both examples now agree with their rules. No rule
  changes, so the edit is not substantive.
- **C2, C4 and C5 are one open owner choice.** The checkpoints of "Existing
  documents" leave three questions open. Does the clean check include a read
  for the rules at level `none`? Does a session without commits stop only
  after a conversion? What does "allow it" authorise? Each answer adds or
  removes a checkpoint, so a new proposal puts them to the owner.
- **C3 is a contract stated unclearly.** Step 2 said "Rewrite the whole
  document" before step 3 limits it. Step 2 now points to step 3, and the
  thresholds stay.
- **C6 is a real but small issue in the instruction.** Its short form of a
  departure omits the condition that no wording keeps both the rule and the
  meaning. The instruction is screened text with a budget, so a new
  proposal carries it.
- **C7 is part of F5.**
- **C8, C9 and C12 need no change here.** C8 is optional navigation polish.
  C9's precedence pointer already gives the governing order. C12 is the
  defect that the safety proposal already carries, now corrected by F6.
- **C13 to C18 go to `tc-references-k76`.** Its body now names them, with
  their source pointers.
- **C19 to C21 are optional comment polish in the scripts.** They are not
  obligations of this grove. A later pass over the scripts can take them from
  the review commit.
