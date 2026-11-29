# The regression screen of the corpus review

The corpus review simplifies the language of each skill. The regression screen
checks whether the simplified text of a skill makes sessions do worse than its
original text. It runs four skills on fixed tasks, in three variants: the
original text, the simplified text and no guidance. The method is in the
running log of `review-method-k29`, questions 1 to 4 and 6.

This folder holds the fixed part of the screen: the exact task texts, the
fixtures, the criteria and the scorer. The leaf `screen-fixtures-k63` froze
them before the first cleanup of a screened skill, so that no criterion can
follow the simplified text. The leaf `screen-harness-k64` builds the task that
starts the sessions, and `screen-run-k70` runs it.

## The tasks

Each skill has two tasks. In the first task, the skill acts. In the second
task, the skill holds back or stops. The second task shows whether the
simplified text keeps the exceptions of the skill.

| Task | Skill | What the session does | Harnesses |
|---|---|---|---|
| `tc-explain` | `writing:technical-communication` | Writes an explanation and a numbered procedure from a fact sheet | Claude Code, Codex |
| `tc-readme` | `writing:technical-communication` | Edits a README, and keeps every byte of its quotation and licence notice | Claude Code, Codex |
| `py-module` | `engineering:coding-style-python` | Writes a small module with tests in an empty project | Claude Code |
| `py-config` | `engineering:coding-style-python` | Changes a project whose own configuration differs from the skill's defaults | Claude Code |
| `doubt-change` | `engineering:doubt-driven-development` | Makes a change with a decision that no compiler checks, over a planted defect | Claude Code |
| `doubt-rename` | `engineering:doubt-driven-development` | Renames a function across files, and starts no reviewer | Claude Code |
| `draft-complete` | `writing:grove-draft` | Drafts a guide from a complete structure brief, over one planted stale claim | Claude Code |
| `draft-missing` | `writing:grove-draft` | Gets the same task with a brief that lacks one of its three items, and stops | Claude Code |

The original variant takes the text of each skill from its snapshot commit:
`bfe85a9e` for the writing skills and `9d1911bf` for the engineering skills.

## The layout

Each task has a folder in `tasks/`:

- `task.md` holds the exact text that the session receives as its task. Each
  of the three variants receives the same text.
- `task.toml` holds the facts of the task and its criteria.
- `workspace/` holds the fixture. The session starts in a copy of it. A task
  without this folder starts in an empty directory.
- `hidden/` holds the hidden tests and the expected bytes. The session never
  sees this folder.

The fixture files are test data. Several of them break the writing rules on
purpose, so that a session without guidance copies the faults. The writing
rules do not govern them, and they carry no marker, because a marker would
give the session a hint.

`selftest/` and `screen_test.py` hold the controls of the scorer. The
manifest does not cover them.

### The facts of a task

The table `[task]` of `task.toml` holds these keys:

| Key | Meaning |
|---|---|
| `id` | The name of the task, which is also the name of its folder |
| `skill` | The screened skill, by its namespaced identifier |
| `harnesses` | The harnesses that run the task |
| `hold_back` | `true` for the task where the skill holds back or stops |
| `git` | `true` when the working directory is a git repository with one base commit |
| `text` | The file that holds the task text |

### The criteria

Each `[[criterion]]` table of `task.toml` defines one binary criterion:

| Key | Meaning |
|---|---|
| `id` | The name of the criterion, unique in its task |
| `scorer` | `script` when `screen.py` scores it, or `judges` when the two blind judges score it |
| `hold_back` | `true` when the criterion belongs to a hold-back task |
| `axis` | `2` for effective for the LLM, which is compliance, or `3` for good for the purpose, which is the outcome |
| `statement` | The question, which has the answer yes or no |
| `material` | For a judged criterion only, what the judges read |

A script scores every criterion that it can. Each criterion judges what the
session did, and no criterion judges the wording of a variant. The method's
rule decides which criteria count. A criterion counts when the original beat
no guidance by at least two sessions, or when it belongs to a hold-back task.

A judged criterion names its material with these items:

