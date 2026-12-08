# Project data has one naming grammar

The persistent artifacts of a project form its project data. They are its
decision records, specs, glossary, task trees and skill folders. Each family
of them has a short spec of where its files live and of the grammar of their
names. A tool can then read project data by those specs, as it reads an
interchange format by its schema.

## The shared grammar of chosen tokens

One grammar governs each token that the project chooses. A token is a slug, a
kind, a skill name, a source ID, a folder name or the stem of a file name.

- A chosen token uses lower-case ASCII letters, digits and single hyphens. A
  file adds its extension, such as `.md`.
- CamelCase names only display names, such as `CommunicationSkills` and
  `ProcessSkills`. No file or folder takes a display name.

## The grammar of each family

Each family's spec states the complete grammar of its paths. That grammar
places chosen tokens inside a structure, and the structure is not a chosen
token. The spec states three things beside the chosen tokens:

- **Structural syntax**, such as a separator, a prefix, a position or a key.
- **Reserved words**, which are upper case, such as `DONE`, `ABANDONED` and
  `BRIEF` in a task tree.
- **Fixed names**: the files and folders that a person or a tool finds by a
  name that never changes. The spec lists each of them.

A tool reads a family's fixed names from its spec, and never infers them. The
rule for an author who adds a fixed name has two cases. A name that an outside
tool or convention sets keeps that spelling, such as `SKILL.md`,
`Taskfile.yml` and `Cargo.toml`. A name that the project sets is upper case,
such as `CONTEXT.md` and `PROVENANCE.md`.

Each spec states a canonical grammar. A name has one spelling, and parsing and
rendering are inverses. [A task name has exactly one
spelling](../../looper/docs/adr/task-names-are-canonical.md) is the model. It
is already the spec of task trees.

## The specs

- **Task trees.** `task-names-are-canonical` states the names of leaves, node
  directories and node files. Its structure stays as it is. That structure is
  the storage directory `.grove/` and the node files `_BRIEF.md` and
  `_<slug>.md`. It is also the position `NN-`, the key `-k<key>` and the `--`
  between a leaf's kind and its slug. Only the kind and the slug are chosen
  tokens.
- **Skill folders.** [The product's components are
  peers](the-product-components-are-peers.md) places each skill source at
  `skills/<source-id>/plugins/<source-id>/`. Ravel's code sets the grammar of
  a source ID and of a skill name, and the agent harnesses set the same
  grammar for skill names. The layout section of the pack contract,
  `looper/docs/specs/external-pack-contract.md`, becomes this family's spec.
  - Its fixed names today are `SKILL.md`, `README.md`, `PROVENANCE.md`,
    `LICENSE`, `LICENSES`, `Taskfile.yml`, `mise.toml`, `Cargo.toml` and
    `Cargo.lock`. The conformance files `conformance/rules.tsv` and
    `conformance/removed-paraphrases.tsv` are fixed names too.
  - A notice in `LICENSES` has a chosen stem and the fixed suffix `.LICENSE`.
- **Project records.** The process folder's skills state `docs/adr/<slug>.md`,
  `docs/specs/<slug>.md` and the fixed names `CONTEXT.md` and
  `CONTEXT-MAP.md`. A repository of several contexts uses `CONTEXT-MAP.md`.

## What the grammar changes

The seven format files of Grove's common skill take lower-case names. Five of
them move to the communication and process folders, under the names that their
new skills give them. `TASK-FORMAT.md` and `BRIEF-FORMAT.md` stay in the
common skill as `task-format.md` and `brief-format.md`. Grove's code in
`grove-loop/src/task_grow.rs`, Grove's tests and the conformance runner change
the names that they read.

`skills/writing/docs/TECHNICAL-COMMUNICATION.md` takes a lower-case name too.
The new folders `communication` and `process` follow the grammar of a source
ID. A task tree changes nothing.

The application of the corpus review performs these renames with the move of
the rules, by [skills are layered by subject](skills-are-layered-by-subject.md).
It also writes the list of fixed names into the pack contract's layout
section.

## The policy

A short spec for each family of persistent artifacts is general design policy,
not only a rule of this repository. It becomes a rule of the general skills
for design and implementation. The sitting of the design folder decides which
skill holds it.

## The trade-off

One grammar gives a tool one rule for every token that it reads. Ravel's
source and skill names, the harnesses' skill names, Grove's kind and task
names and the existing records already use it. A tool still needs each
family's spec for that family's structure and fixed names.

It costs the owner's preference for CamelCase. It also renames files that
Grove's code and tests read, so the renames and the code change in one
commit.

## Considered options

- **CamelCase wherever no grammar sets the name yet**, for document files and
  files inside a skill. The owner prefers CamelCase, but chose one grammar
  instead. A tool would need two grammars, and each spec would have to state
  which one applies. About 114 decision records and specs would take new
  names, and 607 files cite them by path. Reopen it if a tool that reads
  project data needs CamelCase.
- **CamelCase everywhere.** Ravel's code rejects a source or skill name that is
  not lower case, and the harnesses require lower-case skill names. Grove's
  grammars of kind and task names are lower case. Reopen it only if all three
  change.
- **Upper-case format files as a second pattern**, such as `ADR-FORMAT.md`.
  Upper case would then carry a third meaning beside reserved words and fixed
  names. Reopen it if a tool must find format files without a spec.
- **One grammar for every whole file name**, with no structure of a family.
  It is rejected because the task tree's grammar needs its separators,
  prefixes and storage directory. A tool would reject a valid tree.
- **No written grammar**, with names by habit. Habit gives a tool no spec to
  read, which defeats the purpose of the policy.
