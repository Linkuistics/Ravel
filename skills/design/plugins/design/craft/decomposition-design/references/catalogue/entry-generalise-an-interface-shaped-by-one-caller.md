---
id: generalise-an-interface-shaped-by-one-caller
substantive-revision: 8
title: Generalise an interface shaped by one caller (own-terms operations; the caller composes its task)
kind: redraw
entanglements: [shared-decision]
origin: adapted
lifecycle: active
trial: untested
admission: self-admitted
conditional: [transition, requirement]
---

# Generalise an interface shaped by one caller

Adapted from candidate CF-06 of the catalogue-forces mining register
(`docs/research/catalogue-forces-a.md` in the Grove repository). The register
read chapter 6 of Ousterhout's *A Philosophy of Software Design* in the
author's open extract, an image file whose text the register produced by
local OCR; it did not read the book. The extract is all rights
reserved, so this entry quotes only the register's quotations and adapts no
wording. The cases below are invented. They are not executions or results.
Selection comes first: read the route, its preconditions and the near miss
before the application. The [guide](guide.md) owns the vocabulary, questions
and counter-move rules that this entry answers to.

A provider offers an operation that is one caller's task: it does what that
caller wants done at one point in its own work, and nothing else calls it.
The provider therefore holds the task's rule, such as which of its elements
the task acts on and how far, and each new task of that caller is a new
operation of the provider. The move restates the provider's operations in
its own terms and puts each task where it belongs, in the caller, as a
composition of those operations. Ousterhout: "the module’s functionality
should reflect your current needs, but its interface should not. Instead, the
interface should be general enough to support multiple uses." (via the
register, CF-06). Both units stay. The provider keeps what it does to its own
state, and the caller holds what the named tasks choose differently. A
choice of the caller's that those tasks all make alike can stay fixed in an
operation of the provider, and this entry does not claim that it moves.

This entry uses five terms throughout, and the route states the test for
each. A **task operation** is an operation of the provider that performs one
task of one named caller. The **named change** is a recorded or stated
change to that caller's tasks that added or changed a provider operation, or
would. The **named tasks** are of two kinds: each task that a task
operation performs as the provider stands before the move, called a
standing task below; and each task that the named change adds or alters, as
the change left it or would leave it, and, where the change alters it, also
as it was just before the change. An **own-terms operation** is an
operation of the provider that fixes nothing the named tasks choose
differently. A **composition** is a task
written in the caller as calls to own-terms operations.

