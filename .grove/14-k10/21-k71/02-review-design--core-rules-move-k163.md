# core-rules-move-k163

**Reviews:** core-rules-move-k94

## Goal

Read the design of `core-rules-move-k94` adversarially, and report findings.
The design began as the move of four rules out of Grove's common skill. With
the owner, it grew into four layers of skills: communication, process, Grove
and Ravel. It also gives the persistent artifacts of a project one naming
grammar.

## Context

The artifact is the commit that names `core-rules-move-k94`. Read these files
of that commit against their parent:

- `docs/adr/skills-are-layered-by-subject.md`, which is new.
- `docs/adr/project-data-has-one-naming-grammar.md`, which is new.
- `looper/docs/adr/corpus-rules-have-one-owner.md`, with its new layer test
  and considered option.
- `looper/docs/adr/a-skill-states-what-binds-without-its-dependencies.md`,
  with its new paragraphs on directed loads of general skills.
- `docs/adr/the-product-components-are-peers.md`, with its pointer to the
  rename.
- The notes that the design added to the later leaves of this node and of the
  design folder's node.

The contract that the design must meet:

- The goal and the done criteria of `core-rules-move-k94` and of the node
  brief `_looper-review.md`.
- The running log of `core-rules-move-k94`. It holds the owner's decisions
  on questions 1 to 7, the owner's principles and the owner's restatement.
- The running log of `review-method-k29`, question 10 and its follow-up.
  They hold the owner's words about the rule move.

## Done when

- The review reports findings, each against the contract above, with its
  evidence and its weight against the acceptance threshold of the
  integration.
- It cuts an integration only when a finding is worth acting on.

## Notes

The producer has these specific doubts. Test each one, and look for defects
beyond them.

- Core's skills direct loads of general skills in other folders. The design
  makes the communication and process folders a required base, and the
  conformance run of core supplies them. Does that fit the pack contract's
  check of core alone, Grove's formula and the walk-away property of the
  dependencies record?
- The layer test asks whether a rule would still bind a session that runs no
  Grove task. Can a reader decide it for each of the 69 moved rows? Does any
  row have both subjects, such as the restatement rule, which names specs and
  decision records?
- Are the seams of the new skills at the right height and count? The design
  proposes three communication skills: asking a person to decide, figures and
  documents. The figure contract is part of the document contract.
- The design extends the conformance runner to the general skills of two
  folders. The pack contract says that general skills keep the checks of
  their own repository. Is the extension sound? Do the load predicates of the
  moved rows still mean something for a skill that binds sessions outside
  Grove?
- The design claims that only the draft stage's part of the regression screen
  runs again. Do the new loads or the folder rename change any other screened
  skill, or the records of the screen?
- The naming grammar keeps upper case for reserved words and for files with a
  name that never changes. Is that list complete, and is its principle one
  that a tool can apply?
- Are the two new records and the two reworked records a minimum coherent
  set? Do the layering record and the placement record overlap? Several
  documents cite the placement function's rules by number. Do those citations
  still hold?
- The charter rule has no text today, and the design leaves it to the sitting.
  Does the design still name a receiving skill for each of the four rules?
- The owner's restatement names Ravel's instructions as a layer. The design
  moves no Ravel text and states the boundary. Is that complete?
- No moved rule becomes always-on. Does a session outside Grove find the skill
  for asking a person to decide reliably by its description alone?
- Can `looper-changes` perform the whole move from the design, without
  deriving the design again?
