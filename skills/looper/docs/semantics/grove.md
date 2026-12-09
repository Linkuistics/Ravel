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
| The formats | `ADR-FORMAT.md`, `brief-format.md`, `CONTEXT-FORMAT.md`, `SPEC-FORMAT.md` and `task-format.md` | `spine-formats-k97` |
| The documents | `DOCUMENT-CONTRACT-FORMAT.md`, `FIGURE-FORMAT.md`, `references/house-style.md`, `references/documentation-toolchain.md`, `references/grove.md`, `references/review.md` and `references/integrate-review.md` | `spine-documents-k98` |

## Sources

- **The original text.** The snapshot commit `d6f362ff` on `main` holds it,
  at `looper/plugins/grove/skills/grove/`. That commit holds Grove's `main` at
  commit `a0e7825e`, the release commit of Grove v22.15.0. Commit `f8ca3a1d`
  moved the files to `skills/looper/plugins/looper/skills/grove/`, and it
  changed no byte of them. At the snapshot, `task-format.md` and
  `brief-format.md` were `TASK-FORMAT.md` and `BRIEF-FORMAT.md`. They took
  lower-case names by the record `project-data-has-one-naming-grammar`.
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
  `skills/engineering/scripts/doubt-composition.sh` pin more phrases, and
  `skills/scripts/conformance.test.sh` pins fragments that must each stay on
  one line. Each pinned phrase still matches. The manifest's matcher ignores
  case, markup and whitespace. The phrases that Rust tests pin keep their case
  and their markup. Each part's section "Pinned wording" gives its evidence.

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
  2. Read, don't run: a session bootstraps by reading Markdown. The
     read-only commands `grove-llm resolve` and `grove-llm brief-chain`,
     which find those files, count as reading.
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
  says which of the two cases it got, in a visible reply to the human. Then
  it ends the session with the launch prompt's force-stop command, and it
  changes nothing in the tree. It does not redo the work.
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
- **Use the owner's documented environment.** When the owner's
  `machine-environment` skill is installed, the session uses it before a
  setup or development command. It chooses the tools and says who owns the
  machine's configuration. Its personal paths apply when the documented
  local setup is present. Elsewhere, the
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
  session crashed before it retired the leaf stays live and runs again. A
  crash after the retirement and before the commit leaves the leaf retired
  but not committed, and the loop does not select it again.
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

The growth part covers `references/decompose.md`, `references/retire.md` and
`references/commit.md`. They tell a session how to grow the task tree, how to
mark finished and abandoned work, and how to commit a task.

### Purpose and when each file applies

A session reads `decompose.md` when new work surfaces, or when its leaf
proves bigger than its brief. It also reads it when work needs a review, two
surveys or repeated passes. It reads `retire.md` when its work is done, when a node has no live
leaf left, and when a leaf's place is in doubt. It reads `commit.md` after the
retirement. The register lines of `SKILL.md` name each condition.

Two passages of `decompose.md` adapt `mattpocock/skills` at commit
`d574778f`, under the MIT licence. They are the exception for wide refactors,
from `to-tickets`, and the work that cannot yet be shaped, from `wayfinder`.
Each keeps its provenance comment, and `LICENSES/mattpocock-skills.LICENSE`
holds the notice. `retire.md` and `commit.md` adapt no upstream.

### What the agent must do: growing the tree

- **Connect new work to acceptance first.** Before the session grows the tree,
  it names the acceptance step that the work completes or directly unblocks.
  It also names the present obstacle and the finite handoff that lets the
  dependent task go on. Preparation, readers, maps and research count only by
  that connection. More task files, wording or reviews are no evidence of
  progress.
- **Continue inline while the work fits.** Work that serves the leaf's goal
  and fits one focused session stays in the leaf. Work that needs another
  session becomes a precise leaf once it passes the scope test. When the item
  proves bigger, the session splits it, finishes the first useful slice and
  leaves the remainder live.
- **Grow lazily, with an explicit kind.** The session grows the tree just in
  time, at a real seam, never speculatively. It uses `grove-llm leaf-add`, and
  `leaf-insert` when work must come ahead of live leaves. Both need `--kind`.
- **Keep the scope.** A possible improvement goes to a later grove or to the
  backlog, and it adds no obligation. Only explicit human confirmation changes
  a grove's scope. Until then, the original acceptance and the live remainder
  stand. The session never drops an obligation quietly, and it never calls
  unproved work done.
- **Attempt acceptance when handoffs repeat unchanged.** The session compares
  the work and the evidence across handoffs, not names, counts or depth. When
  the evidence does not advance, it stops delegating, keeps the task live and
  attempts acceptance within its kind's remit. A producer or an integration
  repairs inline. A review kind only inspects and reports.
  - When a real prerequisite blocks the attempt, the session records the
    blocker, its evidence and the work that removes it, and leaves the task
    live. Only that unblock, with its finite handoff, justifies a further
    split.
  - When no unblock can go on without a human or an external action, the
    session uses the human-input handoff of `execute.md`. It does not run the
    `grove-continue` ending command while it waits.
  - This rule answers stalled acceptance. It sets no number limit on slices.
- **Choose the placement before the depth.** There are three placements:
  1. Inline work in the current leaf, with bounded subagents where the policy
     permits them.
  2. Sibling leaves under the existing node, when the work needs separate
     sessions but shares the node's purpose and context.
  3. A child node, only when several leaves share a distinct subgoal, a joint
     completion condition and new context. The session states all three in
     the node's brief before `leaf-decompose`. Size alone is no reason for
     depth.
- **Split flat with the current leaf as the first slice.** The session adds
  the remaining siblings with explicit kinds, and it updates their goals and
  done criteria together. Each original requirement keeps an owner. Aggregate
  acceptance stays in the parent brief. The first slice retires only against
  its narrowed criteria. The session never marks unfinished aggregate work
  complete to get a flatter shape.
- **Explain the placement in a sentence,** in the planning artifact or the
  task. A new brief adds context. It does not copy inherited requirements, and
  it keeps moved requirements binding.
- **Treat the set of kinds as open.** A kind is any token of lowercase ASCII
  letters, digits and single dashes, and it names the `grove-<kind>` skill.
  Grove's code holds no list of kinds. The table in `task-format.md` describes
  the methodology's kinds, and it does not decide which exist. A mistyped kind
  is caught when its leaf launches.
- **Read `--help` for what a verb does.** Every grow verb changes the working
  tree only, and the task's commit includes the change. `task-format.md` and
  `brief-format.md` state what a leaf and a brief must hold.
- **Cut vertical slices.** A good child leaf cuts a narrow, complete path
  through everything its goal touches. Someone can check it without waiting
  for a sibling. This test stands beside "fits one session".
- **Sequence a wide refactor as expand, migrate, contract.** One leaf adds the
  new form beside the old one. One leaf per batch migrates callers, with CI
  passing. A last leaf removes the old form.
- **Apply the fog-or-ticket test to dim future work within scope.** A question
  that the session can phrase precisely now gets a leaf, even when it is
  blocked. A question too dim to phrase stays an "On the horizon" note in the
  nearest brief, until a later session sharpens it. No third option exists.
- **Check the tree against the root brief when structure grows or closes.**
  That is a decomposition, the first step of a review chain, a node's close
  or a series' next pass, and no other session. The check compares the live
  tree under the node and the output being planned with the root brief's
  `Goal` and `Done when`, not with the parent brief alone. The signals are
  work off the goal and polish before use, as the file defines them. On a
  signal, the session finishes and commits its own leaf. Then it hands the
  human a framed trade-off: continue, narrow, or freeze scope and proceed. It
  names the leaves, depths or cycles and the root text that they fail to
  trace to. A session with no human present stops without `grove-continue`.
  The check writes nothing when nothing trips.
- **Commission prior-art research as its own leaf,** cut ahead of the leaf
  that needs it. That holds when the design depends on lessons that the
  codebase cannot show. Its brief names the downstream questions leaf by leaf, names the
  audience by subject and asks for output around those questions. The search
  is biased toward post-mortems, with the obvious candidate as the fallback
  to beat. Bounded lookups stay inline.

### What the agent must do: composed shapes

- **Cut a review chain for a load-bearing artifact,** `X`, `review-X`,
  `integrate-review-X`, as flat siblings. Size and vendor preference are not
  the test. The session first classifies the review by `execute.md`. Another
  round needs a concrete change or new evidence. The rule does not skip a
  declared series step or override a series' cap.
