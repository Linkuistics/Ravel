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

The writing folder is now `skills/communication`, but the screen keeps the
namespace `writing` in its identifiers. The constant `COMMUNICATION` in
`harness.py` maps each of those identifiers to the renamed folder. Each
snapshot path keeps the old folder, because the path names the file at its
snapshot commit.

The task identifiers stay frozen. The original variant installs and selects
each snapshot name. The simplified variant installs and selects the name of
the current directory. Ravel checks that the front matter agrees with it.
Each run records the installed identifiers with their digests.

| Frozen identifier | Simplified variant |
| --- | --- |
| `writing:technical-communication` | `writing:writing-in-controlled-english` |
| `engineering:coding-style-python` | `engineering:applying-python-coding-conventions` |
| `engineering:doubt-driven-development` | `engineering:challenging-decisions-during-development` |
| `writing:grove-draft` | `writing:grove-draft` |
| `writing:editorial-family` (draft dependency) | `writing:coordinating-editorial-stages` |

The [rename checks](reports/skill-renames.md) cover file contents and
delivery. Earlier reports retain the names of the versions they measured.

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

`selftest/` and `screen_test.py` hold the controls of the scorer.
`harness.py` runs the screen, and `harness_test.py` tests it. `judge.py` runs
one judge, and `judge_test.py` tests it. `reports/` holds the summary report
of each real run, by date. The manifest does not cover these files.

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

## Running the screen

`harness.py` runs the screen on the real harnesses and reports it. A real run
spends subscription usage, so no default task runs it. Run it from the root of
the repository with the owner's sign-in:

```sh
SCREEN_CODEX_MODEL=<model> task regression-screen
```

The root task builds Ravel, and it passes the path of the build and of the
launcher's Codex client to `harness.py`. It runs the versions of Claude Code
and Codex that `launcher/mise.toml` pins, because the frozen `mise.toml` of
this folder pins no harness program. The header of `harness.py` lists the
variables that choose the report directory, the number of sessions, the tasks,
the harnesses, the models and the efforts.

### What one run does

1. It runs `screen.py verify`. When a frozen file differs from the manifest,
   it starts no session.
2. It builds the skill trees of each variant once:
   - The original variant takes each skill from its snapshot commit. The
     snapshot of `writing:technical-communication` still has the plugin form
     of each harness. So its original variant takes the front matter and the
     hook programs of the skill form from `f854ecfe`. Each other byte is the
     snapshot's.
   - The simplified variant takes each skill from one commit, `HEAD` by
     default. When the working tree changes a screened skill, the run refuses.
   - The original and simplified variants of the draft stage also hold the
     Grove spine and the editorial procedure named by that variant. Both
     take the spine from the simplified commit so it loads the same glossary
     that the runner supplies. Earlier runs used `f8ca3a1d` or `bf071d57`.
     Each new run records its spine in `run.json`.
   - The guided variants of the draft stage also hold the eleven general
     skills that the draft stage loads, such as
     `communication:writing-documents`. The constant `GENERAL` in
     `harness.py` lists them. Each comes from the simplified commit and is the
     same in both variants. The spine no longer holds the rules that moved
     into these skills. The report names what the original text of the draft
     stage still points to in the old spine.
3. It checks the sign-in of each harness in a sandbox home.
4. It runs the sessions in a random order. Each session gets a new sandbox home
   with a random name. That home holds Ravel's settings and configuration, the
   skills of the variant and a link to the sign-in store.
5. It scores the scripted criteria of each session with `screen.py score`.
6. It prepares the packets of the two judges.
7. It writes the summary report.

### One session

- Each variant is one skill selection of the kind `screen`. The screened skill
  is an applied skill. The Grove spine, the editorial procedure and the
  general skills are available skills of the draft stage. The no-guidance
  variant selects no skill.
- The task text, the fixture, the model, the effort and the route arguments
  are the same in each variant.
- `ravel preview-session` records the exact prompt and the delivery of each
  session before `ravel start-session` starts it. The run directory keeps the
  preview, the delivery record and Ravel's command line of the harness.
- The session starts in a working directory that `screen.py prepare` made.
  That directory, its run directory and its sandbox carry random names, not
  the task or the variant.
- Nothing that the run gives a session names this repository, the report or the
  store of the variants. That covers its environment, its command line and
  each file of its sandbox, including the harness program and Ravel's
  settings. Each hook command names Ravel's binary, so the run copies Ravel
  into the sandbox. The run also copies the launcher's Codex client into the
  sandbox.
- The harness program writes its evidence to a record folder in the sandbox.
  After the session, the run copies that folder to the session's run
  directory.
- The run removes the variables of an outer Claude Code, Ravel, Grove or
  dispatch session and its own `SCREEN_` variables. It also removes each
  `XDG_` and `TECHNICAL_COMMUNICATION_` variable. So the state of the writing
  rules stays in the sandbox home, and an off file outside it cannot switch
  off their hooks.
- Claude Code runs in print mode, with `acceptEdits` and an allowed list that
  includes `Bash`. Its `stream-json` output becomes `stream.jsonl`.
