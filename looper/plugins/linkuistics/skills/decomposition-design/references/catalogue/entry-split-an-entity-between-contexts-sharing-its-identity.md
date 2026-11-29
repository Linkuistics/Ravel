---
id: split-an-entity-between-contexts-sharing-its-identity
substantive-revision: 5
title: Split an entity between the contexts that use it, sharing only its identity (extract specialized entity)
kind: redraw
entanglements: [shared-decision]
origin: adapted
lifecycle: active
trial: untested
admission: self-admitted
aliases: [extract specialized entity, extract specialized anemic entity, extract specialized table]
conditional: [transition, requirement, checkability]
---

# Split an entity between the contexts that use it, sharing only its identity

Adapted from candidate CM-21 of the catalogue-moves mining register
(`docs/research/catalogue-moves-a.md` in the Grove repository). The register
read four pages of Schwentner's *Domain-Driven Refactorings* (DDR) web
catalogue in full: Extract Specialized Entity, Extract Specialized Anemic
Entity, Extract Specialized Service and Extract Specialized Table. Their
example sections are empty, so the mechanics come from the pages' text and
diagrams. The catalogue states no licence and is summarise-only, so this entry
quotes only the register's quotations and adapts no wording. The cases below
are invented. They are not executions or results. Selection comes first: read
the route, its preconditions and the near miss before the application. The
[guide](guide.md) owns the vocabulary, questions and counter-move rules that
this entry answers to.

One entity serves several contexts. A context here is a part of the system
with its own model of the entity and its own owner: a bounded context in
domain-driven design, or a module, service or component that has those two
properties. Each context reads and writes some of the entity's attributes and
behaviour, and every context's code knows the whole representation. The
source's before-condition: "you’ve found a monolithic domain model. In this
you have identified an entity that has become too big. The decision has been
made to split it." (via the register, CM-21). The move gives each context a
part of its own, holding the attributes and behaviour that context uses. The
parts hold the same instances under one identity, and nothing else of the
entity is shared except the attributes that more than one context needs.

The source calls the move "A special case of Extract Class", and its table
form "A special case of Split Table" (via the register, CM-21). This entry
specialises [split by reason for change](entry-split-by-reason-for-change.md),
whose aliases include extract class. That entry's whole predicate applies,
with the entity as its unit and the contexts' reasons for change as its
reasons. Its preservation condition applies whole: a copy whose lag a
context's operation can observe does not preserve that read, and enters only
as an authorised revision of the freshness the read gave, with no
preservation credit, against which the general predicate is then read. The
specialisation narrows it to parts that must hold the same
instances, and adds two authority rules that the source leaves open and the
general entry does not state. One party issues the identity every part holds.
Every attribute that more than one part holds has exactly one part that
writes it. The register names the second as the gap admission must fill: the
source's diagram keeps two attributes, `number` and `price`, in both
contexts, and says nowhere which holder is authoritative (the register's
reading of the diagram, CM-21).

## Selection

**Entanglement.** An invented online bookshop keeps one `Book` entity. The
catalogue context reads and writes its title, description, list price and
cover image; the fulfilment context reads and writes its weight, dimensions
and shelf location, and reads the title for packing slips. The catalogue's
editors change descriptive fields and pricing rules every month; the
warehouse team changes shelving and packaging data when it reorganises. Every
change to `Book`, and every migration of its table, is reviewed by both
teams, and loading a book to print a packing slip loads its description and
cover. The two contexts' changes collide in one class and one table, although
neither reads the other's attributes.

### Route: shared-decision

**Choose when:** A named entity, a unit whose instances each have an
identity, is used by two or more named contexts, each with its own owner;
every condition of split-by-reason-for-change's predicate holds with the
entity as its unit and the contexts' reasons for change as its reasons,
including reasons shown by change history or stated scenarios and parts that
can be modified independently; at least one instance must be held by more
than one of the proposed parts; one named party issues the identity that
every part holds, no context changes an identity's value, and every other
part holds records only for identities that party issued; no invariant, and
no published operation that updates in one step, relates attributes placed
in different parts; and every attribute placed in more than one part is
written by exactly one part, with each other holder's need met by reading it
from that part or by a copy that only that part's changes update, under a
stated freshness contract, where a lag that an operation can observe is an
authorised revision of that read's freshness, not preservation. Check [the preconditions](#conditions),
especially the issuer, one-writer and no-spanning-rule conditions.

**Predicate origin:** adapted. **Evidence:** [Evidence](#evidence), mechanism
claim. The division of an entity into a specialised part per context, with
forwarding while callers migrate and synchronising triggers for the table
form, is Schwentner's (Extract Specialized Entity, Extract Specialized Anemic
Entity and Extract Specialized Table, via the register, CM-21), as is its
listing as a special case of Extract Class. The inherited conditions are
split-by-reason-for-change's. The issuer, one-writer, no-spanning-rule and
shared-instance conditions are our synthesis: the register names the
authority of a duplicated attribute as the gap admission must fill, and the
two deliveries of a shared attribute follow Ambler & Sadalage's Use Official
Data Source (via the register, CM-22).

**Routing answer:** either.
**Question revision:** 2.
**Routing rationale:** the `shared-decision` question asks whether all
affected parties can consult one runtime decision owner within the required
latency and availability bounds. The affected parties are the contexts, each
of whose code knows the entity's representation. The move is a design-time
redraw of which part holds each attribute and behaviour; the parts can run
together or apart afterwards. The answer chooses one delivery inside the
move, not whether it applies. Where a context that needs an attribute another
part writes can consult that part within its bounds, it reads the attribute
there and holds no copy. Where it cannot, it holds a copy under a freshness
contract. The move needs neither answer, so no supported implication ties it
to one. The answer does not tell this move from [splitting by reason for
change](entry-split-by-reason-for-change.md), which also answers `either`; the
shared-instance condition and the contraindications state what chooses.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

