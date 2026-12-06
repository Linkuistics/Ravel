# grove-prototype: intended semantics

This record states what the skill `grove-prototype` makes an agent do, what
it forbids the agent, and what it leaves the agent free to do. The agent is a
session of the `prototype` kind. A review compares each cleanup of the skill
with this record. A change that would make the record false is substantive,
and the owner decides it.

The record states the rules of the text after the application
`engineering-changes-k93`. That text comes from the original, the snapshot
that the section "Sources" names. The cleanup of `coding-styles-k89` converted
the text by the writing rules. Then it added an opening and explanations of
Grove's names, and it replaced some words with more explicit ones. The section
"Names that changed" lists them. The cleanup changed no rule.

The owner then approved one change for this skill, a plain description. The
section "Changes that the owner approved" states it.

## Sources

- **The original text.** The snapshot commit `9d1911bf` on `main` holds it,
  at `packs/engineering/plugins/engineering/skills/grove-prototype/SKILL.md`.
  That commit holds the trunk of the EngineeringSkills repository at commit
  `55aff4acbd58c9d27837d3496bb97b08b216b258`, unchanged.
- **Grove.** The skill came from `plugins/grove/skills/grove-prototype/` in
  Grove commit `d65914d57015d88924edf5dc9d22df467ff82264`. The pack's
  `README.md` names that commit, and it says that the move changed the
  opening paragraph of each kind skill.
- **Upstream.** The skill adapts no upstream prose.
- **Changes before the application.** The move from `packs/` to `skills/`
  renamed the file, and it changed no byte. Then `coding-styles-k89` converted
  the text by the writing rules, and it cleaned the text up.
- **Dependencies.** The skill loads the `grove` skill, Grove's common skill in
  `skills/looper`.

## Purpose and when the skill applies

The skill makes a `prototype` session build a cheap, deliberately throwaway
artifact. A human reacts to the artifact, and the reaction is the
deliverable. The description in the front matter says the same.

A session applies the skill when the launch prompt names it, or when it runs a
`prototype` session in a Grove working tree. The original said "a grove
mandate" for the launch prompt.

## What the skill makes the agent do

- The session loads the `grove` skill. It uses the bare name `grove`, or the
  namespace under which the skill is actually installed. It assumes no
  namespace.
- When it cannot find or read the `grove` skill, it follows the launch
  prompt's rule for a missing kind skill.
- It takes from the `grove` skill everything that this kind does not own: the
  constraints, the bootstrap, and the execute, decompose, retire and commit
  procedures.
- The kind is marked HITL: it normally runs with a human, who reacts to the
  artifact.
- It builds an artifact to react to, not to ship.
- It puts its effort into getting the artifact in front of the human whose
  reaction the leaf exists to collect.

## What the skill forbids

- Polish is a defect. Effort that makes the artifact presentable is effort
  that does not reach the human.

## What the skill leaves the agent free to do

- The survival of the code is not the point. The skill leaves open what
  becomes of the artifact after the reaction. Grove's
  `references/integrate-review.md` says that the integration of a review of
  a prototype normally discards it.

## Reasons that the skill gives

- The reaction that the artifact provokes is the deliverable. So polish
  spends effort that the deliverable does not need.

## Changes that the owner approved

The owner approved one change on 6 December 2026, in the sitting
`engineering-decisions-k92`. Its running log holds the decision in the owner's
words. The description in the front matter now says what the session does, in
plain words. The original used "session kind", "the human reaction it
provokes" and "a grove mandate".

## Names that changed

The cleanup replaced these words with more explicit words, by the owner's
rule on explicit words. Each pair names the same thing.

| Original name | Name now | Where |
|---|---|---|
| "the shared spine" | "the common skill: the skill of every kind loads it first" | The paragraph on the `grove` skill |
| "(HITL)" | "normally runs with a human, who reacts to the artifact" | The paragraph on the kind |

The cleanup also added an opening paragraph, and an explanation of a grove, a
leaf and a kind. It kept "leaf", "kind" and "grove", the names that Grove's
core uses in its commands.

## Open points

None.

## Pinned wording

The folder's conformance manifest has the row `prototype-is-throwaway` for
this skill. It pins no phrase.
