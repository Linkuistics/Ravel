# model-led-development: intended semantics

This record states what the skill `model-led-development` makes an agent do,
what it forbids the agent, and what it leaves the agent free to do. The agent
is any session that writes a design document or a specification, decides
whether to model a property, or implements against a model. A review compares
each cleanup of the skill with this record. A change that would make the
record false is substantive, and the owner decides it.

The skill has four files, and two cleanups share them. This record covers
`SKILL.md` and `references/keeping-a-log.md`, which `model-led-core-k102`
cleaned up. The cleanup `model-led-references-k103` adds the part for
`references/routing-table.md` and `references/instruments.md`. Until then,
those two files are outside this record.

Two conversion leaves converted the four files by the writing rules first:
`model-led-core-conversion-k116` and `model-led-references-conversion-k117`.
Then `model-led-core-k102` added an opening and plain statements of the tools,
the campaigns and the log's words. It replaced coined words with explicit
ones, and the section "Names that changed" lists them. The cleanup changed no
rule. Its proposals are in `proposals.md`, in the section
"model-led-development".

The integration `model-led-core-k200` corrected four statements of the
evidence. It also explained the library's terms in the examples. The section
"Corrections of the evidence" lists the corrections.

## Sources

- **The original text.** The snapshot commit `0a294100` holds it, at
  `skills/design/plugins/design/craft/model-led-development/`. The directory
  holds `SKILL.md` and the three files in `references/`. That commit is the
  second merge stage's snapshot of DesignSkills.
- **Grove.** The skill came from
  `plugins/linkuistics/skills/model-led-development/` in Grove commit
  `c800d311a541b02237f06b5a9b5ddba4c2993765`. The pack's `README.md` names
  that commit and the changes of the move. The move named
  `doubt-driven-development` by its bare name, and it linked Grove's
  formal-methods records by their public URLs.
- **Upstream.** None. `plugins/design/PROVENANCE.md` states that the skill
  has no external prior art. Its rules come from Grove's log
  `docs/formalism-findings.md` and from `docs/candidate-lessons.md`. Alloy and
  Quint are cited as instruments, not adapted. The skill has no licence file,
  and the cleanup changed no provenance text.
- **The evidence.** The skill links the two records in the archived Grove
  repository on GitHub. Ravel holds the same files in `looper/docs/`, and the
  cleanup read them there to state the log's words correctly. The links still
  point to Grove.
- **Dependencies.** The skill names the skill `doubt-driven-development` for
  an adversarial reader. It names the tools Alloy, Quint, `quint run` and a
  JVM. It names no Grove command and no personal setup.

## Purpose and when the skill applies

The skill makes an agent decide how to check a design before and while it
builds it. The agent sorts each question about a specification by what can
answer it. The answer can be the type system, the arguments that a command
accepts, a formal model, a test or nothing. When a formal model answers, the agent writes the
model so that its result can be read. Then it implements against the model.
The skill also states what its evidence does not support.

The agent applies the skill in these cases:

- It writes a design document or a specification.
- It implements against a model that already exists.
- It decides whether a property is worth modelling before it builds it.
- It distrusts a green suite, a coverage report or a reachability table.

## What the skill makes the agent do

### Choose the instrument

- It counts the states that a property mentions, before it chooses a tool.
  Zero states: no model can hold the question. One state: a structural
  question, for Alloy and its counterexample structures. Two or more: a
  behavioural question, for Quint and its counterexample traces.
- It counts states, not verbs. A claim that reads as structural but
  quantifies over every past state is behavioural.
- It routes with that table, and it does not read a two-family comparison as
  evidence for the table. The table rests on the first campaign alone.
- Before any model, it asks six questions that cost nothing:
  1. Does the target language already forbid it? It looks for candidates in
     the model's explanatory comments.
  2. Do the command's arguments already forbid it?
  3. Of every claimed isomorphism, are both directions stated?
  4. Can the library check what the language cannot forbid?
  5. Does the language meet only part of the obligation? Then it splits the
     obligation into two named obligations.
  6. Is the language's comparison as fine as the model's? It lists the
     model's opaque atoms beside the trait bounds on the types that they stand
     for.