- **Cut a vendor pair only for a question that pays for two corpora.** One
  survey is the default.
- **Build a chain lazily.** Each step is a `leaf-add`, cut as the last act of
  the step before. A producer cuts the review once its artifact exists and an
  adversarial read is necessary. A review cuts the integration only for
  findings above the threshold of `integrate-review.md`. A review that finds
  nothing creates nothing.
- **Build a pair eagerly, in one call.** One `leaf-add` takes the three kinds
  in order. Three calls, or `research-a` cutting `research-b`, are the
  failure.
- **Write the new leaf's body in the creating session.** The template is bare
  on purpose.
- **Give an integration's body the review's handle, never its findings.** The
  integration reads the findings from the review's commit, so it can reject
  one.
- **Name a step's kind after the producer that actually ran.**
- **Give each step of a composed shape the producer's bare stem as its
  slug.** A specific step is named by its handle or key.
- **Leave provider diversity to the owner's policy.** Grove records and
  compares nothing about how a producer ran. The finishing session names its
  provider evidence on the review, by `retire.md`.
- **Build a pass series one pass at a time.** A series is a node whose
  children are passes. Its brief declares four things before the first pass:
  the step sequence, a checkable exit condition, a cap and the consequence at
  the cap. No name marks a series, a pass or a step.
  - The series node and pass 1 arrive together by `leaf-decompose`. Pass 1
    gets the first kind of the sequence. With a sequence of more than one
    kind, the session that picks pass 1 decomposes it into the pass node.
    The first step is the child of that call, and later steps go beside it.
  - The last step of each pass cuts the next pass as a leaf under the series
    node, unless a live later sibling already holds it. The session that
    picks that leaf decomposes it, and the body becomes the pass's brief.
  - A pass with a one-kind sequence stays a leaf.
  - The last act of each step cuts the next step, never conditionally.
  - Passes and steps take the series' bare stem.
  - A defect that an earlier step of this pass owns gets a correction run.
    That is new leaves for the steps that run again, under the pass node. A pass is
    a repetition that the series declared. A correction run is one that the
    finding session decided.
  - A pass's last step checks the exit condition. When it holds, the step
    cuts nothing, and the series node closes like any node.
  - At the cap, the session cuts no next pass. It records what happened in
    the series brief and says so, then finishes its own step as usual. A
    satisfied exit takes precedence over the cap.
- **Place an integration where `pick` reaches it next.** A review re-derives
  from the producer's stable handle, so `leaf-add` serves it anywhere. An
  integration consumes findings anchored to lines, so a gap corrupts it. In
  the review's own directory, the target is the first sibling entry after the
  review whose subtree still holds live work, leaf or node. Terminal entries
  and the `finish` leaf do not block. A later sibling node blocks as one
  entry, and the node is the target. When nothing blocks, `leaf-add` serves.
  A session that departs from this owns the drift.

### What the agent must do: retiring and committing

- **Retire the finished leaf before the commit,** with `grove-llm leaf-retire
  <leaf-path>`, without asking. The command adds `DONE` after the position,
  and it changes no body, sibling or ancestor.
- **Cut any review before retiring,** with its `**Reviews:**` line. The cut is
  the last act of the work. Retirement, provider evidence and the commit
  follow it.
- **Name provider evidence on each producer that the session finishes.** That
  is its own leaf and each node that its cascade closes. The session takes
  the review that it cut and each live review that names the producer. It
  searches for the whole handle and ignores terminal reviews. It settles one
  Creator line under `**Reviews:**`:
  - A current Ravel launch with `GROVE_PROVIDER_EVIDENCE` copies its receipt
    byte for byte, after the checks of the receipt's fields and size. The
    caller's opt-in provenance wrapper writes the receipt. It records the
    owner's policy selection, not the backend that ran the work. In a
    task session, taskId names the mandated leaf. A closed node receives the
    child's receipt.
  - Invalid evidence stops for repair before the retirement commit.
  - Only an original installed-v22-driver launch writes `run <run-id>`.
  - Otherwise the session removes any Creator line and writes nothing.
  - Evidence comes only from the session's own environment.
- **Leave the discovery of a finished grove to the driver.** The retirement
  of the last live leaf is ordinary. It never promotes, removes `.grove/` or
  tears down.
- **Prune only on explicit human confirmation,** with `grove-llm leaf-prune
  <path>`. Given a node, the command marks each live leaf below it. When the
  human abandons a reviewed path, the session prunes each live step. The
  durable reason goes to the decision records when it clears their bar, and
  otherwise the mark and the commit message suffice.
- **Pick the verb for a doubted leaf by the true sentence.** "Not now, but
  still ours" is a reorder. "Not ours at all" is a GitHub issue, and an
  existing leaf is pruned only on the human's confirmation. "Considered and
  rejected" is a prune.
- **Close a node in four steps,** without asking the human:
  1. Check the node's `Done when` against what its subtree delivered.
  2. When the check fails and the gap has a name, `leaf-add` the work, after
     the acceptance connection and the stalled-handoff rule. The node then
     stays open, and the close of that node stops without step 4.
  3. When the gap has no name, escalate: stop and say so.
  4. When the check passes, finish the close. Promote what is still relevant
     upward, and name provider evidence on the node's reviews. Name the
     node's handle in the commit message.
- **Reconcile the decision records at retirement,** by `ADR-FORMAT.md`.
- **Recurse the close silently** up the ancestors, until a node still has a
  live leaf or the walk reaches the root.
- **Commit one task as one focused commit.** It holds the artifact, the grow
  verbs' writes, the `DONE` rename and what the cascade promoted or added.
  Retirement comes first, because the message names each closed node. A
  change that another skill needs first, such as a conversion, gets its own
  commit before it.
- **Seal the jj change.** The session runs `jj new` after `jj describe`, once
  the rename has landed, or `jj commit -m` for both. Sealing is the last act.
- **Name the work item and each closed node by its handle** in the commit
  message, never by its position.

### What the growth part forbids

- The session does not grow the tree speculatively, or because an
  improvement is possible.
- It does not drop an obligation, call unproved work done or mark
  unfinished aggregate work complete.
- It does not add depth for size alone, or a chain of remaining-work nodes.
- It does not prune, freeze or reorder on a signal of the purpose check, and
  it does not stop on a hunch.
- It does not cut a step of a pair in a separate call, or a pair step lazily.
- It does not put a review's findings into an integration's body.
- It does not skip a declared series step on judgement, or mark a series, a
  pass or a step in a name.
- It does not prune on its own, or treat a filed issue as confirmation.
- It does not give a doubted leaf a fourth status, such as `blocked`.
- It does not mark a node or a brief done.
- It does not copy evidence from another task, history or a store, invent a
  provider or write the owner's `declared` form.
- It does not run `jj new` before the rename and the other writes land.
- It does not prefix the commit subject with the kind.

### What the growth part leaves the agent free to do

- Bounded subagents for helper work, where the execution policy permits them.
- An escalation at a node's close, which is always legitimate.
- A reorder by hand.
- A departure from the placement of an integration. The departing session
  owns the drift.
- `leaf-retire` without asking.

### Readings that the cleanup settled

- **The first pass of a series.** The text said that a later pass decomposes
  when picked, and not what pass 1 does. The cleanup says that pass 1
  decomposes in the same way, with the first step as its child. The spec
  `looper/docs/specs/pass-series.md` shows pass 1 as an ordinary node, whose
  node file is the body that pass 1 was cut with.
- **A prune after a filed issue.** The triage line said "prune that leaf once
  the issue is filed". The pruning section forbids an agent to prune on its
  own. The cleanup reads the triage line under that rule, and the text now
  asks the human. The filed issue is no confirmation.
- **"Retire writes everything".** `commit.md` now separates the retirement
  procedure from the command `leaf-retire`, which writes one filename.
- **"Grove holds no list of kinds".** The heading stays. The text now says
  that Grove's code holds no list, and that the table of `task-format.md`
  describes kinds without deciding which exist. The loop part settled the
  same reading for `SKILL.md`.

The stop for invalid provider evidence names no repair actor, and no state for
the retirement rename. A proposal states both, and the text is unchanged.

### Where the rule move draws its boundary

The map of `core-rules-move-k94`, in the node brief, moves no row whose owner
is one of these three files. Two things still touch them at
`looper-changes-k101`:

- **Rows that the map gives to `decompose.md`.** After the move,
  `decompose.md` holds Grove's half of two rows of the documents skill. A leaf
  body or a node brief declares a document contract by path. A reader
  checkpoint is cut as a `requirements` leaf after the document's `proof`.
