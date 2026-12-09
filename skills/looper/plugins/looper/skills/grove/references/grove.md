# Where Grove's work outlives the task tree, and what binds without a cited skill

This file answers three questions that any Grove session can meet. A grove is
one workstream, driven as a tree of task files under `.grove/`. The first
section says where a durable result of that workstream belongs. The second
applies when the workstream changes Grove itself. The third says what binds
when a skill that Grove cites is not installed.

## The four artifacts, and which of them outlive the grove

A grove delivers its work, such as code, documents and tests. Besides that
work, it writes what it learns and decides into four artifacts. Only one of
them is specific to the grove.

| Artifact | Path | Role |
|---|---|---|
| Glossary | `CONTEXT.md` (+ `CONTEXT-MAP.md`) | The shared vocabulary: the terms that the sessions of this repository share |
| Decision records (ADRs, architecture decision records) | `docs/adr/<slug>.md` | Each record holds one decision and its trade-off |
| Specs | `docs/specs/<slug>.md` | How one area works. A spec is where the human agrees a design |
| Task tree | `.grove/`, inside the working tree of the grove | The process: the tasks of the work, which sessions split into smaller tasks as the work goes |

The first three **outlive the grove**, by constraint 6, "walk-away-able". They
are ordinary Markdown files in the repository, and any member of the team can
read them. A reader needs neither this skill nor `.grove/` to use them.

The task tree is the **only short-lived** one. The `finish` session at the end
of a grove deletes `.grove/` whole, so it destroys everything under it, the
briefs in the node files included. A node is a directory of the task tree, and
its brief states the context that its tasks share. That is the purpose of a
brief: it holds the context of the process, and that context ends with the
process. A finding, a decision, a term or an agreed design does not end with
the process. It goes into one of the other three while the grove still runs.

Briefs and the glossary divide the work along independent axes, so neither
replaces the other. The domain can divide into contexts. In each context, a
term has one meaning, and each context has its own glossary. A node of the
task tree divides the *process*, not the domain. It carries a brief, not a
glossary of its own (`brief-format.md`).

Each of the three durable sets has its own format file. That file holds the
rules of the set:

- `CONTEXT-FORMAT.md` for the glossary
- `ADR-FORMAT.md` for the decision records
- `SPEC-FORMAT.md` for the specs. It also says when a spec is worth writing at
  all. Its membership test says which text belongs in a spec, and its grain
  rule keeps a spec from restating a decision record. Both keep the set
  accurate.

## When the grove's subject is grove itself

This methodology and the `grove` binaries are **separate artifacts with separate
lifetimes**. The binaries are Grove's programs, such as `grove-llm`. The
skills that you are reading are installed files, and the binaries are
installed separately. Editing a skill in a checkout reaches a session at its
next launch only when the owner's Ravel settings name that checkout as a
source. Otherwise it reaches sessions through a Grove release and
`brew upgrade`. Editing the binary reaches no session until it is rebuilt *and
installed*, because the running loop is the build already in memory.

Nothing checks that the two agree, and nothing reports a difference between
what a skill instructs and what `grove-llm` exposes. You must notice such a
difference yourself. Check work on either by reading the files and the tests.
Do not check it by expecting the next session in the same loop to behave
differently.

## What the cited craft skills carry, and what binds without them

Grove's text cites some craft skills by their bare names. A craft skill teaches
a practice and runs no session kind. Grove does not ship these skills, and an
installation can omit any of them. Each citation therefore states what binds in
the skill's absence:

- **The `decision-records` skill** — the practice of decision records. What
  binds without it is `ADR-FORMAT.md`. There Grove states its own test of
  when to write a record, and where the records go. It also states the rule
  that the set holds the fewest records that explain the design. The citation is
  attribution rather than a dependency.
- **The `codebase-design` skill** — module depth, structural simplicity and
  test seams, for software design and design review. A seam is a place where a
  test can replace behaviour without an edit to the code under test. Grove's
  own operative rules are in `SPEC-FORMAT.md` and bind without the skill. They
  prefer an existing seam, put a new one at the highest point, and keep the
  count near one.
- **The `using-jujutsu` skill** — work in jj, where the working copy is itself
  a commit. What binds without it is `references/commit.md`. That file holds
  the whole boundary that a grove session needs. The skill deepens that way of
  working, and it does not complete it.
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
- **The `decomposition-design` skill** — bounded campaigns that redesign part
  of a system, for design and planning. What binds without it is Grove's own
  design artifact requirements and the search for working increments that the
  planning kind makes, in `grove-planning`. The skill improves how a session
  compares alternatives. It never changes what a session must write.

The dependency is in the documentation, and no installer enforces it. Absence
changes how *well* a session writes these artifacts. It never changes *what*
the session must write (constraint 6, "walk-away-able").