Where a task operation stays offered beside the own-terms operations, the
move keeps every promise. Where it is withdrawn from a published interface,
consumers lose an operation they were promised. That branch earns no
preservation credit, and proceeds only once its
[requirement change](#requirement-change) record is complete.

## Selection

**Entanglement.** An invented clinic system has an appointment book and a
reception screen. The book offers `move_to_tomorrow(appointment)` and
`move_to_next_week(appointment)`, and each is called only by the screen's
button of the same name. Each operation shifts the appointment and refuses a
time at which its practitioner is already booked, which is the book's own
rule. When reception asked for a third button, move by a fortnight, the book
gained a third operation, and the book's owner had to make, check and release
a change whose only content was a number of days chosen at the screen. The
screen's tasks are written in the book, so a change to what reception does is
a change to both units.

### Route: shared-decision

**Choose when:** A named provider offers one or more task operations, each
performing one task of one named caller, with every known call to it from
outside the provider that caller's; a recorded or stated change to that
caller's tasks, a task added or a task's rule altered, added or changed a
provider operation, or would (the named change); each named task can be
written in the caller as a composition of own-terms operations that the
provider offers or can offer, the named tasks being each task that a task
operation performs as the provider stands before the move (a standing
task), and each task that the named change adds or alters, as the change
left it or would leave it and, where the change alters it, also as it was
just before the change, and an
own-terms operation being one whose contract is stated over the provider's
abstract state and
fixes nothing that the named tasks choose differently, so that each
difference among them, such as which elements are
acted on or how far, reaches it as an argument or as the caller's choice of
calls, and no argument only selects among the tasks; the caller can make
each composition from what it knows and what
the own-terms operations return, and reach them within its latency and
availability bounds; and every state between the calls of a composition
satisfies the provider's invariants, with either no other party able to
observe or change any of the provider's state at any time between those
calls, or a means the provider offers, and the composition uses, of running
them as one step, which is a means that keeps every other party from
observing or changing any of the provider's state at any time between those
calls. The calls are those of one run of the composition, and another party
is anything other than that run which can observe or change the provider's
state: another unit, the provider's own activity apart from those calls, or
another run of the caller, whether of that composition or of other code of
the caller's.
Check [the preconditions](#conditions), especially the named-change,
own-terms and one-step conditions.

**Predicate origin:** adapted. **Evidence:** [Evidence](#evidence), mechanism
claim. The interface that reflects more than the current needs, the method
designed for one particular use and the replacement of special-purpose
methods by a general-purpose one are Ousterhout's, via the catalogue-forces
register (CF-06). The one-caller, named-change, own-terms, reach and one-step
conditions are our synthesis.

**Routing answer:** either.
**Question revision:** 2.
**Routing rationale:** the `shared-decision` question asks whether all
affected parties can consult one runtime decision owner within the required
latency and availability bounds. The decision here is what the named
tasks choose differently, such as how far each one moves an appointment.
Before the move the provider's task operations hold it, and the caller, whose
tasks they are, reaches it by calling them. After the move the named caller
holds it in its compositions and consults no party for it: the provider
receives it as an argument or as the caller's choice of calls, and the caller
asks the provider only for own-terms operations. Where a published task
operation stays offered, the provider still holds that task's choice in it,
and any other consumer of that operation reaches the choice by calling the
provider, as before the move. A
choice of the caller's
that the named tasks all make alike is not the routed decision: an own-terms
operation can still fix it, and the caller then reaches it by calling the
provider, as it did before the move. The move therefore
neither needs a runtime owner that
parties can consult nor is excluded where none can be consulted, and no
supported implication ties it to either answer. Whether the caller can reach
the own-terms operations within its bounds is a separate fact, which the
reach precondition asks for. The answer does not tell this move from [building
on the simpler mechanism](entry-build-on-the-simpler-mechanism.md) or
[splitting by reason for change](entry-split-by-reason-for-change.md), which
also answer `either`; the contraindications state the facts that choose.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

**Boundary effect:** separates what the named tasks choose differently
from the provider, for the named caller's compositions. Before, the
provider's owner holds each task operation
whole: what the task chooses, and what the operation does to the provider's
state. Afterwards the caller's owner holds what the named tasks choose
differently, in the compositions. The provider's owner keeps the own-terms
operations, and with them any choice of the caller's that those tasks all
make alike and an operation fixes. Where a published task operation stays
offered, the provider's owner also keeps that task's choice in it, so the
choice has two holders, the composition and the kept operation, for as long
as the operation is offered. A responsibility
under one owner is divided between two, so the
current-unit regroup alternative is owed. The groupings searched are these:

- **Nominated regroup:** join the caller and the provider into one unit. The
  rule and the state it acts on then sit with one owner, and no interface
  between them has to be general.
- **Recorded, not nominated:** leaving each task in the provider. That is the
  baseline, not a regrouping of current units.
- **Unsearched:** groupings beyond the caller and the provider.

See [Relations](#relations).

<a id="conditions"></a>
### Conditions and route scope

The route above is this entry's only tag; every condition applies to it.

**Signals:**

- `shared-decision`: a new task of one caller adds an operation to a
  provider, and nothing but that caller calls the operation.
- `shared-decision`: a change to what one caller's task does is made in an
  operation of a provider that only that caller calls.
- `shared-decision`: several operations of a provider differ only in which
  of its elements they act on, or how far, and each is called from one point
  in the same caller.

| Precondition | Type | Evidence needed; enabling work if absent |
|---|---|---|
| Each task operation, its caller and the task it performs are named, and every known call to it from outside the provider is that caller's | Well-formedness | List the operation's call sites. Ousterhout's question is "In how many situations will this method be used?" (via the register, CF-06). An operation that two or more callers use is not one caller's task; see the contraindications. Where the operation is published, consumers the inventory does not show may exist: see the Transition field |
| The named change exists: a recorded or stated change to the caller's tasks, a task added or a task's rule altered, added or changed a provider operation, or would | Quality | Cite the change or the scenario, and the provider operation it added or changed. A task that has never changed and that nobody asks to change shows no cost; see the contrast. An interface made general with no such change is a forecast, which the Evidence records as Ousterhout's wider position and this entry does not adopt |
| Each named task can be written in the caller as a composition of own-terms operations | Well-formedness | List the named tasks by the route's definition: each standing task, and each task the named change adds or alters, as the change left it or would leave it and, where altered, as it was just before the change. Where one change adds or alters several tasks, each is listed. A task as a recorded change left it is listed beside the standing task even where a later change has made the two differ. Write each composition. List what differs among the named tasks, and check each operation against the route's definition of an own-terms operation: its contract is stated over the provider's abstract state, and each difference reaches it as an argument or as the caller's choice of calls. State each contract without reference to another operation's. An operation that fixes, under a neutral name, a choice that another named task makes differently is still a task operation. The definition does not reach a choice of the caller's that the named tasks all make alike: read each contract for one, as step 3 says. That reading records the designer's judgement and is no condition of this route, and this entry gives no test of it; see Check and recovery. A task that can be written only by reading the provider's representation is not composable; see the contraindications. Enabling work: the provider's owner adds the own-terms operations beside the task operations |
| The caller can make each composition from what it knows and what the own-terms operations return, and reach them within its latency and availability bounds | Well-formedness | For each composition, name where each argument comes from, and state the caller's bound against the number of exchanges. In one process the added calls are usually negligible; across a network each is an exchange. Where the exchanges cost, see the contraindications |
| Every state between the calls of a composition satisfies the provider's invariants; and either no other party can observe or change any of the provider's state at any time between those calls, or the provider offers a means of running them as one step and the composition uses it, a means of one step being one that keeps every other party from observing or changing any of the provider's state at any time between those calls. The calls are those of one run of the composition, and another party is anything other than that run, as the route defines it | Preservation | List the provider's invariants and, for a run of each composition of more than one call, each other party that can observe or change the provider's state between its calls: each other unit, the provider's own activity apart from those calls, and each other run of the caller, of that composition or of other code of the caller's. A second run of the caller's own composition that can fall between the calls of the first is another party. A lock on the whole of the provider's state that its owner may re-enter is a means of one step where nothing but the run can enter under it, and is none where another run of the caller can. A composition of one call has no state between calls. That says nothing of what its operation lets another party observe or change while it runs, which the one-step condition does not test; see Check and recovery. Where another party can act between the calls of any named task's composition and no such means exists, the condition fails for the route and not for that task alone; see the contraindications and the near miss. A means under which another party can still observe or change any of the provider's state between the calls, such as a lock on part of that state, or a transaction during which other parties read the provider or their changes take effect, is not a means of one step by the route's definition, whatever the composition then gives each party; see Check and recovery. Enabling work: the provider's owner adds a means of running the calls as one step, and the condition is tested again with the composition using it |
| Each standing task gives the caller what its task operation gave, including its failures | Preservation | Compare the composition of each standing task with its task operation on the same inputs, including a failure at each call. An own-terms operation that validates or reports failure differently from the task operation changes what the caller observes. A named task that is not a standing task, such as one as it was before a recorded change or as a stated change would leave it, has no task operation to be compared with. Its composition is read against the record or the statement of the change, and no preservation is claimed for it |
| The provider's owner accepts offering the own-terms operations, the caller's owner accepts holding the tasks, and withdrawing a task operation from a published interface is authorised | Authority | Name both owners and record each decision. Where a task operation is published and is to stop being offered, the provider's owner decides, and the [requirement change record](#requirement-change) is completed first |

**Contraindications and alternatives.**

- **A named task that fails a condition.** The route asks its own-terms,
  reach and one-step conditions of every named task, a task as it was just
  before a recorded change included. Where one named task fails one of
  them, the route does not hold, and no task is moved, those that pass
  included: every task operation is left as it is, which is the baseline,
  whichever contraindication below names the failure. This entry gives no
  rule for applying the move to some of the named tasks and not the others;
  see Check and recovery.
- **Calls that another party can act between.** If another party, as the
  route defines one, another run of the caller included, can observe or
  change any of the provider's state at any time between the calls of a
  composition, and the provider offers no means of running them as one
  step, the one-step condition fails. Leave every task operation in the
  provider. The near miss is this case.
- **More than one caller.** If two or more callers call the operation, the
  rule it holds is not one caller's, and after the move each caller would
  repeat the composition. Leave the operation with the provider, which is
  then the one holder of a rule several callers share. Such an operation is
  not a task operation, so the task it performs is no named task, and it
  does not stop the move for the provider's task operations. Where a user also
  needs the own-terms operations without a task's rule, [build on the simpler
  mechanism](entry-build-on-the-simpler-mechanism.md) where that entry's
  predicate holds: it offers both levels and withdraws nothing.
- **A provider that keeps offering the tasks.** Building on the simpler
  mechanism can also hold where each task operation has one caller: its
  predicate does not ask how many callers the more powerful function has,
  and asks for some user of the simpler function alone. The two entries then
  overlap, and they differ in what they leave. That entry leaves the task
  operations offered as before, as a level built on the own-terms
  operations, and every existing call unchanged. This entry leaves each task
  in its caller. Choose by the obligations the owners accept: the powerful
  level's owner keeping each task operation offered, or the caller's owner
  taking its own tasks.
- **Exchanges that cost.** If the caller reaches the provider across a
  network and the exchanges a composition adds matter against its bound, the
  reach precondition fails. Leave every task operation. That is the cost
  [coarsening a chatty interface](entry-coarsen-a-chatty-interface.md)
  removes, and a composition that several callers have come to repeat is its
  case as well (see the recovery).
- **A composition that needs the representation.** If a task can be written
  in the caller only by reading or writing the provider's representation,
  it is not a composition of own-terms operations. Leave every task
  operation with the provider. A task that computes from the provider's representation, once
  written in the caller, is the entanglement that [placing a responsibility
  with the data it
  uses](entry-place-a-responsibility-with-the-data-it-uses.md) removes, and
  this move goes the other way. Do not add an accessor for each field so
  that the caller can compose: that is the near miss of [hiding a changeable
  decision](entry-hide-a-changeable-decision.md).
- **A rule the provider must ask for.** If the rule is needed at a point
  inside one of the provider's operations, so that the provider would have to
  ask for it while it works, the caller cannot supply it by composing calls.
  [Separate the policy from the
  mechanism](entry-separate-policy-from-mechanism.md) where that entry's
  predicate holds, including its consultation-bound and arbitration
  conditions.
- **A provider that also changes for reasons of its own.** Where the
  provider's history or stated scenarios show a second reason for change,
  independent of the caller's tasks, [splitting by reason for
  change](entry-split-by-reason-for-change.md) can hold with the provider as
  its unit, and the two entries overlap. They differ in where the tasks go.
  The split leaves them in a part under an owner of its own, behind the
  unit's existing interface where consumers need it. This entry puts each
  task in its one caller and makes no new unit. Choose by the obligations the
  owners accept: the caller's owner taking its tasks, or a new part's owner
  holding them.
- **A cycle.** If a task operation puts the provider and the caller on a
  dependency cycle, as where it takes a type the caller defines, [moving a
  responsibility to break a
  cycle](entry-move-responsibility-to-break-a-cycle.md) applies as well where
  its own predicate holds, its owner rule included. The two are then one
  move, and that entry adds the acyclicity check.
- **One operation that takes a task selector.** Merging the task operations
  behind a parameter whose values name the caller's tasks is not this move.
  The provider still holds every task's rule, a new task is a new value, and
  the merged operation is not an own-terms operation. That shape is the
  entanglement of [splitting an operation on its dispatch
  flag](entry-split-an-operation-on-its-dispatch-flag.md).
- **Operations too general for the tasks.** Ousterhout limits his own rule:
  "Reducing the number of methods makes sense only as long as the API for
  each individual method stays simple", and "don’t get carried away and build
  something so general-purpose that it is difficult to use for your current
  needs." (via the register, CF-06). If the own-terms operations that would
  serve the tasks have contracts that cannot be stated simply, or the
  caller's owner judges the written compositions harder to hold than the
  task operations, leave the task operations, or look for own-terms
  operations closer to the tasks and test the predicate again. This entry
  sets no measure for either judgement; record the grounds.
- **No named change.** If no change to the caller's tasks is recorded or
  stated, leave the task operation. Where the cost is that the caller's owner
  reads its body to learn exactly what it does, the operation can stay and
  its contract can state the rule: [state its pre- and
  postconditions](entry-state-pre-and-postconditions.md) where that entry's
  predicate holds.
- **Nothing left in the provider.** If the provider holds nothing but that
  caller's tasks, no own-terms operation remains to offer. Regroup: [merge
  the units](entry-merge-units-that-change-together.md) where that entry's
  predicate holds.

**Near miss.** An invented warehouse system has a stock ledger and a
checkout. The ledger offers `reserve_order(order)`, which only the checkout
calls: for each line it checks the free quantity of the item and reserves it,
and if any line cannot be met it reserves nothing. When the checkout began to
split shipments, the ledger gained `reserve_what_is_free(order)`. It looks
like the entanglement: task operations with one caller, a recorded change to
the caller's task that added a provider operation, and own-terms operations,
`free(item)` and `reserve(item, quantity)`, from which the checkout could
compose both tasks, with two calls for each line, inside one process. But the
returns desk and the goods-in desk also reserve and release stock, through
other operations of the ledger, and the checkout runs for several orders at
once. Between one run's `free` and its `reserve`, another party, a desk or
another run of the checkout, can take the same item, and partway
through an order's lines the others can see stock reserved for an order that
will be refused. The distinguishing fact is the one-step condition: another
party can act between the calls, and the ledger offers no means of running
them as one step. Leave both operations in the ledger. What the two tasks
choose differently, whether a short line refuses the order or is skipped, is
decided against stock that others are changing, so as the ledger stands it
does not leave the ledger. Were the ledger to offer a means of one step, such as a transaction
over its operations that keeps every other party from observing or changing
the ledger's state until it ends, the condition would be tested again with
the composition inside it.

**Forces.** A change to the caller's tasks that the own-terms operations
serve is made in the caller alone, and the own-terms operations fix nothing
that the named tasks choose differently. A change to a choice that those
tasks all make alike, and an own-terms operation fixes, is still made in the
provider, whoever's choice it is. The costs are
the caller's: it sequences the calls of a composition and handles a call that
fails. They are also the provider's: an own-terms operation accepts inputs
that no task passed, and the provider guards its invariants for all of them.
A task that was one call can become several, and between them the provider's
state is open to another party unless none can act or the composition uses
a means of one step. Generality has a price in efficiency, in Rechtin's heuristic
"Efficiency is inversely proportional to universality." (via the register,
CF-06), and in use: Ousterhout's red flag is "If you have to write a lot of
additional code to use a class for your current purpose, that’s a red flag
that the interface doesn’t provide the right functionality." (via the
register, CF-06).