**Boundary effect:** separates, stated by the parties before and after.
Before, the entity's owner holds every context's attributes and behaviour and
issues its identity, and every context knows the one representation. After,
each context's part holds that context's attributes and behaviour under the
context's owner; the issuing party issues the identity; each attribute held
in several parts is written by one of them; and each context knows its own
part, the identity and the attributes it reads from another part.
Responsibilities that one owner held are divided between owners, so the
current-unit regroup counter-move is owed. Keeping the one entity whole
changes no grouping: it is the baseline, and recombining the proposed parts
is the inverse. Where the baseline has current units that replayed changes
touch together with the entity, such as a context's code that uses it,
inspect grouping them with the entity, as the typed regroup row states. If
the scoped design has no such unit, record that structural fact rather than
invent a pair.

<a id="conditions"></a>
### Conditions and route scope

The route above is this entry's only tag; every condition applies to it.

**Signals:**

- `shared-decision`: one entity's class or table carries attributes that only
  one context reads or writes, and changes to them are reviewed by the owners
  of the other contexts.
- `shared-decision`: a change to one context's attributes forces a
  migration, rebuild or retest of another context's code that never reads
  them.
- `shared-decision`: loading the entity for one context loads attributes and
  behaviour that only another context uses.
- `shared-decision`: a domain model that serves several contexts has an
  entity that "has become too big" (the source's before-condition, via the
  register, CM-21). The size alone does not meet the predicate; the inherited
  reasons and independence conditions must hold as well.

| Precondition | Type | Evidence needed; enabling work if absent |
|---|---|---|
| The entity and each context that uses it are named, with the attributes and behaviour each context reads and writes | Well-formedness | Trace each read and write to its context. An attribute that no context can be given is an unowned decision; settle its owner first |
| Split-by-reason-for-change's conditions hold with the entity as its unit: each context's reason for change is named with the attributes it varies, shown by change history or stated scenarios, and a change for one context's reason does not require a change to another context's part | Quality | Inherited. Replay one past or scenario change per context against the proposed parts; each must touch one part. A forecast context, or changes that touch every part, fail here as they fail the general entry |
| At least one instance must be held by more than one part | Well-formedness | Name an instance and the parts that hold it. Where no instance is in more than one part, the parts describe different things, and [the general entry](entry-split-by-reason-for-change.md) applies alone |
| One named party issues the identity every part holds, and every other part holds records only for identities that party issued | Authority | Name the context in which instances come into existence. Where instances can begin in more than one context, who issues is an absent decision; settle it first. A part that mints its own identity for the same thing has started a second identity scheme and a matching problem |
| No context changes an identity's value | Well-formedness | Where the identity is built from attributes a context changes, such as a natural key, a change to them lands on every part. Hide them behind an identity the owner issues first: [hide a changeable decision](entry-hide-a-changeable-decision.md) at the key scale, where that entry's predicate holds |
| Which issued identities each other part holds, and what becomes of its record when the issuer retires an instance, are stated | Well-formedness | The source's trade-off: "Potentially not all rows existing in the monolith should also be present in the carved-out bounded context." (via the register, CM-21). State each part's membership rule and its retirement rule |
| No invariant, and no published operation that updates in one step, relates attributes placed in different parts | Preservation | For each rule the entity keeps between its attributes, list the attributes it reads. A rule, or a published one-step update, that reads or writes attributes of two proposed parts keeps them in one part, or keeps the entity whole. The agreement between the holders of one shared attribute is not such a rule: the move creates it, and the next two conditions govern it |
| Every attribute placed in more than one part is classified as one fact or as different facts under one name | Well-formedness | Ask whether each context must see the other's value. One fact: name the one part that writes it. Different facts, such as a list price and the price agreed on an order: rename them, and give each part its own, with no agreement rule. Two parts that must each write one fact fail; see the contraindications |
| Each part that holds an attribute another part writes reads it there within its bounds, or holds a copy that only the writer's changes update, at a freshness that meets its need | Preservation | Name each holder's freshness need. A holder that cannot consult the writing part within its bounds and cannot accept a lag cannot hold the attribute in another part |
| Each context's observable behaviour is preserved, inherited whole from the general entry | Preservation | Replay each context's operations before and after each step. Consumers outside the change keep what the Transition field keeps for them. A copy whose lag an operation can observe changes that read: it does not preserve it. It is admitted only as a revision of the freshness the read gave, authorised and recorded before the change that introduces the lag (the requirement record where the read is published, and otherwise the reading context's owner's recorded acceptance of the freshness contract), and it is dropped with no preservation credit. Preservation is then checked against the requirement as so revised |
| The entity's owner accepts the split, and each context's owner accepts its part and, for each attribute it holds as a copy, the writing part's freshness contract | Authority | Inherited in part from the general entry's owners condition. Where the original entity, an element of it, or a part's form is published and is to stop being offered, forward or in recovery, see the [requirement change](#requirement-change) |

**Contraindications and alternatives.**

- **No shared instance.** If the proposed parts hold no instance in common,
  they describe different things, and [splitting by reason for
  change](entry-split-by-reason-for-change.md) applies alone where its
  predicate holds. This entry's identity and one-writer conditions have
  nothing to govern.
- **A rule across the parts.** If an invariant relates attributes that would
  go to different parts, the split turns one rule into a protocol between
  owners. Keep those attributes in one part; or keep the entity whole; or,
  where the rule's state is spread over units already,
  [put it in one consistency unit](entry-one-consistency-unit-per-invariant.md)
  where that entry's predicate holds. A published operation that updates
  attributes of two parts in one step is such a rule, stated as a promise.
- **Two writers of one fact.** If two contexts must each write the same
  attribute and each must see the other's writes, the split makes one fact
  with two writers, whose copies can disagree. Choose one writing part first,
  so that the other context's changes become requests to it; or keep the
  attribute in one part, which the other context reads; or keep the entity
  whole. The near miss is this case.
- **A copy that no contract serves.** If a context needs an attribute
  another part writes, cannot consult that part within its bounds, and
  cannot accept any lag, neither delivery meets its need. Keep the attribute
  in that context's part and make it the writer there, if the other context
  can accept that; otherwise keep the entity whole.
