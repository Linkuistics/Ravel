# ProcessSkills

ProcessSkills is the process pack of the Ravel product. It is for the general
skills that keep a project's records: its decision records, its specs and its
glossary. A session of any kind can load such a skill, and no Grove mandate
names it.

The folder holds no skill yet. The record
[skills are layered by subject](../../docs/adr/skills-are-layered-by-subject.md)
states which rules move here, and from where.

## Layout

The source directory is `plugins/process`. It has one root, `craft`, for the
craft skills. The empty file `craft/.gitkeep` keeps that directory in version
control until the first skill arrives.

`plugins/process/conformance/rules.tsv` is the manifest of the rules that the
files of this pack own. It holds no row yet.

The pack directory holds the files that the pack does not deliver. They are
this README, the licence and the Taskfile.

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
