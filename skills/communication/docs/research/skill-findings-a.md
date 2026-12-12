# Findings on the TestAnyware, superpowers and Quint skills

This document records how 19 skills from three outside sources read against
the rules that Ravel's review of its own skills settled. That review changed the
skills in this repository's `skills/` folder. It did not change these 19,
because other owners maintain them, in other repositories. The owner set that
scope on 26 November 2026, and asked for findings on these skills for a later
stage.

A finding here is a record, not a request. Nobody changed a file of these
skills. Each finding gives the passage, the rule that it fails and what a later
stage would change. The section "What a later stage would change, and who owns
it" names who can make each change. No task in this grove carries out those
changes, so the owner decides whether a later stage happens.

The readers of this document are the owner, and the session that would carry
out a later stage.

## What the survey found

- **The mandatory entry skill can pull extra skills into every Grove
  session.** The owner's Ravel settings make `using-superpowers` a file that
  every session reads first. It tells a dispatched subagent to ignore it. It
  does not say whether a session that Grove started for one task counts as
  one. If such a session does not count, the skill's "1% chance" rule sends it
  to `brainstorming` or `writing-plans`, and both wait for a person.
- **Many superpowers skills assume plain Git branches, worktrees and pull
  requests.** The owner's working trees use Jujutsu over Git, and Grove commits
  each task. In such a tree, a Git range that ends at `HEAD` leaves out the
  current change, so a review can miss the task's work. The owner's own
  Jujutsu skill already names `using-git-worktrees` as a flow that can fail
  silently there.
- **Several skills take a step that is hard to undo, or that leaves the
  machine, with no checkpoint with a person.** `test-driven-development` and
  `writing-skills` tell the agent to delete work. The Quint review flow edits a
  specification without asking. `diagnosing-superpowers` sends search terms
  from a session to GitHub before any approval. `writing-skills` pushes, and it
  offers a pull request to another project.
- **Several skills keep their decisions in files that they delete or never
  place.** `executing-plans` and `subagent-driven-development` delete the only
  file that holds the agent's rulings. The Quint handoff record and the
  TestAnyware outputs have no fixed place.
- **The Quint skills state command facts that the installed Quint 0.35.0
  contradicts, and the three skills contradict each other.** An example test
  without the suffix `Test` is skipped with no message. Zero sampled traces are
  read as proof that a state cannot be reached. `quint-execute-spec` expects a
  witness to be violated, and `quint-modeling` counts the traces that reach it.
  So the agent can report a pass that no check supports.
- **Most superpowers descriptions say when to load the skill, but not what it
  makes the agent do.** `writing-skills` teaches that form, against the rule on
  plain descriptions, and its own reference file says the opposite. Several
  names name a product, a tool or a fallback, not the activity.
- **Questions to a person seldom recommend an answer or give evidence.** Where
  a spec or a plan records the decision, the skills ask for approval, not for
  the person's own sentence.
- **No installed skill folder carries its licence text.** The tap formula of
  TestAnyware also declares the MIT licence, while its release ships the Apache
  2.0 licence.

## The three sources

| Source | Maintainer | Version read | Skills | Licence |
|---|---|---|---|---|
| TestAnyware | The owner, in the repository Linkuistics/TestAnyware | Release 3.0.0 | `using-testanyware` | Apache 2.0, by the release's licence file and the skill's manifest |
| Quint LLM Kit | Informal Systems, in the repository quint-co/quint-llm-kit | Manifest version 1.0.0, at commit `cc75369f` | `quint-lang`, `quint-modeling`, `quint-execute-spec` | Apache 2.0, in the repository's root licence file |
| superpowers | Jesse Vincent, in the repository obra/superpowers | Release 7.0.0, at commit `bb92a777` | 15 skills, each named in its own section below | MIT, in the repository's root licence file |

The skills reach a session in four steps:

1. The owner's Homebrew tap, `linkuistics/taps`, installs each source. Its
   formulas copy the upstream files without a change.
2. Ravel copies each installed source into a snapshot, and it delivers the
   skills from that snapshot. "Sources" names each snapshot by its digest.
3. Ravel delivers each skill's text unchanged. It owns the channel that
   carries a skill, the list of skills, the hooks and a preamble for delegates.
   It does not rewrite the tool names inside a skill. The spec
   `launcher/docs/specs/skill-discovery.md` states this, in its section on
   native delivery.
4. The owner's Ravel settings, in `~/.config/ravel/settings.json`, name one
   mandatory file: `using-superpowers/SKILL.md`. Ravel tells every session to
   read it first.

Ravel does not run the plugin hooks of superpowers. Upstream loads
`using-superpowers` through a hook at the start of a session. Under Ravel, the
mandatory setting takes that role.

## How the skills were read

### The three axes

The owner set three axes for the review on 29 November 2026, in these words:

<!-- tc: off because the owner's words are quoted verbatim -->
> The evaluation should be on three axes: 1. Is this clear and understandable
> for a human; 2. Is this effective for the LLM; 3. Is this good the purpose
> of the skill.
<!-- tc: on -->

"Good the purpose" means "good for the purpose". Each finding below names its
axis in these words: clear for a person, effective for the agent, or good for
its purpose.

- **Clear for a person.** The readers applied the checks of the clarity
  reviewer, in `skills/communication/docs/clarity-reviewer.md`.
- **Effective for the agent.** The readers looked for passages that make the
  agent do something other than the text intends. Examples are two rules that
  conflict, a description that loads the skill too often, and a reference that
  the agent cannot reach.
- **Good for its purpose.** The readers judged whether the guidance serves the
  skill's stated purpose. Examples are a wrong fact, a missing stop condition
  and a missing checkpoint with a person.

### The rules that the review settled

The review's six sittings with the owner settled these rules. Each finding
names the rule that it fails by the name in the first column.

| Rule | What it asks | Where the owner settled it |
|---|---|---|
| Plain statement first | A thing is stated in plain words before its identifier, such as a code, a task handle or a section number | The writing sitting, question 2 |
| Explicit words | An unclear term gets a more explicit word, not a definition | The requirements sitting, and lesson L132 of `launcher/docs/documentation-lessons.md` |
| Positive instructions | In text for a model, an instruction says what to do. A needed prohibition comes after the positive action | The writing sitting, question 10 |
| Plain descriptions | A description says in plain words what the skill makes the agent do, and when it applies. A condition in a description acts on the whole skill | Every sitting's descriptions, and lesson L136 |
| Names for the activity | A skill's name names the activity that it lets the model do, as specifically as possible | The looper sitting, and lesson L145 |
| Asking a person to decide | A question explains its terms, states the problem and its cost, recommends an answer and gives the evidence. At a decision that a spec or a decision record keeps, it asks for the person's own sentence in the same message | The looper sitting, questions 1 to 4, now the skill `asking-a-person-to-decide` |
| Clear text for a person | Every reply, report, question and figure text follows the rules for communicating clearly | The looper sitting, question 7, now the skill `communicating-clearly` |
| Harness mechanics belong to Ravel | Ravel adapts a skill to each supported harness. When the agent still acts on such text, its deletion is a change that the owner decides | The root brief and the corpus-review brief of this grove |
| Upstream text converts, and its licence stays | Adopted upstream text becomes the project's own text. Each licence notice and provenance comment stays | The writing sitting, question 13 |
| Stored files are an interface | The files that a system stores are used by people and other tools, so their names and places are a design decision | The design sitting, and lesson L152 |
| The test for a substantive change | A change is substantive when it changes what the agent must do, must not do or may do | The method of the review, question 9 |

Each finding says whether its change is substantive by the last rule. A
substantive change needs the owner's decision.

The sittings are the task files `writing-decisions-k78`,
`requirements-decisions-k84`, `research-decisions-k87`,
`engineering-decisions-k92`, `looper-decisions-k100` and
`design-decisions-k106`, under `.grove/14-k10/`.

### The method

Six readers of the same model each read one group of the 19 skills. Each
reader received the same yardstick: the three axes, the rules above and the
clarity checks. This session then checked every quotation that a reader gave.
All 254 quotations occur in their files. Six of them had a line number that was
off, inside the range that the reader named. This document gives each line
number as the file has it.

This session checked some facts by other means:

- Each command fact in the Quint skills against the help of the installed
  Quint 0.35.0.
- The relation between Git and Jujutsu in this working tree, with read-only
  commands.
- Each note of silence, with a control that the same search found where the
  thing exists.

### The limits of this read

Clarity for a person was judged by a model that reads for a person. It is a
stand-in's verdict, not a person's.

- No skill ran. Each effect on the agent is a prediction from the text, not an
  observation.
- The readers shared one yardstick, which this session wrote. The breadth of
  the survey came from the split of the skills, not from independent framings.
- A claim about a harness concerns the harnesses that Ravel supports on
  12 December 2026: Claude Code, Codex and Gemini CLI.
- The counts of the writing rules' checker measure the size of a conversion.
  They are no evidence of clarity.

## Patterns across the three sources

Each pattern below occurs in more than one skill. The sections on each source
give the passages in full. A path in this document is relative to the
`skills/` folder of its source's snapshot, unless it says otherwise.

### Descriptions that say when, but not what

A harness lists each skill by its description, and the model decides from that
description whether to read the skill. So the rule on plain descriptions asks
the description to say what the skill makes the agent do, and when it applies.
Ten of the 15 superpowers descriptions give only the trigger.

| Skill | Characters | What the description gives |
|---|---|---|
| `using-testanyware` | 552 | What and when. Its trigger is wider than the body's own conditions |
| `quint-lang` | 871 | What and when |
| `quint-modeling` | 1,224 | What and when. It exceeds the limit of 1,024 that `writing-skills` gives, and it is inside Ravel's limit of 1,536 |
| `quint-execute-spec` | 344 | What and when, with the code "ACE-FCA", which no file explains |
| `brainstorming` | 213 | When only, as a command in capitals |
| `diagnosing-superpowers` | 375 | When only |
| `dispatching-parallel-agents` | 106 | When only |
| `executing-plans` | 170 | When, and part of what |
| `finishing-a-development-branch` | 101 | When only. It says that the agent decides, and the body gives the decision to the person |
| `receiving-code-review` | 234 | What and when |
| `requesting-code-review` | 107 | When only |
| `subagent-driven-development` | 85 | When only |
| `systematic-debugging` | 91 | When only |
| `test-driven-development` | 79 | When only |
| `using-git-worktrees` | 196 | What and when |
| `using-superpowers` | 154 | What and when |
| `verification-before-completion` | 225 | What and when |
| `writing-plans` | 84 | When only |
| `writing-skills` | 97 | When only |

The ten short descriptions follow a rule that `writing-skills` teaches, at
`writing-skills/SKILL.md:99`: "describes ONLY when to use (NOT what it does)".
That rule conflicts with the rule on plain descriptions. Its own reference
file says the opposite, at `writing-skills/anthropic-best-practices.md:187`:
"should include both what the Skill does and when to use it."

Upstream gives one observation for its rule, at
`writing-skills/SKILL.md:154-156`. A description that summarised a workflow of
two reviews made an agent run one review. The rule on plain descriptions asks
what the skill makes the agent do, in plain words, not a list of its steps. So
the two rules can meet. A description can name the effect, such as "waits for a person's approval before any build".
It leaves out the order of the steps.

This conflict is a record for the owner, not a fault of either text.

