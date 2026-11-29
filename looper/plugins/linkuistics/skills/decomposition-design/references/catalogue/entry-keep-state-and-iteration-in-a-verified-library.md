---
id: keep-state-and-iteration-in-a-verified-library
substantive-revision: 2
title: Keep state and iteration in a verified library (check the rest apart from them)
kind: re-conception
entanglements: [joint-verification]
origin: adapted
lifecycle: active
trial: untested
admission: self-admitted
aliases: [verified library, stateless logic, verified data-structure library, restricted language with foreign data types, total loop-free language]
conditional: [checkability, transition]
---

# Keep state and iteration in a verified library

Adapted from rows D5 and D15 of the combined compositional-reasoning survey
(CR: `docs/research/compositional-reasoning.md` in the Grove repository), which
the synthesis carries as rows EK10.8 and EK10.9 and which this entry merges as
one mechanism with two deliveries. The cases below are invented. They are not
executions or results. Selection comes first: read the route, its preconditions
and the near miss before the application. The [guide](guide.md) owns the
vocabulary, questions and counter-move rules that this entry answers to.

The logic whose property is to be checked is kept free of what makes checking
costly: state that outlives one invocation, iteration over shared structures,
and pointers that may alias. Whatever needs that state or that iteration lives
in a library of data structures, whose contracts are written once and proved
once. The logic reaches the state only by calling the library, and its property
is checked against the library's contracts and not against the state's layout.
The move has two deliveries. **By exhaustive checking** (D5), the logic stays in
an ordinary language and is checked by exhaustive symbolic execution, with the
library's contracts standing in for its code. **By language restriction** (D15),
the logic is written in a language that is total, has no loops and is linear, so
that aliasing obligations do not arise, and iteration and shared structures are
supplied as abstract data types from outside the language, which have to be
verified separately.

The obligation is moved and some of it stays. The proof about the state moves
into the library, and the library's contracts, and the faithfulness of whatever
stands in for the library when the logic is checked, become what the logic's
proof rests on. What the library's vocabulary cannot express, and what a foreign
type leaves unverified, is left behind.

## Selection

**Entanglement.** An invented print-quota service admits or refuses each job
request. For every user it keeps a count of pages used in the current hour, in a
hash table, and an expiry list of the times at which each count falls. The
property to be checked is that a job is admitted if and only if the user's pages
in the last hour, plus the job's, stay under the quota. Each handler updates the
table and the list through raw pointers, and its check has to state the shape of
both structures, show that no other reference changes them between calls, and
show that the expiry loop leaves them consistent. Every handler's proof restates
that argument, and the quota rule, which is what the property is about, is lost
under it.

### Route: joint-verification

