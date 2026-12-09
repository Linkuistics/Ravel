# Where Grove's work outlives the task tree, and what binds without a cited skill

This file answers three questions that any Grove session can meet. A grove is
one workstream, driven as a tree of task files under `.grove/`. The first
section says where a durable result of that workstream belongs. The second
applies when the workstream changes Grove itself. The third says what binds
when a skill that Grove cites is not installed.

## The durable records, and the task tree that ends with the grove

A grove delivers its work, such as code, documents and tests. Besides that
work, it writes what it learns and decides into three durable records: the
glossary, the decision records (ADRs, architecture decision records) and the
specs. A general skill states the format of each record and where it lives.
Load that skill at the moment that the line names:

- When a term is resolved or used loosely, load the `keeping-the-glossary`
  skill.
- When considering, writing or changing a decision record, load the
  `recording-decisions` skill.
- When an increment may be an agreement point, or when writing or changing a
  spec, load the `writing-specs` skill.

The three durable records **outlive the grove**, by constraint 6,
"walk-away-able". They are ordinary Markdown files in the repository, and any
member of the team can read them. A reader needs neither this skill nor
`.grove/` to use them.

The task tree, `.grove/` inside the working tree of the grove, is the **only
short-lived** record. It holds the process: the tasks of the work, which
sessions split into smaller tasks as the work goes. The `finish` session at
the end of a grove deletes `.grove/` whole, so it destroys everything under
it, the briefs in the node files included. A node is a directory of the task
tree, and its brief states the context that its tasks share. That is the
purpose of a brief: it holds the context of the process, and that context ends
with the process. A finding, a decision, a term or an agreed design does not
end with the process. It goes into one of the three durable records while the
grove still runs.

Briefs and the glossary divide the work along independent axes, so neither
replaces the other. The domain can divide into contexts. In each context, a
term has one meaning, and each context has its own glossary. A node of the
task tree divides the *process*, not the domain. It carries a brief, not a
glossary of its own (`brief-format.md`).

### Where a spec sits in a grove

The rules of `writing-specs` name no Grove record. In a grove, a spec sits in
this flow of Grove's kinds of session:

1. A `requirements` session holds the full interview with the human.
2. A `design` session writes the spec. The spec is reviewed and agreed.
3. A `planning` session splits the work into tasks.
4. `impl` sessions do the tasks.

Three rules of `writing-specs` name a place for their input or their result.
In a grove, these are the places:

- **The agreed requirements that a spec synthesises** are in the running log
  of the `requirements` leaf before the `design` leaf.
- **The design that no spec records** goes into the node's brief. A `design`
  task writes a spec only at an agreement point, and most increments write
  none.
- **The agreed test seams of an increment that writes no spec** go into the
  node's brief. The brief chain carries a node's settled design to its child
  `impl` leaves, and it binds them without a new artifact. The brief ends with
  `.grove/`, and that is correct: once the tests exist at the seam, the tests
  are the record.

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

- **The `using-jujutsu` skill** — work in jj, where the working copy is itself
  a commit. What binds without it is `references/commit.md`. That file holds
  the whole boundary that a grove session needs. The skill deepens that way of
  working, and it does not complete it.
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