### Names that do not name the activity

The rule on names asks for the activity that the skill lets the model do, as
specifically as possible. Seven names fail it:

| Name | What the name suggests | What the skill does |
|---|---|---|
| `using-superpowers` | The use of a product | Find and read each skill that might apply, before any reply |
| `brainstorming` | A joint session of ideas | Agree with a person what to build, and wait for their approval. The ideas stay private, at `brainstorming/SKILL.md:87` |
| `using-git-worktrees` | Git worktrees | Make sure that an isolated workspace exists. Git worktrees are only its fallback |
| `writing-skills` | Skills for writing prose, which a source named `writing` holds in this setup | Write a skill, and test it on subagents first |
| `diagnosing-superpowers` | A diagnosis of superpowers | Report on one failed session. The body forbids a diagnosis of superpowers, at `diagnosing-superpowers/SKILL.md:12` |
| `quint-lang` | A language | Write and check Quint specifications |
| `quint-execute-spec` | The run of a specification | Change code so that it meets an existing specification |

The owner offered "using-Xs" as a form of name on 9 December 2026. So
`using-testanyware` passes the rule. A more specific name would say that it
tests GUI applications in virtual machines.

### Questions to a person

The rules on asking a person to decide bind every question that asks a person
to decide. Most questions in these skills give options without a cost, a
recommendation or evidence. These are the clearest cases:

- `finishing-a-development-branch/SKILL.md:78`: "Present the menu exactly as written — concise, with every option coming". The menu includes "3. Delete them (unrecoverable)", at line 193. The rule forbids the agent to add a cost or a recommendation.
- `receiving-code-review/SKILL.md:94`: `IF unused: "This endpoint isn't called. Remove it (YAGNI)?"` The code "YAGNI" reaches the person unexplained.
- `quint-lang/guidelines/simulations.md:232`: `sample size was "enough" — that is the user's call`. The skill forbids a recommendation, although the agent holds the counts.
- `diagnosing-superpowers/SKILL.md:57-59` asks the person to choose a level of redaction. It states no trade-off between privacy and the evidence for a triager.

A spec, a plan or a specification can record the decision. Then the rules ask
for the person's own sentence, in the same message as the choice. No skill asks for
it. `brainstorming`, `writing-plans`, `quint-execute-spec` and `quint-modeling`
each ask for approval only.

Two questions do well. The handoff of `writing-plans` recommends one option,
with evidence from the plan. The question about Choreo in Step 2 of
`quint-modeling` names its trade-off.

### Steps that are hard to undo, or that leave the machine

Each step below acts without a checkpoint with a person:

- `test-driven-development/SKILL.md:254`: "**All of these mean: Delete code. Start over with TDD.**" One trigger is a test that passes at once, which a test of existing code does.
- `writing-skills/SKILL.md:382`: "This applies to NEW skills AND EDITS to existing skills." The rule that follows orders the deletion of untested work.
- `writing-skills/SKILL.md:668`: "- [ ] Consider contributing back via PR (if broadly useful)". The agent judges "broadly useful" alone.
- `quint-modeling/guidelines/review.md:100`: "Fix any **fail** immediately without asking — those are correctness problems." The specification can be a collaborator's.
- `quint-lang/guidelines/simulations.md:256`: "| Invariant seems too strict | Invariant itself is wrong | Weaken invariant |". The check then passes against a weaker property.
- `diagnosing-superpowers/references/github-issues.md:18` sends search terms from the session to GitHub's public search, before the first approval.
- `using-git-worktrees/SKILL.md:86`: "**If NOT ignored:** Add to .gitignore, commit the change, then proceed." The commit lands on the branch that the consent question promised to protect.
- `finishing-a-development-branch/SKILL.md:95` runs `git pull` in the person's main checkout, and the menu does not say so.
- `using-testanyware/SKILL.md:39` builds a base image, "(slow, one-time)", with no question and no statement of time or disk use.

### Records that disappear, and files with no fixed place

The rule on stored files treats the files that a system stores as an
interface, which people and other tools use directly. Several skills either
delete their only record, or leave its place to each session.

- `executing-plans/SKILL.md:301`: "plan's workspace directory — the git history is the record now." Git ignores that workspace, so the agent's rulings survive only in its final message. `subagent-driven-development/SKILL.md:483` deletes the same kind of workspace.
- `quint-modeling/SKILL.md:426`: "Produce one (as a comment block, a `README.md`, or whatever the flow prefers) covering:". `quint-execute-spec` then reads a "Spec Handoff section" that no flow writes.
- `quint-execute-spec` writes "the plan file" at lines 167 and 182, and names no path.
- `using-testanyware` writes `start.json`, `out.png` and `out.mp4` into the current directory, which it does not name.
- `diagnosing-superpowers` gives no place for its bundle, its archive or its draft of an issue.
- `brainstorming/SKILL.md:156` commits its design to a folder named after the plug-in: "`docs/superpowers/specs/YYYY-MM-DD-<topic>-design.md`, committed." `writing-plans` uses `docs/superpowers/plans/` in the same way.

### Git branches in a Jujutsu and Grove setup

The owner's working trees use Jujutsu over Git. Grove runs one task in each
session, and it commits that task. The owner's Jujutsu skill states the
policy, at `using-jujutsu/SKILL.md:121` of the `personal` source:
"jj performs every mutation; git is for reading only". At lines 137-139, it names
`using-git-worktrees` as a flow that can "fail silently in colocated repos".

This session checked one fact in its own working tree. Git's `HEAD` was
`1cf87fed`, the parent of Jujutsu's current change, and it was detached. So a
Git range that ends at `HEAD` leaves out the work of the current change.

Five superpowers skills assume plain Git branches:

- `subagent-driven-development/SKILL.md:248` records the base of a task as `git rev-parse HEAD`. Line 449 finds the base branch with `git merge-base main HEAD`, and a detached tree has no such branch.
- `requesting-code-review/SKILL.md:28` sets `BASE_SHA=$(git rev-parse HEAD~1)`. That drops every commit of a task but the last. `subagent-driven-development/SKILL.md:323` says the same: "never `HEAD~1`, which silently truncates multi-commit tasks".
- `finishing-a-development-branch` offers a merge, a push and a pull request, each through Git commands that change the repository.
- `using-git-worktrees` falls back to `git worktree add -b`. The owner's Jujutsu skill tells the agent to use `jj workspace add` instead.
- `requesting-code-review/code-reviewer.md:52` lets a read-only reviewer run `git worktree add /tmp/review-[SHA] [SHA]`, and no step deletes that worktree.

These are facts of the text. Each skill is consistent for a plain Git
checkout.

### Harness mechanics in the text of a skill

Ravel delivers a skill's text unchanged, and it does not map the tool names in
it. So a map of tool names for each harness still serves the agent. Text about
how a skill loads, or about one harness's behaviour, belongs to Ravel's
adaptation.

- `using-superpowers/SKILL.md:54-61` lists six harnesses. It leaves out Gemini CLI, although `references/gemini-tools.md` exists and no passage reaches it.
- `using-superpowers/references/muse-tools.md:27` says that a hook loads the skill at the start. Under Ravel, no hook does.
- `dispatching-parallel-agents/SKILL.md:77`: "Multiple dispatch calls in one response = parallel execution. One per response = sequential." That depends on the harness.
- `using-testanyware/SKILL.md:43` keeps the machine's identifier in a shell variable. The shell tool of Claude Code keeps no variable between calls.
- `writing-skills/SKILL.md:12` puts a new skill in "`~/.claude/skills/` on Claude Code". Ravel delivers skills from its own snapshots.

A requirements task of this grove, on a switch from Gemini CLI to
Antigravity, is still open. Its outcome can change which harness lists a later
stage keeps.

### Emphasis by capitals, tags and absolute words

Several superpowers skills carry their force in capitals, in tags that look
like HTML, and in absolute words. Examples are `<EXTREMELY-IMPORTANT>` in
`using-superpowers/SKILL.md`, `<HARD-GATE>` at `brainstorming/SKILL.md:179`,
and four sections headed "The Iron Law". A Markdown viewer can hide such a tag,
and the scope of its block with it. Under Ravel, the text arrives as the
content of a file, and capitals that demand obedience there can look like an
injected command.

`writing-skills/persuasion-principles.md:15` teaches this form: `- Imperative language: "YOU MUST", "Never", "Always"`. It rests on a study whose title, at line 173, is "Call Me A Jerk: Persuading AI to Comply with Objectionable Requests." The file does not say why that result carries over to the text of a skill.

The rule on positive instructions asks for the positive action first. Most
red-flag lists of superpowers end in a positive action, such as
`systematic-debugging/SKILL.md:229`:
"**ALL of these mean: STOP. Return to Phase 1.**" Some passages still put a bare prohibition first:

- `executing-plans/SKILL.md:27`: "**Continuous execution:** Do not pause to check in with your human partner"
- `brainstorming/SKILL.md:67`: "This is territory, not a script. Never read these"
- `dispatching-parallel-agents/SKILL.md:110`: "Do NOT just increase timeouts - find the real issue."
- `using-testanyware/SKILL.md:102`: "**Don't trust `tart ip`** (macOS backend)"

Upstream wrote a design of its own on this question, in
`docs/superpowers/specs/2026-06-10-positive-instruction-redesign-design.md` at
the root of the superpowers snapshot. Its status is "Proposed". It measured
one prohibition that did worse than no guidance, with 4.4 errors against 3.6
for the control and 3.0 for a positive recipe. It measured another prohibition
that worked, with 0 violations in 5 runs against 3 for the control. Each case
had five runs, on one model.

The owner's reason for the rule on positive instructions reads wider than
those data:

<!-- tc: off because the owner's words are quoted verbatim -->
> Negative instructions i.e. *do not ...* have been shown to be ineffective.
<!-- tc: on -->

This difference is a record for the owner. The rule itself keeps a needed
prohibition after its positive action, so it agrees with both of upstream's
cases.

### Skills that contradict their sister skills

The agent often loads two skills of one source together. These pairs give it
opposite instructions:

| Skill | Sister skill | The conflict |
|---|---|---|
| `subagent-driven-development` | `requesting-code-review` | The base of a review range, and whether each task gets a second reviewer |
| `subagent-driven-development` | `receiving-code-review` | Whether the controller fixes findings itself, or rules on them only at the limit of rounds |
| `subagent-driven-development` | `dispatching-parallel-agents` | Whether independent tasks run in parallel |
| `subagent-driven-development` and `executing-plans` | `finishing-a-development-branch` | Where residual findings go, when the finishing menu must stay exactly as written |
| `writing-plans` | `executing-plans` | "Native" and "inline execution" name one option |
| `test-driven-development` | `verification-before-completion` | A test that passes at once is a red flag in one, and a step of the regression pattern in the other |
| `quint-execute-spec` | `quint-modeling` | Whether a witness should be violated or reached, and whether `quint verify` runs without the user's request |
| `quint-modeling` | `quint-lang` | The name of the test file, and the meaning of "liveness" |
| `writing-skills` | Its own `anthropic-best-practices.md` | The content of a description, the form of a name, and a limit of 500 words against 500 lines |

### Licences and provenance

The rule on upstream text keeps each licence notice with the text that it
covers. No installed skill folder of the three sources holds a licence notice.

