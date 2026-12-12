# challenging-decisions-during-development: intended semantics

This record states what the skill `challenging-decisions-during-development` makes an agent
do, what it forbids the agent, and what it leaves the agent free to do. The
agent is any session that makes a non-trivial decision. A review compares
each cleanup of the skill with this record. A change that would make the
record false is substantive, and the owner decides it.

The record states the rules of the text after the application
`engineering-changes-k93`. That text comes from the original, the snapshot
that the section "Sources" names. One section of the original is an
exception. On
29 November 2026 the owner aligned the section "Composition with Grove" with
Grove's current review routing, and this record states that aligned rule.
The section "Changes before this cleanup" gives the snapshot's rule.

The cleanup of `doubt-driven-k90` converted the three files by the writing
rules. Then it added an opening, an explanation of Grove's names and plain
statements of the tools. It replaced some words with more explicit ones. The
section "Names that changed" lists them. The cleanup changed no rule. The
integration of its review, `doubt-driven-k152`, changed the text in seven
places, and the section "Changes after the review" lists them.

The owner then approved six changes for this skill. The section "Changes
that the owner approved" states them.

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
- **Changes before the application.** The move from `packs/` to `skills/`
  renamed the files and changed no byte. Then `looper-skills-k58` rewrote the section
  "Composition with Grove" and one item of the checklist "Verification". The
  section "Changes before this cleanup" gives the snapshot's rule. Then
  `doubt-driven-k90` converted the files and cleaned them up, and
  `doubt-driven-k152` integrated its review.
- **Dependencies.** The skill names Grove's `grove` skill and the command
  `grove-llm leaf-add`. It names the `grove` skill's procedures for the route
  of a review, for decomposition and for the integration of a review. The skill
  names those procedures in words, not by path. The conformance runner reads
  the skill as a general skill, and a path of another skill does not resolve
  from it. `general-skill-conformance-k184` made that change. It
  names `/code-review` and the skills `requesting-code-review`,
  `receiving-code-review`, `test-driven-development` and
  `systematic-debugging`. `references/harness-spawns.md` names Claude Code,
  Codex and pi as examples of a harness, and it names no personal
  configuration.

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
- It runs the skill from a session that can start a subagent, because step 3
  spawns one. That session is the main session, or a subagent that its
  harness still lets start another subagent.
- Inside a subagent on a harness that forbids nested dispatch, it prefers to
  tell the user that the skill cannot run nested. It lets the main session
  handle it. As a last resort it questions itself, with a fresh prompt that
  holds ARTIFACT and CONTRACT and a hard separator from its earlier
  reasoning. It flags that result as degraded.
- It follows five steps, and it copies the checklist when it applies the
  skill:
  1. **CLAIM.** It names the decision in two or three lines, with why it
     matters.
  2. **EXTRACT.** It isolates the artifact and the contract, and it strips its
     own reasoning. Code gives the diff or the function. A decision gives the
     proposal in 3 to 5 sentences with its constraints. An assertion gives
     the evidence for the claim as the artifact. The property that must hold
     is the contract, without the agent's verdict that it holds. A unit too
     large for one read, such as a change of 500 lines, is decomposed first.
  3. **DOUBT.** It dispatches a fresh subagent with the adversarial prompt of
     the skill. It passes ARTIFACT and CONTRACT only. For an assertion, the
     property under test is the contract. The agent's verdict that it holds,
     and its reason for it, are the CLAIM. When it reuses an agent whose
     default is a balanced verdict, it pastes the prompt verbatim.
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
- It starts the reviewer with the harness's subagent tool, where the harness
  has one. Without such a tool, it starts a new headless run of the harness
  with the same prompt. It passes the prompt through a file, and it runs the
  harness read-only. When it cannot do both, it treats the harness as one
  that forbids the spawn.
- When it offers a cross-model reviewer, it keeps four safety properties. The
  review is opt-in for each cycle. Each call is authorised again, with the
  exact command. The external tool runs in a read-only sandbox. It receives
  ARTIFACT and CONTRACT only, through standard input or a temporary file.
  For such a read, it starts a second harness headless on another model, with
  the same prompt.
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

Inside it, the `grove` skill owns the route of every review:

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
- It follows the `grove` skill's procedures for decomposition and for the
  integration of a review, for the tree-level form of the rule on task
  statements.

## What the skill forbids

- The agent never passes the CLAIM, or its reasoning, to the reviewer.
- It does not strip the contract from the reviewer's input.
- It does not prompt with "is this good?" instead of "find issues".
- It does not treat the reviewer's output as authoritative without a re-read
  of the artifact. It does not defer to a reviewer only because the reviewer
  is fresh.
- It does not loop past 3 cycles without escalating. It does not lift the
  bound when the artifact is large. It decomposes the artifact instead.
- It does not spawn a reviewer again when neither the artifact nor the
  contract changed. After a fix of the contract alone, a new cycle is
  allowed, and it counts toward the bound of 3 cycles.
- It does not record a decline as "not needed".
- It does not skip the fresh read when the harness forbids the spawn.
- On a harness that forbids nested dispatch, it does not list the skill in a
  subagent's own skills.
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

