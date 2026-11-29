---
id: give-each-client-group-its-own-interface
substantive-revision: 6
title: Give each client group its own interface onto one implementation (interface segregation)
kind: enabling
entanglements: [dependency-tangle]
origin: adapted
lifecycle: active
trial: untested
admission: self-admitted
aliases: [interface segregation, interface segregation principle]
conditional: [transition, checkability]
---

# Give each client group its own interface onto one implementation

Adapted from candidate CF-41 of the catalogue-forces mining register
(`docs/research/catalogue-forces-a.md` in the Grove repository). The register
read Martin's 2000 paper *Design Principles and Design Patterns*, his
Granularity paper and his 2002 chapter on the Single Responsibility Principle
in full, from the author's archived postings. They are summarise-only, so
this entry quotes only the register's quotations and adapts no wording. The
sources supply the before-condition, the mechanics, the result and a
trade-off, and leave the inverse and the invariant empty; this entry fills
the rest as labelled synthesis. The cases below are invented. They are not
executions or results. Selection comes first: read the route, its
preconditions and the near miss before the application. The
[guide](guide.md) owns the vocabulary, questions and counter-move rules that
this entry answers to.

A provider offers all its operations through one interface, and its clients
fall into groups that each use a different part of it. Every client is built
against the whole interface, so a change to an operation that one group uses
reaches clients that never call it. Martin: "whenever a change is
made to one of the methods that ClientA calls, ClientB and ClientC may be
affected. It may be necessary to recompile and redeploy them." (via the
register, CF-41). The move gives each group an interface that declares only
the operations that group uses, and hands each client the provider through
its group's interface. The provider implements every one of them, and its
implementation does not change. Martin: "create specific interfaces for each
client and multiply inherit them into the class." (via the register, CF-41).

The move narrows the declarations a client is built against. It does not
divide the provider. One implementation still serves every group, still
changes for every group's reasons, and is still built, deployed and running
wherever any client uses it. Martin gives the move for that case: "The ISP
acknowledges that there are objects that require non-cohesive interfaces;
however it suggests that clients should not know about them as a single
class." (via the register, CF-41). Where the provider can be divided, the
contraindications say which move applies.

## Selection

**Entanglement.** An invented print shop runs one job-queue service.
Operators' consoles submit, cancel and reorder jobs. Printer controllers take
the next job and report it done or faulted. A billing export reads the jobs
completed in a period. All three are built against the queue's one interface,
and each is released separately, the controllers as firmware. One
implementation holds the queue, because a job must be taken by at most one
printer and a cancellation can race a take. When a priority parameter was
added to `submit`, the interface changed, and the controller firmware, which
never submits a job, had to be rebuilt, qualified again and released again. A
client that depends on the interface depends on every operation it declares.
Martin states the same of packages: "A dependency upon a package is a
dependency upon everything within the package." (via the register, CF-41).

### Route: dependency-tangle

**Choose when:** A named provider offers its operations through one
interface, and its clients fall into two or more named groups, a group being
the clients that use the provider for one kind of use and its operations
being every operation that any of those clients calls, at least one of which
uses a proper subset of the provider's operations; a dependency on the
declarations outside such a group obstructs a named boundary for at least
one named client of that group, because the pipeline's record shows the
client's unit depending, directly or through another unit, on a unit that
holds such a declaration, and a change to such a declaration is recorded or
stated (an operation that the group does not use added or removed, or its
signature changed, or a type changed that such an operation names and no
operation of the group names); each such group's operations can be
declared as an interface of its own, stated in the provider's terms and kept
by the
provider's owner, that names nothing only another group's operations need
and that sits, with the types it names, in units that neither hold a
declaration outside the group nor depend on a unit that holds one; each
client to be moved can be handed the provider through its group's interface
alone, with nothing built in its unit, and no unit that its unit depends
on, naming a declaration outside its group; and the move leaves the
provider's implementation as it is: it
changes which declarations each client depends on, not what the provider
does. Check [the preconditions](#conditions), especially the obstruction,
self-contained and acquisition conditions; the obstruction condition
defines a declaration outside a client's group, a client's unit and the
record, and says what this entry reads of the pipeline and what it does
not.

**Predicate origin:** adapted. **Evidence:** [Evidence](#evidence), mechanism
claim. The before-condition, a change to the methods one client calls
reaching the others, the interface for each type of client and the
implementation that stays one class are Martin's Interface Segregation
Principle, via the catalogue-forces register (CF-41). The self-contained and
acquisition conditions, the provider's owner as keeper of each group
interface, the client's unit, the pipeline's record of what that unit
depends on as the evidence of the obstruction and of the result, and a
group's operations read as every operation its clients call are our
synthesis.

**Routing answer:** either.
**Question revision:** 1.
**Routing rationale:** the `dependency-tangle` question asks whether the
obstructing dependency participates in a cycle. The obstructing dependency is
a client's dependency on declarations its group does not use, and the move
cuts it whether or not it does. Where one of those declarations names
something that
depends on the client, directly or through a chain, the dependency lies on a
cycle, and cutting it breaks each cycle that runs through it and through no
declaration the client's own group uses. Martin names the principle in his
second way of breaking a cycle, which "makes use of the DIP and ISP" (via the
register, CF-50). That sentence names it beside inversion, and the register
records no mechanics for either, so how segregation alone breaks a cycle is
our reading. Where nothing that those declarations name depends on the
client, the dependency lies on no cycle, and the move ends the recorded
dependency of the client's unit on the declarations outside the client's
group: Martin's before-condition names recompiling and
redeploying, not a cycle. The answer does not tell the move from its
neighbours or from its inverse. The predicate's group and obstruction clauses
do, and the contraindications state what chooses.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

**Boundary effect:** none, stated by the parties before and after. Before,
the provider's owner holds every operation, their one implementation and the
one interface that declares them, and each client holds its use of the
operations it calls. After, the provider's owner holds every operation, the
same implementation and one interface for each group, and each client holds
the same use. No responsibility leaves the party that held it, so the
current-unit regroup counter-move is not owed. An interface that a client
group owns and states in its own terms is a different move, with a boundary
effect of its own ([invert a dependency](entry-invert-a-dependency.md), where
its predicate holds). So is dividing the implementation ([split by reason for
change](entry-split-by-reason-for-change.md), where its predicate holds).

<a id="conditions"></a>
### Conditions and route scope

The route above is this entry's only tag; every condition applies to it.

**Signals:**

- `dependency-tangle`: a change to one operation's declaration rebuilds or
  releases clients that never call that operation.
- `dependency-tangle`: a table of clients against the operations they call
  falls into groups whose columns barely overlap. Fowler's advice for a large
  class: "A useful trick is to determine how clients use the class and to use
  Extract Interface (341) for each of these uses." (via the catalogue-moves
  register, CM-53).

| Precondition | Type | Evidence needed; enabling work if absent |
|---|---|---|
| Two or more client groups are named by kind of use, and at least one uses a proper subset of the operations | Well-formedness | Name the kinds of use first, each as a role in which clients use the provider, stated without naming a client. Martin: "clients should be categorized by their type, and interfaces for each type of client should be created." (via the register, CF-41). He gives no test of a type, so naming the kinds is the designer's judgement. Then tabulate every client against the operations it calls. A group is the clients of one kind, and may hold one client; its operations are every operation that any of its clients calls. The table supplies each group's operations and does not make the groups: clients of one kind whose rows differ are one group. Two kinds whose operations are the same are two groups; whether they share one interface is the owner's rule (the authority precondition). A client that calls fewer operations than its group stays dependent on the rest of the group's declarations, which this move does not remove (the Costs). A kind drawn to fit one client's row is an interface made for a client, which changes whenever that client does, and is not a group (see the contraindications). A group that uses every operation keeps the whole interface as its own. Where every group uses every operation, there is nothing to divide: leave it. Groups whose subsets overlap heavily still meet this condition; what the overlap costs is weighed under the Forces |
| The dependency on declarations outside a client's group obstructs a named boundary, and does so through declarations, not through behaviour | Quality | Three terms are defined here, for every field of this entry. *A declaration outside a client's group* is the declaration of an operation that the group does not use, or of a type that such an operation names and no operation of the group names. An operation names the types of its parameters, results and errors, and every type that those name in turn. Code names such a declaration where it names the type, or names something that declares the operation: the whole interface, another group's interface, or the provider itself. The units that hold one include the whole interface's; the provider's own, which declares every operation that the provider implements; after step 3, the unit of any other group's interface that declares an operation this group does not use; and any unit that holds a type outside the group. *The client's unit* is the unit in which the pipeline builds the client's code, with whatever else the pipeline builds in it. A client built as several units has several, and every condition and check that speaks of the client's unit is read for each. *The record* is what the pipeline holds of which units a unit depends on, directly or through another unit. The build may derive it from the sources, or someone may keep it by hand, as a manifest or as a trigger that lists the files or directories whose change the pipeline treats as a change to what the unit depends on. A record kept by hand is read as it is written: a directory that it lists is a unit that holds every declaration in the files under it, and the record changes only when its keeper edits it. The record need not show through which unit a dependency runs, since every reading here asks only whether a unit is among those that the client's unit is recorded as depending on. Confirm the obstruction by two facts. First, the record shows the client's unit depending on a unit that holds a declaration outside the client's group. List each such unit. Second, a change to such a declaration is recorded, or is stated. Cite it. Two parts of a change are not changes to such a declaration and confirm nothing: a change in what an operation the client uses returns (the near miss), and a change to a type that an operation of the client's own group also names. The boundary obstructed is the one to name: the client's unit, in the pipeline's record, apart from the declarations outside its group. That record is all that this entry reads of the pipeline. It does not read the pipeline's rules, and it does not say which rebuild, recheck or release of the client a change brings on, before the move or after it (Uncovered, and recorded). Where the pipeline keeps no record of what the client's unit depends on, or the record cannot be read, the first fact is unknown, which the catalogue keeps apart from failed: this entry's result can be neither stated nor checked for that client. A stand-in for the provider in a client's checks that has to supply operations the client's group does not use is no obstruction under this entry (Uncovered, and recorded). Nor is a dependency on an operation the client's own group uses, which the group interface still declares. A dependency that obstructs nothing is an ordinary one, which the vocabulary's Distinguish-from column for `dependency-tangle` excludes: leave it |
| Each group interface is self-contained: its declarations name nothing that only another group's operations need, and it and the types it names sit in units that neither hold a declaration outside the group nor depend on a unit that holds one | Well-formedness | List every type, error and interface that each group's declarations name, directly or through another type. A type that carries another group's fields or operations keeps the dependency under a new name: give the group a view of that type without them first, or the group is not yet separable (the contrast). Then read which unit holds, or is to hold, each group interface and each type it names. A unit that also holds a declaration outside the group, or that depends on a unit that holds one, keeps every client of the group recorded as depending on a unit that holds one. The whole interface's unit is such a unit. So is a unit that holds a type the group names beside a type outside the group, and so is the unit of a group interface that is declared by reference to the whole interface. The provider's owner moves the group interface, or the type, to a unit that neither holds one nor depends on one, first |
| Each moved client is handed the provider through its group's interface alone, and nothing built in its unit, and no unit that its unit depends on, names a declaration outside its group | Well-formedness | Find where each client obtains the provider. A client that constructs the provider, looks it up as the whole interface, or narrows a whole interface it was given still depends on every declaration. Move construction to a composing unit that knows the provider and hands each client its interface, first. The composing unit is built outside the client's unit, and the client's unit does not depend on it. Then read the sources of the client's unit, and of each unit that the record shows it depending on, for whatever else names a declaration outside the group. Such a thing keeps the client's unit recorded as depending on a unit that holds one, whatever the client is handed. It can be something else that the pipeline builds in the client's unit: a fixture, a helper, or a client of another group. It can be a unit that the client's unit depends on: a helper unit that names the whole interface, or one that itself names a type outside the group. It can be the client's own code, where it names such a type. Move such a thing out of the client's unit, or end the unit's dependency on it, or have its owner type it by the group interface where the group's operations are all it needs, first. Typing by the group interface does not end the naming of a type. Where something built in the unit, or in a unit that it depends on, names a declaration that is not outside the group but sits in a unit that holds one, the provider's owner moves that declaration to a unit that holds none, as the self-contained condition asks for the group interface's types. Where the record is kept by hand, its keeper edits it once the sources have changed. Where none of these can be done this condition fails. The client stays on the whole interface; or, where it can still be handed its group's interface, it moves at its owner's request alone, with nothing claimed for it (Uncovered, and recorded) |
| Each client's observable behaviour is preserved | Preservation | Run each client's operations on the same inputs, from the same provider state and in the same order, before and after it moves. The operations, their contracts and the implementation are the same, so a difference shows that behaviour was not preserved. It does not show why: a client that reached an operation outside its group and a composing unit that hands a client a different provider from the one the clients shared are two possible causes. The runs cover the inputs chosen and no other path; Check and recovery lists what they leave uncovered |
| The provider's owner accepts stating and keeping each group interface, each moved client's owner accepts its move, and a published whole interface stays offered | Authority | Name the provider's owner and record the decision, with the rule for which interface a new operation or a new client joins. Record each moved client's owner's acceptance. The owner accepts on the owner's own reading of what the pipeline does with the record, which this entry does not make (Uncovered, and recorded). Where a record is kept by hand, its keeper accepts editing it. A provider the designer does not own cannot be given interfaces by this move; see the contraindications. Withdrawing a published interface is not this move |

**Contraindications and alternatives.**

- **A provider whose parts can be divided.** Client groups that use disjoint
  operations are also a sign that the provider holds several
  responsibilities, which is Fowler's advice on a large class as [split by
  reason for change](entry-split-by-reason-for-change.md) cites it. Where
  that entry's whole predicate holds for the provider, including its
  observed-divergence, independence and owner conditions, the two overlap.
  They differ in what they leave. The split leaves parts that each change
  for one reason, and a client that moves to the part it needs then depends
  on that part, and on the other only as far as its part uses it. This
  move leaves one implementation that every group's changes edit, and
  narrows only what each client is built against. Martin, of
  responsibilities whose interfaces are separated and whose implementation,
  by the register's account, is coupled again: "This is not desirable, but it
  may be necessary." (via the register, CF-02). That is his preference, not
  a verdict. The choosing fact is which cost was recorded. Where it is
  clients disturbed by declarations they do not use, this entry is the
  smaller move. Where it is the provider's own changes, made and reviewed
  with another reason's decisions in view, the split addresses that cost,
  and the clients' as each moves to the part it needs. Where the split's
  independence condition fails, because a change for one group's reason
  requires a change to the part that would hold another's, the split does
  not apply and this entry still can. State that the groups' operations
  share does not by itself fail that condition: that entry states none on
  state the parts still share. Where one group's
  operations can be built using only an interface to another's, [building
  on the simpler mechanism](entry-build-on-the-simpler-mechanism.md) divides
  the provider into two levels where that entry's predicate holds, including
  users that need the simpler function alone and no performance bound that
  the fusion meets.