- **Attributes every context changes together.** If the attributes several
  contexts hold are one representation that each of them must change when it
  changes, holding it once behind one owner is [hiding a changeable
  decision](entry-hide-a-changeable-decision.md) where that entry's predicate
  holds. Schwentner's Extract Shared Kernel, "Parts of the model are so
  common that they should not be duplicated." (via the register, CM-04), is
  read as that case in [unify variants into a general
  unit](entry-unify-variants-into-a-general-unit.md)'s evidence. Hiding
  gives the shared attributes one owner that every context depends on; this
  entry gives them one writing part, and each other context its own copy or
  read. The choosing fact is whether a change to those attributes' meaning or
  representation, rather than their values, must reach every context.
- **An identity a context changes.** If the identity the parts would share is
  built from attributes a context edits, hide them behind an owner-issued
  identity first (the `requires` row).
- **Navigation after the split.** If a part keeps a reference into another
  part's state and changes or loads it through the reference, [hold an
  identity and resolve it explicitly](entry-hold-an-identity-and-resolve-it-explicitly.md)
  applies to that reference where its predicate holds.

**Near miss.** An invented outdoor-gear shop keeps one `Product` entity used
by its catalogue and its warehouse. A designer proposes a catalogue product
and a stock item that share the product identity the catalogue issues and
neither context changes; every stocked product would have a record in both
parts. The two contexts' changes have diverged in the recorded history, a
replayed change for each touches one proposed part, and no rule the entity
keeps relates their attributes. But the shipping weight is entered by catalogue editors from the
supplier's sheet, to quote delivery charges, and corrected by warehouse
staff when a delivery is weighed; the quoted charge and the packing both
depend on the other's corrections. After the split both parts would write
it. The distinguishing fact is the one-writer condition, the only clause of
the predicate that fails. Choose one writer first, such as the warehouse's
measured weight, with the catalogue's entries becoming requests to it; or
keep the weight in one part.

**Forces.** Each context's part holds only the attributes and behaviour its
context uses, and is changed, migrated and reviewed by that context's owner;
loading one part no longer loads the others. By our reading, a change
confined to one part's own attributes and behaviour is checked against that
context's code only, while the identity's lifecycle and each shared
attribute's propagation are still checked across the parts that hold them
(the Verification benefit field). The costs the sources name are the table
form's triggers, which can invoke each other ("Beware of the triggers
triggering each other."), a carved-out table that may hold only some of the
monolith's rows (both via the register, CM-21), and a split that is harder
where access to the table is spread widely across the application code
(Fowler & Sadalage, via the register, CM-20). By our reading the costs also
include an identity every part depends on, copies with their freshness
contracts, operations that need attributes of two parts and now need a
coordinator, and, as for any split, more units and interfaces.

## Application

1. The designer lists each context that uses the entity, with the attributes
   and behaviour it reads and writes, and replays one change per context
   against the proposed parts, as the general entry requires.
2. The designer names the identity the parts will share and the party that
   issues it. Where that identity is built from attributes a context
   changes, it is hidden behind an owner-issued identity first. For each
   other part the designer states which issued identities it holds, and what
   becomes of its record when the issuer retires an instance.
3. For each attribute that more than one context uses, the designer
   classifies it as one fact or as different facts under one name. For one
   fact, the designer names the writing part and, for each other holder,
   chooses by the routing answer: read it from the writing part, or hold a
   copy under a stated freshness contract. A copy whose lag an operation can
   observe waits for the recorded revision the preservation precondition
   requires. Different facts are renamed. Two
   writers of one fact stop the application here.
4. The designer checks that no rule, and no published one-step update,
   relates attributes placed in different parts.
5. The new part is created in the context being carved out. For the class
   form, the original entity holds it and forwards to it; attributes and
   behaviour move into it one at a time (the source names Move Field and Move
   Method); callers move one at a time, each replayed before and after its
   move; and the delegating field is removed last (via the register, CM-21).
6. For stored records, the new part's store is populated for the instances
   it holds, and both stores are kept synchronised while writers of either
   remain, with one store named authoritative for each shared attribute at
   every stage. At the drop date, each shared attribute is written only by
   its writing part; a copy's holder receives only that part's changes; and
   the reverse synchronisation is removed.
7. The designer records the issuer, each part's membership and retirement
   rules, and each shared attribute's writing part, delivery and freshness
   contract.

**Transition (conditional field).** The entity has stored records, consumers
outside the change, or a published form. For the class form, the original
entity holds the new part and forwards to it while callers move (via the
register, CM-21). The supported stopping states are two, as for the general
entry. In the first, the original stays as a facade over the parts for
consumers that need the combined entity. In the second, the parts stand alone
once the owner of the original's published form decides to retire it, on the
requirement record; each consumer's owner having confirmed its move supplies
no authority for that. For the stored form, the
source introduces "synchronizing triggers on both the monolithic and the
carved-out table. They must be invoked by any change to the data in the
tables.", and says "Add a drop date to the triggers." (via the register,
CM-21). Both-way synchronisation is a transition device, not a stopping
state. While it runs, one store is named authoritative for each shared
attribute at each stage, as [dual write, backfill and
switch](entry-dual-write-backfill-and-switch.md) requires where its predicate
holds for the moved attributes. A change that the synchronisation applies must
not fire the synchronisation back, the source's warning that the triggers can
trigger each other. Records for instances the new part does not hold are not
copied into it. The drop date is due when no writer of an attribute remains
outside its writing part, and the transition is complete when the reverse
synchronisation is removed. The temporary owner of the transition is the
entity's owner.

<a id="requirement-change"></a>
**Requirement change (conditional field).** Mandatory when the move stops the
provider offering a published element: the original entity's published form
(its operations, or a table that outside consumers read), an attribute that a
published form stops returning, or a freshness that a published read gave and
a copy no longer gives. It is mandatory even when every known consumer of that
element is inside the change or none is known, since the promise was
published whoever currently uses it. It is also mandatory at each recovery
change that stops offering a form the forward move published, such as a
part's operations or table, whether or not a known consumer uses it and even
while the original stays offered as a facade: the facade keeps the original's
form, not the part's. Where the original stays offered as a facade with every
attribute at its former freshness and no recovery withdraws a published
part's form, or where nothing the move stops offering was ever published and
every consumer is inside the change, record that finding instead and leave
the rest empty. That finding does not make a lag in an
unpublished read preserved: the reading context's owner still authorises it
as a revision, as the preservation precondition states, and it earns no
preservation credit. Keep the record with the campaign's
requirement record, apart from the decomposition work, so that withdrawing an
element does not pass for a simplification.

