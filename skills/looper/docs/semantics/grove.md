# grove: intended semantics

This record states what Grove's common skill, `grove`, makes an agent do,
what it forbids the agent, and what it leaves the agent free to do. The agent
is any Grove session, because the skill of every kind loads `grove` first. A
review compares each cleanup of the skill with this record. A change that
would make the record false is substantive, and the owner decides it.

The skill is too large for one cleanup, so four cleanup leaves each write one
part of this record. Each part covers a set of files of the skill.

| Part | Files | Cleanup leaf |
|---|---|---|
| The loop | `SKILL.md`, `references/bootstrap.md`, `references/driver.md` and `references/execute.md` | `spine-loop-k95` |
| The growth of the tree | `references/decompose.md`, `references/retire.md` and `references/commit.md` | `spine-growth-k96` |
| The formats | `ADR-FORMAT.md`, `BRIEF-FORMAT.md`, `CONTEXT-FORMAT.md`, `SPEC-FORMAT.md` and `TASK-FORMAT.md` | `spine-formats-k97` |
| The documents | `DOCUMENT-CONTRACT-FORMAT.md`, `FIGURE-FORMAT.md` and the other five files of `references/` | `spine-documents-k98` |

## Sources

- **The original text.** The snapshot commit `d6f362ff` on `main` holds it,
  at `looper/plugins/grove/skills/grove/`. That commit holds Grove's `main` at
  commit `a0e7825e`, the release commit of Grove v22.15.0. Commit `f8ca3a1d`
  moved the files to `skills/looper/plugins/looper/skills/grove/`, and it
  changed no byte of them.
- **Upstream.** The files of the loop part carry no provenance comment, no
  quotation of a person and no licence text. The other parts name their own
  upstream sources.
- **Changes before the cleanup.** Four conversion leaves reworded the whole
  skill by the writing rules, from `spine-loop-conversion-k112` to
  `spine-documents-conversion-k115`. They changed no rule. The running log of
  `spine-loop-conversion-k112` lists the words that it replaced.
- **Pinned wording.** The folder's conformance manifest,
  `plugins/looper/conformance/rules.tsv`, pins phrases of these files. Tests
  of the looper's Rust crates and the script
  `skills/engineering/scripts/doubt-composition.sh` pin more phrases. The
  cleanup kept each pinned phrase word for word.

## The loop part

The loop part covers the bootstrap of a session and what the driver did
before the session. It also covers the conditions that send a session to
another file, and the procedures of `references/execute.md`.

### Purpose and when the skill applies

The skill holds each rule that kinds of more than one family share. A family
is a group of kinds with one procedure, such as the five review kinds. The
skill of each kind states what that kind alone owns, and directs a load of
`grove` for the rest. A session also applies `grove` inside any Grove working
tree, and for a task tree under `.grove/` that is new, resumed or continued. The
description in the front matter says so.

`SKILL.md` is mostly a register of conditions. Each condition names a
situation and the file whose procedure answers it. `SKILL.md` does not
summarise those files. The session reads the named file when the condition
holds.

### What the agent must do

- **Load the kind's skill first, and select nothing.** The driver chose the
  leaf and its kind before the session existed. The launch prompt names one
  `grove-<kind>` skill. The session opens it before it acts.
- **Treat the mandate as authoritative.** Nothing changes the driver's pick.
  Where `grove-llm pick` or another walk of the tree disagrees, the mandate
  wins.
- **Take the stated VCS as definitive.** The session does not work out the
  VCS again, and it disregards a harness banner that disagrees.
- **Keep the seven constraints.** They are non-negotiable, and the Grove
  skills cite them by number:
  1. Artifacts, not state: no phase file, no session log, no status file.
  2. Read, don't run: a session bootstraps by reading Markdown.
  3. Suggested shape, not enforced schema: task files and briefs are
     freeform.
  4. Lazy and optional: a session creates an artifact only when it is worth
     its cost, just in time.
  5. Grove guides, it does not gate: Grove never refuses to proceed.
  6. Walk-away-able: without the skill, `.grove/` is still notes that a
     person can read.
  7. One page of rules: when the loop does not fit a page, cut it until it
     does.
