# RequirementsSkills

RequirementsSkills is the requirements pack of
[Grove](../../looper/). It ships Grove's requirements
session kinds as agent skills. Grove's core supplies the common skill, `grove`,
that each kind loads.

## Kinds

| Kind | Skill | Purpose |
| --- | --- | --- |
| `requirements` | `grove-requirements` | Establishes what to build, in the human's own words, and decides whether the open questions need the full interview |
| `review-requirements` | `grove-review-requirements` | Reads one requirements artifact adversarially and writes findings, not fixes |
| `integrate-review-requirements` | `grove-integrate-review-requirements` | Triages the findings of one `review-requirements` leaf and applies the real ones |

`grove-requirements/interview.md` holds the procedure of the full interview.
It is a resource of the `grove-requirements` skill, not a kind.
`grove-requirements/reader-test.md` holds the procedure of a reader
checkpoint. The skill reaches it only when the leaf holds a reader
checkpoint. It is not a kind either.

The review and integration kinds belong to families whose members ship in
several packs. Their family procedures therefore stay in Grove's common
skill, as `references/review.md` and `references/integrate-review.md`. Each of the two
kinds loads the `grove` skill and then reads its family file there.

The ADR, spec and glossary formats are in the general skills of the process
folder: `recording-decisions`, `writing-specs` and `maintaining-the-glossary`.
`grove-requirements` and its interview procedure load each skill before the
artifact that it governs. The aggregate run with core supplies the process
folder.

## Layout

The source directory is `plugins/requirements`. It is the Ravel source
directory, in Ravel's one skill form, with no harness manifest. Its only root is `skills`, which holds the
three kind skills. The repository root holds the files that the pack does not
deliver: this README, the licence, the Taskfile and the documents in `docs/`.

Grove's [pack contract](../../looper/docs/specs/external-pack-contract.md)
states the layout, the references between skills and the conformance rules.

## Documents

The corpus review of the Ravel repository wrote these documents. They record
what each skill must make an agent do, and the changes that the review
proposed.

| Path | What it is |
| --- | --- |
| `docs/semantics/grove-requirements.md` | The record of the intended semantics of `grove-requirements`: what it makes an agent do, not do and be free to do |
| `docs/semantics/grove-review-requirements.md` | The record of the intended semantics of `grove-review-requirements` |
| `docs/semantics/grove-integrate-review-requirements.md` | The record of the intended semantics of `grove-integrate-review-requirements` |
| `docs/semantics/proposals.md` | The substantive changes to the requirements skills that the corpus review proposed, which the owner decided |

## Install

[Ravel 2.1.0](../../README.md#installed-skills) includes this pack in
the unversioned `ravel` formula. The source ID is `requirements`. Homebrew
links it into `$(brew --prefix)/share/ravel/skills/requirements`.
Ravel delivers the skills to sessions. No native plugin registration
is needed.

### Development

A checkout of this repository can serve as a trial source. Name
`<checkout>/skills/requirements/plugins/requirements` with the root `skills` in the `skills` object of the
Ravel settings. Ravel captures the uncommitted changes of the checkout. It
does not fetch or update the checkout.

## Checks

Run every check of the pack in this directory. mise supplies each program
that the checks call, from `skills/mise.toml`:

```sh
mise exec -- task check
```

The checks use the shared conformance runner `skills/scripts/conformance.sh`
and Grove's core skills in `skills/looper`. Both are in this repository, so a
check needs no checkout and no network.

- `task check:conformance` checks the pack alone, then the aggregate of
  Grove's core and this pack.

The root task `check:pack-form` of the Ravel repository checks that the pack
uses Ravel's one skill form, through a development build of Ravel.

The general skill `writing-documents` of the communication folder holds the
document contract and the reader checkpoint, and `grove-requirements` reads
them. Grove's common skill in `skills/looper` cuts the checkpoint's leaf.
`grove-requirements` loads the general skill `drawing-figures` for the views
of its exchange. The pack passes alone, and the aggregate reads each
requirements skill and each moved rule once.

## Provenance

The skills come from Grove commit `6cdab3a9883342e68fe51b3913d8c72ddb26e3bf`,
at these paths:

- `plugins/grove/skills/grove-requirements/`, with `SKILL.md` and
  `grilling.md`
- `plugins/grove/skills/grove-review-requirements/`
- `plugins/grove/skills/grove-integrate-review-requirements/`

Grove keeps the full history of these files. This repository imports none of
it. The move changed the opening paragraph of each kind skill and changed no
other text. The corpus review later renamed `grilling.md` to `interview.md`.

Grove commit `302f85429e4b8f8ada02be594687155109dfbf6b` removed Grove's copies
of these files. Grove's core in `skills/looper` keeps that removal, so the
aggregate check reads each requirements skill once.

`grove-requirements` adapts and bundles passages of
[mattpocock/skills](https://github.com/mattpocock/skills), which uses the MIT
licence. `grove-requirements/LICENSES/mattpocock-skills.LICENSE` holds that
licence text. It is a copy of the file in Grove's common skill, so the skill's
pointers resolve inside the skill.

## Licence

RequirementsSkills uses the Apache License 2.0, as Grove does. The `LICENSE`
file holds the full text.