- Mechanical edits, reading code, obvious one-line changes and pure tooling
  need no doubt step. The user can choose speed over verification.
- A clear, unambiguous instruction needs no doubt step for the decision that
  the instruction itself settles. A choice that the instruction leaves to the
  agent is still a decision, and the list of non-trivial decisions applies
  to it.
- Where the harness allows nested dispatch, a subagent can apply the skill,
  within the depth that the harness allows.
- The agent chooses a generic subagent or an agent in the style of
  `code-reviewer`.
- Cross-model review is optional, and only in an interactive session. Outside
  one, the agent skips it and announces the skip. The agent takes the exact
  command, the model and the flags from its installed tool and its own
  configuration.
- Several reviewers, one for each concern, are optional and advanced.
- The agent aims a reviewer deliberately when it wants to.

## Reasons that the skill gives

- A long session turns assumptions into "facts", and certainty is when a
  blind spot hides.
- A review of finished work runs after other work rests on the decision.
- A conclusion handed to the reviewer biases it toward agreement.
- A model of a different family that reviews the author's output catches
  failure modes that self-review cannot catch.
- The exact command of a spawn differs across tools, versions and machines.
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

## Changes that the owner approved

The owner approved six changes on 6 December 2026, in the sitting
`engineering-decisions-k92`. Its running log holds each decision in the
owner's words and the full text of each approved change.

- **A general file of spawn instructions.** `references/harness-spawns.md`
  gave the owner's commands for pi and Codex, with the owner's models,
  profiles and shell files. It also said "Cross-model review is preferred",
  where the body makes that review optional. The new file tells the agent how
  to start the reviewer on any harness. Its last paragraph keeps a
  cross-model read optional, and it keeps the reason for a model of another
  family. The sitting wrote that paragraph's opening sentences. The pointer in
  `SKILL.md` now says that the file "tells you how to start the reviewer on
  each harness". The repository's history keeps the owner's commands.
- **A subagent may apply the skill where its harness allows it.** The skill
  said that every harness forbids a nested subagent. The section now tells
  the agent to run the skill from a session that can start a subagent. The
  rule against listing the skill in a subagent's own skills holds on a
  harness that forbids nested dispatch. The sitting wrote the new heading and
  the section's first paragraph.
- **An assertion gives the property as the contract.** EXTRACT gave an
  assertion's claim to the reviewer, and step 3 forbade the agent to pass the
  CLAIM. Now the evidence is the artifact, and the property that must hold is
  the contract. The agent's verdict and its reason stay out, as the CLAIM.
- **A new reviewer may follow a change of the contract alone.** The red flag
  forbade a new spawn on an unchanged artifact. RECONCILE fixes the contract
  of a misread and classifies again in the next cycle. The red flag now
  forbids a new spawn only when neither the artifact nor the contract
  changed.
- **A clear instruction exempts what it settles.** The original did not say
  whether a clear instruction or the list of non-trivial decisions wins. Now
  the instruction exempts only the decision that it settles itself.
- **A plain description.** The description in the front matter now says what
  the agent does, in plain words. The original said "In-flight",
  "materialises" and "post-hoc gate".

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
| "This is a main-session orchestrator skill" | "Run this skill from the main session". The owner later approved "Run this skill from a session that can start a subagent" | That section's heading |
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
| "Task subagent (built in)" | "a fresh subagent through the harness's built-in subagent tool". The approved new file says "a subagent tool" | `references/harness-spawns.md` |
| "disposition" | "decision" | `references/measured-workstream.md` |
| "value curve" | "work that it valued less" | `references/measured-workstream.md` |

The cleanup also added these explanations:

- An opening paragraph that says what the skill makes the agent do.
- A statement of a fresh-context reviewer, of Grove, a leaf, a mandate and a
  `review-*` leaf.
- A statement of a harness, in `references/harness-spawns.md`. The cleanup
  also stated Codex and pi there. The approved new file names them only as
  examples of a harness.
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
- **The spawn commands.** The integration made
  `references/harness-spawns.md` point to the four safety properties and warn
  against a quoted argument. Its commands read the prompt from a file, and
  the reviewer could not edit files or run commands. The application then
  replaced the file, as the section "Changes that the owner approved" states.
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

The owner's decisions closed the seven open points of the cleanup and its
integration.

- **Grove's glossary names the removed key.** The glossary of Grove's core,
  `looper/plugins/CONTEXT.md`, says in its entry "Personal-setup assumption"
  that this skill carries the key `assumes-personal-setup` for
  `references/harness-spawns.md`. The cleanup removed the key, and the new
  file names no personal setup. The glossary belongs to Grove's core, so the
  review of `skills/looper` owns that entry.

## Pinned wording

The folder's conformance manifest pins no phrase of this skill. The doubt
check, `scripts/doubt-composition.sh`, pins phrases of `SKILL.md` and reads
the matching phrases of Grove's core. The cleanup and the application kept
each pinned phrase word for word, so the check and its controls needed no
change. The pinned phrases
include the heading "Composition with Grove", "Routine checks have no
per-leaf quota", "Do not spawn an in-session adversarial reviewer instead",
"Outside that predicate", "3 cycles" and "retire the producer, then". The
script holds the whole list.