## Application

1. The designer lists the provider's task operations, each with its call
   sites and the task it performs, and names the change or scenario that
   shows the cost, or stops. The designer then lists the named tasks: each
   task so listed, which is a standing task, and each task the change adds
   or alters, as the change left it or would leave it and, where altered, as
   it was just before the change.
2. For each named task the
   designer writes the composition and collects the own-terms operations the
   compositions need. Ousterhout's questions apply here: "What is the
   simplest interface that will cover all my current needs?" and "Is this API
   easy to use for my current needs?" (via the register, CF-06).
3. The designer states each own-terms operation's contract over the
   provider's abstract state, and checks each state between the calls of a
   composition against the provider's invariants and against every other
   party, as the route defines one, that can act on the provider's state
   meanwhile. If the composition of
   any named task fails that check, the route does not hold and the
   application stops here: no task is moved, and no step below is taken for
   the tasks that pass. A means of running the calls as one step, which the
   provider's owner can add, is enabling work, and the check is then made
   again. The application stops in the same way at step 2, where a named
   task cannot be written as a composition of own-terms operations, or the
   caller cannot make or reach it as the reach precondition asks. The
   designer also reads each
   own-terms operation's contract for anything it fixes that is a choice of
   the caller's, made alike by all the named tasks, and not a rule of the
   provider's own, and records each one found, with the grounds. This is a
   judgement, and nothing here tests it. Such a choice can be made an
   argument, which every composition then passes. Left fixed, it stays in
   the provider.
4. The provider's owner adds the own-terms operations beside the task
   operations. The composition of each standing task is compared with its
   task operation on the same inputs, including a failure at each call.
5. The caller's owner writes the composition of each standing task once in
   the caller, and the caller's call sites move to it one task at a time.
   The compositions of the other named tasks are written to find what
   differs and to replay the change. They are not put in the caller by this
   step.
6. A task operation that was never published, and whose one caller has
   moved, is removed with its last call. A published task operation stays
   offered, implemented inside the provider over the own-terms operations,
   until the requirement record below allows its withdrawal. The provider's
   owner compares the kept operation, so implemented, with the operation as
   it was offered before the move, as Check and recovery says.
7. The designer replays the named change, from the compositions of the
   tasks as they were just before it to those of the tasks as it left them
   or would leave them, and records where it lands. A stated change is then
   made as replayed: the caller's owner puts in the caller the composition
   of each task as the change leaves it, in place of the composition of the
   task as it was just before where the change alters one. A composition so
   put runs as a standing task's does, and the third falsifier reaches it.

**Transition (conditional field).** A task operation is published. The
inventory shows one caller, but a published operation can have consumers
that the inventory does not show. The own-terms operations are added beside
the task operation, and the named caller moves to its compositions. The task
operation stays offered for everyone else, implemented inside the provider
over the own-terms operations, and the provider holds that task's rule for
as long as the operation is offered. The supported stopping states are two.
In the first, the task operation stays offered beside the own-terms
operations: a later change to the named caller's tasks that the own-terms
operations serve is made in the caller, and a change to the kept operation's
rule is still made in the provider. In the second, the task operation is withdrawn when its owner decides to stop
offering it, which is the requirement branch below; that no known consumer
needs it supplies no such decision. A consumer that surfaces
during the transition is a second caller of the kept operation, which keeps
its promise to it. The temporary owner of the migration is the provider's
owner.

<a id="requirement-change"></a>
**Requirement change (conditional field).** Mandatory when the move stops
the provider offering a published task operation. It is mandatory even when
the named caller is its only known consumer or none is known, since the
promise was published whoever currently uses it. Where the task operation
stays offered, or where it was never published and its one caller is inside
the change, record that finding instead and leave the rest empty. Keep the
record with the campaign's requirement record, apart from the decomposition
work, so that withdrawing an operation does not pass for a simplification.

- **Current promise:** the task operation, with its result and its failures.
- **Proposed revision:** the own-terms operations, with the task operation
  named as dropped.
- **Classification:** whether the dropped operation is a required user
  outcome, an external compatibility constraint, an incidental choice or a
  proposed revision, and the evidence. Any still-published promise needs its
  contract owner's decision, even if labelled incidental. Only an evidenced
  never-published incidental choice, or an authorised revision, lets this
  branch proceed. An owed never-published outcome still needs its accounting
  and its owner's approval for a drop.
- **Affected consumers:** each known consumer of the task operation; or the
  finding that none but the named caller is known, which does not retract
  the promise.
- **Authorising owner:** the party who owns the published operation, and the
  recorded decision. The branch stays a proposal until that decision exists.