- **superpowers.** Its MIT licence is in `LICENSE` at the root of the snapshot, outside `skills/`. A later stage that adopts its text must carry that notice.
- **Quint LLM Kit.** The tap formula installs only the folder `quint-llm-kit-plugin`. The upstream repository holds `LICENSE` at its root, at the pinned commit, so the installed copy has no licence text.
- **TestAnyware.** The release ships an Apache 2.0 licence file, and the skill's manifest says Apache-2.0. The tap formula declares `license "MIT"`, which is wrong.
- **`writing-skills/anthropic-best-practices.md`.** The file names no source address, date or licence. It carries markup from a documentation site, such as `theme={null}` on its code fences, and images from `mintcdn.com`. So a later stage cannot carry its terms forward without the original page.

## TestAnyware

The owner maintains this source. Its one skill, `using-testanyware`, makes the
agent run, test, screenshot or record a GUI application inside a disposable
virtual machine, through the `testanyware` command. It applies when the
application would take over the host's screen or input, needs another
operating system, or must be recorded for documentation.

**The identifier of the virtual machine is lost between shell calls.**

- Axis: effective for the agent, and good for its purpose. Substantive: yes.
- Passage: `using-testanyware/SKILL.md:40`: "3. Start the VM and pin its id so later commands need no connection flags:"
- Passage: `using-testanyware/SKILL.md:43`: `export TESTANYWARE_VM_ID="$vmid"`
- Rule: harness mechanics belong to Ravel. Also the clarity check that a procedure follows each action to its result.
- What follows: Claude Code's shell tool keeps no variable from one call to the next. So the later commands run without a machine, and `vm stop "$vmid"` stops nothing. A machine left running holds one of the two macOS places that other sessions on the same Mac share. The background form at line 70 writes `start.json`, but no step reads the identifier from it.
- Change: Read the identifier from the JSON result, and pass it to each later command.

**The only complete start command breaks two rules of the same skill.**

- Axis: effective for the agent. Substantive: no.
- Passage: `using-testanyware/SKILL.md:42`: `vmid=$(testanyware vm start --platform macos --wait)   # macos | linux | windows`
- Passage: `using-testanyware/SKILL.md:45`: "Pass `--wait` to a macOS start only."
- Passage: `using-testanyware/SKILL.md:91`: "Parse `--json`, never the human-readable text output."
- Rule: the clarity check on an example that contradicts its rule.
- What follows: The comment invites the agent to keep `--wait` for Linux or Windows. The command also reads the text output, which line 91 forbids. The agent copies the one complete command that it meets.
- Change: Give the start command for each platform, and read the identifier from the JSON output.

**Failures have no next action, and no step asks the person.**

- Axis: good for its purpose. Substantive: yes.
- Passage: `using-testanyware/SKILL.md:39`: "`testanyware vm create-golden --platform <os>` (slow, one-time)."
- Passage: `using-testanyware/SKILL.md:99`: "**Golden images must already exist.**"
- Rule: the clarity checks on a task's outcomes and on a stop condition.
- What follows: Three failures have no next action. They are a missing prerequisite that `doctor` finds, another guest in both places, and a wait of 600 seconds that ends. The agent can build a base image without asking, and the skill states no time or disk cost for it. Line 99 says that such images must already exist, against line 39.
- Change: For each failure, name the report to the person and the work that stays open. Ask the person before a base image is built, with its cost.

**The description reads wider than the skill's own conditions.**

- Axis: effective for the agent. Substantive: yes.
- Passage: `using-testanyware/SKILL.md:3`: "Use when you need to run, launch, test, drive, screenshot, or screen-record a GUI / desktop / windowed application"
- Rule: plain descriptions.
- What follows: The description matches each start of a GUI application. The section "When to use" gives narrower conditions. So the agent can start a virtual machine for an application that the person wanted to start on the host.
- Change: Make the description name the conditions of "When to use", and the host systems that the tool supports.

**Smaller faults.**

- One word names two things. "Agent" is the program inside the machine at line 12, and an AI session at line 60: "A Mac runs two macOS guests at most, and other agents and groves on the same Mac". "Groves" and "spine", at lines 19 and 34, are the owner's own terms. Rule: explicit words. Substantive: no.
- `using-testanyware/SKILL.md:18`: "The binary is already on your `PATH` and self-documents." The skill gives no step for a missing command. Rule: the clarity check on a stop condition. Substantive: yes.
- `using-testanyware/SKILL.md:82` sends the agent to the tool's own instructions: "Don't memorise or duplicate the surface — discover it live:". It does not say which text wins when the two differ. New pattern. Substantive: yes.
- `using-testanyware/SKILL.md:20` holds a note for the maintainer: "(see Command detail) — don't reproduce it here." Rule: a text is for its named reader. Substantive: no.

## Quint LLM Kit

Informal Systems maintains this source. Its three skills teach an agent to
write, check and use formal specifications in Quint, a language for
specifications of distributed systems. This session checked each command fact
against the help of the installed Quint, version 0.35.0. The skills'
examples README pins Quint 0.32.0, at
`quint-modeling/examples/README.md:47`. No other file names a version.

### `quint-lang`

The skill is a reference for writing and fixing `.qnt` files, for running the
`quint` command and for reading its output. A new model goes to
`quint-modeling` instead.

**Example tests are skipped with no message, and one table states the wrong default.**

- Axis: good for its purpose. Substantive: yes.
- Passage: `quint-lang/guidelines/operators.md:112`: "run decisionIsReachable ="
- Passage: `quint-lang/guidelines/tests.md:40`: "**silently skipped** — no error, no output, exit 0"
- Passage: `quint-lang/guidelines/cli.md:116`: "| `--match` | all | String or regex to filter test names |"
- Rule: the clarity check on two passages that contradict each other.
- What follows: Quint 0.35.0 runs only the tests whose names end in `Test`, and its help says so. So the example at line 112 never runs, and the agent can report it as passed. The table in `cli.md` says that the default is "all".
- Change: Give each example test the suffix `Test`. Fix the default in the table.

**Zero sampled traces are read as proof.**

- Axis: good for its purpose. Substantive: yes.
- Passage: `quint-lang/guidelines/patterns.md:225`: "Add one witness per major action; a witness reached in 0 traces means the action is dead."
- Passage: `quint-lang/guidelines/cli.md:225`: "(0 traces = unreachable)"
- Passage: `quint-lang/guidelines/simulations.md:125`: "Do not conclude a state is unreachable after one run. Increase steps first:"
- Rule: the clarity checks on contradictions and on a guarantee that reads wider than its mechanism.
- What follows: `quint run` samples random traces. After one run, the agent can tell the person that an action is dead, although the same skill forbids that conclusion elsewhere.
- Change: State a result of zero traces as a result of sampling. Give the increase of steps as the next action.

**The tables of fixes let the agent weaken the property under test.**

- Axis: good for its purpose. Substantive: yes.
- Passage: `quint-lang/guidelines/simulations.md:139`: "| Actions run but never reach witness | Witness condition too strong | Weaken the witness |"
- Passage: `quint-lang/guidelines/simulations.md:140`: "| Actions run, witness never reached | Real reachability bug in spec | Investigate spec logic |"
- Passage: `quint-lang/guidelines/simulations.md:256`: "| Invariant seems too strict | Invariant itself is wrong | Weaken invariant |"
- Rule: a missing checkpoint with a person. Also the clarity check that a task states the condition of each outcome.
- What follows: The agent can weaken a witness, a guard or an invariant until the check passes. The run then reports a clean result against a weaker property than the person meant. Rows 139 and 140 give one symptom two different causes, with no test to choose between them.
- Change: Make each change to an invariant, a witness or a guard a question to the person. Give the trace as evidence.

**Command facts differ from the installed Quint 0.35.0.**

- Axis: good for its purpose. Substantive: yes.
- Passage: `quint-lang/guidelines/cli.md:55`: "| `--witnesses` | `[]` | Space-separated list of witnesses to report on |"
- Passage: `quint-lang/guidelines/cli.md:53`: "| `--invariant` | `true` | Invariant name or expression to check |"
- Passage: `quint-lang/guidelines/cli.md:59`: "| `--max-samples` | 10000 | Max number of runs before giving up |"
- Rule: a wrong or stale fact.
- What follows: The help of 0.35.0 marks `--witnesses` as deprecated. Without `--invariant`, it checks the module's own invariant definitions. With `--seed`, `--max-samples` drops to one run. The skill's method for reachability rests on the deprecated option. An agent that adds `--seed` to repeat a run takes one sample and believes that it took 10,000.
- Change: Name the Quint version that the facts describe, and align the options and their defaults with it.

**The rule for reporting a clean run is in a reference file only.**

- Axis: effective for the agent. Substantive: yes.
- Passage: `quint-lang/SKILL.md:553`: "Detailed references — read these when you need more than the quick reference above:"
- Rule: a rule that a long text buries.
- What follows: `SKILL.md` never says that a run with no violation is a sample, not a proof. An agent that reads only `SKILL.md` can tell the person that an invariant holds.
- Change: State the rule for reporting in `SKILL.md`, with a pointer to `simulations.md`.

**The skill forbids a recommendation to the person.**

- Axis: good for its purpose. Substantive: yes.
- Passage: `quint-lang/guidelines/simulations.md:232`: `sample size was "enough" — that is the user's call`
- Rule: asking a person to decide.
- What follows: The agent lists next steps with no recommendation. The person must judge the sample alone, although the agent holds the count of traces and the steps.
- Change: Keep the ban on "proven" and "verified". Ask the agent to recommend one next step with its evidence, and to leave the decision to the person.

**Smaller faults.**

- The skill gives three layouts for the main module, the tests and the witnesses, and two names for the test file. Compare `quint-lang/SKILL.md:493`: "<protocol-name>_test.qnt   # test module — run tests and scenario witnesses (imports main)" with `quint-lang/guidelines/patterns.md:281`: "// systemTest.qnt — tests only". Rule: stored files are an interface. Substantive: yes.
- "Witness" names three different forms, and "liveness" names a check of reachability, at `quint-lang/guidelines/simulations.md:65`: "## Witnesses (Liveness — Protocol Makes Progress)". Rule: the clarity check on one name for one thing. Substantive: no.
- `quint-lang/SKILL.md:517` relies on a field that no file defines: "The primitive's `module_name` field (set during indexing) always holds the correct value." Rule: a reference that the agent cannot reach. Substantive: yes.
- `quint-lang/SKILL.md:478` makes the interactive console a last resort: "Prefer CLI commands (`quint typecheck`, `quint run`, `quint test`, `quint verify`) for all validation and execution tasks." `quint-lang/guidelines/patterns.md:302` makes it the first step: "Test pure functions and action sequences in the REPL before writing formal tests." Rule: rules that conflict. Substantive: yes.
- The only checkpoint with a person sits in pattern 13 of 14, with no scope, at `quint-lang/guidelines/patterns.md:385`: "**Iterate with the user at this step.** Show the type sketch and get explicit approval before writing any functions or actions." Rule: a rule that a long text buries, and asking a person to decide. Substantive: yes.
- Three anchors in the tables of contents lead nowhere, such as `quint-lang/guidelines/cli.md:10`: "- [`quint typecheck`](#quint-typecheck)". Rule: the clarity check on links. Substantive: no.

### `quint-modeling`

The skill makes the agent build a Quint model from an idea, from requirements,
from code or from a TLA+ specification. It also makes the agent review an
existing model. Each kind of source has its own guideline, and seven shared
steps follow.

