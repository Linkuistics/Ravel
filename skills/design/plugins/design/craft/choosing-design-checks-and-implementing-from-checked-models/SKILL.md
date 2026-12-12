---
name: choosing-design-checks-and-implementing-from-checked-models
description: Choose what can answer a question about a specification, then let a checked model lead the implementation. Alloy models structure and answers with counterexample structures, and Quint models state machines and answers with counterexample traces. The type system or the arguments that a command accepts answer some questions at no cost, and often no model is needed at all. Use it when you write a design document or a specification, or implement against a model that already exists. Use it when you decide whether a property is worth modelling before you build it. Use it also when you distrust a green test suite, a coverage report or a reachability table.
harnesses: [any]
---

# Model-led development

This skill helps you decide how to check a design before and while you build
it. You sort each question about a specification by what can answer it. The
answer can be the type system, the arguments that a command accepts, a formal
model, a test, or nothing. When a formal model answers, you write the model so
that its result can be read, and you implement against it. The skill also says
what its evidence does not support.

Use it when you write a design document or a specification, and when you
implement against a model. Use it also when you distrust a green test suite, a
coverage report or a reachability table. A suite is green when every test in
it passes, and red when a test fails. In a session that reaches for a
modelling tool or runs one, add an entry to a log before the session ends. The
entry says what the tool caught and missed. The file
[`references/keeping-a-log.md`](references/keeping-a-log.md) gives the six
fields of an entry.

Two modelling tools appear throughout. **Alloy** is a language for models of
structure. Its analyser searches a bounded space of instances, and it reports
a counterexample *structure* that breaks a claim. **Quint** is a language for
models of state machines. Its simulator and its model checkers report a
counterexample *trace*: a sequence of states that ends where a claim fails.
Each is a *formalism*, a tool family that checks a model against stated
claims.

**A checked model guarantees that it is consistent with itself. It never
guarantees that the right properties were stated.** So a model does not remove
review. It moves the review from hundreds of lines of prose to roughly fifteen
invariant statements. That fact is the whole reason this skill exists. It also
applies to this skill: what follows is prose about how to write
specifications, and nothing checks it.

