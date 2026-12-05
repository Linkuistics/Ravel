# grove-integrate-review-requirements: intended semantics

This record states what the skill `grove-integrate-review-requirements` makes
an agent do, what it forbids the agent, and what it leaves the agent free to
do. The agent is a session of the `integrate-review-requirements` kind. A
review compares each cleanup of the skill with this record. A change that
would make the record false is substantive, and the owner decides it.

The rules in this record are the rules of the original text, the snapshot
that the section "Sources" names. The cleanup of `requirements-skills-k83`
added explanations of Grove's terms. It changed no rule and no name that this
record uses, and the integration `requirements-skills-k140` checked that
against the snapshot. The owner approved no proposal for this skill. The
application `requirements-changes-k85` replaced the name "Grove's shared
spine" in the skill with "the common skill that every kind loads", by the
owner's rule on explicit words. That change names the same skill, and it
changes no rule.

## Sources

- **The original text.** The snapshot commit `b0db3827` on `main` holds it,
  at
  `packs/requirements/plugins/requirements/skills/grove-integrate-review-requirements/SKILL.md`.
  That commit holds the trunk of the RequirementsSkills repository at commit
  `efaeeef9`, unchanged.
- **Grove.** The skill came from
  `plugins/grove/skills/grove-integrate-review-requirements/` in Grove commit
  `6cdab3a9883342e68fe51b3913d8c72ddb26e3bf`. The pack's `README.md` names
  that commit.
- **Upstream.** The skill adapts no upstream prose.
- **Changes before this cleanup.** The move from `packs/` to `skills/`
  renamed the file, and it changed no byte. Then `requirements-skills-k83`
  converted the text by the writing rules, in its own commit.
- **Dependencies.** The skill loads the `grove` skill, Grove's common skill
  in `skills/looper`. It sends the session to
  `references/integrate-review.md` in that skill, which holds the procedure
  of the five `integrate-review-*` kinds.

## Purpose and when the skill applies

The skill makes an `integrate-review-requirements` session triage the
findings of one `review-requirements` leaf, and apply the real ones. The
description in the front matter says the same.

A session applies the skill when a Grove mandate names it, or when it runs an
`integrate-review-requirements` session in a Grove working tree.

## What the skill makes the agent do

- The session loads the `grove` skill. Then it reads
  `references/integrate-review.md` in that skill.
- It uses the bare name `grove`, or the namespace under which the skill is
  actually installed. It assumes no namespace.
- When it cannot find or read the `grove` skill, it follows the launch prompt's
  rule for a missing kind skill.
- It takes the family procedure from `references/integrate-review.md`. That
  file gives the goal and the shared triage. It says where the findings are
  read from, what each of the five may change and what is too large for this
  session.
- It takes everything else from the common skill: the constraints, the
  bootstrap, and the execute, decompose, retire and commit procedures.
- The review that it integrates is the `review-requirements` leaf that its
  task body names by handle.

## What the skill forbids

The skill itself forbids nothing. `references/integrate-review.md` states what
is too large for an integration. The skill states none of the family
procedure a second time.

## What the skill leaves the agent free to do

The skill leaves nothing open beyond the family procedure.

## Reasons that the skill gives

The five `integrate-review-*` kinds share one procedure, so one file states it
and this skill only points to it.

## Open points

None. The family procedure in `references/integrate-review.md` belongs to
Grove's core. The review of the folder `skills/looper` covers it.

## Pinned wording

The folder's conformance manifest pins no rule of this skill. The family's
rules are rows of Grove's core manifest, and the cleanup changed none of
them.