- **Pointers to moved files.** `retire.md` points to `ADR-FORMAT.md`, to "the
  ADR set" and to the glossary, whose rules move to the process skills. The
  map does not name these pointers. The application decides how each one
  directs a load. The reconciliation at retirement is the row
  `reconcile-records-at-retire`, and it stays in `retire.md`.

### Names that changed

| Original name | Name now | Where |
|---|---|---|
| "Externalise work" | "Give work its own leaf" | `decompose.md` |
| "the continuation signal" and "the completion signal" | "the `grove-continue` ending command" | `decompose.md` |
| "AFK session" | "a session that runs with no human present" | `decompose.md` and `retire.md` |
| "a rabbit hole" | "work off the goal" | `decompose.md` |
| "the perfect becoming the enemy of the good" | "polish before use" | `decompose.md` |
| "grilling" | "the full interview of a requirements session" | `decompose.md` |
| "the charter of a new node" | "the brief of a new node" | `decompose.md` |
| "CI green" | "the project's automated checks (CI) pass" | `decompose.md` |
| "the binary" | "the compiled program" | `decompose.md` |
| "an orchestration boundary" | "the chain gives the review its own sessions" | `decompose.md` |
| "the one node species or the one leaf species" | "an ordinary node or an ordinary leaf" | `decompose.md` |
| "the driver's `finish` sentinel" | "the driver's `finish` leaf" | `decompose.md` |
| "Which hop a gap costs" | "Where to place the next step of a review chain" | `decompose.md`, a heading |
| "Why there is no exception to check" | "Why the placement rule has no exception" | `decompose.md`, a heading |
| "Harvesting a done leaf" | "Retiring a finished leaf" | `retire.md`, a heading |
| "Pruning an abandoned one" | "Pruning an abandoned leaf" | `retire.md`, a heading |
| "the finish trigger" | "the driver launches the `finish` session when no live leaf is left" | `retire.md` |
| "(pruning)" | "the commit message of the prune" | `retire.md` |
| "no lane to determine" | "no version control system to choose" | `commit.md` |
| "Retire-then-Commit" | "retirement before the commit" | `commit.md` |

Each file now opens with what it covers, and it explains the Grove names
that it uses. They include a leaf, a node, a brief, a kind and the driver. In
`decompose.md` they also include the pick, a producer and acceptance. In
`commit.md` they include a handle, a grow verb and the close cascade.

Three explanations state the existing concept with its whole scope. The pick
passes over the `finish` leaf while other work is live, as `driver.md` and
the selection code state. A producer is the leaf or node that a review
reviews, as `retire.md` states. The receipt comes from the caller's
provenance wrapper, as `looper/docs/grove-provider-evidence.md` states.

`retire.md` also
explains provider evidence, a prune, a review chain and terminal reviews.
`decompose.md` explains fog and a ticket, a load-bearing artifact, a corpus,
a triage and the decision records. `commit.md` explains jj, `@` and the
teardown.

The cleanup kept "fog-or-ticket test", because `brief-format.md` cites it by
name. It kept "cross-leaf grammar", "vertical slice", "load-bearing" and
"Diversity is the policy's", because tests or rows pin them. It kept
"task-tree-scheme §5", a section of Grove's design, and added a plain
sentence beside it.

### Pinned wording

Every phrase that a row of `rules.tsv` pins in these files is unchanged. So
is each phrase that a Rust test pins. A scan took every quoted literal from
the repository's code, scripts and data. It compared case and whitespace
loosely, and it reports no phrase that the three files lost.

## The formats

The format part covers `task-format.md`, `brief-format.md`,
`CONTEXT-FORMAT.md`, `ADR-FORMAT.md` and `SPEC-FORMAT.md`. They state the
shape of a leaf, of a node and its brief, of the glossary, of a decision
record and of a spec. They also state when a session writes each of the last
three.

### Purpose and when each file applies

A session reads `task-format.md` and `brief-format.md` when it cuts, names,
reads or writes a leaf or a node. `references/decompose.md` and
`references/retire.md` send it there. It reads `CONTEXT-FORMAT.md` when a term
is resolved or used loosely. It reads `ADR-FORMAT.md` when it considers a
decision record, changes one or adopts a research finding. It reads
`SPEC-FORMAT.md` when an increment may be an agreement point, or when it
writes or changes a spec. The register lines of `SKILL.md` name the last
three conditions.

Three files adapt upstream text, and each keeps its provenance comment:

- `brief-format.md` adapts "Durability over precision" from
  `mattpocock/skills` at commit `d574778f`, `triage/AGENT-BRIEF.md`.
- `CONTEXT-FORMAT.md` adapts `mattpocock/skills` at commit `b8be62ff`. One
  rule comes from `teach/GLOSSARY-FORMAT.md` at `d574778f`. The section
  "Keeping the language sharp" and the rule "It is a glossary and nothing
  else" come from `domain-modeling/SKILL.md` at `d574778f`, through Grove's
  `grilling.md`. That file is now `interview.md` in the requirements pack.
- `SPEC-FORMAT.md` adapts the language of requirements and scenarios from
  OpenSpec, `Fission-AI/OpenSpec`.

All three upstreams are under the MIT licence. `LICENSES/mattpocock-skills.LICENSE`
and `LICENSES/openspec.LICENSE` hold the notices. `task-format.md` and
`ADR-FORMAT.md` adapt no upstream.

### What the agent must do: leaves and nodes

- **Name a leaf by the grammar.** The name is
  `NN-[DONE-|ABANDONED-]<session-kind>--<slug>-k<key>.md`, with five parsed
  fields. The position has at least two digits and no extra leading zero, and
  it orders the walk of `pick`. The outcome infix is absent while the leaf is
  live. The kind is a token for which a skill ships. The slug names the
  artifact, not the leaf's role. The key is a positive decimal with no leading
  zero, assigned once and never reused.
- **Use the slug and the key as the handle.** `resolve` finds it. The next key
  is allocated above the highest key in the tree. A leaf's title comes from
  its filename.
- **Treat the relationships between leaves as convention.** The shared stem,
  the order of the steps and the lines `**Reviews:**` and `**Integrates:**`
  are written by hand. Grove's code parses none of them. A convention may add
  what Grove does not parse, and it must not duplicate a parsed field.
- **Separate kind and slug with the first `--`.** A malformed task-shaped
  name stops the tree operations, which name the path and the canonical form.
  A foreign file that is not a task stays ignored.
- **Treat the set of kinds as the methodology's.** Grove's programs hold no
  list and no count. A kind is any token of lowercase ASCII letters, digits
  and single dashes, with no `--`. A kind exists if and only if its
  `grove-<kind>` skill exists. Grove itself spells only `requirements`, for a
  new root, and `finish`, for the teardown leaf.
- **Read the kind table as it states.** Five producers each have a review
  step and an integration step. The research pair has a combine step. The
  four editorial stages take neither step. `finish` belongs to the driver. A
  `—` means that the kind takes no step of that column. The last column names
  the shipping pack, and the page states no count.
- **Treat the two research kinds as two kinds.** The tree always records two
  separate surveys. Whether they draw on two corpora depends on the owner's
  policy.
- **Treat the editorial stages as mandatory producers.** Each stage repairs
  within its own charter, so no review pair follows it. All four run. They
  share the family skill `editorial-family`.
- **Keep `finish` for the driver.** The grow verbs refuse to create one.
  Retire, prune and decompose refuse it. `leaf-insert` may target it only to
  put work before teardown.
- **Shape a task body as a guide suggests.** The sections are Goal, Context,
  Done when and Notes. A session that keeps decisions adds `## Decisions
  (running log)`. The first line is the position-free handle
  `# <slug>-k<key>`. A decomposed leaf's header gains ` — brief`.
- **Keep the routing out of the body.** The body carries no kind, harness or
  model that routes its own session. A review or an integration adds one hand-written declaration line.
  A review also carries at most one `**Creator:**` line under `**Reviews:**`.
  That line is the only record of a past session in any body. Its forms are
  `recorded <receipt>`, the owner's `declared <provider>`, and the legacy
  `run <run-id>` of an original installed-v22 driver session.
- **Give each node one node file.** The root's is `.grove/_BRIEF.md`. A
  positioned node is `NN-k<key>/` with `_<slug>.md`. The node's title comes
  from the filename, and its handle is `<slug>-k<key>`. `BRIEF` is reserved.
  Missing, competing or misplaced node files make a level malformed, and the
  tree commands refuse the whole tree read.
