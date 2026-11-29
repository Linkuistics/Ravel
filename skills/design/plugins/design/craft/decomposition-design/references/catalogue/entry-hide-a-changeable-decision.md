---
id: hide-a-changeable-decision
substantive-revision: 3
title: Hide a changeable decision behind one owner (information hiding)
kind: re-conception
entanglements: [shared-decision]
origin: adapted
lifecycle: active
trial: untested
admission: self-admitted
aliases: [information hiding, hide a decision likely to change, specify the interface in abstract state, concrete to abstract data type, use encapsulation, consolidate data access to reduce dependencies, escalating encapsulation]
conditional: [transition, requirement, checkability]
---

# Hide a changeable decision behind one owner

Adapted from row C1 of the combined decomposition-moves survey (DM:
`docs/research/decomposition-moves.md` in the Grove repository) and rows D29
and D31 of the combined compositional-reasoning survey (CR:
`docs/research/compositional-reasoning.md`). The synthesis row EK1.1 merges
them. The cases below are invented; they are neither executions nor results.
Selection comes first: read the route, its preconditions and the near miss
before the application. The [guide](guide.md) owns the vocabulary, questions
and counter-move rules this entry answers to.

One unit becomes the only holder of a decision that is likely to change, such
as a data layout, an encoding, a formula or a lookup strategy. Every other
party reaches the decision only through that unit's interface, and the
interface is specified in terms that do not mention the decision: abstract
state and domain operations, never the hidden members.