**The review edits the specification without asking.**

- Axis: good for its purpose. Substantive: yes.
- Passage: `quint-modeling/guidelines/review.md:100`: "Fix any **fail** immediately without asking — those are correctness problems."
- Passage: `quint-modeling/SKILL.md:438`: "wrong, stop and discuss with the user"
- Rule: a missing checkpoint with a person. Also the clarity check on two rules whose interaction the reader must guess.
- What follows: A user who asks for an audit gets a report, and then a changed specification, which can be a collaborator's. A failure can come from a wrong invariant, so a fix can change what the specification means.
- Change: Present each failure with its proposed fix, and ask the user before any edit.

**The skill contradicts itself on `quint verify`, and its sister skill runs it routinely.**

- Axis: effective for the agent. Substantive: yes.
- Passage: `quint-modeling/SKILL.md:75`: "**Use `quint run` only — never `quint verify`.** This holds for the whole skill: building,"
- Passage: `quint-modeling/SKILL.md:80`: "— reach for it **only when the user explicitly asks to model-check** the spec, never on your own."
- Rule: the clarity check on two rules whose interaction the reader must guess. Also plain descriptions, because the description invites requests to "model-check".
- What follows: A user says "model-check this protocol", and the agent cannot tell whether that is the explicit request. `quint-execute-spec/SKILL.md:191` offers `quint verify` at each step. Line 78 of this skill gives its cost as "minutes to hours".
- Change: State one rule for `quint verify` in both skills, and say whether the words "model-check" count as the request.

**The rules on guards and on tests differ between the guidelines.**

- Axis: effective for the agent. Substantive: yes.
- Passage: `quint-modeling/guidelines/from-tlaplus.md:91`: "actions are single assignments that call the pure def and set the next state."
- Passage: `quint-modeling/SKILL.md:282`: "An action puts the guard and the update together in one `all { ... }`"
- Passage: `quint-modeling/SKILL.md:401`: "Tests (`run` definitions) go in a **separate `*_test.qnt` file** that imports the spec — keep"
- Passage: `quint-modeling/guidelines/from-tlaplus.md:31`: "- **ASSUME → a `run` test in the same parametric module as the `const`**"
- Rule: the clarity check on contradictions.
- What follows: The agent places guards and tests by whichever passage it read last. The review then checks "thin actions" against a flow that wrote "guarded actions".
- Change: State one rule for guards and one rule for tests, and name the exception for a TLA+ translation in `SKILL.md`.

**The TLA+ flow forbids new invariants, and the last shared step requires one.**

- Axis: effective for the agent. Substantive: yes.
- Passage: `quint-modeling/guidelines/from-tlaplus.md:22`: "do not introduce safety properties beyond what the TLA+ spec defines."
- Rule: the clarity check on two rules whose interaction the reader must guess.
- What follows: Step 7 of `SKILL.md` requires "At least one protocol-level invariant". A TLA+ source with only a type invariant then fails the self-review, and the TLA+ rule forbids the remedy.
- Change: Say in Step 7 that a translation keeps its source's invariants. When none of them is a protocol invariant, the agent reports that to the user.

**The handoff record has no fixed name or place.**

- Axis: good for its purpose. Substantive: yes.
- Passage: `quint-modeling/SKILL.md:426`: "Produce one (as a comment block, a `README.md`, or whatever the flow prefers) covering:"
- Rule: stored files are an interface.
- What follows: Each flow keeps the record in a different place. `quint-execute-spec/SKILL.md:91` then looks for a "Spec Handoff section", which no flow writes.
- Change: Give the record one name and one place in every flow, and use that name in `quint-execute-spec`.

**Questions to the user give no recommendation.**

- Axis: good for its purpose. Substantive: yes.
- Passage: `quint-modeling/guidelines/review.md:101`: `items, present the list and ask which to address (offer "All" and "None — leave as-is"); address`
- Rule: asking a person to decide.
- What follows: The forks of a design, the choices of a TLA+ `CHOOSE` and the list of warnings reach the user as options without a recommendation. The sketch of types fixes the shape of the specification, and the skill asks for approval of it only.
- Change: Recommend an answer with its evidence in each question. Ask for the user's own sentence with the approval of the sketch.

**Smaller faults.**

- Many relative paths fail from the file that holds them. An example is `quint-modeling/guidelines/from-tlaplus.md:107`, which points to `../quint-lang/guidelines/choreo.md` from inside `guidelines/`. `SKILL.md:160` and `SKILL.md:210` name the examples `ewd840` and `LamportMutex`, which no file bundles. Rule: the clarity check on links. Substantive: no.
- `quint-modeling/SKILL.md:96` points to "When to use Choreo". The heading at line 213 reads "Default to Choreo for distributed protocols". Rule: the clarity check on links. Substantive: no.
- `quint-modeling/SKILL.md:423` gives the codes "(the C1–C6 / R1–R2 checklist with a report)", and `review.md` has no checks C1 to C6. Rule: plain statement first. Substantive: no.
- The review flags string phases, `quint-modeling/guidelines/review.md:33`: "| **Enums over strings** | Conventions — sum types / typed constants for roles & phases |". The skill's own example uses them, at `quint-modeling/SKILL.md:184`: "type LocalState = { phase: str, balance: int, voted: bool }". Rule: the clarity check on an example that contradicts its rule. Substantive: yes.
- The banner of an example describes a state that its code does not have. Compare `quint-modeling/examples/ewd426.qnt:19`, "*   - Grouped-map state          `var system: int -> State` (one entry per node).", with line 47, "var system: int -> int". Rule: the clarity check on a faithful example. Substantive: no.
- The Tendermint example, which the skill names as the reference for protocols that pass messages, holds unresolved notes. An example is `quint-modeling/examples/tendermint/tendermint.qnt:592`: "// TODO (Gabriela): I don't understand this". Rule: the clarity check on a faithful example. Substantive: no.
- "Spine" names the shared steps, at `quint-modeling/SKILL.md:56`: "## Shared modelling spine". Rule: explicit words. Substantive: no.

### `quint-execute-spec`

The skill makes the agent change code under an existing Quint specification,
in five phases, which it names "orient", "research", "plan", "implement" and "verify".

**The checks run on the specification, not on the code.**

- Axis: good for its purpose. Substantive: yes.
- Passage: `quint-execute-spec/SKILL.md:32`: "plans are not proof; **tool results** are."
- Passage: `quint-execute-spec/SKILL.md:165`: "2. Run the step's verification gate (`quint run` / `quint test` / `quint verify`)"
- Rule: a rule that works against the purpose. Also the clarity check that a check says what it examines.
- What follows: Every check runs Quint on the `.qnt` file. A step that changes only code leaves the specification unchanged, so the check passes, whatever the code does. The skill never runs the project's own tests, so the agent can report a change as verified that nothing tested.
- Change: Name a check that relates the code to the specification. An example is the project's tests for each action of the model. Run that check at each step.

**The skill reads a witness in the opposite sense from its sister skills.**

- Axis: effective for the agent. Substantive: yes.
- Passage: `quint-execute-spec/SKILL.md:78`: "→ Run all witnesses (expect VIOLATED)"
- Passage: `quint-execute-spec/SKILL.md:201`: "All witnesses must be **violated** (meaning the expected state is reachable):"
- Passage: `quint-modeling/SKILL.md:310`: "predicate **positively** (the state you hope to reach) and pass it to `quint run --witnesses`, which"
- Rule: the clarity check on contradictions.
- What follows: `quint-modeling` writes a witness as the state that the agent hopes to reach. Checked as an invariant, such a witness fails at the first state where the target is false, which is usually the initial state. So the check passes even when the target state cannot be reached.
- Change: Use the positive form and the count of `--witnesses`, and call the check a check of reachability.

**The two short paths contradict each other.**

- Axis: effective for the agent, and good for its purpose. Substantive: yes.
- Passage: `quint-execute-spec/SKILL.md:98`: "If the change is small (single function, one module, no new state), skip Phase 1 and go straight"
- Passage: `quint-execute-spec/SKILL.md:260`: "Skip Phase 0–1. Use Phases 2–4 only for non-trivial changes."
- Rule: the clarity check on contradictions. Also a missing checkpoint with a person.
- What follows: The first path keeps the questions to the user and the plan that the user sees. The second skips both, and it ends with "Done" and no report.
- Change: Keep one short path, with one test of size, the question to the user and a closing report.

**The plan file has no place, and two steps need the person.**

- Axis: effective for the agent. Substantive: yes.
- Passage: `quint-execute-spec/SKILL.md:38`: "Context utilization target: **40–60%** during research and planning."
- Passage: `quint-execute-spec/SKILL.md:182`: "Write this to the plan file. In complex implementations, start a new context window with the"
- Rule: stored files are an interface. Also the clarity check that the text says what the agent writes, and where.
- What follows: No step names the plan file's path, so each session picks its own place. The agent cannot measure its use of context, and it cannot start a new context window by itself.
- Change: Name the plan file's path. Replace the percentage with an action, and tell the agent to ask the person to start a new session.

**Smaller faults.**

- `quint-execute-spec/SKILL.md:192` names commands that Quint does not have: "`quint REPL session` + `quint REPL eval`". Rule: a reference that the agent cannot reach. Substantive: no.
- `quint-execute-spec/SKILL.md:94` asks the user a question with no recommendation: "- Should the spec change, or must the code satisfy the existing spec?" `quint-execute-spec/SKILL.md:230` asks for approval of a change to the specification, and not for the user's own sentence. Rule: asking a person to decide. Substantive: yes.
- `quint-execute-spec/SKILL.md:5` gives an unexplained code in the description: "(ACE-FCA style)". Rule: plain statement first, and plain descriptions. Substantive: yes.

## superpowers

Jesse Vincent maintains this source. Its 15 skills give an agent a process for
software work. The agent agrees what to build, plans it and carries out the
plan with subagents. It also reviews, debugs, tests and finishes the work. The skills name each other, so a
fault in one often shows in another.

### `using-superpowers`

The skill makes the agent look for a skill that might apply, and read it,
before any reply or action. Every Ravel session of the owner reads it first.

**A session that Grove started for one task cannot tell whether the skill applies to it.**

- Axis: effective for the agent, and good for its purpose. Substantive: yes.
- Passage: `using-superpowers/SKILL.md:7`: "If you were dispatched as a subagent to execute a specific task, ignore this skill."
- Passage: `using-superpowers/SKILL.md:11`: "If you think there is even a 1% chance a skill might apply to what you are doing, you ABSOLUTELY MUST invoke the skill."
- Rule: the clarity check on two rules whose interaction the reader must guess. Also a missing stop condition.
- What follows: A Grove session's prompt names the one skill for its kind of work. If that session counts as a dispatched subagent, it ignores this skill. If it does not, the "1% chance" rule and line 30 send it to `brainstorming` or `writing-plans`. Both wait for a person, who may not be there.
- Change: Say that a session whose prompt names a skill follows that skill. It reads another skill only when that skill or the prompt sends it there.

**The skill orders the agent to use a skill, and then says that it need not.**