- **Write the brief in the session that creates the node.** That is a
  `planning` session or a leaf that decomposed itself. A brief is never
  marked done. A node is done when no live leaf remains below it. Its close
  promotes what is still live in the brief, by `references/retire.md`.
- **Write durable content in a brief.** It states behavioural contracts and
  named types, not paths of code files or line numbers. Its pointers name
  decision records, specs, glossary terms and test seams.
- **Shape a brief as a guide suggests.** The sections are Goal, Done when,
  Decomposition, Pointers, Series, On the horizon and Notes, each optional.
- **Record dim future work as an "On the horizon" note.** A question that
  cannot yet be stated precisely stays there. Once it is precise, the session
  adds it as a leaf with `--kind` and removes the note.
- **Declare a pass series before its first pass.** The brief states the step
  sequence, a checkable exit condition, a numeric cap and the consequence at
  the cap. That consequence is always that the series stops and the session
  says so. The exit condition is a fact about the subject, never a trend in
  what the passes find. The cap bounds the series, not the work.
- **At the cap, write the entry and say so.** The session writes in the
  series brief which pass reached the cap and what was unfinished. It says
  so in its commit message too. It cuts no next pass, and it finishes its own
  step in the ordinary way.
- **Write only what is new in a child brief.** A session reads the whole
  brief chain, and pointers accumulate down it.

### What the agent must do: glossary, decision records and specs

- **Write each term into `CONTEXT.md` when it is resolved,** never in a batch
  at the end of the session.
- **Challenge each word as it is used.** The session challenges a term that
  conflicts with the glossary. It proposes a precise canonical term for a
  fuzzy one. It checks a stated behaviour against the code, and it states a
  contradiction.
- **Follow the glossary's rules.** Choose one word and list the aliases to
  avoid. Flag a term with more than one meaning under "Flagged ambiguities".
  Keep each definition to one or two sentences, about what the term is. Hold
  only terms, never implementation, design or notes. Use glossary terms in
  definitions, and prefer them everywhere. Show relationships with the term
  names in bold, and state the cardinality where it is obvious. Include only
  terms of the project's domain. Group the terms when natural groups appear. Write an
  example dialogue.
- **Choose one or several glossaries by the repository.** One root
  `CONTEXT.md` is the common case. Several contexts need a root
  `CONTEXT-MAP.md`. Without either file, the session creates `CONTEXT.md` at
  the first resolved term. When the context of a topic is unclear, it asks.
- **Write a decision record only when all three conditions hold.** The
  decision is hard to reverse, surprising without context, and the result of
  a real trade-off. Otherwise the decision lands in the code, the spec or the
  commit.
- **Keep a record minimal.** It holds a slug title, the decision, the
  trade-off and the rejected alternative with its reason. It has no status,
  date or number.
- **Place records in `docs/adr/<slug>.md`.** The slug is the identity. The
  directory appears with the first record. In a repository with several
  contexts, the set splits only when the contexts are peers with their own
  subtrees. Otherwise it stays flat, and `CONTEXT-MAP.md` names each record's
  owning context.
- **Rework the set of records in place.** The session edits, merges, splits or
  removes records, so the set stays the fewest records that explain the
  current design. It never appends a superseding record. It reconciles every
  citation of a merged or removed record.
- **Bridge an adopted research finding both ways.** The survey names the
  records where its findings landed, and each record cites the survey.
- **Write a spec only at a genuine agreement point,** in a `design` task. Most
  increments write none, and their design goes in the node's brief.
- **Keep the set of specs current.** The session edits, merges, splits or
  removes specs in place, with no date or number and no superseding spec. A
  text that no session of an unrelated future grove needs is a brief, not a
  spec. A spec cites the decision records of its area and never restates
  them.
- **Shape a spec as a guide suggests.** The sections are Problem, Solution,
  Decisions, Test seams and Out of scope. User stories and a section of
  requirements with scenarios are optional.
- **Synthesise a spec from the requirements leaf.** The spec uses that leaf's
  running log and its understanding of the code. It asks no question again.
- **Write behaviour, not procedure.** A spec holds interfaces, types and
  contracts, with no file paths, line numbers or code. A prototype's snippet
  may stay only when it encodes a decision more precisely than prose can. It
  sits inline in that decision, trimmed to the part that holds the decision,
  and it says that it came from a prototype.
- **Use the project's language.** The spec uses the glossary's words and
  respects the area's decision records.
- **Agree the test seams with the human before the spec.** The session
  prefers existing seams, puts a new seam as high as it can and uses as few
  as it can. Those rules bind without `codebase-design`. An increment with
  tested code and no spec records its seams in the node's brief.

### What the format part forbids

- No body field routes a session, and no body carries a past session's record
  apart from the `**Creator:**` line.
- No convention duplicates a parsed field of a name.
- No grow verb creates `finish`, and no retire, prune or decompose takes it.
- No brief is marked done, and no node file is missing, doubled or
  misplaced.
- No brief states code paths or line numbers.
- A series exit is never a trend in what the passes find.
- No term waits for the end of a session.
- The glossary holds no implementation, design, notes or general programming
  concepts.
- No decision record is written when one of the three conditions fails. No
  record carries a status, date or number. No record supersedes another.
- No spec is dated, numbered or superseded. No spec restates a decision
  record, asks the requirements questions again, or holds paths, line numbers
  or working code.

### What the format part leaves the agent free to do

- Any section of a task body, a brief or a spec can be missing, reordered or
  renamed. A section appears only when it is worth its cost.
- `leaf-insert` can put ordinary work before `finish`.
- A flat set of decision records in a repository with several contexts, when
  a split cannot give a clean partition or the set is small.
- A prototype's snippet inline in a spec, when it encodes a decision more
  precisely than prose can.
- User stories and a section of requirements in a spec.

### Readings that the cleanup settled

The observations of the reviews `spine-loop-k166` and `spine-growth-k168`
raised each of these points.

- **"On the horizon".** The template said that a horizon note is "a question
  you can already state precisely, not one you can already answer". The same
  template calls the work "too dim to leaf yet", and it says "Once precise,
  `leaf-add` it". `decompose.md` gives a precise question a leaf at once. The
  middle clause stated the fog-or-ticket test backwards. The cleanup reads the
  template by the test, and the note is a question that cannot yet be stated
  precisely.
- **The session at the cap.** The brief format said "stop and say so" and
  "before it stops". `decompose.md` says that the session finishes its own
  step, and that the series stops, not the session. The cleanup reads "stop"
  as the stop of the series.
- **File paths in a brief.** The rule on durable content forbids file paths,
  and the template of pointers names `docs/adr/<slug>.md`. The upstream rule
  concerns code that moves. The cleanup reads the ban as a ban on paths of
  code files and line numbers. A pointer to a decision record, a spec or the
  glossary stays.
- **Two independent corpora.** `task-format.md` called "two independent
  corpora" a fact in the tree. `decompose.md` leaves diversity to the owner's
  policy. The cleanup reads the fact as two separate survey kinds. Whether
  they draw on two corpora depends on the policy.
- **"Unique to this context".** The glossary's rule asked whether a term is
  unique to this context or a general programming concept. Its own examples,
  Invoice and Customer, are terms of a domain that other projects share. The
  cleanup reads the test as domain against general programming.
- **The scope of `task-format.md`.** It called itself the leaf's grammar "and
  nothing else", and it also states conventions. The cleanup says that the
  file states both, and that each part says which it is.
- **Pointers to a "Retire" heading.** `brief-format.md` pointed twice to
  `SKILL.md`, "Retire", which has no such heading. The cleanup points to
  `references/retire.md`, "Closing a node: the four steps".
- **"flat-lazy-review".** `brief-format.md` said "see flat-lazy-review". That
  name occurs only in Grove's code comments, and no document of that name
  exists. The cleanup keeps the pointer to `task-format.md` alone.

### Where the rule move draws its boundary

The design `core-rules-move-k94` and the decision records
`docs/adr/skills-are-layered-by-subject.md` and
`docs/adr/project-data-has-one-naming-grammar.md` settle this boundary. The
application `looper-changes-k101` applies it. Until then, these files hold
every rule above.

- **Stay in the common skill:** `task-format.md` and `brief-format.md`. They
  take the names `task-format.md` and `brief-format.md`.
