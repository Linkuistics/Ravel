---
id: make-ownership-exclusive
substantive-revision: 3
title: Make ownership exclusive (exclusive components; ownership or linear types)
kind: enabling
entanglements: [split-invariant, joint-verification]
origin: adapted
lifecycle: active
trial: untested
admission: self-admitted
aliases: [exclusive components, ownership types, linear types for unaliased state]
conditional: [transition, checkability, requirement]
---

# Make ownership exclusive

Adapted from row C10 of the combined decomposition-moves survey (DM:
`docs/research/decomposition-moves.md` in the Grove repository) and row D2 of
the combined compositional-reasoning survey (CR:
`docs/research/compositional-reasoning.md`). The synthesis carries them as row
EK2.4. The cases below are invented; they are neither executions nor results.
Selection comes first: read the route for your tag, its preconditions and the
near miss before the application. The [guide](guide.md) owns the vocabulary,
questions and counter-move rules this entry answers to.

A piece of mutable state is reachable from several units, and each can change
it. The move gives the state exactly one owner at a time. The other units
receive a copy of their own, ask the owner to act, or receive the state by a
transfer that ends their access. The move has two deliveries. **By design**
(C10), the designer assigns the owner and removes the other units' write
paths. **By type** (D2), ownership or linear types make the language's checker
refuse a second live reference that can write, so exclusivity is enforced
rather than kept by convention.