**Choose when:** A named property of a piece of logic is checked together with
the mutable state that logic reads and writes across invocations, so that the
check must account for the shape of that state, for other references to it and
for iteration over it, and not only for the logic's own decisions; the state and
the iteration can be confined to data structures behind a stated interface; those
structures can be built and their contracts proved once; and the logic can be
written to call them and to keep no state and no unbounded iteration of its own.
Check [the preconditions](#conditions), especially the vocabulary condition and
the library-contract condition.

**Predicate origin:** adapted. **Evidence:** [Evidence](#evidence), mechanism
claim. The move, its stated costs and its named limits are Zaostrovnykh et al.'s
(the exhaustive-checking delivery) and Amani et al.'s and O'Connor et al.'s (the
language delivery), via CR D5 and D15 and CR-A §5.2; the catalogue-coordination
register has since read Zaostrovnykh et al.'s two papers (CC-40). The requirement that the
logic keep no state of its own, the bounded-iteration condition and the
concurrency condition are synthesis.

**Routing answer:** yes.
**Question revision:** 1.
**Routing rationale:** the `joint-verification` question asks whether the named
property depends on interference between state owners. Before the move it does:
the logic's check has to allow for every other piece of code that can reach, alias
or change the state the logic reads and writes across invocations, and for the
shape that earlier invocations left, and the library exists to take that
reachability out of the logic's check by owning the state. Where the logic already
keeps no state that outlives an invocation and shares nothing that can be aliased,
there is no interference to remove and the entry is outside the `yes` stream. It is
not offered under `no`, because the sources' cases are of state that was entangled
with the logic being confined. The survey states the price of verifying
state-bearing code; placing the move under the interference fact is the
synthesis's EK10 placement, not a property the sources state.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

**Boundary effect:** separates the state and the iteration that the logic held
into the library. Before, each piece of logic owns the layout of its own tables and
lists and the loops that walk them, and its check carries that ownership. Afterwards,
the library owns the state and the iteration behind its contracts, and the logic
owns only its decisions. A responsibility under one owner, the state and the logic
that acts on it, is separated across two, so the current-unit regroup alternative
is owed (see [Relations](#relations)).

<a id="conditions"></a>
### Conditions and route scope

The route above is this entry's only tag; every condition applies to it. A
precondition marked with a delivery applies to that delivery only.

**Signals:**

- `joint-verification`: each proof about the logic has to state the layout of the
  tables or lists it uses and show that nothing else changes them, and the same
  argument recurs, with small variations, in every handler that touches the state
  (a survey-side inference from CR's D5 row, whose local effect is that
  per-component verification becomes "push-button" once the state is in the
  library).
- `joint-verification`: the check has to discharge obligations that arise from
  possible aliasing of pointers or from undefined behaviour in pointer-heavy code,
  and they, and not the logic's decisions, dominate (CR-A §5.2: the language
  delivery's verification of two file system operations "never had to deal with
  proof obligations arising from possible aliasing of pointers").

| Precondition | Type | Evidence needed; enabling work if absent |
|---|---|---|
| All state that persists across invocations is held in the library, and the logic keeps none | Well-formedness | List every value the logic reads or writes that outlives one invocation. Each is a library object, or is removed. State that stays outside the library leaves the logic's check depending on something the library's contracts do not describe. CR-A's account of the exhaustive-checking delivery keeps "Any state that persists across packet receives" in the library (Zaostrovnykh et al. 2017, 2019); the rule that nothing else may persist is the entry's condition |
| The library's primitives are at the same level of abstraction as the specification's vocabulary | Well-formedness | Write the property in its own words, and list the library operations its proof would call. Each word of the property should be a library operation or a short composition of them. CR-A: the primitives must be "at the same level of abstraction" because "current verification tools cannot close non-trivial conceptual gaps … without assistance from a human verification expert". A gap has to be closed by the person who writes the library contracts, or the move does not remove the work |
| The library's contracts are stated and proved once, by someone able to do it | Quality | State each operation's contract and prove the library against it. CR-A's row records that this is "Library contracts written and proved once by experts". One such library was measured: 2.2 KLOC of C, 4K lines of pre- and postconditions with their definitions, 21.8K lines of proof and about 2 person-months of human effort (Zaostrovnykh et al., through the catalogue-coordination register). That is one project's cost for its library, not a saving. Where the state is small and few operations use it, the library may cost more than it saves |
| Exhaustive checking: whatever stands in for the library when the logic is checked, a symbolic model or a contract stub, is faithful to the library | Preservation | CR-A records that "the symbolic models must be faithful". Check each model against the library's contract and its code, by proof or by a stated test, and record the check. A logic proved against an unfaithful model is proved about a different program |
| Exhaustive checking: the logic has no unbounded iteration of its own, so that its paths can all be enumerated | Well-formedness | A loop in the logic is either replaced by a library operation that performs the iteration, or the exhaustive check does not apply to that logic. This is the entry's condition: exhaustive execution has to end, and CR-A states only that the stateless code is checked "exhaustively" |
| Language restriction: the logic can be written as total and loop-free code with each value used linearly, and each loop and each shared structure has a named library operation | Well-formedness | For every loop and every structure the logic shares, name the abstract-data-type operation that replaces it. A loop or a shared structure with no such operation does not fit, and stays outside the language. The Cogent-style restriction sends "Iteration and shared structures" to C abstract data types (CR-A §5.2) |
| Language restriction: each foreign data type is verified separately, and each one that is not is recorded | Preservation | CR-A: the abstract data types "need to be verified separately", and not all were (Amani et al. 2016). A property that the logic's proof leaves resting on an unverified type has been dropped without a record. List each type, whether it is verified, and the properties that depend on it |
| Language restriction: the language's toolchain is available for as long as the proofs are wanted | Quality | CR-A's walk-away checks (§9) record that the source is reusable and that the generated proofs "can be replayed only with the toolchain". Name the toolchain and who maintains it. CR's D15 row also records a slowdown, whose size no survey text locates; measure it against the performance the service must keep |
| Invocations of the logic run one at a time, or the library owns the concurrency | Preservation | CR-A §5.1 records that Vigor "made single-threaded or uniprocessor choices of the same kind" as the systems that take concurrency out of the verified scope. Neither delivery's sources say what the library's contracts must say when invocations overlap. State that the logic runs one invocation at a time, or state what the library guarantees under overlap and prove it. This is the entry's condition |
| The owner of the library's contract is named, and accepts it as the boundary of the logic's proof | Authority | Name who decides what may enter the library, who owns the vocabulary, and who may change a contract, since every proof of the logic rests on it |

**Contraindications and alternatives.** If the logic keeps no state that outlives
an invocation and shares nothing that can be aliased, there is no interference to
move and the baseline holds. If an existing component already gives the state's
guarantees and can be trusted as it stands, [delegate the obligation to
it](entry-delegate-an-obligation-to-a-trusted-component.md) instead of building and
proving a library, and the component stays in the trusted base. If what makes each
handler's proof costly is crash recovery and interleaved operations and not the
state's shape, [confine them to one layer](entry-confine-crash-safety-and-concurrency-to-one-layer.md).
If the trouble is only that several units hold references to the same state, an
[ownership rule](entry-make-ownership-exclusive.md) in the existing code gives one
owner without moving the state. If the expert effort the library takes is scarce
and the state's contract cannot be stated at the specification's level, the move
does not remove the work: it moves it to the person who writes the contracts, and
the vocabulary condition fails.

**Near miss.** An invented invoice-rounding function reads a table of currency
rates, applies a rule and returns an amount. It looks like the entanglement,
because it reads a table and the table is a pointer-heavy structure. But the
table is fixed when the process starts and nothing changes it, no state outlives
an invocation, and nothing else can alias what the function reads. Its property,
that the amount follows the rule, does not depend on interference. The route's
premise fails, and a verified library would add a component to prove for nothing.
Check the function as the function of its inputs that it already is.

**Forces.** The logic's check no longer needs the state's layout or the other
references to it, and the library's proof is done once and serves every piece of
logic that uses it (CR-A, on the exhaustive-checking delivery: "We verify libVig
once, and the proof carries over to any NF that uses the library"). The price is
the library's proof, done by someone who can do it; a library vocabulary that has
to match the specification's; models of the library that have to be faithful;
foreign types that may stay unverified; a toolchain and an environment that stay
trusted; and a run-time cost, which one project measured for the exhaustive-checking
delivery and no source sizes for the language delivery. The evidence is two source sets read by the surveys
through their reports, each with its own limits, and CR grades both rows "Low to
moderate" (CR-A: "Weak to moderate"). It is not counted as corroborated by more
than one independent source for either delivery.

## Application

1. The designer names the property, the state that outlives an invocation, the
   iteration over shared structures and the pointers that may alias, and lists
   the arguments each check has to make about them.
2. The designer states the library's interface: each operation's contract, at the
   vocabulary of the property, and what invocations may not do to the state.
3. The library is built and proved once against its contracts. Any part that
   cannot be proved, such as a foreign data type, is listed with the properties
   that depend on it.
4. The logic is written, or rewritten, to call the library and keep no state of
   its own. Under exhaustive checking, each library call is replaced in the check
   by a model that is checked against the contract. Under language restriction,
   the logic is written in the restricted form and each iteration and shared
   structure becomes a library call.
5. Each piece of logic is checked against the contracts. Under exhaustive
   checking, each library object the logic uses is linked to the state that the
   property's specification names. The library's unverified parts, the
   concurrency assumption and the trusted base (the checking tools and the
   environment the logic runs in) are recorded as what the logic's proof rests on.
6. The record names the observation that would end the arrangement: a property
   that cannot be stated at the library's vocabulary, a model found unfaithful, or
   a library cost that exceeds what the logic saves.

**Transition (conditional field).** Where the state already sits inside handlers
that consumers depend on, introduce the library beside them first. Give it the
state and run each handler's existing tests against the version that calls the
library, with the old form as the reference, and retire an old handler only
after both agree on recorded inputs. The supported stopping states are the
handlers as they are, and a mix of handlers on the library and handlers that
still keep their own state, where the logic's check covers only the former and the
state of the latter is outside the library's contracts. A consumer that relies on
a handler's behaviour with its old state, such as a persisted layout or a
timing, is a consumer of the interface being changed. Under language restriction,
applying the delivery to code that already exists is a replacement of that code,
and the campaign's delivery supplement owns its contract (unit, oracle reach,
state, consumers and coupling, and the production, equivalence and transition
costs kept separate).

**Verification benefit (conditional field).** The property is the one named for
the logic, and the boundary is the library's interface. The proxy for joint
extent is the state and the iteration that a check of the logic must model: before,
the layout of every structure it touches, every reference that may alias it and
every loop over it; after, the library's contract operations and nothing else.
The claimed benefit is that a check of the logic can be done without the state's
layout, and that the library's proof is reused by every piece of logic that calls
it. That rests on the two source sets' own reports. One library's own cost is
measured (see the Costs), and no source counts the proof lines or hours it saved.
The composition obligations that remain are the library's proof and the
vocabulary match, under exhaustive checking the link from the logic's library
objects to the specification's state, the faithfulness of the models used in its place, the
verification of each foreign type, the assumption about concurrent invocations,
and the trusted base: the toolchain and the environment the logic runs in.

## Result

**Contracts.** All state that outlives an invocation is held in the library, and
the library states each operation's contract and is proved against it. The logic
calls the library and keeps no state of its own, and is checked against the
contracts. Each part of the library that is not proved, and each property that
depends on it, is recorded. Under exhaustive checking, each library object the
logic uses is linked to the state the specification names. The concurrency
assumption and the trusted base, the checking tools and the environment the logic
runs in, are stated.

**Preserved obligations.** Preserve the logic's specified behaviour, the
properties consumers rely on, and the state's contents across the change.

| Obligation | Disposition and discharger | Check |
|---|---|---|
| The logic's decisions satisfy the named property | Retained, checked against the library's contracts | The per-logic check: exhaustive execution, or the proof over the restricted language's functional semantics |
| The state's layout, aliasing and iteration are correct | Moved to the library | The library's proof against its contracts |
| The library's contracts match the property's vocabulary | Introduced for the library's author | The property in its own words beside the library operations its proof calls, from the vocabulary precondition |
| Whatever stands in for the library in the check is faithful to it | Introduced for the models' author (exhaustive checking) | The model-against-contract check |
| Each library object the logic uses stands for the state the specification names | Introduced for the logic's author (exhaustive checking) | The stated link from each object to the specification's abstract state |
| Foreign data types satisfy their contracts | Retained in the type's own verification, or dropped with a record and no preservation credit | The list of types and their status |
| Invocations that overlap | Not carried by either delivery's sources; the logic runs one at a time, or the library proves what it guarantees | The concurrency statement |
| The checking tools and the environment the logic runs in behave as the proofs assume | Retained in the trusted base, stated | The list of the tools and of what runs beneath the logic |
| The state's contents across the change | Retained | The old and new handlers run on the same recorded inputs |

**Costs and failure modes.** The library's contracts are written and proved by
experts. The one measured library took about 2 person-months for 2.2 KLOC of C
and 21.8K lines of proof, and its authors report "similar latency and less than
10% throughput penalty" for their verified functions: one project's figures, with
no comparison against checking the handlers directly. If the library's vocabulary is not at
the specification's level, the logic's proof reconstructs by hand what the library
should have said, and the tools cannot close that gap unaided. A model of the
library that is not faithful makes the logic's proof a proof about something else.
A foreign data type that is unverified leaves the properties that rest on it
unproved, and the reported language delivery had such types. The language
delivery carries a run-time slowdown that CR's row records and no survey text
sizes, and a toolchain on which the generated proofs depend. A library that grows
until it holds the logic's decisions has moved the whole argument into itself.

## Check and recovery

Check **preservation** by running each handler in its library form against its
old form on recorded inputs, by checking each model against the library's contract
and its code, by confirming each foreign type has a recorded status, by confirming
that the trusted base is stated, and, under exhaustive checking, by confirming
that the link from library objects to the specification's state is stated. These are
proposed checks, not results.

Check **improvement** by comparing what a check of the logic has to state about
the state before and after, by counting the arguments about layout, aliasing and
loops that a handler's check still makes, and by comparing the library's cost with
what the logic saves. Falsifiers include a handler whose check still states a
table's layout, a property that cannot be written in the library's vocabulary, a
model found unfaithful, a foreign type on which a claimed property rests and which
is unverified, and a library whose proof costs more than the checks it replaces.

**Inverse/recovery.** Return a handler to holding its own state by moving the
state back into it, with its old form as the reference. Recovery is safe for as
long as the old form is kept and run for handlers not yet retired. Removing the
library once every handler depends on it is a redesign, and under language
restriction it means leaving the language.

<a id="relations"></a>
## Relations

Targets without admitted entries are deliberately named, unlinked
alternatives.

| Type | Target | Condition and reason |
|---|---|---|
| `alternative-to` | Baseline: leave as is | The logic keeps no state that outlives an invocation, or the state is small enough that the logic's check already meets its cost |
| `alternative-to` regroup | Keep the state with the logic that acts on it, in one unit, and verify them together (unlinked) | Where the baseline holds the state in the logic's own units, give the units that share the state one owner of it and compare the checks. If the scoped design has no such units, record that structural fact rather than invent a pair |
| `alternative-to` | [Delegate an obligation to a trusted component](entry-delegate-an-obligation-to-a-trusted-component.md) | An existing component already gives the state's guarantees and can be trusted as it stands; this entry's library is built and proved by the project |
| `alternative-to` | [Confine crash safety and concurrency to one layer](entry-confine-crash-safety-and-concurrency-to-one-layer.md) | What dominates each handler's check is crash recovery and interleaved operations, not the state's layout, and the operations can be written as transactions |
| `alternative-to` | [Make ownership exclusive](entry-make-ownership-exclusive.md) | The trouble is that several units hold references to the same state, and an ownership rule or linear types in the existing code give one owner without moving the state |
| `alternative-to` | [Make each call finite](entry-make-each-call-finite.md) | The only thing that resists the check is an iteration whose length grows with a resource, and bounding each call leaves the iteration with the caller, where the library would keep it |
| `composes-with` | [Take concurrency out of the verified scope](entry-take-concurrency-out-of-the-verified-scope.md) | Invocations of the logic run one at a time, which is the assumption the sources' systems made |
| `composes-with` | [State the environment's assumptions](entry-state-environment-assumptions.md) | The library's contracts, the models that stand in for it and the concurrency assumption are what the logic's proof assumes |
| `inverse-of` | Move the state and the iteration back into the logic's units (unlinked) | The property cannot be stated in the library's vocabulary, or the library costs more than the checks it replaces |

## Evidence

**Origin.** Adapted from CR's D5 and D15 design choices, carried as the
synthesis's rows EK10.8 and EK10.9 under joint verification scope and merged here
as one mechanism with two deliveries. The routing predicate, the state and
bounded-iteration conditions, the concurrency condition, preconditions, near miss,
cases and field structure are our synthesis. They are not quotations or claims that
the cited authors endorsed this entry. No source code, diagram or long passage is
reproduced.

| Claim | Support and limits |
|---|---|
| The exhaustive-checking delivery keeps "Any state that persists across packet receives" in library data structures whose contracts are written and proved once by experts, and checks the stateless code by exhaustive symbolic execution; "We verify libVig once, and the proof carries over to any NF that uses the library" | CR-A §5.2 reports Zaostrovnykh et al. 2017 and 2019 (both R; CR-A's read of 2017 is partial and of 2019 full, and CR's D5 row adds a small X). The two papers have the same lead author, and CR does not say how they relate, so they are not counted as independent. The catalogue-coordination register (CC-40) read both in full and holds neither quotation, so both stay CR-A's. The reuse claim is the authors' own; neither the survey nor the register reports a second application of one library |
| The move applies to a system that "(b) can be cleanly separated into stateful code and stateless code" and "(c) whose functional specification can be written naturally in terms of these commonly used data structures" | Zaostrovnykh et al., as the catalogue-coordination register's CC-40 record quotes them (T, R); the record does not say which paper holds the conditions. Its first condition, an event-handling loop, is broken in the extraction and is not quoted. Evidence for the route's clauses on confining the state and keeping the logic free of it, and for the vocabulary precondition, which condition (c) states from the specification's side. It adds no precondition |
| The stateless code "can copy pointers, assign them, compare them for equality, but not dereference them. Vigor automatically checks that stateless code obeys this discipline" | Zaostrovnykh et al., as the CC-40 record quotes them (T). Evidence for the first precondition: one tool's mechanical check that the logic reaches the state only through the library. The entry does not adopt that tool's check as its own |
| The library's primitives must be "at the same level of abstraction" as the specification's vocabulary, because "current verification tools cannot close non-trivial conceptual gaps … without assistance from a human verification expert"; the symbolic models must be faithful | Zaostrovnykh et al., read in full by the catalogue-coordination register (CC-40), for the first: "the primitives used by NF specs ought to be at the same level of abstraction as those provided by libVig." (T, R). Their reason, as the register quotes it, is that "in Vigor we remove the need for doing it in the first place": the refinement proof from abstract to implementation state is not needed. The record does not say which paper holds the two sentences. The second quotation and the faithfulness of the models stay CR-A §5.2's, in the passage that reports the two costs the delivery leaves, because the register holds neither. CR-A's agent lens restates the vocabulary point as a statement about tools, and labels it "Documented for proof; hypothesis for library design" |
| Before the vocabulary rule, the first paper's validator "assumes that the NF’s state is keyed on a 5-tuple network-flow structure. This makes the Validator in the VigNAT approach NF-specific" | Zaostrovnykh et al., as the CC-40 record quotes them (R). The sentence describes the first paper's validator, and the record does not say which paper holds it. The record reads the second paper as replacing that validator by the shared-vocabulary rule; that reading is its paraphrase. Evidence for the vocabulary precondition: without it, what stood in for the library was specific to one function |
| The vocabulary constrains the implementation: "An NF developer implementing this spec must also use the map abstraction in their implementation." | Zaostrovnykh et al., as the CC-40 record quotes it (R). Evidence for the Forces, where the library's vocabulary has to match the specification's, and for Application step 4, where the logic calls the library. It adds no cost the entry lacks |
| The work falls to three roles, "libVig developers, standards developers who write contracts in formal logic to specify public standards, and NF developers"; and "Vigor requires NF developers to explicitly link the persistent state in the NF implementation ... with the corresponding abstract state in the NF specification." | Zaostrovnykh et al., as the CC-40 record quotes them (R); the record does not say which paper holds the roles, and the second sentence names Vigor, the 2019 system. The roles are evidence for the authority precondition and consistent with it, no more. The link is the ground of the obligation row for the logic's author, which revision 2 added for the exhaustive-checking delivery; no source states it for the language delivery |
| The trusted base is "the Vigor toolchain (the Clang LLVM compiler, VeriFast, KLEE, and our own Validator) and the environment in which the NF runs (DPDK, device drivers, OS kernel, BIOS, and hardware)" | Zaostrovnykh et al., as the CC-40 record quotes it (R). The ground of the trusted-base obligation row that revision 2 added, and of the trusted base in the Contracts and Application step 5. The language delivery's toolchain precondition is one instance of the same row |
| The library cost "2.2 KLOC of C, 4K lines of pre- and post-conditions and accompanying definitions, and 21.8K lines of proof code (inlined annotations). The human effort of writing the proof is about 2 person-months."; the verified functions ran with "similar latency and less than 10% throughput penalty" | Zaostrovnykh et al., as the CC-40 record quotes them (R, by the authors); the register's §4.3 carries the cost. The ground of the cost in the Quality precondition, the Forces and the Costs. One library and its own functions; the register finds no source that compares a design with and without the structure (its §6), so no saving is claimed |
| "Vigor 1.0 can only verify single-threaded NFs" | Zaostrovnykh et al., as the CC-40 record quotes it (T); the sentence names Vigor 1.0, the 2019 system. Primary support for the concurrency condition, which CR-A's §5.1 sentence below grounded. The condition's other branch, a library that owns the concurrency, stays the entry's |
| "We do not have yet experience with applying Vigor to mature, legacy code. Such software often has state handling code sprinkled throughout, so refactoring it to put all state in libVig data structures could be challenging." | Zaostrovnykh et al., as the CC-40 record quotes it (R). The authors' own statement that the move is untried on existing code: the Transition field is synthesis with no applied case behind it. It is an assertion with no case, so it adds no contraindication |
| The language delivery is a restricted language, total, without loops, with linear types, so that "The verification of two major file system operations never had to deal with proof obligations arising from possible aliasing of pointers" | CR-A §5.2, citing O'Connor et al. 2016 (T; the read is partial) and Amani et al. 2016 (R; the read full). Every author of the first paper is an author of the second (CR-A's bibliography), so they are not counted as independent, and CR does not say more about how they relate. The claim is about two operations of one file system |
| The language delivery sends iteration and shared structures to C abstract data types that "need to be verified separately", and not all were | CR-A §5.2, citing Amani et al. 2016 (R). It is the reported limit of the delivery: the logic's proof rests on types that were partly unverified |
| The generated proofs "can be replayed only with the toolchain" | CR-A §9's walk-away table, on restricted-language certifying compilers. CR-A's proof-to-source ratio for that language is its own arithmetic from another pass and is not used here |
| The language delivery carries a slowdown | CR's D5 and D15 rows, in the obligations column. The size of the slowdown appears in the row and is not located in either survey's text, so no figure is used; measure it |
| Vigor "made single-threaded or uniprocessor choices of the same kind" as the systems that take concurrency out of the verified scope | CR-A §5.1, one sentence naming four systems with no locator. It was the ground of the concurrency condition, and the primary row above now supports it. It is not counted as corroboration of any claim |
| The two source sets share no author, and CR's two rows do not cite each other | The bibliography of CR-A. The shared shape, state and iteration in a library with the rest checked apart, is our reading of the two rows. It is not a claim that the sources present them as one move, and neither delivery is corroborated by the other |
| CR-A places a verified library beside partitioning kernels as a version of the same move as delegating to a trusted component | CR-A §8.3, "§5 places it beside partitioning kernels and verified libraries, the literature's versions of the same move". This entry keeps its own identity and cites the placement as the survey's only |
| The `yes` routing answer, the state, bounded-iteration and concurrency conditions, the print-quota, invoice-rounding and scheduling cases | New synthesis |
| This catalogue form improves selection or transfer | Hypothesis only; no application or comparative result for this entry |

**Mining provenance.** Exact material used: the repository survey
`docs/research/compositional-reasoning.md`, §10.3 rows D5 and D15; the underlying
`docs/research/compositional-reasoning-a.md`, §5.2 (the Vigor and Cogent entries),
§5.1 (the single-threaded sentence), its agent lens after §5.2, its
§9 walk-away table, §8.3 and the D5 and D15 rows of its design-choice table.
CR-B does not treat either row. At admission, access was survey-mediated, with no
fresh read of Zaostrovnykh et al., O'Connor et al. or Amani et al., and no primary
text was quoted beyond the surveys' short quotations.

Revision 2 used `docs/research/catalogue-coordination-a.md` CC-40, with the
register's §1, §4.1, §4.3, §6 and §8.2. That register read Zaostrovnykh et al.
2017 §1 to §8 and 2019 §1 to §7 in full, from the authors' copies; both are
summarise-only. Wherever an evidence row above names the register, its quotations
are the register's checked quotations of those papers. Each other quotation is
still the survey's, and its row says so. The register read neither paper of the
language delivery. Its §5.1 row on lazy proofs and its §5.2 row on the library's
structures name this entry, and are dispositions of the closing slice of
`catalogue-coordination-k38`. The record's proposals that were not adopted, and
the reasons, are in the evidence register's disposition for CC-40.

**Lifecycle/trial rationale.** Active after seed admission, and again after the
admission of revision 2. Untested, because no actual application of this entry has
been recorded. Known uses of this exact
entry: none. The reported network functions and file system remain source
evidence only.

**Admission record.** Author and admitter of revision 1: the commissioned seed
session `seed-restricted-fragments-k171`, acting under the repository owner's scope
grant for the seed catalogue (`strategy-catalogue-k29`). Author and admitter of
revision 2: the admission session `coordination-verified-library-and-layers-k360`,
acting under the repository owner's commission for the catalogue's admission leaves
(`catalogue-breadth-k20`). Independence: **self-admitted** — each revision was
authored and admitted by one session, so admission supplies no independent support.
Rationale: the full entry was read
against the entry form. D5 and D15 are admitted as one entry because both keep the
state and iteration that make the logic costly to check in a library proved once,
and check the rest against its contracts; they differ in how the rest is checked
and in how the logic is written, and the entry states each delivery's own
preconditions. It is admitted apart from `delegate-an-obligation-to-a-trusted-component`
because the library here is built and proved by the project, and apart from
`confine-crash-safety-and-concurrency-to-one-layer` because what it confines is
state and iteration, not crash recovery and interleaving. The Boundary effect
separates the state from the logic, and the typed regroup alternative is present.
No `requirement` field is declared: the move changes interfaces inside the system,
which the transition covers, and drops no promise that a consumer outside it holds;
if the language delivery's slowdown, the exhaustive-checking delivery's measured
throughput penalty, or running the logic one invocation at a time broke a published
latency or throughput promise, the branch would need the field and a repeat
admission. Revision 2 adds the trusted base and, under exhaustive checking, the
link from library objects to the specification's state as obligations the
logic's proof rests on, and changes
no route, predicate or near miss. The invoice-rounding near
miss tests the route's premise (interference), and the scheduling contrast tests
the vocabulary condition (well-formedness). The evidence register holds the record.

**Revision record.** Substantive revision 2. Consumers identify this text by its
enclosing VCS commit or export digest. Revision 1 was the first admitted text.
Revision 2, by `coordination-verified-library-and-layers-k360`, merges the
catalogue-coordination register's CC-40, its primary read of Zaostrovnykh et al.
Added: an obligation row for the trusted base, the checking tools and the
environment the logic runs in; an obligation row, under exhaustive checking, for
the link from each library object the logic uses to the state the specification
names; both in the Contracts, Application step 5, the Verification benefit, the
preservation check and the positive example. The measured cost of one library, and
its functions' throughput penalty, replace "no figure" in the Quality precondition,
the Forces and the Costs. Nine evidence rows were added from the register's checked
quotations. The vocabulary row's first quotation moved to the primary, and the
concurrency sentence's row now points to the primary's; the first evidence row says
that the register holds neither of its quotations. The predicate origin names the
register's read. The route, routing answer,
kind, Boundary effect, signals, other preconditions, contraindications, near miss,
Transition, relations and aliases are unchanged.

**Agent premise.** CR D5's agent-premise column reads "Rests on scarce, reusable
expert effort; if agents make that effort cheap, the move weakens relative to
removals" (with the survey's label, a hypothesis), and D15's reads "Unchanged". The
library's contracts and proofs are the expert effort the premise names. Whether
agents that write the contracts and proofs cheaply change the case for this move
against the removals is a hypothesis for the trials. The vocabulary match and the
faithfulness of the models are facts about the specification and the library, not
about who writes the proof.

## Examples

**Invented positive case.** In the print-quota service above, a small library
offers a per-user window counter with three operations: read a user's pages in the
window, record a job's pages at a time, and expire the counts older than an hour.
Its contract says what each returns and changes, in the words the property uses:
pages in the last hour. The library is proved once against those contracts. The
admission handler keeps no state and calls the library: it reads the user's count,
compares the total with the quota, and records the job if it is admitted. Under
exhaustive checking, each call is replaced by a model of its contract, checked
against the library, and every path through the handler is enumerated, so the
property is checked without the table's layout or the expiry loop. The record lists
what the proof rests on: the contracts, the models' check, the link from the
counter to the specification's pages in the last hour, the tools and the runtime
beneath the handler, and the assumption that requests are handled one at a time. It names the end of the arrangement: a property
about a user's job history that the counter cannot express.

**Invented contrast.** An invented lesson scheduler keeps its rooms and bookings
in a generic hash map with put and get. Its property is that no two lessons
overlap in a room. Unlike the near miss, the state does outlive an invocation and
does entangle the logic. The vocabulary condition fails instead (well-formedness):
the library's primitives are at the level of keys and values, and the property is
about time intervals. Every handler's proof would rebuild the overlap relation from
map operations by hand, which is the gap the tools cannot close. Give the library
operations at the property's level, such as "the lessons in this room that overlap
this interval", and prove those, before claiming that the logic is checked apart
from the state.
