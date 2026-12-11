# grove-integrate-review-design: intended semantics

This record states what the skill `grove-integrate-review-design` makes an
agent do, what it forbids the agent, and what it leaves the agent free to do.
The agent is a session of Grove's `integrate-review-design` kind. A review
compares each cleanup of the skill with this record. A change that would make
the record false is substantive, and the owner decides it.

The cleanup `design-kinds-k105` converted `SKILL.md` by the writing rules, as
its own change. It then added an opening and explanations of Grove's terms,
in the words of the cleaned skills of the requirements and engineering
folders. It replaced "the spine" with "the common skill that every kind
loads". It changed no rule.

## Sources

- **The original text.** The snapshot commit `0a294100` holds it, at
  `skills/design/plugins/design/skills/grove-integrate-review-design/SKILL.md`.
  That commit is the second merge stage's snapshot of DesignSkills. No commit
  changed the file between the snapshot and this cleanup.
- **Grove.** The skill came from
  `plugins/grove/skills/grove-integrate-review-design/` in Grove commit
  `c800d311a541b02237f06b5a9b5ddba4c2993765`. The pack's `README.md` names
  that commit.
- **Upstream.** The skill adapts no upstream prose.
- **Dependencies.** The skill loads the `grove` skill, Grove's common skill in
  `skills/looper`. It sends the session to `references/integrate-review.md` in
  that skill, which holds the procedure of the five `integrate-review-*`
  kinds.

## Purpose and when the skill applies

The skill makes an `integrate-review-design` session triage the findings of
one `review-design` leaf and apply the real ones. The description in the
front matter says the same in plain words, since `design-changes-k107`
applied the plain description that the owner approved in
`design-decisions-k106`. It says that the session checks each finding and
applies the findings that are real.

A session applies the skill when a Grove mandate names it, or when it runs an
`integrate-review-design` session in a Grove working tree.

## What the skill makes the agent do

- The session loads the `grove` skill. Then it reads
  `references/integrate-review.md` in that skill.
- It uses the bare name `grove`, or the namespace under which the skill is
  actually installed. It assumes no namespace.
- When it cannot find or read the `grove` skill, it follows the launch
  prompt's rule for a missing kind skill.
- It takes the family procedure from `references/integrate-review.md`. That
  is the goal and the shared triage, and where the session reads the
  findings. It is also what each of the five may change, and what is too
  large for one session.
- It takes everything else from the common skill: the constraints, the
  bootstrap, and the execute, decompose, retire and commit procedures.
- The review that it integrates is the `review-design` leaf that its task
  body names by handle.

## What the skill forbids

The skill itself forbids nothing. `references/integrate-review.md` states what
each of the five kinds may change. The skill states none of the family
procedure a second time.

## What the skill leaves the agent free to do

The skill leaves nothing open beyond the family procedure.

## Reasons that the skill gives

The five `integrate-review-*` kinds share one procedure, so one file states it
and this skill only points to it.

## Names that changed

- "The spine" became "the common skill that every kind loads", the owner's
  word.
- "Triage" in the opening became "checks each finding ... and applies the
  findings that are real", as in `grove-integrate-review-impl`. The family
  paragraph keeps "the shared triage", the name of a part of
  `references/integrate-review.md`.
- The skill now explains a kind, a leaf and a handle.

## Open points

None. The family procedure in `references/integrate-review.md` belongs to
Grove's core. The review of the folder `skills/looper` covers it.

## Pinned wording

The folder's conformance manifest pins no rule of this skill. The family's
rules are rows of Grove's core manifest, and the cleanup changed none of
them.
