# The product's components are peers

Ravel names the product. Each component of the product lives in a directory
of its own, and no component owns the root of the repository:

- `launcher/` holds the launcher, the `ravel` program with its crates,
  documents and release tools.
- `looper/` holds the Looper, Grove's `grove` and `grove-llm` programs with
  their crates, documents and tools. The second merge stage brings Grove's
  snapshot there.
- `skills/` holds every skill of the product, whichever component the skill
  serves. Grove's core skills live there too, not in `looper/`.
- `universal-grammar/core/` holds UniversalGrammar, and
  `universal-grammar/visualiser/` holds its visualiser.

The root holds only the product's files: the README, the licence, the
Taskfile, `mise.toml`, the context map, the product's decision records and
the ignore files. Each component keeps its own Taskfile, `mise.toml`,
glossary, decision records and specs. Each component stays runnable alone in
its directory. The root `check` runs the `check` task of each component as a
separate run, with `mise exec -C <component> -- task check`.

## The skills directory

`skills/` has one folder for each skill source, and each folder takes the
source ID as its name. The folders are `looper` for Grove's core skills,
`requirements`, `engineering`, `research`, `writing` and `design`. Each folder
holds its source directory at `plugins/<source-id>/`, with its README, licence
and Taskfile beside it.

[Skills are layered by
subject](skills-are-layered-by-subject.md) renames `writing` to
`communication` and adds `process`. The application of the corpus review
makes both changes. The folders share their tool pins in
`skills/mise.toml`, and each folder runs its own `check`. A folder that needs a
further tool pins it in a `mise.toml` of its own. `design` pins Rust there for
its catalogue crate.

A tool lives at the lowest level that holds every skill that uses it. It
never lives inside one of those skills:

- A tool of one skill stays with that skill, or in the folder of its source.
  The catalogue crate of `decomposition-design` lives in
  `skills/design/crates/`, with its own Cargo workspace.
- A tool that the skills of one source share lives in that source's folder,
  in `crates/`, `scripts/` or `docs/`.
- A tool that several sources share lives in the skills directory's own
  `crates/` and `scripts/`. The pack-form check, `skills/scripts/pack-form.py`,
  is one such tool. Grove's conformance runner,
  `skills/scripts/conformance.sh`, is another, because the check of each
  folder runs it. Each folder keeps its own conformance manifest.

The rule places the source of a tool, not its delivery. How a session reaches
a tool that it runs belongs to the skill form and to the packaging.

## An intermediate layout

The layout is an intermediate stage. `launcher/` and `looper/` each hold
their own crate structure and Cargo workspace. A later workstream unifies all
Rust code as libraries in one `crates/` directory, with one `ravel` program
that uses them. Linkuistics/Ravel#10 holds that unification. Until then, the
programs keep the names `grove` and `grove-llm`, and task trees stay in
`.grove/`.

## Why

On 2026-11-26 the owner stated that the launcher is one part of the product,
without privilege over the other parts. A component at the root holds that
privilege. Its tasks, its tools and its Cargo workspace become the defaults of
each command at the root, and the other components sit inside its tree.

On 2026-11-29 the owner chose one directory for every skill. A reader who
finds skills in one directory expects every skill there. Skills in two places
surprise that reader. The owner also renamed the directory to `skills/`,
because the name then says what the directory holds.

On the same day the owner ruled out the material of one skill source inside
another component. More skills will use tools of their own, so the layout
places each tool now. A tool that several skills share must not live inside
one of them, because each other skill would then depend on that one skill.

The layout is hard to reverse. A later move breaks each link into the moved
files, and links from other repositories that name `main` break with them. A
repository called Ravel with the `ravel` program in `launcher/` also surprises
a reader without context. So the root README names each component and its
directory.

## Rejected alternatives

- **The launcher stays at the root, with the other components below it.** It
  keeps every link into the launcher, but it gives the launcher the privilege
  that the owner ruled out.
- **Each skill source sits at the top level.** It shortens each path by one
  level, but it crowds the root with peers of one kind. The owner keeps the
  skill sources apart for clarity only, and they share one `skills/mise.toml`.
- **The root Taskfile includes each component's Taskfile.** In Task 3.54.0, an
  included Taskfile resolves `{{.ROOT_DIR}}` to the product root, so an
  included component resolves its paths there. Its tasks also take the root's
  tools. A separate run keeps each check exactly as it runs alone.
- **Grove's core skills stay inside `looper/`.** The 53 Grove files that name
  `plugins/grove` would keep working without an edit. But skills would live
  in two places, and that surprises a reader who expects every skill in one
  directory.
- **A shared top-level `tools/` directory.** It gives every tool one place,
  but it separates each tool from the skills that use it. The rule of the
  lowest common level keeps each tool beside its users.
- **The directory keeps the name `packs/`.** It keeps the links of the four
  archived pack repositories. But the directory holds every skill of the
  product, Grove's core skills included, and its name says what it holds.
