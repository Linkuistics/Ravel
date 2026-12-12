# The routing table

This file is the lookup table of the skill `choosing-design-checks-and-implementing-from-checked-models`. Find the
row for the question that you hold about a specification. The row names the
**instrument** that answered that question, and the evidence that says so. An
instrument is anything that answers the question: a modelling tool, a test, a
review or a plain question that costs nothing.

Keys like `[003]` name entries in the log that this skill was drawn from:
[`docs/formalism-findings.md`](https://github.com/Linkuistics/grove/blob/main/docs/formalism-findings.md)
in `Linkuistics/grove`. `[synthesis]` names the closing sections of that log,
and `[c1]`–`[c5]` name the judgements in
[`docs/candidate-lessons.md`](https://github.com/Linkuistics/grove/blob/main/docs/candidate-lessons.md).
The provenance block of `SKILL.md` defines all three.

Read the table as a lookup, not as a reading order. **A row marked *untested*,
or with a dash for its evidence, is honest.** It says that the log holds no
evidence for that row. A row that named an instrument with no evidence behind
it would be a guess. The log was kept before the skill was written, so that the
skill would have no such row.

## Contents

- [Where the evidence comes from, and the words that the rows use](#where-the-evidence-comes-from-and-the-words-that-the-rows-use)
- [Choosing what answers the question](#choosing-what-answers-the-question)
- [Questions that go to a formalism](#questions-that-go-to-a-formalism)
- [Questions that are free](#questions-that-are-free)
- [Reading a model on the way into an implementation](#reading-a-model-on-the-way-into-an-implementation)
- [Judging an instrument that reports on itself](#judging-an-instrument-that-reports-on-itself)
- [Questions for code that uses a checked library](#questions-for-code-that-uses-a-checked-library)
- [Named but never run](#named-but-never-run)

## Where the evidence comes from, and the words that the rows use

The log covers two modelling campaigns. In the first, a team built a library
that keeps a tree of files on disk. The model of each operation came before
its code. In the second, the team modelled the protocols of a tool that runs a
workstream as a tree of tasks. That tool uses the library.

In the log, a *task* is one unit of planned work, done in one session. Several rows count
evidence in tasks.

The rows keep these words of the field and of the log:

- A **formalism** is a tool family that checks a model against stated claims.
  **Alloy** models structure, and it reports a counterexample *structure*.
  **Quint** models state machines, and it reports a counterexample *trace*: a
  sequence of states that ends where a claim fails.
- A **witness** is a claim that must be *reached*: a case that the model must
  show can happen. An **invariant** is a claim that must *hold* in every state.
- A **refusal** is an outcome in which an operation declines to act, and
  reports why.
- A **control** is a check that must fail on a known defect, such as a
  deliberate break of the code. A **mutation** is such a deliberate break.
- A model's **handoff block** is the section that tells the implementation
  what the model covers and what it leaves out. Its list of what the model
  does not establish is the model's **misses**.
- A model's **world** is the set of behaviours that its environment and its
  constants allow. To narrow the world is to restrict it, so that a search
  reaches fewer states. A **focused instance** is a narrowed copy of the model.
- A suite is **green** when every test in it passes, and **red** when a test
  fails.
- The **catalogue** is the list of 129 obligations that the second campaign
  modelled. Each obligation is a behaviour that the tool must have.

The library has its own words, and some rows use them. An **entry** is a file
or a directory, and that is its **kind**. The name of an ordinary entry
carries a **position** number, a **key** and its **parts**. The parts are the
piece of the name that the library leaves to its user. The library calls a
file a *leaf* and a directory a *node*.

Before an operation acts, the library
computes a **plan**: the list of renames and creations that the operation
needs. The library's **planning functions** compute a plan without touching
the disk.

## Choosing what answers the question

| question | instrument | evidence |
|---|---|---|
| **which of the two am I holding?** | count the states the property mentions | one → structural, and two or more → behavioural. The count is mechanical, and it applies before choosing. It replaces an earlier rule, which sorted by shape versus operation. That rule mis-sorts "no key is ever reissued" `[003]`. **Zero → neither**: a question about what a command prints mentions no state at all `[018]` |
| **how much will a model be worth to this work?** | the fraction of it inside the model's stated scope | 5 of 23 tests named a claim where the model barely reached, and 28 of 42 where the subject *was* the model's. You can read the fraction in the model's handoff block before the work starts `[009]` |
| **what will I have to get right unaided?** | the model's own recorded misses | one sentence of them — *walk order is unmodelled* — located every line of undefended prose in a task before any code existed `[006]` |
| **what refusal will I need that no model can name?** | the model's stated idealisations, read as a list | no strings, no bytes, unbounded integers — three refusal classes, one per idealisation, and the model lists them itself `[009]` |
| **what will the findings be worth *to*, on code that already ships?** | ask whether a finding here can be a failing test at all, or only a catalogue row | *no derived test* is the most common outcome, for about four material findings in five. The reason is that the model says the shipped behaviour is fine and the catalogue never described it. The phase that uses the findings is documentation, not implementation `[synthesis]` |

## Questions that go to a formalism

| question | formalism | evidence |
|---|---|---|
| **structural** — is this shape coherent, and can it even represent what I need? | Alloy | two defects found unprompted, two more sharpened, and a tree satisfying *every stated invariant* with an entire subtree invisible to every traversal `[002]` |
| **reachability** — is every thing I must name reachable from the constructors I have? | Alloy | both blocking defects across the first review of the prose and the first structural model were this question. It is the one Alloy answers best `[001, 002]` |
| **behavioural** — does this operation preserve the invariant, from any reachable state? | Quint | supported: all three invariants Alloy could not *state* were checkable, and six further defects came out of the same file `[003]` |
| **interruption** — what does a crash halfway through leave behind? | Quint | the ordering rule's real payoff is invisible to every other method in this log. So is the moment inside `promote`, the operation that turns a file into a directory, when both are on disk with one position and one key. No order of its steps avoids that moment `[003]` |
| **ordering** — does the order of these steps matter, and why? | Quint | the stated reason was wrong, and the real one was unwritten. A model in which an operation can stop halfway is the only thing that separates them `[003]` |
| **dead branch** — is this refusal reachable at all? | either, via a reachability witness | one refusal fires in 0% of traces on any tree the library builds. Sampled, so evidence and not proof `[003]` |
| **universal** — does this hold for all inputs, not just those a checker reached? | Lean, a proof assistant that proves a claim for every input *(untested)* | — |
| **my claim is about more than one operation** | state it over the **trace**, not over one action's before/after pair | a claim accumulated from one operation's pair was silently right. Restated over the trace, with the same tool and the same model, it produced a counterexample nothing else had. A claim over one action's pair is right whenever the subject *is* one operation `[synthesis]` |
| **what would have to be observed for this to fail?** | if the answer names a constant you set, the claim is a restatement | one property was met by the model's own setting, negated. No check of whether a property is stated over the pair or over the trace detects that `[synthesis]` |
| **comparing two behavioural formalisms** | control for the shape that each property is stated in, and for what meets it | otherwise the comparison measures the modeller. One hypothesis depended on claims that something eventually happens, and it had nothing to test: the shared catalogue deliberately holds no such claim `[synthesis]` |
| **I hold models from two tool families of one subject — what reads them?** | build them independently, then **replay** each family's unique findings in the other family's models, once | the replay carries each finding that one family found alone into the other family's models, and checks it there. It is the instrument, not a comparison step, and it exists only when two families model one subject. The two findings that neither family could reach alone came out of one deliberate replay. To keep the two families' models in step would have cost more and found less. Budget its cost. A negative result from a bounded tool is ambiguous until a further run settles it. A replay pays for that run for each finding carried across `[048, synthesis]` |

## Questions that are free

These questions need no formalism and no run. They retired more work per minute
than anything else here.

| question | move | evidence |
|---|---|---|
| **already guaranteed** — can the target language forbid this outright? | ask before modelling | two of eight structural claims were free from the type system `[002]`. Folding three `Option` accessors into one view removed an obligation from every user of the library, at the cost of one trait method `[004]` |
| **partly met** — the language forbids *some* of this | split it into two named obligations | the qualification survived in the file that made the claim and in none of the three artifacts that repeated it. The unqualified half was a real defect `[005]` |
| **an obligation that the type system cannot meet** — can the *interface* forbid it? | read the obligation against the set of arguments that each command accepts, not just against the type system | the assumption that an entry's kind follows from its parts became a rule of the command grammar, and one refusal became unreachable by construction `[018]` |
| **stated isomorphism** — are both directions written down? | ask | the gap that let two filenames name one entry was half an isomorphism, and asking costs nothing `[002]` |
| **enforceable obligation** — the type system cannot forbid this, but can the library check it? | ask, before writing it down as an assumption | six of seven obligations are genuinely uncheckable. The seventh costs one string test at two boundaries. It turns an escape from the locked tree into a refusal with recovery advice `[011]` |
| **an opaque sort** — what does the model assume about comparing this? | read each atom against the target language's bound | an opaque sort is a type whose values the model never looks inside, and the model compares them by identity. `Eq`/`Ord`/`Hash` are all coarser than that identity. An implementation that obeyed every trait law lost every promotion to a refusal that should not have happened `[015]` |
| **already arranged** — did the model check this, or make it true? | ask | subtree preservation is true by construction of the state shape, and such a model is indistinguishable from one that checked it `[003]` |
| **out of scope** — the model says it excludes this. What does that oblige? | the exclusion list is the worklist | three of five defects sat in the three domains the handoff block names as excluded, written two tasks earlier `[011]` |
| **two questions, one piece of code?** | read the two model functions side by side | two of the model's planning functions differ in one operand: a constant against a value read from the target. So the shared part is one trait call, and wrapping it would be shallower than the expression. The model turned a judgement call into a reading `[016]` |

## Reading a model on the way into an implementation

| question | move | evidence |
|---|---|---|
| **deriving tests** — what do I actually run against the implementation? | the model's must-be-reached witnesses | four Alloy witnesses became executable tests. Not one `check` translated into anything runnable `[004]` |
| **reading order** | the witnesses before the invariants | the invariants agreed with what the document already said. The witness *pair* discriminating one outcome by a predicate turned one refusal into two messages `[012]` |
| **an unenforced invariant hiding in plain sight** | the model's explanatory comments | *`Remove` never appears in a forward plan* was a comment, and became two types that make it unrepresentable `[009]`. A second instance carried arithmetic stated nowhere else `[014]` |
| **model-claim-to-test** — does this test still say what the claim said? | quote the claim's predicate beside the assertion | two tests named a claim and checked a weaker property. Both drifted toward the property that was easier to observe `[005]` |
| **a message derived from a model** — may this refusal say what it says? | name the carried value behind each clause | a predicate that *discriminates* a case does not *characterise* it. It tells this case from the others, and it does not say what this case looks like. The comment beside it did, and the message transcribed the comment `[013]` |
| **an enumerated refusal** — can an argument actually produce each case it names? | name the argument that reaches each case | half of one documented refusal was unreachable. A model declines such a case by having **no witness**, which is invisible in a way a failing claim is not `[014]` |
| **one property, how many mechanisms?** | a mutation control per mechanism, not per property | *claims its destination* is an exclusive create for one effect and a look-then-rename for another. Eight controls passed while the second was undefended `[009]`. A later reader counted three, not two `[010]` |
| **a rule whose payoff is a state nothing observes** | the witness reached in only one configuration of the model — that configuration names the control | an assertion that every state is distinct passes whatever order the entries shift in. The witness reached in one configuration says to replay the same shifts in the other order `[012]` |
| **an order that looks like a rule** — could it have been the other way? | look for the model's counterfactual instance. Its absence is the answer | one operation's order has an alternative instance and another's has none, because the second effect lands in the level the first creates. A forced order is a consequence — assert the forcing, not the order `[014]` |
| **a state the model reports as rare** — will this be expensive to test? | no — ask what steers into it, not what stumbles into it | 0.07% of traces reach it under random simulation. One line of a hook that injects a fault into the implementation reaches it `[014]` |
| **an edge case the model names for an operation that does not exist yet** | build it into the layer beneath, with a test naming the witness | the operation later landed with **no code**. Written the other way round, it is a defect between two layers. The library's planning functions prove a plan applicable, and the code that applies the plan refuses it `[016]` |
| **what may a refusal carry?** — which field is derivable from the others? | count the model's variants for the sort | an ordinary entry has one of two kinds. So when a change of kind is refused, *the entry is a file* already says *the new parts make a directory*. Two fields that restate each other are two fields that can disagree `[013, 016]` |
| **when the discriminating case belongs to a later task** | build it by hand now | otherwise the decision sits untested until that task arrives, and a regression in it is silent `[009]` |

## Judging an instrument that reports on itself

| question | move | evidence |
|---|---|---|
| **did it run at all?** | must-be-reached claims beside the must-hold ones | a JVM too old made Alloy print nothing, which the runner read as thirteen unfired witnesses and seven holding checks. Every witness failing at once is a signature no real defect produces `[003]` |
| **does this test test anything?** — the suite is green, but was it ever red? | deliberate mutation of the implementation | six breakages, each firing exactly the expected tests. They were the only evidence for two claims made in prose. It takes minutes, needs no tooling and fits any suite `[006]` |
| **which independently wrong implementation does this control still let through?** | mutate the assumption, not the happy-path structure the test author chose | a stubbed lock proves presence, not identity. One inverted sort key proves ordering matters, not that all later keys are in the stated precedence `[007]` |
| **a comparator with `k` keys** | `k` controls, each arriving out of order | a tie-break fixture supplying entries in the order the rule prescribes cannot distinguish the rule from a stable sort `[008]` |
| **a suite that reports its own coverage** — does *exercised* mean the case that could fail it ran? | one mutation per reported obligation | a conformance kit tests an implementation of the grammar of names. It read green over ten real listings while the check that each name has one spelling was disabled, because nine other listings parsed `[020]` |
| **filling a fixture for someone else's checker** | read its parameter documentation as a checklist of what to supply | the kit asked for "any near-miss the grammar is meant to refuse". The fixture was filled from what a healthy tree holds, and the near-misses fell out `[020]` |
| **a claim about a guard** — will this change trip the detector? | plant the violation and watch it fail | a planted violation settled the question in ninety seconds. A reading of the guard's token scan and its exception had not settled it `[018]` |
| **a boundary guard that reads source text** | use the language's own lexer | a hand-written comment stripper missed four of ten literal forms. A partial lexer is a second implementation of the hardest part of the language `[008]` |
| **is this per-test convention countable?** | count, then read whatever the count could not classify | a regex left 22 of 204 tests unclassified and every one was labelled. A count over-reports one way and under-reports the other, so a count must be read **as well as** counted `[011, 019]` |
| **a finding from a review** | run its counterexample before believing it | one finding's stated mutation cost two minutes and was wrong, while the real defect it pointed at was worse `[008]` |
| **a case the platform makes untestable** | assert which fact is true on the host, never skip | APFS, the macOS file system, refuses non-UTF-8 filenames. So the branch that stops at such a name is unreachable on macOS. A skipped test reports what a passing one reports `[006]` |
| **the bytes did not change, and it is still the same file** | compare the content and the inode, and claim only what each shows | equal content cannot tell the original file from a copy written with the same bytes. An unchanged inode shows that the path still holds the same file, so the code renamed it and did not replace it with a copy. Neither shows that nothing read the file or wrote to it in place, because a write to an open file keeps its inode. The test needs a Unix file system, and the library supports only Unix `[016]` |
| **a written law nobody holds the code against** | an adversarial reader briefed to attack one named judgement | five of six findings, including both defects in the shape of a trait. Neither model could reach those two: the models supplied the law and a reader supplied the comparison `[005]` |
| **it went red — but for the reason I claim?** | the isolating run: each part of the claim as its own check over the same world, the others shown to stay green | three controls killed their obligation through the wrong mechanism and read identically from outside. The wrong mechanisms were a defect in the coverage sweep, a second half the world could not reach, and an operand that was never exercised `[c1]` |
| **is this narrowed module still evidence?** | check both halves by hand — a strict subset, *and* still reaching the subject | five modules were narrowed past reachability and reported green over nothing. A mutant module's environment is part of its control `[c3]` |
| **this tool family cannot model this catalogue row** | run the deeper attempt, and never cost it in prose | a state-count argument said the check could not be run. Run, the state was reached in fourteen states and 8.9 s — contradicted twice inside the file that made the claim `[c3]` |
| **does this module falsify a claim it does not declare?** | run every claim of the model against it | a module carries only its own commands *by design*, so it hides the rest. Two sweeps of one candidate returned four unlooked-for findings and no clean result. Run the sweep and record it. Repairing what it finds is a separate and possibly larger cost `[c4]` |
| **a claim stated over facts my own steps record** | ask for the control that makes a step **omit or falsify** the fact | the flags are written by exactly the steps the claim is about, so it is one edit from satisfied-by-construction. And *record it at the establishing step* recreates the hazard one level down `[c2]` |
| **a witness that calls the definition it is about** | write its conjuncts out inline and freeze them, then rename | one witness went from reached in 3,410 traces to unreached in 8,000 samples across its subject's repair, with no error and no red `[c5]` |
| **a witness that never lands** | a search dial that removes no behaviour, plus focused instances built on it | over a ~20-step transaction with every environment action enabled, an unfocused search reaches the end with probability `(1/k)^20`. The log does not define `k`. Read the formula as an estimate in which each step chooses among `k` equally likely actions. Every claim past the commit would have read green on a witness that never landed `[045]` |
| **budgeting a bounded model check** | treat the **property count** as cheap. Expect depth and state width to cost, and quote the depth beside the result | 58 extra invariants were nearly free: 3 at depth 3 took 373 s against 61 at depth 4 at 377 s. But that pair moves depth too. The same model took 445 s when three added constants widened its state at no extra depth. And a depth-4 result on an eleven-step path checks the beginning of the transaction and nothing after it `[045]` |
| **a pre-registered measure** | an instrument that reads the **ledger**, the record of each measure in each entry, not the obligations | two of eight measures survived as specified. The decay landed exactly at a session handoff. Nothing detected it, because the runner checks obligations and each reviewer was checking the model `[synthesis]` |
| **two models, one shared catalogue** | freeze the document both descend from, before the first model | four sessions on one tool's models edited the shared catalogue before the other tool's models existed. So the first tool's tags of a finding as its own are true there, and they say nothing `[synthesis]` |

## Questions for code that uses a checked library

These rows are for code that builds on a library that already has models. A
refactor onto such a library gets its evidence from these questions `[025]`.

| question | move | evidence |
|---|---|---|
| **a design document's reachability table** | write it at design time, then **transcribe it into the suite** | six refusals marked reachable and seven not, before any argument parsing existed. Every reachable one got a test naming its witness, and every unreachable one got none. Not one of the seven turned out to be reachable after all `[019]` |
| **an inherited reachability row** — is this row I did not write actually right? | build the row's fixture and write its filenames out in full | the row's fixture put a finished copy of a task beside the live task. Written out in full, the name already at the destination and the live task's name had to share a key. So the row was unreachable — and it could not have been checked by re-reading `[022]` |
| **a row whose justification says *we keep our own check in front of it*** | it is not a reachable row | a table over commands that call a library must say which reach it means. One is *reachable by a person who runs the commands*. The other is *reachable by a call to the library's planning functions*. It is worth nothing if it silently means both `[023]` |
| **a refusal whose reachability depends on the order in which the library checks a plan's steps** | check it against the library's check of the plan, which runs before any step executes, not the operation's signature | the only refusal that is a property of the *plan* rather than of the arguments, and the only one whose row was wrong twice `[022, 023]`. The decisive read was that check. The code that executes the plan runs only a plan that the check accepted `[023]` |
| **how often will an inherited table be wrong?** | at a rate that does not decay | four tasks, four corrected rows, four *different* mechanisms. Mark such a table *checked by X against revision Y*. It cannot be settled once `[024]` <!-- tc: depart synonym-rotation because "repair" names a change to code, a model or a control, and "correct" names a change to prose or a specification --> |
| **an operation named by key** | add the row for *two entries share the key* | a lookup by key answers with whichever entry the library's traversal of the tree reaches first. The traversal order was one of the model's recorded misses. A command aimed by path at one of two entries with the same key marked the other one, and reported success `[022]` |
| **code whose preconditions are stronger than the library's** | count the checks it needs for its own reasons before counting the library's refusals | four preconditions the library cannot see retired four refusals, cutting a ten-variant question to one. Make the pre-check the library's own predicate, read from the library's snapshot of the tree. Otherwise it is a second wording at the level of code `[021]` |
| **whose words does this error speak?** | compose one example message in the vocabulary of the code that uses the library, at design time | a library refusal says *a leaf, which holds nothing* to a tool whose users know lessons and modules. A design that promises a rendering should render one `[019]` |
| **an inherited claim that a message is wrong in my words** | put each clause beside the glossary entry it lands on and mark it true or false | four of six clauses were true. The defect was the *operation the message names*, not the nouns. And three planning documents had repeated a summary that named the wrong half `[021]` |
| **an error variant describing a persistent state** | ask which of your own commands can meet that state later | the recovery advice for the one state the library can damage was addressed to a reader nobody had. Its reader is never the process that made the state, and always a later command `[024]` |
| **is it gone?** — this module or surface has been removed | enumerate then classify, with a positive and a cross-tree control | a clean build proved the *linkage* claim, that no code still uses the module, and said nothing about prose. Enumeration found thirty-three stale references in twelve files, not one a `use` line `[025]` |
| **a predicate was just tightened** — what else was built against the loose one? | grep the *test* side for filters encoding the old rule | a duplicated leniency is free while the parser is lenient and silent in both directions the moment it is not `[025]` |
| **a claim about the repo itself** | read the summary and overview layers as a separate pass | a token sweep rooted at `src/` can never reach a root manifest, and a stale claim need not contain a name `[025]` |
| **two live implementations of one contract** | an equivalence test, while both sides exist | cheaper than the review that would otherwise stand in for it, and it fails rather than reassures. Such tests die with the old side, so the evidence has to be spent before the old implementation is removed `[025]` |

## Named but never run

| question | instrument | status |
|---|---|---|
| **grammar** — can two spellings name one thing? | property-based testing: `format(parse(f)) == f` over generated names | *untested.* Two domains met the question, and neither reached for it. What was used instead — one adversarial sample plus a mutation — establishes one spelling where the law would establish all of them `[004, 020]` |
| **order stability** — does this answer depend on the order the input arrived in? | property-based testing over permutations: `walk(shuffle(l)) == walk(l)` | *untested.* Found by composing two model premises instead. The direct instrument was named and not run `[006]` |