> **Provenance.** Every rule here traces to a numbered entry in a log. The log
> was kept across two modelling campaigns. It is
> [`docs/formalism-findings.md`](https://github.com/Linkuistics/grove/blob/main/docs/formalism-findings.md)
> in `Linkuistics/grove`. In the log, a *task* is one unit of planned work,
> done in one session. Several entries count evidence in tasks.
>
> **Entries 001–025** follow the extraction of a library that keeps a tree of
> files on disk. Alloy modelled its structure, and Quint modelled its
> operations. In that campaign, the model was written *before* each operation
> was implemented.
>
> **Entries 026–048 and the synthesis that closes the log** put Alloy 6 *and*
> Quint on the same behavioural questions. The questions were about the
> protocols of a tool that runs a workstream as a tree of tasks. The work
> followed a catalogue of 129 obligations, each a behaviour that the tool
> must have. Each tool family modelled every obligation, so the work had 258
> pairs of a family and an obligation. **256 are complete, and Alloy declared
> two out of its reach** (`TT-24.c`, `TT-24.d`).
>
> In this campaign the implementation was **already shipped and green**. That
> changes what a finding is: usually a correction to the specification, not a
> defect in the code.
>
> **Three forms of citation key, each naming where to check a rule.** A key
> such as `[003]` is a log entry. `[synthesis]` is the closing sections of the
> log, from *What is being compared* onward. `[c1]`–`[c5]` are five candidate
> lessons, each judged in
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

## Count the states before you choose a tool

**Count the states that the property mentions.** That count is mechanical, and
you can apply it *before* you choose a tool. The choice of instrument for a
whole workstream came down to this count `[003]`:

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
questions, to stress the split rather than to support it `[synthesis]`.

What that campaign supports is narrower, and it sits below. The blind spots of the
two families do differ, on two of three scopes. But what separated them was
**the shape that a property was stated in**. It was not the difference between
Alloy's temporal operators and Quint's guarded actions. So route with this
table, and do not read a two-family comparison as evidence for it.

### Six questions that cost nothing, before any model

Each question costs no tooling and no run, and each one removed real work.

1. **Does the target language already forbid it?** Two of eight structural
   claims were free from the type system. Modelling them taught nothing
   `[002]`. One task later, the same move folded three `Option` accessors into
   one view. The move was at the interface between the library and its users.
   It removed an
   obligation from every user of the library, at the cost of one trait method
   `[004]`. Look for candidates in **the model's explanatory comments**. Its
   unenforced invariants hide there `[009, 014]`.
2. **Do the command's arguments already forbid it?** The set of arguments that
   a command accepts can meet an obligation the way a type does. In the
   library, an entry is a file or a directory, and that is its kind. One model
   assumed that the kind of an entry follows from its parts. The parts are the
   piece of its name that the library leaves to its user. That assumption
   became a rule of the command grammar: an argument names a kind only where
   the operator chooses one. No command that builds a directory accepts the
   content of a file. So the refusal of file content for a directory became
   unreachable by construction `[018]`. Another refusal said that no entry
   held a given position. A command that took a position number could reach
   it, in all three of its messages. A command that took an existing entry
   could not reach it, because that entry already holds its position `[021]`.
3. **Of every claimed isomorphism, are both directions stated?** The document
   said "isomorphic", and it stated only `parse(format(n)) == n`. The missing
   half meant that two filenames could name one entry. That is one key, one
   position and two files `[002]`.
4. **Can the *library* check what the language cannot forbid?** Six of seven
   obligations were genuinely uncheckable. The seventh cost one string test at
   two boundaries. It turned an escape from a locked tree into a refusal with
   recovery advice `[011]`.
5. **Does the language meet only part of the obligation?** *The language
   forbids this* is a proof that you did not write down. In the library, a
   name has one of two forms. A *positioned* name carries a position number,
   a key and its parts. A *distinguished* name marks the one special child of
   a directory, and it has no position and no key. Every name must have
   exactly one of the two forms. One accessor, `triple()`, returned the
   position, the key and the parts, or nothing. Its type ruled out a name
   that is *neither*. But a separate method reported the form of the name. So
   a name could return a triple and also report itself distinguished, and the
   type still allowed *both*. The file that made the claim stated that limit.
   **None** of the three documents that repeated the claim kept it. Split a partly met
   obligation into two named obligations. Never record it as one met
   obligation `[005]`.
6. **Is the language's comparison as fine as the model's?** A model compares
   its opaque sort by *identity*. An opaque sort is a type whose values the
   model never looks inside. Two of its values are equal only when they are
   the same value. `Eq` is any lawful equivalence, so two different values
   can compare equal. `Ord` is a total preorder, and `Hash` is neither. A
   *promotion* turns a file into a directory with the same position and key.
   The content of the file becomes the directory's distinguished child. An
   implementation that obeyed every trait law compared the parts of a file
   and of its new directory as equal. So the file seemed to hold the new
   directory's place already. Every promotion then failed with a refusal that
   should not have happened `[015]`. List the
   model's opaque atoms beside the trait bounds on the types that they stand
   for.

### How much will a model be worth to this work?

**The fraction of the work inside the model's stated scope.** You can read that
fraction before a line of code is written `[009]`. It is in the model's
handoff block: the section that tells the implementation what the model
covers and what it leaves out. The table counts tests that name a model claim,
across six pieces of one library:

| the subject is… | naming a claim |
|---|---|
| the model's own subject (a plan interpreter, `insert`, `promote`, `rewrite`) | 30/48, 19/26, 17/24, 10/14 |
| beside it (a reading layer the model barely reaches) | 5/23 |
| outside it (a CLI) | 8/31, and none of the eight about the CLI |

Plan the test budget from that ratio, not from the model's quality `[016]`.

Two cautions apply to the counting. First, each figure is the task's **final**
count, after its review. The task that reviewed them revised three of the four
upward `[011, 013, 015]`. Second, **a count must be read as well as counted**.
A regex over the claim labels of one crate left 22 of 204 tests unclassified.
Every one of them was labelled, in a form that the pattern did not hold `[019]`.

**Then ask what the findings will be worth *to*. On existing code, the answer
is not the tests.** The second campaign modelled an implementation that was
already shipped and green. Across every entry that records the
measure, **the most common outcome is no executable test derived from the
finding**.

About four material findings in five yielded nothing to run. In each of them,
the finding is that the catalogue never described behaviour that the model says
is fine. There is no defect, and the correction is a catalogue row
`[synthesis]`. So a model run against existing code buys **specification
correction**. **The phase that consumes it is documentation, not
implementation.** Budget that phase, or the model's output has no consumer.

**Two cost figures and one warning, quoted rather than estimated.** Authoring
ran at **0.289 h per obligation** for models scoped to one component, against
**0.373 h** for models scoped to the whole system. A comparison of each scope's
first increment of modelling goes in the same direction, 0.19 against 0.42. But
both arms mix the cost of *building* a model with the cost of *adding claims to
one*. So neither figure is an estimate for a new scope `[synthesis]`.

Roughly **4.2 h** went to work on the tool rather than on the problem. Its
largest single item was three hours in one session, on performance cliffs,
output-format discovery and a dead end `[synthesis]`.

The warning is about machine time, on one scope, the task tree. There, one
tool's model cost 6888 s of CPU. The other tool's model of the same scope
cost 1209 s, and it ran *more* commands. The difference is that only the
first of those two files carries integers, and their bitwidth arithmetic
dominates its cost. **Run cost tracks the data structure in the model, not the tool
family** `[synthesis]`.

### Questions no model can hold

Recording these matters as much as recording the wins. A log without them
lets a reader conclude that reaching for a formalism is at worst neutral. It is
not.

- **Anything about strings, bytes, message text, argv or exit codes**, where the
  models hold no strings by design `[006, 018, 019, 020, 021]`.
- **Anything about the interval between two operations, across a process
  boundary.** A model of operations has no notion of a run *ending*. It also
  cannot express a later run that *meets* a tree on disk, rather than holding
  it `[024]`.
- **A refactor onto an already-checked library**, which can rely on that
  library's models rather than need new ones. Four of seven such tasks reached
  for no formalism, and none was the worse for it. What they needed instead
  were instruments on the side of the code that uses the library `[025]`.

## Writing a model that can be read

**Write the runner before you trust the tool.** A runner is the script that
runs each check and reports each result by name. Both Alloy and Quint report
*found nothing* with **exit code 0**. So a model whose result cannot be read is
not a checked model.

That cost was paid twice, once per tool, and then a third
time, *on the runner built to prevent it*. A JVM too old to start Alloy printed
nothing. The runner recorded that silence as seven holding checks and thirteen
unfired witnesses `[002, 003]`.

**State two kinds of claim, not one.** Some claims must **hold** (`check`,
`inv_…`), and some must be **reached** (`run witness_…`, `wit_…`). A claim that
must be reached is a *witness*: a case that the model must show can happen. The
second kind is the half that matters more, in four ways:

- It is the **positive control that detects a dead tool.** When every witness
  fails at once, that is a signature that no real defect produces. A suite of
  must-hold claims alone cannot tell *it ran and found nothing* from *it never
  ran* `[003]`.
- It is the **test suite.** Four Alloy witnesses became executable tests. Not
  one `check` translated into anything runnable. A check says that the design is
  sound, and it gives you nothing to run `[004]`.
- It **explains why a law is there**, which the invariant list does not `[002]`.
- A witness that is reached in **only one configuration of the model names the
  control** for a rule whose payoff no passing test observes `[012]`.

**Keep claims out of the transition relation.** Nothing that the document merely
claims is a global `fact`. Claims are named predicates, and every command
declares which claims it assumes. That lets one file hold both the corrected
design and a reproducible witness for each defect that the correction closes
`[002]`.

**Model a refusal as a transition, not as a disabled action.** The tools' own
idiom is a guard, which makes a refusal simply *not happen*. A refusal modelled
as an impossibility can never be shown reachable *or* dead. This design makes
totality a check that passes or fails: every operation is enabled for every
argument, and it returns an outcome `[003]`.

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

**And a property met by a configuration, not by an observation, is
unfalsifiable at any grain.** One property was satisfied by
`not(hist.silentPark)`, the model's own setting, negated. No grain check
detects that `[synthesis]`. Ask what would have to be *observed* for the claim
to fail. If the answer names a constant that you set, the claim is a
restatement.

**Record what the model does not establish, in the model file.** This record is
the worklist that the implementation reads first `[006]`. Two of its entries
were still producing findings five tasks later `[022]`.

### Six traps

| trap | what it looks like | evidence |
|---|---|---|
| **Satisfied by construction** | An invariant whose violation the model's own construction makes unreachable is indistinguishable, from outside, from one that checked it. Subtree preservation was *arranged*, not checked | `[003, 012]` |
| **A scope constant in the specification** | A bound meant to limit *exploration*, used inside a pure function of the design, does not limit the search. It changes the spec | `[003]` |
| **Checking your own plumbing** | An executable state machine must *maintain* facts that a structural model can assert. Checking those facts tests your transition relation, not the design | `[003]` |
| **Prose inside a checked file is not checked** | A witness's doc comment said "a gap in the middle". Its predicate said only `at < max`. The refusal message transcribed the comment and was wrong for every leading hole | `[013]` |
| **A self-certifying claim** | A claim stated over the model's own history, flags or classifier cannot fail. The facts that it reads are written by exactly the steps that it is about. **And the repair carries the trap one level down.** The repair is *record the fact at the step that establishes it*, and it puts the flag in the hands of the same steps. So **every recorded fact owes a control that can make a step omit or falsify it**. One group of related tasks hit this trap four times. Three were in three different claims: the antecedent of one, the guard of another and the consequent of a third. The fourth was in the repair of the third claim <!-- tc: depart synonym-rotation because "repair" names a change to code, a model or a control, and "correct" names a change to prose or a specification --> | `[c2]` |
| **A self-calling witness** | A witness written by calling the definition that it is about stops measuring the moment that definition is repaired. One went from reached in 3,410 traces to unreached in 8,000 samples the instant its subject was repaired: *"not because the defect went away but because the sentence had come to mean something else"*. There was no error, no red and no signal at all. The repair is to write the pre-repair conjuncts **inline** and to rename the witness. That makes it an A/B comparison within one model | `[c5]` |

Two sampling notes apply. First, unreachability under `quint run` is **sampled,
not proved** `[003]`. Second, a failure mode enabled at every step starves every
interesting trace. So put it behind a constant, and give the rare instance its
own sample budget `[003]`. Cost rises suddenly, not gradually `[002]`.

**A long transaction starves its own witnesses, and the arithmetic shows why.**
Take a transaction of roughly twenty steps, with every environment action
enabled at every step. An unfocused search reaches the end with probability
`(1/k)^20` `[045]`. At 8,000 samples, **every claim from the commit onward
would have been reported green on a witness that never landed** `[045]`.

The log does not define `k`. The formula assumes that each of the twenty steps
must make one advancing choice among `k` equally likely choices. Read it as an
estimate under that assumption, not as a measurement.

The remedy is a *search dial* (a budget, a phase set and a kind set), plus
focused instances built on it. The dial must **remove no behaviour** from the
unfocused world, the model with no narrowing. That world grants a budget that
no trace can spend, at every phase, of every kind. Every property is still
checked there.

The focused instances do narrow the world, so that a witness can land. A third
of that model's authoring cost went to making witnesses reachable. Two rounds
of *this witness does not land, why* were findings in their own right `[045]`.
The next section says what a passing result from a narrowed world can show.

**Quote a model-checked result with its depth, or it is the scope trap restated
as a result.** The depth is the number of steps that the check explored. A
bounded check reported no violation over all 61 properties at depth 4. But the
protocol's shortest path from entry to a settled refusal is **eleven steps**.
So the check covered the beginning of the transaction. It said nothing about
the commit, either handoff, disposal or recovery `[045]`.

And when you budget such a run, **adding properties was nearly free and depth
was not**. Three invariants at depth 3 took 373 s, against 377 s for 61
invariants at depth 4. So 58 extra properties cost almost nothing there. Read
that pair as a bound on the *property count*, not as an isolation of depth. The
pair moves both operands at once. The same model took 445 s when three added
constants widened its state at no extra depth.

Price the property count as cheap, and expect depth and state width to be where
the time goes. Quote the depth beside the result `[045]`.

### When a narrowed model counts as evidence

A model's *world* is the set of behaviours that its environment and its
constants allow. To narrow the world is to restrict it, so that a search
reaches fewer states.

> **A narrowed world is evidence about the wide one only when the narrowing is a
> strict subset that still reaches the subject** `[c3]`.

Both halves are required, and these campaigns violated each of them. The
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
drew**. It is an unsound way to **read a green**. Three places in the evidence
reached the same summary independently. It is the sentence to carry: **a
mutant module's environment is part of its control.**

A violation found in a narrowed world that is a strict subset is a violation in
the wide world. A narrowed green means nothing until the narrowed world reaches
the subject. Even then, it covers only the behaviours that the narrowed world
keeps. It never shows that the wide world is green. That claim rests on the
unfocused world, where every property is checked.

**The earlier form, *false greens are found by narrowing, not widening*, is
retired, not softened.** A *false green* is a check that passes when it should
not. The evidence runs five to one against the form's first half. Its second
half is falsified twice. First, a dead control was repaired by *widening* its
bound, and it fired in 1.5 s.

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

1. **The misses**, the model's record of what it does not establish. They are
   the specification of what you must get right unaided. One sentence of them
   located every line of undefended prose in a task before any code existed
   `[006]`.
2. **The idealisation list**, the ways in which the model simplifies the real
   system. Each idealisation is a **refusal class** that the implementation
   will need and the model cannot name. Three are no strings, no bytes and
   unbounded integers. For example, both models treated integers as
   unbounded, but the library stored a key in 32 bits. So the implementation
   needed a refusal for a name that already carries the largest key, because
   no next key exists. Reading the list in advance produces all of them at
   once. Otherwise they come one at a time, as the types demand them `[009]`.
3. **The witnesses.** They are the test suite, and they say which cases are live
   `[004, 012]`.
4. **The comments.** The hardest arithmetic of `promote` existed nowhere but in
   one paragraph of prose inside the model `[014]`. A promotion gives the new
   directory the key that the file already had, so it consumes no key. So the
   first child added to the new directory takes `freshKey`, the next unused
   key, not `freshKey + 1`. The wrong choice leaves a permanent hole in the
   sequence of keys, and every invariant still passes.
5. **The invariants**, last. For three tasks running, they agreed with what the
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
disclaimer.** Three of five defects in one task sat in the three domains that
the model's handoff names as excluded. The exclusions had been written two
tasks before the defects `[011]`. Prose that covers an idealisation must be
**quantified over the property**. Never write it as a list of the operations
that exist today. There is no typechecker for prose, and the next operation
falls off the list `[012]`.

**Re-run the unchanged model as a control after every code change.** It
separates *the code was wrong* from *the specification moved*, and only the
first is a repair `[011]`. It stays cheap: twenty seconds and four minutes for
the two suites. It is bought as a control, not as a step.

**Where a model and a test disagree, the model wins and the test changes.** That
is the premise that a model-led workstream runs on. Here is the qualification
that six tasks of evidence actually support. Across `[011]`–`[016]`, **no claim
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
across both campaigns `[004, 006, 009]`, and it grows more expensive as more
tests cite claims. The only discipline that substitutes for a checker is the
citation above. And that citation reads clean when it is broken.

## The instruments that are not formalisms

These instruments found most of what the two campaigns found. The detail, and
when each instrument fails, are in
[`references/instruments.md`](references/instruments.md).

- **Mutation controls, in their isolating form.** Breaking the implementation
  and watching the tests go red takes minutes. It needs no tooling, and it works
  with any suite. It is still the only thing that distinguishes a suite that
  holds from one written to pass `[006]`. **But going red is not enough.**
  A control earns a claim only when it is shown to kill that claim **for the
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
  `[005]`. The skill `challenging-decisions-during-development` describes this reader.
- **A design-time reachability table, transcribed into a suite.** It is worth
  writing and worth distrusting at the same time. One table across four tasks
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
  declares.** A module that changes the model on purpose, such as a `mutant_`,
  `relax_` or `scenario_` instance, carries only the commands written inside
  it, and that rule is correct. Each instance exists precisely because some
  obligation behaves differently there. So to inherit the library's commands
  would assert the opposite of what the instance is for. The hazard is the
  shadow of that rule: **a module that falsifies a claim it does not declare
  hides it by design** `[c4]`. Two sweeps of the full claim library against one
  candidate module returned **four unlooked-for findings and no clean result**
  `[c4]`. And the obligation is bounded, which the advocates of the sweep
  usually omit. **Run the sweep and record what it says.** To repair what it
  finds may cost far more. One such repair needed a new constant in *every*
  module instantiation (2 in one file, 37 in another). It was cut as its own
  task and then abandoned `[c4]`.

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
- **Property-based testing is the instrument that the log names and never
  runs.** Its examples are `format(parse(f)) == f` for a grammar `[004, 020]`,
  and `walk(shuffle(l)) == walk(l)` for an order-independence claim `[006]`.
  Three tasks reached for it, and none ran it. That pattern is the finding, and
  the row stays *untested*.
- **The counterfactuals of a falsification do not predict the next one.** A
  counterfactual written at the moment of a falsification describes *that*
  mechanism. Across four tasks, the mechanisms did not repeat once. Stated
  plainly, that is a predictive record of 0 for 2 `[024]`.
- **How many greens were sound is unmeasured, and the hit rate is not it.** No arm ever ran without controls. So what the second campaign measured
  is the hit rate of **looking**. Ten sessions went looking for an empty green,
  a check that passed without testing anything, and **ten found one**. They found it across
  fifteen named obligations plus three defects in the runner itself `[c1]`.
  That is a strong argument for looking. It is *not* a measurement of how much
  rot there was. To read it as one is the same error that the rest of this
  skill is about.
- **Nothing about either tool in general.** The evidence covers one subject, one
  pair of pinned versions, one team and one methodology `[synthesis]`. And the
  second campaign could not retest *the model leads profitably* at all. Its
  implementation already existed and was green, so the counterfactual was
  unavailable `[synthesis]`.
- **The two families' finding counts are not a fair race.** One tool's models
  ran nine increments on the finish protocol and four on the lifecycle,
  against one of each for the other tool. The counting rule scores *what was
  written down as a finding*. An unrecorded modelling choice and a recorded
  catalogue finding are the same event, and only one of them counts
  `[synthesis]`. The replay was the step that checked each tool's findings
  against the other tool's models. Before it, the count read the two tools as
  sharing **nothing at all**. That was an artifact: each tool's sessions
  tagged their own findings in good faith before the replay. **A count of
  findings taken before the replay is not a measurement. It is a pair of
  self-reports** `[synthesis]`.
- **An independence barrier over two models is not a barrier while their common
  ancestor is writable.** Four sessions on one tool edited the shared claim
  catalogue before the other tool's models existed. So the second tool's
  sessions read corrected text. They could not rediscover what had been
  removed from their search space. The first tool's tags of a finding as its
  own are true there, and they say nothing `[synthesis]`. **Freeze the
  document that both models descend from, not just the models.**
