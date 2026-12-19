# ProcessSkills

ProcessSkills is the process pack of the Ravel product. It is for the general
skills that keep a project's records: its decision records, its specs and its
glossary. A session of any kind can load such a skill, and no Grove mandate
names it.

The folder holds three general skills, under `plugins/process/craft/`:

- `recording-decisions` records a decision of a project in a decision record
  (an ADR), and it keeps the set of records current. The records live in
  `docs/adr/<slug>.md`.
- `writing-specs` writes a spec, the agreed design of one area of a system,
  and it keeps the set of specs current. It also holds the rules for choosing
  test seams. The specs live in `docs/specs/<slug>.md`.
- `maintaining-the-glossary` keeps the glossary, the one word that a project uses
  for each concept of its domain. The glossary is `CONTEXT.md`, and a
  repository with several contexts adds `CONTEXT-MAP.md`.

Their rules moved here from Grove's common skill, `grove`. The record
[skills are layered by subject](../../docs/adr/skills-are-layered-by-subject.md)
states the move. Grove's common skill loads each skill at the moment that
its rules apply. A session outside Grove finds a skill by its description.

`recording-decisions` also holds the content of the craft skill
`decision-records`, which the design folder shipped until its sitting. The
owner decided the merge there.

## Layout

The source directory is `plugins/process`. It has one root, `craft`, for the
craft skills. Each skill holds a `SKILL.md` and one format file.
Each skill also holds the licence notice of the upstream text that it
adapts, in `LICENSES/`.
`plugins/process/PROVENANCE.md` names the source of each skill.

`plugins/process/conformance/rules.tsv` is the manifest of the rules that the
files of this pack own. The records of intended semantics are in
`docs/semantics/`, one for each skill.

The pack directory holds the files that the pack does not deliver. They are
this README, the records, the licence and the Taskfile.

## Install

[Ravel 2.1.0](../../README.md#installed-skills) includes this pack in
the unversioned `ravel` formula. The source ID is `process`. Homebrew
links it into `$(brew --prefix)/share/ravel/skills/process`.
Ravel delivers the skills to sessions. No native plugin registration
is needed.

## Checks

Run every check of the pack in this directory. mise supplies each program that
the checks call, from `skills/mise.toml`:

```sh
task check
```

The check runs the shared conformance runner `skills/scripts/conformance.sh`
over this folder alone, then the run of Grove's core. This folder is a
general folder, so the runner reads each skill under `craft/` as an entry
point. The run of core supplies it with the communication and engineering
folders.

## Licence

ProcessSkills uses the Apache License 2.0. The `LICENSE` file holds the full
text.
