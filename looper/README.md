# grove

<!-- tc: pending because the conversion has not reached this part of the document -->

Grove is a hierarchical, self-extending workstream tool for AI coding agents.
It keeps a long project in a small, version-controlled task tree and launches
one fresh agent session at a time, with the harness, model and effort your own
policy selects for that task. The repository
also contains the agent skills used by those sessions.

## What's in this repository

| Product | Source | Purpose |
|---|---|---|
| Grove | [`crates/`](crates/) | The Rust workspace: two thin binaries over five library crates, the loop that launches one session per task among them. |
| Grove caller policies | [`assets/ravel-policy/`](assets/ravel-policy/) | Readable owner-editable policies and adapters for the Ravel launcher. |
| Skill sources | [`../skills/`](../skills/) | The product sources. [`plugins/packs.json`](plugins/packs.json) lists the five domains checked against Grove's kind contract. |

## Install Grove

From Ravel 2.1.0, a fresh installation uses `brew install linkuistics/taps/ravel`.
The unversioned formula provides `ravel`, `grove` and `grove-llm`, all seven skill
sources and the caller examples. Until that release is available, keep the
existing installation. Grove 22.15.0 was the last separate release.
See [switching an existing installation](docs/RELEASING.md#existing-installations)
before upgrading. The version each command prints identifies its component.

Grove resolves `ravel` on PATH and admits stable 2.x from 2.0.0. Read the
[caller examples](assets/ravel-policy/README.md) under
`$(brew --prefix ravel)/libexec/ravel-policy` before selecting a policy.
Keep relative imports together. Preserve existing configuration and review
permissions before use. The Rhai sample can launch Codex with full access.
[Launch policy](docs/USAGE.md#usage-launch-policy) explains selection.

## Browse a task tree

Run `grove view` for the `.grove` of the current directory, or
`grove view /path/to/worktree` for another tree. The browser is permanently
read-only and needs no jj workspace, launch policy or installed skills. It
never searches parent directories. Files render as formatted Markdown and
refresh automatically every 500 ms. `r` requests an immediate refresh.

Tab switches between tree navigation and file scrolling. These keys do the
rest:

- Arrows or hjkl navigate.
- Enter or Space folds a branch.
- Home/End or gg/G jumps to the first or the last row.
- PageUp/PageDown, f/b and Ctrl-f/Ctrl-b move a page. d/u and Ctrl-d/Ctrl-u
  move half a page. In the tree, the cursor and the view move together.
- zz, zt and zb scroll the cursor row to the middle, the top or the bottom of
  the tree pane.
- Left/Right scrolls wide code and tables.
- `?` shows key help.
- q or Ctrl-c quits.

Resize reflows prose and keeps the reading location. Returning to a file
restores its saved position. Selection follows permanent keys across renames,
moves and retirement. Replacing the root gives a fresh view.

Reading positions follow unchanged source passages through edits, including on
revisit. Removed passages fall back to nearby surviving text. Identical
passages use source context and proximity to choose consistently.

While a writer holds the tree, reads show WAITING and retry without blocking
input. Quit, handled termination signals and errors restore the terminal.
Unwinding panics restore it before they print their diagnostic. See
[Viewing a tree](docs/USAGE.md#usage-viewing-tree) for details and recovery.

## Skills

The [product release](../docs/adr/the-programs-and-skills-ship-together.md)
installs the following sources from the same revision.

| Source | Location | Content |
| --- | --- | --- |
| `looper` | The Ravel repository, [`skills/looper`](../skills/looper/README.md) | Grove's methodology: the spine, the kinds of core and `configuring-grove-session-launches` |
| `requirements` | The Ravel repository, [`skills/requirements`](../skills/requirements/README.md) | The requirements kinds. The first leaf of a fresh grove is a `requirements` leaf |
| `design` | The Ravel repository, [`skills/design`](../skills/design/README.md) | The design kinds, and the craft skills `designing-code-structure-and-interfaces`, `designing-command-line-tools-for-ai-agents` and `choosing-design-checks-and-implementing-from-checked-models` |
| `engineering` | The Ravel repository, [`skills/engineering`](../skills/engineering/README.md) | The impl and prototype kinds, and the craft skills: six `applying-<language>-coding-conventions` skills, `using-codebase-memory`, `simplifying-a-repository-while-preserving-its-contracts` and `challenging-decisions-during-development` |
| `research` | The Ravel repository, [`skills/research`](../skills/research/README.md) | The research kinds |
| `communication` | The Ravel repository, [`skills/communication`](../skills/communication/README.md) | The editorial kinds `draft`, `copy-edit`, `art` and `proof`, the `clarity-review` kind, and the craft skills `writing-in-controlled-english` and `writing-code-walkthroughs` |
| `process` | [`skills/process`](../skills/process/) | Shared craft skills, including decision records and specifications |

Homebrew links the sources under `$(brew --prefix)/share/ravel/skills`.
[Directory delivery](docs/USAGE.md#usage-directory-route) gives each launch
its own snapshot. An archive includes the same payload. Check its installation
record and configure sources explicitly if the default directory is unavailable.

Other formulae of the tap install more skill sources in the same way:

| Formula | Skills |
| --- | --- |
| `personal` | The owner's craft skills `machine-environment`, `using-jujutsu` and `authoring-conventions`, from [PersonalSkills](https://github.com/Linkuistics/PersonalSkills). The formula also holds the `guardrail` plugin for Claude Code |
| `testanyware` | The skill `using-testanyware`, with TestAnyware's executables |
| `superpowers` | The development workflow skills of [superpowers](https://github.com/obra/superpowers) |
| `quint-llm-kit` | The Quint specification skills of [quint-llm-kit](https://github.com/quint-co/quint-llm-kit) |

Before unlinking separate Grove, follow the
[writing-hooks removal steps](../launcher/docs/package-upgrade.md#with-separate-grove).
See [hook adapters](docs/USAGE.md#usage-hook-adapters) for the new setup.
The older `linkuistics` marketplace is separate. Removing it uninstalls
its plugins, so verify replacements for those plugins first.

Grove releases up to 22.8 installed Codex skills automatically in
`~/.agents/skills` at startup. Later releases do not. They leave those links and
the snapshots under `~/.agents/.grove` unchanged, and the links keep working
while their targets exist. To remove the links, follow the
[optional cleanup procedure](docs/USAGE.md#usage-codex-cleanup). It keeps
`~/.agents/.grove`.

See [`plugins/README.md`](plugins/README.md) for the catalogue, the ownership
rules and the layout of each source.

## Documentation

- [Usage](docs/USAGE.md) — the bare `grove` lifecycle, the `grove-llm` verbs
  over the task tree, and the start-to-finish workflow.
- [Ravel](https://github.com/Linkuistics/Ravel) — launcher CLI;
  [Grove caller assets](assets/ravel-policy/README.md) — ordinary Rhai policies,
  and task conventions.

- [Architecture](docs/ARCHITECTURE.md) — the design decisions, constraints and
  measurement records behind the runtime, the task tree and the VCS seam.
- [System overview](docs/walkthroughs/overview/README.md) — the `grove` binary
  read page by page, with the runtime flow, the two command surfaces and the
  module map its one call reaches; the other code walkthroughs sit beside it
  under `docs/walkthroughs/`.
- [Releasing](docs/RELEASING.md) — cutting a version, publishing release
  archives, and updating the Homebrew tap.
- [Grove vocabulary](CONTEXT.md) and the [context map](CONTEXT-MAP.md).
- [Runtime agent methodology](../skills/looper/plugins/looper/skills/grove/SKILL.md) and its
  adjacent format guides.
- [Skill plugin documentation](plugins/README.md).
- [Technical communication](../skills/communication/docs/technical-communication.md)
  in the communication folder — the always-on controlled-English skill: what it does, how
  to activate its hooks, how to turn it off, and how to read its reply log.