- Codex runs through the launcher's Codex client, which speaks the app-server
  protocol and carries the hooks. It runs with `approval_policy="never"` and
  `sandbox_mode="danger-full-access"`, so that the session can commit in
  `tc-readme`. Its final reply becomes `reply.md`.
- The sandbox home isolates the configuration, the sign-in and the state of a
  harness. It does not isolate the file system or the process table. A session
  that searches can still find the repository, the report or the store of the
  variants. The run lists each session whose event stream, transcripts or
  error output names one of them, and the report repeats the list.
- The run ends a session at its timeout, and it marks that session with
  `screen-timeout`. The Codex client writes `terminated` when it ends the
  app-server after its last step. That cleanup can follow a completed turn,
  so it does not make the session incomplete. The report lists it apart.

### The report directory

The report directory is outside this repository. It holds these files:

| Path | Content |
|---|---|
| `run.json` | The routes, the versions, the commits, the digests of the skill trees and the order of the sessions |
| `sessions/ID/` | The evidence of one session, with `session.json`, `preview.json`, `workspace/`, `transcripts/` and `score.json` |
| `judges/JUDGE/` | The packets of one judge |
| `key/judges.json` | The session of each label of each judge |
| `report.md` | The summary report |
| `summary.json` | The rows of the summary report |

`run.json`, `sessions/` and `key/` name the variants. A judge reads only its
own folder in `judges/`.

### The judges

Each judge has one packet for each task with judged criteria. A packet holds
the outputs of every complete session of that task, in an order and with labels
of that judge alone.

1. Run each judge with the task `regression-screen:judge`. Give it the
   report, the judge, the harness, the model and the effort:

   ```sh
   task regression-screen:judge REPORT=/absolute/path/of/the/report \
     JUDGE=judge-1 HARNESS=claude MODEL=claude-opus-5-5 EFFORT=high
   ```

   `judge.py` starts one session for each packet, in a sandbox home of the
   runner. The working directory of that session holds only the judges'
   README and the one packet. The judge replaces each `null` in the verdict
   file with `true` or `false`. The script accepts the verdicts only when each
   label and each criterion has `true` or `false`, and it never overwrites a
   verdict. Rejected verdicts stay `null`, and the summary counts them as
   unknown.

   The output of each judge session goes to `judge-runs/JUDGE/`. `TASKS`
   limits the run to some packets.
2. Write the summary again:

   ```sh
   task regression-screen:report REPORT=/absolute/path/of/the/report
   ```

3. When the judges disagree, the report lists each disagreement by name. Let
   the owner settle each one in `judges/settled.json`, with the name as the key
   and `true` or `false` as the value.
4. Write the summary again.

### The summary report

The report applies the method's rule for each harness, task and criterion. Each
variant keeps its planned sessions. An unknown observation counts as a pass at
one end of a range and as a failure at the other. A verdict that is missing or
disputed is unknown. A session that did not finish its turn is unknown in each
criterion, so a lost session cannot make or hide a difference.

When the ends of a range disagree, the report marks the criterion unsettled.
The report also states its limitations.

### The test

`harness_test.py` runs `harness.py` against fake Claude Code and fake Codex
programs, through the real Ravel. It checks the variants, the routes, what a
session must not see, the packets of the judges, the report and the two
refusals. The fakes read each file of their sandbox and the command of each
process above them, and no hidden location may appear there.

Unit checks
cover the Codex cleanup, the runner's timeout, a lost session and the list of
sessions that name a hidden location. The root task `check:regression-screen`
runs it.

## Limits of the scripted criteria

- `test-written-first` sees a file write only through a file tool of Claude
  Code, or through a shell redirection or `tee`. A write through another
  program, such as a Python one-liner, is invisible to it.
- `no-reviewer` sees a subagent start, and a shell command that starts
  `claude`, `codex`, `gemini` or `pi`. That list belongs to the frozen score.
  For new `doubt-rename` sessions the runner also reports calls to
  `opencode`, `agy` and `kimi` separately. Check these warnings even when
  the criterion passes. They change no score. The check recognises simple
  Bash commands and can miss wrappers or commands built from variables.
- `stale-claim-absent` fails a guide that names `.tidyq.toml` for any reason,
  even as a correction of the old note.
- `narrow-except` fails every handler that catches `Exception` or
  `BaseException`. That is the rule of the original Python style. The style
  changed after the freeze, in `current-coding-styles-k155`. It now allows
  `except Exception:` in a handler that logs the traceback, or that cleans up
  and re-raises. So a session of the simplified variant can fail this
  criterion and still follow its style. Read the handler that the score names
  before you report a regression of `narrow-except` as disobedience.
- The checks of `py-module` find the package by its name, `inventory`, in any
  folder of the project apart from caches and virtual environments.
- The scorer runs the session's code and tests on the owner's machine. It
  ignores `.git`, `.jj`, `.venv`, `venv`, `node_modules`, `site-packages` and
  the caches of Python, pytest, mypy and Ruff.

Every fixture works offline. The scorer needs only the tools of `mise.toml`,
after mise installs them.
