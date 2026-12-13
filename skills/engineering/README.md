# EngineeringSkills

EngineeringSkills is the engineering pack of
[Grove](https://github.com/Linkuistics/grove). It ships Grove's `impl` and
`prototype` session kinds, their review and integration steps, and thirteen
engineering craft skills as agent skills. Grove's core supplies the spine that
each kind loads.

## Kinds

| Kind | Skill | Purpose |
| --- | --- | --- |
| `impl` | `grove-impl` | Produces code, documents or tests that ship, and verifies each framework decision that depends on a version against the official source |
| `review-impl` | `grove-review-impl` | Reads one implementation without the conversation that produced it, tries to break it, and reports findings without fixes |
| `integrate-review-impl` | `grove-integrate-review-impl` | Checks each finding of one `review-impl` session and applies the findings that are real |
| `prototype` | `grove-prototype` | Builds a cheap, deliberately throwaway artifact for a person to react to. The reaction is the deliverable |
| `review-prototype` | `grove-review-prototype` | Reads one prototype without the conversation that produced it, challenges it, and reports findings without fixes |
| `integrate-review-prototype` | `grove-integrate-review-prototype` | Checks each finding of one `review-prototype` session and applies the findings that are real |

`grove-impl` adapts a passage of
[addyosmani/agent-skills](https://github.com/addyosmani/agent-skills). Its own
`LICENSES/addyosmani-agent-skills.LICENSE` holds that licence text.
`grove-impl` also names the common skill's `references/execute.md`, which
sends an adversarial review to a separate `review-impl` leaf.

The review and integration kinds belong to families whose members ship in
several packs. Their family procedures therefore stay in Grove's spine, as
`references/review.md` and `references/integrate-review.md`. Each of the four
kinds loads the `grove` skill and then reads its family file there.

## Craft skills

| Skill | Purpose |
| --- | --- |
| `applying-bash-coding-conventions` | The default coding style for Bash scripts. The repository's own configuration wins |
| `applying-elixir-coding-conventions` | The default coding style for Elixir code. The repository's own configuration wins |
| `applying-python-coding-conventions` | The default coding style for Python code. The repository's own configuration wins |
| `applying-rust-coding-conventions` | The default coding style for Rust code. The repository's own configuration wins |
| `applying-swift-coding-conventions` | The default coding style for Swift code. The repository's own configuration wins |
| `applying-typescript-coding-conventions` | The default coding style for TypeScript code. The repository's own configuration wins |
| `using-codebase-memory` | Queries a knowledge graph of a codebase through the command line of `codebase-memory-mcp` |
| `simplifying-a-repository-while-preserving-its-contracts` | Simplifies a mature repository and keeps each contract that its consumers use |
| `challenging-decisions-during-development` | Tests a non-trivial decision while the work is in progress. A fresh subagent that has not seen the agent's reasoning tries to disprove it |
| `maintaining-a-taskfile` | Runs a project's repeatable development work through its Taskfile, and adds each reusable task that the work reveals |
| `checking-a-repository-wide-claim` | Checks a claim about a whole repository with controls that must fail on a known defect. It also covers the removal of a false clause from prose |
| `taking-a-measurement` | Takes a measurement whose subjects stay frozen during the run, and checks a rerun item by item |
| `supervising-delegated-work` | Keeps each delegated task visible, and keeps the terminal and the completion authority with the parent session |

A craft skill is guidance that a session of any kind can use. No Grove mandate
names it.

The last four skills hold the working rules that left Grove's common skill,
`grove`, in `engineering-skills-k188`. Grove's common skill loads each of them,
so every Grove session reaches them. A session outside Grove finds each one by
its description.

`challenging-decisions-during-development` has a section, "Composition with Grove", that yields
to Grove's review routing inside a Grove leaf. The doubt check below compares
that section with Grove's text.

## Layout

The source directory is `plugins/engineering`. It is the Ravel source
directory, in Ravel's one skill form, with no harness manifest. It has two
roots:

- `skills` holds the six kind skills.
- `craft` holds the thirteen craft skills.

Ravel reads both roots. `plugins/engineering/PROVENANCE.md` holds the
sources of the craft skills. The repository root holds the files that the pack
does not deliver. They are this README, the licence, the Taskfile, the doubt
check in `scripts/` and the documents in `docs/`.

Grove's external pack contract, `docs/specs/external-pack-contract.md` in the
Grove repository, states the layout, the references between skills and the
conformance rules.

## Documents

The corpus review of the Ravel repository wrote these documents. They record
what each skill must make an agent do, and the changes that the review
proposed.

| Path | What it is |
| --- | --- |
| `docs/semantics/applying-bash-coding-conventions.md` | The record of the intended semantics of `applying-bash-coding-conventions`: what it makes an agent do, not do and be free to do |
| `docs/semantics/applying-elixir-coding-conventions.md` | The record of the intended semantics of `applying-elixir-coding-conventions` |
| `docs/semantics/applying-python-coding-conventions.md` | The record of the intended semantics of `applying-python-coding-conventions` |
| `docs/semantics/applying-rust-coding-conventions.md` | The record of the intended semantics of `applying-rust-coding-conventions` |
| `docs/semantics/applying-swift-coding-conventions.md` | The record of the intended semantics of `applying-swift-coding-conventions` |
| `docs/semantics/applying-typescript-coding-conventions.md` | The record of the intended semantics of `applying-typescript-coding-conventions` |
| `docs/semantics/grove-impl.md` | The record of the intended semantics of `grove-impl` |
| `docs/semantics/grove-review-impl.md` | The record of the intended semantics of `grove-review-impl` |
| `docs/semantics/grove-integrate-review-impl.md` | The record of the intended semantics of `grove-integrate-review-impl` |
| `docs/semantics/grove-prototype.md` | The record of the intended semantics of `grove-prototype` |
| `docs/semantics/grove-review-prototype.md` | The record of the intended semantics of `grove-review-prototype` |
| `docs/semantics/grove-integrate-review-prototype.md` | The record of the intended semantics of `grove-integrate-review-prototype` |
| `docs/semantics/challenging-decisions-during-development.md` | The record of the intended semantics of `challenging-decisions-during-development` |
| `docs/semantics/simplifying-a-repository-while-preserving-its-contracts.md` | The record of the intended semantics of `simplifying-a-repository-while-preserving-its-contracts` |
| `docs/semantics/using-codebase-memory.md` | The record of the intended semantics of `using-codebase-memory` |
| `docs/semantics/maintaining-a-taskfile.md` | The record of the intended semantics of `maintaining-a-taskfile` |
| `docs/semantics/checking-a-repository-wide-claim.md` | The record of the intended semantics of `checking-a-repository-wide-claim` |
| `docs/semantics/taking-a-measurement.md` | The record of the intended semantics of `taking-a-measurement` |
| `docs/semantics/supervising-delegated-work.md` | The record of the intended semantics of `supervising-delegated-work` |
| `docs/semantics/proposals.md` | The substantive changes to the engineering skills that the corpus review proposed. The owner decided each of them |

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
keg holds the source directory `plugins/engineering` at
`share/ravel/skills/engineering`. Homebrew links it into
`$(brew --prefix)/share/ravel/skills/`.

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
`<checkout>/plugins/engineering` with the roots `skills` and `craft` in the `skills` object of the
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

- `task check:doubt` checks the composition of `challenging-decisions-during-development` with
  Grove. `scripts/doubt-composition.sh` holds the skill's half of seven
  assertions that Grove's tests moved to this pack. Each assertion also reads
  one matching phrase from Grove's core skills in `skills/looper`. Then
  `scripts/doubt-composition.test.sh` runs the controls. For each assertion,
  a mutated copy of the skill and a mutated copy of Grove's file must each
  fail that assertion alone.
- `task check:socket` tests the recovery tool of `using-codebase-memory`
  with temporary Unix sockets. It checks the removal of a confirmed
  pair and the preservation of a live, changed or uncertain endpoint.
  It needs no installed graph server.
- `task check:conformance` checks the folder alone, then the run of Grove's
  core. This folder is a general folder, so conformance reads the kind skills
  in `skills/` and the general skills in `craft/`. The run of core supplies
  the communication, process and engineering folders.

`check:doubt` and `check:socket` check craft skills. The root task
`check:pack-form` of the Ravel repository checks that every skill of the pack
uses Ravel's one skill form, through a development build of Ravel.

The pack passes alone. The aggregate reads each engineering kind and each
moved rule once.

The doubt check reads Grove's text in `skills/looper`. A change of Grove's
wording therefore reaches this check at once.

## Tool requirements

The skills name these tools. A session needs only the tools of the skill that
it uses.

| Skill | Tools |
| --- | --- |
| `applying-bash-coding-conventions` | Bash, ShellCheck, shfmt and bats-core |
| `applying-elixir-coding-conventions` | Elixir and Mix, with `mix format`, Credo and Dialyzer |
| `applying-python-coding-conventions` | Python, uv, Ruff, pyright and pytest. mypy is acceptable in an existing project |
| `applying-rust-coding-conventions` | Rust and Cargo, with rustfmt and Clippy |
| `applying-swift-coding-conventions` | Swift and SwiftPM, with swift-format and SwiftLint |
| `applying-typescript-coding-conventions` | TypeScript, Biome and vitest. Node.js, pnpm or Bun as the project configures |
| `using-codebase-memory` | `codebase-memory-mcp`. The skill names the version that its behaviour notes describe. The optional macOS recovery tool uses Python 3.10 or later |
| `maintaining-a-taskfile` | Task |
| `checking-a-repository-wide-claim` | ripgrep, in its examples. Any search tool can do the checks |

The checks of this pack need Bash, Git and Task.

## Provenance

The skills come from Grove commit `d65914d57015d88924edf5dc9d22df467ff82264`,
at these paths:

- `plugins/grove/skills/grove-impl/`, with `SKILL.md` and
  `LICENSES/addyosmani-agent-skills.LICENSE`
- `plugins/grove/skills/grove-prototype/`
- `plugins/grove/skills/grove-review-impl/`
- `plugins/grove/skills/grove-integrate-review-impl/`
- `plugins/grove/skills/grove-review-prototype/`
- `plugins/grove/skills/grove-integrate-review-prototype/`
- `plugins/linkuistics/skills/coding-style-bash/`,
  `coding-style-elixir/`, `coding-style-python/`, `coding-style-rust/`,
  `coding-style-swift/` and `coding-style-typescript/`
- `plugins/linkuistics/skills/simplify-project/`
- `plugins/linkuistics/skills/using-codebase-memory/`, with `SKILL.md` and
  `references/reading-the-graph.md`
- `plugins/linkuistics/skills/doubt-driven-development/`, with `SKILL.md` and
  two files in `references/`

The four rows of `plugins/engineering/conformance/rules.tsv` come from Grove's
`plugins/grove/conformance/rules.tsv` at that commit. The doubt check holds the
skill's half of assertions from Grove's
`crates/grove-llm/tests/composition_guidance.rs` and
`crates/grove-llm/tests/session_kind_guidance.rs`.

Grove keeps the full history of these files. This repository imports none of
it. The move made these changes:

- Each kind skill has the bare-name opening of Grove's external pack contract.
  The kinds have no other change.
- `doubt-driven-development/references/measured-workstream.md` links Grove's
  `docs/candidate-lessons.md` by its public URL. That record stays in Grove.
- `doubt-driven-development/LICENSES/addyosmani-agent-skills.LICENSE` is new.
  It is a copy of the file of `grove-impl`.
- `plugins/engineering/PROVENANCE.md` holds the section of Grove's
  `plugins/linkuistics/PROVENANCE.md` for `doubt-driven-development`. The
  other eight craft skills have no section there.

The other craft skills have no change.

The four skills of the working rules came later. Their source is Grove's
`references/execute.md` at the Grove snapshot: the snapshot commit `d6f362ff`
on Ravel's `main` holds it, at `looper/plugins/grove/skills/grove/`. That
commit holds Grove's `main` at commit `a0e7825e`, the release commit of Grove
v22.15.0. `plugins/engineering/PROVENANCE.md` names the section of each skill.
Ten rows of `plugins/engineering/conformance/rules.tsv` moved with them from
the manifest of Grove's core.

Grove commit `f45c5a53796f2a5bf634fec340cb0d7aef63e184` removed Grove's copies
of these files. Grove's core in `skills/looper` keeps that removal, so the
aggregate check reads each engineering kind once.

`grove-impl` and `challenging-decisions-during-development` adapt passages of
[addyosmani/agent-skills](https://github.com/addyosmani/agent-skills), which
uses the MIT licence. Each holds that licence text in its own `LICENSES/`.

## Licence

EngineeringSkills uses the Apache License 2.0, as Grove does. The `LICENSE`
file holds the full text.
