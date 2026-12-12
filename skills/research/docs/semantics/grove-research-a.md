# grove-research-a: intended semantics

This record states what the skill `grove-research-a` makes an agent do,
what it forbids the agent, and what it leaves the agent free to do. The agent
is a session of the `research-a` kind. A review compares each cleanup of
the skill with this record. A change that would make the record false is
substantive, and the owner decides it.

The record states the rules of the text after the application
`research-changes-k88`. That text comes from the original, the snapshot that
the section "Sources" names. The cleanup of `research-skills-k86` added an
opening and explanations of Grove's names, and it changed no rule. The
section "Names that changed" lists each name that it replaced. The owner then
approved one change for this skill, a plain description. The section
"Changes that the owner approved" states it.

## Sources

- **The original text.** The snapshot commit `2136d0de` on `main` holds it,
  at `packs/research/plugins/research/skills/grove-research-a/SKILL.md`.
  That commit holds the trunk of the ResearchSkills repository at commit
  `67cb6c856d93d8102e3dbc2d29519fd39cfb365d`, unchanged.
- **Grove.** The skill came from `plugins/grove/skills/grove-research-a/`
  in Grove commit `6eb881035a8eea1f4bb91ca1394dcbe7ddf1ec2e`. The pack's
  `README.md` names that commit, and it says that the move to the pack
  changed the opening paragraph of each kind skill.
- **Upstream.** The skill adapts no upstream prose.
- **Changes before the application.** The move from `packs/` to `skills/`
  renamed the file, and it changed no byte. Then `research-skills-k86`
  converted the text by the writing rules, in its own commit, and cleaned it
  up.
- **Dependencies.** The skill loads the `grove` skill, Grove's common skill
  in `skills/looper`. Then it loads the `surveying-literature-and-prior-art` skill of this
  folder, which holds the kind's procedure. Its record is
  `surveying-literature-and-prior-art.md`.

## Purpose and when the skill applies

The skill makes a `research-a` session survey the literature and the
prior art on one question. The survey cites its sources, and it seeks
breadth. The description in the front matter says the same. It adds that a
`research-b` session can make a second survey of the same question.

A session applies the skill when the launch prompt names it, or when it runs
a `research-a` session in a Grove working tree. The original said "a grove
mandate" for the launch prompt.

## What the skill makes the agent do

- The session loads the `grove` skill. Then it loads the `surveying-literature-and-prior-art`
  skill.
- It uses the bare skill names, or the namespace under which each skill is
  actually installed. It assumes no namespace.
- When it cannot find or read a skill that the text names, it follows the
  launch prompt's rule for a missing kind skill.
- It takes the family procedure from `surveying-literature-and-prior-art`: the goal, what the
  survey owes, what the pair owes each other, and which output path each
  half writes.
- It takes everything else from Grove's common skill: the constraints, the
  bootstrap, and the execute, decompose, retire and commit procedures.
- It is the **a** half. Where the brief bought a pair, the other leaf of
  the pair is `research-b`.

## What the skill forbids

The skill itself forbids nothing. The `surveying-literature-and-prior-art` skill states what a
research session must not do. This skill states none of the family procedure
a second time.

## What the skill leaves the agent free to do

The skill leaves nothing open beyond the family procedure.

## Reasons that the skill gives

The two research kinds are one family with one procedure, so one skill states
it and this skill only points to it.

## Changes that the owner approved

The owner approved one change on 6 December 2026, in the sitting
`research-decisions-k87`. Its running log holds the decision in the owner's
words. The description in the front matter now says what the session does,
in plain words. The original used "citation-disciplined" and
"breadth-seeking", and it named "a grove mandate".

## Names that changed

The cleanup replaced these words with more explicit words, by the owner's
rule on explicit words. Each pair names the same thing.

| Original name | Name now | Where |
|---|---|---|
| "the spine's" | "the common skill: the skill of every kind loads it first" | The paragraph on the `grove` skill |
| "one family with one procedure" | "one family of kinds with one procedure" | The paragraph on `surveying-literature-and-prior-art` |
| "what the survey owes, what the pair owes each other, and which output path each half writes" | "what each survey must contain, how the two surveys of a pair relate, and which file each kind writes" | The paragraph on `surveying-literature-and-prior-art` |
| "where the brief bought one" | "When the tree holds a pair for your question" | The last paragraph |

<!-- tc: off because the original paragraph is quoted verbatim -->
The original last paragraph is "You are the **a** half; the pair's other leaf,
where the brief bought one, is `research-b`."
<!-- tc: on -->

The cleanup kept the names that Grove's core uses in its commands, such as
"leaf", "kind" and "grove". Its opening explains each of them.

## Open points

The owner's decision closed the open point of the cleanup, the description.
The family procedure has its own open points, in `surveying-literature-and-prior-art.md`.

## Pinned wording

The folder's conformance manifest pins no rule of this skill. The family's
rules are rows of the same manifest, owned by `surveying-literature-and-prior-art/SKILL.md`.