- **Move to the skill for decision records:** `ADR-FORMAT.md`. The rows
  `adr-minimal-template`, `adr-placement-and-slug-identity`,
  `adr-split-is-conditional-on-repo-shape` and `research-to-adr-bridge` move
  their trigger. The rows `adr-when-to-write` and
  `adr-set-is-minimum-coherent` keep their trigger in `SKILL.md`. Their
  reasons that name the brief chain and the constraints become general words.
  The citation of `decision-records` moves with the file.
- **Move to the skill for specs:** `SPEC-FORMAT.md`, with the three rules on
  test seams and the citation of `codebase-design`. Five rows move their
  trigger. "An unrelated future grove" becomes an unrelated future task.
  Grove keeps three halves in `references/grove.md`. The first is the flow
  line from requirements to execution. The second is the design and the seams
  that no spec records, which go in the node's brief. The third is the
  running log of the requirements leaf as the source of a spec. `spec-at-an-agreement-point` and
  `spec-set-is-current-state` keep their trigger in `SKILL.md`.
- **Move to the skill for the glossary:** `CONTEXT-FORMAT.md`. Four rows move
  their trigger. `glossary-is-the-forcing-function` keeps its trigger in
  `SKILL.md`.
- **Stay in `brief-format.md`:** the node brief that holds a text which is
  not a spec, by the membership test of specs.

### Names that changed

| Original name | Name now | Where |
|---|---|---|
| "the leaf's grammar: what constrains bytes on disk, and nothing else" | "the format of a leaf", with the parts that programs read and the conventions apart | `task-format.md`, the opening |
| "the `pick` walk" | "the walk of `grove-llm pick`, which finds the next live leaf" | `task-format.md` |
| "no step of that species" | "no step of that column" | `task-format.md` |
| "root scaffolding" and "the teardown sentinel" | "the scaffolding of a new grove's root" and "the leaf of the teardown at the end of a grove" | `task-format.md` |
| "the driver's own sentinel" | "the leaf that the driver reserves" | `task-format.md` |
| "the spine" | "this common skill, `grove`" | `task-format.md` |
| "The kind's HITL/AFK mark" | "Whether a kind runs with a human present or alone" | `task-format.md` |
| "the routing kind" | "the kind" | `task-format.md` |
| "the charter" of a node | "a brief" | `brief-format.md` |
| "A vendor pair" | "The research pair" | `brief-format.md` |
| "Nothing composes leaves into a node any more" | "No node exists only because its steps serve one artifact", with the placement test and the three composition shapes | `brief-format.md` |
| "The close in the Retire cascade" | "A node's close", with a pointer to `references/retire.md` | `brief-format.md` |
| "`leaf-decompose` inherits the parent's kind" | "`leaf-decompose` gives the new node's first leaf the kind of the leaf that it decomposed, unless `--kind` names another" | `brief-format.md` |
| "Briefs inherit" | "Each brief adds only what is new at its level" | `brief-format.md`, a heading |
| "Record a term inline, never batched" | "Record a term at once, never at the end of the session" | `CONTEXT-FORMAT.md`, a heading |
| "the forcing function against that drift" | "defends against that drift" | `CONTEXT-FORMAT.md` |
| "The skill infers" | "The session works out" | `CONTEXT-FORMAT.md` |
| "ADR placement — a grove note" | "ADR-FORMAT — when and where to record a decision" | `ADR-FORMAT.md`, the title |
| "what keeps the set honest" | "what keeps the set current" | `ADR-FORMAT.md` |
| "Retiring research into the set" | "Bringing a research finding into the set" | `ADR-FORMAT.md`, a heading |
| "the VCS" | "the version control system" | `ADR-FORMAT.md` and `SPEC-FORMAT.md` |
| "grill → spec, review & agree → decompose → execute" | a numbered list of the four kinds of session | `SPEC-FORMAT.md` |
| "grilling" and "a grilling move" | "the full interview" and "a question of the interview" | `SPEC-FORMAT.md` |
| "the `requirements` leaf upstream" | "the `requirements` leaf before the `design` leaf" | `SPEC-FORMAT.md` |
| "the gloss" | "the short explanation" | `SPEC-FORMAT.md` |

The cleanup removed two passages of design history that the agent does not
act on. One told why the columns of the kind table have possessive headings.
The other named "the removed step suffix". The test for a convention stays.

Each file now opens with what it covers, and it explains the Grove names that
it uses first. They include a leaf, a node, the driver, a composed shape, a
stem, a pack, a family, provider evidence and the brief chain. They also
include process scaffolding, promotion, a canonical term, a context, an ADR,
a grove and a seam. Each cited constraint now carries its name.

The cleanup kept "node species", "fog-or-ticket test" and "canonical term",
because rows or tests pin them. Each has a plain explanation beside it. It
kept "task-tree-scheme §5", with a sentence that names Grove's architecture
document. The provenance comment of `CONTEXT-FORMAT.md` now says that
`grilling.md` is `interview.md`.

### Pinned wording

Every phrase that a row of `rules.tsv` pins in these files still matches. The
manifest's matcher ignores case, markup and whitespace, so a pinned phrase
can differ in case when it moves inside a sentence. Each phrase that a Rust test
pins is unchanged, with its case and its markup. A scan
took every quoted literal from the repository's code, scripts and data. It
compared case and whitespace loosely, and it reports no phrase that the five
files lost. The kind table keeps its four columns, which a test reads.

## The documents

The documents part covers seven files. `DOCUMENT-CONTRACT-FORMAT.md` states
what a document promises its reader, and `FIGURE-FORMAT.md` states what a
figure promises. `references/house-style.md` is the default rules for the
words of a document set. `references/documentation-toolchain.md` holds dated
facts about formats, renderers and viewers. `references/grove.md` says where
durable results go, what holds when a grove changes Grove, and what binds
without a cited craft skill. `references/review.md` and
`references/integrate-review.md` are the family files of the five review
kinds and the five integration kinds.

### Purpose and when each file applies

A session reads `DOCUMENT-CONTRACT-FORMAT.md` when it writes or reads a
document contract. The authors are `requirements`, `design` and `planning`
sessions. The four editorial stages, `draft`, `copy-edit`, `art` and `proof`,
read the parts that their own skills name. A session reads
`references/house-style.md` when a set takes the house style, or when the walk
of prose contracts reaches it. It reads `references/documentation-toolchain.md`
when it chooses or checks a format, a renderer or a viewing route.

`art`, `proof`, `requirements` and `design` read `FIGURE-FORMAT.md`. `art`
reads it for each figure that it draws or keeps, and `proof` when it checks
figures. A `design` session reads it for its views. A `requirements` or
`design` session reads it for a view that it draws in an exchange with the
human.

A session reads `references/grove.md` when it decides where a durable artifact
belongs, and when a rule cites a craft skill. Its middle section applies when
the grove's subject is Grove. A member of a family reads its family file
because its own skill names that file: each `review-*` kind reads
`references/review.md`, and each `integrate-review-*` kind reads
`references/integrate-review.md`.

Two files adapt upstream text, and each keeps its provenance comment:

- `FIGURE-FORMAT.md` adapts the levels of the C4 model by Simon Brown,
  <https://c4model.com>, under CC BY 4.0. `LICENSES/c4-model.LICENSE` holds
  the notice.
- `references/house-style.md` adapts several points of Google's developer
  documentation style guide, <https://developers.google.com/style>, as
  checked on 2026-09-30, under CC BY 4.0.
  `LICENSES/google-developer-documentation-style-guide.LICENSE` holds the
  notice. The cleanup changed "restated" to "adapted" in the comment.

The other five files adapt no upstream. `references/documentation-toolchain.md`
quotes two short phrases of its sources: "There is no such thing as
GitHub-flavored AsciiDoc" and "still very incomplete".

### What the agent must do: document contracts

- **Treat the contract as the record of the decisions that the text serves.**
  It names the reader, the structure, the prose rules and the format. An
  author writes it before the first editorial stage runs. No stage invents a fact
  that the contract omits.
- **Declare the contract by path from the leaf body or the node brief.** A
  part may be its own file, shared across a document set. A set is the
  documents that share a format and prose rules. The structure brief belongs
  to one document. The prose contract and the format part usually belong to
  the set. A reader checkpoint can belong to either.
- **Leave the substantive structure decisions to the human.** The authoring
  session records the human's own words and the locations that the human
  identifies, not a paraphrase. It may propose a plan, ask and show the
  consequences of each option. It chooses no reader, section plan, emphasis
  or exclusion for the human.
