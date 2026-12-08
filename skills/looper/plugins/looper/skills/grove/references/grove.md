## The four artifacts, and which of them outlive the grove

A grove writes its output into four artifacts. Only one of them is specific to
the grove.

| Artifact | Path | Role |
|---|---|---|
| Glossary | `CONTEXT.md` (+ `CONTEXT-MAP.md`) | The Ubiquitous Language: the terms that the sessions of this repository share |
| ADR set | `docs/adr/<slug>.md` | Each record holds one decision and its trade-off |
| Spec set | `docs/specs/<slug>.md` | How one area works: the agreement point with the human |
| Task tree | `.grove/`, inside the working tree of the grove | The process: the decomposition of the work, which extends itself |

The first three **outlive the grove**, by constraint 6. They are ordinary
Markdown files in the repository, and any member of the team can read them. A
reader needs neither this skill nor `.grove/` to use them.

The task tree is the **only short-lived** one. The finish cycle deletes
`.grove/` whole, so it destroys everything under it, the briefs in the node
files included. That is the purpose of a brief: it holds the context of the
process, and that context ends with the process. A finding, a decision, a term
or an agreed design does not end with the process. It goes into one of the
other three while the grove still runs.

Briefs and the glossary divide the work along independent axes, so neither
replaces the other. A bounded context divides the *domain*, and each bounded
context has its own glossary. A node of the task tree divides the *process*. It
carries a brief, not a glossary of its own (`BRIEF-FORMAT.md`).

Each of the three durable sets has its own format file. That file holds the
rules of the set:

- `CONTEXT-FORMAT.md` for the glossary
- `ADR-FORMAT.md` for the ADR set
- `SPEC-FORMAT.md` for the spec set. It also says when a spec is worth writing
  at all, and it holds the membership and grain tests that keep the set
  accurate.

## When the grove's subject is grove itself

This methodology and the `grove` binaries are **separate artifacts with separate
lifetimes**. The skills that you are reading are installed files. The binaries
are installed separately. Editing a skill in a checkout reaches a session at its
next launch only when the owner's Ravel settings name that checkout as a source.
Otherwise it reaches sessions through a Grove release and `brew upgrade`.
Editing the binary reaches no session until it is rebuilt *and installed*,
because the running loop is the build already in memory.

Nothing checks that the two agree. Grove once carried the methodology inside
the binary, and it reported the pairing on every iteration. It carries no corpus
now. So nothing reports a difference between what a skill instructs and what
`grove-llm` exposes, and you must notice it yourself. Check work on either by
reading the files and the tests. Do not check it by expecting the next session
in the same loop to behave differently.

## What the cited craft skills carry, and what binds without them

Grove's text cites some craft skills by their bare names. A craft skill teaches
a practice and runs no session kind. Grove does not ship these skills, and an
installation can omit any of them. Each citation therefore states what binds in
the skill's absence:

- **The `decision-records` skill** — ADR philosophy. What binds without it is
  `ADR-FORMAT.md`. Grove states its own when-to-write test, placement and
  minimum-coherent-set discipline there. The citation is attribution rather
  than a dependency.
- **The `codebase-design` skill** — module depth, structural simplicity and
  test seams, for software design and design review. A seam is a place where a
  test can replace behaviour without an edit to the code under test. Grove's
  own operative rules are in `SPEC-FORMAT.md` and bind without the skill. They
  prefer an existing seam, put a new one at the highest point, and keep the
  count near one.
- **The `using-jujutsu` skill** — the working-copy-as-commit lane. What binds
  without it is `references/commit.md`. That file holds the whole boundary that
  a grove session needs. The skill deepens the lane and does not complete it.
- **The `technical-communication` skill** — controlled English for all natural
  language that a session writes. What binds without it is the "Human-facing
  communication" section of `SKILL.md`. That section says what to explain and
  in what order, and it stands on its own. The skill adds rules for words and
  sentences.
- **The `machine-environment` skill** — the personal machine's tool selection,
  configuration ownership and operating-manual locations. What binds without
  it is `references/execute.md`. Use the documented project and machine
  environment, and keep the project's reusable task entry point. The skill
  supplies the personal setup details when that setup is present.
- **The `decomposition-design` skill** — bounded redesign campaigns, for design
  and planning. What binds without it is Grove's own design artifact
  requirements and the working-increment search of `grove-planning`. The skill
  improves how a session compares alternatives. It never changes what a session
  must write.

The dependency is in the documentation, and no installer enforces it. Absence
changes how *well* a session writes these artifacts. It never changes *what*
the session must write (constraint 6).