- **Alternatives that keep the promise:** keep the task operation offered,
  implemented over the own-terms operations; or leave the design as it is.
  Register these as alternatives before the revision is chosen.

## Result

**Contracts.** The provider offers own-terms operations, as the route
defines them: what the named tasks choose differently is supplied by the
caller. A choice of the caller's that those tasks all make alike may be
fixed by an own-terms operation, and is then the provider's to hold and to
change. The caller holds each of
its tasks as a composition of those operations. Where a task operation is
kept, it keeps its promise and is implemented over the own-terms operations.
The named change, replayed over the compositions, is made in the caller.

**Preserved obligations.** Preserve what each standing task gives the caller,
including its failures; the provider's invariants; and each task operation's
promise while it is offered. An operation the provider stops offering is not
preserved; it is dropped, as below.

| Obligation | Disposition and discharger | Check |
|---|---|---|
| Hold and apply what the named tasks choose differently | Moved from the provider to the caller, for each task the caller composes. Where that task's operation also stays offered, the provider retains the choice in it for the operation's consumers, so the caller's holding is a second one beside it and the provider is not relieved of the choice | The named change replayed: it changes the caller, and adds or changes no provider operation. For a kept operation, the check of the offering row below |
| Hold and apply a choice of the caller's that the named tasks all make alike | Retained by the provider where an own-terms operation fixes it. Moved to the caller, which supplies it, where the designer makes it an argument | None where it is retained: the named change does not reach it, and step 3's record states the designer's judgement without testing it. Where it is made an argument, the preservation comparison of each standing task's composition with its task operation |
| Act on the provider's state and guard its invariants | Retained by the provider, and extended to every input the own-terms operations accept, including inputs no task passed | Each own-terms operation checked against its contract over its whole accepted input |
| Sequence the calls of a composition and handle a call that fails | Introduced for the caller, for a composition of more than one call | Each composition run with each of its calls failing |
| Keep every other party, as the route defines one, from observing or changing any of the provider's state at any time between the calls of a run of a composition, where one can | Owed for each composition of more than one call, by the route's one-step condition. The provider supplies the means of running the calls as one step, and the caller says which calls run together by using that means. How much of the duty is new turns on a fact of each task operation that no condition of this entry asks for: what the operation, while it ran the steps that the calls now run, kept every other party from observing or changing, another party being read for a run of the operation as the route reads it for a run of a composition. An operation that is called once need not have kept any party from anything. The designer records the fact, with the ground. Where the operation kept every other party from observing or changing any of the provider's state between those steps, the provider's part is retained, a means that it adds as enabling work being new work for the same duty, and the caller's part is moved from the provider. Where it kept them from less than that, as an operation did that locked only the state it touched, or that let other parties read the provider while it ran, the duty is wider than the one the provider discharged: the provider's part is retained for what the operation kept them from and introduced for the rest, and the caller's part is moved. Where it kept them from nothing, or where a named task has no task operation, both parts are introduced. A composition of one call has no calls to run together, and this row owes nothing for it: this entry does not claim that an own-terms operation keeps any party from the provider's state while it runs, or that a task operation did. A task operation that stays offered is not a composition: what it promised other parties while it ran is part of its promise, retained by the provider under the offering row. Not owed where no other party can act | For each composition of more than one call that the application puts in the caller, a standing task's at step 5 or that of a task as a stated change leaves it at step 7, runs in which another party tries to observe or change the provider's state between its calls: the third falsifier says what fails, and it does not turn on what a task operation did or on whether the task had one. For a named task whose composition is never put in the caller, the route's one-step condition, read on paper |
| Keep each own-terms operation's contract stable for the caller | Introduced for the provider's owner | The caller's compositions built and checked against those contracts on each change to them |
| Offer each task operation | Assessed per operation. While offered, retained by the provider. An operation the owner stops offering is dropped at the change that stops offering it, on the owner's recorded authorisation, with no preservation credit, whether or not a known consumer remains. Where the operation was never published and its one caller is inside the change, it is removed with its last call | Whether the operation was published, and the consumer inventory for who is affected; the requirement record for each dropped operation, dated no later than the change that drops it; and, for an operation that stays offered, the comparison of it as step 6 implements it with the operation offered before the move: the fourth falsifier says what fails |

**Costs and failure modes.** A composition the caller must sequence and
recover; inputs the provider must now guard that no task passed; a task that
was one call and is now several; a means of one step that keeps every other
party, other runs of the caller and the provider's own activity among them,
from observing or changing any of the provider's state between a
composition's calls; calls that add exchanges;
own-terms operations so general that the current tasks are hard to write; a merged operation that
takes a task selector and so moves nothing; two holders of a task's choice
while a task operation is still offered, the composition and the kept
operation, which agree when the caller moves and are not required to agree
after a later change to the caller's task; and, on withdrawal, consumers that
relied on the task operation.

## Check and recovery

Check **preservation** by comparing the composition of each standing task
with its task operation
on the same inputs, including a failure at each call, and, where another
party can act on the provider's state, runs in which it does. In each
comparison the task operation is the one the provider offered before the
move, and not a kept operation as step 6 implements it. A named task
that is not a standing task has no such comparison. A task operation that
stays offered is itself compared: the operation as step 6 implements it,
with the same operation as the provider offered it before the move, on the
same inputs, including its failures, and, where another party can act on
the provider's state while it runs, in runs in which that party does. What
the earlier operation let another party observe or change while it ran is
read from its contract and its implementation as they stood, and the runs
show what the kept operation lets it. For a run of an operation, another
party is read as the route reads it for a run of a composition: anything
other than that run. These are proposed checks, not results.

Check **improvement** by replaying the named change: is it made in the
caller, with no provider operation added or changed? The falsifiers are
four. The first is a replayed named change that still adds or changes a
provider operation, which shows that an operation offered as own-terms
fixes something the named tasks choose differently, or that the task needs
something the provider does not offer. The second is a standing task's
composition whose result or failure differs from its
task operation's on some input. The third is a run of a composition that
the application has put in the caller, a standing task's at step 5 or that
of a task as a stated change leaves it at step 7, during which another
party, at some time between that run's calls, observes or changes any of
the provider's state. The route's one-step condition is then false of that
composition, whatever outcome follows: it does not turn on what a task
operation did, or on whether the task had one. A named task whose
composition the application never puts in the caller has no run of it: the
route's one-step condition, read on paper, is the test of it. The fourth is a kept task operation, as step 6 implements it, whose
result or failure differs on some input from that of the operation
offered before the move, or which lets another party observe or change,
while it runs, a state that the earlier operation did not let it observe
or change. A composition that needs many calls is a
cost and Ousterhout's red flag, not a falsifier. A task operation kept for
consumers outside the change is a supported stopping state, not a falsifier.