- **Bootstrap.** The session resolves the mandated handle into the current
  path of its task file, with `grove-llm resolve <handle>`. Then it reads the
  glossary, the decision records that the briefs cite, the brief chain from
  the root to the leaf and the task file. It reads nothing else by default.
- **Walk the brief chain with `grove-llm brief-chain <resolved-path>`,** and
  read the paths that it returns. They run from the root `_BRIEF.md` to the
  node file of the leaf's own directory.
- **Stop on a stale launch.** A handle that resolves to nothing, or to a leaf
  that is done or abandoned, is a stale or hand-edited launch. The session
  says which of the two cases it got, and it stops. It does not redo the
  work.
- **Stop on a malformed tree.** When a tree command reports malformed names
  or levels, the session reports the refusal verbatim. It stops without an
  exit signal: it runs neither ending command of the launch prompt. The
  operator repairs the tree.
- **Follow the conditions of `SKILL.md`.** Each line sends the session to one
  file: `references/execute.md`, `references/decompose.md`,
  `references/retire.md`, `references/commit.md`, `references/driver.md` or
  `references/bootstrap.md`. Further lines send it to `references/grove.md`
  and to the format documents. The other parts of this record cover those
  files.
- **Retire the leaf when the work is done, and before the commit.** Then
  commit it. The session leaves the discovery of a finished grove to the
  driver.
- **Use the project's Taskfile for repeatable work.** The session checks for
  a Taskfile in every project. When none exists, it suggests a
  repository-root `Taskfile.yml`. When one exists, it uses and extends it,
  from real needs only. It checks a new or changed task before relying on it.
  A step that needs judgement stays explicit. A task may call an LLM step,
  but it does not claim that the judgement is deterministic. The project's
  settled choice stands, and the session does not repeat the suggestion.
- **Use the owner's documented environment.** On the owner's Mac, the
  `machine-environment` skill decides the tools and the machine
  configuration before a setup or development command. Elsewhere, the
  environment contract of the repository and the machine's owner applies. The
  task rules of `execute.md` bind when that skill is absent.
- **Keep delegated work visible.** The session announces the purpose of each
  background, delegated or spawned task, shows its progress where the harness
  can, and reports its outcome. External one-shot work uses `grove run` with a
  kind that the owner's policy routes. The terminal stays with the parent. A
  child does not inherit the terminal, the multiplexer connection or the
  authority to end the parent's session. Without a view, the session keeps
  inline progress and a log, and it does not detach silently.
- **Classify each review before choosing its route.** This applies when the
  driver launched the session with a mandate, and the session adopted it by
  running the bootstrap. Ordinary checks stay in the session, with bounded
  subagents where useful and no quota. Work that needs a different model is
  a separate Grove task of a suitable kind. An adversarial review is a
  separate `review-<producer>` leaf, cut at a reviewable boundary. Its body
  holds the doubt and the contract, and no conclusion of the producer.
- **Leave the escalated route to Grove.** Once a review leaf exists, Grove
  launches the command that the owner's policy selects for it.
- **Prove a claim about the whole repository with controls.** The session
  checks that the output resembles the request, not only the exit status. A
  positive control and a cross-tree control turn a clean result into
  evidence, and each control must be seen to fail first. The session
  enumerates every candidate and then classifies it, rather than sweeping a
  list of patterns. The sweep covers the whole claim, including files in no
  tree and the summaries of a section that a finding names. The session states a
  structural fact instead of a count of a string. Before removing a false
  clause, it checks whether the clause beside it depends on it.
- **Measure a frozen subject.** The session finishes every edit, then
  measures. It digests each input before and after the run and names those
  files. One output has one writer. A launcher's return does not show that a
  background job finished. The session checks a re-run item by item, not by
  its totals.
