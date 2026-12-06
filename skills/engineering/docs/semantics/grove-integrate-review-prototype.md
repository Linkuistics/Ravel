# grove-integrate-review-prototype: intended semantics

This record states what the skill `grove-integrate-review-prototype` makes an
agent do, what it forbids the agent, and what it leaves the agent free to do.
The agent is a session of the `integrate-review-prototype` kind. A review compares
each cleanup of the skill with this record. A change that would make the
record false is substantive, and the owner decides it.

The record states the rules of the text after the application
`engineering-changes-k93`. That text comes from the original, the snapshot
that the section "Sources" names. The cleanup of `coding-styles-k89` converted
the text by the writing rules, with the wording of the converted
`grove-integrate-review-requirements`. Then it added an opening and
explanations of Grove's names, as the cleanup of that sibling did. The cleanup
changed no rule.

The owner then approved one change for this skill, a plain description. The
section "Changes that the owner approved" states it.

## Sources

- **The original text.** The snapshot commit `9d1911bf` on `main` holds it,
  at
  `packs/engineering/plugins/engineering/skills/grove-integrate-review-prototype/SKILL.md`.
  That commit holds the trunk of the EngineeringSkills repository at commit
  `55aff4acbd58c9d27837d3496bb97b08b216b258`, unchanged.
- **Grove.** The skill came from
  `plugins/grove/skills/grove-integrate-review-prototype/` in Grove commit
  `d65914d57015d88924edf5dc9d22df467ff82264`. The pack's `README.md` names
  that commit, and it says that the move changed the opening paragraph of
  each kind skill.
- **Upstream.** The skill adapts no upstream prose.
- **Changes before the application.** The move from `packs/` to `skills/`
  renamed the file, and it changed no byte. Then `coding-styles-k89` converted
  the text by the writing rules, and it cleaned the text up.
- **Dependencies.** The skill loads the `grove` skill, Grove's common skill in
  `skills/looper`. It sends the session to `references/integrate-review.md` in
  that skill, which holds the procedure of the five `integrate-review-*`
  kinds.

## Purpose and when the skill applies

The skill makes an `integrate-review-prototype` session triage the findings of
one `review-prototype` leaf, and apply the real ones. The description in the
front matter says the same in plain words. The session checks each finding of
one `review-prototype` session, and it applies the findings that are real.

A session applies the skill when the launch prompt names it, or when it runs
an `integrate-review-prototype` session in a Grove working tree. The original
said "a grove mandate" for the launch prompt.

## What the skill makes the agent do

- The session loads the `grove` skill. Then it reads
  `references/integrate-review.md` in that skill.
- It uses the bare name `grove`, or the namespace under which the skill is
  actually installed. It assumes no namespace.
- When it cannot find or read the `grove` skill, it follows the launch prompt's
  rule for a missing kind skill.
- It takes the family procedure from `references/integrate-review.md`. That
  is the goal, the shared triage and where the session reads the findings. It
  is also what each of the five may change and what is too large for this
  session.
- It takes everything else from the common skill: the constraints, the
  bootstrap, and the execute, decompose, retire and commit procedures.
- The review that it integrates is the `review-prototype` leaf that its task body
  names by its handle.

## What the skill forbids

The skill itself forbids nothing. `references/integrate-review.md` states
what is too large for this session. The skill states none of the family
procedure a second time.

## What the skill leaves the agent free to do

The skill leaves nothing open beyond the family procedure.

## Reasons that the skill gives

The five `integrate-review-*` kinds share one procedure, so one file states
it and this skill only points to it.

## Changes that the owner approved

The owner approved one change on 6 December 2026, in the sitting
`engineering-decisions-k92`. Its running log holds the decision in the owner's
words. The description in the front matter now says what the session does, in
plain words. The original used "session kind", "triage" and "a grove mandate".

## Names that changed

| Original name | Name now | Where |
|---|---|---|
| "the spine's" | "The `grove` skill, the common skill that every kind loads" | The paragraph on the `grove` skill |

The cleanup also added an opening paragraph that says what the session does.
It explains a kind, a leaf and a handle. It kept "leaf", "kind" and
"handle", the names that Grove's core uses in its commands. The load
instruction is still the first instruction.

## Open points

None. The family procedure in `references/integrate-review.md` belongs to
Grove's core. The review of the folder `skills/looper` covers it.

## Pinned wording

The folder's conformance manifest pins no rule of this skill. The family's
rules are rows of Grove's core manifest, and the cleanup and the
application changed none of them.