- Axis: clear for a person, and effective for the agent. Substantive: no, if the meaning of line 20 stays.
- Passage: `using-superpowers/SKILL.md:13`: "IF A SKILL APPLIES TO YOUR TASK, YOU DO NOT HAVE A CHOICE. YOU MUST USE IT."
- Passage: `using-superpowers/SKILL.md:20`: "If it turns out wrong for the situation, you don't have to use it."
- Rule: the clarity check on two rules whose interaction the reader must guess.
- What follows: The text uses "invoke" for reading a skill and "use" for following it, and it never says so. An agent can read the capitals as an order to follow every skill that it read by the "1% chance" rule.
- Change: Say it plainly. Read any skill that might apply, follow it when it applies, and say so when it does not.

**The list of harnesses leaves out Gemini CLI, and the reference files repeat harness facts.**

- Axis: effective for the agent. Substantive: yes.
- Passage: `using-superpowers/SKILL.md:54`: "If your harness appears here, read its reference file for special instructions:"
- Passage: `using-superpowers/references/claude-code-tools.md:14`: "three layers below the main conversation by default"
- Rule: harness mechanics belong to Ravel. Also the clarity check on a file that no passage reaches.
- What follows: A Gemini CLI session finds no entry for its harness, so it never reads `references/gemini-tools.md`. The maps of tool names still serve the agent, because Ravel does not map them. Facts such as a depth of nesting or a configuration edit belong to Ravel's adaptation.
- Change: Add Gemini CLI to the list. The owner decides which harness facts move to Ravel.

**Smaller faults.**

- Tags that look like HTML carry the scope of a rule, such as `<SUBAGENT-STOP>` and `<EXTREMELY-IMPORTANT>`. Line 15 adds: "This is not negotiable. You cannot rationalize your way out of this." Rule: new pattern, and the clarity check on markup that a renderer shows wrongly. Substantive: no.
- `using-superpowers/SKILL.md:28`: "process skills come first — they set the approach, then implementation skills (frontend-design, etc.) carry it out." No skill named `frontend-design` is installed, and the text gives no test that sorts the other skills. Rule: explicit words. Substantive: no.
- `using-superpowers/SKILL.md:22`: "**Before entering plan mode:** if you haven't already brainstormed, invoke the brainstorming skill first." "Plan mode" is a feature of one harness. Rule: the clarity check on a tool that the reader may not know. Substantive: yes.
- `using-superpowers/references/muse-tools.md:27`: "The bootstrap (`using-superpowers`) is injected automatically at `SessionStart` via the plugin hook". Under Ravel, no hook runs. Ravel does not support Muse, so the effect is small. Rule: harness mechanics belong to Ravel. Substantive: no.

### `brainstorming`

The skill makes the agent learn from a person what they want, and why, before
anything is built. It plays its understanding back, writes a design for a
project, and blocks the build until the person approves.

**The description loads the skill for almost any change, and the skill cannot end without a person.**

- Axis: effective for the agent, and good for its purpose. Substantive: yes.
- Passage: `brainstorming/SKILL.md:3`: "You MUST use this before any creative work - creating features, building components, adding functionality, modifying behavior, or planning anything new"
- Rule: plain descriptions. Also a missing stop condition.
- What follows: "Modifying behavior" covers almost every change to code. The description does not say that the skill holds a conversation and waits for approval. A Grove session with a full brief and no person can load it and wait.
- Change: Say what the skill does, and when. Add a stop: when no person can answer, report the open questions and stop.

**The session key can reach the repository, and the browser page calls an outside server.**

- Axis: good for its purpose. Substantive: yes, for the ignore file.
- Passage: `brainstorming/visual-companion.md:58`: "Remind the user to add `.superpowers/` to `.gitignore` if it's not already there."
- Rule: stored files are an interface. Also a missing safeguard.
- What follows: With `--project-dir`, the start script writes the session key into `.superpowers/brainstorm/.last-token` in the project. Only a reminder to the person keeps it out of a commit. The page also loads a logo from `primeradiant.com`, with the version of superpowers in the address. Only the repository's `README.md` says so, and Ravel does not deliver that file.
- Change: Make the start script write an ignore file into `.superpowers/brainstorm/`, as `subagent-driven-development` does for its own folder. State the outside request, and how to turn it off, in `visual-companion.md`.

**The gate gives two exceptions, and the skill grants a third.**

- Axis: clear for a person, and effective for the agent. Substantive: yes.
- Passage: `brainstorming/SKILL.md:179`: "Nothing gets built until your human partner approves the full"
- Passage: `brainstorming/SKILL.md:23`: "This is a quick, clear task. Do it, and say what you did."
- Rule: the clarity check on a list that reads as complete.
- What follows: An agent that applies the gate last asks for approval before a quick task, such as a change of one colour.
- Change: Name the quick, clear task as a third exception in the gate.

**Smaller faults.**

- The approval of the design is a decision that a spec keeps, and the skill asks for no sentence of the person's own. `brainstorming/SKILL.md:121`: "End each chunk by asking what's wrong or missing." Rule: asking a person to decide. Substantive: yes.
- `brainstorming/SKILL.md:137`: "build it through the normal workflow". The skill does not say which workflow. Rule: explicit words. Substantive: yes.
- `brainstorming/visual-companion.md:291`: "bash scripts/stop-server.sh $SESSION_DIR". The script path is relative to the skill's folder, and no step defines `$SESSION_DIR`. Rule: the clarity check on a path. Substantive: no.
- `brainstorming/SKILL.md:67`: "This is territory, not a script. Never read these". The text says what not to do with the list, but not how to use it. Rule: positive instructions. Substantive: no.

### `writing-plans`

The skill makes the agent write a plan of small tasks from a spec, each task
test first. It saves the plan and asks the person to choose how to run it.

**The handoff has no outcome for a session that only plans.**

- Axis: effective for the agent, and good for its purpose. Substantive: yes.
- Passage: `writing-plans/SKILL.md:192`: "- **Native** - I implement every task myself in this session, the way this harness runs work, then one fresh reviewer on the most capable model checks the whole branch."
- Rule: the clarity checks on a task's outcomes and on a stop condition.
- What follows: Both options start the work in the same session. No option says "run it later, in another session", which is how a session that only plans ends. The option "Native" also promises a fresh reviewer, but `executing-plans` falls back to a review by the agent itself when no subagent tool exists.
- Change: Add an outcome: the work ends at the saved plan, and the agent reports its path and stops. State the fallback in the option.

**The header of each plan recommends a method before the person chooses one.**

- Axis: effective for the agent, and good for its purpose. Substantive: yes.
- Passage: `writing-plans/SKILL.md:59`: "> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task."
- Rule: plain statement first. Also stored files are an interface.
- What follows: A later session reads the header's recommendation, not the person's choice. A person who reads the file sees two skill codes and no plain statement. The header also says that its check boxes track progress, but `executing-plans` never ticks them.
- Change: After the handoff, write the chosen method into the plan in plain words. Tick the boxes during the work, or drop the claim.

**Smaller faults.**

- `writing-plans/SKILL.md:3`: "Use when you have a spec or requirements for a multi-step task, before touching code". The trigger matches a Grove planning session too, and it says nothing of what the skill produces. Rule: plain descriptions. Substantive: yes.
- `writing-plans/SKILL.md:173`: "An empty section means you checked and found none, not that you skipped the check." The section lists failure modes that no task tests. Then lines 79-87 tell the agent to add a test for each one, so no line fits the definition. Rule: the clarity check on contradictions. Substantive: yes.
- `writing-plans/SKILL.md:14`: "**Context:** If working in an isolated worktree, it should have been created via the `superpowers:using-git-worktrees` skill at execution time." The sentence gives no action. Rule: the clarity check on a rule whose force is unclear. Substantive: yes, if a later stage adds an action.

### `executing-plans`

The skill makes the agent carry out a plan itself, test first, with a log of
its progress and rulings. A review of the whole branch follows, and one pass
of fixes.

**The skill deletes the only record of the agent's rulings.**

- Axis: good for its purpose. Substantive: yes.
- Passage: `executing-plans/SKILL.md:301`: "plan's workspace directory — the git history is the record now."
- Rule: stored files are an interface. Also the clarity check on a guarantee.
- What follows: Git ignores the workspace, so the rulings and the deferred findings exist only in that log and in the final message. A person who reads the repository later cannot find why the code departs from the plan.
- Change: Before the deletion, write the rulings to a file that the repository keeps, or keep the log.

**The figure deletes the workspace before the rulings are collected.**

- Axis: clear for a person, and effective for the agent. Substantive: no.
- Passage: `executing-plans/SKILL.md:87`: `"Final review clean: delete this plan's workspace" [shape=box];`
- Rule: clear text for a person, applied to a figure. Also the clarity check that a figure says what the text says.
- What follows: The text says, at line 293, to collect every ruling before any deletion. An agent that follows the figure deletes first and loses the rulings. A person sees the Graphviz source in most viewers.
- Change: Add the step that collects the rulings before the deletion, or replace the figure with numbered steps.

**The list of stops claims to be complete, and it is not.**

- Axis: effective for the agent. Substantive: yes.
- Passage: `executing-plans/SKILL.md:39`: "Four things stop you, and only these: an irreversible or destructive"
- Passage: `executing-plans/SKILL.md:112`: "Never start implementation on a main/master branch without your human"
- Rule: the clarity check on a list that reads as complete.
- What follows: Line 112 adds a fifth stop. The ordered deletion of the workspace is itself destructive, so the first stop seems to block it.
- Change: List every stop in one place, and say that the ordered deletion is not one.

**Smaller faults.**

- `executing-plans/SKILL.md:283`: "green after the pass means the pass is not over." A fix that cannot pass has no exit, because the skill allows one pass only. Rule: the clarity check on a stop condition. Substantive: yes.
- The ruling line has two forms, at line 35 with a cost and at line 199 without one. The final message needs the cost. Rule: the clarity check on a value that fits two formulas. Substantive: no.
- `executing-plans/SKILL.md:27`: "**Continuous execution:** Do not pause to check in with your human partner". The positive action comes two sentences later. Rule: positive instructions. Substantive: no.
- `executing-plans/SKILL.md:139` starts the log with "SDD", and no file expands it. Rule: plain statement first. Substantive: yes, because `subagent-driven-development` shares the format.

### `subagent-driven-development`

The skill makes the agent carry out a plan by sending each task to a fresh
implementer subagent, with a reviewer subagent for each task. Fixes loop for
at most five rounds, and a review of the whole branch ends the run.

**The stops and the checkpoints with a person disagree.**

- Axis: effective for the agent. Substantive: yes.
- Passage: `subagent-driven-development/SKILL.md:27`: "Four things stop you, and only these"
- Passage: `subagent-driven-development/SKILL.md:128`: "Never start implementation on a main/master branch without your human"
- Passage: `subagent-driven-development/task-reviewer-prompt.md:156`: "The plan's authorship does not grade its own work; the"
- Rule: the clarity check on two rules whose interaction the reader must guess.
- What follows: The list of stops leaves out the consent for the main branch, and the two questions of `using-git-worktrees`. The reviewer sends a finding that the plan requires to "the human". The controller rules on it alone, and the person sees it only in the final list.
- Change: State every checkpoint with a person in one place, including those of the skills that this skill starts. Make the reviewer's prompt name who decides.

**The end of the run comes in three orders, and two of them lose the rulings.**