- **Record each decision when it settles,** in the task file's running log.
  The session never reconstructs its decisions at the end, in a summary file
  or a commit message.
- **Hand a question back with its trade-off.** The question names the
  trade-off, recommends an answer and gives the evidence.
- **Keep the leaf live while required input is unanswered.** The session asks
  the question. It does the work that does not depend on the answer. When
  only the answer remains, it states the pending decision and finishes its
  turn, in the same interactive session. It runs no ending command while it
  waits. When the answer comes, it records the decision and completes the
  work, then retires, commits and ends as usual. An explicit request from the
  human to stop goes through the launch contract's stop procedure.
- **Apply the exchange rules** in a `requirements` or `design` session. They
  bind each question that the session hands to the human:
  <!-- tc: depart synonym-rotation because "confirming" is the word of the rule that this item records, and "check" names another act in this record -->
  - Before a trade-off that depends on a term or a domain fact, the question
    defines it or asks about it. The exception is a term that the exchange
    already explained, or that the human showed they know. The human shows
    it by stating it, by reasoning with it correctly, or by confirming it as
    the exchange stated it. The evidence can come from the exchange or from
    the human's own writing that the session read.
  - Using, quoting or asking about a term is not that evidence. A doubt that
    the human voices about a meaning outweighs any earlier explanation or
    evidence.
  - The question states the problem and its cost before any option.
  - An agreement point is a spec or a decision that meets the bar of an ADR.
    There the session asks the human to restate the decision in their own
    words. It records the restatement beside the human's answer.
  - A view drawn for the exchange meets `FIGURE-FORMAT.md`. The prose follows
    the points of the house style wherever their form occurs.
  - The prose follows the teaching rules, with the human as the reader.
  - The session keeps a name that the human used for an entity, even when
    the human has not shown that they know what it names. Where the project
    uses that name for another entity, the question says which one it means.
  - A question reasons with plain names. An identifier, code or file name,
    the human's own included, follows the plain statement of what it names.
    It appears only as a pointer, where the human needs to find the thing.
  - Where a name or a notation is itself the decision, the candidates follow
    the plain statement of what they express.
  - The rules reach every part that the human decides from. That is the
    message, the question's header, each option's label and description, and
    the text of any view drawn for it.
- **Apply the teaching rules** in `draft`, `copy-edit` and the exchange of a
  `requirements` or `design` session. Each rule binds within the stage's
  charter, and a rule marked for one editorial stage binds that stage alone.
  The mark does not remove the rule from an exchange. `draft` writes what the
  text teaches. `copy-edit` repairs how the sentences carry that teaching,
  and it sends missing teaching back to `draft`. The rules are these:
  - Teach the subject model and the reader's task before the notation,
    identifiers or codes that express them.
  - Before an abstract label, establish who acts, on what, with what
    consequence, and whose viewpoint a relative term takes. After any
    passage, the reader can say who acts, what they do and what follows. A
    synonym for an abstract noun does not close that gap.
  - Explain the referents, relationships, conditions and consequences that
    this reader cannot infer, in an example as in running text. Each
    sentence adds meaning that the reader needs, and none narrates what the
    reader already read. The need sets the length, and a length limit yields
    to it. Removing narration never compresses an unfamiliar concept back
    into jargon.
  - Teach a distinction or a choice by setting the cases side by side,
    stating the principle that separates them and naming where the
    comparison breaks. An analogy states its basis and where it fails.
  - Text read together uses one name for one entity. A use that collides
    with a declared term risk is flagged.
  - `draft` alone: establish the domain before comparing alternatives. Keep
    the subject, producer and consumer roles apart. Keep what the problem
    requires apart from what the design chose, with its costs and
    alternatives. A list of examples implies no property that the list does
    not establish.
  - `draft` alone: every normative statement traces to its rule, and a
    rejected form names the rule that rejects it. An ambiguity in the
    subject is recorded, not resolved in silence. Added teaching keeps the
    normative force and the exact restrictions.
  - `draft` alone: invent no observation. An expected observation is
    checkable by inspection, and no output appears that no tool produced.
  - `copy-edit` alone: headings and openings name the subject, its operation
    and its conditions positively. Every exact prohibition and rejection
    condition stays recoverable from its rule.
