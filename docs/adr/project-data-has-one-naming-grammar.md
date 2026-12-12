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

## The name of a skill

A skill's name names the activity that the skill lets the model do, as
specifically as possible. It avoids a misleading generality, and its length
matters less. The name still follows the grammar of chosen tokens above.

- `communicating-clearly`, `asking-a-person-to-decide` and `drawing-figures`
  name activities. `asking-a-person-to-decide` is narrower than a name for
  all talk with a person, so it says what the skill is for.
- A name that starts with "using" names the use of a tool. A skill that keeps
  a record takes a verb for that work, such as `recording-decisions`,
  `writing-specs` and `maintaining-the-glossary`.
- The skill of each kind of session, `grove-<kind>`, and the common skill
  `grove` keep their names, because Grove finds them by name.

The rule binds every skill of the product, the existing skills included. The
corpus review puts a new name for each existing skill to the owner, and it
applies the renames before the release. Users then meet every rename in one
release.

The owner set the rule on 9 December 2026, in the sitting for Grove's core
skills:

<!-- tc: off because the owner's words are quoted verbatim -->
> I prefer skills to be the name of the new skill that the LLM aquires,
> which are going to be activity names. [...] Skill names should be as
> specific as possible, avoiding misleading generality. I like therefore the
> longer names.
<!-- tc: on -->

<!-- tc: off because the owner's words are quoted verbatim -->
> I would like all skills to be named for the the activity it enables the
> LLM to do.
<!-- tc: on -->

The owner chose to rename the existing skills "to keep things consistent".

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
new skills give them:

- `figure-format.md` of `drawing-figures`
- `document-contract-format.md` of `writing-documents`
- `decision-record-format.md` of `recording-decisions`
- `spec-format.md` of `writing-specs`
- `glossary-format.md` of `maintaining-the-glossary`

The formats of a task file and a brief stay in the common skill as
`task-format.md` and `brief-format.md`. Grove's code in
`grove-loop/src/task_grow.rs`, Grove's tests and the conformance runner read
the new names.

The user guide of the writing rules takes a lower-case name too, as
`skills/communication/docs/technical-communication.md`. The new folders
`communication` and `process` follow the grammar of a source ID. A task tree
changes nothing.

The application of the corpus review performed these renames with the move of
the rules, by [skills are layered by subject](skills-are-layered-by-subject.md).
It also wrote the list of fixed names into the pack contract's layout
section.

## The policy

This record applies a general principle of design to Ravel's project data.
When a system keeps data in files that people or other tools use directly,
those files are an interface of the system. Other tools compose with them,
reuse them and integrate through them. The principle "Treat stored files as an
interface" in `designing-code-structure-and-interfaces` states the general form. This record states
Ravel's application: a short spec for each family of its files, and one
grammar for the tokens that the project chooses.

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
- **Upper-case format files as a second pattern**, such as Grove's former
  `ADR-FORMAT.md`.
  Upper case would then carry a third meaning beside reserved words and fixed
  names. Reopen it if a tool must find format files without a spec.
- **One grammar for every whole file name**, with no structure of a family.
  It is rejected because the task tree's grammar needs its separators,
  prefixes and storage directory. A tool would reject a valid tree.
- **Skill names for subjects or roles**, such as `decision-records` or a
  skill for figures. The owner rejected them on 9 December 2026. A subject
  does not say what the skill lets the model do, and a general name can
  mislead.
- **The rule for new skills only.** The existing skills would keep their
  names until a later release. It costs less work now, but users would meet
  a second set of renames later. The owner chose to rename the existing
  skills in this workstream, "to keep things consistent".
- **No written grammar**, with names by habit. Habit gives a tool no spec to
  read, which defeats the purpose of the policy.