- It estimates a model's worth by the fraction of the work inside the model's
  stated scope. It reads that fraction from the model's handoff block. It
  plans the test budget from that ratio, not from the model's quality.
- It treats each count of tests as a count to read as well as to count.
- On existing code, it expects the findings to feed specification
  correction, not tests. It budgets the documentation phase that consumes
  them.
- It does not use the two cost figures as estimates for a new scope. It
  expects run cost to follow the model's data structure, not the tool family.
- It records the questions that no model can hold. These are strings, bytes,
  message text, argv and exit codes. Another is the interval between two
  operations across a process boundary. A refactor onto an already-checked
  library needs no new model, and it needs instruments on the side of the
  code that uses the library.

### Write a model that can be read

- It writes the runner before it trusts the tool, because both tools report
  "found nothing" with exit code 0.
- It states claims that must hold and claims that must be reached, the
  witnesses. Witnesses detect a dead tool, become the test suite, explain a
  law and name the control for a rule that no passing test observes.
- It keeps claims out of the transition relation. Claims are named
  predicates, and each command declares the claims that it assumes.
- It models a refusal as a transition that returns an outcome, not as a
  disabled action.
- It states a property at the grain of its subject. A property whose subject
  is wider than one operation is stated over the trace. A pair-shaped
  property is right when its subject is one operation.
- It asks what observation would make a claim fail. A claim that only a
  constant of the agent's own can fail is a restatement.
- It records in the model file what the model does not establish. The
  implementation reads that list first.
- It avoids the six traps that the table names:
  - an invariant satisfied by construction
  - a scope constant in the specification
  - a check of its own plumbing
  - prose inside a checked file
  - a self-certifying claim
  - a self-calling witness

  <!-- tc: depart synonym-rotation because "repair" names a change to code, a model or a control, and "correct" names a change to prose or a specification -->
  Each recorded fact owes a control that can make a step omit or falsify it.
  A self-calling witness is repaired by writing the pre-repair conjuncts
  inline and renaming it.
- It treats unreachability under `quint run` as sampled, not proved. It puts a
  failure mode that is enabled at every step behind a constant, and it gives
  the rare instance its own sample budget.
- For a long transaction, it builds a search dial and focused instances on
  it. The dial removes no behaviour from the unfocused world, and that world
  still checks every property. The focused instances narrow the world, so
  that witnesses land.
- It quotes a model-checked result with its depth. It prices the property
  count as cheap, and it expects depth and state width to cost the time.
- It treats a narrowed world as evidence about the wide one only when the
  narrowing is a strict subset that still reaches the subject. It uses
  narrowing to hunt a counterexample, not to read a green. A narrowed green
  covers at most the behaviours that the narrowed world keeps. It never shows
  that the wide world is green, and that claim rests on the unfocused world.
  A mutant module's environment is part of its control.
- It establishes that a modelling language cannot meet a catalogue row by
  running the deeper attempt, never by costing it in prose.

### Implement against a checked model

- It reads the model in this order: the misses, the idealisation list, the
  witnesses, the comments, and the invariants last.
- It quotes a claim's predicate beside the assertion, not only its name.
- It lets an error message claim only what the predicate that selected it
  proves. It names the carried value behind each clause of the message.
- For each case that a refusal enumerates, it names the argument that
  reaches it.
- It treats a domain that the model excludes as a worklist. Prose that covers
  an idealisation is quantified over the property, not written as a list of
  today's operations.
- It re-runs the unchanged model as a control after every code change.
- Where a model and a test disagree, the model wins and the test changes. A
  claim that has to move is a finding about the specification, not a licence
  to edit the claim.
- It asks what steers into a rare state, not what stumbles into it.
- It knows that nothing checks that the code matches the model. The citation
  of the predicate is the only substitute, and it reads clean when it is
  broken.

### Use the instruments that are not formalisms

`SKILL.md` lists these instruments, and `references/instruments.md` gives the
detail.