- **Current promise:** the entity's published form, the attributes it returns
  and the freshness of each; on recovery, each part's published form.
- **Proposed revision:** the parts, with the original form, each attribute it
  no longer returns, or each weakened freshness named as dropped; on
  recovery, each part's form that the merge or removal stops offering.
- **Classification:** whether each dropped element is a required user
  outcome, an external compatibility constraint, an incidental choice or a
  proposed revision, and the evidence. Any still-published element needs its
  contract owner's decision, even if labelled incidental. Only an evidenced
  never-published incidental choice, or an authorised revision, lets this
  branch proceed. An owed never-published outcome still needs its accounting
  and its owner's approval for a drop.
- **Affected consumers:** each known consumer of the original form or of a
  dropped element, a part's form included; or the finding that none is known,
  which does not retract the promise.
- **Authorising owner:** the party who owns the published form, the part's
  context's owner for a part's form, and the recorded decision. The branch
  stays a proposal until that decision exists.
- **Alternatives that keep the promise:** keep the original as a facade over
  the parts; let the context that needs a current value read the attribute
  from its writing part rather than hold a copy; on recovery, keep each
  published part's form offered over the recombined entity; or leave the
  design as it is. Register these as alternatives before the revision is chosen.

## Result

**Contracts.** Each part holds its context's attributes and behaviour under
that context's owner. Every part holds one identity, issued only by the
issuing party; no other part mints one. Each other part holds records for the
issued identities its membership rule selects, and retires them by its
retirement rule. Each attribute held in more than one part is written only by
its writing part; every other holder reads it there, or holds a copy that
only that part's changes update, within a stated freshness contract. No rule
relates attributes in different parts. Where the original is kept, it offers
the combined entity as a facade over the parts.

**Preserved obligations.** Preserve each context's observable behaviour and
every rule on the entity's attributes, as the general entry requires. A
read's former freshness that a copy's observable lag withdraws is not
preserved: it is dropped on its authorised revision, as is an element the
provider stops offering, as below. Recording a lag gives it no preservation
credit.

| Obligation | Disposition and discharger | Check |
|---|---|---|
| Hold and change each context's attributes and behaviour | Moved to that context's part | A replayed change per context touches one part |
| Identify each instance | Retained, as the one identity every part holds | Each part's records resolve to issued identities |
| Issue identities | Moved to the issuing part, which alone creates them | No part holds a record for an identity the issuer did not issue |
| Keep each rule on the entity's attributes | Retained by the part that holds every attribute the rule reads | Each rule's attributes lie within one part |
| Keep each shared attribute's holders in agreement | Introduced for the writing part and each copy's holder: one writer, one-way propagation, a stated freshness | No write to the attribute outside its writing part; each copy's lag measured against its contract |
| Retire an instance's records in every part | Introduced for each other part's owner, by its stated retirement rule | Records whose identity the issuer has retired, counted per part |
| Deliver the combined entity | Retained by the facade while it is kept; otherwise moved to the consumers that call the parts | Each consumer's operations compared on the same inputs before and after |
| Keep the both-way synchronisation from echoing | Introduced for the entity's owner during the transition; removed with the reverse synchronisation | A change applied by synchronisation fires no change back |
| Give each context's reads of a shared attribute their former freshness | Retained where the holder reads the writing part, or where no operation can observe its copy's lag. Otherwise dropped for that holder at the change that introduces the lag, on the revision the preservation precondition requires, with no preservation credit | Each holder's reads compared with the writing part's value; the revision record for each observable lag, dated no later than that change |
| Offer the original form, each of its attributes and each attribute's freshness | Assessed per element. While offered, retained by the facade or by the writing part. An element the owner stops offering is dropped at the change that stops offering it, on the owner's recorded authorisation, with no preservation credit, whether or not a known consumer remains. Where the form was never published and every consumer is inside the change, it is removed with those uses | The published form, element by element; the requirement record for each dropped element, dated no later than the change that drops it; the consumer inventory scopes who is affected, not whether a record is owed |
| Offer each part's published form | Kept while the part stays or a facade over the recombined entity offers it. A form that recovery stops offering, even while the original stays offered as a facade, is dropped at the change that stops offering it, on its owner's recorded authorisation, with no preservation credit, whether or not a known consumer remains | The published form of each part; the requirement record for each dropped form, dated no later than the recovery change; the consumer inventory scopes who is affected, not whether a record is owed |

**Costs and failure modes.** More units, and an identity every part depends
on; copies to keep within their contracts; operations that need attributes
of two parts and now need a coordinator; triggers that invoke each other
during the transition; a membership rule that omits instances a context
needs; a part that mints an identity of its own; an attribute that gains a
second writer; and, inherited from the general entry, parts that prove to
change together.

**Verification benefit (conditional field).** The claimed narrowing is
qualitative and holds for one kind of change. The local property is one
part's operations and the rules on that part's own attributes. A change
confined to those attributes and that behaviour is checked against the part
and its context's code only, because no other part holds or writes them. The
identity's issuance, membership and retirement, each shared attribute's
propagation from its writing part and its freshness, and the facade while it
is kept, are outside that boundary: they are checked across the parts that
hold them, as the whole entity was checked before. The composition
assumptions are the preconditions that no rule relates attributes in
different parts and that each shared attribute has one writing part. The
joint extent is the identity and the shared attributes, and their number
beside each part's own attributes is the proxy for how much the move
narrows; no counts or savings have been measured for this invented case.

## Check and recovery

Check **preservation** by replaying each context's operations before and
after each step; during the transition, by comparing the shared attributes
across the two stores; and after the drop date, by comparing each copy with
its writing part within the copy's freshness contract. These are proposed
checks, not results.