Where no published access of the other holders is withdrawn, the move keeps
every promise. Two published accesses can be: a published operation that lets
its callers keep using a value after handing it over, which the transfer
delivery stops, and a published direct write form, such as a public mutable
field or a returned writable reference, which a copy or a request replaces
whatever need it met. Whoever the callers or holders are, and even when every
known one is inside the change or none is known, the provider then drops the
access it allowed. That branch earns no preservation credit, and its
[requirement change](#requirement-change) record and the contract owner's
decision must be complete before the move is applied there.

## Selection

**Entanglement.** A pricing unit and a checkout unit both hold one mutable
basket object. The checkout unit applies a discount; the pricing unit, holding
the same object, recalculates totals and overwrites the discounted line. Each
unit keeps the rule "the total equals the sum of the lines" in its own
operations, and each breaks it for the other. Moving the basket, or splitting
either unit, can change behaviour, because the other unit sees the change.
Checking either unit's operation must account for every other unit that holds
the object.

### Route: split-invariant

**Choose when:** A named invariant constrains state that several units can
write, because each holds a reference to the same mutable state, not because
the domain gives the state several owners; each unit's need can be met by a
copy of its own, a request to one owner, or a transfer that ends its access;
and the copies that result need not stay equal to the original. Check
[the preconditions](#conditions), especially the accidental-sharing condition
and the copies condition.

**Predicate origin:** adapted. **Evidence:** [Evidence](#evidence), mechanism
claim. The exclusive-component constraint and its failure for data with
genuinely several owners are DM C10's (Opdyke 1992). The copies condition is
DM C10's cost column, stated as a precondition.

**Routing answer:** yes.
**Question revision:** 2.
**Routing rationale:** the `split-invariant` question asks whether one owner
can serialise every invariant-threatening operation within the required
resource bounds. The move makes one owner the only party that can write the
state, so the owner serialises those operations; other units' writes become
requests to it or stop. Where one owner cannot serialise the workload, the move
is unavailable and the `no` stream's partitioned alternatives apply.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

### Route: joint-verification

**Choose when:** A named property of one unit's operations must be checked
against changes other units can make through references they share with it;
the state can be made tree-shaped under one owner at a time; and the language
or verification tool supplies ownership or linear types, or the designer can
enforce the same discipline and state it. Check
[the preconditions](#conditions), especially the tree-shape condition and the
trusted-code condition.

**Predicate origin:** adapted. **Evidence:** [Evidence](#evidence), mechanism
claim. The type-discharged framing and aliasing, and the limits for shared
structures and unchecked code, are CR D2's (Li et al. 2022; Lattuada et al.
2024; Jung et al. 2018).

**Routing answer:** yes.
**Question revision:** 1.
**Routing rationale:** the `joint-verification` question asks whether the named
property depends on interference between state owners. D2's lever is to remove
interference that comes through shared references, so that each operation's
check frames only the state it owns. Where the property does not depend on
such interference, the lever has nothing to remove.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

**Boundary effect:** none. The shared state had no single owner; the move puts
it under one, and the co-holders each keep their other responsibilities.
Nothing now under one owner is separated, so the current-unit regroup
counter-move is not owed. Merging the co-holding units is still carried as a
typed regroup relation, because it is a regroup of baseline units that can
serve the same invariant.

<a id="conditions"></a>
### Conditions and route scope

Conditions below apply to both routes unless a tag is named explicitly.

**Signals:**

- `split-invariant`: two units each hold a reference to the same mutable
  object, and a bug report shows one unit's write undoing or corrupting the
  other's.
- `split-invariant`: a refactoring that moves or splits a unit changes
  behaviour elsewhere, because another unit sees the moved state change.
- `joint-verification`: a unit's specifications must say which state its
  operations leave untouched, and much of the proof effort, or of the solver's
  time, goes to showing that other references do not alias that state.

| Precondition | Type | Evidence needed; enabling work if absent |
|---|---|---|
| The state is shared by accident: no party needs to observe another party's writes to it as they happen | Well-formedness | For each holder, ask what breaks if it saw a private copy instead. Data with genuinely several owners, such as an item several users edit together, does not fit (DM C10's failure column); decide its ownership first, or keep the coordination |
| Every holder of the state, and every path that creates a reference to it, is listed | Well-formedness | Trace where the state is created, stored, passed and returned. A missed path leaves a second writer |
| Each non-owner's need is met by a copy of its own, a request to the owner, or a transfer that ends its access | Preservation | Name the choice for each holder. A holder that must write and must see the owner's state at once keeps a cross-owner operation |
| No copy must stay equal to the original | Preservation | A copy that must be kept in sync makes a new invariant across owners (DM C10's cost column); give that state one authority instead, or keep the sharing |
| Observable behaviour is preserved, including each holder's view of the state | Preservation | Replay each holder's scenarios, including interleaved ones, before and after |
| `joint-verification` only: the state is tree-shaped under the chosen owners | Well-formedness | Shared directed acyclic structures keep heap reasoning; in one converted system, 9% of it remained (Li et al. 2022, via CR D2). Keep those parts under explicit specifications |
| `joint-verification` only: code the type discipline does not check, such as unsafe blocks or foreign libraries, is listed with its own argument | Quality | Each such library owes a separate proof (Jung et al. 2018, via CR D2). An unsupported prediction makes the saving a probe candidate |
| The copying, requests or transfers cost what the workload allows | Quality | Estimate the copies' size and frequency and the owner's request rate |
| Ending a published access to the state is authorised: a published operation's callers' use of a value they hand over, or a published direct write form | Authority | A promise that callers may keep using the value after the call, and a promise that holders may write the state directly through a public field or a returned writable reference, are each part of the contract whoever currently uses them, even when every known caller or holder is inside the change, has moved to a copy or a request, or none is known, and even when an owner request meets the same need: the request is a different element from the form. Take each test from the operation's or interface's own statement: does it let callers use the value afterwards, or tell them not to; does it offer the direct write? Where it offers either, the owner decides for that element, even if it is called incidental, and the [requirement change record](#requirement-change) is completed first. Without the record and the decision, keep the operation's by-reference hand-over, or keep it beside a transferring one, and keep the direct write form with the owner's requests beside it. A statement that already told callers not to use the value afterwards, or never offered the direct write, needs only that finding, for that element |

**Contraindications and alternatives.** If several parties genuinely own the
state, the move does not apply: decide ownership first with
[one consistency unit per invariant](entry-one-consistency-unit-per-invariant.md),
or [keep the coordination](entry-keep-the-coordination.md). If a copy would have to stay equal to its original,
the move converts aliasing into replication; give the state one authority with
derived copies instead, with
[derive redundant state](entry-derive-redundant-state.md). If the state is
a shared graph, the type delivery forces copying or leaves heap reasoning in
place; keep the design delivery with an explicit specification of the shared
part. Hyperkernel's authors found that "Rust's ownership model posed
difficulties" for a single-threaded kernel with many entry points (via CR-A
§5.1).

**Near miss.** A shared whiteboard application gives every participant's view
the same drawing model, and a designer proposes private copies so that each
view "owns" its model. It looks like accidental sharing: several units hold one
mutable object. But participants must see each other's strokes as they are
drawn. The distinguishing fact is the accidental-sharing condition: each view
needs the others' writes. The drawing has several genuine writers, and the
design needs a coordination or consistency move, not exclusivity.

**Forces.** One owner keeps the state's invariant; refactorings that move the
state become behaviour-preserving (Opdyke 1992, via DM C10); and where types
enforce it, the checker discharges framing and aliasing (CR D2). The costs are
copies, and keeping them in sync if they must agree (DM C10); requests to the
owner; and, for the type delivery, the soundness of the type system and a
proof for each unchecked library (CR D2).

## Application

1. Name the state, the invariant or property at stake, and every holder and
   reference path.
2. Confirm that no holder needs to see others' writes as they happen.
3. Choose the owner. For each other holder, choose a copy, a request to the
   owner, or a transfer.
4. Remove the other holders' write paths one at a time: replace each with its
   copy, request or transfer, and replay its scenarios. Test each path for
   publication from the operation's or interface's own contract statement
   first. A published direct write form stays offered, with the owner's
   requests beside it, and a transfer that would replace a published
   operation's by-reference hand-over keeps the hand-over beside it. The
   operation's call stays offered; only the callers' later use of the value
   ends, or the direct write form is removed, once the requirement change
   record and the owner's decision authorise it, even when every known caller
   or holder has moved to a copy or a request or none is known.
5. Where the language supports it, express the ownership in types, so that the
   checker refuses a second writing reference; list the code it does not
   check.
6. Record the owner, the chosen treatment of each former holder, and any
   remaining shared part with its specification.

**Transition (conditional field).** Where stored records or consumers outside
the change hold references to the state, the owner first becomes the only
writer while other holders keep reading; outside writers then move, one at a
time, to requests to the owner, which keep their write outcomes while a
published direct write form they used stays offered. Consumers that
receive the state by a published operation, or write it through a published
form, keep that access until the branch's requirement record is complete and
the owner of the operation or interface has decided, whoever has moved to a
copy or a request. The end condition says when the owner may end that access or
form, never whether a record is owed: ending it drops the published promise
whoever still uses it. It is observable, such as no later use of a handed-over
value, or no direct write through the form, over a stated window with every
inventoried caller or holder moved, and it never stands in for the owner's
recorded decision. A type-enforced delivery
starts at the owner and spreads outward through its callers' interfaces; each
step is a supported stopping state.

**Verification benefit (conditional field).** The property is each owned
operation's specification, checked against the state that operation owns,
with framing and aliasing discharged by the type checker. In the one converted
system reported, a verified key-value store, the conversion gave "28% fewer
lines of proofs and 30% shorter verification time overall", and proof text in
the converted components fell 56%, with some refactoring mixed in (Li et al.
2022, X, via CR-A §5.1). Across tools, Verus's solver time grew linearly with
memory modifications where Dafny's grew sharply (Lattuada et al. 2024, X). The
composition obligations that remain are the type system's soundness, a proof
for each unsafe or foreign library, and heap reasoning for shared structures
(CR D2; CR §4.10). The evidence is one system for the saving; no measurement
exists for this invented case.

<a id="requirement-change"></a>
**Requirement change (conditional field).** Mandatory on either of two
branches. On the transfer branch, a published operation takes a value that its
contract let callers keep using after the call, and the move makes the call end
their access. On the direct-write branch, the interface offers other holders a
direct write to the state, such as a public mutable field or a returned
writable reference, and the move replaces it with a copy or a request. Each is
mandatory even when every known caller or holder is inside the change, has
moved to a copy or a request or none is known, since the promise was published
whoever currently uses it, and the direct-write branch even when an owner
request meets every holder's need, since the request is a different element
from the form. Where the operation's own contract already told callers not to
use the value afterwards, or the access or form was never published, record
that finding instead, for that element, and leave the rest empty; the
operation's call stays offered either way. Keep the
record with the campaign's requirement record, apart from the
decomposition work, so that dropping the access does not pass for a
simplification.

- **Current promise:** the published operation's contract, or the published
  direct write form, and the callers' or holders' observed use of the value
  after the call or of the state through the form.
- **Proposed revision:** the operation takes the value by transfer, and
  callers' later use is refused; or the direct write form is closed and a copy
  or a request offered, with the form named as dropped.
- **Classification:** whether later use, or the direct write form, is a
  required user outcome, an external compatibility constraint, an incidental
  choice or a proposed revision (DM C58), with the evidence. A still-published
  access promise needs
  its contract owner's decision even if labelled an incidental choice. Only an
  evidenced never-published incidental choice, or an authorised revision, lets
  this branch proceed. An access the operation was owed to allow but never
  published still needs its accounting and its owner's approval for a drop.
- **Affected consumers:** each inventoried caller that uses the value
  afterwards, and each holder that writes through the form, and whether a copy
  made before the call or a request meets its need, and any whose use the
  inventory cannot see; or the finding that none is known, which
  does not retract the promise.
- **Authorising owner:** the party who owns the operation's or interface's
  published contract, and the recorded decision. The branch stays a proposal until it exists.
- **Alternatives that keep the promise:** copy the value inside the operation
  instead of transferring it; keep the published operation as a copying
  wrapper beside a transferring one; keep the published direct write form beside
  the owner's requests; or leave the design as it is.

## Result

**Contracts.** One owner holds the state at a time and performs every write to
it. Other units hold private copies that need not agree with it, send
requests, or have transferred the state away. Where types enforce the
discipline, a second writing reference is refused by the checker, except in
listed unchecked code.

**Preserved obligations.** Preserve each holder's observable behaviour and the
invariant.

| Obligation | Disposition and discharger | Check |
|---|---|---|
| Keep the invariant against every holder's writes | Moved from cooperating holders to the one owner; removed as a cross-holder obligation | Each holder's scenarios, including interleaved ones |
| Frame what other references might change | Removed by the type checker where types enforce ownership; kept, with an explicit specification, for shared structures and unchecked code | A second writing reference is refused; the unchecked list is reviewed |
| Keep copies consistent | Introduced only if a copy must agree; then the precondition failed and a different move applies | No copy is read as if it were the original |
| Serve outside writers | Moved to requests to the owner, which serve the need and do not stand in for a published direct write form | No outside unit writes the state directly, except through a form that stays offered |
| Write the state directly through a published form | Unchanged while the form stays offered. Where the form was published, replacing it with a copy or a request drops it, whoever has moved or none is known, on the owner's recorded authorisation, with no preservation credit, even where a request meets each holder's need. Never published: replaced on that finding | The interface's own statement; the requirement record and the owner's decision. The holder inventory supplies the affected holders and never decides publication |
| Let callers use a value after handing it over | Dropped on the published transfer branch, on the owner's recorded authorisation, whoever has moved or none is known, with no preservation credit even when the record is complete; unchanged while the operation keeps its by-reference hand-over, and kept where a copy replaces the transfer | The operation's own contract statement for publication; the requirement record and the owner's decision. The consumer inventory supplies the affected consumers and never decides publication |

**Costs and failure modes.** Copying and allocation; requests to the owner;
type annotations and restructuring toward trees. The move fails where the
state has several genuine owners, where copies must agree, and where the
structure is a shared graph that the type discipline cannot express.

## Check and recovery

Check **preservation** by replaying each former holder's scenarios, alone and
interleaved, before and after. These are proposed checks, not results.

Check **improvement** with one recorded change to the owner's operations: does
checking it need only the owner's state and specifications? For the type
delivery, try to create a second writing reference outside the listed
unchecked code; the checker should refuse it. Falsifiers include a holder that
still writes directly, a copy that a consumer treats as current, proof
effort that remains on shared parts, and a published operation changed to
transfer, ending its callers' later use of the value, or a published direct
write form replaced by requests, with an empty requirement record because the
inventory showed no caller using it, because a request meets each holder's need
or because the use was called incidental.

**Inverse/recovery.** Return the reference to the former holders and restore
their cooperation; remove the type annotations. Callers of a published
operation whose transfer replaced its hand-over regain their access through the
copying wrapper, if it was kept. Once the access or form has been dropped on the owner's
authorisation, restoring it is a contract change and follows the transition in
reverse; an empty caller inventory does not make it free.

## Relations

Targets without admitted entries are deliberately named, unlinked alternatives.

| Type | Target | Condition and reason |
|---|---|---|
| `enables` | [One consistency unit per invariant](entry-one-consistency-unit-per-invariant.md) | An owner can hold an invariant's state as one unit only after other holders stop writing it |
| `alternative-to` | [Stop exposing a mutable representation](entry-stop-exposing-a-mutable-representation.md) | The owner is already decided, and references escape through its interface |
| `alternative-to` | [Derive redundant state](entry-derive-redundant-state.md) | Copies must stay equal to the original: keep one authority and derive them |
| `alternative-to` | [Keep the coordination: a real or faster distributed transaction](entry-keep-the-coordination.md) | The state has several genuine owners who must see each other's writes |
| `alternative-to` regroup | [Merge the co-holding units](entry-merge-units-that-change-together.md) | The holders change together, and one unit can serve all their needs |
| `alternative-to` | Baseline: leave as is | The holders already keep the invariant, and it is not expected to change |

## Evidence

**Origin.** Adapted from the combined research's C10 transformation and D2
design choice. The routing predicates, preconditions, near miss, cases and
field structure are our synthesis. They are not quotations or claims that the
cited authors endorsed this entry. No source code, diagram or long passage is
reproduced.

| Claim | Support and limits |
|---|---|
| Behaviour-preserving moves need each component to be exclusive to one owner | DM C10 and DM-A §1.1 and §2.1, quoting Opdyke 1992 (T): "each component must be exclusive to one aggregate object". One survey |
| Copies to keep in sync; fails for data with genuinely several owners | DM C10's cost and failure columns and DM-A row 10, which names Megastore's blogs as the several-owner case (R). The survey gives no quotation for that case |
| Ownership or linear types discharge framing and aliasing; the measured saving | CR D2 and CR-A §5.1: Li et al. 2022 (X, one system, some refactoring mixed in); Lattuada et al. 2024 (X). CR labels the row Moderate |
| Type soundness, unchecked code and shared structures remain | CR D2, CR §4.10 and CR-A §1.5 and §5.1: Jung et al. 2018 (T); Li et al. 2022's 9% heap-reasoning remainder; the DAG limit is High in CR |
| Hyperkernel's difficulty with Rust's ownership model | CR-A §5.1 (one report, via the survey) |
| C10 and D2 are one mechanism with two deliveries | Survey and synthesis inference, following the synthesis row EK2.4 |
| **Recorded, not adopted:** global variables, class variables and singletons, as signals; global data that never changes, as a near miss; the dose, and the width of a scope, as exceptions | Fowler gives global variables, class variables and singletons as the forms of global data, and Jerzyk & Madeyski name the singleton pattern too (*Refactoring* 2nd ed. ch. 3, the publisher's excerpt; their catalogue, full access; A). No signal of this entry names one of them. A list of forms would be a new signal, with no instance, and it is not added. Fowler's description of global data, that any part of the code can modify it, is cited in [making inputs explicit](entry-make-inputs-explicit.md), whose first precondition has every writer of a global as a producer. The evidence register's disposition for CS-21 says how near this entry's opening is; no field here names a global. **A near miss.** Fowler says that global data which is guaranteed never to change after the program starts is relatively safe, if the language can enforce the guarantee. The catalogue-smells register proposes that as a near miss. It is not adopted: the route asks for state that several units can write, and no reader would take it to hold for data that no unit can write once the program has started. The sentence is cited in [stopping the exposure of a mutable representation](entry-stop-exposing-a-mutable-representation.md), for its Forces. **Exceptions that no field states.** Fowler says that what separates a poison from something harmless is the amount, and that mutable data is no great problem in a variable whose scope is a few lines, with a risk that grows as the scope grows. No field reads how much of a program's data is global, or how widely a variable can be reached. For a variable that no second unit reaches, the route's first clause already fails. The entry leaves state shared in these fields: the cell of the third precondition, where a holder keeps a cross-owner operation; the cell of the copies precondition, for its half that keeps the sharing; the cell of the tree-shape precondition; the authority precondition; the third contraindication, which keeps a shared structure under an explicit specification; the Transition field, under which the callers of a published operation keep their access until its change is authorised; the Classification, Authorising-owner and Alternatives lines of the requirement record; the framing obligation, kept for shared structures and unchecked code; the baseline relation; and the contrast. It counts a cost in these: the precondition for code that the type discipline does not check; the cost precondition; the report of one kernel's difficulty, in the contraindications; the Forces; the composition obligations of the Verification benefit; the obligations for requests to the owner and for a caller's later use of a value; and the Costs. Left off both lists: the routes, a failed clause of which can send a reader to another move; the cells, contraindications and relations that send state with several genuine owners, a copy that must stay equal or an owner whose references escape to another move, among them the other half of the copies cell; the obligation for copies that must agree, which arises only where a precondition has failed; the near miss, which sends a reader to a coordination or consistency move; the falsifiers, which test the result; the recovery, which undoes the move; the regroup and the `enables` relation; and the Agent premise. The baseline relation is the nearest, and it reads whether the holders already keep the invariant, which neither sentence says. Both are recorded as Fowler's own, with no instance, and no contraindication is added. The signals, the routes, the preconditions, the contraindications and the near miss are unchanged. The evidence register's disposition for CS-21 has the quotations. Via the catalogue-smells register, CS-21 (A). That record says that no false positive was measured and that it holds no evidence of effect |
| The routing answers, near miss, boundary effect and transfer branch | New synthesis. The transfer branch follows the requirement-field pattern settled by `seed-contract-weakening-k142`, keyed on publication of the callers' access promise and of any direct write form, whoever currently uses it, not on the caller inventory (`publication-scoping-access-and-calls-k550`, `publication-scoping-access-and-calls-k566`) |
| This catalogue form improves selection or transfer | Hypothesis only; no application or comparative result for this entry |

**Mining provenance.** Exact material used: the repository surveys
`docs/research/decomposition-moves.md` §8.2 row C10;
`docs/research/decomposition-moves-a.md` row 10 (§7.2), §1.1's ownership
paragraph and §2.1's enabling-move paragraph quoting Opdyke;
`docs/research/compositional-reasoning.md` §10.1 row D2 and §4.10; and
`docs/research/compositional-reasoning-a.md` §1.5, §5.1's type-discipline
paragraph and its D2 row (§5.5). Access is survey-mediated, not a fresh
primary-source read. Short quotations are the surveys' quotations of their
sources.

The catalogue-smells merge used `docs/research/catalogue-smells-a.md` CS-21,
with the register's §1, §4.9, §5.2 and §5.3. Its access was open for the
publisher's excerpt of Fowler's chapter 3 and full for Jerzyk & Madeyski's
catalogue. Fowler's chapter is summarise-only; the catalogue's entry text is
MIT-licensed and may be adapted with its copyright notice. Both are
paraphrased here and neither is quoted or adapted; the quotations are in the
evidence register's disposition for CS-21. Global Data and Mutable Data name
a situation, not this entry's mechanism, so neither gives an alias. The
register files CS-21 under `split-invariant`, one of this entry's routes, and
no route is added. The record states no preserved property.

**Lifecycle/trial rationale.** Active after seed admission; untested because no
actual application of this entry has been recorded. Known uses of this exact
entry: none.

**Admission record.** Author: the commissioned seed session
`seed-ownership-and-aliasing-k149`. Admitter: the same session, acting under
the repository owner's scope grant for the seed catalogue
(`strategy-catalogue-k29`). Independence: **self-admitted** — author and
admitter are one session, so admission supplies no independent support.
Rationale: the full entry was read against the entry form; `split-invariant`
answers `yes` because the move makes one owner the only writer, and
`joint-verification` answers `yes` because D2 removes interference through
shared references; the whiteboard near miss tests the accidental-sharing
condition. The evidence register holds the record.

**Revision record.** Substantive revision 1, the first admitted text. An
editorial change by `seed-authoritative-state-k150` linked the one-authority
alternative to derive-redundant-state once it was admitted; no claim changed.
Consumers identify this text by its enclosing VCS commit or export digest. An
editorial change by `seed-transactional-coordination-k153` linked the
now-admitted keep-the-coordination (DM C41) alternative; no claim changed. An editorial change by `seed-merge-moves-k166` linked the now-admitted merge-units-that-change-together (DM C66) regroup alternative in Relations; no claim changed.
An editorial change by `smells-invariants-k329` recorded the proposals of the
catalogue-smells register's CS-21 for this entry as not adopted: the forms
of global data as signals, global data that never changes as a near miss,
and the dose and the width of a scope as exceptions, with two lists of the
fields that already leave state shared or count a cost. No field is
credited. No alias, signal, near miss, contraindication, route or relation
was added. No claim changed.

Substantive revision 2, by `publication-scoping-access-and-calls-k550`, is
material. It keys the `requirement` field on publication of the callers'
access promise, not on whether every caller is inside the change: the record is
owed even when every known caller is inside the change, has moved to a copy or
none is known, and only an access never published, or one the contract already
told callers not to rely on, exempts itself. The incidental-label sentence is
replaced by the contract owner's decision for any still-published access. The
introduction, the Authority precondition, Application step 4, the Transition
and its end condition, the Affected-consumers line, the access obligation row,
the falsifiers, the recovery and the positive case state the same test. Routes,
aliases, relations and questions are unchanged and no source support or
quotation was added.

Substantive revision 3, by `publication-scoping-access-and-calls-k566`
(integrating review `publication-scoping-access-and-calls-review-k565`), is
material. Revision 2 scoped the `requirement` field to the transfer branch
alone, but Application step 4 also removes a holder's published direct write
form, such as a public mutable field, and a copy or a request keeps the need
and not the form. The field gains the direct-write branch as a second trigger,
keyed on publication of the form whoever uses it and even when a request meets
every holder's need. The introduction, the Authority precondition, Application
step 4, the Transition and its end condition, the Current-promise,
Proposed-revision, Classification, Affected-consumers, Authorising-owner and
Alternatives lines, the serve-outside-writers and new direct-write obligation
rows, the falsifiers, the recovery, the evidence claim row and the positive case
state the same test. Routes, aliases, relations, questions and sources are
unchanged and no quotation was added. Revision 2 had no recorded application,
so no exposure is carried.

**Agent premise.** The sources' arguments concern human refactorers and
provers. An agent that edits one unit may not see a reference another unit
holds, which would favour the move; a type checker also refuses an agent's
second writing reference before any run, which a convention cannot do. Both
are hypotheses for the trials. CR records the soundness side conditions as
unchanged by who does the work.

## Examples

**Invented positive case.** An invented invoicing service passes one mutable
`Invoice` object to a tax calculator and to a discount applier, which both
write its lines. Make the invoice owner the only writer: the calculator and
the applier return proposed line changes, and the owner applies them in a
stated order. Neither needs the other's writes as they happen. Replay the
three orders in which the two could previously interleave. The two are internal
calls, and the service's interface statement lets no outside caller keep using
the invoice after the call and offers no outside holder a direct write to its
lines, so no access promise is dropped. Had the calculator's
operation been offered to separately released callers who kept using the invoice
after it, the record and the owner's decision would be owed before a transfer
replaced the hand-over, even if the in-repository callers were its only known
users.

**Invented contrast.** An invented compiler shares common subexpressions: one
node is the child of several parents, and a designer proposes linear types so
that the checker discharges aliasing. Every node has one writer already, the
optimiser, so the accidental-sharing condition holds; but the structure is a
shared graph, which linear types force into copies. Unlike the near miss, the
failing condition is the tree-shape condition, not the sharing itself. Keep
the design delivery, with the shared nodes specified explicitly.