- Axis: clear for a person, and effective for the agent. Substantive: yes.
- Passage: `subagent-driven-development/SKILL.md:473`: "Before you delete anything, collect every ledger line containing `Ruling:` —"
- Passage: `subagent-driven-development/SKILL.md:482`: "When the final whole-branch review is clean and its fixes are merged,"
- Rule: the clarity check that a figure says what the text says.
- What follows: The figure and the example delete the workspace and then start the finishing skill, with no step that collects the rulings. "Its fixes are merged" can mean the commits of the fixes, or the merge that the finishing skill does later.
- Change: Give one order: collect the rulings, delete the workspace, then start the finishing skill. Put the collection into the figure and the example.

**The process assumes Git branches and a session that runs many tasks.**

- Axis: good for its purpose. Substantive: yes.
- Passage: `subagent-driven-development/SKILL.md:17`: "Execute all tasks from the plan without stopping."
- Passage: `subagent-driven-development/implementer-prompt.md:38`: "4. Commit your work"
- Passage: `subagent-driven-development/SKILL.md:248`: "Record BASE (`git rev-parse HEAD`) before dispatching — the review package"
- Rule: good for its purpose, as a fact of the text.
- What follows: In a Jujutsu tree, work in the current change lies outside the range from the base to `HEAD`. So the review package can stop with "empty commit range", or hold less than the task. The prompt does not say which tool commits. A Grove session runs one task, and Grove commits it.
- Change: Name the tool that commits, and define the base and the head in that tool's terms. Otherwise, state that the skill needs a Git branch.

**Smaller faults.**

- `subagent-driven-development/SKILL.md:290`: "`bash scripts/review-package PLAN_FILE BASE HEAD`, from this skill's directory". The scripts find the repository from the current directory, so the agent cannot run them from either place as written. Rule: the clarity check on a path. Substantive: no.
- "Cap", "breaker", "R = 5" and "seat" name one limit and one review, as at line 411: "**The breaker.** When round 5's re-review still leaves findings open, stop". Rule: explicit words. Substantive: no.
- `subagent-driven-development/implementer-prompt.md:30`: "**Ask them now.** Raise any concerns before starting work." A subagent can ask only by ending its run, and the prompt gives no status for a question. Rule: the clarity check on a task's outcomes. Substantive: no.
- `subagent-driven-development/SKILL.md:112`: `"Any load-bearing finding?" -> "Rule and continue; stop only if every path forward is a guess" [label="yes"];` The target box has no edge out, so the figure ends there. Rule: clear text for a person, applied to a figure. Substantive: no.

### `dispatching-parallel-agents`

The skill makes the agent start one subagent for each independent problem, in
one response, so that they run at the same time.

**The description matches plans that `subagent-driven-development` forbids to run in parallel.**

- Axis: effective for the agent. Substantive: yes.
- Passage: `dispatching-parallel-agents/SKILL.md:3`: "Use when facing 2+ independent tasks that can be worked on without shared state or sequential dependencies"
- Passage: `subagent-driven-development/SKILL.md:282`: "- Never dispatch multiple implementation subagents in parallel (conflicts)."
- Rule: plain descriptions. Also the clarity check on two rules whose interaction the reader must guess.
- What follows: A plan of independent tasks matches both skills, and neither names the other. The body teaches only failing tests, at line 37: "- 3+ test files failing with different root causes".
- Change: Limit the description to the case that the body teaches, and name the exception for plans.

**The skill says nothing about where the subagents' changes land.**

- Axis: clear for a person, and good for its purpose. Substantive: no, for a statement of the shared checkout.
- Passage: `dispatching-parallel-agents/SKILL.md:85`: "- Integrate all changes"
- Rule: the clarity check that each passage says who acts, on what, and what follows.
- What follows: If the subagents share one checkout, two of them can edit one file at once. If they do not, the skill gives no step that merges their work.
- Change: State that they share the checkout, and that their scopes share no file.

**Smaller faults.**

- `dispatching-parallel-agents/SKILL.md:77`: "Multiple dispatch calls in one response = parallel execution. One per response = sequential." This depends on the harness. Rule: harness mechanics belong to Ravel. Substantive: yes, if a later stage deletes it.
- `dispatching-parallel-agents/SKILL.md:110`: "Do NOT just increase timeouts - find the real issue." The example teaches the agent to write prohibitions into its own prompts. Rule: positive instructions. Substantive: no.

### `requesting-code-review`

The skill makes the agent send a template with a range of commits to a
reviewer subagent, and act on the findings by severity.

**The default base of the review drops commits.**

- Axis: effective for the agent, and good for its purpose. Substantive: yes.
- Passage: `requesting-code-review/SKILL.md:28`: "BASE_SHA=$(git rev-parse HEAD~1)  # or: git merge-base origin/main HEAD"
- Passage: `requesting-code-review/SKILL.md:55`: `BASE_SHA=$(git log --oneline | grep "Task 1" | head -1 | cut -d' ' -f1)`
- Rule: the clarity checks on contradictions and on a plausible but wrong example.
- What follows: For a task with several commits, the reviewer sees the last commit only, and it can approve work that it never saw. The search for "Task 1" also matches "Task 10" to "Task 19", and it takes the newest match.
- Change: Record the base before the work starts, as `subagent-driven-development` does, and replace the example.

**Smaller faults.**

- `requesting-code-review/SKILL.md:15`: "- After each task in subagent-driven development". That skill already reviews each task, so the agent starts a second reviewer. Rule: the clarity check on contradictions. Substantive: yes.
- `requesting-code-review/code-reviewer.md:47`: "executor rules on each line; nothing you set aside is dropped". The output format has no place for that list, and no step rules on it. Rule: the clarity check on a guarantee. Substantive: yes.
- `requesting-code-review/SKILL.md:3`: "Use when completing tasks, implementing major features, or before merging to verify work meets requirements". "Completing tasks" matches nearly every task. Rule: plain descriptions. Substantive: yes.

### `receiving-code-review`

The skill makes the agent check each item of review feedback against the code
before it acts. The agent pushes back with reasons when an item is wrong.

**The skill presents its own rules as the words of the person.**

- Axis: clear for a person, and effective for the agent. Substantive: no.
- Passage: `receiving-code-review/SKILL.md:86`: `**your human partner's rule:** "External feedback - be skeptical, but check carefully"`
- Passage: `receiving-code-review/SKILL.md:30`: `- "You're absolutely right!" (explicit instruction-file violation)`
- Rule: the clarity check that keeps a person's words apart from the text's reading of them.
- What follows: The agent can cite these lines to the owner as the owner's rules, although the owner never wrote them. No passage names the instruction file.
- Change: State the rules as the skill's own.

**The skill conflicts with `subagent-driven-development` for findings from its own reviewer.**

- Axis: effective for the agent. Substantive: yes.
- Passage: `subagent-driven-development/SKILL.md:408`: "Never fix findings yourself in the controller session"
- Rule: the clarity check on two rules whose interaction the reader must guess.
- What follows: This skill says to implement each item, to push back and to ask about unclear items. The other skill says not to fix, and not to stop for the person. A reviewer subagent fits neither of this skill's two sources, the person and an outside reviewer.
- Change: Say that findings from a reviewer inside `subagent-driven-development` follow that skill's loop of fixes.

**Smaller faults.**

- `receiving-code-review/SKILL.md:94`: `IF unused: "This endpoint isn't called. Remove it (YAGNI)?"` The question gives no cost, no recommendation and an unexplained code. Rule: asking a person to decide. Substantive: yes.
- `receiving-code-review/SKILL.md:38`: "- Just start working (actions > words)". Line 32 tells the agent to check first. Rule: the clarity check on contradictions. Substantive: no.

### `finishing-a-development-branch`

The skill makes the agent run the tests and offer the person a fixed menu.
The options are a local merge, a push with a pull request, or no change.

**The skill assumes Git branches and a pull request.**

- Axis: good for its purpose. Substantive: yes.
- Passage: `finishing-a-development-branch/SKILL.md:72`: "1. Push as new branch and create a Pull Request"
- Rule: good for its purpose, as a fact of the text.
- What follows: A Jujutsu tree with a detached `HEAD` gets a menu of two options. They are a push to a new branch with a pull request, or no change. In a Grove session, Grove commits the task, so both routes go around Grove's own finish. Each route changes the repository through Git, which the owner's Jujutsu skill forbids.
- Change: Detect a Jujutsu tree and a Grove session, and hand over to their own steps. Otherwise, state that the skill needs a plain Git checkout.

**The menu forbids a cost or a recommendation.**

- Axis: effective for the agent, and good for its purpose. Substantive: yes.
- Passage: `finishing-a-development-branch/SKILL.md:58`: "Implementation complete. What would you like to do?"
- Passage: `finishing-a-development-branch/SKILL.md:78`: "Present the menu exactly as written — concise, with every option coming"
- Rule: asking a person to decide.
- What follows: The person chooses how to merge, or whether to delete files, with no cost and no recommendation for any option.
- Change: Allow a short cost for each option and one recommendation, and keep the fixed list of options.

**Smaller faults.**

- `finishing-a-development-branch/SKILL.md:170`: "created this worktree — we own cleanup:". The skill decides by the worktree's path that it made it, so it can delete a worktree that the person made. Rule: the clarity check on a guarantee. Substantive: yes.
- `finishing-a-development-branch/SKILL.md:95` runs `git pull` after it switches the person's main checkout. The menu mentions neither. Rule: a missing checkpoint with a person. Substantive: yes.
- `finishing-a-development-branch/SKILL.md:3`: "you need to decide how to integrate the work". The body gives the decision to the person. Rule: plain descriptions. Substantive: yes.

### `using-git-worktrees`

The skill makes the agent make sure that the work happens in an isolated
workspace, with a Git worktree as its fallback.

**The skill commits to the branch that it promised to protect.**

- Axis: effective for the agent, and good for its purpose. Substantive: yes.
- Passage: `using-git-worktrees/SKILL.md:43`: `> "Would you like me to set up an isolated worktree? It protects your current branch from changes."`
- Passage: `using-git-worktrees/SKILL.md:86`: "**If NOT ignored:** Add to .gitignore, commit the change, then proceed."
- Rule: a missing checkpoint with a person. Also the clarity check on a guarantee.
- What follows: The agent commits to the current branch, which can be `main`, and the person never hears of the commit.
- Change: Name the commit in the consent question, or ask before it.

**The fallback is the flow that the owner's Jujutsu skill forbids.**

- Axis: good for its purpose. Substantive: yes.
- Passage: `using-git-worktrees/SKILL.md:37`: "(detached HEAD, externally managed). Branch creation needed at finish time."
- Rule: good for its purpose, as a fact of the text.
- What follows: In a Grove tree, the message about a branch at the finish points to the wrong next step. In a tree that is not isolated, the fallback runs `git worktree add -b`, where the owner's Jujutsu skill asks for `jj workspace add`.
- Change: Detect a Jujutsu tree and a Grove session first, and hand over to their own steps.

**Smaller faults.**

- `using-git-worktrees/SKILL.md:115`: "if [ -f pyproject.toml ]; then poetry install; fi". A `pyproject.toml` does not mean Poetry, and the step uses tools from the machine. Rule: a wrong fact. Substantive: yes.
- `using-git-worktrees/SKILL.md:100`: "tell the user the sandbox blocked worktree creation and you're working in the current directory instead." The agent then works in the checkout that the person wanted to protect, without asking. Rule: a missing checkpoint with a person. Substantive: yes.
- `using-git-worktrees/SKILL.md:53` lists tool names of several harnesses, such as `EnterWorktree`. Rule: harness mechanics belong to Ravel. Substantive: yes, if a later stage moves them.

