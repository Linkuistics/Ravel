# CommunicationSkills

CommunicationSkills is the communication pack of
[Grove](https://github.com/Linkuistics/grove). It ships Grove's editorial
session kinds, their shared procedure, the clarity-review kind and six craft
skills as agent skills.
Two craft skills hold writing rules, and two hold the rules for documents and
figures. Two hold the rules for each text for a person and for a question
that asks a person to decide. Grove's core supplies the spine that each kind
loads.

## Kinds

| Kind | Skill | Purpose |
| --- | --- | --- |
| `draft` | `grove-draft` | Produces a document from its sources and its human-authored structure brief, and owns structure and technical truth |
| `copy-edit` | `grove-copy-edit` | Corrects sentences, terminology and consistency with the document's prose contract, without restructuring |
| `art` | `grove-art` | Makes the document's figures, in the medium that its contract admits |
| `proof` | `grove-proof` | Reads the whole document a final time, with every class in charter |
| `clarity-review` | `grove-clarity-review` | Judges whether a person can read and understand one text, through a fresh subagent that reads only that text. It reports findings and changes nothing |

The four kinds are the stages of a document's publishing pipeline. They are one
family with one procedure. The family skill `coordinating-editorial-stages` holds that
procedure. Each kind loads the `grove` skill and then the `coordinating-editorial-stages`
skill. The family skill is not a kind, because its name has no `grove-` prefix.

`clarity-review` is not a stage of that pipeline, and it belongs to no family.
A review or any other session can cut a `clarity-review` task for a text that
a person reads, such as a skill or a document. The session gives the text to a
fresh subagent with the reader instructions in `reader.md`, and nothing else.
The subagent explains the text and marks each passage that a person could
misread. The session compares that explanation with the record of what the
text must say, and its commit holds the report.

## Craft skills

| Skill | Purpose |
| --- | --- |
| `writing-in-controlled-english` | Controlled-English writing rules, modelled on ASD-STE100, for all natural language that a model writes. Its always-on layers put the rules in front of the model in each session |
| `writing-code-walkthroughs` | Concept-ordered, source-exact code walkthroughs for Markdown books and subsystem guides |
| `writing-documents` | The document contract, the rules that teach a document's reader, the house style and dated facts about documentation tools. A general skill |
| `drawing-figures` | The figure format: what a diagram, a chart or a sketch promises its reader. A general skill |
| `communicating-clearly` | The rules for each text for a person: connected, explanatory prose, each term explained and each thing named in plain words. A general skill |
| `asking-a-person-to-decide` | The rules for a question that asks a person to decide. The question names the trade-off, states the problem and its cost first, and asks for the person's own sentence at an agreement point. A general skill |

A craft skill is guidance that a session of any kind can use. No Grove mandate
names it. This folder is a general folder, so each of its craft skills is a
general skill. A general skill names no Grove task, kind, file or command,
and Grove's skills load it by name. The record
`docs/adr/skills-are-layered-by-subject.md` at the repository root states the
rule.

`writing-in-controlled-english` holds more than its rules. Its directory also holds
these parts:

- `always-on/`: the instruction and the reminder that the hooks send.
- `scripts/`: the checker `ste-lint.py`, the hook core `tc_hook.py` and the
  hook guard `tc-hook`.
- `LICENSES/`: the licence of the vendored checker.

Its `SKILL.md` also declares the hooks of the always-on layers in its front
matter.

## Hooks

The always-on layers of `writing-in-controlled-english` run as hooks. A hook is a
command that runs at an event of the session, such as its start. The skill
declares one handler for each of the seven events of Ravel's skill form, in the
front matter of its `SKILL.md`. Each handler is `run: [scripts/tc-hook]`.

The OpenCode, Claude Code and Codex adapters carry all seven handlers.
The harness must run them. Ravel refuses a command route that applies
this skill because that route carries no hooks. The pack holds no manifest and
no hook file for any harness. The
[user guide](docs/technical-communication.md) states the layers on each harness.

## Layout

The source directory is `plugins/communication`. It is the Ravel source directory,
and it has two roots:

- `skills` holds the five kind skills and the family skill.
- `craft` holds the craft skills.

Ravel reads both roots. `plugins/communication/PROVENANCE.md` holds the sources of
the craft skills.

The pack directory holds the files that the pack does not deliver. They are
this README, the licence, the Taskfile and the documents in `docs/`.

Grove's external pack contract, `docs/specs/external-pack-contract.md` in the
Grove repository, states the layout, the references between skills and the
conformance rules.

## Documents

These documents state, decide, explain or check the craft skills. Each
document came from Grove with the skills, at the same path, except the
instructions of the clarity reviewer and the files in `docs/semantics/`. The
corpus review of the Ravel repository wrote those.

| Path | What it is |
| --- | --- |
| `docs/specs/technical-communication.md` | The specification of `writing-in-controlled-english` |
| `docs/technical-communication.md` | The user guide of `writing-in-controlled-english` |
| `docs/design/technical-communication/` | The design views of the specification. `task design:technical-communication` serves them |
| `docs/adr/the-off-file-is-the-only-switch.md` | The decision that one off file turns off every always-on layer |
| `docs/adr/documents-and-questions-are-gated-replies-are-measured-and-sent-back.md` | The decision on the four hooks: the document gate, the question check, the log of each text and the blocked stop |
| `docs/adr/technical-communication-carries-no-standard-text.md` | The decision that the skill carries no text of the standard |
| `docs/adr/behavioral-acceptance-is-closed-unmet.md` | The decision that closes the behavioural acceptance of `writing-code-walkthroughs` as unmet |
| `docs/technical-communication-publication-review.md` | The check of the skill's text against the notice of the standard |
| `docs/research/harness-hooks-a.md` | The survey of what each harness allows for hooks |
| `docs/research/skill-findings-a.md` | The findings on the TestAnyware, superpowers and Quint skills, read against the rules of the corpus review and kept for a later stage |
| `docs/semantics/writing-in-controlled-english.md` | The record of the intended semantics of `writing-in-controlled-english`: what it makes an agent do, not do and be free to do |
| `docs/semantics/proposals.md` | The substantive changes to the writing skills that the corpus review proposes, for the owner to decide |
| `docs/clarity-reviewer.md` | The maintainers' document of the `clarity-review` kind. It holds the sources of the reader instructions, their map to the checks and the evidence of the corpus review |
| `docs/evaluations/writing-code-walkthroughs/` | The behavioural evaluations of `writing-code-walkthroughs` and their evidence |

The finished evaluation records keep their bytes. Four scripts in the
evaluation directory read the skill, and they now name its path in this pack:
the three `harness.sh` files under `enabled/` and
`refinement-regression/template-test.sh`. The template test also read the
plugin manifest of this pack. The skill form removed that manifest, so the last
assertion of the template test no longer holds.

## Install

### Skills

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
domain packs, and this pack is one of them. Each pack is at the commit that
Grove's pack check accepted, so a change to this pack reaches users through a
Grove release. The keg holds the source directory `plugins/communication` at
`share/ravel/skills/communication`. Homebrew links it into
`$(brew --prefix)/share/ravel/skills/`.

Ravel 2 delivers the skills. Ravel 2.0.0 reads that directory when its settings
name no sources, and it gives each session that it starts the skills of both
roots. `brew upgrade` keeps the pack current. No harness finds the skills in
the keg alone, and this pack has no native marketplace entry or installer
step.

Ravel 1.x delivers no skill. While the unversioned `ravel` formula is
Ravel 1.x, use the keg-only `ravel@2` for each Grove invocation.
[Skills](https://github.com/Linkuistics/grove#skills) in Grove's README gives
the commands and the upgrade order.

### The route of `clarity-review`

Your configuration refuses a kind that it does not list. So add a route for
`clarity-review` before a grove cuts a task of that kind. A route of the
reviewer kinds suits it, because a session of the kind reads and reports. In
a Lua configuration that keeps a table of harnesses by kind, the line has this
form. Replace `review("high")` with the harness, the model and the effort of
your choice:

```lua
["clarity-review"] = review("high"),
```

The subagent of the kind runs on the harness and model of its session.

### Hooks

Ravel runs the hooks, and you register nothing in a harness. Apply
`communication:writing-in-controlled-english` in the Lua configuration, and route each
kind that applies it to OpenCode, Claude Code or Codex. An earlier Grove asked you to
register a hooks plugin in each harness. The
[user guide](docs/technical-communication.md#install) gives the commands that
uninstall it, because a session would otherwise run each hook twice.

### Development

A checkout of this repository can serve as a trial source. Name
`<checkout>/skills/communication/plugins/communication` with the roots `skills` and `craft` in the
`skills` object of the Ravel settings. Ravel captures the uncommitted changes
of the checkout. It does not fetch or update the checkout.

## Checks

Run every check of the pack in this directory. mise supplies each program
that the checks call, from `skills/mise.toml`:

```sh
mise exec -- task check
```

The conformance checks use the shared conformance runner
`skills/scripts/conformance.sh` and Grove's core skills in `skills/looper`.
Both are in this repository, so a check needs no checkout and no network.

- `task check:tc-checker` runs the self-test of the checker `ste-lint.py`.
- `task check:tc-hook-lint` runs ShellCheck on the hook guard `tc-hook`.
- `task check:conformance` checks the folder alone, then the run of Grove's
  core. This folder is a general folder, so conformance reads the kind skills
  in `skills/` and the general skills in `craft/`. The run of core supplies
  the communication, process and engineering folders.

The two `check:tc-*` tasks are the checks of `writing-in-controlled-english`. They
came from Grove's `scripts/check.sh` and need no Grove checkout.

Run these tasks at the product root. Both use a local build of Ravel and
stand-ins for the three programs. Neither uses a model service.

- `task check:pack-form` compares inspection, preview and delivery across
  all packs. It exercises the seven handlers on writable and read-only
  copies and checks that a skill offered only as available runs no hook.
  The controls remove an event and each block separately.
- `task check:shared-hooks` exercises the generated hooks and OpenCode
  plugin. It checks the switch, question denial and one correction per
  turn. [Real trials](../../launcher/docs/specs/skill-discovery.md#lua-harness-trials)
  must show that the harness delivers those effects on each connection.

The general skills `writing-documents` and `drawing-figures` hold the
document contract, the teaching rules, the house style and the figure
contract. The stage skills load them. The general skills
`communicating-clearly` and `asking-a-person-to-decide` hold the rules for
each text for a person and for each question. Grove's common skill loads
them in every session. The pack passes alone. The aggregate
reads each editorial skill and each moved rule once.

## Tool requirements

| Skill or check | Tools |
| --- | --- |
| `writing-in-controlled-english` | `python3`, version 3.9 or later, for the checker and the hook core. A POSIX `/bin/sh` for the hook guard `tc-hook` |
| `writing-code-walkthroughs` | None |
| `writing-documents`, `drawing-figures`, `communicating-clearly` and `asking-a-person-to-decide` | None |
| The hooks | `python3` and `/bin/sh`, as for `writing-in-controlled-english`. Ravel runs `scripts/tc-hook` as a program |
| `task check` | Bash, Git, Task, Python 3 and ShellCheck |
| `task design:technical-communication:render` | D2 |

The scripts of the evaluation records name further tools, such as Codex, Ruby
and `jq`. They describe finished runs, and `task check` does not run them.

## Provenance

`writing-documents` and `drawing-figures` came from Grove's common skill, at
the snapshot commit `d6f362ff` of this repository. Their files were
`looper/plugins/grove/skills/grove/DOCUMENT-CONTRACT-FORMAT.md`,
`references/house-style.md`, `references/documentation-toolchain.md`, the
section "Teaching the reader" of `references/execute.md` and
`FIGURE-FORMAT.md`. The task `documents-and-figures-k186` moved them here.

`communicating-clearly` and `asking-a-person-to-decide` came from the same
commit. Their text was the section "Human-facing communication" of
`SKILL.md` and the section "Handing a question back to a human" of
`references/execute.md`, with its subsection on the exchange. The task
`person-skills-k185` moved them here, and it added the texts that the owner
approved in the looper sitting.

The records of intended semantics in `docs/semantics/` list each change. Each
skill keeps the licence notice of the upstream that it adapts in its own
`LICENSES/`.

The editorial skills come from Grove commit
`f45c5a53796f2a5bf634fec340cb0d7aef63e184`, at these paths:

- `plugins/grove/skills/grove-draft/`
- `plugins/grove/skills/grove-copy-edit/`
- `plugins/grove/skills/grove-art/`
- `plugins/grove/skills/grove-proof/`
- `plugins/grove/skills/grove/references/editorial.md`, which is now
  `plugins/communication/skills/coordinating-editorial-stages/SKILL.md`

The craft skills and their documents come from Grove commit
`31ec9117c9dacfe993e80313addd432f2930d679`, at these paths:

- `plugins/linkuistics/skills/technical-communication/`, with every tracked
  file
- `plugins/linkuistics/skills/writing-code-walkthroughs/`
- The two sections of `plugins/linkuistics/PROVENANCE.md` for these skills,
  which are now in `plugins/communication/PROVENANCE.md`
- Each document in [Documents](#documents), at the same path
- `scripts/pi-extension-load.test.sh`

The two hooks plugins come from Grove commit
`31ec9117c9dacfe993e80313addd432f2930d679`, with these changes:

- `craft/technical-communication/hooks/hooks.json` is Grove's
  `plugins/linkuistics/hooks/hooks.json`. Its script path loses the part
  `skills/technical-communication/`, because the plugin root is now the skill
  directory.
- `craft/technical-communication/.claude-plugin/plugin.json` and
  `scripts/hook-count.py` are new.

Grove keeps the full history of these files. This repository imports none of
it.

Grove commit `31ec9117c9dacfe993e80313addd432f2930d679` removed Grove's copies
of the editorial files. Grove commit `4cfac62958815219ba5a71941674244a05ff9b56` removed Grove's copies of the
craft skills, the hooks and the moved documents. Grove's core in
`skills/looper` keeps both removals.

The move changed the first two paragraphs of each kind skill. The first
paragraph is now the opening of Grove's external pack contract, and the second
names the `editorial-family` skill as the family procedure. The family file
gained frontmatter. Its body has one change: the phrase
"`references/execute.md`'s" became "the spine's". The family skill loads no
other skill, so a path into the spine cannot resolve from it.

The move of the craft skills made these changes:

- `technical-communication/.codex-plugin/plugin.json` names this repository.
  Its description names the routes that install the skill from this pack.
- `docs/technical-communication.md` links the skill at its path in this pack.
  It links Grove's README by its public URL.
- `docs/adr/behavioral-acceptance-is-closed-unmet.md` links
  `plugins/communication/PROVENANCE.md`.
- `scripts/pi-extension-load.test.sh` and the four evaluation scripts name the
  skill's path in this pack.
- `plugins/communication/PROVENANCE.md` has its own opening paragraphs. Two paths in
  the section of `technical-communication` start with `craft/`.

The commit that records Grove's removal corrected the claims that the moved
documents made about the delivery through Grove's `linkuistics` plugin and the
checks of Grove's `scripts/check.sh`:

- `docs/specs/technical-communication.md` states the layout in this pack. It
  names the hooks plugin as the Claude Code entry, Grove's
  `install.sh --pack` as the Pi route and the `check:tc-*` tasks as the checks.
- `docs/technical-communication.md` installs the writing plugin or the hooks
  plugin, the Codex marketplace of this repository and Grove's installer with
  `--pack`. Its checker paths and its issue link name this repository.
- `docs/adr/the-off-file-is-the-only-switch.md` names the Claude Code hooks
  plugin in place of the `linkuistics` plugin.
- `docs/adr/technical-communication-carries-no-standard-text.md` names the
  routes from this repository and the earlier publication from Grove.

The commit for Homebrew installation removed the root Codex marketplace file
of this repository. That file came from Grove with the hooks plugins, with
the name `writing-hooks`. Grove's keg now holds the Codex marketplace file of
that name. The commit also made these changes:

- This README, the user guide, the specification and its harness map state
  Homebrew installation, Ravel delivery and the registration commands of the
  hook adapters.
- `docs/adr/technical-communication-carries-no-standard-text.md` names the
  routes from Grove's keg.
- The descriptions of the two hooks plugin manifests and a comment of the Pi
  extension name Ravel and the keg in place of Grove's installer.

The conversion to Ravel's one skill form removed both hooks plugins, with
their manifests and hooks files, and the Pi extension. It also removed the
writing plugin's manifest, `scripts/hook-count.py`, `scripts/hook-writes.py`
and `scripts/pi-extension-load.test.sh`. The front matter of the skill now
declares the hooks, and the hook core reads Ravel's hook object.

The dated records keep their bytes. They are the publication review, the
harness survey and the evaluation records.

`writing-in-controlled-english` vendors the checker of
[danyuchn/asd-ste100-skill](https://github.com/danyuchn/asd-ste100-skill),
which uses the MIT licence. Its own `LICENSES/` holds that licence text. The
editorial skills adapt no passage of a third party.

## Licence

CommunicationSkills uses the Apache License 2.0, as Grove does. The `LICENSE` file
holds the full text.
