---
id: place-a-responsibility-with-the-data-it-uses
substantive-revision: 5
title: Place a responsibility with the data it uses (move function, move field)
kind: redraw
entanglements: [shared-decision]
origin: adapted
lifecycle: active
trial: untested
admission: self-admitted
aliases: [move function, move method, move field, move behavior close to data, move logic from service to entity]
conditional: [requirement, transition]
---

# Place a responsibility with the data it uses

Adapted from candidate CM-02 of the catalogue-moves mining register
(`docs/research/catalogue-moves-a.md` in the Grove repository), which read
Fowler's *Refactoring* through its cards and open chapters, Demeyer, Ducasse &
Nierstrasz's *Object-Oriented Reengineering Patterns* (OORP) and Schwentner's
*Domain-Driven Refactorings* in full, and the Haskell, architectural, API and
database refactoring catalogues it names. Fowler and the database catalogue
are summarise-only, the *Interface Refactoring Catalog* is CC BY-ND and OORP is
CC BY-SA, so this entry summarises them and quotes only the register. The
cases below are invented. They are not executions or results. Selection comes
first: read the route, its preconditions and the near miss before the
application. The [guide](guide.md) owns the vocabulary, questions and
counter-move rules that this entry answers to.

A responsibility sits in one unit, its holder, but belongs by the data it uses
with another existing unit, its owner. In the behaviour form, an operation of
the holder computes its result from the owner's representation, reading or
writing it rather than using operations the owner offers in its own terms, and
the move takes the operation to the owner (Fowler's Move Function, OORP's Move
Behavior Close to Data). In the datum form, a stored datum of the holder is
read and written mostly by the owner's behaviour, and the move takes the datum
to the owner (Fowler's Move Field). Either way, both units know that
representation before the move, and a change to it changes both; afterwards
one does. Both units stay; one responsibility changes owner. Other parties
that read the same representation are not changed by the move and still know
it.

Where the responsibility's old location stays published beside the new one,
the move keeps every promise. Where it is removed from a published interface,
consumers lose an element they were promised. That branch earns no
preservation credit, and proceeds only once its
[requirement change](#requirement-change) record is complete.

## Selection

**Entanglement.** A responsibility reads another unit's data to compute its
own result, and the unit whose data it reads often offers little more than
access to that data. Fowler's feature-envy remedy: "The function clearly wants
to be with the data, so use Move Function (198) to get it there." OORP's data
container: "Data containers offer only accessor methods or public instance
variables, and not real behavior, forcing clients to define the behavior
themselves instead of just using it." (L109). Schwentner: "If a piece of domain
logic operates only on one entity and forces that entity to expose its data,
it might make sense to move it down into the entity." (Move Logic from Service
to Entity). All via the register, CM-02.

### Route: shared-decision

**Choose when:** A named responsibility sits in one existing unit (the holder)
and belongs, by the data it uses, with another existing unit (the owner), in
one of two forms. In the behaviour form, an operation of the holder reads or
writes the owner's representation, rather than only using operations the
owner offers in its own terms; it computes its own result from that data,
rather than only passing on the result of an operation reached through the
owner; it uses the owner's data more than the holder's; and it can be stated
as an operation of the owner, in the owner's terms, without naming the holder,
in code the change can alter. In the datum form, a stored datum of the holder is
read and written mostly by the owner's behaviour; the holder is the datum's
authoritative source, not a copy of a source held elsewhere; the datum
shares no invariant with data that stays in the holder; and, where the owner
depends on the holder for anything else, no behaviour that stays in the holder
reads or writes the datum. In either form, the
changes that occur, recorded or stated as scenarios, vary the data together
with the responsibility, rather than adding or varying operations over data
that stays the same; and every party that uses the responsibility (for a
datum, every reader and writer, the holder's remaining behaviour included) can
reach it at the owner within its latency and availability bounds. Check [the
preconditions](#conditions), especially the representation-use,
compute-not-relay, owner's-terms, change-axis and no-cycle conditions.

**Predicate origin:** adapted. **Evidence:** [Evidence](#evidence), mechanism
claim. The before-condition and the two forms are Fowler's Move Function and
Move Field, OORP's Move Behavior Close to Data and Schwentner's Move Logic from
Service to Entity, via the catalogue-moves register (CM-02). The change-axis
condition applies Fowler's rule of thumb together with his stated exceptions;
the more-than-its-holder condition follows OORP's parameter trade-off; the
code-the-change-can-alter condition follows OORP's list of classes that keep
their legacy form; the authoritative-source condition follows Ambler &
Sadalage's competing move. Reading the used representation as a decision that
both units know, the compute-not-relay, owner's-terms, no-shared-invariant and
no-cycle conditions, and the consult-the-owner condition are our synthesis.

**Routing answer:** yes.
**Question revision:** 2.
**Routing rationale:** the `shared-decision` question asks whether all
affected parties can consult one runtime decision owner within the required
latency and availability bounds. The affected parties are those that use the
responsibility: in the behaviour form its callers, and in the datum form the
datum's readers and writers. After the move each consults the owner, which
holds the responsibility with the data it uses, so the move needs `yes`. In
the behaviour form the holder already reads the owner's data, and in the datum
form the owner's behaviour is already the datum's main user, so `no` is rare.
It arises where a caller, or a remaining reader in the holder, cannot reach
the owner within its bound, as when the holder works on a local copy the
owner cannot serve in time, or a call carrying the holder's data breaks a
caller's bound. Then the responsibility is not moved, and the holder is listed
as still knowing the representation. The answer does not tell this move from
its inverse, moving a responsibility out of the owner, which also needs
parties that can reach the owner. The representation-use condition does: a
responsibility that uses only operations the owner offers in its own terms,
or a datum used mostly by its holder, fails it.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

**Boundary effect:** separates the responsibility from its holder. Before, the
holder owns it together with its other responsibilities. Afterwards, the owner
holds it with the data it uses, and the holder, or the holder's callers, ask
the owner for it. A responsibility under one owner is separated from that
owner, so the current-unit regroup alternative is owed. The groupings searched
are these:

- **Nominated regroup:** join the holder and the owner into one unit. The
  representation and every responsibility that uses it then sit with one
  owner, and nothing moves between units.
- **Recorded, not nominated:** joining the owner with the holder's callers. The
  callers are several, with reasons of their own, and the join would give the
  owner all of them.
- **Unsearched:** groupings beyond the holder, the owner and the callers.

See [Relations](#relations).

<a id="conditions"></a>
### Conditions and route scope

The route above is this entry's only tag; every condition applies to it.

**Signals:**

- `shared-decision`: a change to one unit's data layout, such as a unit of
  measure or a field split in two, changes an operation in another unit that
  computes from that data (feature envy).
- `shared-decision`: a unit offers only accessors or public fields, and its
  clients each compute their own results from its data (a data container).
- `shared-decision`: a field of one unit is read and written mostly by another
  unit's operations, and a change to either changes both.

| Precondition | Type | Evidence needed; enabling work if absent |
|---|---|---|
| The form, the responsibility, its holder and its owner are named. In the behaviour form, the responsibility reads or writes the owner's representation, not only operations the owner offers in its own terms. In the datum form, the owner's behaviour reads and writes the datum more than the holder's does | Well-formedness | Trace each access and count them. A behaviour that already uses only the owner's operations does not know the representation: moving it in grows the owner's interface and removes no knowledge. That is the inverse's case, which keeps a responsibility outside so that it stays independent of the representation (HaRe, via the register) |
| In the behaviour form, the responsibility computes its own result from the owner's data | Well-formedness | State what it does with the data it reads. A responsibility that obtains a part of the owner and calls an operation that part offers, passing the result on as given, computes nothing: that is [hiding a delegate behind its server](entry-hide-a-delegate-behind-its-server.md), whose predicate requires exactly that case |
| In the behaviour form, the responsibility can be stated as an operation of the owner, in the owner's terms, without naming the holder | Well-formedness | Write the operation's name, parameters and result in the owner's vocabulary, such as dimensional weight for a divisor rather than the checkout's shipping line. If it can be stated only in the holder's vocabulary, as with a storage mapping or a screen's fields, the representation is the holder's subject, not the owner's hidden decision; leave it. By our reading, the mapping and configuration classes that OORP keeps in their legacy form (L225–233, via the register) are such cases |
| The owner's code can take the responsibility | Well-formedness | Confirm that the owner is not generated code, a library's class or otherwise outside the change (OORP, L225–233, via the register). Where it is, the responsibility stays with its holder or goes to a unit the change owns |
| In the behaviour form, the responsibility uses the owner's data more than the holder's | Quality | Count its accesses to each. The holder's data it needs becomes parameters of the owner's operation. Where it needs much of it, OORP's trade-off applies: those parameters "will make the interface of the provider more complex and introduce explicit dependencies from the provider to the client." (L206, via the register). Weigh that dependency and name it if accepted, or regroup |
| The changes that occur vary the data together with the responsibility | Quality | Cite the recorded changes, or the stated change scenarios, and classify each: does it vary the representation and the responsibility together, or does it add or vary operations over a representation that stays? Every change to a representation touches its readers, so a change that merely would touch the responsibility is not this evidence. Fowler's rule of thumb is "to put things together that change together.", and he names Strategy and Visitor as its exceptions (via the register): where the changes that occur add operations over a stable structure, the condition fails. An unsupported prediction makes this a probe candidate |
| In the datum form, the holder is the datum's authoritative source, and the datum shares no invariant with data that stays | Preservation | Name the datum's source. Where another unit already holds the authoritative value, the holder's datum is a copy, and moving it makes another copy: [derive it from the authority](entry-derive-redundant-state.md) instead (Use Official Data Source). List every invariant over the datum; one it shares with fields that stay in the holder would span two units afterwards, a `split-invariant` concern: [one consistency unit per invariant](entry-one-consistency-unit-per-invariant.md) comes first |
| In the datum form, where the owner depends on the holder for anything else, no behaviour that stays in the holder reads or writes the datum | Well-formedness | List every dependency of the owner on the holder, and every holder operation that stays and uses the datum. After the switch each such operation reaches the datum at the owner, so the holder depends on the owner, and with the owner's dependency on the holder the two form a cycle that removing the old accessor does not break. Enabling work: move that behaviour to the owner as well, by the behaviour form where it meets that form's conditions; remove the owner's dependency on the holder first; or regroup the two units. Otherwise leave the datum where it is: the entry supports no state with that cycle |
| Every party that uses the responsibility can reach it at the owner within its latency and availability bounds | Well-formedness | For each caller, reader or writer, state its bound and whether the owner is available whenever it needs the responsibility. In one process the call is usually negligible; across a network or into a database it is another exchange, or one fewer. This is the route's `yes` answer. Where any party's bound fails, the responsibility is not moved: the entry supports no state in which the holder and the owner each carry it for different parties |
| Each party gets from the owner what it got from the holder, including failures | Preservation | Compare each caller's results and failures, or each reader's values, before and after on the same inputs. An owner operation that validates, caches or translates differently from the holder changes what the caller observes. A stored datum moves through a separate state move with its own transition |
| The owners of the holder and the owner accept the move, and removing a published form is authorised, the old location going forward, the owner's operation or datum location going back | Authority | Name both owners. Where the responsibility is published at the holder, the holder's owner decides whether it goes; where the owner's operation or the datum's new location was published, the owner's owner decides whether recovery withdraws it; and the [requirement change record](#requirement-change) is completed first on that branch |

**Contraindications and alternatives.**

- **Hiding the decision.** In the behaviour form, every case this entry admits
  also meets [hiding a changeable decision](entry-hide-a-changeable-decision.md)'s
  predicate as written: the holder and the owner are two units that encode the
  owner's representation, and the change-axis and owner's-terms conditions are
  hiding's change-axis and specification conditions. A datum case can meet it
  too. The moves differ in result and in the obligations they leave. Hiding
  ends when no party outside the owner reads the internal representation:
  readers use the owner's operations, and a reader of a published form may
  keep it through an adapter the owner keeps beside its interface, a stopping
  state hiding's Transition field supports, while the internal representation
  changes behind it. This move ends when one responsibility has moved, with
  every other reader listed as still knowing the representation. A reader
  outside the change therefore does not make hiding unreachable, and a reader
  that needs the published form does not need the internal one. Choose by the
  obligations the parties accept. Hiding needs the owner's maintainer to
  take an interface for every reader and to keep the adapter for each
  published reader while it stays, and each reader's owner to accept the
  owner's operations or the adapter (hiding's authority precondition). Where
  they accept, apply hiding, of which moving a computing site's
  responsibility is Application step 4 at that site. Where the owner declines
  the adapter or a reader's owner declines the new interface, hiding's result
  is not reached, and this move stands on its own, with those readers listed.
- **Splitting the holder.** An envious holder that also changes for reasons of
  its own can meet [splitting by reason for
  change](entry-split-by-reason-for-change.md)'s predicate as written. The split
  puts the responsibility in a new unit, which still reads the owner's
  representation; this move puts it where the representation is. Where an
  existing unit holds the data the responsibility uses and can take it (the
  owner's-terms condition), this move; where the responsibility uses no other
  unit's data, the split. OORP's god class does both, one responsibility at a
  time.
- **A cycle.** If the holder and the owner lie on a dependency cycle and the
  move removes an edge of it, [move a responsibility to break a
  cycle](entry-move-responsibility-to-break-a-cycle.md) applies as well where
  its own predicate holds. That entry names the owner by its own owner rule,
  not by the data a responsibility uses, so its owner need not be the unit
  whose data the responsibility uses. Where both
  predicates hold and that entry puts the responsibility in the unit whose
  data it uses, the two are one move, and that entry adds the acyclicity
  check.
- **Operations over a stable structure.** If a family of operations over a
  stable structure is what changes, keep the operations apart from it. Fowler
  names the exceptions to his rule: "From the Gang of Four [gof], Strategy and
  Visitor immediately leap to mind." OORP gives the Visitor pattern as keeping
  behaviour apart from data on purpose (L229). Both via the register. The
  change-axis condition fails in this case.
- **An authoritative source elsewhere.** If another unit already holds the
  authoritative value of a datum, do not move the copy; [derive it from the
  authority](entry-derive-redundant-state.md), which carries Ambler &
  Sadalage's Use Official Data Source as an alias. They name it as the true
  refactoring, rather than Move Column, where another database is the official
  repository (ch. 3, via the register, CM-02).
- **Navigation to an offered operation.** In the behaviour form, if a client
  reaches a service by navigating from a server to its delegate and uses the
  delegate's operation as it is offered, [hide the delegate behind its
  server](entry-hide-a-delegate-behind-its-server.md). The compute-not-relay
  condition fails for that client. The datum form has no such condition, and
  the server's stored reference to its delegate can meet both predicates: a
  client that mostly reads and writes the reference could take it, or the
  server could keep it and offer the service. The predicates overlap there;
  choose by who else uses the relationship. Where the server's remaining
  behaviour or another navigating client uses it, hide the delegate, so the
  server stays its one owner. Where no party but the client uses it, and the
  server holds it only to be navigated through, move the datum to the client.
- **Units that change as one.** If the holder and the owner change together
  for most changes, or the holder has no role of its own once the
  responsibility leaves, consider [merging units that change
  together](entry-merge-units-that-change-together.md), and that entry's whole
  predicate decides: at least one of its two-sided tests met by a recorded
  observation or a stated scenario, the reason the units were separated no
  longer holding, with no isolation, trust, scaling or independent-ownership
  need keeping them apart, no other consumer depending on them staying apart,
  and a merged unit that joins no larger coupled cluster. Changing together is
  one of those tests. A holder with no role of its own is not one, unless every
  operation it keeps only forwards to the owner's, and neither fact shows that
  nothing keeps the units apart.
- **No home the change can alter.** If the owner is generated, a library's, or
  a configuration or mapping class, or the representation is what the holder
  displays or stores, leave the responsibility where it is.

**Near miss.** An invented document tool keeps a document tree of sections,
paragraphs and tables, and five exporters: HTML, print, plain text, word count
and an accessibility check. Each exporter walks the tree and computes from the
nodes' fields. A designer sees feature envy, since every exporter uses the
tree's data more than its own, and proposes moving each exporter's per-node
code into the node types. Several exporters' needs, such as a paragraph's word
count or whether a table has a header row, can be stated in the nodes' own
terms, so the owner's-terms condition holds for them. It looks like the
entanglement: behaviour that computes from another unit's data. But the
tree's history shows the node types unchanged for years, and every recorded
change added or altered an exporter. After the move, each new exporter would
add an operation to every node type, so one change would land on all of them.
The distinguishing fact is the change-axis condition, which the history
fails: the operations vary and the structure does not. Keep the exporters
apart, the Visitor exception Fowler and OORP name.

**Forces.** The responsibility and the data it uses sit in one unit, so a
change to that representation lands on the owner and not on the holder. The
owner's interface grows by one operation for each responsibility it takes. The
*Interface Refactoring Catalog*: "Separation of concerns tends to make changes
smaller, but also adds to the amount of dependencies between system parts."
(Move Operation, via the register). A responsibility that also needs the
holder's data gives the owner parameters, and possibly a dependency on the
holder (OORP, L206). Placing a function inside a representation's owner gives
it direct access and efficiency; placing it outside makes it independent of
the representation (HaRe, via the register). Other parties that read the same
representation still know it: the move counts one party, not all of them.

## Application

1. The designer names the form, the responsibility, its holder, the data it
   uses and the unit that owns that data, and lists every party that uses the
   responsibility with each one's latency and availability bound.
2. In the behaviour form, the designer states the responsibility as an
   operation of the owner, in the owner's terms, and lists the holder's data it
   needs as parameters. A responsibility that cannot be stated without the
   holder's vocabulary stays where it is. In the datum form, the designer names
   the datum's source, its readers and writers (the holder's remaining
   behaviour included), every invariant over it, and every dependency of the
   owner on the holder.
3. The designer takes the reader inventory: every other party that reads the
   same representation, whether it is inside the change, whether it needs a
   published form, and whether its owner would accept the owner's operations or
   an adapter the owner keeps for that form. If every reader's owner and the
   owner's maintainer accept, the designer considers hiding the decision, of
   which this move is one step.
4. In the behaviour form, the owner gains the operation, and the holder's
   version becomes a forwarder that calls it: Fowler's sequence, "Once the new
   function fits its home, I take the original function and turn it into a
   delegating function so it calls the new function." (ch. 1, via the
   register). Results are compared before and after. In the datum form, every
   write to the datum is first made through one write operation at the holder,
   the persistence seam the state move's write-path precondition asks for; the
   stored datum then moves by that separate state move, after which the owner
   offers the datum's read and write operations (see the Transition field).
5. Callers move to the owner's operation one at a time, with their results
   compared; for a datum, its readers and writers, the holder's remaining
   behaviour included, move to the owner's read and write operations. Where the forwarder was never published, it is then inlined and
   removed. Where it was published, it stays until the requirement change
   record authorises its removal; OORP removes or deprecates it (L178, via the
   register).
6. The designer records the other parties that still read the owner's
   representation, so that the move is not credited with removing their
   knowledge, and names any dependency of the owner on the holder that the
   parameters introduced.

**Transition (conditional field).** Consumers outside the change use the
responsibility at its holder.

In the behaviour form, add the owner's operation and turn the holder's version
into a forwarder, changing nothing else. The forwarder depends on the owner,
which the holder already did when it read the owner's data. The supported
stopping states are the forwarder beside the owner's operation, and the
owner's operation alone once the holder's owner decides to retire the old
location. The consumer inventory says who must move, not whether a record is
owed. For a published location, removal waits for the requirement change
record and its owner's decision, whether or not a known consumer still calls
the holder's version.

In the datum form, the stored datum is moved as stored state, not only as
code: Ambler & Sadalage's Move Column keeps a synchronisation trigger between
the old and new columns and gives the old one a drop date (ch. 3 excerpt, via
the register), and [dual write, backfill and
switch](entry-dual-write-backfill-and-switch.md) owns that sequence. Its
write-path precondition asks for one seam that every write passes; here that
is the datum's write operation, at the holder until the switch. That
precondition moves storage writes, not callers' assignments, so this move
names the write operation and migrates each writer to it. Until the switch,
the owner reads and writes the datum through the holder, as its behaviour did
before. After the switch, the owner stores the datum and offers its read and
write operations, and every writer outside the owner, the holder's remaining
behaviour included, writes only through the owner's write operation, directly
or through an accessor that forwards to it. Read
and write accessors left at the holder for consumers outside the change
forward to the owner's operations, and holder behaviour that still uses the
datum calls them too, so the holder then depends on the owner. Where the owner
still depends on the holder for anything else, each such edge would make a
cycle. The preconditions exclude holder behaviour that still uses the datum,
since removing an accessor does not remove its edge; consumers move to the
owner's operations before the switch, the accessors are removed with it, and
there is no forwarding stopping state, as [moving a responsibility to break a
cycle](entry-move-responsibility-to-break-a-cycle.md) states for its
forwarders. Where the owner does not depend on the holder, the supported
stopping states are the accessors beside the datum at its new holder, and the
datum alone once the holder's owner decides to retire the accessors, by the
same rule: a published accessor is removed only on the requirement change
record and its owner's decision, whether or not a known consumer remains.

In both forms, the holder's owner is the temporary owner of the forwarder or
accessor and decides when it retires; the consumer inventory shows who must
move first, and an empty inventory does not by itself authorise removing a
published one.
[Expand, migrate, contract](entry-expand-migrate-contract.md) owns that
sequence and its gate.

<a id="requirement-change"></a>
**Requirement change (conditional field).** Mandatory when the move drops an
element of the holder's published interface: the operation, or the field,
at its old location. It is mandatory too when recovery drops what the forward
move published: the owner's operation, or the datum at its new holder, even
while the original location stays offered and every known caller can return.
It is mandatory even when every known consumer of that element is inside the
change or none is known, since the promise was published whoever currently
uses it. Where the element was never published, in the old location or in the
new, record that finding instead and leave the rest empty. Keep the record with the
campaign's requirement record, apart from the decomposition work, so that
dropping an element does not pass for a simplification.

- **Current promise:** the holder's published interface, including the
  operation or field at its old location and what it guarantees; on recovery,
  the owner's published operation, or the datum's published new location.
- **Proposed revision:** the owner's operation, or the datum at its new
  holder, with the old location named as dropped; on recovery, the holder's
  operation with the owner's, or the datum's new location, named as dropped.
- **Classification:** whether the old location is a required user outcome, an
  external compatibility constraint, an incidental choice or a proposed
  revision, and the evidence. Any still-published promise needs its contract
  owner's decision, even if labelled incidental. Only an evidenced
  never-published incidental choice, or an authorised revision, lets this
  branch proceed. An owed never-published outcome still needs its accounting
  and its owner's approval for a drop.
- **Affected consumers:** each known consumer of the old location, and
  whether the owner meets its need within its bound; on recovery, each
  consumer of the owner's operation or datum; or the finding that none is
  known, which does not retract the promise.
- **Authorising owner:** the party who owns the holder's published interface,
  or, on recovery, the owner's published interface, and the recorded
  decision. The branch stays a proposal until that decision exists.
- **Alternatives that keep the promise:** keep the forwarder or accessor at
  the old location; on recovery, keep the owner's operation or the datum's
  new location offered, as a forwarder to the holder; or leave the design as
  it is. Register these as alternatives before the revision is chosen.

## Result

**Contracts.** In the behaviour form, the owner offers the responsibility as an
operation stated in its own terms, and performs it with the representation it
holds; any data from the holder arrives as parameters, and any dependency of
the owner on the holder that they introduce is named. A migrated caller calls
the owner, and the holder no longer reads or writes that part of the owner's
representation for this responsibility. In the datum form, the datum has one
holder, the owner, which stores it, guards every invariant over it and offers
the operations through which every read and write reaches it; a writer
elsewhere, the holder's remaining behaviour included, calls the owner's write
operation. Where the owner depended on the holder, the holder no longer uses
the datum, so no cycle forms between them. While a
forwarder or accessor stays, the holder keeps its published interface. Where
the old location was removed, the requirement record names it and who
authorised it.

**Preserved obligations.** Preserve every party's results, failures and
values, the moved datum's meaning, and every published element while it
exists.

| Obligation | Disposition and discharger | Check |
|---|---|---|
| Know the owner's representation, for this responsibility | Moved from the holder to the owner, which knew it already. Unchanged for every other party that reads the same representation, including the holder's other responsibilities | A change to the representation, released without changing the holder for this responsibility once its forwarder is gone; the other parties that read the changed part still change, and are listed, not credited as isolated |
| Perform the responsibility for its callers | Moved from the holder to the owner's operation | Each caller's results and failures, compared before and after on the same inputs |
| Supply the holder's data the responsibility needs | Introduced for each caller, as parameters of the owner's operation | The owner's operation names its parameters; a dependency of the owner on the holder that they introduce is named in the record, not hidden |
| Keep the forwarder or accessor in step | Introduced for the holder's owner while it stays | A change to the owner's operation or datum, with the forwarder or accessor updated in the same change |
| Store a moved datum, take its writes and guard its invariants | Moved to the owner, which offers the datum's write operation. Each party that writes the datum stays a writer, now by calling that operation, and each party that reads it keeps knowing it, now against the owner | The datum's writers, listed before and after; after the switch, no write reaching the datum except through an operation the owner offers |
| The responsibility at its old location | Unchanged while the forwarder or accessor stays. Where removed from a published interface, dropped, on the owner's recorded authorisation, with no preservation credit | The requirement record and the owner's decision; the consumer inventory scopes who is affected, not whether a record is owed |
| The owner's operation, or the datum at its new holder | Kept while offered. Where recovery removes a published one, dropped, on its owner's recorded authorisation, with no credit from callers having returned to the holder | The requirement record and the owner's decision; the consumer inventory scopes who is affected, not whether a record is owed |

**Costs and failure modes.** The owner's interface grows by an operation for
each responsibility it takes, and each depends on the owner's data. A
responsibility that needs the holder's data adds parameters, and possibly a
dependency of the owner on the holder (OORP, L206). Direct access inside the
owner gives up representation independence (HaRe). Separation "adds to the
amount of dependencies between system parts" (*Interface Refactoring Catalog*,
via the register). A moved datum's accessors at the old holder, and holder
behaviour that still uses the datum, add a dependency on the new holder. Applied where the changes add operations over a
stable structure, the move makes each such change land on every unit of the
structure.

## Check and recovery

Check **preservation** by calling each caller's operation before and after the
move on the same inputs, including the responsibility's failure cases, and
comparing results and failures. For a moved datum, compare its value at the
old and the new holder during the transition. These are proposed checks, not
results.

Check **improvement** by making a change to the owner's representation after
the callers have moved and the forwarder is gone, and confirming that the
holder did not change for this responsibility, while listing the other parties
that did. In the parcel case, changing the parcel's dimensions from
centimetres to millimetres changes the parcel and the carrier manifest, and
not the checkout; that is the expected result, and the manifest's change is
not a falsifier. Falsifiers are a change to the representation that still
changes the holder for this responsibility once the forwarder is gone; a
dependency of the owner on the holder that the record did not name; an owner
operation whose name makes sense only to its one caller; and, for a moved
datum, a write that reaches it after the switch other than through an
operation the owner offers, or a dependency cycle between the holder and the
owner that the move created; and a published owner's operation, or datum
location, removed in recovery with no requirement record because every
known caller had returned.

**Inverse/recovery.** While the forwarder stays, callers move back to the
holder and the owner's operation is removed, once its owner has decided and
the requirement record's recovery branch is complete where that operation was
published; the *Interface Refactoring
Catalog* says of its API-scale form, "The refactoring Move Operation reverts
itself" (via the register). After the old location is removed, restoring it is
a contract change for consumers that moved. A moved datum goes back by another
state move, which withdraws its new location under the same record where that
location was published. The directed inverse moves a responsibility out of the owner to a
client of its operations, where it can be stated through them, which HaRe
gives as the other direction of one refactoring (named unlinked, below).

<a id="relations"></a>
## Relations

Targets without admitted entries are deliberately named, unlinked
alternatives.

| Type | Target | Condition and reason |
|---|---|---|
| `alternative-to` | Baseline: leave as is | The changes that occur do not vary the data with the responsibility, the owner cannot take it, a party cannot reach the owner within its bound, or the representation is the holder's subject |
| `alternative-to` regroup | [Join the holder and the owner: merge units that change together](entry-merge-units-that-change-together.md) | The holder and the owner change together for most changes, or the holder has no role of its own once the responsibility leaves, which nominate the merge for comparison; where that entry's whole predicate holds for them, nothing then moves between units, and these facts do not settle its reason, consumer or cluster conditions |
| `alternative-to` | [Hide a changeable decision](entry-hide-a-changeable-decision.md) | Every party that reads the owner's representation, inside the change or outside it, can take the owner's operations or an adapter the owner keeps for a published form, and the owner's maintainer and each reader's owner accept them; moving a computing site's responsibility is then hiding's step at that site. The predicates overlap; the obligations the parties accept choose |
| `alternative-to` | [Split by reason for change](entry-split-by-reason-for-change.md) | The holder changes for several reasons and the responsibility uses no other existing unit's data it could join: split it into a new unit instead |
| `composes-with` | [Move a responsibility to break a cycle](entry-move-responsibility-to-break-a-cycle.md) | The holder and the owner lie on a dependency cycle that the move removes an edge of, and that entry's own predicate holds, its owner rule included: both apply, and that entry adds the acyclicity check |
| `alternative-to` | [Derive redundant state](entry-derive-redundant-state.md) | Another unit already holds the datum's authoritative value: use it (Use Official Data Source) rather than move the copy |
| `alternative-to` | [Hide a delegate behind its server](entry-hide-a-delegate-behind-its-server.md) | In the behaviour form, the client reaches a service by navigation and uses the delegate's operation as offered, rather than computing from the delegate's data. In the datum form, where both predicates hold for the server's reference to its delegate, the server's remaining behaviour or another navigating client uses that relationship |
| `alternative-to` | Keep the operations apart from the structure (Visitor or Strategy; unlinked) | The changes that occur add operations over a stable structure, so each new operation would change every unit of the structure |
| `inverse-of` | Move the responsibility out of the owner, to a client of its operations (HaRe's outside direction; unlinked) | The responsibility can be stated through the owner's published operations, and independence from the representation is worth the direct access it gives up |
| `composes-with` | [Expand, migrate, contract](entry-expand-migrate-contract.md) | Consumers outside the change use the responsibility at its holder: the owner's operation or datum is the expand step, and removing the holder's forwarder or accessor is the contract step, with its owner and gate |
| `composes-with` | [Dual write, backfill and switch](entry-dual-write-backfill-and-switch.md) | A stored datum moves to a new holder while its writers run |

## Evidence

**Origin.** Adapted from Fowler's Move Function and Move Field, OORP's Move
Behavior Close to Data and Schwentner's Move Logic from Service to Entity, via
the catalogue-moves register's CM-02, with the catalogues' own trade-offs and
transitions. The routing predicate, preconditions, near miss, cases,
application steps and field structure are our synthesis. They are not
quotations or claims that the cited authors endorsed this entry. No source
code, diagram or long passage is reproduced, and no source's wording is
adapted.

| Claim | Support and limits |
|---|---|
| A responsibility that works on another unit's data belongs with that data | Fowler, Feature Envy: "The function clearly wants to be with the data, so use Move Function (198) to get it there." (*Refactoring* 2nd ed. ch. 3; open excerpt). OORP: "Data containers offer only accessor methods or public instance variables, and not real behavior, forcing clients to define the behavior themselves instead of just using it." (Move Behavior Close to Data, L109). Schwentner: "If a piece of domain logic operates only on one entity and forces that entity to expose its data, it might make sense to move it down into the entity." (Move Logic from Service to Entity). Via the catalogue-moves register, CM-02 (A: the authors' assertion; OORP's example is worked, Schwentner's example sections are empty). Supports the entanglement, the signals and the representation-use condition |
| Put together what changes together; Strategy and Visitor are the stated exceptions | Fowler: "The fundamental rule of thumb is to put things together that change together." and "From the Gang of Four [gof], Strategy and Visitor immediately leap to mind." (ch. 3 Feature Envy). OORP gives the Visitor pattern as keeping behaviour apart from data on purpose (L229). Kerievsky's Move Accumulation to Visitor is, by the register's reading, the stated exception (§5.1; name only). Via the register, CM-02 (A). Supports the change-axis condition, the contraindication and the near miss. Stating the rule's exceptions as a change axis (operations varying over a stable structure) is our synthesis |
| The old location becomes a forwarder, then goes | Fowler: "Once the new function fits its home, I take the original function and turn it into a delegating function so it calls the new function." (ch. 1), after which the delegating function is inlined. OORP: create the method in the provider, call it from the client, then "remove the old method from the client or deprecate it." (L178). Via the register, CM-02 (A). Supports Application steps 4 and 5 and the Transition field. Schwentner's page lists the first step backwards ("Copy the method from entity to service."); the register reads the rest of its steps as showing the intended direction, and this entry does not copy that step |
| Afterwards, the data's owner provides the behaviour | OORP: "Data containers are converted to service providers with clear responsibilities." (L192). OORP's Eliminate Navigation Code applies this move one level of navigation at a time, with the regression tests run after each level (L508, L511), and states that "Chains of dependencies between classes are eliminated, so changes in classes at the lowest level will impact fewer clients." (L524). Via the register, CM-02 and CM-03 (A). Supports the contracts and the improvement check, limited to the migrated callers: other readers of the representation still change |
| A responsibility that also uses the holder's data gives the owner parameters and a dependency | OORP: "If the moved behavior also accesses client data, turning these accesses into parameters will make the interface of the provider more complex and introduce explicit dependencies from the provider to the client." (L206). Via the register, CM-02 (A). Supports the more-than-its-holder condition, the parameter obligation and a falsifier |
| Some classes keep their legacy form | OORP names generated classes, library classes, configuration classes and mapping classes as cases where the legacy solution stands (L225–233; the register's summary, not a quotation). Via the register, CM-02 (A). Supports the code-the-change-can-alter condition. Reading mapping and configuration classes as cases where the representation is the holder's subject, for the owner's-terms condition and the contrast, is ours |
| Inside or outside the representation's owner is a trade-off with two directions | HaRe's Inside or Outside the ADT gives both directions with their conditions. Moving a function out: "This has the effect of making flatten independent of the representation"; and "The left-hand code allows more efficiency, and direct access to the representation, whereas the right-hand code has the advantage of being representation-independent." Via the register, CM-02 (A; full access). Supports the forces, the representation-use condition and the unlinked `inverse-of` row. Where the responsibility moved out is one caller's task, [generalising an interface shaped by one caller](entry-generalise-an-interface-shaped-by-one-caller.md) is the admitted move in that direction, under its own predicate. The `inverse-of` row stays unlinked: its condition, any client and independence from the representation, is wider than that predicate |
| Moving an operation between API endpoints can be undone, and adds dependencies | The *Interface Refactoring Catalog*'s Move Operation: "The refactoring Move Operation reverts itself"; "Separation of concerns tends to make changes smaller, but also adds to the amount of dependencies between system parts."; and "Test whether the source and the target endpoint still meet their contracts (both functional and non-functional characteristics)." Via the register, CM-02 (A; CC BY-ND, so summarised and briefly quoted). Supports the recovery, the forces and the preservation check. **No alias:** the register records no before-condition or smell for Move Operation, so its name does not show the driver |
| A stored datum moves with a synchronisation window, unless another source is official | Ambler & Sadalage's Move Column keeps a synchronisation trigger and gives the old column a drop date (ch. 3 excerpt; summary). Their ch. 3 names Use Official Data Source, not Move Column, as the true refactoring where another database is the official repository. Via the register, CM-02 and CM-22 (A). Supports the Transition field's state move and the authoritative-source condition. **No alias** for Move Column: the register records its transition and its competitor but no before-condition |
| The move is catalogued at the architectural scale | Zimmermann's Move Responsibility, whose smell is "A component seems to be overloaded and cluttered with diffuse features in its external interface" (SummerSOC 2015 Table 4, read by OCR), with Shift Responsibility to New Component and to Existing Component (names). Cervantes & Kazman's Increase Semantic Coherence, where the responsibility moves "to an existing module" (3rd-ed. slides; summary). Via the register, CM-02 (A). **No alias:** both are driven by what a component is for, not by the data a responsibility uses, and the name Move Responsibility also names [breaking a cycle](entry-move-responsibility-to-break-a-cycle.md)'s technique. By our reading, a purpose-driven move meets this entry's route only where the responsibility also computes from the target's data |
| A god class's responsibilities can go to existing collaborators | OORP's Split Up God Class: "Incrementally redistribute the responsibilities of the god class either to its collaborating classes or to new classes that are pulled out the god class." (L693, via the register, CM-01). By our reading (and `responsibility-placement-merges-k226`'s), the redistribution to collaborators is this move, and the new classes are [splitting by reason for change](entry-split-by-reason-for-change.md), which cites the same passage. No alias here |
| **Recorded, not adopted:** logic and data leaving a user interface | Schwentner's Extract Entity from Smart UI moves business logic that uses the class's fields, with those fields, into a new entity (the register's summary, not a quotation), and Fowler's Duplicate Observed Data applies where "You have domain data available only in a GUI control, and domain methods need access." (1st ed.), keeping an observer-synchronised copy in the presentation; his Separate Domain from Presentation is a name only. Via the register, CM-30 (A). By our reading, where the entity already exists, moving logic with the fields it uses into it is this move; into a new entity it is a split. The lasting presentation copy is a derived view this entry does not create, so none of the three gives an alias or supports a claim beyond the before-condition |
| **Recorded, not adopted:** a state component moved between substates of a specification | The Z catalogue's Move a State Component between Substates, for "a substate component frequently being used along with components in another substate", whose transition is stated: "This normally has to be done as one step, since the specification is likely to inconsistent during the move." (§16.4; "to inconsistent" is the source's). Via the register, §5.3, which reads it as CM-02 and screens the catalogue as an instrument; that row's disposition is `moves-unmapped-and-screened-k207`'s. It supports no claim here |
| **Recorded, not adopted:** paired moves into and out of a database, and moves of classes and packages | Ambler & Sadalage's Migrate Method To Database and Migrate Method From Database (intents and diagrams; the register notes they are paired names that the sources do not call inverses); Davison's Move Class and Extract Package in Fowler's old web list (name and one-line intent); Beck's "Move code to ⇄ from data" (a name, which the register reads as this move at small scale). Via the register, CM-02 and §5.1 (A). Names or intents only, so they support no claim |
| The criterion as the heuristics catalogues state it | Larman's Information Expert: "Information Expert suggests that the object that has the information required to fulfill the responsibility should do it." (publisher's sample chapter; summary; the register cautions that GRASP's pattern wording is in general secondary, §8.1). Riel: "Keep related data and behavior in one place." (heuristic 2.9), and "Beware of classes that have many accessor methods defined in their public interface, many of them imply that related data and behavior are not being kept in one place." (3.3) (1996 list; summary). Wirfs-Brock's guideline, by the title the record quotes: "Keep behavior with related information" (2006 notes; summary). Via the catalogue-forces register, CF-08 (A). Supports, in general form, the opening claim and the Entanglement. Riel's 3.3 is consistent with the data-container signal and no more: the signal asks for a unit that offers only accessors and for clients that compute from its data, and many accessors show neither (the next row). None states this entry's conditions, which stay its own. Larman limits the criterion: "As always, Expert should be the first pattern considered unless it is a controller or creation problem". The record gives the sentence with no case and no reason, so the limit is recorded as his and mapped to no condition |
| **Recorded, not adopted:** an accessor count as a signal, and logic that must be checked without its state as a near miss | The register proposes both (CF-08). The count: the data-container signal asks that a unit offer only accessors and that its clients compute their own results from its data. Many accessors alone show neither, and an order whose fields a persistence mapper reads, the contrast's case, has them too. The near miss comes from the register's conflict with its CF-30, where Moseley & Marks "advocate separating out all complexity of any kind from the pure logic of the system" (quoted in CF-30's record, to which CF-08's points and which cites their §6 and §7 as a whole; full). It is not adopted. This predicate asks nothing about how a responsibility is checked, so it does not deny the case. The CF-30 disposition found from the other side that the predicate of [separating calculation from effects](entry-separate-calculation-from-effects.md) does not deny placing a calculation that takes values with the unit whose data it reads. The source states a stance and no case. By our reading the criteria conflict and the entries compose: this entry says which unit holds a calculation, and that one keeps it a function of values wherever it is held. The Forces already name what a place outside the owner keeps, independence from the representation (HaRe). Riel's 3.6, which the register reports as naming this criterion among the reasons a model departs from the real world, and Parnas's first decomposition are listed in the record without a quotation and support no field |
| A change to one unit's data that changes an operation computed from it in another unit, and a unit that offers only access to its data (the first two signals, which carry the names feature envy and data container): what the smell catalogues say of the two structures, and what studies of the smells found | Fowler describes feature envy as a function that communicates more with the functions or data of another module than with those of its own (*Refactoring* 2nd ed., ch. 3; the publisher's excerpt, full access; A). Our reading: that is consistent with the first signal, which carries the smell's name, and with the more-than-its-holder condition, and no more. It counts another module's functions as well as its data, where the representation-use condition does not take a behaviour that uses only the owner's operations, and it names no change. His heuristic, which the record quotes without the case that it is for, is to put the function with the module that has most of the data. That is consistent with the same condition, and no more: the condition counts the responsibility's accesses, not how much data a module holds. For a data class he looks for the other classes that use its getting and setting methods, and moves behaviour into it by Move Function, an alias of this entry. That is consistent with the second signal, and no more: it does not say what those classes compute, whether the behaviour can be stated in the data class's terms, or which changes occur. The register's heading takes his data class and this entry's data container as one structure, and by the two descriptions so do we. OORP's symptom: "Duplicated client code that manipulates data of separate provider classes." (Move Behavior Close to Data; full access). It is consistent with the second signal, and no more: it asks that the client code be duplicated, which the signal does not, and it does not say that the providers offer only access. Suryanarayana, Samarthyam & Sharma describe a smell in which data and methods that should sit in one abstraction are spread over several (Broken Modularization; the authors' summaries, no chapter read; A). That is consistent with the Entanglement in general form, and no more: it gives no test of where data and methods should sit, and it does not say whether a responsibility moves or the units join, so it is as consistent with the nominated regroup. It is cited once, here; a visible trade-off. Via the catalogue-smells register, CS-05. That register grades OORP R, for industrial reengineering projects; the catalogue-moves register, through which the rows above cite the same book, grades it A, as its authors' assertion with a worked example. **What studies of the two smells found**, by the kind under which the record files each, as limits on what the smells' names can be taken to show. *Agreement:* two detectors of Feature Envy agreed no better than chance, with kappa between −0.02 and 0.14, and in one version one flagged 7 methods and the other 64, with 5 in common (Arcelli Fontana, Braione & Zanoni 2012; four Java detectors on six versions of one project, with no human oracle). In one of two small systems an expert reference list had no instance, where three detectors reported 111, 90 and 48 methods (Paiva et al. 2017). *Measured effect:* Palomba et al. 2018 found no rise in change-proneness while a class has Feature Envy, and a rise in fault-proneness (395 releases of 30 projects, instances validated by hand); the study's stated limit is that "the smell is not the direct cause of fault-proneness but rather a co-occurring phenomenon in some parts of the system that are intrinsically fault-prone for various reasons." Sjøberg et al. 2013, which the record files under this smell, found none of twelve smells associated with increased effort once file size and the number of changes were counted (the effort of six hired developers on 298 files in four systems). Of data classes, Arcelli Fontana et al. 2016: "several reports conclude that this smell has only little negative impact on maintainability of the subject class" (a meta-synthesis with no rates; the record does not name the reports). *Perception:* Palomba et al. 2014 put Feature Envy among the smells whose perception depends on the case (34 subjects, 10 of them original developers). *OORP's own doubt:* "It may not be clear whether client code really should be moved to the data provider.", which states no condition and is recorded as its authors'. Where no quotation is given, a finding is the register's report. The record gives no detector's rule for either smell; Palomba et al.'s instances and Paiva et al.'s reference list are judgements that the structure is present. The first signal is an observation of a change, and no finding here, as the register reports it, observes a change to one unit's data that reaches an operation in another. So the findings bear on the name that the signal carries in brackets. *Acting on a smell:* Sjøberg et al. conclude, "Our analyses indicate that refactoring classes with the 12 investigated code smells is unlikely to reduce effort." (register §6). That is an inference from effort on files in which smells were detected, and no measurement of this move; it is adjacent evidence. No detector's precision is cited. The signals are left as written |
| Behaviour kept apart from data on purpose, and generated code: the smell catalogues and the false-positive literature, read against the fields that already leave a responsibility where it is | The record quotes more of Fowler's passage on the rule of thumb than the row above on that rule has: that data and the behaviour that refers to it usually change together, with exceptions, and that several patterns break the rule. That is a further reading of the passage and not a second source, and it adds no condition. Arcelli Fontana, Braione & Zanoni 2012: "a Visitor relocates on purpose some code outside the class where it would naturally belong" (a study of detectors, M; by our reading the sentence is its authors' remark and no finding). It is consistent with the contraindication for operations over a stable structure and with the near miss, and no more: it does not state the condition on which this entry leaves the behaviour apart, that the changes which occur add operations over a structure that stays. That condition is our synthesis, as the row above says. By the register's report, Arcelli Fontana et al. 2016 say the same of visitors, and list a visitor's envy among what correctly applied patterns impose (no quotation; a meta-synthesis with no rates). OORP: "It is almost always a bad idea to modify generated classes, since you will lose your changes if the code ever needs to be regenerated." The record gives it at the head of the list that the row above on classes that keep their legacy form has in the catalogue-moves register's summary, so by our reading it is that passage in OORP's words, and not a second source. It is consistent with the code-the-change-can-alter condition and with the last contraindication, and no more: OORP qualifies it with almost always and gives a ground, changes lost when the code is generated again, where those fields refuse generated code outright and give none. Sentences of the record that are already evidence in the rows above are not cited again: Fowler's rule of thumb and his naming of Strategy and Visitor, OORP's on the parameters that a moved behaviour brings, and Riel's heuristic 3.3. Via the catalogue-smells register, CS-05 (R for OORP by that register's grading). No contraindication, alternative or near miss is added |
| **Recorded, not adopted:** a result record, a transfer object and a strategy as near misses; a collection as a unit that keeps no behaviour; a count of fields as a signal | The catalogue-smells register proposes as near misses a visitor or strategy, the intermediate record that [splitting into phases](entry-split-into-phases.md) creates, and a transfer object at a remote boundary (CS-05). The near miss here is already a visitor's case. A strategy is named in the change-axis condition, in the contraindication and in the unlinked relation, and the record has it only as a name in Fowler's sentence, so no second near miss is written for it. Fowler excepts from the data class a record that is the result of a function call, gives the intermediate structure of his Split Phase as an example, and gives one characteristic to tell it by: "A key characteristic of such a result record is that it’s immutable (at least in practice)." Of a transfer object, Arcelli Fontana et al. 2016: "The combination of attributes in a single entity improves performance of remote data transfers, which is often a critical factor that outweighs the detrimental effects of the code smell." Jerzyk & Madeyski say that such objects are common, and Sharma & Spinellis give one as their case of a smell that is a conscious design decision. Neither is added. Our reading: a reader could take the route to hold for either, since each offers only fields and its clients compute from them, as the second signal has it, and the route as written does not deny either. No clause reads whether a unit's data can change once it is made, or whether the unit is a function's result or a message. Where the change owns such a unit's type and the other clauses hold, the route would move the reading code into it, and these sources would leave it. Narrowing the route to deny either case would change a predicate, on sentences that give no case of a move. The evidence register's disposition for CS-05 reads each case against the clauses, and a note there gives both to the maintainer. OORP adds collections to the units that keep their form, which it says "are really designed as data providers."; the fragment is all that the record gives, and no field names a collection. It is consistent with the code-the-change-can-alter condition where the collection is a library's, and no more. The entry already leaves a responsibility with its holder, or counts a cost of moving it, in these fields: a clause of the route whose failure leaves it there (use of the owner's representation, the owner's terms, code that the change can alter, the change axis, reach within each party's bounds, and for a datum the cycle); a party that would not get from the owner what it got from the holder; an owner who does not accept the move, and a published location whose removal is not authorised; the routing rationale's `no` case; the contraindications for operations over a stable structure and for no home that the change can alter; the near miss and the contrast; the baseline relation, the unlinked alternative that keeps operations apart from a structure, and the unlinked inverse; the requirement record's alternatives that keep the promise; the forwarder or accessor that stays at the old location; the recovery; and, as costs, the owner's larger interface, the parameters and the dependency that they may bring, the dependencies that separation adds between parts, the dependency on the new holder that a moved datum's accessors and remaining users add, the representation independence given up, and the other readers that still know the representation. The nearest to the transfer object is the code-the-change-can-alter condition, which refuses a type that is generated or outside the change, with the routing rationale's example of a holder that works on a local copy; no field is near the result record. The design-smell detector of Sharma et al. 2020 finds a data holder as a type with no methods and at least five fields, which its authors call the first variant of the smell (the register's report). That rule is not added as a signal: the second signal asks that the unit's clients compute their own results from its data, which a count of fields does not show, as the row above on an accessor count decided. The signals are worded as observations and name no tool. The near miss and the contrast are unchanged. Via CS-05 |
| **Recorded, not adopted:** Move Function and Move Field for a change spread over several units | Fowler's remedy for shotgun surgery names Move Function and Move Field, to bring all the changes into one module (ch. 3; via the catalogue-smells register, CS-01, which quotes the sentence without what precedes it; A). It names two aliases of this entry for a driver that the route does not state, a change that edits several units, and it shows no clause of the route, since it names no unit whose data a responsibility uses. It is quoted in [merging units that change together](entry-merge-units-that-change-together.md), whose first signal names that smell. The Aliases paragraph below says that the catalogue-moves register quotes no before-condition specific to Move Field. This is a before-condition that Fowler gives for both refactorings, and it is not specific to Move Field either. The aliases are unchanged |
| A unit that acts while its neighbours only hold data (the second signal, seen from the other side): *AntiPatterns*' form of the god class | Brown et al.'s synopsis of The Blob has a procedural style of design lead to one object with numerous responsibilities, while most other objects only hold data (the authors' archived site and their slides; summaries, the book not read; A). The catalogue-smells register's CS-04 proposes it as the data-container signal stated from the other side. It is consistent with the second signal, and no more. The objects that only hold data are consistent with that signal's unit, which offers only accessors or public fields. The sentence does not say that the one object computes its results from their data, which the signal's second half and the representation-use condition ask, or which changes occur, which the change-axis condition asks. The register gives the remedy, moving behaviour to the collaborators that hold the data, as theirs and OORP's, and quotes no sentence of Brown et al. for it; OORP's is in the row above on a god class. What studies found of the anti-pattern is in the Evidence of [splitting by reason for change](entry-split-by-reason-for-change.md), for which the register proposes the candidate, and the evidence register's disposition for CS-04 has the quotation. Via the catalogue-smells register, CS-04. No signal or alias is added |
| The compute-not-relay, owner's-terms, no-shared-invariant, no-cycle and consult-the-owner conditions, the preservation condition on failures, the reader inventory and the obligations that choose hiding, the choice with hiding a delegate in the datum form, the datum's write operation, the requirement branch and the transition | New synthesis. The requirement branch copies the publication-keyed pattern of [replace inheritance with delegation](entry-replace-inheritance-with-delegation.md) (revision 2); the forwarder and cycle rule of the transition copy [moving a responsibility to break a cycle](entry-move-responsibility-to-break-a-cycle.md) (revision 3) |
| The routing answer, boundary effect and near miss | New synthesis |
| This catalogue form improves selection or transfer | Hypothesis only; no application or comparative result for this entry |

**Aliases.** Move Function, Move Method and Move Behavior Close to Data name
the behaviour form, and the register quotes their before-conditions (feature
envy; the data container). Move Logic from Service to Entity names it with its
own before-condition (Schwentner). Move Field names the datum form's
mechanism. The register locates it, with Move Function, in Fowler's cards and
his chapter 3 sections on Feature Envy, Shotgun Surgery and Insider Trading,
but quotes no before-condition specific to it. It is kept as an alias because
this entry is the only home of that mechanism, and a lookup by its name meets
the datum form's own predicate. That is a judgement, weaker than the
behaviour-form aliases, and a reviewer may overturn it.

**Kinds considered.** The register proposed `shared-decision` as primary,
since the representation is known wherever the behaviour lives, with
`caller-obligation` (clients hold behaviour a provider should, OORP) and
`split-invariant` (an anaemic entity cannot guard its own invariant,
Schwentner's Heal Entity Anemia) as secondary. This entry routes only
`shared-decision`. The `caller-obligation` question asks whether callers
duplicate an execution or recovery protocol; the data-container clients
duplicate computations over data, not a protocol, so that answer does not
decide the move. Under `split-invariant` the move to an entity that guards its
own invariant is [one consistency unit per
invariant](entry-one-consistency-unit-per-invariant.md)'s, and this entry adds
only its placement; its datum form requires that no invariant be split. A
reader who classifies the instance under either key keeps that rationale and
reaches this entry by key. **No alias** for Heal Entity Anemia, for that
reason.

**Distinctions and overlaps.** **Excludes [hiding a delegate behind its
server](entry-hide-a-delegate-behind-its-server.md) in the behaviour form, in
both directions:** its predicate requires that each navigating client uses an
operation the delegate offers as it offers it, rather than computing its own
result from the delegate's data, and this entry's compute-not-relay condition,
which binds the behaviour form only, requires the opposite; this entry is that
entry's relocation alternative. **Overlaps it in the datum form:** the server's
stored reference to its delegate can meet both predicates, and who else uses
the relationship chooses (see the contraindications). **Overlaps
[hiding a changeable decision](entry-hide-a-changeable-decision.md),
totally in the behaviour form:** every behaviour case this entry admits also
meets hiding's predicate as written. What each move changes differs. Hiding
restates the owner's interface for every reader so that none reads the
internal representation, keeping an adapter for a published form where one is
needed; this move moves one responsibility and leaves every other reader as it
was. A reader outside the change does not rule hiding out. The obligations the
owner's maintainer and the readers' owners accept choose (see the
contraindications), and where hiding is chosen, this move is its Application
step 4 at a computing site. **Overlaps [splitting by reason
for change](entry-split-by-reason-for-change.md):** an envious holder can meet
both predicates; whether an existing unit holds the data the responsibility
uses chooses. **Overlaps [moving a responsibility to break a
cycle](entry-move-responsibility-to-break-a-cycle.md) where both predicates
hold:** that entry has its own owner rule, which is not restated here and
under which a responsibility may belong to neither component, and its own
placements. Its conditions are not this entry's representation-use and
change-axis conditions. So a placement of its that puts a responsibility
into an existing component is this move only where that component is also
the unit whose data the responsibility uses and this predicate holds, and
then both apply. Its placements in a new unit are not this move. **Not [merging units that change
together](entry-merge-units-that-change-together.md):** both units stay, and
the merge is this entry's regroup.

**What each source preserves.** Fowler's refactorings preserve observable
behaviour (catalogue-moves register §8.1). The register records no invariant
for OORP's Move Behavior Close to Data; its Eliminate Navigation Code, which
applies this move, says the regression tests "should run" after each level
(L511, via the register, CM-03). The *Interface Refactoring Catalog*'s API
refactorings keep the "feature set and semantics" but "can affect the API
behavior as observed by clients" (§8.1), and its Move Operation asks for a test
that both endpoints still meet their functional and non-functional contracts.
Ambler & Sadalage's database refactorings keep "both its behavioral and
informational semantics" (§8.1). Zimmermann's architectural refactorings
preserve only intended semantics (§8.1). Schwentner's and HaRe's entries state
no invariant in the register. This entry's preservation conditions, every
party's results, failures and values and the moved datum's source and
invariants, are its own. The catalogue-forces sources merged here (CF-08) are
criteria and heuristics: they say where behaviour should sit and preserve
nothing. The catalogue-smells register's record for CS-05 describes smells,
their exceptions and studies of them, and states no preserved property. Fowler's remedy there is his Move Function, whose invariant is
given above. Its record for CS-04 describes smells and studies of them, and
states no preserved property.

**Mining provenance.** Exact material used: the catalogue-moves register
`docs/research/catalogue-moves-a.md`, CM-02, with CM-01's OORP god-class row,
CM-03's OORP rows, CM-22's competing-move row and CM-30's Smart UI and
Duplicate Observed Data rows, which the dispositions of those candidates hand
to CM-02; §1 (access and licences), §4 (inverse pairs), §5.1 and §5.3 (the
screened rows named above) and §8.1. Access was full for OORP, Schwentner,
HaRe and the *Interface Refactoring Catalog*; summary for Fowler (cards, the
open chapters 1 and 3), Ambler & Sadalage (intents, diagrams and a chapter 3
excerpt) and Cervantes & Kazman's slides; OCR of a table for Zimmermann; and
names or one-line intents for Davison, Beck and Kerievsky. The quotations are
the register's, which it checked against its saved source texts. Fowler, Ambler
& Sadalage, Kerievsky and Beck are summarise-only, the *Interface Refactoring
Catalog* is CC BY-ND 4.0 and OORP is CC BY-SA 3.0, so each is quoted briefly
and none is adapted. The register leaves empty the contraindications outside
OORP, a near miss, and a check that the move reduced the units changed per
change.

The catalogue-forces merge used `docs/research/catalogue-forces-a.md` CF-08,
one sentence of its CF-30 record, to which CF-08's points, and §1 and §8.1.
Access was summary for Larman's sample chapter, Riel's list and Wirfs-Brock's
notes, and full for Moseley & Marks. The quotations are the register's, which
it checked against its saved source texts. All four are summarise-only, and
nothing here adapts their wording. Information Expert and Riel's heuristics
name a criterion and gave no alias. The register files CF-08 under
`shared-decision`, this entry's route. The accessor count as a signal and the
near miss that the register proposes are recorded as not adopted, in the
evidence above and in the register's CF-08 disposition. Riel's 3.3 is
recorded as consistent with the data-container signal, and Larman's limit as
his.

The catalogue-smells merge used `docs/research/catalogue-smells-a.md` CS-05,
the sentence of Fowler's in its CS-01 record that the disposition of that
candidate handed here, and the register's §1, §4.2 to §4.5, §5.3, §6, §8.2
and §9. Its access was full for OORP, held from the
catalogue-moves leaf, for Jerzyk & Madeyski's entries and for the
publisher's excerpt of Fowler's chapter 3, which the catalogue-moves merge
above gives as a summary, each label being its register's; summaries for the
design-smell book, of which no chapter was read; and open for the studies
and for Arcelli Fontana et al.'s and Sharma & Spinellis's papers. The
quotations are the register's, which it checked against its saved source
texts. A finding given without a quotation is the register's report.
Fowler's chapter is summarise-only and is paraphrased, with one sentence
quoted. OORP is CC BY-SA 3.0 and is briefly quoted. Jerzyk & Madeyski's
catalogue is MIT and the taxonomy steward's own wording is adaptable, and
neither is used. The other sources are summarise-only, and each is briefly
quoted or paraphrased. Nothing adapts any source's wording. Feature Envy, Data Class,
Fate over Action, Envious Abstraction, Passive Abstraction and Broken
Modularization name a situation, not this entry's mechanism, so none gives
an alias; the first two signals already name feature envy and the data
container. The register files CS-05 under `shared-decision`, this entry's
route. What was not adopted, and the record's other sources, are listed in
the evidence register's disposition for CS-05.

A second catalogue-smells merge used one sentence of the register's CS-04,
with its §1. Access to *AntiPatterns* was by summaries, the authors' archived
site and their slides; the book was not read. The sentence is paraphrased
here, and the quotation is in the evidence register's disposition for CS-04.
The Blob names a situation and gives no alias. The register files CS-04
under `shared-decision`, this entry's route.

**Lifecycle/trial rationale.** Active after mining admission. Untested,
because no actual application of this entry has been recorded. Known uses of
this exact entry: none. The sources' worked examples remain source evidence
only.

**Admission record.** Author: the commissioned admission session
`responsibility-placement-new-moves-k227`; revision 2 by
`responsibility-placement-new-moves-k229`, integrating review
`responsibility-placement-new-moves-k228`. Admitter: the revising session,
acting under the repository owner's commission for the catalogue's admission
leaves (`catalogue-breadth-k20`). Revision 3 by the maintenance session
`publication-scoping-incidental-label-b-k553`, which is its author and
admitter under the same commission for the catalogue's maintenance leaves.
Author and admitter of revision 4: the integration session `publication-scoping-incidental-label-b-integrate-k572`, integrating review `publication-scoping-incidental-label-b-review-k571`, acting under the same commission. Author and admitter of revision 5: the maintenance session `merge-imperative-a-k578`, a child of `merge-inverse-whole-predicate-k242`, with no review leaf, under the same commission. Independence: **self-admitted** — each revision's author and admitter are one
session, so admission supplies no independent support.
Rationale: the full entry was read against the entry form. `shared-decision`
answers `yes`, because the move makes every party that uses the
responsibility consult the owner; where any party's bound fails, the
responsibility is not moved. The answer does not separate the move from its
inverse; the representation-use condition does. The compute-not-relay
condition and hide-a-delegate's offered-operation condition deny each other
in the behaviour form, so there the two entries exclude each other; in the
datum form they overlap, and who else uses the relationship chooses. The
overlaps with hiding (total in the behaviour form), splitting and breaking a
cycle are stated and resolved by contraindications, not claimed as
discriminators; hiding is chosen by the obligations its owner and readers
accept, since its owner-kept adapter reaches readers outside the change. The
datum form's no-cycle condition covers holder behaviour that still uses the
datum, and every write reaches a moved datum through the owner's write
operation. The obligation to know the
representation leaves only the holder, for this responsibility. The Boundary
effect separates the responsibility from its holder, and the typed regroup
alternative is present. The `requirement` field is keyed on publication of the
old location, and the `transition` field names each form's stopping states,
the datum's write path, the cycle rule for a datum's accessors and for holder
behaviour that still uses it, and the retirement condition. The
exporter near miss tests the change-axis (quality) condition, which its
recorded history fails; the contrast tests the owner's-terms (well-formedness)
condition. An in-session adversarial read of revision 1's draft found fifteen
issues that revision corrected; the focused review
`responsibility-placement-new-moves-k228` then found the four that revision 2
corrects. The evidence register holds the record.

**Revision record.** Substantive revision 5, by `merge-imperative-a-k578` under
`merge-inverse-whole-predicate-k242` (classification record
`docs/catalogue-evidence/merge-inverse-whole-predicate-k242.md`), is material:
the contraindication said that where the holder and the owner change together
for most changes, or the holder has no role of its own once the responsibility
leaves, the answer is to regroup them by merging, and the typed regroup row
said to merge them so that nothing moves between units. The contraindication
now takes those facts as signals, lists that entry's whole predicate, and says
that changing together is one of its tests, that a holder with no role of its
own is not one unless every operation the holder keeps only forwards to the
owner's, and that neither fact shows that nothing keeps the units apart; the
row keeps its nominating facts and hands the choice to that predicate. The
Boundary effect's nominated regroup, the evidence rows, routes, preconditions,
near miss and other relations were read and left, and no quotation was added.
Revision 4 had no recorded application, so no exposure is carried. Substantive
revision 4. Revision 1 was the first
admitted text. Revision 2, integrating review
`responsibility-placement-new-moves-k228`: hiding is chosen by the obligations
the owner's maintainer and the readers' owners accept, not by whether a reader
is outside the change, since hiding's owner-kept adapter serves such a reader
(F1); the datum form gains a no-cycle condition for holder behaviour that
still uses the datum, which removing the accessor does not cover (F2); the
exclusion of hiding a delegate is confined to the behaviour form, with the
datum overlap chosen by who else uses the relationship (F3); and every write
to a moved datum passes the owner's write operation, named in the
Application, Transition, Result, obligations and falsifiers (F4). Revision 1
had no recorded application, so no exposure is carried. Revision 3, by
`publication-scoping-incidental-label-b-k553`, repairs the requirement
branch's Classification bullet under the guide's Conditional fields rule: a
still-published promise labelled incidental needs its contract owner's
decision, only an evidenced never-published incidental choice or an authorised
revision lets the branch proceed, and an owed never-published outcome still
needs its accounting and approval for a drop. Changed with it as a material
claim: the Transition's two stopping states and its retirement sentence kept
the old location until the consumer inventory showed no consumer, and now say
that the holder's owner decides, with the requirement record, whether or not a
known consumer remains; the last obligation row's check agrees. The
publication-keyed requirement paragraph, the routes, preconditions, near miss,
contrast and relations were read and left, and no quotation was added.
Revision 2 had no recorded application, so no exposure is carried. An editorial
change by `forces-dependency-shape-k267` made the cycle contraindication and the
`composes-with` row conditional on
`move-responsibility-to-break-a-cycle`'s own predicate, whose revision 4
states its owner rule in the route; linking that entry
already imported its predicate. No claim changed. An editorial correction by
`forces-dependency-shape-k278`, integrating review
`forces-dependency-shape-k277` F3, removed that change's summary of the
owner rule as the decision a responsibility encodes. That entry names the
owner by purpose or decision, the decision governing only where the two
differ, and lets a relating responsibility belong to neither component, so
the contraindication and the `composes-with` row now point to its rule
without restating it. No claim changed. An editorial change by
`forces-placement-and-cohesion-k269` merged the catalogue-forces register's
CF-08 as evidence, in general form, for the opening claim and the
Entanglement, with no alias. Riel's 3.3 is recorded as consistent with the
data-container signal, Larman's limit as his, and an accessor count as a
signal and a near miss for logic checked without its state as not adopted.
The same change corrected two sentences on
`move-responsibility-to-break-a-cycle`, in Distinctions and at the end of
the cycle contraindication, which said that entry's move to the owner is
this move. Under that entry's owner rule a responsibility may belong to
neither component, so both now point to the rule and say that a placement
into an existing component is this move only where that component is the
unit whose data the responsibility uses. That reaches a relating
responsibility placed in one of the components, which the old wording did
not name. Both entries still apply where both predicates hold, and no
predicate, condition or relation changed. No claim changed. An editorial
change by `forces-general-mechanism-k272` named the now-admitted
generalise-an-interface-shaped-by-one-caller entry (catalogue-forces
register, CF-06) in the evidence row on the two directions, and said why the
`inverse-of` row stays unlinked. No relation row was edited. No claim
changed. An editorial change by `smells-placement-and-exposure-k322` merged
the catalogue-smells register's CS-05 as evidence, with no alias, signal,
contraindication, near miss, route or relation. The catalogues' descriptions
of feature envy and the data class are consistent with the first two
signals, and no more, and what studies of the two smells found is recorded
by kind, as limits on what the smells' names show. A study's remark on
visitors is consistent with the contraindication for operations over a
stable structure and with the near miss, and OORP's sentence on generated
classes with the code-the-change-can-alter condition, and no more. A result
record, a transfer object and a strategy as near misses, a collection as a
unit that keeps no behaviour and a count of fields as a signal are recorded
as not adopted, with Fowler's use of Move Function and Move Field for
shotgun surgery. No claim changed. An editorial change by
`smells-reasons-and-size-k327` recorded one sentence of the catalogue-smells
register's CS-04: *AntiPatterns*' form of the god class, one object that
acts while most others only hold data, is consistent with the second signal,
and no more. No signal, alias, contraindication, near miss, route or
relation was added. No claim changed.
Consumers identify
this text by its enclosing VCS commit or export digest.

Revision 4, by `publication-scoping-incidental-label-b-integrate-k572`
integrating review `publication-scoping-incidental-label-b-review-k571` (F3),
extends the requirement field to a recovery that removes what the forward move
published, the owner's operation or the datum's new location, even while the
original location stays offered and every known caller has returned; the owner's
owner decides. The Authority row, Current promise, Proposed revision, Affected
consumers, the alternatives, an obligation row, a falsifier and the
Inverse/recovery paragraph agree. The routes, routing answers, signals, near
miss, contrast and relations are unchanged, and no quotation was added. No
earlier revision had a recorded application, so no exposure is carried.

**Agent premise.** The human-era premise is that feature envy is found by
reading, and that a move needs every caller found and changed by hand. An
agent can find the callers and rewrite them cheaply, which weakens the second
cost. It does not make the owner's interface smaller, and it does not decide
whether the representation is the owner's decision or the holder's subject,
which is semantic. An agent reading a unit's accessors may also write new
envious code more readily. Both are hypotheses for the trials.

## Examples

**Invented positive case.** An invented shop's checkout unit computes each
parcel's dimensional weight for shipping: it reads the parcel's length, width
and height and divides their product by the carrier's divisor. When the parcel
unit changed its dimensions from centimetres to millimetres, the checkout's
calculation changed with it, and so did a carrier manifest that another team
maintains outside this change and that reads the parcel record's published
dimensions. Hiding the dimensions could still be reached: the parcel could
keep publishing its dimension fields, in their published units, through an
adapter it owns, and change its internal representation behind it. But the
parcel's maintainers decline to carry that adapter, and the manifest's team
keeps reading the record as published, so hiding's result is not reached, and
the checkout's calculation is the responsibility to move.
The parcel gains the operation "dimensional weight for this divisor", with the
divisor, the checkout's data, as its parameter. The checkout's calculation
becomes a forwarder, its two callers move to the parcel's operation one at a
time with their results compared, and the forwarder is removed, since it was
never published. The next change to the parcel's dimensions changes the
parcel and the manifest, which still reads them and is listed, and not the
checkout.

**Invented contrast.** An invented order store has a persistence mapper that
reads every field of an order to write it as rows, and a designer proposes
moving the mapping into the order, since the mapper uses the order's data more
than its own. But the operation can be stated only in the storage's terms,
tables, columns and keys, and never in the order's; the layout of the rows is
the mapper's subject. This tests the owner's-terms condition rather than the
near miss's change axis. Leave the mapper, which is by our reading the kind of
mapping class OORP keeps in its legacy form.