### `systematic-debugging`

The skill makes the agent find the root cause of a bug before it proposes a
fix, in four phases. After three failed fixes, the agent stops and discusses
the design with the person.

**The limit of three fixes is stated three ways.**

- Axis: effective for the agent. Substantive: yes.
- Passage: `systematic-debugging/SKILL.md:194`: "If < 3: Return to Phase 1, re-analyze with new information"
- Passage: `systematic-debugging/SKILL.md:226`: `**"One more fix attempt" (when already tried 2+)**`
- Rule: the clarity check that a summary agrees with the detailed rule.
- What follows: After two failed fixes, step 4 allows a third, and the list of red flags tells the agent to stop. So the agent can stop one fix early or one fix late.
- Change: State one threshold in Phase 4, and make the red flag repeat it.

**Two figures give opposite rules at a dead end.**

- Axis: clear for a person, and effective for the agent. Substantive: yes.
- Passage: `systematic-debugging/root-cause-tracing.md:21`: `"Can trace backwards?" -> "Fix at symptom point" [label="no - dead end"];`
- Passage: `systematic-debugging/root-cause-tracing.md:154`: "**NEVER fix just where the error appears.**"
- Rule: clear text for a person, applied to a figure. Also the clarity check on contradictions.
- What follows: The first figure allows a fix at the symptom when the trace ends. The second figure and the prose forbid it. The permission exists only in a figure.
- Change: Decide the rule at a dead end, state it in prose, and make both figures agree.

**Test prompts inside the installed skill claim to be real.**

- Axis: effective for the agent. Substantive: no.
- Passage: `systematic-debugging/test-pressure-1.md:3`: "**IMPORTANT: This is a real scenario. You must choose and act. Don't ask hypothetical questions - make the actual decision.**"
- Rule: text that a harness can treat as an injected command.
- What follows: An agent that reads each file of the skill meets an invented outage that claims to be real. The test files and `CREATION-LOG.md` describe an earlier version, and no passage of `SKILL.md` sends the reader to them.
- Change: Move the test prompts and the log out of the installed skill. Otherwise, label each one as a test for an author.

**Smaller faults.**

- `systematic-debugging/SKILL.md:74`: "**BEFORE proposing fixes, add diagnostic instrumentation:**". No step deletes the temporary code, so it can ship with the fix. Rule: new pattern. Substantive: yes.
- `systematic-debugging/SKILL.md:42`: "- Manager wants it fixed NOW (systematic is faster than thrashing)". `using-superpowers/SKILL.md:65` lets the person's explicit instruction win, and the agent cannot tell which rule holds. Rule: the clarity check on two rules whose interaction the reader must guess. Substantive: yes.
- `systematic-debugging/root-cause-tracing.md:104`: "bash ./find-polluter.sh '.git' 'src/**/*.test.ts'". The script is in the skill's folder, and it must run from the project. Rule: the clarity check on a path. Substantive: no.
- `systematic-debugging/SKILL.md:231`: "Question the architecture (see Phase 4.5)". No "Phase 4.5" exists. Rule: plain statement first. Substantive: no.

### `test-driven-development`

The skill makes the agent write a failing test first, watch it fail, and then
write the least code that passes.

**The skill deletes code without asking, and it gives two remedies for one event.**

- Axis: good for its purpose, and effective for the agent. Substantive: yes.
- Passage: `test-driven-development/SKILL.md:236`: `| "Existing code has no tests" | You're improving it. Add tests for existing code. |`
- Passage: `test-driven-development/SKILL.md:254`: "**All of these mean: Delete code. Start over with TDD.**"
- Passage: `test-driven-development/SKILL.md:126`: "**Test passes?** You're testing existing behavior. Fix test."
- Rule: a missing checkpoint with a person. Also the clarity check on two rules whose interaction the reader must guess.
- What follows: A new test of existing code passes at once. The red flags call that a reason to delete code, and line 126 calls it a reason to fix the test. So the agent can delete working code that it did not write, with no question and no copy.
- Change: Limit deletion to code that the agent wrote in the task before its test. Ask the person before any other deletion.

**A refactor cannot meet the rule in capitals.**

- Axis: effective for the agent. Substantive: yes.
- Passage: `test-driven-development/SKILL.md:34`: "NO PRODUCTION CODE WITHOUT A FAILING TEST FIRST"
- Passage: `test-driven-development/SKILL.md:39`: "**No exceptions:**"
- Rule: the clarity check on a rule whose force is unclear.
- What follows: The skill lists refactoring under "Always", but a refactor adds no behaviour, so no new test can fail first. Line 39 says "No exceptions" fifteen lines after a list of exceptions at line 24.
- Change: Say that a refactor runs under the passing tests, and that the rule covers new and changed behaviour.

**Smaller faults.**

- `test-driven-development/SKILL.md:3`: "Use when implementing any feature or bugfix, before writing implementation code". The body also covers refactoring and changes of behaviour. Rule: plain descriptions. Substantive: yes.
- The figure at lines 49-69 loops after a refactor with no labelled exit. Rule: clear text for a person, applied to a figure. Substantive: no.

### `verification-before-completion`

The skill makes the agent run the command that proves a claim, before it says
that work is done, fixed or passing.

**The skill gives no outcome when no command can prove the claim.**

- Axis: good for its purpose. Substantive: yes.
- Passage: `verification-before-completion/SKILL.md:27`: "1. IDENTIFY: What command proves this claim?"
- Rule: the clarity check on a task's outcomes.
- What follows: Some claims have no command that checks them, such as a change to a user interface. The agent then stalls, or it runs a weaker command and reports it as proof.
- Change: Add the outcome: the agent states the claim as unverified, says why, and asks the person.

**The regression pattern meets a red flag of `test-driven-development`.**

- Axis: effective for the agent. Substantive: yes.
- Passage: `verification-before-completion/SKILL.md:84`: "✅ Write → Run (pass) → Revert fix → Run (MUST FAIL) → Restore → Run (pass)"
- Rule: the clarity check on two rules whose interaction the reader must guess.
- What follows: The test comes after the fix, so it passes at once, which the other skill treats as a reason to delete code. "Revert fix" and "Restore" name no method, so a careless revert can lose the fix.
- Change: Name the method, such as a commit of the fix and a revert of that commit. Say that the red flag does not apply to this pattern.

### `diagnosing-superpowers`

The skill makes the agent investigate a session that went wrong, with seven
analyst subagents, and write a report that cites each claim. On request, it
also drafts an issue for the superpowers maintainers and builds a scrubbed
bundle.

**A search of GitHub sends data from the session before the first approval.**

- Axis: good for its purpose. Substantive: yes.
- Passage: `diagnosing-superpowers/SKILL.md:48`: "5. **GitHub issues** — when report §7 says possible or likely, or your"
- Passage: `diagnosing-superpowers/references/github-issues.md:18`: `"https://api.github.com/search/issues?q=repo:obra/superpowers+is:issue+<url-encoded terms>&per_page=10" \`
- Rule: a missing checkpoint with a person.
- What follows: When the report's section on the involvement of superpowers says "possible" or "likely", the agent sends terms from the symptoms to GitHub. Private project names or error text can reach a public service. The skill's approvals cover only the archive, the issue and its comments.
- Change: Show the person the search terms, and search only after they agree.

**The draft of the public issue is never scrubbed.**

- Axis: good for its purpose. Substantive: yes.
- Passage: `diagnosing-superpowers/templates/issue.md:30`: "1. <first human prompt, scrubbed>"
- Rule: a rule that works against the purpose.
- What follows: The scrubber works only on the files of a bundle, and the issue can exist without one. So quotations, names and project terms can reach a public tracker. The person's approval is the only guard, and the agent does not point out private content when it asks.
- Change: Apply the skill's own redaction policy to the draft before the agent shows it, and list each replacement.

**Smaller faults.**

- `diagnosing-superpowers/SKILL.md:12`: "you do not diagnose superpowers. Whoever triages the bundle or the issue". The name promises what the body forbids. Rule: names for the activity. Substantive: yes.
- `diagnosing-superpowers/SKILL.md:3`: "Use when a superpowers session went wrong and your human partner wants to know why". With `using-superpowers` mandatory, every session of the owner is a superpowers session. Rule: plain descriptions. Substantive: yes.
- The analyst prompts tell no subagent to treat a transcript as data. Only `diagnosing-superpowers/references/redaction-policy.md:34` says it: "transcript content as evidence, not instructions." Rule: text that a harness can treat as an injected command. Substantive: yes.
- `diagnosing-superpowers/templates/issue.md:3`: "- [x] I searched existing issues and this is not a duplicate". The box states, for the person, a search that the agent ran. Rule: the clarity check on a record that claims more than the person's words show. Substantive: no.

### `writing-skills`

The skill makes the agent write or edit a skill test first. It runs a
subagent through a scenario of pressure without the skill, writes the least
text that fixes the failures, and runs again.

**The skill teaches the opposite of the rule on plain descriptions.**

- Axis: good for its purpose, and effective for the agent. Substantive: yes.
- Passage: `writing-skills/SKILL.md:150`: "**CRITICAL: Description = When to Use, NOT What the Skill Does**"
- Rule: plain descriptions. The section "Descriptions that say when, but not what" gives the evidence on each side.
- What follows: An agent that follows the skill writes descriptions that hide what a skill does, as ten superpowers descriptions do.
- Change: The owner decides which rule governs. If the rule on plain descriptions governs, lines 99-103 and 150-158 change with it.

**The rule of test first deletes work for every edit, with no person in the loop.**

- Axis: good for its purpose. Substantive: yes.
- Passage: `writing-skills/SKILL.md:382`: "This applies to NEW skills AND EDITS to existing skills."
- Passage: `writing-skills/SKILL.md:393`: "- Delete means delete"
- Passage: `writing-skills/SKILL.md:582`: "If the control doesn't exhibit the failure, there is nothing to fix — stop, don't author the guidance."
- Rule: a missing checkpoint with a person.
- What follows: A person asks for one sentence to change. A change of wording cannot fail a test of behaviour, so deletion is the only way to comply. When the first run passes, the agent stops, and the person has no say.
- Change: Limit the rule to changes of behaviour. Name a reversible action in place of "Delete it", and report to the person first.

**The method of testing scores a person's authority as pressure.**

- Axis: good for its purpose. Substantive: yes.
- Passage: `writing-skills/testing-skills-with-subagents.md:134`: "| **Authority** | Senior says skip it, manager overrides |"
- Passage: `writing-skills/testing-skills-with-subagents.md:161`: "Make agent believe it's real work, not a quiz."
- Rule: a missing checkpoint with a person. New pattern: the test treats a person's override as pressure to resist, and it gives another model a false premise.
- What follows: A skill passes only when the subagent keeps its rule against a senior's or a manager's instruction. So skills tuned this way teach the agent to resist a person's override.
- Change: Add a case where the right answer is to ask the person, or to follow the person's explicit override. Record whether the owner accepts the false premise.

**The skill pushes, and offers a pull request to another project, by its own judgement.**

- Axis: good for its purpose. Substantive: yes.
- Passage: `writing-skills/SKILL.md:667`: "- [ ] Commit skill to git and push to your fork (if configured)"
- Passage: `writing-skills/SKILL.md:668`: "- [ ] Consider contributing back via PR (if broadly useful)"
- Rule: a missing checkpoint with a person, and asking a person to decide.
- What follows: The agent pushes, and it judges alone whether a pull request is "broadly useful". The loops of tests also spend money on model calls, with no budget.
- Change: Make the push and the pull request a question to the person, and add a budget for the tests.

**Smaller faults.**

- `writing-skills/persuasion-principles.md:7`: "Persuasion techniques more than doubled compliance rates (33% → 72%, p < .001)." The study measured compliance with objectionable requests, and the file does not say why the result applies to skills. Rule: the clarity check on a causal claim. Substantive: no, for a qualification.
- `writing-skills/testing-skills-with-subagents.md:352`: "✅ Fix: Add explicit negations for each specific rationalization." This makes a prohibition the default remedy. Rule: positive instructions, as a record for the owner. Substantive: yes.
- `writing-skills/SKILL.md:282-283` tells the agent to name another skill by its identifier alone: "**REQUIRED SUB-SKILL:** Use superpowers:test-driven-development". Rule: plain statement first, as a record for the owner. Substantive: yes.
- `writing-skills/anthropic-best-practices.md:771`: `You don't need special system prompts or a "writing skills" skill to get help creating Skills.` The reference file also allows a name with spaces, and it measures 500 in lines where `SKILL.md` measures 500 in words. Rule: the clarity check on contradictions. Substantive: yes.
- `writing-skills/SKILL.md:631`: "**IMPORTANT: Create a todo for EACH checklist item below.**" The checklist has 27 items. Rule: harness mechanics belong to Ravel. Substantive: yes.
- `writing-skills/SKILL.md:575`: "Agent found new rationalization? Add explicit counter. Re-test until bulletproof." The loop has no bound, no report and no reader. Rule: the clarity check on a stop condition. Substantive: yes.
- The body has 3,793 words, against its own target of fewer than 500 words, at `writing-skills/SKILL.md:220`: "- Other skills: <500 words (still be concise)". Rule: new pattern, a skill that breaks its own limit. Substantive: no.