**Uncovered, and recorded.** The check replays the named change and no
other. Whether the own-terms operations serve a task that nobody has named
is not claimed and not tested. A choice of the caller's that every named
task makes alike can stay fixed in an own-terms operation: the route's
definition admits it, the replay does not reach it and no falsifier fires on
it. Nothing here tests whether something an operation fixes is such a choice
or a rule of the provider's own. Step 3 records the designer's judgement and
is not a check of it. Where the choice is the caller's, the provider still
holds it after the move, and a later change to it is a change to the
provider's operation and its contract, which can then take it as an
argument. The route is tested for the named tasks together. Where one of
them fails a condition, no task is moved, though each of the others might
be composed. Applying the move to some of a provider's task operations and
not the others would need the named tasks, and with them the own-terms
definition, stated for a chosen set of operations, and this entry does not
state them so. That case is refused, not tested. The one-step condition is a
condition of exclusion, and not of effect. A means under which another
party can still observe or change some of the provider's state between the
calls, such as a lock on part of that state or a transaction during which
other parties read the provider or their changes take effect, is not a
means of one step as the route defines it, and a run of a composition in
the caller during which the party does so meets the third falsifier, though
the composition might give every party what one step would. This entry
gives no test of when such an interleaving is harmless, so that case too
is refused, and whether it would do harm is not tested. Another party is
read by run and not by unit. A second run of the caller that can fall
between the calls of the first, and the provider's own activity between
them, are other parties as another unit is: with no means that keeps them
out the route refuses the case, and a lock under which another run of the
caller can enter is not such a means, whether or not any of these would do
harm. A composition that step 7 puts in the caller, of a
task as a stated change leaves it, has no task operation to be compared
with. The second falsifier does not reach it and no preservation is claimed
for it: what it gives the caller is read against the statement of the
change, and nothing here tests that reading. The third falsifier reaches
it. No condition of the route
asks what a task operation kept other parties from while it ran, or what an
own-terms operation keeps them from, and a composition of one call passes
the one-step condition whatever its operation does inside. Where that operation lets another
party observe or change a state that the task operation did not, the
one-step condition does not refuse it, and the third falsifier is silent,
since it reaches only what happens between calls. Where the difference
reaches the caller, so that the composition's result or failure differs
from the task operation's, the sixth precondition's comparison and the
second falsifier catch it, in a run in which the other party acts. Where
only the other party sees the difference, no condition refuses it and no
falsifier fires. A task operation that stays offered is another matter:
the fourth falsifier compares it with what it was. No narrower or
independent check of either unit is claimed.

**Inverse/recovery.** A kept task operation that fails its comparison is
repaired in the provider: its owner corrects the implementation over the
own-terms operations, and until the comparison passes the operation keeps
the implementation it had before the move. The caller's compositions are
not changed by that repair. Before a task operation is withdrawn, the
caller moves back to it and nothing else changes. A task as a stated change
leaves it, which step 7 put in the caller, was never an operation of the
provider, so there is none for it to move back to: where the caller moves
back, it is to the operations of the standing tasks, the stated change is
unmade in the caller, and whether it is then made in the provider is the
owners' decision. A caller that moves back
for one task and not the others is in the part application that this entry
names as uncovered, and no result of this entry is claimed for it. After
withdrawal, putting a task back adds an operation to the provider; restoring a published one is a contract
change for its owner to decide, and a failed check does not by itself
authorise it. Where callers have come to repeat a
composition, or its exchanges have come to cost, that is [coarsening a
chatty interface](entry-coarsen-a-chatty-interface.md) where that entry's
whole predicate holds, and it keeps the own-terms operations beside the
coarse one. Where that predicate is not shown to hold, putting the task back
reverses this move's structure only, and is a named unlinked inverse.

<a id="relations"></a>
## Relations

Targets without admitted entries are deliberately named, unlinked
alternatives.

| Type | Target | Condition and reason |
|---|---|---|
| `alternative-to` | Baseline: leave as is | No change to the caller's tasks is recorded or stated; the provider has no task operation, each operation in question having more than one caller; a composition would need the provider's representation, or exchanges that break the caller's bound; or another party can act between the calls and the provider offers no means of running them as one step |
| `alternative-to` regroup | [Join the caller and the provider: merge units that change together](entry-merge-units-that-change-together.md) | The provider holds nothing but that caller's tasks, or the two change together for most changes, and that entry's predicate holds: merge them, so that no interface between them has to be general |
| `alternative-to` | [Build on the simpler mechanism](entry-build-on-the-simpler-mechanism.md) | The task operations are to stay offered by the provider, a user needs the own-terms operations without a task's rule, and that entry's predicate holds, including its buildable-on-the-interface and performance conditions |
| `alternative-to` | [Split by reason for change](entry-split-by-reason-for-change.md) | The provider is also shown to change for a reason of its own, that entry's whole predicate holds with the provider as its unit, and the tasks are to sit in a part under an owner of its own, not in the caller |
| `alternative-to` | [Separate policy from mechanism](entry-separate-policy-from-mechanism.md) | The task's rule is needed at a point inside one of the provider's operations, which the caller cannot reach by composing calls, and that entry's predicate holds, including its consultation-bound and arbitration conditions |
| `alternative-to` | [State pre- and postconditions](entry-state-pre-and-postconditions.md) | No change to the caller's tasks is recorded or stated, the cost is that the caller's owner reads a task operation's body to learn what it does, and that entry's predicate holds: the operation stays, and its contract states the rule |
| `composes-with` | [Move a responsibility to break a cycle](entry-move-responsibility-to-break-a-cycle.md) | A task operation puts the provider and the caller on a dependency cycle, as where it takes a type the caller defines, and that entry's own predicate holds, its owner rule included: the two are one move, and that entry adds the acyclicity check |
| `inverse-of` | [Coarsen a chatty interface](entry-coarsen-a-chatty-interface.md) | That entry's whole predicate holds for a composition, including its decided-in-advance, cause-of-exchanges and cost conditions: callers have come to repeat the composition, or its exchanges have come to cost |
| `inverse-of` | Put the task back into the provider as an operation of its own (named unlinked alternative) | The composition cost the caller more than the named change saved, and coarsening's predicate is not shown to hold; the reversal is structural only |

## Evidence

**Origin.** Adapted from the catalogue-forces register's CF-06, the form the
register calls an interface shaped by one caller's operations, made general
so that the caller-specific knowledge moves out of the unit. The routing
predicate, preconditions, near miss, cases, application steps, transition,
obligations and field structure are our synthesis. They are not quotations
or claims that the cited author endorsed this entry. No source code, diagram
or long passage is reproduced.

