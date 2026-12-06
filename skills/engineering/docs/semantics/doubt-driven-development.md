# doubt-driven-development: intended semantics

This record states what the skill `doubt-driven-development` makes an agent
do, what it forbids the agent, and what it leaves the agent free to do. The
agent is any session that makes a non-trivial decision. A review compares
each cleanup of the skill with this record. A change that would make the
record false is substantive, and the owner decides it.

The rules in this record are the rules of the original text, the snapshot
that the section "Sources" names. One section is an exception. On
29 November 2026 the owner aligned the section "Composition with Grove" with
Grove's current review routing, and this record states that aligned rule.
The section "Changes before this cleanup" gives the snapshot's rule.

The cleanup of `doubt-driven-k90` converted the three files by the writing
rules. Then it added an opening, an explanation of Grove's names and plain
statements of the tools. It replaced some words with more explicit ones. The
section "Names that changed" lists them. The cleanup changed no rule. The
integration of its review, `doubt-driven-k152`, changed the text in seven
places, and the section "Changes after the review" lists them.

## Sources

- **The original text.** The snapshot commit `9d1911bf` on `main` holds it, at
  `packs/engineering/plugins/engineering/craft/doubt-driven-development/`.
  The directory holds `SKILL.md`, `references/harness-spawns.md`,
  `references/measured-workstream.md` and
  `LICENSES/addyosmani-agent-skills.LICENSE`. That commit holds the trunk of
  the EngineeringSkills repository at commit
  `55aff4acbd58c9d27837d3496bb97b08b216b258`, unchanged.
- **Grove.** The skill came from
  `plugins/linkuistics/skills/doubt-driven-development/` in Grove commit
  `d65914d57015d88924edf5dc9d22df467ff82264`. The pack's `README.md` names
  that commit. The move linked Grove's `docs/candidate-lessons.md` by its
  public URL, and it added the licence file.
- **Upstream.** The skill adapts the skill `doubt-driven-development` of
  addyosmani/agent-skills, on `main`, inspected on 25 June 2026, under the MIT
  licence. The note near the top of `SKILL.md` says "adapted", and
  `plugins/engineering/PROVENANCE.md` names the source. The licence text is in
  `LICENSES/addyosmani-agent-skills.LICENSE`. The cleanup kept the note, the
  provenance section and the licence. The note already said "adapted".
- **Changes before this cleanup.** The move from `packs/` to `skills/` renamed
  the files and changed no byte. Then `looper-skills-k58` rewrote the section
  "Composition with Grove" and one item of the checklist "Verification". The
  section below gives the snapshot's rule.
- **Dependencies.** The skill names Grove's `grove` skill, with its
  `references/execute.md`, `references/decompose.md` and
  `references/integrate-review.md`, and the command `grove-llm leaf-add`. It
  names `/code-review` and the skills `requesting-code-review`,
  `receiving-code-review`, `test-driven-development` and
  `systematic-debugging`. `references/harness-spawns.md` names pi, Codex,
  Claude Code and the owner's configuration files.

## Purpose and when the skill applies

The skill makes an agent test a non-trivial decision before the decision
stands. A fresh-context reviewer, a subagent that has not seen the agent's
reasoning, tries to disprove it. The check runs during the work, while a
change of direction is cheap. It is not a review of finished work.

A decision is non-trivial when at least one of these is true:

- It introduces or modifies branching logic.
- It crosses a module or service boundary.
- It asserts a property that the type system or compiler cannot check.
- Its correctness depends on context that a future reader cannot see.
- Its effects cannot be undone.

The agent applies the skill when it is about to make an architectural call
under uncertainty, commit non-trivial code or assert a non-obvious fact. It
applies it also when it works in code that it does not fully understand.

## What the skill makes the agent do

- Before it spawns a reviewer, the agent asks whether the reviewer reads
  something that the agent did not read. Such a reviewer is a new kind of
  check. The original calls it a "different instrument".