- **A client that needs the provider replaced.** Where a client holds a
  policy, and a variation or a check needs the provider replaced, [invert the
  dependency](entry-invert-a-dependency.md) where that entry's predicate
  holds: the client's need stated as an abstraction in the client's terms
  and owned beside it, which the provider implements without the client
  importing anything the provider alone defines, and the change of interface
  ownership authorised. A group interface declares the provider's own
  operations as the provider offers them, and the provider's owner keeps it;
  that entry's first precondition refuses such an abstraction. So neither
  move is the other, and both predicates can hold for one client. The
  choosing fact is what the client needs gone. Where it is the provider's
  terms and ownership, as for a second implementation of another shape,
  inversion. Where it is only the other groups' declarations, this entry.
- **An external mechanism.** Where the provider is an external mechanism,
  such as a database, a device or a remote service, and application
  decisions depend on its protocol, data format or error vocabulary, [put it
  behind purposeful ports](entry-purposeful-ports.md) where that entry's
  predicate holds. A group interface restates nothing: it declares the
  mechanism's operations as the mechanism offers them, which is that entry's
  near miss, and the application still knows the protocol. Where the
  designer does not own the provider, this entry's authority precondition
  fails as well.
- **Operations with nothing in common.** Where the provider is a shared
  abstraction and [inlining it into its
  callers](entry-inline-a-wrong-abstraction-into-its-callers.md) meets its
  whole predicate (a small number of named callers, each using a different
  subset of options added as their needs diverged, no decision common to
  their changes, and copies small enough to tolerate), this entry's
  predicate can hold too. The two differ in who holds each operation
  afterwards: here the provider's owner keeps every operation in one
  implementation; there each caller's owner holds a copy and the
  reunification trigger. Choose by the obligations the owners accept. Where
  a decision is common to the callers' changes, that entry's
  no-common-decision condition fails, and it does not apply.
- **A client that needs one small piece.** Where a client needs one small
  piece of the provider and nothing else, and must be built, released or
  placed without the provider at all, [duplicate the
  piece](entry-duplicate-a-small-piece-to-cut-a-dependency.md) where that
  entry's predicate holds, including its no-shared-change condition. This
  entry leaves the client depending on the provider: on fewer declarations,
  and on the same implementation at run time.
- **A boundary that declarations do not reach.** If the named boundary is
  that a client be deployed or run without the other groups' operations
  present, with their code, their state and what they depend on, a narrower
  interface does not serve it, since the one implementation still carries
  them. This entry is not the move for that boundary. A copy serves it,
  with the provider left undivided, where the client needs one small piece
  and nothing else and the predicate of [duplicating the
  piece](entry-duplicate-a-small-piece-to-cut-a-dependency.md) holds, as the
  contraindication above says: the client then uses nothing of the
  provider. A division of the provider may serve it, and neither entry that
  divides one promises it. [Split by reason for
  change](entry-split-by-reason-for-change.md) leaves an interface between
  its parts and states no condition on state they still share. [Building on
  the simpler mechanism](entry-build-on-the-simpler-mechanism.md) leaves the
  simpler level buildable and checkable alone, for a client of that level
  only. So ask of a proposed division, under its own predicate, whether the
  part the client needs can be deployed without the others. Where neither a
  copy nor a division serves the boundary, this entry names no other
  alternative: record the boundary as unmet, and do not offer a group
  interface as meeting it.
