# maintaining-the-glossary: intended semantics

This record states what the general skill `maintaining-the-glossary` makes an
agent do, what it forbids the agent, and what it leaves the agent free to do.
The agent is any session that uses, challenges or settles a term of a
project's domain. A review compares each later change of the skill with this
record. A change that would make the record false is substantive, and the
owner decides it.

The skill is new in `process-skills-k187`. That task moved its file out of
Grove's common skill, `grove`, by the design of `core-rules-move-k94` and the
owner's decisions in `looper-decisions-k100`. The owner named the skill in
follow-up B of that sitting. The rules named no Grove part, so the move
changed only the provenance comment and the title.

## Sources

- **The original text.** The snapshot commit `d6f362ff` on `main` holds it,
  at `looper/plugins/grove/skills/grove/CONTEXT-FORMAT.md`. That commit holds
  Grove's `main` at commit `a0e7825e`, the release commit of Grove v22.15.0.
- **Upstream.** The file adapts `mattpocock/skills` at commit `b8be62ff`,
  under the MIT licence. One rule comes from `teach/GLOSSARY-FORMAT.md` at
  `d574778f`. The section "Keeping the language sharp" and the rule "It is a
  glossary and nothing else" come from `domain-modeling/SKILL.md` at
  `d574778f`, through Grove's `grilling.md`. That file is now `interview.md`
  in the requirements pack. `LICENSES/mattpocock-skills.LICENSE` holds the
  notice, and the provenance comment names each source.
- **Changes before the move.** The conversion `spine-formats-conversion-k114`
  and the cleanup `spine-formats-k97` reworded the file by the writing rules.
  The cleanup applied the owner's rule on explicit words, lesson L132. It
  kept "canonical term", which a row pins, with a plain explanation beside
  it. The record `skills/looper/docs/semantics/grove.md` gives the names that
  changed.
- **The move.** `CONTEXT-FORMAT.md` became `glossary-format.md` in this
  skill.

## Purpose and when the skill applies

The skill lets a session keep the words of a project stable across many
sessions. The glossary, `CONTEXT.md`, records the one word that the project
uses for each concept of its domain. The session reads `glossary-format.md`
when it or the person uses a term loosely, or when a term conflicts with the
glossary. It reads it also before it writes a settled term, and before it
decides whether a repository has one glossary or several. The description
names the same occasions, the earliest first.

A Grove session reaches the skill through directed loads. The register of
Grove's common skill loads it when the meaning of a term is settled.
`references/grove.md` loads it when a term is resolved or used loosely.
`references/retire.md` loads it before a node's close promotes a term.
`grove-requirements` loads it from its interview procedure.

## What the skill makes the agent do

- **Write each term into `CONTEXT.md` when it is resolved,** never in a batch
  at the end of the session.
- **Challenge each word as it is used.** The session challenges a term that
  conflicts with the glossary. It proposes a precise canonical term for a
  fuzzy one. It checks a stated behaviour against the code, and it states a
  contradiction.
- **Follow the glossary's rules.** Choose one word and list the aliases to
  avoid. Flag a term with more than one meaning under "Flagged ambiguities".
  Keep each definition to one or two sentences, about what the term is. Hold
  only terms. Use glossary terms in definitions, and prefer them everywhere.
  Show relationships with the term names in bold, and state the cardinality
  where it is obvious. Include only terms of the project's domain. Group the
  terms when natural groups appear. Write an example dialogue.
- **Choose one or several glossaries by the repository.** One root
  `CONTEXT.md` is the common case. Several contexts need a root
  `CONTEXT-MAP.md`. Without either file, the session creates `CONTEXT.md` at
  the first resolved term. When the context of a topic is unclear, it asks.

## What the skill forbids

- No term waits for the end of a session.
- The glossary holds no implementation detail, design, scratch notes or
  general programming concepts. A decision goes into `docs/adr/` or
  `docs/specs/`.
- No glossary file before the first resolved term.

## What the skill leaves the agent free to do

- A flat list of terms when all of them belong to one area.
- The inference of the context of a topic, with a question when it is
  unclear.

## What stays in Grove

The skill names no Grove task, kind, file or command, except in provenance
notes. Grove's part is the loads above and the bootstrap's read of the
glossary. `references/grove.md` keeps the rule that briefs and the glossary
divide the work along independent axes.

## Names that changed in the move

| Original name | Name now | Where |
|---|---|---|
| `CONTEXT-FORMAT.md` | `glossary-format.md` | the file |
| "CONTEXT.md Format" | "The glossary format — `CONTEXT.md`" | the title |
| "adapted in grove from" | "adapted from … by Grove", with a line on the move | the provenance comment |

## Pinned wording

The process manifest pins five rows of this skill.
`glossary-is-the-forcing-function` pins "Never batch a session's terms for
the end", and `challenge-and-sharpen-terms` pins "Propose a precise
canonical term for a fuzzy one". The rows `context-map-when-multiple`,
`glossary-is-only-a-glossary` and `terms-are-context-specific` pin no
phrase.
