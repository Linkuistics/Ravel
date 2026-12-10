---
name: model-led-development
description: Route a specification question to the instrument that answers it, then let the checked model lead the implementation. Alloy answers with counterexample structures, and Quint answers with counterexample traces. A type system or an argument surface answers some questions for free, and often no model is needed at all. Use it when you write a design document or a specification, or implement against a model that already exists. Use it when you decide whether a property is worth modelling before you build it. Use it also when you distrust a green suite, a coverage report or a reachability table.
harnesses: [any]
---

# Model-led development

**A checked model guarantees that it is consistent with itself. It never
guarantees that the right properties were stated.** So a model does not remove
review. It moves the review from hundreds of lines of prose to roughly fifteen
invariant statements. That fact is the whole reason this skill exists. It is
also the skill's own honesty clause: what follows is prose about how to write
specifications, and nothing checks it.

> **Provenance.** Every rule here traces to a numbered entry in a log. The log
> was kept across two modelling campaigns. It is
> [`docs/formalism-findings.md`](https://github.com/Linkuistics/grove/blob/main/docs/formalism-findings.md)
> in `Linkuistics/grove`.
>
> **Entries 001–025** extract a tree-on-disk library under two formalisms: Alloy
> on its structure, and Quint on its operations. In that campaign, the model was
> written *before* each operation was implemented.
>
> **Entries 026–048 and the synthesis that closes the log** put Alloy 6 *and*
> Quint on the same behavioural questions about a workstream tool's own
> protocols. They worked against a catalogue of 129 obligations, matrixed across both
> families. That gives 258 `(family, obligation)` cells. **256 are complete, and
> two are declared Alloy gaps** (`TT-24.c`, `TT-24.d`). In this campaign the
> implementation was **already shipped and green**. That changes what a finding
> is: usually a correction to the specification, not a defect in the code.
>
> **Three key forms, each naming where to check a rule.** A key such as `[003]`
> is a log entry. `[synthesis]` is the closing sections of the log, from *What
> is being compared* onward. `[c1]`–`[c5]` are the five candidate lessons
> adjudicated in
> [`docs/candidate-lessons.md`](https://github.com/Linkuistics/grove/blob/main/docs/candidate-lessons.md).
> That document re-opened every model file that it cites, and it did not trust
> the sessions' own accounts of those files. It weakened or falsified some of
> what those sessions believed.
>
> The six-field entry format is in
> [`references/keeping-a-log.md`](references/keeping-a-log.md), and the full
> evidence table is in
> [`references/routing-table.md`](references/routing-table.md). **Rules with no
> entry behind them were not written.** The log names two instruments that it
> never ran, and they are marked *untested* wherever they appear.

## Route before you reach

**Count the states that the property mentions.** That count is mechanical, and
you can apply it *before* you choose a tool. A whole workstream's routing
reduced to it `[003]`:

| states mentioned | kind of question | instrument |
|---|---|---|
| **zero** | what does this print, in whose words, on which stream | **neither** — see *Questions no model can hold* |
| **one** | is this shape coherent, can it represent what I need | **structural** → Alloy: counterexample *structures* |
| **two or more** | does this operation preserve it, from any reachable state | **behavioural** → Quint: counterexample *traces* |

Count states, not verbs. The earlier version of this rule sorted by *shape
versus operation*. It mis-sorted "no key is ever reissued". That claim reads as
structural, and it quantifies over every past state `[002, 003]`.

**This table rests on the first campaign, and the second campaign did not
retest it.** The second campaign deliberately put *both* tools on behavioural
questions, to stress the split rather than to support it `[synthesis]`. What
that campaign supports is narrower, and it sits below. The blind spots of the
two families do differ, on two of three scopes. But what separated them was
**the shape that a property was stated in**, not temporal operators against
guarded actions. So route with this table, and do not read a two-family
comparison as evidence for it.

### Six free questions, before any model

Each question costs no tooling and no run, and each one retired real work.

1. **Does the target language already forbid it?** Two of eight structural
   claims were free from the type system. Modelling them taught nothing
   `[002]`. One leaf later, the same move at the seam folded three `Option`
   accessors into one view. It removed an obligation from every consumer, at
   the cost of one trait method `[004]`. Look for candidates in **the model's
   explanatory comments**. Its unenforced invariants hide there `[009, 014]`.
2. **Does the argument surface already forbid it?** An argument surface
   discharges an obligation the way a type does. *The species follows from the
   parts* became a verb-grammar rule. As a result, one refusal became
   unreachable by construction `[018]`. Another refusal was reachable in all
   three of its messages from a CLI that took an ordinal. It was unreachable
   from a verb that took the entry whose slot is taken `[021]`.
3. **Of every claimed isomorphism, are both directions stated?** The document
   said "isomorphic", and it stated only `parse(format(n)) == n`. The missing
   half meant that two filenames could name one entry. That is one key, one
   position and two files `[002]`.
4. **Can the *library* check what the language cannot forbid?** Six of seven
   obligations were genuinely uncheckable. The seventh cost one string test at
   two boundaries. It turned an escape from a locked tree into a refusal with
   recovery advice `[011]`.
5. **Is the discharge partial?** *The language forbids this* is a proof that you
   did not write down. `triple()` closed *neither* and left *both*. The
   qualification survived in the file that made the claim. It survived in
   **none** of the three artifacts that repeated it. Split a partial discharge
   into two named obligations. Never annotate it as one `[005]`.
6. **Is the language's comparison as fine as the model's?** A model compares
   its opaque sort by *identity*. `Eq` is any lawful equivalence, `Ord` is a
   total preorder, and `Hash` is neither. A conforming domain compared two parts
   as equal. It lost every promotion to a spurious refusal `[015]`. List the
   model's opaque atoms beside the trait bounds on the types that they stand
   for.

### How much will a model be worth to this work?

**The fraction of the work inside the model's stated scope.** You can read that
fraction from the model's own handoff block before a line is written `[009]`.
The table counts tests that name a model claim, across six pieces of one
library:

| the subject is… | naming a claim |
|---|---|
| the model's own subject (a plan interpreter, `insert`, `promote`, `rewrite`) | 30/48, 19/26, 17/24, 10/14 |
| beside it (a reading layer the model barely reaches) | 5/23 |
| outside it (a CLI) | 8/31, and none of the eight about the CLI |

Plan the test budget from that ratio, not from the model's quality `[016]`.

Two cautions apply to the counting. First, each figure is the leaf's **final**
account, after its review. The leaf that reviewed them revised three of the four
upward `[011, 013, 015]`. Second, **an account is counted and then read**. A
regex over the claim labels of one crate left 22 of 204 tests unclassified.
Every one of them was labelled, in a form that the pattern did not hold `[019]`.

**Then ask what the findings will be worth *to*. On existing code, the answer
is not the tests.** The second campaign modelled an implementation that was
already shipped and green. Across every entry that records the measure, **no
derived executable test is the modal outcome**.

About four material findings in five yielded nothing to run. In each of them,
the finding is that the catalogue never described behaviour that the model says
is fine. There is no defect, and the correction is a catalogue row
`[synthesis]`. So a model run against existing code buys **specification
correction**. **The phase that consumes it is documentation, not
implementation.** Budget that phase, or the model's output has no consumer.

**Two cost figures and one anti-figure, quoted rather than estimated.**
Authoring ran at **0.289 h per obligation** component-scoped, against **0.373
h** system-scoped. A comparison of first slice with first slice goes in the same
direction, 0.19 against 0.42. But both arms mix the cost of *building* a model
with the cost of *adding claims to one*. So neither figure is an estimate for a
new scope `[synthesis]`.

Roughly **4.2 h** went to *wrangling*: work on the tool, not on the problem.
Its largest single item was three hours in one session, on performance cliffs,
output-format discovery and a dead end `[synthesis]`. The anti-figure is
machine time. One family's column cost 6888 s of CPU, against 1209 s for the
other family's column, which ran *more* commands. The difference is that only
one of the two files carries integers, and their bitwidth arithmetic dominates
its cost. **Run cost tracks the data structure in the model, not the tool
family** `[synthesis]`.

### Questions no model can hold

Recording these is as load-bearing as recording the wins. A log without them
lets a reader conclude that reaching for a formalism is at worst neutral. It is
not.

- **Anything about strings, bytes, message text, argv or exit codes**, where the
  models hold no strings by design `[006, 018, 019, 020, 021]`.
- **Anything about the interval between two operations, across a process
  boundary.** A model of operations has no notion of a run *ending*, or of a
  tree being *met* rather than held `[024]`.
- **A refactor onto an already-checked library**, which inherits its models
  rather than needing new ones. Four of seven such leaves reached for no
  formalism, and none was the worse for it. What they needed instead were
  consumer-side instruments `[025]`.

## Writing a model that can be read

**Write the runner before you trust the tool.** Both Alloy and Quint report
*found nothing* with **exit code 0**. So a model whose result cannot be read is
not a checked model. That cost was paid twice, once per tool, and then a third time,
*on the runner built to prevent it*. A JVM too old to start Alloy
printed nothing. The runner recorded that silence as seven holding checks and
thirteen unfired witnesses `[002, 003]`.

**State two kinds of claim, not one.** Some claims must **hold** (`check`,
`inv_…`), and some must be **reached** (`run witness_…`, `wit_…`). The second
kind is the load-bearing half, in four ways:

- It is the **positive control that detects a dead tool.** When every witness
  fails at once, that is a signature that no real defect produces. A suite of
  must-hold claims alone cannot tell *it ran and found nothing* from *it never
  ran* `[003]`.
- It is the **test suite.** Four Alloy witnesses became executable tests. Not
  one `check` translated into anything runnable. A check says that the design is
  sound, and it gives you nothing to run `[004]`.
- It **explains why a law is there**, which the invariant list does not `[002]`.
- A witness live in **only one instance names the control** for a rule whose
  payoff no passing test observes `[012]`.

**Keep claims out of the transition relation.** Nothing that the document merely
claims is a global `fact`. Claims are named predicates, and every command
declares which claims it assumes. That lets one file hold both the corrected
design and a reproducible witness for each defect that the correction closes
`[002]`.

**Model a refusal as a transition, not as a disabled action.** The tools' own
idiom is a guard, which makes a refusal simply *not happen*. A refusal modelled
as an impossibility can never be shown reachable *or* dead. Totality gets a
pass/fail from this design: every operation is enabled for every argument, and
it returns an outcome `[003]`.

**State a property at the grain of its subject, not at the grain of an
action.** A property stated over **one action's own before/after pair** cannot
discover that its claim was quantified too widely. A property stated over **the
trace** can discover it. One claim accumulated its evidence from the pair of a
single operation, and it was *silently correct*. Then it was restated over the
trace, with the same tool and the same model, and only the statement shape
changed. It immediately produced a counterexample that nothing else had found
`[synthesis]`.

Pair-shaped is not a defect in itself. Twelve of the twenty-five properties of
that scope are pair-shaped, and each is the right grain. It is a defect exactly
when **the claim's subject is wider than one operation**.

**And a property discharged by a configuration, not by an observation, is
unfalsifiable at any grain.** One property was satisfied by
`not(hist.silentPark)`, the model's own dial spelled backwards. No grain check
detects that `[synthesis]`. Ask what would have to be *observed* for the claim
to fail. If the answer names a constant that you set, the claim is a
restatement.

**Record what the model does not establish, in the model file.** This record is
the worklist that the implementation reads first `[006]`. Two of its entries
were still paying out five leaves later `[022]`.

### Six traps

| trap | what it looks like | evidence |
|---|---|---|
| **Satisfied by construction** | An invariant the model's own construction makes unreachable is indistinguishable, from outside, from one that checked it. Subtree preservation was *arranged*, not checked | `[003, 012]` |
| **A scope constant in the specification** | A bound meant to limit *exploration*, used inside a pure function of the design, does not limit the search. It changes the spec | `[003]` |
| **Checking your own plumbing** | An executable state machine must *maintain* facts that a structural model can assert. Checking those facts tests your transition relation, not the design | `[003]` |
| **Prose inside a checked file is not checked** | A witness's doc comment said "a gap in the middle". Its predicate said only `at < max`. The refusal message transcribed the comment and was wrong for every leading hole | `[013]` |
| **A self-certifying claim** | A claim stated over the model's own history, flags or classifier cannot fail. The facts that it reads are written by exactly the steps that it is about. **And the repair carries the trap one level down.** The repair is *record the fact at the step that establishes it*, and it puts the flag in the hands of the same steps. So **every recorded fact owes a control that can make a step omit or falsify it**. One node hit this trap four times: in three places in one claim's expression, and a fourth time in the repair of the first three <!-- tc: depart synonym-rotation because "repair" names a change to code, a model or a control, and "correct" names a change to prose or a specification --> | `[c2]` |
| **A self-calling witness** | A witness written by calling the definition that it is about stops measuring the moment that definition is repaired. One went from reached in 3,410 traces to unreached in 8,000 samples the instant its subject was repaired: *"not because the defect went away but because the sentence had come to mean something else"*. There was no error, no red and no signal at all. The repair is to write the pre-repair conjuncts **inline** and to rename the witness. That makes it an A/B on one world | `[c5]` |

Two sampling notes apply. First, unreachability under `quint run` is **sampled,
not proved** `[003]`. Second, a failure mode enabled at every step starves every
interesting trace. So put it behind a constant, and give the rare instance its
own sample budget `[003]`. Cost is a cliff rather than a slope `[002]`.

**A long transaction starves its own witnesses, and the arithmetic is the whole
warning.** Take a transaction of roughly twenty steps, with every environment
action enabled at every step. An unfocused search reaches the end with
probability `(1/k)^20`. At 8,000 samples, **every claim from the commit onward
would have been reported green on a witness that never landed** `[045]`.

The remedy is a *search dial* (a budget, a phase set and a kind set), plus
focused instances built on it. The dial must **remove no behaviour**. The
unfocused world grants a budget that no trace can spend, at every phase, of
every kind. Every property is still checked there. A third of that model's
authoring cost went to making witnesses reachable. Two rounds of *this witness
does not land, why* were findings in their own right `[045]`.

**Quote a model-checked result with its depth, or it is the scope trap restated
as a result.** A bounded check reported no violation over all 61 properties at
depth 4. But the protocol's shortest path from entry to a settled refusal is
**eleven steps**. So the check covered the beginning of the transaction. It said
nothing about the commit, either handoff, disposal or recovery `[045]`.

And when you budget such a run, **adding properties was nearly free and depth
was not**. Three invariants at depth 3 took 373 s, against 377 s for 61
invariants at depth 4. So 58 extra properties cost almost nothing there. Read
that pair as a bound on the *property count*, not as an isolation of depth. The
pair moves both operands at once. The same model took 445 s when three added
constants widened its state at no extra depth.

Price the property count as cheap, and expect depth and state width to be where
the time goes. Quote the depth beside the result `[045]`.

### Narrowing the world — the conditional, not the caution

> **A narrowed world is evidence about the wide one only when the narrowing is a
> strict subset that still reaches the subject** `[c3]`.

Both halves are load-bearing, and this corpus violated each of them. The
**subset** property is what makes a violation found narrow a violation wide. It
is established by hand, and twice it had to be established after the fact
`[c3]`. **Reachability** is what makes a *green* mean anything, and **five
modules failed it**. Each was narrowed until the thing that it was mutating
could no longer happen:

- an environment that never reaches the foreign marker that its control names
- a budget under which the mutated write can never fire
- a focus constant whose action menu excludes the operation being controlled
- a crash-only environment that cannot reach the in-transaction hand edit that
  its overlap needs
- a scenario at one entry that hid an un-evacuated-entry defect from the session
  that wrote it `[c3]`

So narrowing is a sound way to **hunt a counterexample that the sampler never
drew**. It is an unsound way to **read a green**. The corpus reached its own
compression independently three times, and it is the sentence to carry: **a
mutant module's environment is part of its control.**

**The earlier form, *false greens are found by narrowing, not widening*, is
retired, not softened.** The evidence runs five to one against its first half.
Its second half is falsified twice. First, a dead control was repaired by
*widening* its bound, and it fired in 1.5 s.

Second, a declared impossibility died when someone simply ran the deeper
attempt. The impossibility was an argument, from a state-count estimate, that a
check could not be run. The deeper attempt reached the state in **fourteen
states and 8.9 seconds**. It did so against two commands, already in the same
file, that had reached both boundaries `[c3]`.

The catalogue gained a rule from it, and that rule generalises past that one
cell. **A modelling language's failure to meet a catalogue row is established
by running the deeper attempt, never by costing it in prose** `[c3]`.

## Implementing against a checked model

**Read the model in this order.**

1. **The misses.** They are the specification of what you must get right
   unaided. One sentence of them located every line of undefended prose in a
   leaf before any code existed `[006]`.
2. **The idealisation list.** Each idealisation is a **refusal class** that the
   implementation will need and the model cannot name. Three are no strings, no
   bytes and unbounded integers. Reading the list in advance produces all of
   them at once. Otherwise they come one at a time, as the types demand them
   `[009]`.
3. **The witnesses.** They are the test suite, and they say which cases are live
   `[004, 012]`.
4. **The comments.** The hardest arithmetic of `promote` existed nowhere but in
   one paragraph of prose inside the model `[014]`. That arithmetic is that a
   promotion consumes no key. So a first child takes `freshKey`, not
   `freshKey + 1`.
5. **The invariants**, last. For three leaves running, they agreed with what the
   document already said `[012, 016]`.

**Quote the claim's predicate beside the assertion, not its name.** Two tests
named a claim and checked something weaker. `v.seen = n` became string
equality, and `Malformed` became *not an entry*. Both drifted toward the
property that was easier to observe. The citation made the drift invisible. The
repair costs one comment `[005]`.

**A witness predicate is a discriminator, not a characterisation.** It says that
this case is not that one. It does not say what this case looks like, and the
picture in the reader's head fills the gap silently. **A message may claim only
what the predicate that selected it proves.** So take each clause of an error
message, and name the carried value behind it. The clause with no value behind
it is the defect `[013]`.

**A missing witness is invisible in a way a failing one is not.** A model
declines to support a case by having no witness for it. And nobody asks a runner
about a case that they think is live. So for each case that a refusal
enumerates, **name the argument that reaches it**. Half of one documented
refusal was unreachable, because targets are named by key and the thing that it
named carries none `[014]`.

**When a model excludes a domain by design, that exclusion is a worklist, not a
disclaimer.** Three of five defects in one leaf sat in the three domains that
the model's handoff names as excluded. The exclusions had been written two
leaves before the defects `[011]`. Prose that covers an idealisation must be
**quantified over the property**. Never write it as a list of the operations
that exist today. There is no typechecker for prose, and the next operation
falls off the list `[012]`.

**Re-run the unchanged model as a control after every code change.** It
separates *the code was wrong* from *the specification moved*, and only the
first is a repair `[011]`. It stays cheap: twenty seconds and four minutes for
the two suites. It is bought as a control, not as a step.

**Where a model and a test disagree, the model wins and the test changes.** That
is the premise that a model-led workstream runs on. Here is the qualification
that six leaves of evidence actually support. Across `[011]`–`[016]`, **no claim
in either model ever moved.** What moved was code, and twice a *comment*.

One change tightened a witness comment that overstated its own predicate
`[013]`. The other recorded a domain that neither model could pose `[015]`. So
treat a claim that has to move as a finding about the specification, not as a
licence to edit one.

**Rarity in a model measures the simulator, not your test.** One state was
reached in 0.07% of traces, and it needed its own sample budget to find at all.
In the implementation, one line of a fault seam reached it deterministically.
Ask what *steers* into a state, not what stumbles into it `[014]`.

**Nothing checks that the code matches the model.** That gap stayed unchanged
across the whole corpus `[004, 006, 009]`, and it grows more expensive as more
tests cite claims. The only discipline that substitutes for a checker is the
citation above. And that citation reads clean when it is broken.

## The instruments that are not formalisms

These instruments found most of what this corpus found. The detail, and when
each instrument fails, are in
[`references/instruments.md`](references/instruments.md).

- **Mutation controls, in their isolating form.** Breaking the implementation
  and watching the tests go red takes minutes. It needs no tooling, and it works
  with any suite. It is still the only thing that distinguishes a suite that
  holds from one written to pass `[006]`. **But going red is not enough.** A
  control earns a claim only when it is shown to kill that claim **for the
  reason claimed** `[c1]`. Three named controls were found doing the other
  thing, while they read identically from outside:
  - One turned its obligation red through a defect in the coverage sweep, not
    through the behaviour that it named.
  - One always fired through *one half* of a two-part claim, because its world
    could never reach the other half.
  - One went red under both the old wording and the repaired one, *"which is evidence that the new operand was never exercised rather than that it was controlled"* `[c1]`.

  What establishes the link is the **isolating** measurement. **Run each part of
  the claim as its own check over the same world, and show the others stay
  green.** Mutate the **assumption**, not the happy path `[007]`. Use **one
  control per mechanism**, not one per property `[009]`.
- **An adversarial reader briefed to attack one named judgement.** It made five
  of six findings in one pass, including two that the models could not reach
  `[005]`. See the sibling skill `doubt-driven-development`.
- **A design-time reachability table, transcribed into a suite.** It is worth
  writing and worth distrusting at the same time. One table across four leaves
  had four corrected rows, by four *different* mechanisms
  `[019, 022, 023, 024]`.
- **Enumerate, then classify.** Use it for any *this is gone* claim, in
  preference to a grep. It is complete by construction, where a pattern list is
  complete only as far as the list `[025]`.
- **An error message read as a specification.** For every error variant whose
  message describes a *persistent* state, ask which of your own commands can
  meet that state later `[024]`.
- **A coverage report needs one mutation per reported obligation**, and even
  then it is not sufficient. A conformance kit can distinguish *no samples* from
  *samples*. It cannot distinguish *samples* from *samples that pose the
  question*, and that distinction is invisible from inside `[020]`. One
  **two-direction** coverage assertion was built precisely to stop a cell being
  credited without evidence. It asserted the manifest in both directions. It
  passed while the evidence of one cell came from a world in which the
  obligation was **false** `[c4]`.
- **Run every module against every claim the model has, not the ones it
  declares.** A `mutant_`, `relax_` or `scenario_` instance carries only the
  commands written inside it, and that rule is correct. Each instance exists
  precisely because some obligation behaves differently there. So to inherit
  the library's commands would assert the opposite of what the instance is for.
  The hazard is the shadow of that rule: **a module that falsifies a claim it
  does not declare hides it by design** `[c4]`. Two sweeps of the full claim
  library against one candidate module returned **four unlooked-for findings and
  no clean result** `[c4]`. And the obligation is bounded, which the advocates
  of the sweep usually omit. **Run the sweep and record what it says.** To
  repair what it finds may cost far more. One such repair needed a new constant
  in *every* module instantiation (2 in one file, 37 in another). It was cut as
  its own task and then abandoned `[c4]`.

## What this evidence does not support

- **"A model beats prose of equivalent length at the implementation site" is not
  supported.** A pre-registered probe gave a fresh context the prose alone. That
  context violated **zero** model claims, on a suite with a demonstrated live
  control. It failed only on literal wordings of its scorer's own messages
  `[017]`.
- **What replaces it is narrower and better supported:** a model pays for itself
  **upstream**, in the prose that it corrects. A session that implements against
  already-corrected prose gets most of the benefit without reading the model. So
  the question at the implementation site is not *model or prose?* It is **has
  this prose been through a model yet?** `[017]`
- **If you run such a comparison, have a party that implements neither arm
  write the measure, from the claims alone.** Settling the *claims* in advance
  was not enough. A test is a claim plus an assertion. All four failures landed
  on assertion wording that the scoring arm had authored `[017]`.
- **Property-based testing is the instrument this corpus names and never runs.**
  Its examples are `format(parse(f)) == f` for a grammar `[004, 020]`, and
  `walk(shuffle(l)) == walk(l)` for an order-independence claim `[006]`. Three
  leaves reached for it, and none ran it. That pattern is the finding, and the
  row stays *untested*.
- **The counterfactuals of a falsification do not predict the next one.** A
  counterfactual written at the moment of a falsification describes *that*
  mechanism. Across four leaves, the mechanisms did not repeat once. Stated
  plainly, that is a predictive record of 0 for 2 `[024]`.
- **How many greens were sound is unmeasured, and the hit rate is not it.** No
  arm ever ran without controls. So what the second campaign measured is the hit
  rate of **looking**. Ten sessions went looking for an empty green, and **ten
  found one**, across fifteen named obligations plus three defects in the runner
  itself `[c1]`. That is a strong argument for looking. It is *not* a
  measurement of how much rot there was. To read it as one is the same error
  that the rest of this skill is about.
- **Nothing about either tool in general.** The evidence covers one subject, one
  pair of pinned versions, one team and one methodology `[synthesis]`. And the
  second campaign could not retest *the model leads profitably* at all. Its
  implementation already existed and was green, so the counterfactual was
  unavailable `[synthesis]`.
- **The two families' finding counts are not a fair race.** One column ran nine
  finish slices and four lifecycle slices, against one of each for the other
  column. The counting rule scores *what was written down as a finding*. An
  unrecorded modelling choice and a recorded catalogue finding are the same
  event, and only one of them counts `[synthesis]`. Uncorrected, the census read
  the two columns as sharing **nothing at all**. That was an artifact: each
  column tagged its own findings in good faith before replay. **A pre-replay
  census is not a measurement. It is a pair of self-reports** `[synthesis]`.
- **An independence barrier over two models is not a barrier while their common
  ancestor is writable.** Four sessions of one column edited the shared claim
  catalogue before the other column existed. So the second column read
  corrected text. It could not rediscover what had been removed from its search
  space. Its competitor's uniqueness tags there are true and uninformative
  `[synthesis]`. **Freeze the document that both models descend from, not just
  the models.**