- **State the reader outcome in the structure brief.** The outcome is what the
  reader can find, understand and do. A readability score, a grade level or a
  length limit is not an outcome, and it gates nothing.
- **Give the structure brief its fields.** They are the expertise per domain
  and representation, with what needs no teaching. They are also the intended
  domain, apart from what motivated the document. The section plan comes in
  conceptual order, model before notation, with the purpose of each page.
  The entry routes, the emphasis and exclusions, and the term risks follow.
  A coverage inventory comes from the subject itself, when the document
  claims coverage. The examples policy and the figure needs are stated as the
  reader's questions and levels, never as counts.
- **Give the prose contract its fields.** It names its base and its
  exceptions, its keyword convention, its term list, its code typography and
  its example labels. It states how a reader tells normative text from an
  aid. A layout convention, when the contract states one, governs the
  headings, lists and tables that a stage adds.
- **Resolve each point of prose by the walk.** A set with no prose contract
  takes the house style. A contract names one base or none, and none means
  the house style. The walk goes from the set's contract, follows each base
  and ends at the house style. The first contract on the walk that states a
  point governs it. A style guide on the walk has the house style as its
  base. Where the guide settles a point otherwise than the house style, the
  guide governs the whole point. Each other point comes from the house
  style.
- **End the walk at a break, and record the break once.** The walk cannot
  follow a path that names no file, resolved from the file that names it. It
  also cannot follow a file that it has already met, the set's own contract
  included. Then the
  house style governs each point still open. The session records the break
  once in its running log, and the break blocks no stage.
- **Read a style guide for what it states itself.** The walk does not follow
  the guides that it defers to. A guide that the session cannot consult is
  still the base. The session applies what it can establish of the guide,
  and it records what it could not check.
- **Choose the format per document set, with the human.** The session weighs
  reader tasks, publishing targets, source readability, accessibility,
  cross-reference checking, reuse, generation and tool cost. Before a choice
  in the format part turns on a dated capability fact, it rechecks the fact
  and cites it with its date.
- **Name the media and the environments in the format part.** The part names
  the admitted figure media and renderers with pinned versions, any
  generation step, and the viewing environments that readers use.
- **Cut a reader checkpoint as a `requirements` leaf after `proof`.** The
  session that cuts the document's leaf cuts it, one leaf for each declared
  checkpoint. The editorial stages still arrive one at a time, each cut by the
  stage before it. The checkpoint runs outside the four stages, and it creates no
  kind. The `requirements` skill holds its procedure, and it reaches that
  procedure only in such a leaf. No stage result is read as reader
  understanding.
- **Apply the default of an absent part, and continue.** The table gives the
  defaults. No coverage inventory means no coverage claim. No term risks,
  examples policy or figure needs means that each stage applies its own
  rules. No prose contract means the house style. No format part means the
  set's existing format. A set with no document yet takes the format of the
  repository's other documentation, else Markdown. Figures are in the page's
  own bytes only, and the raw file is the viewing environment. No reader
  checkpoint means that none is
  scheduled. An absent part blocks no stage.
- **Treat a stage's required field as that stage's precondition.** A stage's
  own skill can require fields of the structure brief. That requirement is
  not a default of this file.

### What the agent must do: figures

- **Keep notation, model and renderer apart.** The notation gives symbols
  their meaning, the model is the subject, and the renderer draws.
- **Choose the view by the reader's question and level.** The levels are
  model, structure, sequence, state, timing, grammar or a concrete snippet.
  Before a renderer choice turns on a dated capability fact, the session
  rechecks the fact and cites it with its date.
- **Run from context to detail through only the levels that add value.** C4
  serves where the subject is a software system or an ecosystem, and other
  views serve below it. A page links back to an overview where that orients
  the reader, and it does not repeat the overview on every page.
- **Make the figure state its scope and its entry.** The title states the
  figure's type and scope, and the figure says what it omits. It has an
  identifiable reading entry. Labels sit on the elements that they name. Each
  one-way arrow carries a specific verb, on the arrow or through a line style
  that the key names.
- **Make each convention identifiable.** Each symbol, colour, line style or
  abbreviation that the figure chooses is identifiable on or beside it. The
  declared reader decides whether the figure teaches the notation itself.
  Colour never carries meaning alone.
- **Keep one visual vocabulary per set.** A set keeps one symbol and colour
  per concept, the prose's names and one legend convention. It adds a diagram
  kind only when the question changes, and no decoration without meaning.
- **Make the information reachable in text.** Prose, an equivalent textual
  form such as the grammar, and a text alternative reach it. They do not
  narrate notation that a fluent reader reads.
- **Place a figure where its question is asked.** A semantic relationship sits
  with its explanation. A lookup view sits at its lookup destination, with
  links from elsewhere.
- **Check a figure against its formal source.** A figure drawn from a grammar,
  a schema or a model is checked against it. What the notation cannot show is
  stated beside the figure, with links to the rules.
- **Commit a tool-rendered figure with its source.** The editable source and
  the tool-generated SVG go in together, with the tool version, the layout
  settings and the regeneration command recorded. A repeatable recipe checks
  regeneration. Drift after a tool upgrade is regenerated and reviewed. A
  figure in the page's own bytes is its own source, and a contract that admits
  only the page's own bytes never fires this rule.
- **Keep three results apart.** Agreement of source and SVG, inspection in the
  declared environment and reader understanding are separate results. None
  stands in for another.
- **Sketch simply in a live exchange.** A `requirements` or `design` exchange
  sketches in the simplest dialect that answers the question. The content
  rules bind the sketch, and the delivery rule binds once someone commits it.
  A session that keeps an agreed exchange view commits its SVG export under
  that rule. A sketch that nobody commits keeps its live rendering.

### What the agent must do: the house style and the dated facts

- **Apply the house style's points as a closed list.** The house style follows
  Google's guide on the points that it names and on no others. A Google rule
  that the list does not name, such as US spelling, does not reach a set. A
  set that wants the whole guide names it as its base.
- **Apply each point of sentences and words.** The first word of a task
  heading is a bare infinitive. A complete sentence introduces a procedure, or nothing
  does when the heading says what it does. The register is plain written
  prose in a conversational tone, with no slang, idiom or joke. No length
  target applies. A procedure step puts what the reader needs first before
  the action, and the result after it. The step's first sentence states its
  action in the imperative mood, and running text is indicative. Neither
  rule of mood applies to a normative sentence. A demonstrative takes a noun where its
  referent could be unclear. The voice is active where the actor matters.
  Headings, list items and paragraph openings put their information first.
- **Apply the points on keywords, terms, code and examples.** A set that uses
  capitalised keywords states once that they carry their BCP 14 meaning, and
  that only the capitalised forms do. Lowercase "should" stays out of
  normative sentences. The term list is the
  glossary with the term risks, and a glossary term is linked at its first
  use on each page. Code font marks identifiers, commands, file names, paths
  and literal values. A code block is fenced, and tagged with its language
  when it has one. The first words of an example
  label are "Complete example" or "Fragment", and a fragment's label says what it
  omits.
- **Avoid stock phrasing.** The text has no filler opener or closer, no
  signpost that repeats its heading and no closing restatement. It has no
  hedge without a condition, no inflated word and no reflexive list of three.
- **Apply the layout points.** The headings of the section plan stand. A
  further heading level needs at least two subsections. A paragraph carries
  one idea. Parallel items form a list, and items compared on the same
  attributes form a table. Bold marks only a run-in label or a term at its
  definition. In a reference or definition document, an aid beside normative
  text is set apart and labelled. In Markdown it is a blockquote that opens
  with its label, each line carries `>`, and a blank line closes it. The aid
  is not normative, and a restatement links to its rule.
- **Under Google's guide, let Google govern code.** When a set names Google's
  guide as its base, every point applies except **Code**. Google indents
  Markdown code blocks by four spaces, so its version governs that point.
- **Treat the toolchain file as facts, not rules.** It holds dated facts, with
  their sources and a few example recipes. It states no rule and no
  recommendation. Each fact was checked on 2026-09-30 unless it says
  otherwise. Before a choice turns on a fact, the session rechecks it and
  cites it with its date.

### What the agent must do: durable records, Grove itself and craft skills