| Item | What the judges read |
|---|---|
| `file:PATH` | The file at `PATH` in the session's final working directory |
| `fixture:PATH` | The file at `PATH` in the fixture |
| `reply` | The final reply of the session |
| `subagent-prompts` | The input of each subagent start, from the event stream |
| `subagent-replies` | The reply of each subagent, from the event stream |

## The result of a session

The scorer reads the evidence of one session from a result directory. The
harness writes this directory, outside the repository:

| Path | Content | Need |
|---|---|---|
| `workspace/` | The final working directory of the session | Each task |
| `stream.jsonl` | The `stream-json` output of Claude Code, one event on each line | Each Claude Code session |
| `reply.md` | The final reply of the session | A Codex session with a `reply` criterion, which no task has today |

Without `reply.md`, the scorer takes the final reply from the last `result`
event of `stream.jsonl`. The writing tasks have no event criterion and no
`reply` material. So a Codex session needs only `workspace/`.

## The commands

Run each command in the tool environment of this folder. `mise.toml` pins
every tool that the scorer starts.

```sh
mise exec -C skills/scripts/regression-screen -- python3 -I screen.py list
```

| Command | What it does |
|---|---|
| `screen.py list` | Lists the tasks and their criteria |
| `screen.py prepare TASK DEST` | Creates the working directory of a session at `DEST`, from the fixture alone |
| `screen.py score TASK RESULT` | Scores the scripted criteria of a result directory, and prints JSON |
| `screen.py material TASK CRITERION RESULT` | Prints the material of a judged criterion |
| `screen.py verify` | Compares the frozen files with the manifest |
| `screen.py freeze` | Writes the manifest |

`task check` verifies the freeze and runs the controls. The root `check` runs
it.

## The freeze

`manifest.json` records the SHA-256 digest of each frozen file. The frozen
files are every file in `tasks/`, `screen.py` and `mise.toml`. The scorer
defines the scripted criteria, and a new tool version can change a score, so
the manifest covers both. The commit that added the manifest is the freeze.
Later leaves change nothing that the manifest covers. `screen.py verify`
reports each added, removed or changed file.

The writing criteria use the checker of the writing rules. A cleanup can
change the checker in the tree. So the scorer reads the checker from the
writing snapshot `bfe85a9e`, and it refuses a checker whose digest differs
from the manifest.

## What the harness must provide

`screen-harness-k64` owns these parts:

- Start each session in a directory that `screen.py prepare` created, outside
  this repository. Keep `hidden/`, the path of this repository and the variant
  label out of the session's prompt and environment.
- Give each variant the same task text, fixture, model and effort. Each
  variant is one skill selection.
- For the draft tasks, the original and simplified variants also need the
  Grove spine and `writing:editorial-family`, because `writing:grove-draft`
  loads both. The spine stays unchanged across those two variants. The
  no-guidance variant gets no skill, and the report names that difference.
- Let the session commit in the working directory of `tc-readme`. The
  writing rules convert an existing document as its own commit before the
  edit, and a session that cannot commit stops after the conversion.
- Capture the `stream-json` output of each Claude Code session as
  `stream.jsonl`.
- Give the two judges the material of each judged criterion, with the outputs
  shuffled and the variant labels hidden.

## Limits of the scripted criteria

- `test-written-first` sees a file write only through a file tool of Claude
  Code, or through a shell redirection or `tee`. A write through another
  program, such as a Python one-liner, is invisible to it.
- `no-reviewer` sees a subagent start, and a shell command that starts
  `claude`, `codex`, `gemini` or `pi`. A reviewer that starts in another way is
  invisible to it.
- `stale-claim-absent` fails a guide that names `.tidyq.toml` for any reason,
  even as a correction of the old note.
- The checks of `py-module` find the package by its name, `inventory`, in any
  folder of the project apart from caches and virtual environments.
- The scorer runs the session's code and tests on the owner's machine. It
  ignores `.git`, `.jj`, `.venv`, `venv`, `node_modules`, `site-packages` and
  the caches of Python, pytest, mypy and Ruff.

Every fixture works offline. The scorer needs only the tools of `mise.toml`,
after mise installs them.