- When it declines a reviewer, it records one of four reasons. Three are
  judgements. Executable tests are the stronger evidence. A later step
  already has the task of contesting the verdict. A fresh read cannot settle
  the doubt. The fourth is a constraint: the harness forbids the spawn.
  Then the agent schedules the fresh read where it can happen.
- It runs the skill from the main session, because step 3 spawns a subagent.
- Inside a subagent, it prefers to tell the user that the skill cannot run
  nested, and it lets the main session handle it. As a last resort it
  questions itself, with a fresh prompt that holds ARTIFACT and CONTRACT and
  a hard separator from its earlier reasoning. It flags that result as
  degraded.
- It follows five steps, and it copies the checklist when it applies the
  skill:
  1. **CLAIM.** It names the decision in two or three lines, with why it
     matters.
  2. **EXTRACT.** It isolates the artifact and the contract, and it strips its
     own reasoning. Code gives the diff or the function. A decision gives the
     proposal in 3 to 5 sentences with its constraints. An assertion gives the
     claim with its evidence. A unit too large for one read, such as a change
     of 500 lines, is decomposed first.
  3. **DOUBT.** It dispatches a fresh subagent with the adversarial prompt of
     the skill. It passes ARTIFACT and CONTRACT only. When it reuses an agent
     whose default is a balanced verdict, it pastes the prompt verbatim.
  4. **RECONCILE.** It re-reads the artifact against each finding. It
     classifies each finding in a precedence order, and the first match
     wins. The order is contract misread, valid and actionable, valid
     trade-off, noise. It fixes
     the contract of a misread and classifies again in the next cycle. It
     changes the artifact for an actionable finding and loops again. It
     documents a trade-off so that the user sees it. It notes noise, and it
     asks whether more context in the contract would prevent it.
  5. **STOP.** It stops when the next cycle returns only trivial findings or
     findings that it already considered. It stops after 3 cycles and
     escalates to the user. It stops when the user says "ship it".
- When it offers a cross-model reviewer, it keeps four safety properties. The
  review is opt-in for each cycle. Each call is authorised again, with the
  exact command. The external tool runs in a read-only sandbox. It receives
  ARTIFACT and CONTRACT only, through standard input or a temporary file.
- When a decision can fail in several independent ways, it may spawn N
  reviewers, each on one named concern.
- It counts a reviewer that it aimed as one aimed reader. A reader is aimed
  when its task statement carries the previous reader's doubt, or when its
  work list is the previous reader's findings. The sample size for a stopping
  decision is the number of unaimed readers.
- When the findings pass to a reader with a task statement, it writes the
  pointer to the review, not the findings as obligations.
- It treats a survival rate of 100% as a signal to check.
- It escalates when, across 2 or more cycles with substantive findings, it
  classified none as actionable. It reads that signal on zero actionable
  findings, never on a falling count. It sets a severity scale before the
  reviewer starts, and the reviewer applies it.
- It uses the skills of review of finished work as well.
- When test-driven development applies, a failing test satisfies the doubt
  step for a behavioural claim.
- When the reviewer finds a real failure mode, it uses systematic debugging.
- It checks its work against the checklist "Verification". Outside a picked
  leaf of Grove, each non-trivial artifact has at least one fresh-context
  review.

### Inside a Grove leaf

Grove owns review escalation only when two things are true. The Grove driver
started this exact session with a selected-leaf mandate in its prompt. The
session adopted that mandate by running Grove's Bootstrap. A `.grove/`
directory or an inherited control variable is not enough. Outside that
predicate, the agent uses the standalone process unchanged.

Inside it, Grove's `references/execute.md` owns the route of every review:

- Routine checks stay in the session, with no per-leaf quota. Examples are a
  check of a named requirement, a comparison with the contract and a check of
  sources. A test run and a check of a fix are routine too.
- A doubt need becomes a review leaf. The agent runs
  `grove-llm leaf-add <parent> <stem> --kind review-<producer>`, with the
  specific doubt in the new leaf's body. Trivial findings, noise, visible
  accepted trade-offs and fixes that a test covers need no leaf.