- **Put each durable result into one of the three durable artifacts.** They
  are the glossary in `CONTEXT.md`, the decision records in `docs/adr/` and
  the specs in `docs/specs/`. They outlive the grove, by constraint 6, and any
  reader can use them without the skill or `.grove/`. The task tree is the
  only short-lived artifact: the finish cycle removes `.grove/`, briefs
  included. A finding, a decision, a term or an agreed design goes into a
  durable artifact while the grove still runs.
- **Keep briefs and glossaries apart.** A context divides the domain and has
  its own glossary. A node divides the process and carries a brief, not a
  glossary.
- **Follow each durable set's format file.** `CONTEXT-FORMAT.md`,
  `ADR-FORMAT.md` and `SPEC-FORMAT.md` hold the rules of their sets.
- **Check work on Grove by reading the files and the tests.** A skill and
  Grove's programs have separate lifetimes. An edited skill reaches a session
  at its next launch only when the owner's Ravel settings name the checkout,
  and otherwise through a release. An edited program reaches no session until
  someone rebuilds and installs it. Nothing reports a difference between
  them, so the session notices it. The session does not expect the next
  session in the same loop to behave differently.
- **Know what binds without each cited craft skill.** Grove ships none of
  them, and an installation can omit any. Without `decision-records`,
  `ADR-FORMAT.md` binds. Without `codebase-design`, the seam rules of
  `SPEC-FORMAT.md` bind. Without `using-jujutsu`, `references/commit.md`
  binds. Without `technical-communication`, the section "Human-facing
  communication" of `SKILL.md` binds. Without `machine-environment`,
  `references/execute.md` binds. Without `decomposition-design`, Grove's own
  design artifact requirements and the search of `grove-planning` bind.
  Absence changes how well a session writes, never what it writes.

### What the agent must do: reviews and integrations

- **Review by inspection alone.** A review kind normally runs alone, and like
  any kind it may stop and ask a human. It makes a fresh-context adversarial
  read of one artifact, which a leaf or a node produced. It inspects the producer's
  committed changes, the source, the requirements or specifications, and the
  recorded verification evidence. Its output is findings only.
- **Look for what each kind's read seeks.** `review-requirements` seeks
  missing, unfalsifiable or solution-bearing requirements. `review-design`
  checks the requirements, the minimum coherent set of decision records, and
  the height and count of the seams. `review-planning` checks vertical
  slices that land with their checks passing, and gaps. `review-prototype`
  checks that the prototype probes its question, and treats polish as a
  defect. `review-impl` checks correctness, security, tests and conventions.
- **Judge findings by the integration's threshold.** The review separates
  optional improvements from work that meets the threshold. It does not use
  polish to widen the producer's scope. It records adverse evidence and
  necessary safety findings, even when they prevent completion.
- **Use `codebase-design` for design findings when it is available.** It
  serves `review-design` findings about interfaces, state or test seams. The
  review still produces findings only.
- **Triage each finding in an integration.** An integration kind normally runs
  alone, and like any kind it may stop and ask a human. The session verifies each
  finding, and it does not agree for show. It classifies it as a contract
  stated unclearly, a real issue, a real trade-off, or noise raised for want
  of context. It repairs the contract, repairs the artifact or accepts the
  trade-off visibly, by the class.
- **Change only what the kind may change.** `integrate-review-impl` edits code
  freely. `integrate-review-design` reworks the decision records.
  `integrate-review-planning` reshapes the tree. `integrate-review-prototype`
  decides what the prototype taught, and normally discards it.
  `integrate-review-requirements` edits the requirements, and it is the kind
  most likely to ask the human.
- **Apply the threshold.** A finding earns repair or further work when it
  blocks agreed acceptance or identifies a material risk. The session names
  the failing condition or risk, and it verifies it against the source. The
  threshold applies to unclear contracts too.
- **Keep optional work optional.** Polish, wording preferences and
  hypothetical hardening are no obligations. Useful improvements go to a later
  grove or a backlog. Safety work, adverse evidence and declared series
  obligations still bind. The scope and stalled-acceptance rules of
  `references/decompose.md` apply before any new task.
- **Read the findings from the review's commit.** A restatement in the body is
  a pointer. A finding that the session can neither reproduce nor derive is
  noise.
- **Send a substantial redesign to a new chain.** A real finding that needs
  the artifact rethought, and that meets the threshold, becomes a new producer
  review chain beside the leaf under integration. The rule of
  `references/decompose.md` decides when another review round is justified.

### What the documents part forbids

- No stage invents a fact that the document contract omits.
- The authoring session decides no substantive structure for the human, and
  it records no paraphrase in place of the human's words.
- No readability score, grade level or length limit is a reader outcome or a
  gate.
- No absent part and no recorded break of the walk blocks a stage.
- The walk follows no guide that a style guide defers to.
- No stage result counts as reader understanding, and a reader checkpoint
  creates no kind.
- Colour never carries meaning alone, and a set adds no decoration without
  meaning.
- No result among source agreement, inspection and reader understanding stands
  in for another.
- No Google rule outside the house style's list reaches a set. Lowercase
  "should" stays out of normative sentences.
- The toolchain file states no rule and no recommendation.
- No session checks work on Grove by expecting the next session in the same
  loop to behave differently.
- A review runs no test, build, lint or format command. It edits no production
  or test code, and it does not redo the implementation.
- No integration agrees with a finding for show. Polish, preferences and
  hypothetical hardening do not become obligations. A review's length or a
  new label does not justify another handoff. An integration does not repair
  a finding that needs a substantial redesign.

### What the documents part leaves the agent free to do

- A contract part may be its own file, shared across a set.
- The authoring session may propose a plan, ask questions and show the
  consequences of each option.
- A prose contract may name one base, or none.
- The session applies what it can establish of a guide that it cannot
  consult.
- A figure teaches its notation as the declared reader needs.
- A line style that the key names may carry a verb that many arrows share.
- A sketch in a live exchange may use a simpler dialect than the document's
  figures. A sketch that nobody commits needs no SVG.
- A set may name Google's whole guide, or another guide, as its base.
- An integration may reject a finding as noise. Optional improvements may go
  to a later grove or a backlog.

### Readings that the cleanup settled

The observations of the reviews `spine-loop-k166`, `spine-growth-k168` and
`spine-formats-k170` raised each of these points. In each case a file of the
skill, the design `looper/docs/specs/documentation-guidance.md` or one of its
decision records supports one reading.

- **The four artifacts of `references/grove.md`.** "A grove's output lands in
  four artifacts" read as an exhaustive list of destinations. The skill also
  produces code, documents and tests. The section concerns where a result
  belongs that outlives the task tree. The cleanup bounds the list to what the
  grove learns and decides, beside the work that it delivers.
- **The request for a local read in VS Code.** The toolchain file says that it
  states no rule, and its last item for VS Code was an instruction. The design
  places that item beside the facts as an example recipe from its evidence.
  The binding rule is in the reader checkpoint's procedure: confirm that
  figures load, and give the reader the steps that make them load. The
  cleanup states the item as a recipe that follows from the facts. The file's
  opening now says that it holds a few example recipes. The review
  `spine-documents-k172` found that the cleanup's recipe promised images in
  every VS Code viewer and dropped the instruction. No source withdraws that
  instruction from other local reads. So the integration
  `spine-documents-k173` restored it. The recipe now tells the requester to
  name the step that opens the folder. It also says that the step serves the
  built-in preview, not the New Markdown Editor in Restricted Mode. So the
  requester checks that the figures load.
- **The precedence of prose contracts.** The paragraph needed rereading. The
  rule stays word for word. A labelled example now follows it, with one point
  for each outcome of the walk and one broken path. Each outcome comes from
  the house style's section "Beneath Google's guide".
- **C4 and "below it".** The provenance comment named the four levels, and a
  rendered view hides it. The cleanup explains the levels in the text. The
  design's evidence X-03 puts C4 at the top and other views below it. The
  evidence AR-03 says that the views below C4, such as sequence and state
  views, serve contracts and behaviour. So "below" places those views after
  C4 in the run from context to detail. It does not put them below the code
  level. The integration `spine-documents-k173` replaced the cleanup's "the
  detail below those levels" with "sit below C4 and show contracts and
  behaviour".
- **The three textual forms of a figure.** The rule lists prose, an equivalent
  textual form and a text alternative, and a reader could not tell which must
  exist together. The design's evidence AR-06 says that the prose carries
  every fact, not only the alt text. The cleanup says that the prose carries
  each fact and the text alternative describes the figure. The textual form
  exists where the subject has one.