- **Communicate with the human in connected, explanatory prose.** The reply
  opens with the outcome or the question. It explains what the session tried
  and what it means, and it introduces each technical term in plain words.
  Detail goes to a linked technical section. Before a decision, the reply
  explains what accepting the recommendation means. The
  `technical-communication` skill, when it is on, governs the words. Without
  the skill, this section binds as it stands.

### What the skill forbids

- The session does not pick a leaf or select a kind.
- It does not scaffold `.grove/`. The driver creates the root brief and the
  first requirements leaf.
- It does not repair a malformed tree by hand, or go around a refusal through
  another command.
- It does not substitute an in-session adversarial reviewer for a review
  leaf, or call adversarial work a routine check.
- It does not switch a helper's model to go around the owner's policy.
- It does not duplicate a scheduled review with another reviewer.
- It does not credit a clean search without controls that it saw fail.
- It does not adjust an instrument while it measures.
- It does not reconstruct a session's decisions at its end.
- It does not end the session while it only waits for an answer.

### What the skill leaves the agent free to do

- Any kind may stop and ask a human, whatever its mark. Grove marks a kind
  HITL or AFK, and the mark predicts, it does not permit.
- The session may read more than the bootstrap's list when the work needs
  it.
- It may use bounded subagents for routine checks, with no quota.
- It suggests a session name with `/rename` once, and then continues.

### What the driver does, as `references/driver.md` states it

The driver is the `grove` program. The session does not act on most of this
file. It reads the file when the way that the driver launched the session
matters.

- The pick is the first live leaf of a depth-first pre-order walk. The walk
  skips node files, terminal leaves and foreign files, and it passes over the
  `finish` leaf while other work is live. The first character of a foreign
  file's name is neither a digit nor an underscore. Another name that breaks
  the grammar is malformed, and it stops the walk.
- The driver runs the installed `ravel` for every session. The owner's policy
  in Ravel returns the command. Nothing else routes a session, and the policy
  runs only at a launch. A kind that the policy does not route refuses at its
  launch, and the leaf stays live.
- Grove never creates or edits the policy.
- The loop holds no state, so a restart is a continuation. A leaf whose
  session crashed stays live and runs again.
- The two ending commands of the launch prompt end the session. Ravel ends
  and reaps the process group, and returns the result. An interruption of the
  driver comes first. Then `grove-force-stop` stops the loop, even after a
  teardown. Otherwise a teardown finishes the loop, and only a successful
  `grove-continue` launches the next session. Every other outcome stops the
  loop with the leaf live.
- Sessions that Grove 22.1.0 launched keep their `harness-dispatch exit`
  command.
- Grove performs no migration. The driver refuses a malformed tree.

### Readings that the cleanup settled

- **"Only when" in the rule on a substantial redesign.** The pinned sentence
  says that a substantial redesign "needs a producer step and a new
  adversarial review only when independent challenge is warranted again".
  The cleanup reads "only when" as a limit on the new review alone, and a
  sentence after it now says so. The skill's own `integrate-review.md` and
  the skill `doubt-driven-development` state the same reading.
- **"Without sending an exit signal".** The cleanup reads it as "without
  either ending command of the launch prompt", so the force-stop command is
  also excluded. The earlier text named no ending command.

### Where the rule move draws its boundary

The design `core-rules-move-k94`, with its decision record
`docs/adr/skills-are-layered-by-subject.md`, moves four rules out of Grove's
core. The application `looper-changes-k101` moves them. Until then, these
files hold them.