- A mutation control earns a claim only when it kills that claim for the
  reason claimed. The agent runs each part of the claim as its own check over
  the same world, and it shows the others stay green. It mutates the
  assumption, and it uses one control per mechanism.
- It uses an adversarial reader briefed to attack one named judgement.
- It writes a design-time reachability table, and it distrusts it.
- For a claim that something is gone, it enumerates and then classifies, in
  preference to a grep.
- For every error variant whose message describes a persistent state, it asks
  which of its own commands can meet that state later.
- It gives a coverage report one mutation per reported obligation, and it
  knows that even that is not sufficient.
- It runs every module against every claim of the model, not only the claims
  that the module declares. The obligation is bounded: it runs the sweep and
  records what it says. To act on what the sweep finds may cost far more, and
  that work can be cut as its own task.

### Keep a log

`references/keeping-a-log.md` holds these rules. `SKILL.md` points to them in
its opening.

- Every session that reaches for a formalism or runs one appends an entry to
  the log before it finishes. A sweep, a control, a scope run and a review
  each count as running an instrument. One later session turns the whole log
  into the skill.
- Each entry has six fields: situation, formalism, caught and missed, cost,
  counterfactual and verdict. "None" is an answer for the formalism.
- The agent records misses and dead ends with the same care as successes.
- A pre-registered measure needs an instrument that reads the ledger, such as
  a per-entry field check in the runner. Without one, the agent writes each
  entry against the pre-registration, not against the entry before it.
- Without either, the agent treats a figure aggregated over the ledger as
  reporting a number where it has a gap. It says which measures were kept
  before it quotes any of them.
- It states the hypotheses up front, so that they can be judged.
- It scores every finding on every measure, even the findings that it
  believes unique.
- It pre-registers the probe that tests the hypothesis that the method rests
  on: its arms, measure, prediction and falsification condition. A party that
  implements neither arm writes the measure from the claims alone. The probe
  records whether the prose of an arm has already been through a model.

## What the skill forbids

- The agent does not read a two-family comparison as evidence for the
  routing table.
- It does not record a partly met obligation as one met obligation.
- It does not plan the test budget from the model's quality.
- It does not use either cost figure as an estimate for a new scope.
- It does not trust a model whose result it cannot read.
- It does not make a claim a global `fact`.
- It does not model a refusal as a disabled action.
- It does not write prose that covers an idealisation as a list of today's
  operations.
- It does not read a narrowed green as evidence about the wide world unless
  the narrowing is a strict subset that still reaches the subject.
- It does not establish a language's failure to meet a catalogue row by an
  argument in prose.
- It does not treat a claim that has to move as a licence to edit it.
- It does not let an error message claim more than its predicate proves.
- It does not quote a figure aggregated over the ledger without saying which
  measures were kept.

## What the skill leaves the agent free to do

- The agent may reach for no formalism. "None" is a valid routing answer and
  a valid log entry.
- It chooses the tool, the model's structure and its constants within the
  rules above.
- It may narrow a world to hunt a counterexample.
- It may cut the work on what a sweep finds as its own task. The skill's
  example of such a task was abandoned.
- The skill does not say where the log lives, or what file holds it.
  `proposals.md` proposes a rule.

## Reasons that the skill gives

- A checked model guarantees that it is consistent with itself, not that the
  right properties were stated. It moves review to roughly fifteen invariant
  statements.
- The skill is prose, and nothing checks it. Every rule traces to a log
  entry, and the skill marks the two instruments that the log never ran as
  untested.
- Witnesses detect a dead tool, and a suite of must-hold claims cannot.
- A property over one action's pair cannot discover a claim quantified too
  widely.
- A long transaction starves its witnesses: an unfocused search reaches the
  end with probability `(1/k)^20`. The skill states the assumption behind
  that estimate.
- The evidence does not support "a model beats prose of equivalent length at
  the implementation site". A model pays for itself upstream, in the prose
  that it improves.
- The counterfactuals of a falsification did not predict the next one.
- The hit rate of looking for an empty green is not a measurement of how many
  greens were sound.
