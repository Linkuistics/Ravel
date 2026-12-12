# DesignSkills

DesignSkills is the design pack of
[Grove](https://github.com/Linkuistics/grove). It ships Grove's design session
kinds, four design craft skills and one entry skill as agent skills. Grove's
core supplies the spine that each kind loads.

## Kinds

| Kind | Skill | Purpose |
| --- | --- | --- |
| `design` | `grove-design` | Establishes how to build what the requirements state, and delivers a spec, a set of decision records, or both |
| `review-design` | `grove-review-design` | Reads one design artifact adversarially and writes findings, not fixes |
| `integrate-review-design` | `grove-integrate-review-design` | Triages the findings of one `review-design` leaf and applies the real ones |

`grove-design` has two resources inside its own skill directory.
`references/visual-design-discussion.md` holds the procedure for a visual
design discussion, and `assets/diagram-viewer.html` is its diagram viewer.

`discussing-designs-with-diagrams` sits beside the kinds in `skills/`, and it is not a
kind. It is the entry to that visual guide for design work outside a Grove
session. It reads the guide in place, through the sibling path
`../grove-design/references/visual-design-discussion.md`, and it loads neither
`grove-design` nor the spine. The decision record
[`outside-grove-the-visual-guide-is-read-in-place`](docs/adr/outside-grove-the-visual-guide-is-read-in-place.md)
states why.

The review and integration kinds belong to families whose members ship in
several packs. Their family procedures therefore stay in Grove's spine, as
`references/review.md` and `references/integrate-review.md`. Each of the two
kinds loads the `grove` skill and then reads its family file there.

## Craft skills

| Skill | Purpose |
| --- | --- |
| `designing-code-structure-and-interfaces` | Designs and reviews module interfaces, coupling and test seams |
| `designing-command-line-tools-for-ai-agents` | Designs and audits command-line tools that agents can drive |
| `choosing-design-checks-and-implementing-from-checked-models` | Routes a specification question to the instrument that answers it, and lets a checked model lead the implementation |
| `decomposition-design` | Runs a bounded redesign campaign that changes the decisions that keep a system's parts from being understood, changed or checked separately |

A craft skill is guidance that a session of any kind can use. No Grove mandate
names it.

`decomposition-design` is untrialled. Its strategy catalogue holds 124
entries, and no trial has tested them yet. Linkuistics/Ravel#9 continues its
work.

The ADR and spec formats are in the general skills `recording-decisions` and
`writing-specs` of the process folder. The craft skill `designing-code-structure-and-interfaces`
deepens the spec format, and the format still binds without it. The craft
skill `decision-records` merged into `recording-decisions` after this
folder's sitting, so this folder no longer ships it.

## Layout

The source directory is `plugins/design`. It is the Ravel source directory, in
Ravel's one skill form, with no harness manifest. It has two roots:

- `skills` holds the three kind skills and `discussing-designs-with-diagrams`.
- `craft` holds the four craft skills.

Ravel reads both roots. `plugins/design/PROVENANCE.md` holds the sources of
the craft skills. The pack's folder holds the files that the pack does not
deliver: this README, the licence, the Taskfile and the material below.

- `CONTEXT.md` is the pack's glossary. It holds the vocabulary of the
  decomposition method.
- `crates/decomposition-catalogue` regenerates and checks the views of the
  strategy catalogue of `decomposition-design`. `Cargo.toml` and `Cargo.lock`
  make it a Rust workspace of its own.
- `scripts/catalogue-*.sh` search and check the catalogue and its evidence
  records.
- `docs/research`, `docs/specs` and `docs/catalogue-evidence` hold the
  method's research, its specs and the evidence records of the catalogue.
  `docs/adr` holds the pack's decision record.
- `docs/semantics` holds the record of intended semantics of each skill that
  the corpus review cleaned up. Its `proposals.md` lists the changes that wait
  for the owner's decision.

The crate and the scripts are authoring tools. No skill tells an agent to run
them, and nothing that a user installs reads them.

Grove's external pack contract, `docs/specs/external-pack-contract.md` in the
Grove repository, states the layout, the references between skills and the
conformance rules.

## Install

Install the `grove` formula with Homebrew:

```sh
brew tap linkuistics/taps
brew trust linkuistics/taps
brew install grove
```

Homebrew 6.0.0 and later do not trust a tap that `brew tap` adds. Grove's
formula loads its dependency `ravel` from the same tap, so trust the tap
before the first install. [Install Grove](https://github.com/Linkuistics/grove#install-grove)
in Grove's README gives Homebrew's rules.

Grove's formula, from the release after 22.8, carries Grove's core and the five
domain packs, and this pack is one of them. Core supplies the `grove` skill
that each kind loads. Each pack is at the commit that Grove's pack check
accepted, so a change to this pack reaches users through a Grove release. The
keg holds the source directory `plugins/design` at `share/ravel/skills/design`.
Homebrew links it into `$(brew --prefix)/share/ravel/skills/`.

Ravel 2 delivers the skills. Ravel 2.0.0 reads that directory when its settings
name no sources, and it gives each session that it starts the skills of
both roots. `brew upgrade` keeps the pack current. No harness finds the
skills in the keg alone, and this pack has no native marketplace entry or
installer step.

Ravel 1.x delivers no skill. While the unversioned `ravel` formula is
Ravel 1.x, use the keg-only `ravel@2` for each Grove invocation.
[Skills](https://github.com/Linkuistics/grove#skills) in Grove's README gives
the commands and the upgrade order.

### Development

A checkout of this repository can serve as a trial source. Name
`<checkout>/plugins/design` with the roots `skills` and `craft` in the `skills` object of the
Ravel settings. Ravel captures the uncommitted changes of the checkout. It
does not fetch or update the checkout.

## Checks

Run every check of the pack in this directory. mise supplies each program
that the checks call, from `skills/mise.toml` and this folder's `mise.toml`.
The second file pins Rust for the catalogue crate:

```sh
mise exec -- task check
```

The checks use the shared conformance runner `skills/scripts/conformance.sh`
and Grove's core skills in `skills/looper`. Both are in this repository, so a
check needs no checkout and no network.

- `task check:conformance` checks the pack alone, then the aggregate of
  Grove's core and this pack. Conformance covers only the skills in
  `skills/`. It does not read `craft/`.
- `task check:catalogue` runs rustfmt, clippy and the tests of the catalogue
  crate. It then checks the catalogue's views against its guide and entries,
  and it runs shellcheck over the scripts.

The root task `check:pack-form` of the Ravel repository checks that every
skill of the pack uses Ravel's one skill form, through a development build of
Ravel. That check reads the craft skills too.

The general skill `drawing-figures` of the communication folder holds the
figure contract. `grove-design` loads it, and `visual-design-discussion.md`
reads it. The pack passes alone, and the aggregate reads each design kind and
each moved rule once.

## Provenance

The skills come from Grove commit `c800d311a541b02237f06b5a9b5ddba4c2993765`,
at these paths:

- `plugins/grove/skills/grove-design/`, with `SKILL.md`,
  `assets/diagram-viewer.html` and `references/visual-design-discussion.md`
- `plugins/grove/skills/grove-review-design/`
- `plugins/grove/skills/grove-integrate-review-design/`
- `plugins/linkuistics/skills/decision-records/`
- `plugins/linkuistics/skills/codebase-design/`, with `SKILL.md` and
  `references/design-examples.md`
- `plugins/linkuistics/skills/cli-tool-design/`, with `SKILL.md` and
  `references/auditing-and-refactoring.md`
- `plugins/linkuistics/skills/model-led-development/`, with `SKILL.md` and
  three files in `references/`

Grove keeps the full history of these files. This repository imports none of
it. The move made these changes:

- Each kind skill has the bare-name opening of Grove's external pack contract.
  The kinds have no other change.
- `model-led-development` names `doubt-driven-development` by its bare name.
  It cites Grove's formal-methods records by their public URLs. Those records
  stay in Grove.
- `decision-records/LICENSES/mattpocock-skills.LICENSE` is new. It is a copy
  of the file in Grove's spine.
- `plugins/design/PROVENANCE.md` holds the sections of Grove's
  `plugins/linkuistics/PROVENANCE.md` for the craft skills. The section of
  `model-led-development` names Grove's repository and its public URLs where
  the source said "this repository".

The decomposition method came later, from Grove commit
`a0e7825e50e7a72ddf380e215f5cacc7a0b2a6b1`. Grove commit `13cb9094ad7` had
added it there. The Looper took the method with its snapshot of Grove, and
the method then moved here:

- `plugins/linkuistics/skills/decomposition-design/` became
  `plugins/design/craft/decomposition-design/`.
- `crates/decomposition-catalogue/` and `scripts/catalogue-*.sh` kept their
  paths in this folder. The crate's default catalogue directory names the new
  path of the skill.
- The method's research, specs, evidence records and decision record kept
  their paths under `docs/`. Grove's own vocabulary section became
  `CONTEXT.md`.
- The 29 archives of the catalogue's evidence stay in Grove's history. The
  evidence README links each one at the Grove commit.

`discussing-designs-with-diagrams` comes from the line of Grove's closed workstream,
from commit `2482666b456`, the last version before its removal. Its text now
names the design pack where it named Grove's `grove` plugin. The opening of
`references/visual-design-discussion.md` comes from the same line. The
workstream's side of commit `f9ac98cf500` named the inputs in Grove and
outside Grove there. The opening keeps that meaning in controlled English.

Grove commit `84fba18c1f98b694bcf440181c3853a6ec343772` removed Grove's copies
of these files. Grove's core in `skills/looper` keeps that removal, so the
aggregate check reads each design kind once.

`decision-records` adapted passages of
[mattpocock/skills](https://github.com/mattpocock/skills), which uses the MIT
licence. It merged into the process folder's `recording-decisions` after this
folder's sitting. Its licence notice and its section of the provenance moved
with it.

## Licence

DesignSkills uses the Apache License 2.0, as Grove does. The `LICENSE` file
holds the full text.