| Claim | Support and limits |
|---|---|
| A unit's interface should be more general than the needs it currently serves, and specialised code is kept apart from general-purpose code | Ousterhout: "the module’s functionality should reflect your current needs, but its interface should not. Instead, the interface should be general enough to support multiple uses." and "specialized code should be cleanly separated from general-purpose code." (chapter 6 in the author's open extract; full access to the extract, by OCR; the book not read). Via the catalogue-forces register, CF-06 (A: the author's argument and classroom experience). Supports the mechanism and the Contracts. As quoted, the criterion asks for no recorded change and names no caller; the conditions here are narrower than it. The Contracts are also weaker than it: they admit an operation that fixes a choice of the caller's |
| A method designed for one use is the sign | Ousterhout: "If a method is designed for one particular use, such as the backspace method, that is a red flag that it may be too special-purpose.", with the question "In how many situations will this method be used?" (the same extract). Via the register, CF-06 (A). Supports the signals and the one-caller precondition. By the register's account the example is a text class whose interface carries the user interface's operations. The register gives no more of the example, and this entry does not describe it further |
| Several special-purpose methods are replaced by a general-purpose one | Ousterhout: "See if you can replace several special-purpose methods with a single general-purpose method." (the same extract). Via the register, CF-06 (A). Supports the third signal and Application step 2. The sentence names no condition and does not say who then holds what the special-purpose methods knew; that the caller holds it is the register's reading of the example. This entry adopts that reading for what the named tasks choose differently, and claims nothing for a choice they all make alike |
| Generality is limited by the simplicity of each operation and the ease of the current use | Ousterhout: "Reducing the number of methods makes sense only as long as the API for each individual method stays simple"; "don’t get carried away and build something so general-purpose that it is difficult to use for your current needs."; the red flag "If you have to write a lot of additional code to use a class for your current purpose, that’s a red flag that the interface doesn’t provide the right functionality."; and the questions "What is the simplest interface that will cover all my current needs?" and "Is this API easy to use for my current needs?" (the same extract). Via the register, CF-06 (A). Supports the too-general contraindication, the Forces and Application step 2. No source gives a measure of simple or of easy, and this entry gives none |
| Generality costs efficiency | Rechtin: "Efficiency is inversely proportional to universality." (the 1997 paper; full access). Via the register, CF-06 (A: a heuristic, with no case). Supports the Forces in general form. It is cited in this entry and no other |
| A unit can hold special-purpose code for one mechanism beside general-purpose code for another | Ousterhout: "it may make sense to combine special-purpose code for one mechanism with general-purpose code for another." (the same extract). Via the register, CF-06 (A), which reads the rule as concerning one mechanism at a time. By our reading it is consistent with a caller that holds its own tasks over the provider's mechanism, and no more: the sentence names no caller |
| The author's report of effect | Ousterhout's classroom experience, that "general-purpose classes were almost always better than special-purpose alternatives" (the same extract). Via the register, CF-06 (A). It is one teacher's judgement of student designs, with no measure stated in the record. It supports no claim of effect here |
| The direction is already named in the catalogue, with other drivers | [Placing a responsibility with the data it uses](entry-place-a-responsibility-with-the-data-it-uses.md) names moving a responsibility out of the owner, to a client of its operations, as its unlinked inverse, on HaRe's account of representation independence. [Coarsening a chatty interface](entry-coarsen-a-chatty-interface.md) names splitting a coarse operation back into its steps as its unlinked inverse. [Splitting an operation on its dispatch flag](entry-split-an-operation-on-its-dispatch-flag.md) names parameterising operations by the value they differ in as an unlinked inverse. This is a reconciliation with names the catalogue holds, not support for a field: CF-06's record points to none of those sources, and none is quoted here. Those rows stay unlinked, because each states a wider condition than this entry's predicate |
| The same example read as a detail its client needs | [Hiding a changeable decision](entry-hide-a-changeable-decision.md) records Ousterhout's reading of the example as a false abstraction, through the register's CF-04, and names no alternative for a detail that a client needs as a result. Where this entry's predicate holds for such an operation, this entry is that alternative. Nothing from CF-04's record is quoted here, since CF-06's record does not point to it |
| The one-caller, named-change, own-terms, reach and one-step conditions; that what moves is what the named tasks choose differently, and the record of a caller's choice that they all make alike; the Boundary effect and its regroup; the routing answer; the overlaps with building on the simpler mechanism and with splitting by reason, and what chooses; the ledger near miss; the requirement trigger on publication; and the obligations | New synthesis. The requirement branch applies the pattern settled by `seed-contract-weakening-k142`, as in [splitting an operation on its dispatch flag](entry-split-an-operation-on-its-dispatch-flag.md) |
| This catalogue form improves selection or transfer | Hypothesis only; no application or comparative result for this entry |

**Recorded disagreement, not resolved.** Ousterhout asks for a general
interface from the current needs alone: the functionality reflects them and
the interface does not. This entry asks for a named change, as [splitting
by reason for change](entry-split-by-reason-for-change.md) asks for a
divergence that is observed or stated, not forecast, and as [hiding a
changeable decision](entry-hide-a-changeable-decision.md) records for
protection against a change nobody expects. Where a task operation has one
caller and
no change to its tasks is recorded or stated, Ousterhout's criterion says
generalise and this entry says leave it. The record gives his classroom
experience and no case that tells the two positions apart.

**Distinctions.** [Build on the simpler
mechanism](entry-build-on-the-simpler-mechanism.md) asks for a user that
needs the simpler function without the more powerful one's decisions, and
keeps the powerful function offered with the same contract. This entry asks
for neither: its task operations have one caller, which needs each task, and
each task that the caller composes is written in the caller. Where both predicates hold the two overlap,
and the contraindications say what chooses. [Split by reason for
change](entry-split-by-reason-for-change.md) asks for a unit shown to change
for two or more reasons. One named change to one caller's tasks shows one
reason, so that predicate need not hold where this one does. [Separate
policy from mechanism](entry-separate-policy-from-mechanism.md) asks that
the mechanism consult a policy each time a choice is due. Here the caller
calls the provider, and the provider asks for nothing. [Coarsen a chatty
interface](entry-coarsen-a-chatty-interface.md) moves a series of calls into
the supplier where the exchanges cost, in round trips or in sequencing
repeated across callers. This entry moves a task out to one caller within
its bounds, and that cost is the fact that tells them apart. [Place a
responsibility with the data it
uses](entry-place-a-responsibility-with-the-data-it-uses.md) asks that the
responsibility read or write the owner's representation. A composition uses
only operations the provider offers in its own terms, which that entry's
first precondition names as its inverse's case. [Hide a changeable
decision](entry-hide-a-changeable-decision.md) gathers a decision that
several units encode under one owner. Here one unit, the provider, holds a
task's rule, so with the provider as the owner there is nothing to gather,
and that entry's evidence reads Ousterhout's example as failing its
specification precondition. With the caller as the owner, its clauses speak
of the operations clients need from the owner, and here the provider needs
none of the caller. That entry does not say whether a holder that stops
needing a decision is a client, so its predicate is not shown to hold or to
fail, and no exclusion is claimed. [Split an operation on
its dispatch flag](entry-split-an-operation-on-its-dispatch-flag.md) removes
a parameter that selects a behaviour. An own-terms operation's parameters
are values its body computes with, which that entry's first precondition
excludes. Where task operations differ only in such a value, the change
inside the provider is that entry's unlinked parameterising inverse, and
this entry adds who holds the value afterwards: the caller. [Give each
client group its own
interface](entry-give-each-client-group-its-own-interface.md) narrows the
declarations each client is built against and leaves every operation as it
is. This entry changes the operations. Neither predicate denies the other.
That entry's contraindication against an interface for each client warns
against making one. By our reading a task operation is the same dependence
of a provider on one client, already present at the scale of one operation;
that entry answers it by grouping clients by kind of use, and this one by
restating the operation. An
interface stated in a caller's terms and owned beside that caller is the
abstraction of [inverting a dependency](entry-invert-a-dependency.md) and
the port of [purposeful ports](entry-purposeful-ports.md). This entry
concerns operations in a caller's terms that the provider owns, and says
nothing against an interface that the caller owns.

**Kinds considered.** The register proposed `shared-decision`, with a
`caller-obligation` secondary. This entry routes only `shared-decision`: what
the named tasks choose differently is a changeable decision that the
provider holds and the caller depends on, and the named change changes
both. The
`caller-obligation` question asks whether callers duplicate an execution or
recovery protocol. One caller that composes its own task duplicates nothing,
and what it gains is its own task, the necessary client choice that the
key's Distinguish from column names. `dependency-tangle` is not routed: off
a cycle no dependency obstructs a named boundary, and on one the cycle entry
carries the route. A reader who classifies the case under either key keeps
that rationale and reaches this entry by key.

**Recorded, not adopted.** The register's source list names three of
Ousterhout's rules: that general-purpose modules are deeper, that
general-purpose and special-purpose code are separated, and that
specialisation is pushed up or down. None gives an alias: each names a rule
wider than this move, and a key lookup would bring a reader here with a case that is [building on
the simpler mechanism](entry-build-on-the-simpler-mechanism.md)'s. The
register also lists Parnas 1979 on components that perform more than one
function, Lakos on non-primitive functionality and TRIZ's universality
principle, each without a quotation, so none supports a field here.
Ousterhout's undo example, a general mechanism, specific actions and a grouping policy, is
cited in [separating policy from
mechanism](entry-separate-policy-from-mechanism.md) and not here.

**What each source preserves.** Ousterhout's criterion judges an interface
and states nothing that a change must preserve, and the register leaves the
invariant, the transition and the inverse empty, noting that the source is
about new code. This entry's preservation conditions, what each standing
task gives the caller, the provider's invariants and a kept operation's promise, are
its own.

**Mining provenance.** Exact material used: the catalogue-forces register
`docs/research/catalogue-forces-a.md`, CF-06, §1 (access and licences), §2
(the note on the extract's OCR), §5.3 (the accounting rows for Ousterhout,
Parnas 1979, Rechtin & Maier and Lakos) and §8.1. Access was full for
chapter 6 in the author's extract, read by OCR of an image file, and for
Rechtin's 1997 paper; the book was not read. The quotations are the
register's, which it checked against its saved source texts. Both sources
are summarise-only, and nothing here adapts their wording. The register
leaves the transition, the invariant and the inverse empty.