Where the decision was never part of a published interface, and every unit
that encodes it is inside the change, the move keeps every promise. Where the
decision is published, as a file format consumers read, a record other systems
parse, or fields and operations that expose it, a move that stops the owner
writing or exposing that form stops it delivering a published outcome, whether
or not a known consumer still uses it: publication and the current consumer
inventory are different facts. That branch earns no preservation credit, and
proceeds only once its [requirement change](#requirement-change) record is
complete.

## Selection

**Entanglement.** Several units each encode the same changeable decision. A
record layout is read field by field in three places; a rounding rule is
repeated in pricing, invoicing and reporting; a file format is parsed by every
stage that touches it. Changing the decision means finding and changing every
copy, and a missed copy fails silently. Each unit's correctness depends on
knowledge that none of them owns.

### Route: shared-decision

**Choose when:** A named decision is encoded in two or more units; the
anticipated or observed changes vary that decision rather than the operations
clients need from it; those operations can be stated without naming the
decision (in abstract state or domain terms); and one unit can hold the
decision together with the invariants of its representation. Check [the
preconditions](#conditions), especially the change-axis condition and the
specification condition.

**Predicate origin:** adapted. **Evidence:** [Evidence](#evidence), mechanism
claim. The decision list and the one-owner rule are Parnas's via DM C1; the
change-axis condition comes from Garlan & Shaw's counter-case in the same row;
the abstract-state interface is CR D29 and D31.

**Routing answer:** either.
**Question revision:** 2.
**Routing rationale:** the `shared-decision` question asks whether all
affected parties can consult one runtime decision owner within the required
latency and availability bounds. The owner this entry creates is a design-time
unit: the one place the decision is written and changed. It can be deployed
once and consulted by every party (`yes`), or built into each party as a
versioned copy that each interprets locally (`no`). Hiding applies to both;
the branches differ in the obligation left behind, which the Result names.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

**Boundary effect:** parameter-dependent on where the decision now sits. In
both cases two or more units encode it, as the route asks. When several units
each hold a copy, gathering them into one owner brings responsibilities under
one owner and separates nothing. When the decision lives inside one unit
alongside other responsibilities, with other units encoding it too, as the
stages that read that unit's record do, and the move extracts it into a new
owner, a responsibility currently under one owner is separated, and the
current-unit regroup alternative is owed. Its natural nomination merges the
units that share the decision so that one of them holds it internally
(Ousterhout's "bring all the information together", via DM-A). A decision
that one unit alone encodes is neither case: see the fourth contraindication.

<a id="conditions"></a>
### Conditions and route scope

The route above is this entry's only tag; every condition applies to it.

**Signals:**

- `shared-decision`: one change to a representation, format, formula or
  policy lands on several units, and a missed site is a defect.
- `shared-decision`: units change together without being structurally close,
  which co-change history can show; the survey reports such pairs exposing
  undocumented assumptions shared between modules (DM-A, Schwanke, Xiao & Cai
  2013).
- `shared-decision`: a record or a data structure is passed between stages
  that each interpret its layout, not only through operations.

| Precondition | Type | Evidence needed; enabling work if absent |
|---|---|---|
| The decision can be named, with every unit that encodes it | Well-formedness | List the sites. A decision nobody can name is not yet a hiding target; if no unit should own it, the concern is `missing-decision` |
| The changes that occur vary the hidden decision, not the operations clients need | Quality | Check the change history or stated change scenarios. Changes of algorithm or function scatter across an abstract-data-type design (Garlan & Shaw, via DM C1); choose the axis from the changes that actually occur |
| The clients' operations can be specified without naming the decision | Well-formedness | Write the interface in abstract state or domain terms. If clients need a characteristic of the hidden choice, such as its speed or order, see the contraindication below |
| Every client's observable behaviour is preserved when it moves to the owner's operations | Preservation | Compare each client's outputs before and after on the same inputs, including its edge cases |
| The invariants of the representation can be guarded by the owner alone | Preservation | If another unit can still write the representation, hiding is incomplete; that writer is a `split-invariant` concern |
| The owner's maintainer is named, the clients' owners accept the new interface, and a published form of the decision may be dropped where the move stops offering it | Authority | Published clients keep the old access until they move; see the transition below. Name, from the interface's own statement and not from the consumer search, whether the decision's format, record layout, fields or operations are published, and every known consumer outside the change that reads or writes them. Where the move stops offering a published form, its owner decides and the [requirement change record](#requirement-change) is completed first, even when every known consumer's owner has moved or none is known |

**Contraindications and alternatives.** If clients depend on a performance or
ordering characteristic of the hidden decision, hiding it breaks them, or they
code around it; [open the implementation](entry-open-the-implementation.md)
so they can choose the strategy, or publish the characteristic as part of the
contract. If the changes that occur vary the algorithm or the function rather
than the representation, hiding the representation isolates the wrong axis;
split along the axis that changes (see
[split by reason for change](entry-split-by-reason-for-change.md)). If no
further change to the decision is expected, leave it: the call overhead and
the forecasting cost buy nothing (DM C1). A further change is expected where
one is stated and not yet made. It is also expected where the decision has
changed before, unless a recorded ground says that it will not change again,
such as a system that is no longer changed. With that ground, an observed
change still meets the route's change clause, and this contraindication is
what says to leave. The ground is the designer's forecast, and this entry
gives no test of it. If one unit alone encodes the decision, the route's first
clause fails: nothing is gathered. Leave it, unless the unit changes for the
decision's reasons and for others, which is
[split by reason for change](entry-split-by-reason-for-change.md)'s case
where that entry's predicate holds.

**Near miss.** Three stages of an order pipeline each read a shipment record's
fields directly. A designer wraps the record in a class with one getter and
one setter per field, and calls the layout hidden. Every stage still asks for
the same fields in the same shapes, so a change of layout still changes every
stage. The distinguishing fact is the specification condition: the interface
names the decision it claims to hide. The second survey warns that a
fine-grained accessor facade still leaks structure (DM C1, DM-B M1). Replace
the getters with the operations the stages need, such as "weight for
carrier", "label address" and "is fragile".

**Forces.** Clients rely only on specified behaviour, and the owner can change
the decision and guard its invariants alone. The price is call overhead, the
cost of forecasting which decisions will change, and, at hundreds of modules,
a module guide to find the right owner (A-7E, via DM C1). Hiding is never
complete: clients can depend on observed performance (Kiczales, via DM-A) or
on any observable behaviour (Hyrum's Law, via DM-A). An interface in abstract
state needs an abstraction that is consistent, or reasoning over it is unsound
(CR D29).

## Application

1. The designer names the decision and lists every unit that encodes it,
   using the code, the change history and the stated change scenarios.
2. For each site, the designer writes down what the unit needs from the
   decision as an operation or a question in domain terms.
3. The designer specifies the owner's interface from those operations, in
   abstract state: its specification mentions no hidden member, and the
   representation's invariants are stated only inside the owner (CR D31).
4. Move one site at a time onto the interface, keeping each client's
   behaviour identical after each step.
5. Once no site inside the change reads the decision directly, and where the
   decision is published only after step 6's record, the owner makes the
   representation private. Record the decision as the owner's secret, with the
   change it anticipates, in whatever module guide the system keeps.
6. Where the decision is published, the owner keeps the old form beside the
   new interface. It retires that form, or makes the representation private
   against consumers outside the change, only after the requirement record
   drops the published form with its owner's decision, even when every known
   consumer's owner has moved or none is known. Where the decision was never
   published, the record states that finding instead.

**Transition (conditional field).** Where the decision is published, such as
a file format consumers read or a record other systems parse, the owner keeps
the old form available beside the new interface until each consumer has moved:
it continues to write the old format, or exposes the old fields through an
adapter it owns. The supported stopping states are the adapter beside the new
interface, with the decision's internal copies removed, or the interface alone.
The end condition says when the owner may retire the old form: each
consumer's owner has confirmed the move, and the requirement record that drops
the published form is complete with its owner's decision. Retiring a published
form drops it whoever has moved, so the confirmation never decides whether a
record is owed. For the replicated branch,
each party carries a copy stamped with its version, and the owner defines how
two versions in use at once are reconciled.

<a id="requirement-change"></a>
**Requirement change (conditional field).** Mandatory when the move stops the
owner writing or exposing a published form of the decision: a file format or
record layout that consumers read or parse, or fields or operations that expose
it, including the direct access to the representation that retiring the adapter
or making the representation private ends. It is mandatory even when every
known consumer's owner has moved or none is known, since the promise was
published whoever currently uses it. Where the decision was never published,
record that finding instead and leave the rest empty. Keep the record with the
campaign's requirement record, apart from the decomposition work, so that
dropping a form does not pass for a simplification.

- **Current promise:** the published form of the decision, with each field,
  operation or format rule it exposes and what it guarantees, including any
  characteristic of it that the owner published.
- **Proposed revision:** the owner's operations in abstract state as the
  interface, with each published form the owner stops writing or exposing named
  as dropped, and the point at which any adapter ends.
- **Classification:** whether each dropped form is a required user outcome, an
  external compatibility constraint, an incidental choice or a proposed
  revision, and the evidence. Calling a published form incidental does not
  bypass its contract owner: any still-published form needs that owner's
  decision. Only an evidenced never-published incidental choice, or an
  authorised revision, lets this branch proceed.
- **Affected consumers:** each known consumer that reads, writes or parses the
  published form, and whether it can use the owner's operations instead; or the
  finding that none is known, which does not retract the promise.
- **Authorising owner:** the party who owns the published form's contract, and
  the recorded decision. The branch stays a proposal until that decision
  exists.
- **Alternatives that keep the promise:** keep the adapter that writes the old
  form beside the new interface, which is the first stopping state of the
  transition, or leave the decision shared. Register these as alternatives
  before the revision is chosen.

## Result

**Contracts.** One owner holds the decision and all direct access to its
representation. Clients use the owner's operations, specified in abstract
state; no specification outside the owner mentions a hidden member. The
owner's invariants are visible to all code that can break them, and only the
owner's code can break them (CR D31).

**Preserved obligations.** Preserve every client's observable behaviour and
the decision's meaning, for clients that use the owner's operations and for
published consumers while the old form is kept. A published form the owner stops
writing or exposing is not preserved; it is dropped, as the last row says.

| Obligation | Disposition and discharger | Check |
|---|---|---|
| Encode and change the decision | Moved from every holder to the owner | No site outside the owner reads or writes the representation, except published consumers served by the owner's adapter while the old form is kept |
| Guard the representation's invariants | Moved to the owner | Invariant stated inside the owner; no outside writer |
| Relate the concrete representation to the abstract state clients see | Introduced for the owner, as an abstraction that must be consistent | A refinement or abstraction check, or tests stating the abstract behaviour (CR D29) |
| Keep replicated copies consistent enough (`no` branch) | Introduced for the owner, as a versioning and skew rule | Two parties at different versions on one scenario |
| Deliver a characteristic clients depend on | Retained with the owner if published; otherwise named, not removed | Record each dependence on unstated behaviour found during the move |
| Offer the published form of the decision to consumers outside the change | Where the owner keeps the old form beside the new interface, unchanged. Where it is retired, or the representation is made private against those consumers, dropped on its owner's recorded authorisation with no preservation credit, whether or not a known consumer remains. Where the decision was never published, nothing is dropped and the record says so | The published interface; the consumer inventory; the requirement record where a form was dropped |

**Costs and failure modes.** Call overhead and the forecasting cost (DM C1).
The wrong axis: a change of algorithm or function scatters across the owners
(Garlan & Shaw). Leaked characteristics make clients code "between the lines"
(Kiczales, via DM-A). At scale, without a module guide, responsibilities end
up "in two modules or in none" (Parnas, Clements & Weiss 1985, via DM-A).
The replicated branch adds version skew between parties. Retiring a published
form drops it, even where every consumer's owner has moved or none is known.

## Check and recovery

Check **preservation** by running each client's external operations on the
same inputs before and after every site moves, including the decision's edge
cases. These are proposed checks, not results.

Check **improvement** with one recorded change scenario that varies the
decision, such as a new layout or a new rounding rule: does it now touch only
the owner? Falsifiers include a scenario that still lands on a client, a
client that reads a field through an accessor with the same shape as before,
a client that fails because it depended on the old implementation's speed
or order, and a published form retired, or a representation made private
against consumers outside the change, with no requirement record because every
consumer's owner had confirmed the move or none was known.

**Verification benefit (conditional field).** The local property is the
owner's specification against its representation, checked once inside the
owner. Clients reason in the abstract vocabulary, and a hidden change leaves
their proofs or tests valid when no client specification mentions a hidden
member (CR D31; Leavens & Müller 2007, T). The abstraction's consistency and
any characteristic clients rely on remain composition assumptions. The
industrial report records state abstraction reducing contract size and the
"postcondition explosion" problem (CR D29; Chapman & Schanda 2014, R); no
measurement exists for this invented case.

**Inverse/recovery.** Inline the owner's operations back into the clients, or
expose the representation again behind the same operations. Recovery restores
the scattered copies; a published form that was retired returns only by a new
decision of its owner. If hiding failed because clients needed a characteristic
of the decision, the next candidate is opening the implementation, not the
old structure.

## Relations

Targets without admitted entries are deliberately named, unlinked alternatives.

| Type | Target | Condition and reason |
|---|---|---|
| `alternative-to` | [Open the implementation](entry-open-the-implementation.md) | Clients depend on how the hidden decision performs, not only on what it computes (Kiczales's limit) |
| `alternative-to` | [Split by reason for change](entry-split-by-reason-for-change.md) | The changes that occur vary algorithms or functions, not a representation |
| `alternative-to` | Baseline: leave as is | No further change to the decision is expected, or one unit alone encodes it; the third and fourth contraindications state each case |
| `alternative-to` regroup | [Merge the units that share the decision into one current owner](entry-merge-units-that-change-together.md) | The holders are few, change together, and one of them can hold the decision internally without a new interface |
| `alternative-to` | Publish the characteristic clients rely on as part of the contract (unlinked) | Clients need one stable property of the decision, such as a bound, rather than ignorance of it (Lampson, via DM-A) |
| `inverse-of` | [Inline the owner back into its clients](entry-inline-a-wrong-abstraction-into-its-callers.md) | The interface cost more than the change it anticipated |

## Evidence

**Origin.** Adapted from the combined research's C1 transformation and the
design choices D29 and D31. The routing predicate, preconditions, near miss,
cases, transition, requirement branch and field structure are our synthesis. They are not quotations or claims
that the cited authors endorsed this entry. No source code, diagram or long
passage is reproduced.

| Claim | Support and limits |
|---|---|
| Destination-selection knowledge can be concentrated in one routing owner | Catalogue-solutions CS-24: Hohpe/Woolf, [Dynamic Router](https://www.enterpriseintegrationpatterns.com/patterns/messaging/DynamicRouter.html), public problem/core solution and control-channel/rule-base explanation; [Message Router](https://www.enterpriseintegrationpatterns.com/patterns/messaging/MessageRouter.html), public problem/core solution and concentration explanation (bounded reconsultation of saved primary fetches; A: pattern arguments). General-form consistency with the existing lookup-strategy/one-owner mechanism only. Participants still supply their handling conditions. Neither a single router nor advertisement establishes several encoders, the correct change axis, decision-free client operations, exclusive invariant custody or preserved delivery. Registration freshness, trust, withdrawal, overlapping rules, source-specific order and rollout remain unadopted. No Dynamic Router alias, dependency route or complete discovery contract. |
| A computation's capabilities can be exposed in domain operations while its algorithmic detail stays in a separate mechanism | Evans, [DDD Reference](https://www.domainlanguage.com/wp-content/uploads/2016/05/DDD_Reference_2015-03.pdf), printed p. 44, via the catalogue-solutions register CS-06 (A: summary argument). Cohesive Mechanisms is consistent in general form with the existing domain-operation interface only. It establishes neither two encoders of a decision, its change axis, an interface independent of that decision nor exclusive invariant custody. No complete mechanism-extraction contract or alias is adopted. |
| Repeated deployment-binding choices can be gathered into one configuration owner | Rice and Foemmel, [Plugin](https://martinfowler.com/eaaCatalog/plugin.html), public summary/motivation, via the catalogue-solutions register CS-07 (A: illustrative factory scenario). Consistent with the existing repeated-encoding entanglement and one-owner mechanism only. Configuration supplies no proof of interface semantics, implementation conformance, invariant custody, safe rebinding or version transition. No measured improvement, routing implication, alias or complete Plugin contract is adopted. |
| A module is a responsibility assignment; begin with decisions likely to change and hide each from the others | DM C1 and DM-A §1.1 report Parnas 1972 (A: argument and example). Both surveys cite it, so the Parnas strand is correlated, not corroborated (DM §6.1) |
| Details likely to change independently should be secrets of separate modules; interfaces carry only assumptions unlikely to change | DM-A §1.1 reports Parnas, Clements & Weiss 1985 (R: the A-7E project) |
| Information hiding recast as invariance of decisions under environment change | DM-A §1.1 reports Sullivan et al. 2001 (T: a model applied to one example) |
| An ADT design loses on changes of algorithm and function | DM C1 and DM-A report Garlan & Shaw 1994's KWIC comparison (A) |
| Hiding an implementation is not generally possible; clients reimplement or code "between the lines" | DM-A reports Kiczales 1992 (A/R) |
| A fine-grained accessor facade still leaks structure | DM C1 reports DM-B M1 (A), a synthesis from Parnas; one survey's deduction |
| At hundreds of modules, hiding without a module guide leaves responsibilities in two modules or none | DM-A reports Parnas, Clements & Weiss 1985 (R) |
| Interfaces in abstract state control contract size; the abstraction must be consistent | CR D29 reports Chapman & Schanda 2014 (R) and Leino & Müller 2006 (T) |
| Specifications that never mention hidden members leave client proofs valid across hidden changes | CR D31 reports Leavens & Müller 2007 (T) |
| Hiding a stored representation behind an access interface is catalogued at the type, component and schema scales | The catalogue-moves register (CM-08) read HaRe's Concrete to Abstract Data Type, whose before-condition is that "the representation of the data is visible to all clients of the type."; the SEI report's Use Encapsulation: "Encapsulation acts by enforcing information hiding behind an interface.", after which "The strengths of coupling that previously went to responsibility A now go to the interface for A." (§6.3.1); and Bisig's ar/17, Consolidate data access to reduce dependencies, whose before-condition is that "different components might have different implementations of data access or even different underlying data stores." and whose result is that "The data source behind it should be transparent and easily replaceable." It saw only intents and diagrams for Ambler & Sadalage's Encapsulate Table With View, Add CRUD Methods and Add Read Method, cards for Fowler's Encapsulate Variable and Encapsulate Record, Cervantes & Kazman's slides for Encapsulate, and Lakos's slides for the fully insulating concrete class. All A. Supports the entanglement, the signals and the owner's interface |
| An accessor per field, or a view that mirrors a table, is a first step and not the move | Fowler: "Our key defense here is Encapsulate Variable (132), which is always our first move when confronted with data that is open to contamination by any part of a program." (ch. 3 Global Data); Ambler & Sadalage: "Wrap access to an existing table with a view.", renaming the table and giving the view the old name. Via the catalogue-moves register, CM-08 (A). **No alias:** Fowler's driver is contamination, a writer the invariant precondition names a `split-invariant` concern, and by our reading an accessor or view that mirrors the representation is the near miss if the move stops there. The view under the old name is the Transition field's owner-kept adapter, as it is for Rename Table (Fowler & Sadalage 2016, via the register). Ambler & Sadalage's paired Replace Method(s) With View and Replace View With Method(s) change the kind of access interface an owner offers, not who holds the decision |
| The value of hiding grows with the reach of the access, and it costs indirection | Fowler: "The value of encapsulation is proportional to the scope of the data access." (bliki SelfEncapsulation); Bisig: "Don't introduce multiple data access components."; Lakos's slides mark the extra indirection and per-object allocation of the insulating class. Via the catalogue-moves register, CM-08 (A). Lakos's cost supports the call-overhead force. Fowler's sentence is consistent with the fourth contraindication, for a decision that one unit alone encodes, and no more: it relates the value to the scope of the access and does not say that one unit gives none. Bisig's rule limits the number of access components, which is not the number of units that encode a decision, so it states nothing of that contraindication. It is consistent with the Contracts' one owner of all direct access, and no more: the record gives it as a trade-off, with no case. Lakos drives the insulating class by compile-time physical dependency, so it gives no alias (as at CM-51) |
| Exposing the representation again | HaRe, on the reverse direction: "It is likely that this transformation will only be invoked in circumstances where earlier refactorings have substantially simplified the representation of an ADT."; the SEI report's layering through inheritance removes Use Encapsulation (§8.4). Via the catalogue-moves register, CM-08 (A). Supports the recovery's second form. HaRe's simplification condition is recorded, not adopted |
| At the API scale, the published message is separated from the implementation types | Stocker & Zimmermann's Introduce Data Transfer Object, also known as Map and Wrap Representation Structure and Ubiquitous Language Wrapper, applies to "any API operation that uses an implementation type (for example, a domain class or a database-mapped entity) in a request or response message", and names among its smells "Anything exposed will be used according to Hyrum's Law."; afterwards "The implementation types can be changed without affecting the API.", and "This refactoring is fully backward-compatible because it only changes the implementation, not the structure of the message." Via the catalogue-moves register, CM-07 (A; CC BY-ND, so summarised). Supports the entanglement at the API scale and the Transition field. By our reading, the data-transfer object is the adapter the owner keeps for the published form, and the mapping, not the message, absorbs each change of the implementation type; a data-transfer object regenerated from the implementation type whenever it changes is the near miss. **No alias:** "data transfer object" also names the bundling device that [coarsening a chatty interface](entry-coarsen-a-chatty-interface.md) cites, so a key lookup would lead a reader who bundles calls here |
| Apply it where its value exceeds its cost, and only at the published boundary | Stocker & Zimmermann: "Do not over-eagerly apply this refactoring to all API operations, but use it only when its value is higher than its cost" and "DTOs are meant for communicating with external clients and should not be used internally in the API implementation." Via the catalogue-moves register, CM-07 (A). Supports the change-axis precondition and the baseline alternative. The catalogue uses the move to prepare six of its entries, three of which are admitted here as [letting the caller name the response content](entry-let-the-caller-name-the-response-content.md), [making each call finite](entry-make-each-call-finite.md) and [linking to related data](entry-link-to-related-data-instead-of-embedding-it.md). This entry's text implies no `enables` relation, so none is added |
| The owner can be a wrapper above a group of components whose details stay public to one another | Lakos: "Escalating Encapsulation – Moving the point at which implementation details are hidden from clients to a higher level in the physical hierarchy." (CppCon 2016 slide 535; summary access), in single-component wrapper, multi-component wrapper and wrapper package forms (slides 423–533; vol. I §3.5.10 headings). A wrapper component or package becomes the sphere of encapsulation and exposes only its own types. That the lower components stay public and reusable, and that clients use only the wrapper, is the register's reading of slides 449–532, not a quoted claim. Via the catalogue-moves register, CM-12 (A). Supports the owner's interface at the scale of a group: by our reading, the group's implementation types are the decision, the clients that use them encode it, and the wrapper states the capability without them. The record names no responsibility extracted from a lower component and gives no before-condition, so it shows neither case of the Boundary effect as that field is written, and this row credits none. **Alias:** escalating encapsulation, whose name denotes moving the point at which the decision is hidden, this entry's mechanism with the owner one level up. It is a different name from Lakos's escalation, an alias of [moving a responsibility to break a cycle](entry-move-responsibility-to-break-a-cycle.md), which moves mutually dependent functionality up. Lakos's sections on the overhead of wrapping and on misuse of the technique (vol. I §3.5.10.4, §3.5.10.10) were readable only as headings |
| **Recorded, not adopted:** hiding the lower components by withholding their headers | Lakos rejects "Hiding Header Files" as a "Bad Idea" because it convolves architecture with deployment and inhibits side-by-side reuse (slides 480–483; the reason is the register's summary). Via the catalogue-moves register, CM-12 (A). By our reading it concerns how a group-level owner is enforced, by withholding the lower components' interfaces at deployment, which this entry does not prescribe, so it supports no claim here |
| At the key scale, the decision is which attributes identify an entity, and the owner's interface is an identity it issues | Ambler & Sadalage's Introduce Surrogate Key (intent and diagram; summary). By our reading of its name, the entity's table gains a key that it issues, and references move to it. By our reading, this entry's predicate is met as written at that scale: every table that references the entity by its natural key encodes which attributes identify it; a change to those attributes' values or definition lands on each of them; a reference can name the entity by an identity the owner issues, without naming them; and the owner keeps them with their uniqueness rule. Consolidate Key Strategy's mechanics, "Choose a single key strategy for an entity and apply it consistently through-out your database.", is the same move for each key it drops, where the key it keeps is one the owner issues and each dropped key is a changeable attribute. Via the catalogue-moves register, CM-13 (A). Supports the entanglement and the owner's interface at the key scale. **No alias:** the register gives no before-condition for either, so the sources' driver is not known, as for Schwentner's Extract Specialized Service (CM-01) |
| The old key is kept beside the new one until its consumers move | The register's summary of the diagrams: they keep the old key columns with drop dates and add population triggers for the new key, and Consolidate Key Strategy's band is labelled "Deprecation Period". Via the catalogue-moves register, CM-13 (A). Supports the Transition field's old form kept beside the new interface. Ambler's data-repair page also names a cost, "Performance degradation during the transition period due to additional keys." This is recorded, not adopted, because the entry states no transition cost |
| Exposing the identifying attributes again | Ambler & Sadalage's Replace Surrogate Key With Natural Key, whose intent is opposite to Introduce Surrogate Key's (intents; summary). The sources do not call them inverses, and the pairing is the register's inference (CM-13, §4). By our reading of its name, references encode the entity's identifying attributes again. Via the catalogue-moves register (A). Supports the recovery's second form at the key scale |
| **Recorded, not adopted:** consolidating equally stable key schemes so that data structures join directly | Ambler's data-repair page: "Enables joining of data structures via common fields." By our reading the page is Consolidate Key Strategy's, the only one of the three the register says Ambler reclassified. Via the catalogue-moves register, CM-13 (A). Where no dropped key is a changeable attribute, this entry's change-axis condition fails for it. What remains is a quality comparison, joins that no longer pass through the owner, and the register records no before-condition, invariant or near miss for it. It supports no claim here and is not an entry (evidence register, disposition CM-13) |
| A constraint's rule is such a decision: its knowledge is centralised when it is volatile, and left with the units involved when it is stable | Riel's heuristics 4.11, "The semantic information on which a constraint is based is best placed in a central third-party object when that information is volatile.", and 4.12, the same knowledge "best decentralized among the classes involved in the constraint when that information is stable." (1996 list; summary). Via the catalogue-forces register, CF-11 (A: one-sentence statements). Supports the change-axis condition: a stable rule fails it, and its knowledge stays where it is. Riel's 4.9 warns that a class per constraint "Often this will lead to a proliferation of classes", recorded as a cost and not adopted as a condition |
| The criterion, the procedure and the change walk-through at their primary | Parnas 1972, which the catalogue-forces register read in full: "Every module in the second decomposition is characterized by its knowledge of a design decision which it hides from all others."; "We propose instead that one begins with a list of difficult design decisions or design decisions which are likely to change."; and, comparing two decompositions against a list of changes, "The first change is confined to one module in both decompositions." Via the catalogue-forces register, CF-01 (A: a thought experiment). This is the paper the first row reports through DM C1, so it is a confirmed reading, not a second source. Supports the mechanism. The register describes the walk-through as counting the modules each listed change touches, and the quoted sentence is one of its results; by that account it is the improvement check's method, a recorded change followed to the units it touches. The register gives the paper's kinds of decision in its own words: an input format, whether data is held in core, how characters are packed, whether an index replaces a stored copy, and whether sorting is done once or on demand. They are examples of a decision a unit can hold alone, as the opening paragraph's are. Parnas's 1979 restatement, "The interface must be general but the contents should not be." (IV.B; damaged OCR), is given without its context. It is consistent with the specification condition and is cited for nothing more |
| The principle, its forecasting cost and the guide at their primary | Parnas, Clements & Weiss, in the ICSE 1984 edition the register read in full: "system details that are likely to change independently should be the secrets of separate modules; the only assumptions that should appear in the interfaces between modules are those that are considered unlikely to change."; "Applying this principle is not always easy. It is an attempt to minimize the expected cost of software and requires that the designer estimate the likelihood of changes."; and "The module guide tells you which module(s) will require a change." Via the catalogue-forces register, CF-01 (R: the A-7E redesign, which its authors call tentative). The rows above report the same work through DM-A in its 1985 edition, so this too is a confirmed reading. Supports the Forces' forecasting cost and module guide, and Application step 5's record of each secret. The guide as a representation is the register's §5.1 row and is not disposed here |
| The criterion is restated as a pattern and as a red flag | Larman's Protected Variations: "Identify points of predicted variation and create a stable interface around them." (the record gives Larman's 2001 article, read in full; the register marks GRASP's pattern wording in general as secondary and to be checked, §8.1). Ousterhout's red flag: "Information leakage: opposite of information hiding - Implementation details exposed, other classes depend on them" (CS 190 notes; summary access, the book not read). Via the catalogue-forces register, CF-01 (A). Supports the Contracts and the change-axis condition in general form, and the Entanglement. Neither sentence states a case of several holders. **No alias:** the register records Protected Variations as a criterion, and its sentence names no holders to gather under one owner; information leakage is a red-flag name, which the register hands to `catalogue-smells` (§8.2) |
| Protection against a change nobody expects costs more than it saves | Larman, on the limits of Protected Variations: "Sometimes, the cost of speculative future proofing to achieve these goals outweighs the cost incurred by a simple, highly coupled “brittle” design that is reworked as necessary in response to true change pressures.", and "A good designer can identify the likely points of instability or variation and apply PV to those points but not others." (2001 article; full). Parnas, Clements & Weiss say the estimates of likely change "are based on past experience" and are checked by "formal review procedures" (§II; full). Parnas 1979: "No one can tell a designer how much flexibility and generality should be built into a product" (Discussion 3; damaged OCR). Martin, of the Open Closed Principle: "100% closure is not attainable. Closure must be strategic." (the record gives "Granularity" and the 2000 paper, read in full, and does not say which holds the sentence). Beck: "If one element can be insulated from a likely change in another at reasonable cost, then it’s worth doing sooner rather than later. Breaking other forms of coupling will be more expensive and might be better defered until just before a triggering change." (newsletter, the source's spelling; summary access). Khononov's case: "given that’s a legacy system, and it’s not going to change, it’s fine to take its data from its database" (summary access, the book not read; CF-03's record cites coupling.dev for him, and CF-80's places the same case in an interview). Via the catalogue-forces register, CF-03 (A). These are general statements of one limit, and none states a case of several holders. They are cited here and in no other entry because the register pairs the limit with CF-01, whose criterion is this entry's. They support, in general form, the route's change clause, the change-axis precondition, the forecasting cost in the Forces, the third contraindication and the baseline alternative. By our reading, Khononov's case is one system reading another's data, and it is the third contraindication's case as revision 2 states it: a system that is not going to change is the recorded ground for expecting no further change. Whether the route's change clause also fails there turns on whether a change was observed, which the sentence does not say. Parnas, Clements & Weiss's estimates from past experience are, in general form and by our reading, why that contraindication takes a decision that has changed before as one expected to change again. Beck's timing, just before the triggering change, is his advice on when to act and is not a condition here. No source says how likely a change must be, and this entry states no threshold. Larman's contrast of novice and expert designers and his two first-hand cases are anecdote by the register's account and are not used |
| A detail a client needs cannot be hidden from it | Ousterhout's false abstraction: "The backspace method in the original version of the text class was a false abstraction. It purported to hide information about which characters are deleted, but the user interface module really needs to know this" (extract §6.4; full access to the extract, the book not read). Via the catalogue-forces register, CF-04 (A). By our reading the case fails the specification precondition: what the client needs includes the decision, so its operation cannot be stated without it. The register reads the sources as widening the first contraindication from performance and order to any detail a caller needs. The contraindication is left as written, since widening it would change a claim; the precondition, for which speed and order are examples, is where this case is refused. The alternative the register names, [opening the implementation](entry-open-the-implementation.md), does not fit the case: that entry asks that the need concern how the supplier computes, not what, and the client here needs a result. Ousterhout's remedy as quoted, "When the details are important, it is better to make them explicit and as obvious as possible", names no mechanism. The register's CF-06 record reads the same example as an interface shaped by one caller. That form is now admitted as [generalising an interface shaped by one caller](entry-generalise-an-interface-shaped-by-one-caller.md): where that entry's predicate holds for the operation, a detail that the caller's named tasks choose differently is supplied by the caller in its compositions. A detail that they all choose alike can stay fixed in the provider's operation, and that entry does not claim that it moves. No alternative is added to this entry's contraindications, since that would change a claim. **Recorded, not adopted:** his observation, "user interface developers are likely to read the code of the backspace method in order to confirm its precise behavior.", as a signal against hiding, which the register proposes. It adds no fact that the specification precondition does not ask for directly |
| **Recorded disagreement, not resolved:** abstraction over data as a cause of complexity | Moseley & Marks: "un-needed data abstraction actually represents another common (and serious) cause of complexity." (§9.2.4; full). Via the catalogue-forces register, CF-04 (A: argument). The register reports that they argue against a kind of encapsulation Parnas advocates, and that neither source cites the other. That the two differ by who needs the detail is the register's inference, not either source's. The sentence gives no test for un-needed, so it supports no condition here. It is recorded so that the entry does not read as uncontested |
| **Recorded, not adopted:** disclosure by design, with its use restricted | Parnas, Clements & Weiss: "We found that it was not always possible to confine information to a single module in a real system." Their remedy: "the use of modules that provide such information is restricted." (§"Restricted and Hidden Modules"; full; the first sentence is quoted in the register's CF-52 record, to which CF-04's points). Via the catalogue-forces register, CF-04 (A in that record; CF-52's record grades the A-7E report R). By our reading this is a way hiding is incomplete that differs from the two the Forces name, clients that depend on observed performance or behaviour: here the owner discloses on purpose. It is not added to the Forces, and restricting who may use a revealing interface is not added as a third alternative in the first contraindication. No admitted entry carries that form (the evidence register's CF-52 disposition), and the quoted sentences do not say which units may use such an interface or what a unit denied it does instead. The catalogue-coordination register's CC-55 record read the same edition in full (pp. 410 to 415) and quotes both sentences again, with the purpose, "To reduce the cost of software changes", the mark that indicates a restricted interface in the module guide, (R), and what its users bear: "programs that use it may have to be revised if the avionics computer is replaced by another computer." Via CC-55 (A). The register proposes the form as a contraindication whose alternative is a declared, restricted leak, and moves the cost to "the few users"; *few* is the register's word. By our reading the cost sentence's "it" is a restricted interface, and the sentence ties the information that it reveals to the avionics computer: a program that uses it accepts revision when the computer is replaced. The record does not show the referent, and it does not say what the information is or why programs need it. It still gives nothing on the three questions that the CF-52 disposition left for a primary read: which units may use a restricted interface, how the restriction is kept beyond its mark, and what a unit denied it does instead. A full read that quotes no sentence on them is no check of them. So the record does not show whether the case is the first contraindication's, a performance or ordering characteristic that clients depend on, the specification precondition's, a detail a client needs, or neither. Adding the restricted form as an alternative, or as a contraindication of its own, would change a claim, and it stays not adopted |
| Strong shared knowledge is weakened to a contract where it crosses a boundary | The connascence catalogue: "Stronger connascences are more acceptible within a module. Weaker connascences should be used between entities that are far apart (in separate modules or even codebases)." (connascence.io, the source's spelling; full access), and Weirich: "As the distance between software elements increases, use weaker forms of connascence." (slides; full). Khononov names integration through private interfaces as the strongest of his levels, "Intrusive coupling occurs when private interfaces are used for integration.", and advises turning a shared model into a contract where that is possible, with the limit "Sometimes you have to share a model." (the record cites coupling.dev; summary access, the book not read). Via the catalogue-forces register, CF-05 (A). Supports, in general form, the Entanglement at the integration scale and the Contracts, for the half of the rule that weakens what crosses a boundary. By our reading, a consumer that integrates through a private interface or a shared model encodes the provider's representation, and a contract stated without that model is this entry's interface, as the data-transfer-object row above reads it at the API scale. Khononov's limit gives no reason for sharing a model and is recorded as his. His exception for shared knowledge that is not expected to change makes, by our reading, the same point as his legacy case in the row on unexpected change above. The other half of the rule, keeping strongly coupled parts in one unit, is cited in [merging units that change together](entry-merge-units-that-change-together.md). **No alias:** connascence and integration strength name kinds of coupling, not this move. The register notes that no admitted entry states the rule as a whole, and none is written here: each half is cited in the entry whose move it is. Khononov's balance rule and the strength orders are selection aids in the register's §5.1 and are not disposed here. Page-Jones's guideline reached the register only through a secondary account and is not used |
| Without a module guide, responsibilities end up in two modules or in none, read at its primary | Parnas, Clements & Weiss, in the ICSE 1984 edition the register read in full: "When we tried to work without the guide numerous problems slipped between the cracks and responsibilities ended up either in two modules or in none." Via the catalogue-forces register, CF-91 (R: the A-7E redesign). This is the report that the row above on hundreds of modules gives through DM-A in its 1985 edition, so it is a confirmed reading, not a second source. Supports the Costs' sentence on working without a module guide, and the module guide in the Forces. Their test of a module's division into submodules, which the same record quotes, is cited in [splitting by reason for change](entry-split-by-reason-for-change.md), whose result it bears on; this entry divides nothing. The form of CF-91 that the register calls new, an owner invented for a responsibility that no domain concept can hold without harm to cohesion or coupling, is not an entry and is cited for nothing here (the evidence register's CF-91 disposition) |
| Units change together without being structurally close, which co-change history can show (the second signal): a pattern defined on that observation, and what its authors' data show of it | Mo, Cai, Kazman & Xiao 2015 define a pattern, Implicit Cross-module Dependency, on two modules between whose files there is no structural relation, where files of one "change together with one or more files in m2 more than cochangethr times", and "In this work we assume cochangethr to be 4." Their 2019 revision, whose form of the pattern is the Modularity Violation Group, has "Here, we uniformly assume a cochangethr of 2." (2015 §III.B.2 and 2019 §3.2.2; both read in full). Via the catalogue-smells register, CS-02 (M: 10 and then 19 projects). Our reading: the definition is consistent with this signal's observation, and no more. It is narrower. It asks for no structural relation at all between the files of two modules, with a count above a threshold, and its modules are groups of files which, by the register's account, are derived from a design-rule hierarchy and are not packages (its §4.10). A definition says what is looked for, not what the units share. Cai and Xiao are named among the authors of these papers and of the paper that the signal cites through DM-A. If they are the same two people, as we take them to be, the two are correlated sources and not independent ones. Azadi, Arcelli Fontana & Taibi's entry for the same pattern gives a reading of it: "the highlighted correlation between two, or more, classes that seem to change together can be employed to discern a single responsibility that has been split among more than one class." (§IV.11; full; A). It is consistent with the signal, and no more: it does not say that the classes are structurally apart, and it speaks of a responsibility, where this entry gathers a decision. It is as consistent with the `yes` branch of [merging units that change together](entry-merge-units-that-change-together.md), units that share one decision, and is cited once, here, with the pattern that it reads; a visible trade-off. **What the papers' data show**, by the kind under which the record files each. They limit what the signal can be taken to show. *Judged:* by the register's report, one of the nine instances detected in a commercial system was shown to its architect, who confirmed it as one that "revealed a fundamental problem that was not detectable by other tools." The register found no owner's judgement of co-change instances beyond that architect's (its §6). *Selectivity:* with the threshold at two, the 2019 form flags between 47% and 58% of the files of several projects (the register's reading of the paper's Table 2, not a quotation). *Measured effect:* in the 2015 paper it is the weakest of the four patterns measured, and its files are less bug- or change-prone than average on at least one measure in four of ten projects (the register's reading of Table VIII). The register gives the authors' own limit on their detection as "a retrospective analysis" (its §4.4, which does not say which paper). *Wording:* Mo et al.: "The more often two structurally unrelated files change together, the more likely that there are implicit dependencies between them". *History:* Mo et al. 2015: "for projects where this information is not available, it is impossible to detect these architecture issues." A new design has no history, and the change-axis precondition also takes stated change scenarios. So the observation opens the question and does not answer it. A count of co-changes names no decision, and the route asks for a named decision that two or more units encode and that the changes vary. The signal is left as written. Its own text reports one study's favourable finding, and these limits do not travel with it; the evidence register records that for the maintainer |
| **Recorded, not adopted:** a co-change threshold in the second signal | The catalogue-smells register's CS-02 proposes the predicate for the signal with its threshold stated, and its §4.2 infers that a signal worded as a count brings its threshold into view. A threshold is not added. The authors use four in one paper and two in the next, and say that "Changing the value of the thresholds will change the result sets." (register §4.12). A number in the signal would be a measure that this entry does not state, with no case for either value; the row above gives both values. The register also proposes the selectivity figures as the reason that the signal needs the change-axis precondition. Nothing is added for that: the route already sends a reader to the preconditions. Mo et al.'s remedy is that such modules "have harmful implicit dependencies that should be removed", which names no mechanism and supports no field. Via CS-02 (M). The record's Exceptions field says that none is stated, and its Empty field that it holds no remedy with steps, no exception and no precision figure. Richardson's sentences in the same record fit the signals of several entries and are cited in none; the evidence register's disposition for CS-02 lists them. The signals are unchanged |
| A provider's implementation that its interface shows, and one owner for what units share: what the smell catalogues say | Stocker & Zimmermann's smell index: "The implementation data model is leaking through the API." (the *Interface Refactoring Catalog*, read in full; A; CC BY-ND, so briefly quoted). The record lists three of the index's smells, Leaky encapsulation, Tight coupling of data contract and Sell what is on the truck, and does not assign the sentence. Our reading: it is consistent with the Entanglement at the API scale, as the row above on the published message reads it, and no more: it names no change, and no consumer that reads the model. The record also quotes the catalogue's sentence on Hyrum's Law, which that row has through the catalogue-moves register, and Ousterhout's on details that are important, which the row on a detail a client needs has through the catalogue-forces register; neither is cited again. Fowler's remedy for modules that trade data is a third module that holds what they have in common, or Hide Delegate, so that another module acts as an intermediary (*Refactoring*, ch. 3; the publisher's excerpt, full access; A). The record lists his Insider Trading and the first edition's Inappropriate Intimacy and does not assign the sentence; by the page reference in it we read it as the second edition's. Read against the route, its first half is consistent with the Contracts' one owner of what several units share, and no more: it names no decision, no change that varies one and no operations stated without one. A new unit that both depend on is also a placement of [moving a responsibility to break a cycle](entry-move-responsibility-to-break-a-cycle.md), whose route starts from a cycle, which the sentence does not state. Its second half names an alias of [hiding a delegate behind its server](entry-hide-a-delegate-behind-its-server.md), and shows no clause of that route: it names no client that reaches a service by navigating from a server. The sentence is cited once, here; a visible trade-off. Via the catalogue-smells register, CS-10 |
| **Recorded, not adopted:** intimacy between classes and the degrees of deficient encapsulation as signals, with what owners say of exposure; a client that goes round a subsystem's interface; a shared transfer object as a cost; the course notes' exceptions | The catalogue-smells register's heading says that CS-10 duplicates this entry's signals. The signals are a change that lands on several units, units that change together, and a record or structure whose layout each stage that receives it interprets. The third is the nearest to the two smells that the record's studies cover, exposed data and intimacy between classes, and it is neither. Exposed data is data that other classes can reach, and shows no stage that interprets a layout; the rule that flags it is recorded, with the finding on it, in [stopping the exposure of a mutable representation](entry-stop-exposing-a-mutable-representation.md). Intimacy shows two units that use each other's internals, where the signal has a structure handed from stage to stage. It is not added as a signal, and what the record has on it is here, cited neither for nor against the entry's claims. *Perception:* Palomba et al. 2014 list both smells among those "generally not perceived by developers as design problems", and quote an original developer: "Thus high coupling between these two classes is justified from my point of view" (34 subjects, 10 of them original developers; the record does not give the developer's reason). The same study, of design principles in general: "apparent violations of OO design principles, such as high levels of coupling or the absence of information hiding, do not necessarily reflect problematic situations. Sometimes they are simply the result of conscious choices made by developers." (register §4.3). The record has no study of the effect of intimacy, and says that no detector study judges instances. The register proposes the 2014 study as evidence that owners accept some exposure knowingly. It is consistent with the entry's leaving a decision where it is, and no more: the study gives no ground on which an owner left one. It is as consistent with the grounds on which the other entry leaves exposed state, and is cited once, here, since it names coupling and information hiding; a visible trade-off. **Degrees of exposure.** Ganesh, Sharma & Suryanarayana's two degrees of deficient encapsulation, which the register proposes as two signals for this entry and for the other, are cited in the other. Neither is added here. The lenient degree describes access that is declared and not required, so by its own terms it shows no second unit that encodes anything, which the route's first clause asks for. The vulnerable degree's first clause, implementation details that are exposed, names no second unit and no change, and the harm that it names, the corruption of state, is the other entry's kind. **A subsystem's interface.** The taxonomy's entry for a subsystem interface that clients go round restates Lippert & Roock: "The clients actually unauthorizedly expand the subsystem-API." It is a thin entry and secondary, and the primary was not read (register §7 and §8.1), so nothing is adopted. As restated it is consistent with the Entanglement at the scale of a group, as the row above on a wrapper above a group of components reads it, and no more. It is as near the third signal of [restricting dependencies to declared paths](entry-restrict-dependencies-to-declared-paths.md), units whose permitted users are written nowhere; the register lists the same taxonomy entry under a second candidate, which specialises that entry. **A cost.** Stocker & Zimmermann, of the transfer object: "If multiple clients use the same DTOs, they might indirectly also be coupled consequently." No field states that clients are coupled through the form that the owner keeps for them. It is one sentence with no case, and no cost is added. The entry already leaves a decision with its holders, or counts a cost of hiding it, in these fields: a decision that one unit alone encodes, in the route's first clause and the fourth contraindication; a decision of which no further change is expected, in the third contraindication; the baseline relation and the leave-it case; the contrast, where the changes do not vary the decision; a client whose behaviour would not be preserved, and a client's owner who does not accept the interface; the old form that the owner keeps beside the new interface for published consumers; the recovery and the inverse relation; and, as costs, call overhead, the cost of forecasting, the module guide, the consistency that the abstraction owes, version skew on the replicated branch and the Forces' sentence that hiding is never complete. The nearest is the old form kept for published consumers, which by the row above on the published message is what a transfer object is. **Secondary exceptions.** Course notes on the design-smell book, which the register paraphrases without a quotation, excuse access between a nested class and its enclosing class, direct field access chosen for performance, and a low-level helper that no outside client uses; the register proposes the last as a near miss. The book was not read, so none is adopted (register §8.1), and the tests for a near miss were not reached. As paraphrased, the nearest fields are the first contraindication and the contrast for performance, and the fourth contraindication for the helper, on our reading that a helper which nothing outside its unit uses is encoded by that unit alone; no field is near the nested class. The catalogue-smells register files Ousterhout's information leakage under this candidate and quotes nothing of it, so the row above on the red flag is as it was and the name still gives no alias. The evidence register's disposition for CS-10 has a general sentence of Fowler's that is cited in no entry, with what supports no field. The signals, the contraindications and the near miss are unchanged. Via CS-10 (A; M for the study) |
| **Recorded, not adopted:** an unstable interface as a signal | Richardson: "Of course, not all changes can be hidden but it’s a design smell if a module’s interface is unstable." (a 2020 post; full access). The catalogue-smells register proposes it as a signal that the interface names the decision. It is not added. The signals describe a decision that several units encode, before the move. An interface that changes with what it was to hide is what the near miss, and the falsifiers of the improvement check, describe after one. The sentence does not say why the interface is unstable: where the changes vary the operations that clients need, the change-axis precondition fails. That the interface names the decision is the register's inference. The sentence is one line with no case, and a new signal would be a material change. The register gives his remedy as stabilising the interface so that it "encapsulates the much larger implementation." The fragment is consistent with the Contracts, in which no specification outside the owner mentions a hidden member, and no more. An interface whose changes reach its users is also the before-state of other entries, [inverting a dependency](entry-invert-a-dependency.md) and [generalising an interface shaped by one caller](entry-generalise-an-interface-shaped-by-one-caller.md) among them; the sentence is recorded here only, where the register proposes it. Via the catalogue-smells register, CS-55 (A) |
| Behaviour that several outputs share, a rule from the requirements, and information that several devices share, each made one module's secret: the A-7E guide's shared modules | Parnas, Clements & Weiss, of their Shared Services module: "we have identified a set of modules, each of which hides an aspect of the behavior that applies to two or more of the outputs."; of a System Value submodule: "The secrets of a System Value submodule are the rules in the requirements that define the values that it computes."; and "Information that applies to more than one device is considered a secret of the Extended Computer" (ICSE 1984 edition, pp. 410 to 415; full; the record does not say which page holds each sentence). Via the catalogue-coordination register, CC-55 (A; the authors call their conclusions "tentative as they have not been confirmed by the production of a running program."). Our reading: the first and third sentences describe the design after hiding, in which one module holds what applies to two or more outputs, or to more than one device. They are consistent with the Contracts' one owner, and no more. Their "applies to" names outputs and devices, not units that encode the behaviour or the information, and neither sentence gives a before-state or a change, so neither shows the Entanglement, a signal or a clause of the route; the rows above on the principle and its forecasting cost give the source's criterion. The second sentence makes a rule from the requirements a module's secret. It is consistent with the opening paragraph's kinds of decision, a formula among them, and no more: it names no other unit that encodes the rule. The record calls the Extended Computer the enclosing module, and the quotation does not say which module encloses which, so the row on a wrapper above a group of components is not credited. Two other `shared-decision` routes take a decision in several units. [Moving a decision into its scope of control](entry-move-a-decision-into-its-scope-of-control.md) asks for a decision computed in several units, or computed in one and acted on alike by its callers, and for one unit placed so that every unit the decision affects is invoked by it, or under it. [Unifying variants into a general unit](entry-unify-variants-into-a-general-unit.md) asks for variants that offer common operations and differ at variation points. Neither the Shared Services sentence nor the Extended Computer sentence states an invocation, a placement under a unit, common operations or variation points, so both are cited once, here, where the record's heading puts them; a visible trade-off |
| **Recorded, not adopted:** a duty of the owner to signal events, as an Application step | Parnas, Clements & Weiss: "Each System Value submodule is also responsible for signaling events that are defined in terms of the values it computes." Via the catalogue-coordination register, CC-55 (A), which reads it as "a value's owner also signals its changes" and proposes the duty as an Application step. The events are run-time events over the values that the submodule computes. The decision this entry hides is a design-time one, the rule that computes them, and no field of the entry concerns run-time notification. By our reading such an event is stated in the values the owner computes and not in the rule that computes them, which is consistent with Application step 3's interface in abstract state, and no more. A duty to signal is a step that the entry does not state, and adding one would be material. The source gives it for one design's modules, with no case in which hiding needed it. The steps are unchanged |
| The change-axis and specification conditions, the accessor near miss and the `either` routing answer | New synthesis from the sources' failure statements and the question's revision-2 audit |
| At the API scale, a message vocabulary maps implementation data rather than exposing implementation definitions. **Recorded, not adopted:** metadata interpretation as a new duty | Zimmermann, Stocker, Lübke, Zdun and Pautasso's MAP Data Element, public Problem/Solution, freshly read (A: pattern argument), recommends dedicated request/response data elements mapped from business-logic data. Via the catalogue-evolution register, CE-02 / MAP-18. This supports the existing API-scale separation described in the data-transfer-object evidence row, in general form only. It supplies no named changeable decision encoded by several units, abstract-operation condition, owner-held invariant or preservation result. MAP Metadata Element, public Problem/Solution (CE-02 / MAP-21; A), adds interpretation information for message receivers. That information is exposed, not made an owner's secret; no existing field requires adding or processing metadata. No new duty is adopted. Neither page establishes a mutable alias into an owner's state, so neither is evidence for `stop-exposing-a-mutable-representation`. No alias, route, step or relation is added |
| The requirement trigger on publication of the decision's form rather than on the consumer inventory; the transition's end condition, which says when the owner may retire the old form and never whether a record is owed; the authority precondition's drop clause; Application step 6, the obligation row and the falsifier that carry them | New synthesis in revision 3. The branch applies the pattern settled by `seed-contract-weakening-k142`, as in `give-peers-a-higher-level-owner`, and `replace-inheritance-with-delegation` revision 2. No source that this entry cites states it |
| The third contraindication's account of when a further change is expected, the fourth contraindication and the scope of the Boundary effect's two cases | New synthesis in revision 2. The costs that an unexpected change does not repay are DM C1's, and the row on unexpected change above gives the general statements. No source that this entry cites says when a decision that has changed will not change again, or gives a case of a decision that one unit alone encodes |
| API data operations can be grouped at a boundary that protects state | Zimmermann, Stocker, Lübke, Zdun and Pautasso's MAP Information Holder Resource and Master Data Holder, public Context/Problem/Solution, freshly read (A: pattern arguments). Via catalogue-evolution CE-04 / MAP-07/11. Coordinated access operations and consistency-preserving manipulation are consistent with the existing API-scale owner-operation approach, and no more. Neither gives this entry's shared changeable decision, abstract interface, exclusive invariant control or preservation result; a data-oriented endpoint can still expose the representation, and other information-holder types can share backend access. Reference Data Holder (CE-04 / MAP-13) permits read-only access and local copies, not an intervention that hides a decision; it is recorded, not adopted. No master-data deletion/reference duty, freshness/version rule, read-only restriction, alias or route is added |
| Endpoint-address discovery can sit behind a dedicated lookup owner | Zimmermann, Stocker, Lübke, Zdun and Pautasso's MAP Link Lookup Resource, public Context/Problem/Solution, freshly read (A: pattern argument). Via catalogue-evolution CE-06 / MAP-10. Consistent with this entry's already-named lookup strategy and one-owner mechanism, and no more. A directory returning concrete addresses does not establish an interface that hides every address characteristic, several encoders of one decision, exclusive invariant control or preservation. No lookup freshness, authorization, version-routing, failure or migration duty is adopted. No alias or dependency-tangle route is added |
| Concentrating query construction can reduce duplicated query logic | Catalogue-solutions CS-19: Edward Hieatt and Rob Mee, [Repository](https://martinfowler.com/eaaCatalog/repository.html), public intent and complete motivation (fresh primary read; A). General-form consistency evidence for the existing repeated-encoding/one-owner mechanism only. Complex domains and heavy querying are source motives, not a catalogue threshold. Declarative client query specifications do not establish a named changeable decision, the correct change axis, a representation-independent interface, exclusive invariant custody or preserved query outcomes. Evans’s domain-retrieval strand remains a distinct comparison in the external record. No field, alias or route changes |
| This catalogue form improves selection or transfer | Hypothesis only; no application or comparative result for this entry |

**What each source preserves.** The catalogues state different invariants.
Ambler & Sadalage's refactorings improve a schema "while retaining both its
behavioral and informational semantics". Fowler's keep observable behaviour. Stocker &
Zimmermann's data-transfer object keeps the message's structure. The SEI report
states where coupling goes after the move, not what it preserves, and HaRe's
entry and Lakos's escalating encapsulation state no invariant in the
register. Ambler moved Consolidate Key Strategy out of database refactoring in
2023 and files it as a "data repair" (via the register, CM-13). The register
screens it as not a refactoring by the source's own definition (§5.1), so the
refactoring invariant quoted above is not credited to it. This entry's preservation
preconditions, every client's observable behaviour and the owner's guard of its
invariants, are its own (catalogue-moves register §8.1; our reading). The
catalogue-forces sources merged here (CF-01, CF-03, CF-04, CF-05 and CF-11)
are criteria: they judge where a boundary should fall and preserve nothing.
Parnas, Clements & Weiss's sentence from CF-91 is a report of a project and
states no preserved property.
The catalogue-smells register's record for CS-02 defines a pattern over a
revision history and states no preserved property. Its record for CS-10
describes smells, their exceptions and studies of them, and states none
either. Richardson's sentence from its CS-55 record states a smell, and
none. The catalogue-coordination register's CC-55 record reports the modules
of one design, and states no preserved property.

**Mining provenance.** Exact material used: the repository surveys
`docs/research/decomposition-moves.md` §8.1 row C1 and §6.1's correlation
table; `docs/research/decomposition-moves-a.md` §1.1's Parnas, A-7E and
Sullivan paragraphs, its limits-of-hiding paragraph (Garlan & Shaw, Kiczales,
Hyrum's Law, Lampson) and row 1 of its move table;
`docs/research/decomposition-moves-b.md` row M1;
`docs/research/compositional-reasoning.md` §10 rows D29 and D31; and
`docs/research/compositional-reasoning-a.md` §1.3's state-abstraction and
visibility paragraphs. Access is survey-mediated, not a fresh primary-source
read. No primary text is quoted beyond short phrases the surveys quote, and no
permission to reproduce primary prose, code or figures is inferred from survey
access.

The catalogue-moves merge used `docs/research/catalogue-moves-a.md` CM-07,
CM-08, §1 (access and licences), §4 (inverse pairs) and §8.1. Its access was
full for HaRe, the SEI report, Bisig and Stocker & Zimmermann; summary for
Ambler & Sadalage (intents and diagrams), Fowler (cards, the chapter 3 excerpt
and the bliki), Cervantes & Kazman's slides and Lakos's slides. The quotations
are the register's, which it checked against its saved source texts. Stocker &
Zimmermann's catalogue is CC BY-ND and the books are summarise-only, so
nothing here adapts their wording. Cervantes & Kazman's "Encapsulate" gives no
alias: the name covers every hiding tactic, and the SEI report's Use
Encapsulation is its revised name. Fowler's Introduce Parameter Object, which
Stocker & Zimmermann name as the data-transfer object's code counterpart, and
Lakos's Procedural Interface are §5.1's rows, for
`moves-unmapped-and-screened`. Van den Tillaart's intermediary analogy (§5.3)
supports no claim.

The later merge of CM-12 used the register's CM-12 and §1 (access and
licences). Its access was summary for Lakos's CppCon 2016 slides and the
headings of vol. I. The slides permit adaptation with attribution, but nothing
here adapts them. The register leaves the inverse, the transition and the
invariant empty, and gives no near miss.

The merge of CM-13 used the register's CM-13, §1 (access and licences), §4
(inverse pairs) and §5.1 (the data-repair row). Its access was summary for
Ambler & Sadalage: intents, diagrams and Ambler's data-repair page. The book
is summarise-only. The quotations are the register's, which it checked
against its saved source texts, and nothing here adapts their wording. The
register leaves the before-condition, the invariant and the near miss empty.
`hold-an-identity-and-resolve-it-explicitly` is not this merge's target,
because a key is already an identity and its predicate starts from navigation
through a reference.

The catalogue-forces merge used `docs/research/catalogue-forces-a.md` CF-11
and §1 (access and licences). Its access was summary for Riel's 1996 list of
heuristics. The book is summarise-only; the quotations are the register's,
which it checked against its saved source texts. The register leaves every
field beyond the one-sentence statements empty, and its proposed near miss
for `one-consistency-unit-per-invariant` was not adopted there.

A second catalogue-forces merge used the register's CF-01, CF-03, CF-04 and
CF-05, the Parnas, Clements & Weiss sentence in CF-52's record that CF-04's
points to, the locator CF-80's record gives for Khononov's legacy case, CF-06's
reading of Ousterhout's example, §1 (access and licences), §4.6, §5.1, §5.3,
§8.1 and §8.2. Its access was full for Parnas 1972, Parnas, Clements & Weiss's
ICSE 1984 edition, Larman's 2001 article, Martin's postings, Moseley & Marks,
connascence.io and Weirich's slides, and for Ousterhout's open extract. It was
summary for Ousterhout's CS 190 notes, Beck's newsletter and Khononov, whose
book was not read. Parnas 1979 was read as damaged OCR.
The quotations are the register's, which it checked against its saved source
texts. Connascence.io is CC BY-SA 3.0 and is briefly quoted; everything else
is summarise-only, and nothing here adapts any source's wording. The criteria
names gave no alias. The register lists Martin's Open Closed Principle and
Khononov's model coupling in CF-01's record without a quotation, so neither
supports a field through that record. Service Cutter's CC-4 Structural
Volatility is not cited: the record holds only its measure of how often a
structure changes, and the evidence register's CF-01 disposition says where
it goes. The CF-03 sources are general statements with no case of this move.
They are cited in this entry alone, in general form, and the same disposition
block says why the other three entries the register names carry no row. The
register leaves the measured effect of hiding a decision empty, and it stays
empty.

A third catalogue-forces merge used Parnas, Clements & Weiss's strand of the
register's CF-91, with §1 (access and licences). Its access was full, in the
ICSE 1984 edition. The paper is summarise-only, the quotation is the
register's, which it checked against its saved source text, and nothing here
adapts its wording. No alias. The same record's test of a module's division
is cited in `split-by-reason-for-change`, and the evidence register's CF-91
disposition says what the record holds for Larman's Pure Fabrication,
Controller and Creator, none of which is used here.

The catalogue-smells merge used `docs/research/catalogue-smells-a.md` CS-02,
with the register's §1, §4.2, §4.4, §4.10, §4.12, §6 and §9. Its access was
full for both of Mo et al.'s papers, in the authors' copies, and for Azadi
et al.'s paper. The quotations are the register's, which it checked against
its saved source texts. The architect's confirmation and the selectivity and
effect figures are the register's report, the figures being its reading of
two tables of those papers; none is a quotation. Every source quoted is
summarise-only, and each is briefly quoted and none adapted; the taxonomy
steward's own wording, which register §1 lists as adaptable, is not used.
Implicit Cross-module Dependency and Modularity Violation Group name a
situation, not this entry's mechanism, so neither gives an alias. The
evidence register's catalogue-smells block says where this record's findings
about a signal that the entry states were put. The record's other sources,
Richardson's among them, and what was not adopted are listed in its
disposition for CS-02. The register's CS-01 also names this entry. It is
cited in `merge-units-that-change-together` alone, and its disposition says
why.

A second catalogue-smells merge used the same register's CS-10, with its §1,
§4.3, §5.3, §7, §8.1 and §9. Its access was full for the *Interface
Refactoring Catalog*'s smell index and for the publisher's excerpt of
Fowler's chapter 3, which the catalogue-moves merge above gives as a
summary, each label being its register's; open for Palomba et al.'s 2014
study; and thin for the taxonomy's entry, which restates a book that the
register did not read. The quotations are the register's, which it checked
against its saved source texts. The *Interface Refactoring Catalog* is CC
BY-ND 4.0, and the others are summarise-only, the taxonomy's entry included,
since it restates a book; each is briefly quoted or paraphrased and none
adapted. Jerzyk & Madeyski's entry text and the taxonomy steward's own
wording, which register §1 lists as adaptable, are not used. The course notes on the design-smell book are secondary and are
paraphrased. Insider Trading, Inappropriate Intimacy, Indecent Exposure,
Deficient, Leaky and Violated Encapsulation and information leakage name a
situation, not this entry's mechanism, so none gives an alias. The register
files CS-10 under `shared-decision`, this entry's route, and under
`split-invariant` where the exposed part is mutable state under a rule,
which is the route of `stop-exposing-a-mutable-representation`; the degrees
of deficient encapsulation, the review checklist's indicator and the finding
on exposed data are cited there. What was not adopted, and the record's other sources, are listed in
the evidence register's disposition for CS-10.

A third catalogue-smells merge used Richardson's two sentences in the
register's CS-55 record, which that record's Contributes-to line offers to
this entry, with its §1. Access was full for the post. The quotations are
the register's, which it checked against its saved source texts. The source
is summarise-only, and it is briefly quoted and not adapted. Its name for
the smell, an unstable interface, names a situation and gives no alias. The
rest of that record is cited in two other entries, and the evidence
register's disposition for CS-55 says where.

The catalogue-coordination merge used `docs/research/catalogue-coordination-a.md`
CC-55, with its §1, §4.6, §4.7 and §5.3; its §5.1 and §5.2 name nothing for
it. Its access was full for Parnas, Clements &
Weiss's ICSE 1984 edition, pp. 410 to 415, the text that the catalogue-forces
register held. The quotations are the register's, which it checked against
its saved source texts. The paper is summarise-only, and each sentence is
briefly quoted and none adapted. Shared Services, System Value, Mode
Determination and Extended Computer name modules of one design, not this
entry's mechanism, so none gives an alias. The record names Mode
Determination with no sentence, and its heading's "global modes" has none
either; both are recorded as the register's screen.
The data banker, which §5.3 lists beside these modules, was disposed of by the
catalogue-forces register's CF-21 and is not cited here. The record grades
the report A, as the catalogue-forces record CF-04 does, where CF-01, CF-52
and CF-91 grade it R; each row gives the letter of the record it cites.

The catalogue-evolution merge used `docs/research/catalogue-evolution-a.md`
CE-02, §1 and §5.1's MAP-18/21 referrals, and fresh primary reads of Data
Element and Metadata Element's public Problem/Solution on 6 October 2026.
The sources are
`https://api-patterns.org/patterns/structure/elementStereotypes/DataElement`
and
`https://api-patterns.org/patterns/structure/elementStereotypes/MetadataElement`.
Book forces/consequences and linked application reports were not read. The
pages are summarise-only here; no wording, quotation, code or icon is adapted.
They share authors with the existing API-scale evidence; no independent
application or replication follows. The full target predicates were compared,
including mutable exposure's owner, rule, writable-reference and shared-change
conditions. Concrete invariant, conversion, preservation check and regroup
choice remain unsupported by these strands; transition is unspecified. The
editorial record `docs/catalogue-evidence/evolution-boundary-vocabulary-k503.md`
maps old/new locators and explains retention of revision 2 and its exposure.

The CE-06 contribution used the catalogue-evolution register's §3.4 and §5.1
MAP-10 referral, with a primary read of
`https://api-patterns.org/patterns/responsibility/informationHolderEndpointTypes/LinkLookupResource`
on 6 October 2026. Public sections support the limited mechanism comparison;
book consequences and linked experience reports remain unread. MAP-20's Link
Element was read as a syntax contrast, not merged. Source-author illustrations
and uses are not applications of this entry; shared authorship with other MAP
evidence supplies no independent replication. Text is summarised only, with no
quotation, code, icon or diagram reproduced. The durable record
`docs/catalogue-evidence/evolution-location-lookup-k506.md` in the Grove
repository owns the unsupported fields and locator mapping.

A catalogue-solutions editorial merge used
`docs/research/catalogue-solutions-a.md` CS-06/07, §1–2, §4.1 and §4.3.
The primary read covers Evans's *DDD Reference* (2015), printed pp. 25, 41,
44–46 and 51–52, and Rice and Foemmel's public Plugin summary/motivation
(5 March 2003). Only p. 44 and the Plugin motivation contribute the bounded
evidence above. Evans's Reference is CC BY 4.0; Plugin is summarise-only here.
Fresh summaries add no quotation, code, diagram or adapted passage. Full
book bodies and Fowler's 1997 Knowledge Level treatment remain unread.
The repository's `docs/catalogue-evidence/solutions-rules-and-selection-k530.md`
records each actual disposition, unsupported contract and locator mapping.
Neither a configured implementation nor a domain-mechanism boundary certifies
this entry's preservation or verification claim. No source example is a known
use of this exact entry.

The editorial `solutions-interface-and-retrieval-k534` contribution is mapped
in `docs/catalogue-evidence/solutions-interface-and-retrieval-k534.md` in the Grove repository.
Catalogue-solutions CS-19 uses Hieatt and Mee’s public Repository intent and complete motivation through the chapter-continuation link; fresh primary read, copyrighted, summarised only. The linked chapter and full PoEAA book stay unread. Evans’s complete Repositories summary, printed p. 17, was re-read as a separate primary comparison, not a second contribution. Query Object is not newly mined or admitted by a repository name.

Catalogue-solutions CS-24's editorial addition reconsulted saved primary EIP
Dynamic Router and Message Router text through their public book-continuation
notices. Only routing-knowledge concentration is credited. EIP licenses its
core statements/assets under CC BY, not all surrounding prose; fresh summaries
only. The external record
`docs/catalogue-evidence/solutions-routing-and-connectivity-k536.md` retains
every referring source row, unsupported protocol and old/new locator.

**Lifecycle/trial rationale.** Active after seed admission, and again after
the admission of revisions 2 and 3; untested because no
actual application of this entry has been recorded. Known uses of this exact
entry: none. The A-7E project's experience remains source evidence only.

**Admission record.** Author and admitter of revision 1: the commissioned seed
session `seed-hidden-decisions-k145`, acting under the repository owner's
scope grant for the seed catalogue (`strategy-catalogue-k29`). Author and
admitter of revision 2: the admission session
`hiding-leave-it-conditions-k314`, acting under the repository owner's
commission for the catalogue's admission leaves (`catalogue-breadth-k20`).
Independence: **self-admitted** — each revision was authored and admitted by
one session, so admission supplies no independent support. Rationale: the full
entry was read against the entry form; the `either` answer follows because the
design-time owner can be consulted at run time or replicated, with a different
obligation on each branch; the accessor-facade near miss tests the
specification condition, distinct from the contrast's change-axis condition.
For revision 2 the route, its answer and both of those cases are unchanged.
The leave-it case tests the third contraindication, on a fact the other two
do not use: a recorded ground that a decision which has changed will not
change again. The evidence register holds the record.

Author and admitter of revision 3:
`publication-scoping-facade-retirement-a-k545`, acting under the repository
owner's commission for the catalogue's maintenance leaves
(`catalogue-breadth-k20`), as the repair of
`requirement-branch-publication-scoping-k223`. Independence is again
**self-admitted**: the author and the admitter are one session. The whole entry
was read against the entry form. The route, its `either` answer, the
accessor-facade near miss and the contrast are unchanged. `requirement` is
triggered by the branch that stops the owner writing or exposing a published
form, by publication and not by the consumer inventory. The leave-it case still
tests the third contraindication.

**Revision record.** Substantive revision 3 repairs the publication scoping
(`requirement-branch-publication-scoping-k223`, its classification record
`docs/catalogue-evidence/requirement-branch-publication-scoping-k223.md`). Application step 5 now waits for the record where the decision is published. The
entry declared no `requirement` field, though its Transition retired the old
published form once each consumer's owner had confirmed the move, which
drops a published form on an inventory basis. It now declares the field, scoped
to the branch that stops the owner writing or exposing a published form of the
decision. The introduction, the authority precondition, a new Application step,
the transition's end condition, the obligation rows, the costs, the falsifiers,
the recovery and the positive case state the same test: publication of the form
triggers the record, whoever has moved, and the confirmation of each consumer's
owner says only when the owner may retire it. A decision that was never
published needs only the finding. The route, the routing answer, the
preconditions other than the authority row, the contraindications, the near
miss and the contrast are unchanged. Editorial notes below that call revision 2
or its admission current describe the text before this revision; revision 3's
admission is current, and no exposure carries, since revision 2 had no recorded
application. Revision 2 follows.
Substantive revision 2. Consumers
identify this text by its enclosing VCS commit or export digest. Revision 1 was the first admitted text. An editorial change by `seed-merge-moves-k166` linked the now-admitted merge-units-that-change-together (DM C66) regroup and inline-a-wrong-abstraction-into-its-callers (DM C67) inverse alternative in Relations; no claim changed. An editorial change by `worked-examples-k30` named the worked example in Examples; no claim changed. An editorial change by `responsibility-placement-merges-k226` merged the catalogue-moves register's CM-07 and CM-08: three aliases for established names, the catalogues' own evidence and what each source preserves. No claim changed. An editorial change by `responsibility-placement-new-moves-k227` merged the catalogue-moves register's CM-12: the alias escalating encapsulation, Lakos's definition and wrapper forms as evidence for an owner above a group of components, and his rejection of hiding header files recorded without adoption. No claim changed. An editorial change by `identity-one-scheme-k243` merged the catalogue-moves register's CM-13 as evidence, with no alias. Ambler & Sadalage's Introduce Surrogate Key, with Consolidate Key Strategy's mechanics, is recorded as hiding at the key scale. Their kept old keys and deprecation period support the Transition field, and Replace Surrogate Key With Natural Key the recovery's second form. The direct-join remainder is recorded without adoption. No claim changed. An editorial change by `forces-invariants-and-requirements-k262` merged Riel's strand of the catalogue-forces register's CF-11 as evidence for the change-axis condition, with no alias. No claim changed. An editorial change by `forces-hiding-and-variation-k268` merged the catalogue-forces register's CF-01, CF-03 and CF-04 and the boundary-weakening half of CF-05 as evidence, with no alias, route or relation. Parnas's and Parnas, Clements & Weiss's sentences are confirmed readings of sources the entry already reports. The general statements support their fields in general form only. A reader test as a signal against hiding and a restricted interface as a third alternative are recorded as not adopted, and Moseley & Marks's objection to data abstraction is recorded as a disagreement. No claim changed. An editorial change by `forces-general-mechanism-k272` linked the now-admitted generalise-an-interface-shaped-by-one-caller entry (CF-06) in the evidence row on a detail a client needs, which had left that form undisposed. No contraindication, alternative or relation row was added. No claim changed. An editorial change by `general-mechanism-revision-2-k305` corrected that pointer, which said that the detail goes to the caller: the linked entry claims only that the caller supplies, in its compositions, a detail its named tasks choose differently (review `general-mechanism-revision-2-k304`, F4). No claim of this entry changed. An editorial change by `forces-ownership-k273` merged Parnas, Clements & Weiss's strand of the catalogue-forces register's CF-91 as evidence, with no alias, route or relation: a confirmed reading of a source the entry already reports, for the Costs and the module guide in the Forces. No claim changed. The same session found the third contraindication, which two earlier merges had left for it, to differ from the baseline relation in more than one word, and left both as written for `hiding-leave-it-conditions-k314`, a leaf of its own. Revision 2, by `hiding-leave-it-conditions-k314`, makes four fields give one answer on when a decision is left where it is. Revision 1's third contraindication fired only where the decision was not expected to change and one unit already held it, a case the route already refused twice; its baseline relation said to leave where the decision was not expected to change, or where its holders already change as one unit; and its Boundary effect could be read as taking a decision that one unit alone encodes. The third contraindication now turns on one fact, that no further change to the decision is expected, and says when one is: where a change is stated and not yet made, and where the decision has changed before, unless a recorded ground says it will not change again. A fourth contraindication takes the decision that one unit alone encodes, which fails the route's first clause, and names split by reason for change where that entry's predicate holds. The baseline relation names those two cases and points to the contraindications. Its condition on holders that change as one unit is removed: units that change together are this entry's second signal, the regroup relation already offers their merge, and no source that this entry cites gives a case for leaving them. The Boundary effect says that two or more units encode the decision in both of its cases. With these go the reading of Khononov's case in the row on unexpected change, the pointer in the row on the reach of access, a synthesis row and a leave-it case in Examples. The route, the routing answer, the mechanism, the preconditions, the first two contraindications, the near miss, the contrast, the obligations and the checks are unchanged. Revision 1 had no recorded application, so no exposure is carried. An editorial change by `hiding-leave-it-conditions-k316` integrated the four findings of review `hiding-leave-it-conditions-k315`, all minor. The fourth contraindication no longer says that a unit which alone encodes a decision already keeps it from every other, which a count of encoders does not show; its condition, its verdict and its pointer are as they were. The row on the reach of access credits Fowler's sentence as consistent with that contraindication and no more, and Bisig's as consistent with the Contracts' one owner and no more. The CM-12 row credits the owner's interface at the scale of a group and no case of the Boundary effect. The leave-it case states that its two changes left the tools' needs as they were, and no longer says what a replay would show. No mechanism, route, precondition, contraindication's condition or verdict, check or falsifier changed, so the entry stays at revision 2 and untested. An editorial change by `smells-change-scatter-k320` merged the catalogue-smells register's CS-02 as evidence, with no alias, route or relation. Mo et al.'s definition of a co-change pattern and Azadi et al.'s reading of it are consistent with the second signal, and no more. What the papers' data show of the pattern is recorded by kind, as limits on what the signal shows. A threshold in the signal is recorded as not adopted. No claim changed. An editorial change by `smells-placement-and-exposure-k322` merged the catalogue-smells register's CS-10 as evidence, with no alias, signal, contraindication, near miss, cost, route or relation. The *Interface Refactoring Catalog*'s sentence on a leaking data model is consistent with the Entanglement at the API scale, and Fowler's remedy of a third module with the Contracts' one owner, and no more. Intimacy between classes and the degrees of deficient encapsulation are recorded as not adopted as signals, with what owners say of exposure. A client that goes round a subsystem's interface, a shared transfer object as a cost and the course notes' exceptions are recorded as not adopted. No claim changed. An editorial change by `smells-dependency-surface-k324` recorded Richardson's unstable interface, from the catalogue-smells register's CS-55, as not adopted as a signal; the remedy that the register gives from the same post is consistent with the Contracts, and no more. No alias, signal, contraindication, near miss, cost, route or relation was added. No claim changed. An editorial change by `coordination-shared-rule-and-control-paths-k370` merged the catalogue-coordination register's CC-55 as evidence, with no alias, signal, step, contraindication, route or relation. The A-7E guide's Shared Services and Extended Computer sentences are consistent with the Contracts' one owner, and its System Value sentence with the opening paragraph's kinds of decision, and no more. The owner's duty to signal events is recorded as not adopted as a step, and the restricted interface's cost to its users is added to the row that records that form as not adopted. No claim changed.

An editorial change by `evolution-boundary-vocabulary-k503` merged CE-02's
MAP-18 strand as general-form evidence for the existing API-scale separation,
and recorded MAP-21's metadata duty as not adopted. No semantic field, alias,
route, obligation or check changed. Substantive revision 2, its admission and
untested status remain current; the external editorial record maps locators.

An editorial change by `evolution-data-ownership-k504` merged CE-04's
MAP-07/11 strands as consistent, general-form evidence for the existing
API-scale protective-operation approach, and recorded MAP-13 as not adopted.
Public Context/Problem/Solution are the primary locators;
`docs/catalogue-evidence/evolution-data-ownership-k504.md` in the Grove repository
maps them to revision 2 and records unsupported fields. No semantic field,
alias, route, obligation or check changed; k314's admission and untested status
remain current. Text is summarised only; no primary wording, code or figure is
adapted, and unread book consequences and linked experience remain gaps.

An editorial change by `evolution-location-lookup-k506` merged CE-06 / MAP-10
as consistency evidence for the existing lookup-strategy/one-owner mechanism.
The external editorial record maps the earlier locator to substantive revision
2 with this addition. No semantic field, alias, route, obligation or check
changed; k314's admission and untested status remain current. No complete
discovery contract or source-specified transition is credited to the summary.

An editorial change by `solutions-rules-and-selection-k530` merges CS-06/07
from the solutions register as general-form consistency evidence for the
existing domain-operation interface and repeated-encoding/one-owner mechanism,
respectively. Neither complete nomination is admitted. No semantic field,
alias, route, relation, obligation or check changes; substantive revision 2,
k314's admission and untested exposure remain. The k530 record maps old/new
locators and preserves the other source-row dispositions.

An editorial change by `solutions-interface-and-retrieval-k534` adds the
solutions register’s scoped consistency evidence only. Substantive revision
2, its original admission and untested exposure remain. No semantic field,
alias, route, relation, obligation, check or example changes; the external
record maps old/new locators and unsupported contracts.

An editorial change by `solutions-routing-and-connectivity-k536` adds CS-24
as routing-knowledge/one-owner consistency evidence only. Substantive revision
2, original admission and untested exposure remain. No selection, mechanism,
necessary answer, preservation, obligation, check, alias, relation or example
changes; the external delivery record maps locators.

**Agent premise.** The second survey notes that agents may patch many sites
cheaply, but hidden coupling can still defeat a limited-context change (DM-B
M1). Whether cheap multi-site edits reduce the value of hiding, or whether the
missed site that a limited context cannot see raises it, is a hypothesis for
the trials. Choosing which decision will change is not made cheaper by who
edits the code.

## Examples

**Invented positive case.** A shop's pricing, invoicing and monthly report
components each round tax amounts, and each implements the rule in its own
words. A new jurisdiction requires rounding per line rather than per invoice.
Create a tax-rounding owner whose interface is "tax for these lines under this
jurisdiction", with no mention of where the rounding happens. Move the three
components onto it one at a time, comparing their outputs on recorded orders.
The jurisdiction change then lands only on the owner. The rounding rule was
never published to consumers outside the shop's components, so no published
form is dropped, and the requirement record states that finding.

**Invented contrast.** A game's physics step and its renderer both read an
entity's position vector directly, sixty times a second. The layout has not
changed in years; what changes is the physics algorithm, and the renderer
depends on the vector's memory layout for speed. Hiding the layout isolates an
axis nothing varies and adds a call on the hottest path. Unlike the near miss,
the interface could be specified abstractly; the change-axis condition fails
instead. Leave the layout shared, or publish it as part of the contract.

**Invented leave-it case.** An archive holds the ledgers of an accounting
system that has been switched off. An exporter and two report tools each parse
the ledger file. Its format changed twice while the old system was being
replaced. Each change was made in all three parsers, and neither altered what
the tools need from a ledger, so those observed changes vary the format and
not the operations, as the route's change clause asks. But the system that
wrote the format no longer runs, and the designer records that as the ground
for expecting no further change, so the third contraindication says to leave
the three parsers as they are. The two changes show that the format varied
while its writer ran. They do not show that another change is coming.

**Worked example.** The skill's `references/example-from-a-brief.md` replays Parnas's KWIC comparison through a whole campaign, with this entry as the selected move, beside a contrasting case. It is a replay, not an application record, and leaves this entry untested.