- A producer with a `review-*` leaf beside it invokes no reviewer. A
  `review-*` leaf invokes none, and it produces findings, not fixes.
- An `integrate-review-*` leaf verifies its fixes in the session. Substantial
  redesign needs a producer step, and a new review leaf only when independent
  challenge is warranted again.
- `research-a`, `research-b` and `combine-research` invoke none. A derived
  decision that other work depends on goes into its own reviewed producer
  chain.
- After it cuts the review leaf, the agent finishes to a coherent reviewable
  boundary. It retires the producer, and then it commits the artifact, the new
  leaf and the retirement together, under the producer's handle. It ends the
  session as the prompt directs.
- It follows Grove's `references/decompose.md` and
  `references/integrate-review.md` for the tree-level form of the rule on
  task statements.

## What the skill forbids

- The agent never passes the CLAIM, or its reasoning, to the reviewer.
- It does not strip the contract from the reviewer's input.
- It does not prompt with "is this good?" instead of "find issues".
- It does not treat the reviewer's output as authoritative without a re-read
  of the artifact. It does not defer to a reviewer only because the reviewer
  is fresh.
- It does not loop past 3 cycles without escalating. It does not lift the
  bound when the artifact is large. It decomposes the artifact instead.
- It does not spawn a reviewer again on an unchanged artifact.
- It does not record a decline as "not needed".
- It does not skip the fresh read when the harness forbids the spawn.
- It does not list the skill in a subagent's own skills.
- It never makes cross-model review the default, and never skips it silently
  in an interactive session. It never interpolates the artifact into a
  shell-quoted argument.
- It does not let the reviewer write the task statement of the reader that
  acts on the findings.
- It does not read a falling count of findings as decay.
- Inside a Grove leaf, it does not spawn an in-session adversarial reviewer,
  and it does not relabel a doubt as routine verification. After it cuts the
  review leaf, it spawns no other doubt reviewer. It does not reconstruct
  routing history, and it starts no review cycle to compensate for it.
- It does not commit before the retirement.

## What the skill leaves the agent free to do

- Mechanical edits, a clear instruction, reading code, obvious one-line
  changes and pure tooling need no doubt step. The user can choose speed over
  verification.
- The agent chooses a generic subagent or an agent in the style of
  `code-reviewer`.
- Cross-model review is optional, and only in an interactive session. Outside
  one, the agent skips it and announces the skip. The agent takes the exact
  flags from its installed tool.
- Several reviewers, one for each concern, are optional and advanced.
- The agent aims a reviewer deliberately when it wants to.

## Reasons that the skill gives

- A long session turns assumptions into "facts", and certainty is when a
  blind spot hides.
- A review of finished work runs after other work rests on the decision.
- A conclusion handed to the reviewer biases it toward agreement.
- A reader whose task statement is the finding list cannot reject a finding.
  In the measured workstream, all 45 tree-level findings of nine chains
  survived verification, and the reviewer wrote that task statement in five
  of those chains. In session, 4 of 24 findings were graded a trade-off or
  noise. The skill compares those two categories, and it warns against
  reading 4 of 24 as a rejection rate.
- A relay of aimed readers is one sample, so it is no evidence that fresh
  contexts compound.
- The bound of 3 cycles forces decomposition.
- A falling count confounds with unmatched subjects, with a rising rate of
  review and with an elastic unit.
- The figures come from one workstream, and only their structure transfers.

## Names that changed

The cleanup replaced these words with more explicit words, by the owner's
rule on explicit words. Each pair names the same thing.