Check **improvement** by routing the next real change for each context: does
it touch only that context's part, and, where it is confined to the part's
own attributes, is it checked against that context's code only? A change to
a shared attribute's meaning is checked across its holders, as the
Verification benefit field states, and fails nothing. Falsifiers include a
write to a shared attribute outside its writing part; a record in a part for
an identity the issuer never issued, or a part that mints identities; a rule
broken because it read attributes of two parts; a change for one context's
reason that touches every part, which fails the inherited independence
condition; a copy that lags beyond its contract; and a published form or
attribute dropped, forward or in recovery, with no requirement record because
no known consumer remained, or because the original stays offered as a facade
while a part's published form is withdrawn. A facade kept for
consumers that need the combined entity is a supported stopping state, not a
falsifier. Both-way synchronisation still running after its drop date is an
unfinished transition: the Result's one-writer contract does not yet hold.

**Inverse/recovery.** Caller migration is not the boundary: once an
attribute or behaviour has moved into the new part, the original forwards to
it and is a facade over it, not the baseline, whether or not any caller has
moved. For the class form, removing the new part restores the baseline only
while the original depends on nothing in it: before any attribute or
behaviour has moved, or after each moved one has been moved back into the
original and every caller of the part has been moved back to the original.
A caller moved back to an original that still forwards keeps its dependency
on the part. For the stored form, the original store can be kept alone only
while it remains authoritative for every moved attribute and the
synchronisation has kept it current; once the new store is authoritative for
an attribute, that attribute's values are copied back before the new store
is removed, a forward repair rather than a rollback. Merging the parts back, or
removing a part, stops offering each form of a part that was published,
whether or not a known consumer uses it, and even where the original stays
offered as a facade or every known caller has moved back; it needs the
requirement record for that branch before the change that makes it. The source names no inverse. By our reading
of its listing as a special case of Extract Class, whose stated inverse is
Inline Class (the general entry's evidence), merging the parts back into one
entity behind the same interface is [merging units that change
together](entry-merge-units-that-change-together.md) where that entry's whole
predicate holds for the parts, as the inverse row states. The parts changing
together, or one owner being able to hold the combined responsibilities,
meets none of its conditions by itself. For stored records, the reverse direction is
Ambler & Sadalage's Merge Tables, which the register pairs with Split Table
as opposite intents (CM-20); each shared attribute keeps its writing part's
value, and the copies are dropped.

## Relations

Targets without admitted entries are deliberately named, unlinked
alternatives.

| Type | Target | Condition and reason |
|---|---|---|
| `specialises` | [Split by reason for change](entry-split-by-reason-for-change.md) | Inherited: that entry's whole predicate, with the entity as its unit and the contexts' reasons for change as its reasons (named reasons with the decisions they vary, observed divergence, independent modification, a statable interface), its preconditions, including preservation of observable behaviour whole, and its facade stopping state. Scope: where a copy's lag is observable, the narrowing holds only against the requirement as revised by that lag's recorded authorisation, and the withdrawn freshness is dropped with no preservation credit. Narrowed: the parts must hold the same instances. Added: one issuer of the identity every part holds, one writing part per shared attribute, and no rule across the parts. The source calls the move "A special case of Extract Class" |
| `alternative-to` | Baseline: leave as is, keeping the entity whole under its owner | The contexts' divergence is forecast, not observed; the entity's recorded changes rarely concern one context alone, or replayed changes touch every proposed part; or a rule, or a published one-step update, relates attributes that would go to different parts |
| `alternative-to` regroup | [Merge the entity with the current units it changes with](entry-merge-units-that-change-together.md) | The baseline has current units, such as a context's code that uses the entity, that replayed changes touch together with the entity, and that entry's whole predicate holds for them: combine them under one owner and compare. Keeping the entity whole is the baseline row, and recombining the proposed parts is the inverse; neither is this regroup. If the scoped design has no current unit that changes with the entity, record that structural fact rather than invent a pair |
| `requires` | [Hide a changeable decision](entry-hide-a-changeable-decision.md) | The identity the parts would share is built from attributes a context changes; an identity the owner issues must hide them first, the key-scale case of that entry, where its predicate holds |
| `alternative-to` | [Hide the shared attributes behind one owner](entry-hide-a-changeable-decision.md) | The attributes several contexts hold are one representation that a change to its meaning must reach in every context, and that entry's predicate holds; one owner holds them rather than one writing part with copies or reads |
| `creates-need-for` | [Derive redundant state](entry-derive-redundant-state.md) | A part holds a copy of an attribute another part writes, and the copy must equal the writer's value within its freshness contract; that entry's use-official-data-source delivery, by direct access or by replication, is a possible response where its predicate holds |
| `composes-with` | [Dual write, backfill and switch](entry-dual-write-backfill-and-switch.md) | The stored form moves attributes to a new store while the system keeps accepting writes, and that entry's predicate holds for them; its authoritative store at every stage is this entry's transition rule, and the source's both-way triggers are its synchronisation |
| `composes-with` | [Hold an identity and resolve it explicitly](entry-hold-an-identity-and-resolve-it-explicitly.md) | After the split, a part holds a reference into another part's state and changes or loads it through the reference, and that entry's predicate holds for that reference |
| `inverse-of` | [Merge the parts back into one entity](entry-merge-units-that-change-together.md) | That entry's whole predicate holds for the parts: at least one of its tests met by a recorded observation or a stated scenario, the reason for the split no longer holding, no consumer that depends on the parts staying apart, no isolation, trust, scaling or independent-ownership need keeping them apart, and a merged entity that joins no larger coupled cluster. Separate owners holding the parts do not by themselves meet any of these |

## Evidence

**Origin.** Adapted from the catalogue-moves register's CM-21: Schwentner's
Extract Specialized Entity, Extract Specialized Anemic Entity and Extract
Specialized Table, with Extract Specialized Service for the forwarding
sequence. The routing predicate, preconditions, near miss, cases, application
steps, transition, obligations and field structure are our synthesis. They
are not quotations or claims that the cited authors endorsed this entry. No
source code, diagram or long passage is reproduced.

| Claim | Support and limits |
|---|---|
| An entity that has grown too big in a monolithic domain model is split, carving a specialised entity into another context | Schwentner's before-condition for these moves, which the register records without naming the page that states it: "you’ve found a monolithic domain model. In this you have identified an entity that has become too big. The decision has been made to split it." (DDR web catalogue; full access; example sections empty). Via the catalogue-moves register, CM-21 (A: the catalogue was collected at a 2021 conference open space). Supports the entanglement and a signal. The source assumes the decision to split and supplies no selection guidance (the register's inference); the entry's predicate is the general entry's plus our synthesis |
| The class form's mechanics: a new class in the carved-out context, the old class holding and forwarding to it, fields and methods moved one at a time, callers migrated step by step, the delegating field removed | Schwentner, via the register's summary of CM-21 (A). The same forwarding sequence is Extract Specialized Service's, which the general entry already cites for its facade. Supports Application step 5 and the Transition field's class form |
| The move is a special case of Extract Class, and the table form a special case of Split Table | Schwentner: "A special case of Extract Class", and the table form "A special case of Split Table" (via the register, CM-21; A). Supports the `specialises` row. By our reading Extract Class is the general entry's alias, whose stated inverse, Inline Class, gives the recovery |
| The table form's transition: synchronising triggers on both tables, with a drop date | Schwentner, Extract Specialized Table: "Introduce synchronizing triggers on both the monolithic and the carved-out table. They must be invoked by any change to the data in the tables." and "Add a drop date to the triggers." (via the register, CM-21; A). Ambler & Sadalage's Split Table diagrams keep both tables in sync by triggers, each with a drop date (the register's summary, CM-20; A). Supports Application step 6 and the Transition field's stored form |
| The table form's trade-offs: triggers that invoke each other, and a carved-out table that holds only some rows | Schwentner, Extract Specialized Table: "Beware of the triggers triggering each other." and "Potentially not all rows existing in the monolith should also be present in the carved-out bounded context." (via the register, CM-21; A). Supports the echo obligation, the membership precondition and the costs |
| A split table is harder where access is spread widely | Fowler & Sadalage: "A more complex case is Split Table, particularly if the access to the table is spread widely across the application code." (2016; via the register, CM-20; A). Supports the Forces |
| The source keeps attributes in both parts and does not say which is authoritative | The register's reading of Schwentner's diagram, which keeps `number` and `price` in both contexts, and its record of what the source leaves empty: after-condition, invariant, near miss, and "which duplicated attribute is authoritative", which it names a `split-invariant` gap admission must fill (CM-21). Supports the need for the one-writer precondition; the condition itself is our synthesis |
| A holder can use the official source of an entity's data by direct access or by replication | Ambler & Sadalage, Use Official Data Source: "Use the official data source for a given entity, instead of the current one which you are using.", with direct access and replication as the two variants of its diagrams (intent and diagrams; summary access). Via the register, CM-22 (A). By our reading these are the two deliveries of a shared attribute to a part that does not write it, and support the `creates-need-for` row; [derive redundant state](entry-derive-redundant-state.md) carries the name as an alias |
| Parts that share state after an extraction risk lost updates | Stocker & Zimmermann's pitfall for Extract Operation: check that concurrent access from the two endpoints "does not cause issues such as lost updates, phantom reads, deadlocks" (IRC; full access). Via the register, CM-01 (A). Adjacent support at the API scale for the one-writer condition, which is our synthesis; the general entry records the pitfall without adopting it |
| Attributes that should not be duplicated are held once | Schwentner, Extract Shared Kernel: "Parts of the model are so common that they should not be duplicated." (via the register, CM-04; A). By [unify variants into a general unit](entry-unify-variants-into-a-general-unit.md)'s reading, a shared kernel is hiding's case. Supports the alternative row to hiding |
| An identity built from changeable attributes is hidden behind one the owner issues | The CM-13 disposition merged Ambler & Sadalage's Introduce Surrogate Key into [hide a changeable decision](entry-hide-a-changeable-decision.md) as that entry's key-scale case. Supports the identity-value precondition and the `requires` row, and answers the question that disposition handed here: which identity the parts share, and who issues it |
| The fourth signal's limit, that an entity's size alone does not meet the predicate: what the smell literature found of units flagged for their size | The catalogue-smells register's CS-04 collects the smells that are found by size, and says that the catalogue's split entries list no size as a signal. This entry's fourth signal does, in its source's words, with the limit that the size alone does not meet the predicate. The record's studies are of god classes and god components, flagged by a detector or put to practitioners; none is of an entity in a domain model, and the record has no study of a service. By the register's summary (its §4.6), agreement on which units to flag was poor and flagged units were often large by design. That is consistent with the limit, and no more. The studies of effect do not agree with one another, and are cited neither for the limit nor against it. [Splitting by reason for change](entry-split-by-reason-for-change.md), which this entry specialises, records the findings by kind in its Evidence, and the evidence register's disposition for CS-04 has the quotations. Via the catalogue-smells register, CS-04 (M and X for the studies, by that register's grading). The signal is left as written |
| The issuer, identity-value, membership, one-writer, no-spanning-rule and shared-instance conditions; the routing answer; the Boundary effect by parties; the requirement trigger on publication; the scoped verification benefit; the near miss; and the obligations | New synthesis. The requirement branch applies the pattern settled by `seed-contract-weakening-k142`, as in `split-an-operation-on-its-dispatch-flag` |
| This catalogue form improves selection or transfer | Hypothesis only; no application or comparative result for this entry |

