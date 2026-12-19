# Skill sources

Ravel ships [seven sources](../README.md#skills) from one revision. Its
`looper` source provides the core skills. `process` provides shared craft
skills, including `recording-decisions` and `writing-specs`. The five domain
sources below also provide session kinds. [`packs.json`](packs.json) names
their local directories so `task check:packs` can check them individually
and with core. See [the vocabulary](CONTEXT.md) for packaging terms.

## `grove` — the methodology, as skills

Grove's own methodology: one shared `grove` spine skill, with one
`grove-<kind>` skill per session kind beside it. The skill folder
`skills/looper/plugins/looper/` is the source that Ravel copies into
the keg. Its own
[`skills/looper/README.md`](../../skills/looper/README.md) carries the fatness rule, the migration
ledger, and the dependency-free conformance runner that asserts delivery over the
shipped skill set.

Grove skills declare `harnesses: [any]`. The key stays as metadata, and no
installer reads it.

The `configuring-grove-session-launches` operator skill installs, inspects and edits the owner's
Ravel policy, which selects the harness, model and effort for each
session kind, with its owner settings and per-checkout choice file. It is
available without a task tree and is not a lifecycle kind.

## `requirements` — the requirements kinds

<!-- tc: on -->

The requirements kinds `requirements`, `review-requirements` and
`integrate-review-requirements` ship in
[`skills/requirements`](../../skills/requirements/README.md). The
skill `grove-requirements` holds its interview procedure, `grilling.md`. A fresh grove starts with a
`requirements` leaf, so a user who starts a grove needs this plugin.

The review and integration kinds are families across packs. Their procedures,
`references/review.md` and `references/integrate-review.md`, stay in the
spine. The two family members of the pack load `grove` and read those files
there.

## `design` — the design kinds and craft skills

<!-- tc: on -->

The design kinds `design`, `review-design` and `integrate-review-design` ship in
[`skills/design`](../../skills/design/README.md). The skill
`grove-design` holds its visual design procedure and its diagram viewer.

The plugin `design` also holds four craft skills in its `craft/` root:

| Skill | Loads when | Notes |
|-------|-----------|-------|
| `designing-command-line-tools-for-ai-agents` | by description | checklist in `SKILL.md`, audit detail in `references/` |
| `designing-code-structure-and-interfaces` | by description | deep modules, structural simplicity and testable seams by Ousterhout, Hickey and Feathers. Its worked examples are in `references/` |
| `decomposition-design` | by description | runs a bounded redesign campaign that changes the decisions that keep a system's parts from being understood, changed or checked separately. Experimental pending the issue 9 review |
| `choosing-design-checks-and-implementing-from-checked-models` | by description | routes a specification question to the instrument that answers it, then lets the checked model lead the implementation. The routing table and the log format are in `references/` |

The ADR and spec formats are in the process folder, as
`decision-record-format.md` of `recording-decisions` and `spec-format.md` of
`writing-specs`. `designing-code-structure-and-interfaces` deepens the spec format, and the format
binds without it. `recording-decisions` also holds the content of
`decision-records`, which this table listed until the two skills merged.

The review and integration kinds are families across packs, as for
`requirements`. The two family members of the pack load `grove` and read their
family files in the spine.

## `engineering` — the engineering kinds and craft skills

<!-- tc: on -->

The engineering kinds `impl`, `review-impl`, `integrate-review-impl`,
`prototype`, `review-prototype` and `integrate-review-prototype` ship in
[`skills/engineering`](../../skills/engineering/README.md). The
skill `grove-impl` holds its licence file in `LICENSES/`.

The plugin `engineering` also holds nine craft skills in its `craft/` root:

| Skill | Loads when | Notes |
|-------|-----------|-------|
| `applying-rust-coding-conventions` | `*.rs` | |
| `applying-python-coding-conventions` | `*.py` | |
| `applying-elixir-coding-conventions` | `*.ex`, `*.exs` | |
| `applying-bash-coding-conventions` | `*.sh`, `*.bash` | |
| `applying-swift-coding-conventions` | `*.swift` | |
| `applying-typescript-coding-conventions` | `*.ts`, `*.tsx` | |
| `challenging-decisions-during-development` | by description | in-flight adversarial verification. A fresh-context reviewer tries to disprove a non-trivial decision before it stands |
| `simplifying-a-repository-while-preserving-its-contracts` | by description | contract-preserving repository simplification. It consolidates current-state documents, removes proven-dead artifacts and reconciles every consumer |
| `using-codebase-memory` | by description | queries a codebase knowledge graph from any shell through the `codebase-memory-mcp` command line. The silent failure modes are in `references/` |

The six language skills are the whole of the coding-standard coverage. No
language-neutral coding skill exists. A language without a skill here, such as
Go, Java or C, therefore triggers no coding standard, and no test-first rule.
A new language needs a new skill. The design rules in `designing-code-structure-and-interfaces` apply
to every language, and the `design` source ships that skill.

In Claude Code, the `paths:` frontmatter loads each language skill by file
type. Other harnesses ignore `paths:` and use the `description`.

The review and integration kinds are families across packs, as for
`requirements`. The four family members of the pack load `grove` and read
their family files in the spine.

## `research` — the research kinds

<!-- tc: on -->

The research kinds `research-a`, `research-b` and `combine-research` ship in
[`skills/research`](../../skills/research/README.md). Its source
`research` also holds the `surveying-literature-and-prior-art` skill, the procedure that the two
survey halves share.

## `communication` — the editorial kinds and writing craft skills

The editorial kinds `draft`, `copy-edit`, `art` and `proof` ship in the skill
folder [`skills/communication`](../../skills/communication/README.md). Until 9 December
2026, that folder was `skills/writing`, and before the first
merge stage it was the repository
[WritingSkills](https://github.com/Linkuistics/WritingSkills). Its plugin
`communication` also holds the `coordinating-editorial-stages` skill, the procedure that
the four stages share.

The [communication catalogue](../../skills/communication/README.md) lists
the editorial and craft skills. In Lua, apply `writing-in-controlled-english`
to activate its hooks. See [hook adapters](../docs/USAGE.md#usage-hook-adapters)
for migration from native hooks.

## `personal` and `guardrail` — personal skills, from PersonalSkills

<!-- tc: on -->

The owner's personal skills ship in their own repository,
[PersonalSkills](https://github.com/Linkuistics/PersonalSkills).

The plugin `personal` holds three craft skills in its `craft/` root, and it has
no `skills/` root:

| Skill | Loads when | Notes |
|-------|-----------|-------|
| `machine-environment` | project setup, development commands, toolchains or persistent configuration on Antony's Mac | mise selects project tools, Taskfiles keep workflows, mise bootstrap owns machine setup, and the Obsidian manual supplies current details. It declares `assumes-personal-setup: true` |
| `using-jujutsu` | by description | drives version control through Jujutsu in a jj-enabled repository, and through Git elsewhere. The command surface and the Git-to-jj mapping are in `references/` |
| `authoring-conventions` | by hand (`/authoring-conventions`, user-invoked) | the house `SKILL.md` conventions, a thin delta over the `writing-skills` skill of superpowers |

The plugin `guardrail` holds only the user-invoked skill `guardrail`. The skill
turns on a session-scoped `PreToolUse` hook, which asks for confirmation before
a destructive shell command or an edit outside the project. It declares
`harnesses: [claude-code]`, so it is a native plugin, and no Ravel root reaches
it.

The `personal` formula pins one PersonalSkills commit. It installs
`plugins/personal` as the Ravel source `personal`, and `plugins/guardrail` as
the native plugin `libexec/plugins/guardrail`. Its keg holds the Claude Code
marketplace file `personal`, so the human registers `guardrail@personal` once
from the keg. Grove's `task check:packs` reads neither directory, because
Grove's pack record names the five domain packs only. The pack's own
`task check` checks the skills and the hook script.

<!-- tc: pending because the conversion has not reached this part of the document -->

## `testanyware` — GUI testing in isolated VMs

<!-- tc: on -->

The skill `using-testanyware` tells an agent to drive a GUI app inside an
isolated macOS, Linux or Windows VM through the `testanyware` command. The app
then does not touch the host. The plugin is not in this repository. It is
`plugins/testanyware` in the
[TestAnyware](https://github.com/Linkuistics/TestAnyware) repository. The
`testanyware` formula installs it with TestAnyware's executables, as the Ravel
source `testanyware`. TestAnyware's README states the source directory and its
checks.

<!-- tc: pending because the conversion has not reached this part of the document -->

## Install

Follow [Install Grove](../README.md#install-grove). Homebrew places the
sources in the unversioned Ravel installation. A separately installed
source such as `personal` keeps its own formula.

<a id="install--codex"></a>
### Codex skills that earlier Grove releases installed

<!-- tc: pending because the conversion has not reached this part of the document -->

Grove releases up to 22.8 installed every bundled Codex-compatible skill in
`~/.agents/skills` at bare startup. Those links point through
`~/.agents/.grove/current` into complete snapshots under
`~/.agents/.grove/snapshots`. In `~/.codex/skills`, those releases also
repointed existing links to Grove plugin skills in the same way.

Later releases leave all of that unchanged. They do not adopt, repair, repoint
or remove it, and no upgrade does either. The
links keep working while their snapshots remain, but they no longer follow a
Grove upgrade. Readers that already resolved an old snapshot keep their files.

When both a provisioned link and a Ravel delivery supply one skill, the agent
can see both copies. Keep the old installation, or remove its links
by hand under the
[optional cleanup procedure](../docs/USAGE.md#usage-codex-cleanup). That
procedure first stops every process that can read the entries. It keeps the
snapshots.
Path shape alone does not show that Grove wrote an entry.

## Skill metadata

Each `SKILL.md` carries a `harnesses:` frontmatter key. The value is `[any]`,
or an allowlist such as `[claude-code]`. A skill can also declare
`assumes-personal-setup: true`. Both keys stay as metadata. No installer reads
them. [`CONTEXT.md`](CONTEXT.md) defines both
keys.

## Versioning

The programs and sources [ship together](../docs/RELEASING.md#a-pack-change).
Source IDs remain stable across releases. A change to an installed skill
reaches new sessions after a Ravel upgrade. Existing snapshots stay intact.

## Editing a skill

Edit the `SKILL.md` under `<plugin>/skills/<name>/` (or `<plugin>/craft/<name>/`
for a craft skill) and commit. Keep
`description` sharp (a capability clause plus an explicit *Use when …* trigger)
and the body concise — an invoked skill stays in context for the rest of the
session. The house conventions are the `authoring-conventions` skill of
PersonalSkills (`/authoring-conventions`).

Each external pack keeps the provenance of its own skills in
`plugins/<plugin>/PROVENANCE.md`. The table of authoring sources is in the
[provenance file of `personal`](https://github.com/Linkuistics/PersonalSkills/blob/main/plugins/personal/PROVENANCE.md).