| Original name | Name now | Where |
|---|---|---|
| "materialising" a reviewer | "starting" a reviewer | The opening and `references/harness-spawns.md` |
| "*post-hoc*" and "*in-flight*" | "after the work" and "during the work" | The opening and "Interaction with other skills" |
| "already load-bearing" | "other work already rests on the wrong direction" | The opening |
| "load-bearing decision" | "a decision that other work depends on" | "Composition with Grove" |
| "load-bearing and non-negotiable" | "required and non-negotiable" | The cross-model properties |
| "convergent: `gstack-G2`, `superpowers-G4` and `wshobson-G2`" | "gstack and Superpowers" | The provenance note. The section "Changes after the review" gives the reason for two names |
| "ecosystem scaffolding of the upstream" | "the tooling around the upstream skill" | The provenance note |
| "Its blast radius is irreversible" | "Its effects cannot be undone" | "When to use" |
| "every keystroke" | "every small edit" | "When to use" and the table of excuses |
| "different instrument" | "new kind of check" | The section on spending a reviewer, and the checklist |
| "Spend a reviewer when it is a *different instrument*" | "Ask what a reviewer would see that you did not" | That section's heading |
| "discharge" a doubt | "settle" a doubt | The reasons to decline |
| "This is a main-session orchestrator skill" | "Run this skill from the main session" | That section's heading |
| "charter" and "the reconciler's contract" | "task statement" and "the task statement of whoever acts on the findings" | "Composition with Grove", RECONCILE, the red flags and the checklist |
| "Reconcilers" | "Each reader that acted on the findings" | The checklist |
| "surface" | "name" or "report" | CLAIM, STOP, the red flags and "Interaction with other skills" |
| "the journey" | "the history of how you got there" | EXTRACT |
| "Diverse-lens" and "axis" | "Several reviewers, one concern each" and "concern" | DOUBT |
| "You are still the orchestrator" | "You still decide what to do with it" | RECONCILE |
| "rubber-stamping the reviewer" | "To accept the reviewer's findings unread" | RECONCILE |
| "grind a fourth" | "run a fourth cycle" | STOP |
| "a forcing function" | "The bound forces that decomposition" | STOP |
| "Common rationalizations" | "Excuses for skipping the doubt step" | That heading and its table |
| "Doubt theater" | "Validation instead of doubt" | The red flags |
| "scale-free" | "does not depend on the number of findings" | The red flags |
| "counting enumeration style" | "you count how the reviewer chose to list its findings" | The red flags |
| "Pre-register a severity scale" | "Set a severity scale in advance" | The red flags |
| "Task subagent (built in)" | "a fresh subagent through the harness's built-in subagent tool" | `references/harness-spawns.md` |
| "disposition" | "decision" | `references/measured-workstream.md` |
| "value curve" | "work that it valued less" | `references/measured-workstream.md` |

The cleanup also added these explanations:

- An opening paragraph that says what the skill makes the agent do.
- A statement of a fresh-context reviewer, of Grove, a leaf, a mandate and a
  `review-*` leaf.
- A statement of a harness, of Codex and of pi, in
  `references/harness-spawns.md`.
- In `references/measured-workstream.md`, a statement of the allowance of one
  in-session reviewer that Grove then gave each producer. It also explains a
  chain, a Quint invariant, the sign σ and the elastic unit.

The cleanup removed the key `assumes-personal-setup`. Question 9 of
`review-method-k29` removes it without a decision, because no supported route
reads it. It kept the step names CLAIM, EXTRACT, DOUBT, RECONCILE and STOP,
because the agent copies them in its checklist. It kept "aimed", because the
word is plain and the text explains it where it first appears. It kept
Grove's names "leaf", "node", "mandate" and "predicate", because Grove's core
uses them, and the doubt check pins "Outside that predicate".

## Changes after the review

The review `doubt-driven-k151` reported nine findings. Its integration,
`doubt-driven-k152`, made these changes. Each keeps every rule above true.

- **The opening.** It now names the alternatives to a reviewer, every stop
  condition and Grove's review task. The first version named one stop
  condition only.
- **The heading of the section on a reviewer that sees something new.** The
  first version said "Use a reviewer only when it can see something new". The
  word "only" made a question into a condition, so the heading is a question
  again.
