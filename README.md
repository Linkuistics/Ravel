# Ravel

Ravel is one product made of peer components. Each component lives in a
directory of its own, with its own tasks, tools and documents. No component
owns the root of this repository. The decision record
[`the-product-components-are-peers`](docs/adr/the-product-components-are-peers.md)
explains the layout.

## Components

- **[Launcher](launcher/)**, in `launcher/`. The launcher is the `ravel`
  program. It runs LLM sessions in agent harnesses, such as Claude Code and
  Codex, as supervised parts of another program. Its
  [README](launcher/README.md) explains the installation and points to its
  book.
- **[Looper](looper/)**, in `looper/`. The Looper holds Grove's programs,
  `grove` and `grove-llm`. They drive a workstream as a tree of task files
  under `.grove/`, and they run each session of the workstream through the
  launcher. Its [README](looper/README.md) explains the method and its
  programs.
- **Skills**, in `skills/`. This directory holds every skill of the product.
  Each folder in it holds one skill pack and takes the source ID of the pack
  as its name. Packs supply [Grove](looper/) session kinds, general skills or
  both. The packs share their tool pins in `skills/mise.toml`. A tool that
  several packs use lives in `skills/scripts/`.
  - **[Looper](skills/looper/)**, in `skills/looper/`. It ships Grove's core
    skills: the spine, the `planning` and `finish` kinds and
    `configuring-grove-session-launches`.
  - **[Requirements](skills/requirements/)**, in `skills/requirements/`. It
    ships the requirements kinds.
  - **[Engineering](skills/engineering/)**, in `skills/engineering/`. It
    ships the `impl` and `prototype` kinds and engineering craft skills.
  - **[Research](skills/research/)**, in `skills/research/`. It ships the
    research kinds.
  - **[Communication](skills/communication/)**, in `skills/communication/`.
    It ships the editorial kinds and writing craft skills.
  - **[Process](skills/process/)**, in `skills/process/`. It supplies
    the skills for decision records, specifications and the glossary.
  - **[Design](skills/design/)**, in `skills/design/`. It ships the design
    kinds and design craft skills.
- **Universal Refinement Grammar**, in `universal-grammar/`. Its two
  components keep separate tools, because one is in Python and one is in
  Rust.
  - **[UniversalGrammar](universal-grammar/core/)**, in
    `universal-grammar/core/`. It discovers how authors explain technical
    subjects, from whole books down to explanatory episodes. Its pipeline
    reads a personal library, and version control excludes that library and
    the data derived from it.
  - **[Visualiser](universal-grammar/visualiser/)**, in
    `universal-grammar/visualiser/`. It is a workbench for hand-written
    grammars of steps. It traces sequences of steps through a grammar and
    draws the rules as diagrams.

## Installed skills

Starting with Ravel 2.1.0, the unversioned `linkuistics/taps/ravel`
formula supplies `ravel`, `grove`, `grove-llm` and all seven sources
[at one revision](docs/adr/the-programs-and-skills-ship-together.md).
For a fresh installation, install that formula from the trusted tap.
If you already have Grove, follow the migration notes for the release
before upgrading. The two formulae need some of the same links.

Homebrew exposes each source in `$(brew --prefix)/share/ravel/skills`.
Each entry leads to that release's private copy under
`$(brew --prefix ravel)/libexec/skill-sources`. The core source is now
`looper`, and `communication` replaces `writing`. Update explicit source
names and point imports of Grove's examples at
`$(brew --prefix ravel)/libexec/ravel-policy`. Keep the examples together
so their relative imports work.

Under Lua, select the skills you need in the configuration. Under Rhai,
explicit sources replace the default sources. See
[skill discovery](launcher/docs/specs/skill-discovery.md#default-skill-directory)
for the settings and the installed layout.

## Work in a checkout

[mise](https://mise.jdx.dev/) supplies the tools. Each component declares the
programs that its tasks call in its own `mise.toml`. mise installs a missing
tool when a command runs through it.

To check every component, run the root `check` task at the root of the
checkout:

```sh
mise exec -- task check
```

The root `check` runs the `check` task of each component in that component's
directory and tool environment. To check the packaged skills and policy
examples alone, run `mise exec -- task check:release-payload`. It stages
the current jj revision in a disposable directory, runs the development
launcher with isolated settings and checks that damaged copies fail.

To run another task of a component, run it in that component's directory.
For example, this command builds the launcher from the root:

```sh
mise exec -C launcher -- task build
```

[`CONTEXT-MAP.md`](CONTEXT-MAP.md) lists the glossary of each component.

To add a harness or connect a model service, follow the
[repository skill for harnesses and providers](.ravel/skills/adding-ravel-harnesses/SKILL.md).
It covers adapter changes, offline checks and the evidence to collect
in an approved live trial. The same guide is linked from `.agents/skills`
for clients that look there. For a Lua launch, see how to
[share skills and routes across trusted repositories](launcher/docs/specs/skill-discovery.md#project-skills).

## Licence

Licensed under [Apache-2.0](LICENSE).