- The evidence covers one subject, one pair of pinned versions, one team and
  one methodology. It says nothing about either tool in general.
- The two families' finding counts are not a fair race. A count taken before
  the replay is a pair of self-reports.
- An independence barrier fails while the two models' common ancestor is
  writable. So the agent freezes that document too.
- A log and a skill have opposite production schedules. A design converges
  and a method accumulates.
- A recording obligation with no instrument behind it decays at a handoff.
  The sessions that check a model are the ones that stop appending.

## Names that changed

The cleanup replaced these words with more explicit words, by the owner's
rule on explicit words. Each pair names the same thing in the passages that
its row lists.

| Original name | Name now | Where |
|---|---|---|
| "leaf", "leaves" | "task", "tasks" | Both files. Each file states that a task is one unit of planned work, done in one session |
| "One node" | "One group of related tasks" | The trap "A self-certifying claim" |
| "column" | "one tool's models" and "the other tool", where the column is one tool family across scopes. "One tool's model" of a named scope, where the column is one family's model of one scope | `SKILL.md`, the cost figures and the last two items. `keeping-a-log.md`, the decay, the entries of the second half and the hypotheses |
| "slice" | "increment" | `SKILL.md`, the cost figures and the finding counts. `keeping-a-log.md`, the reviewer that checked the model |
| "census" and "pre-replay census" | "the count" and "a count of findings taken before the replay" | The finding counts |
| "producers" | "the sessions that built the models" | `keeping-a-log.md` |
| "corpus" and "this corpus" | "the log", "these campaigns", "both campaigns" or "the evidence" | Both files |
| "argument surface" | "the set of arguments that a command accepts" | The second free question. The description keeps the old words, and a proposal changes it |
| "discharge", "discharged" | "meet", "met" | The fifth free question and the property met by a configuration |
| "*The species follows from the parts*" | "the kind of an entry follows from its parts" | The second free question |
| "a CLI that took an ordinal" and "the entry whose slot is taken" | "a command that took a position number" and "the entry already in that position" | The second free question |
| "A conforming domain" | "An implementation that obeyed every trait law" | The sixth free question |
| "the seam" | "the interface between the library and its users" | The first free question |
| "handoff block" | kept, with "the section that tells the implementation what the model covers and what it leaves out" | The worth of a model |
| "an account is counted and then read" | "a count must be read as well as counted" | The cautions on counting |
| "the modal outcome" | "the most common outcome" | The worth of a model |
| "anti-figure" | "warning" | The cost figures |
| "wrangling" | "work on the tool rather than on the problem" | The cost figures |
| "component-scoped" and "system-scoped" | "for models scoped to one component" and "for models scoped to the whole system" | The cost figures |
| "load-bearing" | "matters as much as", "the half that matters more", "required" and "the hypothesis that the method rests on" | Both files |
| "the skill's own honesty clause" | "It also applies to this skill" | The opening |
| "the model's own dial spelled backwards" | "the model's own setting, negated" | The property met by a configuration |
| "paying out" | "producing findings" | The record of what the model does not establish |
| "Cost is a cliff rather than a slope" | "Cost rises suddenly, not gradually" | The sampling notes |
| "the arithmetic is the whole warning" | "the arithmetic shows why" | The long transaction |
| "an A/B on one world" | "an A/B comparison within one model" | The trap "A self-calling witness" |
| "inherits its models" | "can rely on that library's models" | Questions no model can hold |
| "consumer-side instruments" | "instruments on the side of the code that uses the library" | Questions no model can hold |
| "a tree being met rather than held" | "a later run that meets a tree on disk, rather than holding it" | Questions no model can hold |
| "adjudicated" and "adjudication" | "judged" and "judgements" | Both files |
| "distilled" | "drawn from" and "finished" | `keeping-a-log.md` |
| "been burned by at least one" | "seen at least one fail you" | `keeping-a-log.md` |
| "The counterfactual is the spine" | "The counterfactual is the field that matters most" | `keeping-a-log.md` |
| "a war story" | "an anecdote" | `keeping-a-log.md` |
| "a leaf routed itself" | "a task chose its own route" | `keeping-a-log.md`, the last section |