- **Moves to the skill for talking with a person:** the section "Human-facing
  communication" of `SKILL.md`, with its citation of
  `technical-communication`. The general part of "Handing a question back to
  a human" moves too: the three parts of a handback. So does the section "The
  exchange in a requirements or design session". After the move, the common
  skill directs a load of that skill for every session.
- **Moves to the skill for documents:** the section "Teaching the reader".
- **Stays in `execute.md`:** the handoff that keeps a blocked leaf live while
  required input is unanswered.
- **Stays for the sitting:** the reusable development tasks, the rules for
  claims about the repository, the rules for measurements, and the general
  part of "Visible delegated work". The sitting asks the owner whether a
  further layer receives them.
- **Stays as conditions:** each register line of `SKILL.md` that names a
  moved file. After the move, each directs a load of the receiving skill.

### Names that changed

The cleanup replaced these words with more explicit words, by the owner's
rule on explicit words. Each pair names the same thing.

| Original name | Name now | Where |
|---|---|---|
| "the shared spine" | "the common skill: the skill of every kind loads it first" | `SKILL.md`, the opening |
| "hierarchical, self-extending workstreams" | "the common skill of every Grove session" | `SKILL.md`, the title |
| "The spine — seven constraints" | "The seven constraints" | `SKILL.md`, a heading |
| "The HITL mark predicts, it does not permit" | "Whether a kind runs with a human is a prediction, not a permission" | `SKILL.md` |
| "which lane this working tree is on" | "which version control system this working tree uses" | `SKILL.md` |
| "nothing modulates" | "nothing changes" | `SKILL.md` and `driver.md` |
| "a terminal leaf" | "a leaf that is already done or abandoned" | A condition of `SKILL.md` |
| "a repo-wide claim" | "a claim about the whole repository" | A condition of `SKILL.md` |
| "Read nothing else by reflex" | "Read nothing else by default" | `SKILL.md`, the bootstrap |
| "an exit signal" | "either ending command of the launch prompt" | `bootstrap.md` |
| "tree verb" | "tree command" | `bootstrap.md` and `driver.md` |
| "grilling" | "the full interview of a requirements session" | `driver.md` |
| "TTY", "PTY wrapper" and "daemon" | "the real terminal", "no program wraps the terminal" and "no background service" | `driver.md` |
| "dotdir" | "has a leading dot" | `execute.md` |
| "sibling class" | "related class of cases" | `execute.md` |
| "roll-up" | "summary" | `execute.md` |
| "as `vocabulary-before-trade-off` defines both" | "as the first rule of this list defines both" | `execute.md`, the exchange |

The cleanup also added plain explanations where each file first uses a Grove
name. In `SKILL.md` these are a grove, a leaf, a node, a kind, live and
retired leaves, the driver, the mandate and its handle. They also include a
family, a teardown, an artifact, a craft skill, an agreement point and a
document contract. In `driver.md` the cleanup explained the walk, the
policy, the reap and the session epoch. In `execute.md` it explained these
names:

- a Taskfile, the supervisor and its completion authority
- the predicate, "doubt", the producer and the integration session
- the research pair, the combiner, clean and dirty results, a digest and a
  charter

It kept "leaf", "node", "kind", "grove", "retire" and "handle", the names
that Grove's programs use in their commands. It kept the names of the seven
constraints, because the other Grove skills cite them, and "Read, don't run"
keeps its contraction for that reason.

The other parts of the skill still say "spine" until their cleanups. The
description in the front matter says "spine" too. A proposal replaces it.

### Pinned wording

Every phrase that a row of `rules.tsv` pins in these files is unchanged. So
is each phrase that a Rust test or `doubt-composition.sh` pins. The rows of
`SKILL.md` that pin no phrase carry only the assertion of the loaded path.
Each register line keeps its file pointer, because the runner builds the
loaded path from those pointers.

## The growth of the tree

`spine-growth-k96` writes this part.

## The formats

`spine-formats-k97` writes this part.

## The documents

`spine-documents-k98` writes this part.