All mechanism sources are advocacy-level (A), from catalogues read by the
catalogue-moves register. No source measures whether splitting an entity
between contexts pays off, and Schwentner's example sections are empty.

**Distinctions.** [Split by reason for
change](entry-split-by-reason-for-change.md) is the general move this entry
specialises; its result states an interface between the parts and nothing
about state they share, which its Evidence records without adopting. This
entry applies where the parts hold the same instances, and adds what that
case needs. [Hold an identity and resolve it
explicitly](entry-hold-an-identity-and-resolve-it-explicitly.md) starts from
navigation through a reference that changes or loads a peer's state; this
entry starts from one entity with no reference between its future parts, so
that entry's predicate fails before the move and may hold for a reference
after it. [Place a responsibility with the data it
uses](entry-place-a-responsibility-with-the-data-it-uses.md) moves a datum or
an operation to an existing owner; the Move Field and Move Method steps that
Schwentner names move each attribute and behaviour into the new part, and
need not meet that entry's predicate, which requires an owner that already
exists. [Shrink a unit to its true
invariants](entry-shrink-a-unit-to-its-true-invariants.md) splits a
consistency unit whose tying rule may lag, driven by contention; this entry
requires that no rule relate the parts at all, and is driven by the contexts'
reasons for change. Ambler & Sadalage's Split Table, which the source names
as its table form's general case, is evidence in that entry with no alias,
because its intent states no trigger for the split (the CM-20 disposition); this entry does
not specialise that entry. [Derive redundant state](entry-derive-redundant-state.md)
removes a stored answer that several units write; this entry creates copies
with one writer each, and that entry's delivery is one way to keep them.

