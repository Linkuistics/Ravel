# ResearchSkills

ResearchSkills is the research pack of
[Grove](../../looper/). It ships Grove's research
session kinds as agent skills. Grove's core supplies the spine that each kind
loads.

## Kinds

| Kind | Skill | Purpose |
| --- | --- | --- |
| `research-a` | `grove-research-a` | Surveys the literature and the prior art on one question, with a source for each claim |
| `research-b` | `grove-research-b` | Writes a second survey of the same question, from the same task text |
| `combine-research` | `grove-combine-research` | Merges everything that the two surveys cover into one document, and flags each disagreement |

The `surveying-literature-and-prior-art` skill holds the procedure that `research-a` and
`research-b` share. It is not a kind. Each half loads it after Grove's `grove`
skill.

## Layout

The source directory is `plugins/research`. It is the Ravel source directory,
in Ravel's one skill form, with no harness manifest. Its only root is `skills`, which holds the
three kind skills and the family skill. The repository root holds the files
that the pack does not deliver: this README, the licence, the Taskfile and the
documents in `docs/`.

Grove's [pack contract](../../looper/docs/specs/external-pack-contract.md)
states the layout, the references between skills and the conformance rules.

## Documents

The corpus review of the Ravel repository wrote these documents. They record
what each skill must make an agent do, and the changes that the review
proposed.

| Path | What it is |
| --- | --- |
| `docs/semantics/surveying-literature-and-prior-art.md` | The record of the intended semantics of `surveying-literature-and-prior-art`: what it makes an agent do, not do and be free to do |
| `docs/semantics/grove-research-a.md` | The record of the intended semantics of `grove-research-a` |
| `docs/semantics/grove-research-b.md` | The record of the intended semantics of `grove-research-b` |
| `docs/semantics/grove-combine-research.md` | The record of the intended semantics of `grove-combine-research` |
| `docs/semantics/proposals.md` | The substantive changes to the research skills that the corpus review proposed, which the owner decided |

## Install

[Ravel 2.1.0](../../README.md#installed-skills) includes this pack in
the unversioned `ravel` formula. The source ID is `research`. Homebrew
links it into `$(brew --prefix)/share/ravel/skills/research`.
Ravel delivers the skills to sessions. No native plugin registration
is needed.

### Development

A checkout of this repository can serve as a trial source. Name
`<checkout>/skills/research/plugins/research` with the root `skills` in the `skills` object of the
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

## Provenance

The skills come from Grove commit `6eb881035a8eea1f4bb91ca1394dcbe7ddf1ec2e`,
at these paths:

- `plugins/grove/skills/grove-research-a/`
- `plugins/grove/skills/grove-research-b/`
- `plugins/grove/skills/grove-combine-research/`
- `plugins/grove/skills/grove/references/research.md`, which is now
  `plugins/research/skills/surveying-literature-and-prior-art/SKILL.md`

Grove keeps the full history of these files. This repository imports none of
it. The move changed the opening paragraph of each kind skill and added the
frontmatter of the family skill. It changed no other text.

Grove commit `57414e00cd876a9c0e1f8021786384ba7e368580` removed Grove's copies
of these files. Grove's core in `skills/looper` keeps that removal, so the
aggregate check reads each research skill once.

## Licence

ResearchSkills uses the Apache License 2.0, as Grove does. The `LICENSE` file
holds the full text.
