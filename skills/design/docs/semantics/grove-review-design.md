# grove-review-design: intended semantics

This record states what the skill `grove-review-design` makes an agent do,
what it forbids the agent, and what it leaves the agent free to do. The agent
is a session of Grove's `review-design` kind. A review compares each cleanup
of the skill with this record. A change that would make the record false is
substantive, and the owner decides it.

The cleanup `design-kinds-k105` converted `SKILL.md` by the writing rules, as
its own change. It then added an opening and explanations of Grove's terms,
in the words of the cleaned skills of the requirements and engineering
folders. It replaced "the spine" with "the common skill that every kind
loads". It changed no rule.

## Sources

- **The original text.** The snapshot commit `0a294100` holds it, at
  `skills/design/plugins/design/skills/grove-review-design/SKILL.md`. That
  commit is the second merge stage's snapshot of DesignSkills. No commit
  changed the file between the snapshot and this cleanup.
- **Grove.** The skill came from
  `plugins/grove/skills/grove-review-design/` in Grove commit
  `c800d311a541b02237f06b5a9b5ddba4c2993765`. The pack's `README.md` names
  that commit.
- **Upstream.** The skill adapts no upstream prose.
- **Dependencies.** The skill loads the `grove` skill, Grove's common skill in
  `skills/looper`. It sends the session to `references/review.md` in that
  skill, which holds the procedure of the five `review-*` kinds.

## Purpose and when the skill applies

The skill makes a `review-design` session read one design artifact
adversarially, in a fresh context. The artifact is a spec, a set of decision
records (ADRs), or both. The session inspects the artifact only, and it
produces findings and no fixes. The description in the front matter says the
same in plain words, since `design-changes-k107` applied the plain
description that the owner approved in `design-decisions-k106`. It says that
the session reads the artifact "without the conversation that produced it",
and tries to break it.

A session applies the skill when a Grove mandate names it, or when it runs a
`review-design` session in a Grove working tree.

## What the skill makes the agent do

- The session loads the `grove` skill. Then it reads `references/review.md` in
  that skill.
- It uses the bare name `grove`, or the namespace under which the skill is
  actually installed. It assumes no namespace.
- When it cannot find or read the `grove` skill, it follows the launch
  prompt's rule for a missing kind skill.
- It takes the family procedure from `references/review.md`: the goal, the
  deliverable, what a review may not do and what each of the five reads looks
  for.
- It takes everything else from the common skill: the constraints, the
  bootstrap, and the execute, decompose, retire and commit procedures.
- Its artifact is the design artifact that the `design` leaf beside the
  review produced.

## What the skill forbids

The skill itself forbids nothing. `references/review.md` states what a review
may not do. The skill states none of the family procedure a second time. Its
opening restates two points of that procedure: the session changes nothing,
and it reports findings without fixes. The description already states both.

## What the skill leaves the agent free to do

The skill leaves nothing open beyond the family procedure.

## Reasons that the skill gives

The five `review-*` kinds share one procedure, so one file states it and this
skill only points to it.

## Names that changed

- "The spine" became "the common skill that every kind loads", the owner's
  word.
- "Is the spine's" became "the common skill holds everything else".
- The skill now explains a kind, a leaf, a spec and a decision record.

## Open points

None. The family procedure in `references/review.md` belongs to Grove's core.
The review of the folder `skills/looper` covers it.

## Pinned wording

The folder's conformance manifest pins no rule of this skill. The family's
rules are rows of Grove's core manifest, and the cleanup changed none of
them.
