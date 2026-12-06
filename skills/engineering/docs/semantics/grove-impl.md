# grove-impl: intended semantics

This record states what the skill `grove-impl` makes an agent do, what it
forbids the agent, and what it leaves the agent free to do. The agent is a
session of the `impl` kind. A review compares each cleanup of the skill with
this record. A change that would make the record false is substantive, and
the owner decides it.

The record states the rules of the text after the application
`engineering-changes-k93`. That text comes from the original, the snapshot
that the section "Sources" names. The cleanup of `coding-styles-k89`
converted the text by the writing rules. Then it added an opening and
explanations of Grove's names, and it replaced some words with more explicit
ones. The section "Names that changed" lists them. The cleanup changed no
rule.

The owner then approved two changes for this skill. The section "Changes
that the owner approved" states them.

## Sources

- **The original text.** The snapshot commit `9d1911bf` on `main` holds it,
  at `packs/engineering/plugins/engineering/skills/grove-impl/SKILL.md`, with
  `LICENSES/addyosmani-agent-skills.LICENSE`. That commit holds the trunk of
  the EngineeringSkills repository at commit
  `55aff4acbd58c9d27837d3496bb97b08b216b258`, unchanged.
- **Grove.** The skill came from `plugins/grove/skills/grove-impl/` in Grove
  commit `d65914d57015d88924edf5dc9d22df467ff82264`. The pack's `README.md`
  names that commit, and it says that the move changed the opening paragraph
  of each kind skill.
- **Upstream.** The section on framework decisions adapts the skill
  `source-driven-development` of addyosmani/agent-skills, at commit
  `13e43f23`, under the MIT licence. The provenance comment at the top of the
  file says so, and `LICENSES/addyosmani-agent-skills.LICENSE` holds the
  licence text. The cleanup and the application kept both unchanged. The
  comment already said "adapted".
- **Changes before the application.** The move from `packs/` to `skills/`
  renamed the file, and it changed no byte. Then `coding-styles-k89`
  converted the text by the writing rules, and it cleaned the text up.
- **Dependencies.** The skill loads the `grove` skill, Grove's common skill in
  `skills/looper`. It names `references/execute.md` and
  `references/decompose.md` in that skill, Context7 with its tools
  `resolve-library-id` and `query-docs`, and the harness's web-fetch tool.

## Purpose and when the skill applies

The skill makes an `impl` session produce code, documents or tests that ship.
The session verifies each framework decision that depends on a version
against the official source, not against its memory. The description in the
front matter says the same.

A session applies the skill when the launch prompt names it, or when it runs
an `impl` session in a Grove working tree. The original said "a grove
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
- The kind is marked AFK: it normally runs without a human. The `grove` skill
  says that the mark predicts and does not permit, so any session may still
  stop and ask a person. The cleanup restates that rule in the skill.
- Its deliverable is an artifact that ships: code, documents or tests.
- Where correctness depends on the version of a framework or library, the
  session does four things:
  1. It first reads the manifest that pins the version. Examples are
     `Cargo.toml`, `package.json`, `pyproject.toml` and `go.mod`.
  2. It fetches the official source for that version. That is the
     project's own documentation or changelog, through Context7 or the
     harness's web-fetch tool.
  3. It cites the source at the decision site: a one-line comment with the
     source URL, beside the non-obvious call.
  4. It flags what it could not verify, with a note such as "No official
     source found. Based on training data, verify before relying on it".
- When the decision is also hard to reverse, it cites the source and has a
  fresh context try to break the decision. That fresh context is a separate
  `review-impl` leaf. The skill says that the section "Review ownership
  inside a picked leaf" of `references/execute.md` sends every adversarial
  review to such a leaf.
- The session cuts that leaf when the work reaches a reviewable boundary, as
  `references/decompose.md` directs. It writes the decision, its citation and
  its specific doubt into the leaf's body.
- When the session's leaf already cuts a `review-impl` leaf, the session adds
  the doubt to that leaf's body, and it cuts no second leaf.

## What the skill forbids

- Training data is not evidence for a decision that depends on a version.
- The session does not guess the version.
- Official documentation outranks Stack Overflow, blog posts and training
  data.

## What the skill leaves the agent free to do

- Logic that does not depend on a version, renames and plumbing are exempt
  from the four steps.
- The session chooses between Context7 and the harness's web-fetch tool.
<!-- tc: depart synonym-rotation because the item quotes the skill's approved "started", and "launch prompt" names a fixed input -->
- The skill names one exception to the review leaf. It applies "when no
  Grove driver started this session for a selected task". Then a fresh
  subagent in the session can try to break the hard-to-reverse decision, and
  the session need not cut a `review-impl` leaf for it.

## Reasons that the skill gives

- An API that the agent remembers may be deprecated two releases ago.
- The version decides which pattern is correct.
- Fetching a source is reading, not running, so it keeps the second
  constraint of the `grove` skill.
- A citation in the code lets the next reader verify the decision without
  the session. A citation in the chat is lost. The original calls the code
  citation "walk-away-able", the name of Grove's sixth constraint.
- A note of what the session could not verify beats false confidence, and
  the absence of a source is itself a finding.
- The citation says what the API is. The review says whether the call that
  builds on the API survives an attempt to break it.

## Changes that the owner approved

The owner approved two changes on 6 December 2026, in the sitting
`engineering-decisions-k92`. Its running log holds each decision in the
owner's words and the full text of each approved change.

- **A hard-to-reverse decision goes to a review leaf.** The original called
  that case one of the occasions for "the leaf-wide review allowance in
  `references/execute.md`". Grove's common skill has no such allowance any
  more. Its section "Review ownership inside a picked leaf" sends every
  adversarial review to a separate `review-<producer>` leaf. The new last
  paragraphs state that route. The sitting added the sentence on a session
  that no Grove driver started.
- **A plain description.** The description in the front matter now says
  what the session does, in plain words. The original said "session kind"
  and "a grove mandate".

The folder's `README.md` changed with the first change. Its section "Kinds"
now says that `references/execute.md` sends an adversarial review to a
separate `review-impl` leaf.

## Names that changed

The cleanup replaced these words with more explicit words, by the owner's
rule on explicit words. Each pair names the same thing.

| Original name | Name now | Where |
|---|---|---|
| "the shared spine" | "the common skill: the skill of every kind loads it first" | The paragraph on the `grove` skill |
| "(AFK)" | "normally runs without a human" | The paragraph on the kind |
| "Version-invariant logic" | "Logic that does not depend on a version" | The first paragraph of the section |
| "docs" | "documentation" | The opening and the list |
| "constraint 2 is satisfied" | "it keeps the second constraint of the `grove` skill: read, do not run" | The item on the official source |
| "evaporates" and "walk-away-able" | "is lost with the chat" and "stays with the code, and a reader needs neither this session nor Grove to find it" | The item on the citation |
| "the doubt pass" and "an adversarial read" | "The review" and "an attempt to break it" | The last paragraph |

The cleanup also added an opening paragraph, an explanation of a grove, a
leaf and a kind, and a short statement of Context7. It kept "leaf", "kind"
and "grove", the names that Grove's core uses in its commands.

## Open points

The owner's decisions closed both open points of the cleanup: the section
that the last paragraph named, and the README sentence that repeated it.

## Pinned wording

The folder's conformance manifest pins two phrases of this skill. The
cleanup and the application kept both, word for word.

- `cite-framework-decisions-to-source`: "Cite at the decision site".
- `hard-to-reverse-pairs-with-doubt`: "cite the source *and* have a fresh
  context try to break it".

The row `impl-ships` pins no phrase.