**Lifecycle/trial rationale.** Active after mining admission. Untested,
because no actual application of this entry has been recorded. Known uses of
this exact entry: none.

**Admission record.** Author and admitter: the commissioned admission
session `forces-general-mechanism-k272`, acting under the repository owner's
commission for the catalogue's admission leaves (`catalogue-breadth-k20`).
Independence: **self-admitted** — author and admitter are one session, so
admission supplies no independent support. Rationale: the full entry was
read against the entry form. `shared-decision` answers `either`, because
after the move the named caller consults no party for what the named tasks
choose differently, and a kept task operation is reached as it was before,
so the move
neither needs a runtime owner nor is excluded without one; the answer does
not tell the move from building on the simpler mechanism or splitting by
reason, and the contraindications state what chooses. The Boundary effect
separates what the named tasks choose differently from the provider, for
the named caller's compositions, so
the regroup is nominated: join the caller and the provider. The `transition` field is
triggered by a published task operation, and `requirement` by its
withdrawal, on publication and not on the consumer inventory. No
`checkability` field is declared, because no narrower or independent check
is claimed. The ledger near miss fails the one-step (preservation) condition
and no other clause of the predicate; the heating contrast fails the
named-change (quality) condition. Revision 2 was admitted by
`forces-general-mechanism-k303`, also self-admitted. The whole entry was
read again against the entry form, and the near miss against every clause.
The route's answer, the first column of the preconditions and the falsifiers
are revision 1's, and the route gains a name for the tasks it already
quantified over. The evidence register holds the record, with what the
session's one reviewer raised against text this revision does not change.
Revision 3 was admitted by `general-mechanism-revision-2-k305`, also
self-admitted. The whole entry was read again against the entry form, and
the near miss against every clause. The route's answer, the signals, the
first and third falsifiers and the Relations are revision 2's. The route's
definition of the named tasks and the first column of the third and sixth
preconditions changed, the second falsifier is scoped to a standing task's
composition, and the evidence register holds the record and the cases worked
for them. Revision 4 was admitted by `general-mechanism-revision-3-k307`,
also self-admitted. The whole entry was read again against the entry form,
and the near miss against every clause. The route, its answer, the signals,
the first column of the preconditions, the first and second falsifiers and
the Relations are revision 3's. A named task that fails a condition now
stops the application for every task, the one-step obligation no longer
says that a task operation or an own-terms operation runs as one step, the
one-step contraindication no longer says that the move changes a task's
outcomes, and the third falsifier names a standing task's composition; the
evidence register holds the record, the cases worked for them and what the
session's one reviewer raised. Revision 5 was admitted by
`general-mechanism-revision-4-k309`, also self-admitted. The whole entry
was read again against the entry form, and the near miss against every
clause. The route, its answer, the signals, the first column of the
preconditions and the first and second falsifiers are revision 4's. The
third falsifier no longer refers to the task operation: it is met where
another party acts between the calls of a standing task's composition. A
fourth falsifier and a comparison are added for a task operation that
stays offered, and the baseline relation no longer calls an operation with
more than one caller a task operation; the evidence register holds the
record and the cases worked for them. No in-session reviewer read this
revision. Revision 6 was admitted by `general-mechanism-revision-5-k311`,
also self-admitted. The whole entry was read again against the entry form,
and the near miss against every clause. The route's answer, the signals and
the first, second and fourth falsifiers are revision 5's. The route and the
first column of the fifth precondition now say what a means of one step
is: one that keeps every other party from observing or changing any of
the provider's state at any time between the calls. The third falsifier is that condition
in the route's words; the evidence register holds the record, the cases
worked for them and what the session's one reviewer raised. Revision 7 was
admitted by `general-mechanism-one-step-scope-k312`, also self-admitted.
The whole entry was read again against the entry form, and the near miss
against every clause. The route's answer, the signals, the first column of
the other preconditions, the Relations and the first, second and fourth
falsifiers are revision 6's. The route and the first column of the fifth
precondition now say that the calls are those of one run of a composition,
and that another party is anything other than that run which can observe or
change the provider's state, another run of the caller included; both
alternatives of the one-step clause now speak of any of the provider's
state at any time between the calls. The third falsifier reaches every
composition that the application puts in the caller, that of a task as a
stated change leaves it included. The one-step obligation calls the
provider's part retained only as far as a task operation kept every other
party from the provider's state; the evidence register holds the record
and the cases worked for them. No in-session reviewer read this revision.
Revision 8 was admitted by `publication-scoping-incidental-label-a-k552`,
under the repository owner's commission for the catalogue's maintenance
leaves (`catalogue-breadth-k20`), also self-admitted. The whole entry was read
again against the entry form for the publication-scoping sweep. The route, its
answer, the signals, the preconditions, the falsifiers and the Relations are
revision 7's; the requirement branch's Classification bullet and the
Transition's withdrawal stopping state changed. No in-session reviewer read
this revision.