- **An interface for each client.** Martin: "care must be taken not to
  overdo it. The specter of a class with hundreds of different interfaces
  ... would be frightening indeed.", and an interface for each client would
  make "the service ... depend upon each and every client in a bizarre and
  unhealthy way" (both with the source's ellipsis; via the register, CF-41).
  Group by kind of use, so that a new client of an existing kind adds no
  interface, even where it calls fewer operations than its group does.
  Where the clients fall into no groups, leave the one interface.
- **No obstruction.** Where no change to a declaration outside a client's
  group is recorded or stated, or the pipeline's record does not show the
  client's unit depending on a unit that holds one, the declarations
  outside its group obstruct no boundary of that client that this move
  serves. Leave it on the whole interface. Where the pipeline keeps no such
  record, or it cannot be read, the obstruction is unknown, and this
  entry's result cannot be checked for that client (the obstruction
  precondition). The move changes that record and nothing else of the
  pipeline. Whether a rebuild, a recheck or a release of the client then
  changes is not this entry's to say. It depends on the pipeline's rules,
  which the entry does not read (Uncovered, and recorded). A client's
  owner who wants one of those actions changed reads the rule for it
  before accepting the move. A stand-in in a client's checks that has to
  supply operations its group does not use shows no obstruction, with or
  without such a change (Uncovered, and recorded).

**Near miss.** An invented stock-keeping service offers one interface. The
picking terminals use it to reserve, release and pick stock, and a monthly
valuation job uses it to read stock levels by item. A change to how reserved
stock is counted altered the valuation job's totals, and the team proposes
to give the job an interface of its own. It looks like the entanglement: two
groups that use disjoint operations, and a change made for one group that
reached the other's client. The proposal's other facts hold. Each group's
operations can be declared on their own, naming only item and quantity types
that both use. A composing unit hands the job the service. The service's
owner is ready to keep two interfaces, the job's owner accepts the move, the
interface is not published, and the job's behaviour would be the same after
the move. But the change reached the job through the results of an operation
it calls: the stock level it reads is computed from the reservations. No
declaration outside the job's group had changed, and no such change is
stated. The distinguishing fact is the obstruction
clause, the only clause of the predicate that the proposal fails: the reach
is through behaviour behind an operation the client uses, not through
declarations it does not use. After the move the same change would alter the
same totals. Keep the one interface. Whether the reservation rule and the
stock-level rule can change apart is a question about the provider, for
[split by reason for change](entry-split-by-reason-for-change.md) under its
own predicate.

**Forces.** For a client moved on a confirmed obstruction, with the
self-contained and acquisition conditions met, the pipeline's record no
longer shows the client's unit depending on a unit that holds a declaration
outside its group. That is the whole of the gain this entry claims.
Martin's cost, recompiling and redeploying, is what a pipeline does with
such a record, and the entry claims nothing about it. Whether a rebuild, a
recheck or a release of the client changes depends on the pipeline's rules
and on what else they read, which the entry does not read (Uncovered, and
recorded). The record still shows the client's unit depending on the units
that hold its own group's declarations, so a change to a type that an
operation of its own group names is still a change to something the unit
depends on. A change in behaviour behind an operation the client uses
reaches it through the implementation, whatever the record shows. Nothing
is claimed for a client moved at its owner's request, or for what a
stand-in in a client's checks has to supply. The
interfaces also record
which kind of client uses which operations. The costs the source names are
too many interfaces, and a provider that follows each client where the
grouping is by client. By our reading the costs also include a rule for
where each new operation goes, an operation that several groups use declared
in each of their interfaces, and one implementation that still changes for
every group's reasons, which the interfaces can make look more separate than
it is. Martin sets grouping by use against grouping by change at the package
scale: "The REP and CRP makes life easy for reusers, whereas the CCP makes
life easier for maintainers." (via the register, §4.1). This move serves the
clients and leaves the maintainers' cost where it was.

## Application

1. The designer names the kinds of use, tabulates every client against the
   operations it calls, and takes as each group's operations every operation
   that a client of that kind calls.
2. The designer names the obstruction for each client that has one, as the
   obstruction precondition says. The designer reads the pipeline's record
   for the client's unit, lists each unit that it shows and that holds a
   declaration outside the client's group, and cites the change to such a
   declaration, recorded or stated. The boundary named is the client's
   unit, in the pipeline's record, apart from those declarations. Where no
   client has both a unit so listed and a change so cited, the designer
   stops. A client with a confirmed obstruction is to be moved where its
   owner accepts, as the authority precondition says, and the
   self-contained and acquisition conditions can be met.
3. For each group that uses a proper subset and has a client to be moved,
   the designer writes an interface that declares
   that group's operations, each with the contract it already has. An
   operation that two groups use is declared in both. A group that uses
   every operation keeps the whole interface, and so does a group with no
   client to be moved. The designer lists what each interface names and
   confirms that it names nothing only another group needs. The provider's
   owner puts each interface, and each type it names, in a unit that
   neither holds a declaration outside the group nor depends on a unit
   that holds one, as the self-contained precondition says.
4. The provider declares that it implements each group interface. Its
   implementation is not edited.
5. A composing unit that knows the provider hands each client to be moved
   its group's interface, onto the provider it used
   before. Whatever is built in the client's unit, or sits in a unit that
   the client's unit depends on, and names a declaration outside the group
   is dealt with first, as the acquisition precondition says. Another
   client of that group moves only if its owner asks, and so does a client
   for which the acquisition condition fails. The predicate claims nothing
   for either, and neither owes the improvement check's reading of the
   record. Clients move one at a time, each with its operations
   compared on the same inputs before and after.
6. The whole interface stays where it is published or still has clients. It
   is removed only where it was never published and no client names it.
7. The provider's owner records the groups and the rule for which interface
   a new operation or a new client joins, and when a new group is warranted.

**Transition (conditional field).** The whole interface is published, or has
clients outside the change. The group interfaces are added beside it, and
the provider implements all of them over the same implementation, so no
state moves and no behaviour differs between them. Martin says of evolving
an object that it can proceed by "adding new interfaces to existing objects,
rather than changing the existing interface" (via the register, CF-41); the
stopping states here are our synthesis. Each client moves when its owner
accepts. The supported stopping states are three. The first is the baseline.
In the second, the group interfaces are offered beside the whole interface,
with some or all clients moved; a client still on the whole interface gains
nothing and is counted as depending on every declaration. In the third, the
whole interface is gone, which is supported only where it was never
published and a dependency check shows that no client names it. A published
whole interface stays offered: retiring it is a separate change, with its
own consumers and its own requirement record. A group interface offered
outside the change is published in its turn, so an operation later joins or
leaves it only as a change to a published interface. While both forms are
offered, an operation added for one group joins that group's interface;
adding it to the whole interface as well is the owner's decision, and
reaches every client still on it. The temporary owner of the migration is
the provider's owner.

## Result

**Contracts.** Each group interface declares the operations one kind of
client uses, each under the contract it had, and names nothing that only
another group's operations need. The provider implements every group
interface over one implementation, and its owner keeps them and the rule for
where a new operation goes. Each moved client is handed the provider through
its group's interface. Where the self-contained and acquisition conditions
are met, the pipeline's record shows its unit depending on no unit that
holds a declaration outside its group. Where the
whole interface is kept, it declares what it declared before.

**Preserved obligations.** Preserve every client's observable behaviour and
the provider's, and the whole interface's promise while it is offered.

| Obligation | Disposition and discharger | Check |
|---|---|---|
| Implement every operation | Unchanged, held by the provider in one implementation | The provider's own checks, unaffected |
| Depend on the declarations outside a client's group | Removed for each client moved with the self-contained and acquisition conditions met; retained by each client still on the whole interface, and in part by a client moved at its owner's request without them | The pipeline's record for each moved client's unit, read for a unit that holds a declaration outside its group; a count of the clients not moved |
| Depend on the declarations of its group's operations that a client does not itself call | Unchanged for every client; the move does not narrow within a group | The table of step 1, which shows each such client and operation |
| Keep each group interface in step with the provider | Introduced for the provider's owner | The build, where interfaces are checked types; otherwise a conformance check of the provider against each interface |
| Decide which interface a new operation or a new client joins | Introduced for the provider's owner | The recorded rule, read against each added operation |
| Hand each client the provider through its group's interface | Introduced for the composing unit | A moved client's own code neither constructs the provider nor names the whole interface |
| Carry a change in the provider's behaviour or state to every group whose results it alters | Unchanged, held by the provider's owner; the move does not confine it | The provider's checks through every interface whose operations the change can reach |
| Offer the whole interface | Retained by the provider's owner while it is published or has clients; removed with its last client only where it was never published | The consumer inventory and a dependency check |

