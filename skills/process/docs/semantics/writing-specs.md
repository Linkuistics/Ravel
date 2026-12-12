# writing-specs: intended semantics

This record states what the general skill `writing-specs` makes an agent do,
what it forbids the agent, and what it leaves the agent free to do. The agent
is any session that decides whether a design needs a spec, agrees test seams
with a person, or writes or changes a spec. A review compares each later
change of the skill with this record. A change that would make the record
false is substantive, and the owner decides it.

The skill is new in `process-skills-k187`. That task moved its file out of
Grove's common skill, `grove`, by the design of `core-rules-move-k94` and the
owner's decisions in `looper-decisions-k100`. The owner named the skill in
follow-up B of that sitting. The move changed no rule. It replaced Grove's
words with words for any session, as
`docs/adr/skills-are-layered-by-subject.md` directs.

## Sources

- **The original text.** The snapshot commit `d6f362ff` on `main` holds it,
  at `looper/plugins/grove/skills/grove/SPEC-FORMAT.md`. That commit holds
  Grove's `main` at commit `a0e7825e`, the release commit of Grove v22.15.0.
- **Upstream.** The section on requirements and scenarios adapts the spec
  language of OpenSpec, `Fission-AI/OpenSpec`, <https://openspec.dev/>, under
  the MIT licence. `LICENSES/openspec.LICENSE` holds the notice, and the
  provenance comment stays beside the section.
- **Changes before the move.** The conversion `spine-formats-conversion-k114`
  and the cleanup `spine-formats-k97` reworded the file by the writing rules.
  The cleanup replaced "grilling" with "the full interview", the words of the
  requirements skills. The record `skills/looper/docs/semantics/grove.md`
  gives the names that changed.
- **The move.** `SPEC-FORMAT.md` became `spec-format.md` in this skill.

## Purpose and when the skill applies

The skill lets a session write a spec that a team can share and trust. A spec
describes how one area of a system works, and a person agrees it before the
work is split into tasks. The session reads `spec-format.md` before it
decides whether a design needs a spec, and before it agrees test seams with a
person. It reads it also before it writes, changes, merges, splits or deletes
a spec. The description names the same occasions, the earliest first.

A Grove session reaches the skill through directed loads. The register of
Grove's common skill loads it at an agreement point and when a session
changes a spec. `references/grove.md` loads it at the same moments.
`grove-requirements` loads it before the session sketches the seams. The
general skill `asking-a-person-to-decide` loads it before a session asks for
a decision at an agreement point. Grove's common skill loads that skill in
every session.

## What the skill makes the agent do

- **Write a spec only at a genuine agreement point.** That is the point where
  a person approves the design's shape, before the work is split into tasks.
  Most increments write none, and their design stays in the notes that the
  work's tasks share.
- **Keep the set of specs current.** The specs live in
  `docs/specs/<slug>.md`. The session edits, merges, splits or deletes specs
  in place, with no date or number in a file name and no superseding spec.
- **Apply the membership test.** A text that a session on an unrelated future
  task would need is a spec. Any other text belongs in the notes of the work,
  and it ends with the work.
- **Apply the grain rule.** A spec describes how an area works, and it cites
  the decision records of its area without restating them.
- **Shape a spec as a guide suggests.** The sections are Problem, Solution,
  Decisions, Test seams and Out of scope. User stories and a section of
  requirements with scenarios are optional. Each scenario says what must
  pass, and the section on test seams says where it is tested.
- **Synthesise the spec from the full interview.** The spec uses the agreed
  requirements, their decision log and the understanding of the codebase
  that the interview built. It asks no question again.
- **Write behaviour, not procedure.** A spec holds interfaces, types and
  contracts. A prototype's snippet may stay only when it encodes a decision
  more precisely than prose can. It sits inline in that decision, trimmed,
  and it says that it came from a prototype.
- **Use the project's language.** The spec uses the words of `CONTEXT.md`,
  and it respects the decision records of the area.
- **Agree the test seams with the person before the spec.** That check is a
  question of the interview. The session prefers existing seams, puts a new
  seam as high as it can and uses as few as it can. An increment with tested
  code and no spec records its seams in the notes that its tasks share.

## What the skill forbids

- No spec without an agreement point.
- No dated, numbered or superseding spec.
- No spec that restates a decision record.
- No spec that asks the requirements questions again.
- No file paths, line numbers or working code in a spec, apart from a
  prototype's trimmed snippet.
- No seam check after the spec is written.

## What the skill leaves the agent free to do

- Any section of a spec can be missing. A section appears only when it is
  worth its cost.
- User stories, and a section of requirements with scenarios.
- A prototype's snippet inline in a decision, under the exception.
- The depth on what a seam is and how to judge one, which the
  `designing-code-structure-and-interfaces` skill adds. Without that skill, the three rules and the
  definition of a seam bind as they stand.

## What stays in Grove

The skill names no Grove task, kind, file or command, except in provenance
notes. `references/grove.md` keeps Grove's part, in its section "Where a spec
sits in a grove". It holds the flow of Grove's kinds of session, from
requirements to execution. It names the running log of the `requirements`
leaf as the source of a spec. It puts the design and the seams that no spec
records into the node's brief.

`brief-format.md` keeps the node brief that holds a text which is not a spec.
`grove-design` writes a spec, unchanged.

## Names that changed in the move

| Original name | Name now | Where |
|---|---|---|
| `SPEC-FORMAT.md` | `spec-format.md` | the file |
| "SPEC-FORMAT — the spec" | "The spec format — the spec" | the title |
| the numbered flow of Grove's four kinds of session | a sentence: after the full interview, before the split into tasks | the opening. The flow stays in `references/grove.md` |
| "A `design` task writes a spec" | "A session writes a spec" | "When one is written" |
| "That follows constraint 4 of `SKILL.md`" and "That is constraint 1 of `SKILL.md`" | the point in its own words | "When one is written" and "The set is current-state" |
| "The design then belongs in the node's brief" | "The design then stays in the notes that the work's tasks share" | "When one is written" |
| "an unrelated future grove", with a sentence on a grove | "an unrelated future task" | the membership test |
| "node briefs, and they end with `.grove/`" | "such notes, and they end with the work" | the membership test |
| "(constraint 3)" | no citation | "Suggested shape" |
| "the `requirements` leaf before the `design` leaf" and "that leaf's running decision log" | "the agreed requirements, their decision log" | the synthesis rule |
| "the human" | "the person" | the template and the seam check |
| "Those three rules are grove's own and bind without the `codebase-design` skill", with a pointer to `references/grove.md` | "Without that skill, these three rules and the definition of a seam above bind as they stand" | "Test seams" |
| "record the agreed seams in the node's brief instead", with the brief chain | "record the agreed seams in the notes that the work's tasks share" | "Test seams" |

## Pinned wording

The process manifest pins eight rows of this skill.
`spec-set-is-current-state` pins "never append a superseding spec", and
`spec-format-cites-designing-code-structure-and-interfaces-with-fallback` pins the binding sentence.
The rows `spec-at-an-agreement-point`, `spec-grain-rule`,
`spec-is-behavioural-not-procedural`, `spec-membership-test`,
`spec-synthesises-never-re-interviews` and `test-seams-agreed-and-recorded`
pin no phrase. Grove's test `plugin_fallback.rs` pins "prefer existing seams
to new ones" in this file.