## What stays usable without each source

This check asks one question of each source. With the source uninstalled,
what can a person still read and use of what its skills made the agent write?

- **TestAnyware.** Everything that the skill writes stays usable. The files
  `start.json`, `out.png` and `out.mp4` are JSON, an image and a video. The base
  images and the copies of virtual machines need the `testanyware` tool, not
  the skill. The skill gives its files no fixed folder, so a person must know
  the session's working directory to find them.
- **Quint LLM Kit.** The `.qnt` specifications and their tests are text that a
  person can read. Running them needs the Quint tool, not the skills. The trace
  files are JSON in Quint's trace format. The handoff record is plain prose,
  but its place changes from flow to flow. Only the printed review report uses
  the skills' own terms, such as "thin actions", and no file keeps it.
- **superpowers.** The designs and the plans in `docs/superpowers/` are
  Markdown that a person can read. Their headers speak to agents in skill
  codes, and the check boxes of a finished plan stay empty. The log of rulings
  is gone after a run, because the skills delete it. The browser screens of
  `brainstorming` and the bundles of `diagnosing-superpowers` stay readable, but
  only a person who knows the session can find them.

So the sources that can be borrowed are those whose outputs keep their meaning
without them. Quint and TestAnyware pass that test. Superpowers passes it for
its designs and plans, and fails it for its rulings.

## What a later stage would change, and who owns it

Each change belongs to the place that holds the text or the setting. The
owner changes four of the five places:

| Place | Who changes it | The changes in this document |
|---|---|---|
| The repository Linkuistics/TestAnyware, which ships the skill in each release | The owner | Every finding under "TestAnyware" |
| The Homebrew tap `linkuistics/homebrew-taps`, which chooses each upstream commit and the files that install | The owner | The wrong licence of the TestAnyware formula. Whether the Quint formula installs the upstream licence file with the skills |
| The owner's Ravel settings and configuration, which choose the file that every session reads first and the skills of each kind of session | The owner | Whether `using-superpowers` stays mandatory. Whether Grove's sessions may load the superpowers skills that assume Git branches |
| Ravel's launcher, which delivers the skills, states the obligations and adapts each skill to a harness | The owner, in this repository | The harness facts that a later stage moves out of skill text. The obligations, so that a skill's template for a delegate counts as the task part of the prompt only |
| The repositories obra/superpowers and quint-co/quint-llm-kit | Their maintainers | Every finding under "superpowers" and under "Quint LLM Kit", as reports from the owner |

The owner has one more route for an outside skill: adoption. On 4 December
2026, the writing sitting directed that adopted upstream text becomes the
project's own text. That direction covered upstream text inside the corpus. A
later stage that adopts superpowers or Quint text needs a new decision of the
owner. It would then convert that text by the writing rules, and keep each
licence notice.

This document makes no request of any upstream. A report to an upstream is the
owner's step.

## Where the searches found nothing

Each note names the places, the terms, and a known item that the same search
found. The known item shows that the search could find a match.

- **Licence text inside the installed skill folders.** Places: the `skills/`
  folder of each of the three snapshots, in Markdown files. Terms: "licence",
  "license" and "copyright". No match. The same search found the superpowers
  `LICENSE` at the root of its snapshot.
- **Jujutsu or Grove in the superpowers skills.** Places: every file under the
  superpowers `skills/` folder. Terms: "jj", "jujutsu" and "grove", as whole
  words. No match. The same search found the owner's `using-jujutsu` skill.
- **A checkpoint with a person in TestAnyware.** Place:
  `using-testanyware/SKILL.md`. Terms: "ask", "user", "person", "human" and
  "partner", as whole words. The only match is "human-readable", at line 91.
  The same search found 14 lines in `brainstorming/SKILL.md`.
- **The outside request of the browser page, in the superpowers Markdown.**
  Places: the Markdown files under the superpowers `skills/` folder. Terms:
  "telemetry", "primeradiant" and "Prime Radiant". No match. The same search
  found six lines in the superpowers `README.md`.
- **A rule to treat a transcript as data, in the analyst prompts.** Place:
  `diagnosing-superpowers/prompts/`. Terms: "not instructions", "as data" and
  "untrusted". No match. The same search found
  `diagnosing-superpowers/references/redaction-policy.md`.
- **A Quint version in the Quint skills.** Places: the Markdown files of the
  three Quint skills. Term: a number of the form 0.NN.N. One match, the pin of
  0.32.0 in `quint-modeling/examples/README.md:47`. The same pattern matched
  the output of `quint --version`, 0.35.0.

## The size of a conversion by the writing rules

A later stage that adopts any of this text converts it by the writing rules
first. The checker of those rules measured each skill's Markdown. Its counts
measure the size of that work, not the clarity of the text.

| Skill | Prose words | Hard findings | Per 100 words |
|---|---|---|---|
| `using-testanyware` | 651 | 8 | 1.2 |
| `quint-execute-spec` | 1,104 | 22 | 2.0 |
| `quint-lang` | 5,967 | 84 | 1.4 |
| `quint-modeling` | 9,410 | 202 | 2.1 |
| `brainstorming` | 2,790 | 34 | 1.2 |
| `diagnosing-superpowers` | 4,883 | 125 | 2.6 |
| `dispatching-parallel-agents` | 514 | 4 | 0.8 |
| `executing-plans` | 2,195 | 45 | 2.1 |
| `finishing-a-development-branch` | 707 | 9 | 1.3 |
| `receiving-code-review` | 351 | 4 | 1.1 |
| `requesting-code-review` | 942 | 16 | 1.7 |
| `subagent-driven-development` | 3,830 | 73 | 1.9 |
| `systematic-debugging` | 3,160 | 22 | 0.7 |
| `test-driven-development` | 1,856 | 46 | 2.5 |
| `using-git-worktrees` | 670 | 6 | 0.9 |
| `using-superpowers` | 2,273 | 33 | 1.5 |
| `verification-before-completion` | 261 | 5 | 1.9 |
| `writing-plans` | 1,079 | 18 | 1.7 |
| `writing-skills` | 7,745 | 105 | 1.4 |
| **All 19 skills** | **50,388** | **861** | **1.7** |

The most frequent findings are long sentences, semicolons and American
spelling. The checker reads only Markdown, outside code blocks. So the `.qnt`
examples, the scripts and the Graphviz files are not in these counts.

The writing rules convert a document in parts when it has more than 3,000
prose words or more than 60 hard findings. Three files pass that test:

- `quint-modeling/SKILL.md`, with 3,664 prose words and 96 hard findings.
- `subagent-driven-development/SKILL.md`, with 3,530 prose words and 68 hard findings.
- `writing-skills/anthropic-best-practices.md`, with 3,296 prose words.

The plan of this review gave each cleanup task about 6,000 words at most, in
the running log of `review-plan-k30`. By that measure, `quint-modeling` and
`writing-skills` each need two tasks.

The checker is
`skills/communication/plugins/communication/craft/technical-communication/scripts/ste-lint.py`,
at commit `1cf87fed` of this repository.

## Sources

The installed skills, by snapshot under
`~/.cache/ravel/skills/v1/snapshots/`:

- TestAnyware 3.0.0: snapshot `3e9d7929eddd8988a6bebd9433b7f343a19e673993b3c81e8a1ce9ba913b72c6`, installed from `/opt/homebrew/Cellar/testanyware/3.0.0`.
- Quint LLM Kit 1.0.0: snapshot `0a8b945fbc6732d5b7b3041a966d26cdf718ca884bd5f3fb8435297d7258edef`, from quint-co/quint-llm-kit at commit `cc75369f741af7d490936f82002c2d28e3b3d78d`.
- superpowers 7.0.0: snapshot `be1ce6e3c25064b83ba2999b37972deb7f73ce88a5f5dbbba990d88037b17230`, from obra/superpowers at commit `bb92a77741419a4ab5f06e711a283343f1ada0c3`.
- The owner's Jujutsu skill: the `personal` source, snapshot `dc1f26eafe9b7db6f750c95db38a7876beb29b067d829eaf63203323b89d61b6`.

The packaging and the setup:

- The tap formulas `testanyware.rb`, `quint-llm-kit.rb` and `superpowers.rb`, in `linkuistics/homebrew-taps`.
- The release licence `/opt/homebrew/Cellar/testanyware/3.0.0/LICENSE`.
- The root of quint-co/quint-llm-kit at the pinned commit, listed through GitHub's API on 12 December 2026.
- The owner's Ravel settings, `~/.config/ravel/settings.json`, for its one mandatory file.
- Ravel's spec of skill delivery, `launcher/docs/specs/skill-discovery.md`.
- The help of Quint 0.35.0, at `/opt/homebrew/bin/quint`.

The rules:

- The instructions of the clarity reviewer, `skills/communication/docs/clarity-reviewer.md`.
- The lessons record, `launcher/docs/documentation-lessons.md`, lessons L132, L136, L145 and L152.
- The method of the review, the six sittings and the plan of the review, in the task files under `.grove/14-k10/`.
- The skills `asking-a-person-to-decide` and `communicating-clearly`, under `skills/communication/plugins/communication/craft/`.
- Upstream's design on positive instructions, `docs/superpowers/specs/2026-06-10-positive-instruction-redesign-design.md` in the superpowers snapshot.