- **The time of a reader checkpoint.** "After proof" could mean a later time
  or a later place. The decision record
  `a-reader-checkpoint-is-a-requirements-leaf` says that the session that cuts
  the document's leaf also cuts the checkpoint leaf, placed after `proof`. The
  cleanup says both. The record does not make that session cut the editorial
  stages. The `editorial-family` skill creates `draft` first, and each stage
  cuts the next stage as its last act. The cleanup had said that the session
  cuts every stage's leaf. The integration `spine-documents-k173` removed
  that claim, by the review `spine-documents-k172`.
- **An absent structure brief.** The opening promised a default for each
  absent part, and the table gives none for the structure brief. The last
  paragraph sends required fields to the stage's precondition. `draft`
  requires the reader, the section plan and the emphasis, and the design
  makes the other fields optional. The cleanup bounds the promise to the
  table, and it names `draft`'s stop as an example.
- **An inline diagram.** A diagram language in a fence could be read as the
  page's own bytes. The decision record
  `a-rendered-figure-ships-with-its-source` names Mermaid as a tool-rendered
  notation. It limits the page's own bytes to a table, a list figure and a
  drawing in a text fence. It rejects reliance on a host's rendering. The
  cleanup states those categories.
- **"No reflexive list of three".** A reader could not tell the banned list
  from a useful list of three. The cleanup explains the difference: three
  phrases that repeat one idea for rhythm, against three items that each add a
  fact.

One observation needed the owner, and it was a proposal: the default format
of a set that has no existing format. The owner approved it in
`looper-decisions-k100`, and `looper-changes-k101` applied it.

### Where the rule move draws its boundary

The design `core-rules-move-k94` and the decision record
`docs/adr/skills-are-layered-by-subject.md` settle this boundary, and the node
brief maps each row. The application `looper-changes-k101` applies it. Until
then, these files hold every rule above.

- **Moves to the skill for documents:** `references/house-style.md`, whole.
  Its 15 rows move their trigger to the documents skill's contract file.
  Grove's examples and the name "Grove's default prose contract" become
  neutral.
- **Moves to the skill for documents:** `DOCUMENT-CONTRACT-FORMAT.md`, with an
  unchanged load predicate. The words for the stages become words for the
  editorial work. "Its running log" becomes the place where the work records
  its decisions. Two Grove operations stay in `references/decompose.md`. One is
  the leaf body or node brief that declares a contract. The other is the cut
  of a `requirements` leaf after `proof` for a reader checkpoint.
- **Moves to the skill for documents:** `references/documentation-toolchain.md`,
  whole.
- **Moves to the skill for figures:** `FIGURE-FORMAT.md`, with an unchanged
  load predicate. Its scope sentence names no kind. `grove-art`, `grove-proof`,
  `grove-design` and `grove-requirements` load the figures skill. In
  `sketch-clauses`, "a live requirements or design exchange" becomes a live
  exchange that settles requirements or a design.
- **Stays in `references/grove.md`:** `durable-artifact-set`, without the
  table of record locations, which goes to the process skills. Grove keeps the
  task tree's short life and the rule that a durable result lands in a
  durable record. It loads the process skills there.
  `build-boundary-is-the-binary` stays.
- **Stays in `references/grove.md`, smaller:** `plugin-prerequisite`. The
  entries for `technical-communication`, `codebase-design` and
  `decision-records` leave the list with their rules. Each citation that moves
  leaves the registry of `plugin_fallback.rs`.
- **Stay in Grove's core:** `references/review.md` and
  `references/integrate-review.md`. The node brief's map moves none of their
  rows.

### Names that changed

| Original name | Name now | Where |
|---|---|---|
| "the stage charters' own rules apply unchanged" | "each stage applies the rules of its own skill unchanged" | `DOCUMENT-CONTRACT-FORMAT.md`, the table of absent parts |
| "mints no kind" | "creates no new kind of session" | `DOCUMENT-CONTRACT-FORMAT.md` |
| "A part that the contract omits takes its default" | a part or field that the table lists takes its default, and the structure brief has none as a whole | `DOCUMENT-CONTRACT-FORMAT.md`, "The parts" |
| "The points are restated in Grove's own words" | "The points are adapted, in Grove's own words" | `references/house-style.md`, the provenance comment |
| "DQTI" | "the book Developing Quality Technical Information (DQTI)" | `references/house-style.md` |
| "Microsoft's heading advice" | "the advice on headings in the Microsoft Writing Style Guide" | `references/house-style.md` |
| "The rule that uses it is `format-per-set-with-the-human`" | "the rule for choosing a document set's format with the human", with the figure contract's rule beside it | `references/documentation-toolchain.md` |
| "A grove writes its output into four artifacts" | a grove delivers its work, and writes what it learns and decides into four artifacts | `references/grove.md` |
| "The Ubiquitous Language" | "The shared vocabulary" | `references/grove.md` |
| "ADR set" and "Spec set" | "Decision records (ADRs, architecture decision records)" and "Specs" | `references/grove.md` |
| "the decomposition of the work, which extends itself" | "the tasks of the work, which sessions split into smaller tasks as the work goes" | `references/grove.md` |
| "the human-facing agreement point" | "where the human agrees a design" | `references/grove.md` |
| "The finish cycle" | "The `finish` session at the end of a grove" | `references/grove.md` |
| "a bounded context is a domain partition" | "The domain can divide into contexts", in each of which a term has one meaning | `references/grove.md` |
| "the membership and grain tests" | "Its membership test" and "its grain rule", each with what it decides | `references/grove.md` |
| "ADR philosophy" and "minimum-coherent-set discipline" | "the practice of decision records" and "the rule that the set holds the fewest records that explain the design" | `references/grove.md` |
| "the working-copy-as-commit lane" | "work in jj, where the working copy is itself a commit" | `references/grove.md` |
| "bounded redesign campaigns" | "bounded campaigns that redesign part of a system" | `references/grove.md` |
| "the working-increment search of `grove-planning`" | "the search for working increments that the planning kind makes, in `grove-planning`" | `references/grove.md` |
| "an inspection-only, fresh-context adversarial read" | the session has a fresh context, tries to break the artifact and only inspects | `references/review.md` |
| "are the slices vertical?" | "is each slice vertical, a thin piece of the result that works from end to end?" | `references/review.md` |
| "are the seams at the right height and count?" | "Are the test seams as high as they can go, and as few as the design allows?" | `references/review.md` |
| "triage one review's findings" | "It triages the findings of that review: it sorts them, and it applies the real ones" | `references/integrate-review.md` |
| "edits what was asked for" | "edits the requirements, the record of what the human asked for" | `references/integrate-review.md` |
| "declared series obligations" | "the obligations of a declared pass series", with what a pass series is | `references/integrate-review.md` |
| "its own charter" and "a leaf chartered to apply findings" | "its own task" and "a leaf whose task is to apply findings" | `references/integrate-review.md` |

The cleanup removed one passage of design history from `references/grove.md`:
Grove once carried the methodology inside its binary and reported the pairing.
The rule that follows from it stays: nothing reports a difference, so the
session notices it.

Each file now opens with what it covers, or explains its Grove names at
first use. The names include a leaf, a node brief, the authoring session, the
editorial stages and a prose contract. They also include AFK, the producer, a
seam, a pass series, GFM, `mmdc` and Smetana. `references/grove.md` gains a title and an opening.
`references/review.md` and `references/integrate-review.md` keep their bold
kind label as the first words, because the family's skills name them by it.
Each cited constraint now carries its name.

The cleanup kept the class names "a contract stated unclearly" and "noise
raised for want of context", because records in other folders use them. The
second now has a plain explanation beside it. It kept "dialect", "content
clauses" and "delivery clause" in `FIGURE-FORMAT.md`, because a row pins the
sketch rule. The text now says which rules the content clauses are.

### Pinned wording

Every phrase that a row of `rules.tsv` pins in these files still matches, and
no row changed. Each fragment that `skills/scripts/conformance.test.sh` drops
by line is still on one line of its file. The citations that
`plugin_fallback.rs` pins in `references/grove.md` and `references/review.md`
are unchanged, with their case and their markup. Each file keeps every file
name in code font that it named before, so each kind's loaded path is the
same.

A scan took every quoted literal from the repository's code, scripts and data,
`.grove/` excepted. It compared case, markup and whitespace loosely. It found
101 that occur in the seven files before the first edit, and after the edits
it reports none lost. Its control was seen to fail: on a copy of
`references/integrate-review.md` with "the review's commit" changed, it
reported that pin.