**Revision record.** Substantive revision 8. Consumers identify this text by
its enclosing VCS commit or export digest. Revision 8, by
`publication-scoping-incidental-label-a-k552`, repairs the requirement
branch's Classification bullet under the guide's Conditional fields rule: a
still-published promise labelled incidental needs its contract owner's
decision, only an evidenced never-published incidental choice or an authorised
revision lets the branch proceed, and an owed never-published outcome still
needs its accounting and approval for a drop. Changed with it as a material
claim: the Transition's second stopping state withdrew the published task
operation "once no consumer needs it", an inventory test, and now withdraws it
when its owner decides to stop offering it, under the requirement branch; the
offering row's check names publication status beside the consumer inventory.
The publication trigger, the requirement paragraph, Affected consumers,
Application step 6 and the offering row already keyed on publication and were
read and left. The route, its answer, near miss, contrast and relations are
unchanged, and no quotation was added. Revision 7 had no recorded application,
so no exposure is carried. Revision 1, the first admitted
text, said that the move takes each task's rule from the provider to the
caller. Review `forces-general-mechanism-k302` showed that the route's
definition of an own-terms operation rules out only what the named tasks
choose differently, so an operation that fixes a choice they all make alike
passes it, and every falsifier, while the provider still holds that choice.
Revision 2 (`forces-general-mechanism-k303`) narrows the claim to match the
definition. Wherever the entry says what moves, it now says what the named
tasks choose differently: the head, the routing rationale, the Boundary
effect, the Forces, the Transition's first stopping state, the Contracts,
the obligations, the Evidence and the Kinds considered. A choice of the
caller's that those tasks all make alike stays with the provider unless the
designer makes it an argument. Step 3 records the designer's judgement of
it, the positive case shows the record, and Check and recovery names it as
uncovered. The route names the tasks it quantifies over, the named tasks,
and says that an altered task counts as it stands and as altered. Its
answer and the falsifiers are unchanged. Review
`general-mechanism-revision-2-k304` found that this left the set without a
time or a scope (F1). For a change already made, a task as it stands and as
altered are the same task, so an operation that fixes the altered value
passed the definition; and one change can add a task and alter another, or
alter several, where the route named a single task. It also found that the
Boundary effect and the routing rationale claimed separation and no
consultation for every party, though a published task operation that stays
offered leaves the provider holding that task's choice (F2). Revision 3
(`general-mechanism-revision-2-k305`) defines the named tasks as the
standing tasks, those a task operation performs as the provider stands
before the move, and every task the change adds or alters, as the change
left it or would leave it and, where altered, as it was just before. It
says for which named tasks the preservation comparison is owed, the
standing tasks, and which compositions step 5 puts in the caller, the same.
It scopes the Boundary effect and the routing rationale
to the named caller's compositions, and names a kept operation as a second
holder of its task's choice. The one-step obligation is restated as retained
by the provider, with the choice of which calls run together moved to the
caller, who uses the means (F3), and
the positive case shows the named tasks, the owners' decisions and the
provider's check over inputs no task passed, as owed (F5). The routing
answer, the signals, the first and third falsifiers and the Relations are
unchanged. The second falsifier now names a standing task's composition.
Review `general-mechanism-revision-3-k306` found that step 3 and the
one-step contraindication let a composition that fails the one-step check
stay a task operation while the application went on, though the route asks
its conditions of every named task and a named task as it was before a
recorded change has no task operation to stay (F1). It found that the one-step
obligation said that the provider ran each task as one step before the move
and runs each own-terms operation as one step after it, which no condition
establishes and one call does not show (F2), and that the third falsifier
compared every composition with a task operation (F3). Revision 4
(`general-mechanism-revision-3-k307`) stops the application where any named
task fails a condition, for every task, and names a move of some task
operations and not others as uncovered. The one-step obligation is restated
as the duty the route establishes, keeping other parties out between the
calls of a composition of more than one call, with its discharge before the
move read from each task operation and no one-step execution claimed for an
own-terms operation, which Check and recovery names as uncovered. The
third falsifier names a standing task's composition. Check preservation
says that the task operation compared is the one offered before the move,
and Inverse/recovery says that a caller that moves back for one task alone
is in the uncovered part application. The route, its answer, the signals,
the first and second falsifiers and the Relations are unchanged.
Review `general-mechanism-revision-4-k308` found that a task operation kept
and implemented over the own-terms operations had no check of the promise
it keeps, since the offering row checked the inventory and the requirement
record and the preservation comparison took the earlier operation as its
reference only (F1). It found that the one-step row's check, the third
falsifier, asked for an outcome the task operation could not have given,
which a failed means does not produce where that operation allowed the
same interleaving and the duty is introduced (F2). It found that the
baseline relation called an operation with more than one caller a task
operation (F3), and that the Uncovered paragraph denied a falsifier for an
exposure within one call that changes what the caller is given (F4).
Revision 5 (`general-mechanism-revision-4-k309`) compares a kept task
operation, as step 6 implements it, with the operation offered before the
move, and adds a fourth falsifier for it. The third falsifier is the
route's one-step condition observed in a run, and no longer refers to the
task operation. The baseline relation names a provider with no task
operation. The Uncovered paragraph and the fifth precondition's evidence
limit the uncovered exposure within one call to a difference that only
another party sees. The positive case says what a published operation
would have owed. The route, its answer, the signals, the first column of
the preconditions and the first and second falsifiers are unchanged.
Review `general-mechanism-revision-5-k310` found that the route never says
what running the calls as one step is (F1). Read as an effect, a
composition that holds a lock on part of the provider's state while
another party changes another part, which a later call then reads, can
still take effect as if at one point: the route admitted it and the third
falsifier fired on it. Read as exclusion, the route did not say so, and
the falsifier's two ways of acting missed a change to state that no later
call uses, which the one-step obligation forbids. Revision 6
(`general-mechanism-revision-5-k311`) states the exclusion reading, in the
words of the first alternative and the one-step obligation: a means of one
step keeps every other party from observing or changing any of the
provider's state at any time between the calls. Revision 5's falsifier had
glossed observing as seeing what an earlier call left; revision 6 counts
any observation made between the calls. The third falsifier is a run in
which another party does either, with no narrower gloss. The fifth
precondition's evidence and the last sentence of the near miss say the
same. A means that excludes less,
such as a lock on part of the state or a transaction during which other
parties read the provider or their changes take effect, is named in Check
and recovery as refused, not tested, and the Costs name what the means
costs other parties. The route's answer, the signals, the first column of
the other preconditions, the first, second and fourth falsifiers and the
Relations are unchanged.
The reviewer of revision 6's draft found that its one-step text left three
things open, each in words that revision 6 did not write. The route did not
say who another party is: the fifth precondition's evidence set each party
against the caller, the near miss counted runs of the one caller among the
parties, and a second run of the caller's composition between the calls of
the first had no verdict. The third falsifier named a standing task's
composition and said that no other named task is put in the caller, where
step 7 makes a stated change as replayed. And the one-step obligation
called the provider's part retained wherever the task operation ran its
steps as one, though the duty had become exclusion from the whole of the
provider's state. Revision 7 (`general-mechanism-one-step-scope-k312`)
decides each. The calls are those of one run of a composition, and another
party is anything other than that run which can observe or change the
provider's state: another unit, the provider's own activity apart from
those calls, or another run of the caller. The third falsifier reaches
every composition that the application puts in the caller, a standing
task's at step 5 or that of a task as a stated change leaves it at step 7,
and Inverse/recovery says what moving back is for the second. The one-step
obligation turns on what the task operation kept every other party from
observing or changing while it ran those steps: retained where that was
any of the provider's state, retained in part and introduced for the rest
where it was less, and introduced where it was nothing or the task has no
task operation. The first alternative of the one-step clause takes the
words of the definition, any of the provider's state at any time between
the calls, as do the fifth precondition, the contraindication and the
obligation. The Forces, the Costs, the Agent premise, one sentence of the
near miss and one of the Uncovered paragraph no longer speak of a task that
was or ran as one step. Check and recovery names as refused, with harm not
tested, a second run of the caller and the provider's own activity between
the calls, and names what a composition that step 7 installs is not
compared with. The route's answer, the signals, the first column of the
other preconditions, the first, second and fourth falsifiers and the
Relations are unchanged.

**Agent premise.** Ousterhout argues from what a human developer must hold
in mind: fewer operations, each simpler, are easier to learn and to use. An
agent adds a task operation to a provider cheaply, which weakens the
change-cost premise where one agent edits both units in one change. It
still loads the provider's interface to use it, and each task operation is
more to load. It may also miss that another party, another run of the same
caller included, can act between several calls unless the composition uses
the provider's means of one step.
All three are hypotheses for the trials. Which party can act on the
provider's state between two calls is a fact of the system, and does not
change with who edits the code.

## Examples

**Invented positive case.** In the clinic system above, the book's three
operations each shift an appointment by a fixed number of days, and each has
one caller, the reception screen. The named change is the fortnight button,
which added a book operation. The named tasks are the three standing
tasks, the moves to tomorrow, to next week and by a fortnight, and the task
the change added, as the change left it, which is the standing move by a
fortnight. The change altered no task, so none is listed as it was before
it. The book's owner and the screen's owner each record a decision: the
first to offer `shift`, the second to hold the three tasks in the screen. The book's owner adds `shift(appointment,
days)`, an own-terms operation: the three tasks differ only in the number of
days, which is now an argument, and the operation moves an appointment by
that number and refuses a time at which its practitioner is already booked.
`shift`'s contract fixes the refusal, which no task chooses differently.
Reading the contract as step 3 asks, the designer judges the refusal a rule
of the book's own and not a choice of reception's, and records the ground:
the book refuses a double booking in every operation that sets a time,
whoever calls it. That is a ground for a judgement, not a test. Each task is
a composition of one call, so there is no state between calls, and the
refusal is the same one the task operations gave. The screen's three buttons
move to `shift` one at a time, each compared with its old operation on the
same appointments, including a refused one. That comparison reaches one,
seven and fourteen days and no other number. `shift` accepts numbers that no
button passes, so the book's owner also owes a check of `shift` against its
contract over every number of days it accepts, which is stated here as owed
and is not shown. The three task operations were
never published and their one caller is inside the change, so each is
removed with its last call, and the requirement record states that finding.
Had `move_to_next_week` been published, it would stay offered, implemented
as `shift` with seven days, and the book's owner would compare it, so
implemented, with the operation as it was, on the same appointments,
including a refused one.
Replayed, the fortnight button is a change to the screen alone. When
reception later asks for a move by three days, the book does not change.

**Invented contrast.** An invented home-heating controller's schedule store
offers `apply_holiday_setback()`, which only the settings screen's holiday
switch calls. It lowers every period's target by three degrees. A more general
operation, which changes every period's target by a number of degrees, could
replace it, as one call, and nothing else acts on the schedule meanwhile.
Unlike the near miss, the one-step condition holds. But the screen has had
this one task since the product shipped, no change to it is recorded, and
nobody asks for another. The named-change condition fails. Leave the
operation where it is.