The cleanup retitled these headings:

| Original heading | Heading now |
|---|---|
| "Route before you reach" | "Count the states before you choose a tool" |
| "Six free questions, before any model" | "Six questions that cost nothing, before any model" |
| "Narrowing the world — the conditional, not the caution" | "When a narrowed model counts as evidence" |
| "Accumulate, then distil" | "Keeping the log that the rules come from" |

The cleanup also added these explanations:

- An opening that says what the skill makes the agent do and when it
  applies. It names the duty to log, which `keeping-a-log.md` states, and it
  says what "green" and "red" mean.
- A statement of Alloy, Quint and a formalism.
- In the provenance block, a statement of a task and of the subject of the
  second campaign. It also states an obligation and the pairs of a family and
  an obligation.
- A statement of a runner, a witness, a world, a depth and a false green.
- A statement of the misses and of the idealisation list, in the reading
  order.
- A statement of the assumption behind `(1/k)^20`. Entry 045 of the log does
  not define `k`, and the skill says so. The formula assumes that each of the
  twenty steps makes one advancing choice among `k` equally likely choices.
  The skill calls it an estimate, not a measurement.
- In the second, fifth and sixth questions, a statement of an entry's kind,
  of a positioned name and a distinguished name, and of a promotion. The
  comment on `promote` says why a first child takes `freshKey`.
- In the idealisation list, one example: the 32-bit key against the models'
  unbounded integers.
- In the section on the search dial, a statement of what the focused
  instances narrow. In the section on narrowed models, a statement of what a
  narrowed violation and a narrowed green can show.
- A statement of the replay, in both files.
- A statement of the modules that change a model on purpose, before
  `mutant_`, `relax_` and `scenario_`.

The cleanup kept these words: "witness", "invariant", "trace", "green" and
"red", "control", "mutation", "obligation" and "catalogue". Each is a word of
the field or is explained where the file first uses it. It kept the citation
keys, the tool names and every code span.

## Corrections of the evidence

The review `model-led-core-k199` compared the text with the log and the
candidate lessons. The integration `model-led-core-k200` corrected these
statements. None of them changes a rule.

- **The cost figures.** 6888 s and 1209 s are the two tools' models of the
  task tree, not every model of each tool. The synthesis gives the finish
  models separate timings.
- **The decay of the tags.** Nine findings of one tool's model of the finish
  protocol, in entries 034 to 039, carry no class tag. The snapshot said "one
  whole column", and the cleanup said "the entries for one tool's models".
  Both were wider than the source.
- **The entries of the log's second half.** Entries 044, 045 and 046 are one
  for each of Quint's three models. The cleanup's "one for each tool's
  models" could not explain why there were three.
- **The self-certifying claim.** The trap hit three different claims, not
  three places in one claim, and the fourth time was in the repair of the
  third claim. The snapshot already had the error. Candidate lesson 2 names
  the claims: `FN-32`, `FN-24.a` and `FN-28`.

The trap "Satisfied by construction" now says that the invariant's violation
is unreachable. Its old wording said that the invariant is unreachable.

## Open points

- **The links to the evidence.** The skill links Grove's log and its
  candidate lessons on GitHub. Grove is archived, and Ravel holds the same
  files in `looper/docs/`. The links still resolve, so the cleanup kept them.
  The pack `README.md` still says that "Those records stay in Grove".
- **The description.** It keeps "argument surface" and "for free", which the
  body no longer uses. A change of description is substantive, so
  `proposals.md` proposes one.
- **The location of the log.** `proposals.md` proposes a rule.

## Pinned wording

The folder's conformance manifest, `plugins/design/conformance/rules.tsv`,
pins no phrase of these two files. Conformance does not read `craft/`. The
design brief notes that `references/instruments.md` repeats a phrase that the
engineering skill `checking-a-repository-wide-claim` pins. That file is
outside this cleanup, and `model-led-references-k103` replaces the copy.
