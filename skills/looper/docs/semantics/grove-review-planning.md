# grove-review-planning: intended semantics

This record states what the skill `grove-review-planning` makes an agent do,
what it forbids the agent, and what it leaves the agent free to do. The agent
is a session of the `review-planning` kind. A review compares each cleanup of
the skill with this record. A change that would make the record false is
substantive, and the owner decides it.

The record states the rules of the snapshot text. The cleanup of
`looper-kinds-k99` converted the text by the writing rules. Then it added an
opening and explanations of Grove's names. It used the wording that the
cleanups of the engineering and requirements folders gave their family
skills. It changed no rule.

## Sources

- **The original text.** The snapshot commit `d6f362ff` on `main` holds it,
  at `looper/plugins/grove/skills/grove-review-planning/SKILL.md`. That
  commit holds Grove's `main` at commit `a0e7825e`, the release commit of
  Grove v22.15.0. Commit `f8ca3a1d` moved the file to
  `skills/looper/plugins/looper/skills/grove-review-planning/SKILL.md`, and
  it changed no byte.
- **Upstream.** The skill adapts no upstream prose.
- **Changes before the cleanup.** None. The conversion is the first commit of
  `looper-kinds-k99` for this file.
- **Dependencies.** The skill loads the `grove` skill, Grove's common skill in
  `skills/looper`. It sends the session to `references/review.md` in that
  skill, which holds the procedure of the five `review-*` kinds.

## Purpose and when the skill applies

The skill makes a `review-planning` session read one planned subtree
adversarially, in a fresh context. The session inspects without changing
anything, and it produces findings and no fixes. The description in the front
matter says so.

A session applies the skill when a grove mandate names it, or when it runs a
`review-planning` session in a grove working tree.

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
- Its artifact is the planned subtree that the `planning` leaf beside the
  review produced.

## What the skill forbids

The skill itself forbids nothing. `references/review.md` states what a review
may not do. The skill states none of the family procedure a second time.

## What the skill leaves the agent free to do

The skill leaves nothing open beyond the family procedure.

## Reasons that the skill gives

The five `review-*` kinds share one procedure, so one file states it and this
skill only points to it.

## Readings that the cleanup settled

- **The planned subtree.** The original said "the planned subtree". The text
  now says "the planned part of the tree" and names its task files and its
  node briefs. `grove-planning` says that a planning session writes the
  ordered task files and the node briefs that the placement test justifies.

## Names that changed

| Original name | Name now | Where |
|---|---|---|
| "the spine's" | "The `grove` skill, the common skill that every kind loads" | The paragraph on the `grove` skill |
| "that file is it" | "`references/review.md` states it" | The paragraph on the family |
| "the planned subtree" | "the planned part of the tree", with its task files and its node briefs | The last paragraph |

The cleanup also added an opening paragraph that says what the session does.
It explains a kind, a leaf and a fresh context. It kept "leaf" and "kind",
the names that Grove's programs use in their commands. The load instruction is
still the first instruction.

## The rule move

The design of `core-rules-move-k164` moves no text of this skill.

## Open points

- The description in the front matter keeps "session kind", "a
  fresh-context, inspection-only adversarial read" and "a grove mandate".
  `proposals.md` proposes plain descriptions for the four kind skills of this
  folder, as the other folders' sittings approved for theirs.

## Pinned wording

The folder's conformance manifest pins no rule of this skill. The family's
rules are rows of the manifest for `grove/references/review.md`.
`looper/crates/grove/tests/plugin_fallback.rs` reads the bare-name text, from
"grove is the bare skill name" to "a missing kind skill". It still matches.