**Kinds considered.** The register proposed `shared-decision`, one entity
carrying several contexts' decisions, with a `split-invariant` secondary,
since some attributes are duplicated in both contexts. This entry routes only
`shared-decision`: every context's code knows the one representation, and
each change for one context is made in view of the others'. Before the move
every attribute has the entity's one owner, so no state that one invariant
constrains spans owners, and the `split-invariant` concern is not yet
present. The duplicated attribute is a risk the move creates, and the
one-writer precondition and contract discharge it. A reader who classifies the case as `split-invariant`
keeps that rationale and reaches this entry by key.

**Recorded, not adopted.** Schwentner's before-condition takes the decision to
split as made. This entry does not: the inherited reasons and independence
conditions must hold. Which of the source's two duplicated attributes is
authoritative in its example is not stated there, and this entry does not
guess. Extract Specialized Service stays [split by reason for
change](entry-split-by-reason-for-change.md)'s evidence and gives no alias
here: a service holds no instances, so there is no identity for its parts to
share.

**What each source preserves.** Schwentner's pages state no invariant for
these moves (the register's "Empty"). Their listing as special cases of
Extract Class and Split Table does not state that they keep the parents'
invariants: Fowler's refactorings keep observable behaviour, and a database
refactoring keeps "both its behavioral and informational semantics" (Ambler &
Sadalage, via the register, §8.1). This entry credits Schwentner with neither.
Its preservation conditions, each context's observable behaviour, inherited
whole from the general entry, and every rule on the entity's attributes, are
its own (register §8.1); an observable lag in a copy is an authorised
revision with no preservation credit, not an exception to them. The
catalogue-smells register's record for CS-04 describes smells and studies of
them, and states no preserved property.

**Mining provenance.** Exact material used: the catalogue-moves register
`docs/research/catalogue-moves-a.md`, CM-21, CM-01 (Extract Specialized
Service's forwarding sequence and Stocker & Zimmermann's pitfall), CM-04
(Extract Shared Kernel), CM-20 (Split Table's synchronised transition and
Fowler & Sadalage's remark), CM-22 (Use Official Data Source), §1 (access and
licences) and §8.1; and the CM-13 disposition in the evidence register. Access
was full for Schwentner's catalogue pages and the *Interface Refactoring
Catalog*, and summary for Ambler & Sadalage's intents and diagrams. The
quotations are the register's, which it checked against its saved source
texts. Schwentner's catalogue states no licence and is summarised; the
*Interface Refactoring Catalog* is CC BY-ND and the books are summarise-only;
nothing adapts their wording.

The catalogue-smells merge used the summary that
`docs/research/catalogue-smells-a.md` gives, in its §4.6, of what was found
of the smells of its CS-04. The studies were open to that register. The new
row paraphrases the summary and quotes nothing; the quotations are in the
evidence register's disposition for CS-04. No alias. The register files
CS-04 under `shared-decision`, this entry's route.

**Lifecycle/trial rationale.** Active after mining admission. Untested,
because no actual application of this entry has been recorded. Known uses of
this exact entry: none.

**Admission record.** Author and admitter of revision 1: the commissioned
admission session `identity-split-entity-k244`; of revision 2: the
integration session `identity-split-entity-k247`; each acting under the
repository owner's commission for the catalogue's admission leaves
(`catalogue-breadth-k20`); of revision 3: the maintenance session
`publication-scoping-incidental-label-b-k553`, under the commission for the
catalogue's maintenance leaves (`catalogue-breadth-k20`).
Author and admitter of revision 4: the integration session `publication-scoping-incidental-label-b-integrate-k572`, integrating review `publication-scoping-incidental-label-b-review-k571`, acting under the same commission. Author and admitter of revision 5: the maintenance session `merge-inverse-rows-k576`, a child of `merge-inverse-whole-predicate-k242`, under the commission for the catalogue's maintenance leaves (`catalogue-breadth-k20`), with no review leaf; it remains self-admitted. Independence: **self-admitted** — each revision's author and admitter are one
session, so admission supplies no independent support; revision 2 applies the
findings of an independent review. Rationale: the full entry was read against
the entry form. The entry is the first to state a `specialises` relation: it
inherits the general entry's whole predicate, its preservation condition
included, and narrows it to parts that hold the same instances; an
observable lag in a copy enters only as an authorised revision with no
preservation credit, against which the narrowing is read. `shared-decision` answers `either`, because the move
is a design-time redraw and the answer chooses only how a part gets an
attribute another part writes. The Boundary effect separates, so the regroup
row is present: merging the entity with current units it changes with, or
the structural fact that the scoped design has none; keeping the entity
whole is the baseline. Removing the new part is a recovery only while the
original depends on nothing in it. The `transition` field is triggered by stored records,
consumers outside the change and a published form; `requirement` by
withdrawing the original form, an attribute it returned or a freshness it
gave, triggered by publication, not by the consumer inventory;
`checkability` by the claim that a change confined to one part is checked
against its context only, with the identity and the shared attributes outside
that boundary. The shipping-weight near miss tests the one-writer
(well-formedness) condition, the only clause it fails; the car-rental
contrast tests the no-spanning-rule (preservation) condition. The evidence
register holds the record.

**Revision record.** Substantive revision 5. Revision 1 was the first
admitted text. Revision 2, by `identity-split-entity-k247` integrating
review `identity-split-entity-k246`: the general entry's preservation
condition is inherited whole, and an observable lag in a copy is an
authorised revision of the read's freshness, dropped with no preservation
credit, in the predicate, preconditions, requirement field, Result,
`specialises` row and positive case; removing the new part is a recovery
only while the original depends on nothing in it, and the stored form's
recovery depends on which store is authoritative; the regroup row names
merging the entity with the current units it changes with, and keeping the
entity whole is the baseline. Mechanism, route, routing answer, aliases and
the other Relations targets are unchanged. Revision 1 had no recorded
application, so no exposure is carried. Revision 3, by
`publication-scoping-incidental-label-b-k553`, repairs the requirement
branch's Classification bullet under the guide's Conditional fields rule: a
still-published element labelled incidental needs its contract owner's
decision, only an evidenced never-published incidental choice or an authorised
revision lets the branch proceed, and an owed never-published outcome still
needs its accounting and approval for a drop. Changed with it as a material
claim: the Transition's second stopping state retired the original once each
consumer's owner had confirmed its move, and now says the owner of the
published form decides, on the requirement record; the requirement field and
the recovery cover a recovery change that stops offering a part's published
form; the last obligation row's check and a new falsifier agree. The routes,
routing answer, preconditions, near miss, contrast and relations are
unchanged, and no quotation was added. Revision 2 had no recorded
application either, so no exposure is carried; revision 3 is untested.
Consumers identify this text by its enclosing VCS commit or export digest. An
editorial change by `smells-reasons-and-size-k327` recorded, beside the
fourth signal's limit, what the catalogue-smells register's CS-04 reports of
units flagged for their size: the judgements of flagged units and the poor
agreement are consistent with that limit, and no more, and the studies of
effect are cited neither for it nor against it. No signal, alias, route or
relation was added. No claim changed.

Revision 4, by `publication-scoping-incidental-label-b-integrate-k572`
integrating review `publication-scoping-incidental-label-b-review-k571` (F4 and
F5), repairs the recovery branch twice. A retained facade over the original no
longer exempts a withdrawn part's published form: the field says the facade
keeps the original's form, not the part's, and names the part's context's owner
as authorising. The qualifier "outside the change" is removed from the field and
the recovery, which now key on publication whoever uses the form and even where
every known caller has moved back. The Authority row, Current promise, Proposed
revision, Affected consumers, the alternatives, a new obligation row and a
falsifier agree. The routes, routing answers, signals, near miss, contrast and
relations are unchanged, and no quotation was added. No earlier revision had a
recorded application, so no exposure is carried.

Revision 5, by `merge-inverse-rows-k576` under
`merge-inverse-whole-predicate-k242` (classification record
`docs/catalogue-evidence/merge-inverse-whole-predicate-k242.md`),
repairs two sites. The inverse row named merging's whole predicate and then
listed a test, the reason, the consumers and the isolation clause; it now
also names the merged entity's joining no larger coupled cluster, which that
entry counts as part of the whole. The Inverse/recovery paragraph named the
whole predicate and then listed three conditions, omitting the reason and the
consumers, so a reader would take its list as the predicate; it now hands
over to the inverse row and says that the parts changing together, or one
owner being able to hold the combined responsibilities, meets none of its
conditions by itself. The typed regroup row, the routes, signals, near miss,
contrast and requirement field are unchanged, and no quotation was added.
Revision 4 had no recorded application, so no exposure is carried.

**Agent premise.** The human-era premise behind a context's own part is that
each team reviews and changes only what its context uses, and that people
cannot hold a large entity's every use in mind. An agent reads the whole
entity cheaply, but it loads every context's attributes and rules to change
one, and a change that must be checked against another context's code costs
it that context's code too. Whether separate parts reduce an agent's errors
or its checking effort per change is a hypothesis for the trials. The
authority rules are facts of the design, not of who edits it: a second
writer of one attribute makes copies that disagree whoever writes the code.

## Examples

**Invented positive case.** In the bookshop above, the catalogue and
fulfilment histories show the two contexts' changes landing on different
attributes, never in one commit. The catalogue issues each book's identity
when a title is added. The fulfilment context holds a stock item for each
identity it stocks, and retires it when the catalogue withdraws a title and
the last copy leaves the shelf. The title is one fact: the catalogue writes
it, and fulfilment keeps a copy for packing slips, refreshed from the
catalogue's changes within an hour. Packing slips printed the current title
before, so the lag changes that read: the warehouse's owner records its
acceptance of the hourly freshness before the copy is introduced, as a
revision of the packing slips' freshness with no preservation credit, and no
title read is published outside the two contexts. The list
price stays in the catalogue part only. No rule relates the parts'
attributes. While the stock table is carved out, triggers keep both tables'
titles in step, with the catalogue's table authoritative throughout; the
triggers are dropped once the warehouse application writes only the stock
table. Replaying last season's shelving reorganisation and last month's
price change each touches one part.

**Invented contrast.** An invented car-rental company keeps one `Vehicle`
entity used by reservations (availability, rate class) and by maintenance
(service schedule, defects). The two contexts' recorded changes have
diverged. A designer proposes two parts sharing the vehicle identity that the
fleet register issues, and every attribute would have one writer. But the company's rule is that a vehicle booked for a
period is never scheduled for service in it, and a booking checks it at the
moment it is made. The rule reads the reservations and the service schedule
together, so it would span the two parts. Unlike the near miss, which fails
the one-writer (well-formedness) condition, this case fails the
no-spanning-rule (preservation) condition. Keep the availability and the
service schedule in one part, or keep the entity whole.