**Costs and failure modes.** More interfaces to state and keep; an operation
that several groups use, declared in each of their interfaces; a client
that calls fewer operations than its group, still built against the rest of
the group's declarations; an interface for each client, so that the
provider's declarations follow every client; a group interface whose types
still name another group's; a client that
obtains the whole interface and narrows it; a fixture or a helper, left in
a moved client's unit or in a unit that it depends on, that still names a
declaration outside the group, so that the record shows what it showed
before; a group interface, or a type it names, left in a unit that holds a
declaration outside the group or depends on one that does; a record kept
by hand that nobody edits; a
check of a moved client that still calls an operation outside its group,
or names the whole interface in a stand-in, a fixture or a helper, or
exercises another unit that depends on it, and so depends on those
declarations for itself; a pipeline that acts on a client for reasons that
the record of its unit does not hold, so that the move changes the record
and not what the client's owner wanted changed; an
operation added to the wrong
interface, or to all of them; and interfaces that are read as showing the
provider to be divided when one implementation still changes for every
reason.

**Verification benefit (conditional field).** The claimed narrowing is
qualitative, and it is a statement about the pipeline's record. The local
property is a moved client's behaviour against its group interface: the
client is handed that interface alone, and relies on its operations under
their contracts and on no declaration outside its group. For a client moved
on a confirmed obstruction, with the self-contained and acquisition
conditions met, the record shows its unit depending on no unit that holds a
declaration outside its group, so nothing that the pipeline builds the
unit against is such a declaration. The entry claims no more than that. It
does not claim that a rebuild, a recheck or a release of the client becomes
independent of changes to declarations outside its group. That depends on
the pipeline's rules, on what a check of the client depends on for itself,
and on what else the pipeline changes or acts on together, none of which
the entry reads (Uncovered, and recorded). What a stand-in in a client's
checks has to supply is not claimed to narrow (Uncovered, and recorded).
Nothing is claimed for a client moved at its owner's request.
The provider's one implementation is outside that boundary. A change to the
provider's behaviour or state can alter what any group's operations return,
whichever group it was made for, and is checked through every interface it
can reach, as it was before the move. The composition assumptions are that
the provider conforms to each group interface; that whatever stands in for
the provider in a client's checks agrees with the provider on the group
interface's contract; and that the groups'
operations do not interfere through the provider's state in a way a client
relies on, which the move neither establishes nor weakens. The joint extent
is the implementation the groups share. No counts or savings have been
measured for this invented case.

## Check and recovery

Check **preservation** by running each client's operations on the same
inputs, from the same provider state and in the same order, before and
after it moves, and the provider's own checks unchanged. A difference shows
that behaviour was not preserved, not why. The runs cover the inputs chosen
and the clients moved. They do not cover a path those inputs do not reach,
which is read instead for a call that widens the interface the client was
handed (a falsifier below). They do not cover whether the moved clients
still share the one provider, which runs of one client do not show and
which is read from the composing unit. They do not cover what clients do to
each other through the provider's state, or the composing unit as deployed
where a check composes its client itself. These are proposed checks, not
results.

Check **improvement** for each client moved under the predicate, on a
confirmed obstruction with the self-contained and acquisition conditions
taken as met, by reading the pipeline's record for its unit after the
move, as step 2 read it before: does it show the unit depending on a unit
that holds a declaration outside the client's group? The falsifier is that it does. The
obstruction precondition lists the units to look for, and after the move
they include the other groups' interface units. Where the record shows
one, the sources say what keeps it there. Something built in the client's
unit, or a unit that it depends on, names a declaration outside the group.
Or the client's group interface, or a type it names, sits in a unit that
holds such a declaration or depends on one that does. Or a record kept by
hand still lists the unit. Each is a precondition that was not met, and
the result is not claimed until it is. Falsifiers owed by any moved client,
whatever it was moved for, are that its own code constructs the provider or
names the whole interface; that it widens the interface it was handed to
reach an operation outside its group; or that its group interface's
declarations name, directly or through another type, something that only
another group's operations need. A client moved at its owner's request has
only those. A stand-in in a client's checks that supplies operations
outside the client's group fails nothing. A client still on the whole
interface in the second stopping state is not a falsifier: its group keeps
the whole interface, or its migration is unfinished or deliberately
retained. A change in the provider's behaviour that alters what another
group observes fails nothing either: the move promises nothing about
behaviour reached through the one implementation. The check covers the
record of the unit of each client so moved, as the
pipeline holds it when it is read. It does not cover what the pipeline
does with that record: no
rebuild, recheck or release of a client confirms the result or falsifies
it. A designer may replay the cited change after the move and note what
the pipeline does. The note is an observation of the pipeline, and this
entry claims nothing from it. Nor does the check cover a change in
behaviour, a change to a type that the client's own group also names, the
clients not moved, or a record that does not match the sources: where the
record is kept by hand, the check tests what its keeper wrote. Where
changes in the provider's behaviour recur, they
are a reason to ask of the provider the question that split by reason for
change asks.

**Inverse/recovery.** Before any client moves, removing the group interfaces
restores the baseline, where none has been offered outside the change. After
clients move, moving them back to the whole interface restores it while that
interface is offered, or once it is declared again where it had been
removed. Merging the group interfaces back into one is the structural
inverse; the register's sources state none, and it is a named unlinked row
below. A group interface offered outside the change is published.
Withdrawing it is a promise change with its own requirement record, not this
entry's recovery: it stays, and the provider goes on implementing it.

<a id="relations"></a>
## Relations

Targets without admitted entries are deliberately named, unlinked
alternatives.

| Type | Target | Condition and reason |
|---|---|---|
| `alternative-to` | Baseline: leave as is | No client group uses a proper subset of the operations, or the declarations outside a client's group obstruct no named boundary |
| `alternative-to` | [Split by reason for change](entry-split-by-reason-for-change.md) | That entry's whole predicate holds for the provider, including its observed-divergence, independence and owner conditions, and the recorded cost is the provider's own changes made with another reason's decisions in view; a client that moves to the part it needs then depends on that part, and on the other only as far as its part uses it |
| `alternative-to` | [Build on the simpler mechanism](entry-build-on-the-simpler-mechanism.md) | One group's operations can be built using only an interface to another's, and that entry's predicate holds, including users that need the simpler function alone and no performance bound that the fusion meets |
| `alternative-to` | [Invert a dependency](entry-invert-a-dependency.md) | A client holds a policy, a variation or a check needs the provider replaced, and that entry's predicate holds (an abstraction in the client's terms owned beside it, which the provider implements without the client importing anything the provider alone defines, and the change of interface ownership authorised) |
| `alternative-to` | [Put external mechanisms behind purposeful ports](entry-purposeful-ports.md) | The provider is an external mechanism, application decisions depend on its protocol, data format or error vocabulary, and that entry's predicate holds |
| `alternative-to` | [Inline a wrong abstraction into its callers](entry-inline-a-wrong-abstraction-into-its-callers.md) | That entry's whole predicate holds (a small number of named callers, options added as their needs diverged, no decision common to their changes, tolerable copies), and each caller's owner accepts holding its copy rather than the provider's owner keeping every operation |
| `alternative-to` | [Duplicate a small piece to cut a dependency](entry-duplicate-a-small-piece-to-cut-a-dependency.md) | A client needs one small piece of the provider and nothing else, must be built, released or placed without the provider, and that entry's predicate holds, including its no-shared-change condition |
| `inverse-of` | Merge the group interfaces back into one interface (named unlinked alternative) | No client group uses a proper subset of the operations any longer, or the declarations outside a client's group, were the interfaces one again, would obstruct no client's named boundary; structural only, and it withdraws no published group interface |

## Evidence

**Origin.** Adapted from Martin's Interface Segregation Principle, via the
catalogue-forces register's CF-41, with the interface-only form of his Single
Responsibility Principle and his Common Reuse Principle from the same
record. The routing predicate's clauses beyond the before-condition and the
mechanics, the preconditions, near miss, cases, application steps,
transition, obligations, verification benefit and field structure are our
synthesis. They are not quotations or claims that the cited authors endorsed
this entry. No source code, diagram or long passage is reproduced.