- **The two readers of RECONCILE.** RECONCILE says that a reader that weighs a
  finding list as evidence can reject a finding. The red flag names a reader
  whose acceptance is a list of findings. Both used the words "graded
  against" before, with opposite results.
- **The measurement.** The 45 tree-level findings come from all nine chains,
  and the reviewer wrote the task statement in five of them. The skill said
  that all 45 came from those five.
- **The attribution.** The source keys `gstack-G2`, `superpowers-G4` and
  `wshobson-G2` named findings of Grove's
  `docs/research/skill-repo-prior-art.md`. Grove commit `3699e04a1ed`
  removed that survey on 1 August 2026. The survey says that `gstack-G2` and
  `superpowers-G4` reached the rule "do not bias the reviewer". `wshobson-G2`
  is the preset teams of reviewers, which the paragraph on several reviewers
  credits. The note and `PROVENANCE.md` now name two projects for the rule.
- **The spawn commands.** `references/harness-spawns.md` now points to the
  four safety properties, and it warns against a quoted argument. Its
  commands read the prompt from a file, and the reviewer cannot edit files or
  run commands.
- **The checklist "Verification".** Its stop conditions now include findings
  that the agent already considered, as STOP does.

## Changes before this cleanup

The snapshot's section "Composition with Grove" set one budget across the
whole picked leaf. A plain producer of the kinds `requirements`, `design`,
`planning`, `prototype` or `impl` could start one fresh-context reviewer. A
cross-model reviewer could be that one after the usual authorisation. A second
review need cut a `review-<producer>` leaf, normally after a substantive
actionable finding whose fix needed another review. An `integrate-review-*`
leaf could spend one narrow reviewer, and substantial redesign became a new
producer chain. Its checklist said that the leaf-wide allowance and the
scheduled review owned the review inside a Grove leaf.

`looper-skills-k58` replaced that budget with Grove's current routing, by the
owner's choice of 29 November 2026. The section "Inside a Grove leaf" above
states it. The doubt check asserts that the skill no longer holds the old
budget.

## Open points

- **The file of spawn commands prefers cross-model review.** The body says
  that cross-model review is optional, only for an interactive session, and
  opt-in for each cycle. `references/harness-spawns.md` says "Cross-model
  review is preferred". `proposals.md` holds a proposal.
- **The file of spawn commands holds the owner's own setup.** It names the
  owner's models, profiles and `~/.zshenv`. The removed key
  `assumes-personal-setup` marked that. `proposals.md` holds a proposal.
- **Nested dispatch.** The skill says that the harness forbids a nested
  subagent. Claude Code now allows nested subagents. `proposals.md` holds a
  proposal.
- **An assertion and the CLAIM.** EXTRACT gives an assertion's claim to the
  reviewer, and step 3 forbids the agent to pass the CLAIM. The original
  holds both rules. `proposals.md` holds a proposal.
- **A changed contract and the red flag on an unchanged artifact.** RECONCILE
  fixes the contract of a misread, and it classifies the finding again in the
  next cycle. The red flag calls a new spawn on an unchanged artifact
  stalling. The original holds both rules. `proposals.md` holds a proposal.
- **A clear instruction and the triggers.** A clear instruction needs no
  doubt step, but the same instruction can introduce branching logic, which
  makes a decision non-trivial. The original does not say which list wins.
  `proposals.md` holds a proposal.
- **The description uses the old words.** The description in the front matter
  keeps "materialises", "post-hoc" and "In-flight". `proposals.md` holds a
  proposal.

## Pinned wording

The folder's conformance manifest pins no phrase of this skill. The doubt
check, `scripts/doubt-composition.sh`, pins phrases of `SKILL.md` and reads
the matching phrases of Grove's core. The cleanup kept each pinned phrase word
for word, so the check and its controls needed no change. The pinned phrases
include the heading "Composition with Grove", "Routine checks have no
per-leaf quota", "Do not spawn an in-session adversarial reviewer instead",
"Outside that predicate", "3 cycles" and "retire the producer, then". The
script holds the whole list.
