# grove-review-prototype: intended semantics

This record states what the skill `grove-review-prototype` makes an agent do, what
it forbids the agent, and what it leaves the agent free to do. The agent is a
session of the `review-prototype` kind. A review compares each cleanup of the skill
with this record. A change that would make the record false is substantive,
and the owner decides it.

The record states the rules of the text after the application
`engineering-changes-k93`. That text comes from the original, the snapshot
that the section "Sources" names. The cleanup of `coding-styles-k89` converted
the text by the writing rules, with the wording of the converted
`grove-review-requirements`. Then it added an opening and explanations of
Grove's names, as the cleanup of that sibling did. The cleanup changed no
rule.

The owner then approved one change for this skill, a plain description. The
section "Changes that the owner approved" states it.

## Sources

- **The original text.** The snapshot commit `9d1911bf` on `main` holds it,
  at
  `packs/engineering/plugins/engineering/skills/grove-review-prototype/SKILL.md`.
  That commit holds the trunk of the EngineeringSkills repository at commit
  `55aff4acbd58c9d27837d3496bb97b08b216b258`, unchanged.
- **Grove.** The skill came from `plugins/grove/skills/grove-review-prototype/` in
  Grove commit `d65914d57015d88924edf5dc9d22df467ff82264`. The pack's
  `README.md` names that commit, and it says that the move changed the
  opening paragraph of each kind skill.
- **Upstream.** The skill adapts no upstream prose.
- **Changes before the application.** The move from `packs/` to `skills/`
  renamed the file, and it changed no byte. Then `coding-styles-k89` converted
  the text by the writing rules, and it cleaned the text up.
- **Dependencies.** The skill loads the `grove` skill, Grove's common skill in
  `skills/looper`. It sends the session to `references/review.md` in that
  skill, which holds the procedure of the five `review-*` kinds.

## Purpose and when the skill applies

The skill makes a `review-prototype` session read one prototype adversarially,
in a fresh context. The session inspects without changing anything, and it
produces findings and no fixes. The description in the front matter says the
same in plain words. The session reads the prototype without the conversation
that produced it, and it challenges it.

The skill restricts no evidence. `references/review.md` names what the session reads: the
producer's committed changes, the source, the requirements or specifications
and the recorded verification evidence. That file also asks whether the
prototype probes the question that it was built for. It says that the review
is not a code review.

A session applies the skill when the launch prompt names it, or when it runs a
`review-prototype` session in a Grove working tree. The original said "a grove
mandate" for the launch prompt.

## What the skill makes the agent do

- The session loads the `grove` skill. Then it reads `references/review.md` in
  that skill.
- It uses the bare name `grove`, or the namespace under which the skill is
  actually installed. It assumes no namespace.
- When it cannot find or read the `grove` skill, it follows the launch prompt's
  rule for a missing kind skill.
- It takes the family procedure from `references/review.md`: the goal, the
  deliverable, what a review may not do and what each of the five reads looks
  for.
- It takes everything else from the common skill: the constraints, the
  bootstrap, and the execute, decompose, retire and commit procedures.
- Its artifact is the prototype that the `prototype` leaf beside the review produced.

## What the skill forbids

The skill itself forbids nothing. `references/review.md` states what a review
may not do. The skill states none of the family procedure a second time.

## What the skill leaves the agent free to do

The skill leaves nothing open beyond the family procedure.

## Reasons that the skill gives

The five `review-*` kinds share one procedure, so one file states it and this
skill only points to it.

## Changes that the owner approved

The owner approved one change on 6 December 2026, in the sitting
`engineering-decisions-k92`. Its running log holds the decision in the owner's
words. The description in the front matter now says what the session does, in
plain words. The original used "session kind", "a fresh-context,
inspection-only adversarial read" and "a grove mandate".

## Names that changed

| Original name | Name now | Where |
|---|---|---|
| "the spine's" | "The `grove` skill, the common skill that every kind loads" | The paragraph on the `grove` skill |

The cleanup also added an opening paragraph that says what the session does.
It explains a kind, a leaf and a fresh context. It kept "leaf" and "kind",
the names that Grove's core uses in its commands. The load instruction is
still the first instruction.

## Open points

None. The family procedure in `references/review.md` belongs to Grove's core.
The review of the folder `skills/looper` covers it.

## Pinned wording

The folder's conformance manifest pins no rule of this skill. The family's
rules are rows of Grove's core manifest, and the cleanup and the
application changed none of them.