| Claim | Support and limits |
|---|---|
| A change to the methods one client calls can reach the clients that call others | Martin: "whenever a change is made to one of the methods that ClientA calls, ClientB and ClientC may be affected. It may be necessary to recompile and redeploy them." (the 2000 paper and his Granularity paper, read in full by the register, which does not say which holds the sentence). Via the catalogue-forces register, CF-41 (A: the author's assertion, with an example and no data). Supports the entanglement, the first signal and the obstruction clause's change to a declaration. The source names the cost, recompiling and redeploying, and gives no test of it. Reading the obstruction and the result from the pipeline's record of what the client's unit depends on, and leaving what the pipeline does with that record uncovered, is our synthesis |
| Depending on a unit is depending on everything in it | Martin's Common Reuse Principle: "A dependency upon a package is a dependency upon everything within the package." (the 2000 paper; full access). Via the register, CF-41 (A). Supports, in general form and at the package scale, the Entanglement's claim that a client that depends on the interface depends on every operation it declares. The sentence has no stated case, so it is cited in this entry only. [Duplicating a small piece to cut a dependency](entry-duplicate-a-small-piece-to-cut-a-dependency.md), whose opening claim it would also support, rests on Lakos for that claim |
| The remedy is an interface for each type of client, all implemented by the one class | Martin: "create specific interfaces for each client and multiply inherit them into the class.", and "clients should be categorized by their type, and interfaces for each type of client should be created." Via the register, CF-41 (A). Supports the mechanism, the group precondition, Application steps 1, 3 and 4 and the aliases |
| The implementation stays one object, and the clients no longer see it as one | Martin: "The ISP acknowledges that there are objects that require non-cohesive interfaces; however it suggests that clients should not know about them as a single class." Of two responsibilities in his 2002 chapter: "It separates the two responsibilities into two separate interfaces". Via the register, CF-41 (A). Supports the claim that the implementation stays whole and the Contracts |
| Separated interfaces over one implementation are the fallback | Martin: "This is not desirable, but it may be necessary." Via the register, CF-02, whose disposition left the sentence to this entry; that record gives no locator, and CF-41's lists the chapter as PPP ch. 9 (A). By the register's account the implementation is coupled again behind the interfaces. Supports the Forces' cost and the first contraindication. It is a preference, so the contraindication chooses by the recorded cost, not by the sentence |
| Interfaces can be added to an object without changing the one it has | Martin: "adding new interfaces to existing objects, rather than changing the existing interface". Via the register, CF-41, which files it under transition, for evolution (A). Supports only that the group interfaces are added beside the whole interface. The stopping states, the published-interface rule and the migration's owner are our synthesis |
| Too many interfaces are a cost, and an interface for each client makes the provider follow its clients | Martin: "care must be taken not to overdo it. The specter of a class with hundreds of different interfaces ... would be frightening indeed.", and "the service ... depend upon each and every client in a bizarre and unhealthy way" (the source's ellipsis in each). Via the register, CF-41 (A). Supports the per-client contraindication, the group precondition's kind of use and the costs |
| The principle is named in the second way of breaking a cycle | Martin: "Cycles can be broken in two ways. The first involves creating a new package, and the second makes use of the DIP and ISP." Via the register, CF-50, whose disposition left interface segregation to this entry (A). Supports the `yes` branch only as far as naming the principle. The sentence names it beside inversion and the register records no mechanics, so the branch's account of which cycles the move breaks is our reading |
| Client subsets are a catalogued trigger for extracting an interface | Fowler's Extract Interface: "Several clients use the same subset of a class's interface, or two classes have part of their interfaces in common.", and his advice for a large class: "A useful trick is to determine how clients use the class and to use Extract Interface (341) for each of these uses." (1st ed. p. 341, one-line summary, and ch. 3; summary access). Via the catalogue-moves register, CM-53 (A). Supports the second signal and Application step 1. The catalogue-forces record for CF-41 does not point to CM-53; the quotation is used because CM-53's disposition read the refactoring's trigger as shared client subsets and left it without an entry. The name gives no alias: its second trigger, two classes with part of their interfaces in common, is not this move, and Extract Interface is also Feathers's technique, which [breaking a dependency to create a test seam](entry-break-a-dependency-to-create-a-test-seam.md) records |
| Grouping by use serves the clients, and grouping by change the maintainers | Martin: "The REP and CRP makes life easy for reusers, whereas the CCP makes life easier for maintainers." Via the register, §4.1, whose row names CF-41 (A). Supports the Forces at the package scale. **Recorded, not adopted:** the Common Reuse Principle's own remedy. By the register's account it favours small packages for reusers (§4.1) and tests what belongs together by co-use (§4.2), one of four tests on which its sources disagree. Dividing a package's contents by co-use moves implementation between units, so it is not this move, and it is recorded here without an entry |
| What the smell catalogues say of an interface that serves several kinds of client (the Entanglement), and what one study measured of the smell | Martin: "Classes that have “fat” interfaces are classes whose interfaces are not cohesive." (the 2000 paper; full access). It is a further reading of the paper that the rows above cite, not a second source. The register's record does not define cohesive, and this entry's opening quotes his sentence on objects that require non-cohesive interfaces. By our reading the sentence names the provider of the Entanglement, whose clients each use a different part of its interface. It is consistent with the Entanglement on that reading, and no more: it names no client, no kind of use and no change, and it is no observation that either signal states. **Measured effect, of the smell and not of the move.** Yamashita, in a summary paper on one industrial project, recorded the problems that six developers reported as they maintained four small systems: "the odds ratio for the code smell ISP Violation was the largest [Exp(B) = 7.610, p = 0.032]". The paper lists among the problems that the smell caused error propagation, change propagation, difficulty in identifying the task context and confusion from an inconsistent design. It is adjacent evidence for the harm that the Entanglement describes, and supports no field as written. The smell is named for the principle that this entry's aliases name. The record does not say how the study found the smell, in which units, or what each problem was. A change or an error that propagates can reach a client through a declaration that its group does not use, which is the first signal's case, or through behaviour behind an operation that it does use, which is the near miss's; the record does not say which. The other two problems are of understanding, and the record gives no more of them than their names. The outcome is problems that developers reported, and not a rebuild, a release or a defect, and the association is one study's, of six developers on one project. A study of effort on the same project found that none of the twelve smells it investigated was significantly associated with increased effort after adjustment for file size and the number of changes (Sjøberg et al. 2013; register §4.4, which gives the two outcomes as different and does not say whether this smell was among the twelve). The study measures no division of an interface, as the record says. **A count, which is none of the register's three kinds of false-positive evidence:** none of Taibi, Lenarduzzi & Pahl's 27 interviewees had experienced lack of service abstraction, a proposal of the authors' that the register maps to this candidate as its service-scale form (author version, Table 1.7; the register's report). Via the catalogue-smells register, CS-53 (A for Martin; M for Yamashita and for Taibi et al.'s interviews, by that register's grading). No signal is added or reworded |
| **Recorded, not adopted:** a split line by kind of element, a slide's remedy, and a caution against an endpoint for each stakeholder group | *AntiPatterns*' Jumble, from a web table (summary access): "Interface designs are an un-factored mixture of horizontal and vertical elements, leads to frequent interface changes, lack of reusability." The register reads it as giving the split line. The record does not define a horizontal or a vertical element. By its words the line divides an interface's elements by their kind, where the group precondition names a group by a kind of use. The sentence names no client, and does not say that its frequent interface changes reach clients that do not call what changed. It is not added as a signal, and supports no field. The design-smell authors' deck names a remedy for a bloated interface: "Extract-class Client specific interfaces" (summary access; the words of a slide). Its second half echoes Martin's sentence that this entry's opening quotes for the mechanism. It is consistent with the mechanism, and no more: it shows no clause of the route. Its first half names Extract Class, which is an alias of [split by reason for change](entry-split-by-reason-for-change.md) and divides the provider, which this move does not do. The *Interface Refactoring Catalog*: "Do not take this refactoring to the extreme; creating one endpoint per stakeholder group or per application usually does not make much sense" (full access; its licence forbids adaptation). The catalogue-smells register quotes it in its CS-37 record, whose disposition handed the second clause to this entry, and does not name the refactoring. The catalogue-moves register gives the first clause as a trade-off of Merge Endpoints (its CM-70), which moves every operation of one endpoint into another. So in its source the sentence limits a merge, and this move merges nothing and moves no operation. It shows no clause of the route. Neither register defines an endpoint, a stakeholder group or an application, so what follows is two readings. On one, the clause states a cost of coarsening, as the evidence register's row for CS-37 reads it, and bears on no field here. On the other, an endpoint is an interface and a stakeholder group is a client group, and the clause advises against an interface for a group. This entry writes one only for a group that has a client with a confirmed obstruction, and otherwise leaves the one interface. It does so in the route's clauses and the preconditions, whose failure leaves a client on the whole interface; in the contraindications for an interface for each client, for no obstruction, and for a boundary that declarations do not reach; in the near miss and the contrast; in Application steps 2 and 3; in the Transition's first two stopping states; in the Forces' costs and the Costs and failure modes; and in the baseline relation, the inverse relation and the recovery. The contraindications and relations that send a reader to another move are left off. The nearest are the no-obstruction contraindication and the sentence of the per-client contraindication that leaves the one interface where the clients fall into no groups. The clause says usually, and gives no case and no reason, so it narrows no claim and supports no field. It is recorded as its authors'. Via the catalogue-smells register, CS-53 and CS-37 (A) |
| **Recorded, not adopted:** a much-used file that changes often with its users, as an observation for the obstruction | Mo, Cai, Kazman & Xiao's Unstable Interface is a file on which many files structurally depend and with which many files changed together, each above a threshold that the analyst sets (the rule is in their 2015 paper, §III.B.1; full access; paraphrased here). The register proposes the rule as an observation for the obstruction precondition. It is not adopted. The precondition confirms an obstruction by two facts: that the pipeline's record shows the client's unit depending on a unit that holds a declaration outside the client's group, and that a change to such a declaration is recorded or stated. A count of the files that depend on a file does not say that anything a dependent depends on is a declaration outside its group. A count of the files that changed with it does not show a change to such a declaration: a client's dependency on an operation that its own group uses is no obstruction under this entry. So the rule shows neither fact, and adopting it would change an applicability condition. The pattern describes a unit whose changes its dependents follow. That is also the before-state of other entries, [inverting a dependency](entry-invert-a-dependency.md) and [hiding a changeable decision](entry-hide-a-changeable-decision.md) among them, and it is recorded here only, where the register proposes it. **What the authors report of the pattern** (the register's reports, from its CS-55 record and its §4.3 and §4.4). Its files are the most bug- and change-prone of the patterns measured in the 2015 paper, and with one other pattern have the largest impact in the 2019 paper. It is not only a pattern of large files. The architect of one commercial system confirmed both instances shown, and neither paper reports precision or recall. A low threshold flags hundreds of trivial instances. The authors did not tell utility files apart, though such a file has more dependents, and they call their detection "a retrospective analysis". The rule reads a revision history, which a design not yet built does not have. For one confirmed instance the authors prescribe dividing the interface, and name no client group and no rule for the division. That is consistent with the mechanism, and no more; the record does not say whether the implementation was to be divided, which is the move of [split by reason for change](entry-split-by-reason-for-change.md) where that entry's predicate holds. Via the catalogue-smells register, CS-55 (M for the two papers, by that register's grading: 10 and 19 projects, and one architect's judgement of six groups of files). The same record's hub, read from a count of dependencies, is in that entry's Evidence, and the evidence register's disposition for CS-55 has the quotations |
| The provider's owner as keeper of each group interface; the self-contained and acquisition conditions; the Boundary effect by parties; the routing answer; the overlaps and their choosing facts; a declaration outside a client's group, a client's unit and the record, as the obstruction precondition defines them; the confirmation of the obstruction, and the check of the result, by the pipeline's record of what the client's unit depends on; the boundary named as the client's unit apart from the declarations outside its group; that what the pipeline does with the record is uncovered; a group's operations as every operation its clients call; that a stand-in in a client's checks is no obstruction; the alternatives named for a boundary that declarations do not reach; the scoped verification benefit; the stopping states; the obligations | New synthesis. Keeping by the provider's owner is consistent with the source's mechanics, in which the class names every interface it implements |
| This catalogue form improves selection or transfer | Hypothesis only; no application or comparative result for this entry |

All mechanism evidence is advocacy-level (A): one author's assertion with
examples, and Fowler's catalogue entry. No source measures whether dividing
an interface by client group reduces rebuilds, releases or defects. The
studies that the catalogue-smells rows above report measure a smell or a
detector's pattern, and none measures this move.

**Distinctions.** [Restrict dependencies to declared
paths](entry-restrict-dependencies-to-declared-paths.md) leaves the lower
unit's interface as it is and changes which units use it. This entry leaves
every client using the provider and changes what each is built against.
[Open the implementation](entry-open-the-implementation.md) adds a second
interface whose operations control how the supplier computes; this entry
adds no operation. [Hide a changeable
decision](entry-hide-a-changeable-decision.md) needs a decision encoded in
two or more units. A client that never calls an operation encodes nothing of
it. So that entry's first clause fails for the dependency this entry cuts.

**Kinds considered.** The register proposed `dependency-tangle` with a
secondary `shared-decision`, and flags the primary as an awkward fit (§8.1).
This entry routes only `dependency-tangle`. The vocabulary's row names
cycles, hidden inputs and dependency direction, and a dependency wider than
its use is none of those by name. The entry follows
`duplicate-a-small-piece-to-cut-a-dependency` and
`break-a-dependency-to-create-a-test-seam`, which read the key as a
dependency that obstructs a candidate boundary. The row's Distinguish-from
column excludes an ordinary dependency already discharged by a contract. The
part of a client's dependency that it uses is that, and stays. The part it
does not use is discharged by no contract the client relies on.
`shared-decision` is not routed: its row needs several parties that must
know one changeable representation, and a client that never calls an
operation encodes nothing of it. The bypassing unit of
`restrict-dependencies-to-declared-paths`, which routes that key, uses the
interface it knows. No kind's question tells the move from its inverse,
merging the interfaces. Clients consult the provider at run time before and
after (`shared-decision`). No caller repeats a protocol
(`caller-obligation`). The cycle question answers either way.
`over-split`'s question belongs to the inverse. So the route stands on the
vocabulary, and the predicate carries the discriminator, as at
`hide-a-delegate-behind-its-server`. A reader who classifies the case as
`shared-decision` keeps that rationale and reaches this entry by key.
`transition-obstacle` is not a route either: Martin's sentence on adding
interfaces supports the Transition field, and the move has no target form
that consumers must reach.

**Uncovered, and recorded.** An interface that a client group declares for
itself, in the provider's terms, over a provider it does not own, which a
language that matches interfaces by structure allows. Its keeper is the
client's owner, so this entry's authority precondition fails, and
`invert-a-dependency`'s first precondition refuses an abstraction that
copies the provider's calls. The register records no source for that form,
and no admitted entry covers it.

A provider whose clients are all of one kind, which uses a proper subset of
the operations. The route asks for two or more groups and refuses it, and
the baseline row does not name it. It is unserved scope. Martin's
before-condition is a change to the methods one client calls reaching the
others, and this entry does not extend it to operations that no client
uses.

What a stand-in in a client's checks has to supply. Revisions 1 to 3
admitted a client on a second arm of the obstruction: a stand-in for the
provider, which its checks run against, that has to supply operations the
client's group does not use and no check calls. That arm was our synthesis,
and revision 4 withdraws it. What a stand-in has to supply is settled by
the checks' own code: the units a check hands it to, the types of the
fixtures and helpers it passes through, and whether it is generated or
built on a shared base. The move changes one of those, the type that a
moved client takes, and it reads and edits none of the others. So such a
stand-in is no obstruction under this entry, and no check here counts what
a stand-in supplies. The entry gives the checks one step, under the
acquisition precondition and for another reason: a stand-in, a fixture or a
helper that the pipeline builds in the client's own unit, or in a unit that
the client's unit depends on, and that names the whole interface, keeps the
client's unit recorded as depending on the whole interface's unit, so it
leaves the unit or is typed by the group interface. One built in a unit
that the client's unit does not depend on gets no step. Once a client is
moved, a check has to hand it something that conforms to its group
interface, and a stand-in handed to that client alone need conform to no
more. Both edits are the checks' owner's. Where a check needs the provider
replaced, the contraindications name inversion under its own predicate.

What the pipeline does with the record. Revisions 4 and 5 confirmed an
obstruction by a rebuild, a recheck or a release that a change brought on,
sorted by a rule for which of those actions count, and claimed and tested
that the counted ones stop. That rule was our synthesis, and revision 6
withdraws it. What a pipeline does to a client for a change is settled by
its rules and by everything they read: what it does whatever has changed,
on every change or on a schedule; what a check of the client depends on for
itself; what it makes follow from another client's rebuild, or from a check
that exercises several clients; which units it gives a new version
together; and whether a rule is stated at all. The move changes one thing
among those, the record of what a moved client's unit depends on, and this
entry reads and tests that record alone. So it claims of no rebuild,
recheck or release that it stops or that it continues, in any pipeline, and
a client's owner who wants one of them changed reads the pipeline's rules
for it. The entry does not tell a pipeline that acts on the record from
one that does not. Nor does it see units that the pipeline changes
together. Where every package of the provider takes a new version on any
change, the record shows a moved client's unit depending on its group
interface's package alone, and the pipeline still treats that package as
changed.

A client whose unit names, apart from the provider's interfaces, a type
outside the client's group: in the client's own code, or in
a helper that its unit cannot stop depending on. The acquisition condition
fails for it, since its unit depends on that type's unit whatever the
client is handed. A move can still end the unit's dependency on the
other declarations outside its group. This entry neither claims nor checks
that partial result, and such a client moves only at its owner's request.
The same holds for a unit that holds clients of two groups and cannot be
built as two.

**What each source preserves.** Martin's principles state no refactoring
invariant, and CF-41's invariant is empty. Fowler's refactorings keep
observable behaviour (catalogue-moves register §8.1). This entry's
preservation precondition is its own. Criteria judge a dependency and
preserve nothing. The catalogue-smells register's records for CS-53 and
CS-55 describe a smell, a detector's pattern and what studies found of
them, and state no preserved property; the caution from its CS-37 record is
a limit on a merge, and preserves nothing.

**Mining provenance.** Exact material used: the catalogue-forces register
`docs/research/catalogue-forces-a.md`, CF-41; Martin's sentence in CF-02's
record and his sentence in CF-50's, each left to this entry by its
disposition; §1 (access and licences), §4.1, §4.2, §5.3, §7 and §8.1; and the
catalogue-moves register `docs/research/catalogue-moves-a.md`, CM-53 and
§8.1. Access was full for Martin's 2000 paper, his Granularity paper and his
2002 chapter, from the author's archived postings; his separate article on
the principle was not fetched, since by the register's account its content
is in the 2000 paper (§7). Access was summary for Fowler. The quotations are
the registers', which they checked against their saved source texts. Every
source is summarise-only, and nothing here adapts its wording. The register
leaves the inverse, the invariant and evidence beyond examples empty.

The catalogue-smells merge used `docs/research/catalogue-smells-a.md` CS-53,
the history-based pattern of its CS-55, the sentence of the *Interface
Refactoring Catalog* in its CS-37 record that the disposition of that
candidate handed here, and the register's §1, §4.3, §4.4, §4.12, §5.3 and
§9; and `docs/research/catalogue-moves-a.md` CM-70, for the refactoring that
the sentence limits. The smells register's access was full for Martin's 2000
paper, for Mo et al.'s two papers, for Taibi et al.'s author version and for
the *Interface Refactoring Catalog*; open for Yamashita's paper; and summary
for *AntiPatterns*, from a web table, and for the design-smell authors'
deck. The quotations are that register's, which it
checked against its saved source texts. Taibi et al.'s author version is CC
BY-SA 4.0 and is paraphrased. The *Interface Refactoring Catalog* is CC
BY-ND, which forbids adaptation, and the other sources are summarise-only;
each is briefly quoted, and nothing adapts any source's wording. Fat
interface, Swiss Army Knife, Jumble, Unstable Interface and ISP Violation
name a situation or a detector's pattern, not this entry's mechanism, so
none gives an alias. The register files both candidates under
`dependency-tangle`, this entry's route, and CS-55 under `shared-decision`
as well; no route is added. What was not adopted, and the records' other
sources, are in the evidence register's dispositions for CS-53 and CS-55.

**Lifecycle/trial rationale.** Active after mining admission. Untested,
because no actual application of this entry has been recorded. Known uses of
this exact entry: none. The source's examples remain source evidence only.

**Admission record.** Author and admitter of revision 1: the commissioned
admission session `forces-client-interfaces-k271`. Author and admitter of
revision 2: `forces-client-interfaces-k288`, integrating review
`forces-client-interfaces-k287`. Author and admitter of revision 3:
`client-interfaces-revision-2-k290`, integrating review
`client-interfaces-revision-2-k289`. Author and admitter of revision 4:
`client-interfaces-check-arm-k293`, the producer session to which
`client-interfaces-revision-3-k292` handed the two findings of review
`client-interfaces-revision-3-k291`. Author and admitter of revision 5:
`client-interfaces-replay-scope-k296`, the producer session to which
`client-interfaces-check-arm-k295` handed the first finding of review
`client-interfaces-check-arm-k294`. Author and admitter of revision 6:
`client-interfaces-record-under-move-k299`, the producer session to which
`client-interfaces-replay-scope-k298` handed the two findings of review
`client-interfaces-replay-scope-k297`. All act under the repository owner's
commission for the catalogue's admission leaves (`catalogue-breadth-k20`).
Independence: **self-admitted** — each revision's author and admitter are
one session, so admission supplies no independent support. Rationale: the
full entry was read against the entry form. `dependency-tangle` answers
`either`, because the move cuts a client's dependency on declarations its
group does not use whether or not that dependency lies on a cycle; the answer
does
not tell the move from its inverse or its neighbours, and the group and
obstruction clauses do: two or more groups, one or more of which uses a
proper subset, and a dependency on declarations outside a client's group
that obstructs a named boundary. The Boundary effect separates nothing: the
provider's owner
holds every operation and every interface before and after, so no regroup is
owed. The overlaps with splitting by reason, inversion, ports, inlining,
duplicating a small piece and building on the simpler mechanism each hold
only where the other entry's own predicate holds, and are stated with their
choosing facts. Revision 2 was read against the same form: each arm of the
obstruction has its own confirmation, application path and improvement
check, and the contraindications refuse no case the route admits. Revision
3 was read against the same form: one criterion decides a group and its
operations, the obstruction, the obligations, the benefit and the
falsifiers are scoped to operations outside a client's group, and the check
arm counts only what a stand-in has to supply that no check run against it
calls. Revision 4 was read against the same form: the obstruction has one
arm, a change to a declaration that forces a rebuild, a recheck or a
release the client would otherwise not have, with one confirmation, one
application path and one improvement check; the check arm of revisions 1 to
3 is withdrawn and named as uncovered; and the confirmation, the benefit
statements and the falsifier were read as discounting the same three
reaches, which review k294 showed they did not (the revision record).
Revision 5 was read against the same form: an obstruction is confirmed by
an action that counts, one that every chain of the pipeline's rules and
recorded dependencies brings on through the client's own dependency; the
confirmation, the benefit statements and the falsifier count that one set;
the boundary named is the counted action's; and the acquisition condition
and the falsifiers owed by any moved client are stated for the client's
unit. Review k297 showed that the rule counts a dependency which the steps
do not remove, and that the entry predicted what an uncounted action does
(the revision record). Revision 6 was read against the same form: the
obstruction is confirmed, and the result checked, by the pipeline's record
of what the client's unit depends on, with a change to a declaration
outside the client's group recorded or stated; the counting of a rebuild, a
recheck or a release in revisions 4 and 5 is withdrawn, and what the
pipeline does with the record is named as uncovered; the boundary named is
the client's unit apart from the declarations outside its group; the
self-contained and acquisition conditions and the falsifier name every unit
that holds such a declaration, where revision 5 named the whole interface's
alone; and no field says of a rebuild, a recheck or a release that it
stops or that it continues. The `transition` field is
triggered by a published whole interface and clients
outside the change, and withdraws no published interface; `checkability` by
the claim that what the pipeline builds a moved client's unit against
narrows to declarations that are not outside its group, which is a claim
of scope, with what the pipeline does with that record and the shared
implementation outside that boundary. The
stock-keeping near miss tests the obstruction (quality) condition, the only
clause it fails; the archive contrast tests the self-contained
(well-formedness) condition, a different fact. The evidence register holds
the record.

**Revision record.** Substantive revision 1, the first admitted text.
Substantive revision 2 integrates review k287. The first precondition
refuses only the case in which every client uses every operation, where
revision 1 also refused clients that use most of the interface (F1). Each
arm of the obstruction is confirmed, applied and checked on its own
evidence, where revision 1 asked every case for a replayed change; a change
may be recorded or stated, and an interface is written only for a group with
an obstructed client (F2). The contraindication for a boundary that
declarations do not reach names a copy of a small piece beside a division of
the provider, and says that neither dividing entry promises parts that
deploy apart, where revision 1 said that only the split serves it (F3). The
no-obstruction contraindication is stated by the fact, that no change forces
a rebuild, a recheck or a release the client would otherwise not have, where
revision 1 inferred it from one build and release step; the falsifier names
a recheck (F4). The first contraindication no longer says that shared state
fails the split's independence condition, which that entry does not state.
The positive case works both arms. Substantive revision 3 integrates review
k289. A group is the clients of one kind of use, and its operations are
every operation those clients call, where revision 2 also grouped the
clients whose rows match; the obstruction, the obligation and the
falsifiers are scoped to operations outside a client's group, and a client
that calls fewer operations than its group keeps a dependency on the rest
(F1). The check arm's confirmation strikes every operation that a check run
against the stand-in calls, for any purpose, where revision 2 struck only
set-up calls, and lists only what the stand-in has to supply (F2). The
verification benefit and the check falsifier use that same scope, where
revision 2's rejected any operation outside the group (F3). Preservation
states what its runs cover and leave uncovered, and no longer names one
cause for a difference (F4). The change arm discounts a change to a type
that the client's own group also names and a recheck caused by the client's
own checks; the falsifiers are stated by arm; and only a client with a
confirmed obstruction is moved by the application. Substantive revision 4
takes up the two findings of review k291, which revision 3 does not repair.
The check arm of the obstruction is withdrawn: a stand-in in a client's
checks that has to supply operations its group does not use admits no
client, the improvement check and its falsifier no longer count what a
stand-in supplies, the third signal is removed, and the case is named as
uncovered (F1). The Forces and the verification benefit claim a gain only
for a client moved on a confirmed obstruction, for whichever of a rebuild,
a recheck and a release the pipeline does to a client only for changes to
what it depends on, and name the reaches that stay, where revision 3
promised every moved client all three (F2). The route carries the
contraindication's condition that the client would otherwise not be
rebuilt, rechecked or released. The improvement check replays the
declaration alone, with the confirmation's discounts, where revision 3
replayed the cited change whole. The third discount is widened from a check
that calls the changed operation to any recheck that a check brings on
itself. A provider whose clients are all of one kind is named as uncovered.
In the positive case the export stays on the whole interface. Revision 4
is kept through an editorial edit by `client-interfaces-check-arm-k295`,
which integrates the second finding of review
`client-interfaces-check-arm-k294`: the verification benefit puts the
rebuild under the qualifier it already gave the recheck and the release,
and says that a pipeline which does one of the three to every client on
every change still does it to a moved one; the admission record's sentence
on `checkability` is qualified in the same way. No claim changed, since the
benefit already limited the gain to what the pipeline does to a client only
for changes to what it depends on. The review's first finding was real, and
revision 4 does not repair it. A rebuild or a release that the pipeline
makes follow from a check's own rerun was counted by the confirmation and
by the falsifier, though the third discount excluded the rerun and the
benefit excluded both, so such a release could confirm an obstruction that
the move leaves and then meet the falsifier. Substantive revision 5 repairs
it. A replay shows which actions follow a change and not what brought each
on. The obstruction precondition therefore names a second reading, of the
pipeline's rule for each action and of its record of dependencies, defines
a client's unit, and states one rule: an action counts where every chain to
it runs through the client's own dependency. That rule replaces the route's
condition that the client would otherwise not be rebuilt, rechecked or
released, and the three reaches of revision 4. Two of those are now what
the replay leaves out, a change in results and a change to a type that the
client's own group also names. The third, a recheck that a check brings on
itself, is one case of an action with a second chain, and what the pipeline
makes follow from such a rerun is another. The boundary named is the
counted action's, where revision 4 let a client be admitted on one action
and name the boundary of another. The Forces, the verification benefit and
the falsifier claim and test the actions that counted, and no others. The
acquisition condition and the falsifiers owed by any moved client are
stated for the client's unit, so that a fixture or a helper built in it, or
a unit it depends on, that names the whole interface is enabling work
before the move and a falsifier after it; the self-contained condition asks
the same of the units that hold a group interface's types. The improvement
check says what the replay after the move tests and what it leaves
uncovered. An action whose rule or record cannot be read, and a client
whose every action has a second chain, are named as uncovered. The Costs
name a check that calls an operation outside the group and what follows
from a rerun. In the positive case the pipeline's rules are stated, the
firmware's release is confirmed through its rebuild and its qualification,
and the bench check's rerun is one that never counted. Revision 5 is kept
through an editorial edit by `client-interfaces-replay-scope-k298`, which
integrates review `client-interfaces-replay-scope-k297` and adds only this
note. Both of that review's findings are real, and revision 5 repairs
neither. The client's own dependency reaches a type that only another
group's operation names, where a unit that the client's unit depends on
uses that type on its own account. The rebuild then counts, no step
removes that chain, and no falsifier owed by any moved client shows it, so
the Contracts' sentence that a moved client's unit depends on no other
declaration of the provider, and the improvement check's two reasons for a
counted action to recur, do not hold for it (F1). And an action with a
second chain need not go on after the move, as the no-obstruction
contraindication, the Forces, the verification benefit and the last
uncovered case say it does. Where that chain runs through another client
that also moves, the action stops, and a boundary that the obstruction
precondition records as unmet is met (F2). A consumer of revision 5 reads
those sentences with these limits. Substantive revision 6 takes up both
findings, and withdraws the counting in which they were found. The reviewer
of a repair that `client-interfaces-replay-scope-k298` drafted and
withdrew had shown the common root: the rule was read on the pipeline's
record, and the application changes that record, by splitting and retyping
units and by putting the declarations outside a client's group into the
other groups' interface units. The obstruction is now confirmed by two
facts, that the record shows the client's unit depending on a unit that
holds a declaration outside the client's group, and that a change to such a
declaration is recorded or stated. The result is that the record shows no
such unit after the move, and the improvement check's falsifier is that it
does. The replay is no longer a confirmation or a falsifier, and is kept
only as an observation from which nothing is claimed. The route, the
Forces, the verification benefit, the no-obstruction contraindication and
the improvement check say nothing of which rebuild, recheck or release a
change brings on; the last uncovered case of revision 5 is replaced by one
that names what the pipeline does with the record. The boundary named is
the client's unit apart from the declarations outside its group, where
revision 5 named a counted action's. The acquisition condition asks that
nothing built in the client's unit, and no unit that it depends on, name a
declaration outside the group, where revision 5 asked only that none name
the whole interface; so a helper that itself names a type outside
the group is enabling work before the move and is
shown by the falsifier after it (F1). The self-contained condition asks
that a group interface and its types sit in units that hold no such
declaration. The falsifiers owed by any moved client are stated for the
client's own code, and the record's reading is owed by a client moved on a
confirmed obstruction. The obstruction precondition defines a declaration
outside a client's group, with what an operation names, and the record,
which may be kept by hand; reads a client built as several units for each;
and calls a record that cannot be read unknown, where revision 5 treated
it as failed. A client whose unit names such a type for itself, and a unit
that holds clients of two groups, are named as uncovered where the
enabling work cannot be done. In the positive case the pipeline's record
is read before and after the move, the job identifier is moved to a unit
of its own, the firmware's release is its owner's reason and no claim of
the entry, and the export's obstruction is confirmed while its owner does
not accept a move. The contrast states its failure by what the search screen
would be built against. Revision 6 is kept through an editorial edit by
`client-interfaces-record-under-move-k301`, which integrates the one
finding, a minor one, of review `client-interfaces-record-under-move-k300`.
The Distinctions said, of a client that never calls an operation, what the
pipeline does to it when the operation's declaration changes. The
obstruction precondition and the uncovered case on what the pipeline does
with the record disclaim any such statement, and Martin's sentence says
only what may be necessary. The Distinctions now say that such a client
encodes nothing of the operation, as the Kinds considered already did, and
no more. No route, predicate, precondition, benefit, check or falsifier
changed. Revision 6 is kept through an editorial edit by
`smells-dependency-surface-k324`, which merged the catalogue-smells
register's CS-53, and the history-based pattern of its CS-55, as evidence,
with no alias, signal, contraindication, near miss, cost, route or relation.
Martin's sentence on fat interfaces is consistent with the Entanglement, on
a labelled reading, and no more. Yamashita's association between a
violation of the principle and the problems that developers reported is
adjacent evidence for the harm that the Entanglement describes, and measures
no move. *AntiPatterns*' split line by kind of element, a caution against
an endpoint for each stakeholder group, and Mo et al.'s rule for a
much-used file that changes often with its users as an observation for the
obstruction are recorded as not adopted. Two remedies, a slide's and Mo et
al.'s, are consistent with the mechanism, and no more. No claim changed. The evidence
register holds the record. Consumers identify this text by its
enclosing VCS commit or export digest.

**Agent premise.** Martin's cost is a human-era one in part: recompiling and
redeploying take time and coordination between teams. That cost is a
property of the build and the release process, and does not change with who
writes the code. An agent adds a cost the source does not name: it loads the
interface it works against, so a narrower interface is less to read and
offers fewer operations to call by mistake. Whether that reduces an agent's
errors is a hypothesis for the trials. An agent also writes interfaces
cheaply, which may invite an interface for each client, the outcome Martin
warns against. Whether a change reaches a client through a declaration or
through behaviour is a fact of the design, and does not change with who
edits it.

## Examples

**Invented positive case.** In the print shop above, the designer names
three kinds of use: managing the jobs in the queue, taking jobs to print,
and reading completed jobs for billing. The designer then tabulates the
queue's clients inside the shop. The consoles manage jobs, and between them
call submit, cancel and reorder. The controllers take jobs, and call
take-next, report-done and report-fault. The export reads completed jobs,
and calls completed-in-period. One console model never reorders. It manages
jobs, so the consoles are one group, whose operations include reorder. A
kiosk integration outside the shop uses
the published whole interface. The priority change to `submit` is a
recorded change to a declaration outside the controllers' group. The shop's
pipeline builds the controllers' code as the firmware's unit, with nothing
else in it. Its record shows that unit depending on the unit that holds the
queue's interface, with the job identifier and the job ticket beside it.
That unit holds `submit`, cancel, reorder, completed-in-period and the job
ticket, all outside the controllers' group, so the obstruction is
confirmed. The boundary is the firmware's unit apart from those
declarations. The change as it was made also
altered which job a controller is handed. That part is a change in what
take-next returns, which the controllers call, and it confirms nothing.
The record shows the export's unit depending on the same unit, and `submit`
is outside the export's group too, so the export's obstruction is
confirmed as well. Its owner does not accept a move. The export is
rebuilt, rechecked and released with every billing run, whatever has
changed, and its owner expects the same after a move. That reading of the
pipeline is the owner's, and the export stays on the whole interface. Its
checks run against a
hand-written stand-in, which has to supply the six operations of the other
two groups before it builds. That is no obstruction under this entry, and
gives no reason of its own. No change to a declaration outside the
consoles' group is recorded or stated, so no obstruction is named
for them, and they stay on the whole interface too. The queue's owner writes a
controller interface. It names the job identifier, which every group uses,
and not the job ticket, which only `submit` needs. The owner puts it in a
unit of its own, and moves the job identifier out of the whole interface's
unit into another, which holds nothing else. The queue
implements it,
and the whole interface, over the one implementation, which is not edited,
since the take and the cancellation still meet in it. The shop's start-up
unit, which is built outside the firmware's unit and which that unit does
not depend on, hands each controller the
controller interface. The whole interface is
published to the kiosk integration, so it stays. Read again after the
move, the record shows the firmware's unit depending on the controller
interface's unit and the job identifier's, and on no unit that holds a
declaration outside the controllers' group. That is the result this entry
claims. The firmware's owner accepted the move for the sake of its
release. In this shop the firmware is rebuilt when a unit that its unit is
recorded as depending on has changed, qualified after every rebuild and
released after every qualification. That reading of the pipeline is the
owner's, and the entry neither makes nor checks it. Nor does the entry say
anything of a bench check that drives a controller and a console together,
or of what the pipeline makes follow from it. A later
change to how a job cancelled
in mid-print is reported alters the faults the controllers see. It reaches
them through the implementation, and the entry claims nothing about it.

**Invented contrast.** An invented document archive offers one interface.
A search screen uses it to find and fetch records, and a retention job uses
it to mark records for disposal and purge them. A parameter added to the
purge operation is a recorded change to a declaration outside the search
screen's group, and the pipeline's record shows the search screen's unit
depending on the unit that holds the archive's interface, so the
obstruction holds, unlike the near miss.
But the fetch operation returns a record type whose declaration includes the retention schedule, with its disposal class
and hold orders, which only the retention operations need. A search
interface would name that type, so the search screen would still be built
against declarations that only the retention operations need. The fact that fails is
the self-contained condition. Give the search screen a view of the record
without the retention fields first, or leave the one interface.
