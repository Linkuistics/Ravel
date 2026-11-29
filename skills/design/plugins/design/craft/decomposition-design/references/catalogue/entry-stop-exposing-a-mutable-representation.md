---
id: stop-exposing-a-mutable-representation
substantive-revision: 2
title: Stop exposing a mutable representation (remove representation exposure; immutable values)
kind: enabling
entanglements: [split-invariant]
origin: adapted
lifecycle: active
trial: untested
admission: self-admitted
aliases: [remove representation exposure, rep exposure, defensive copies, use immutable values, value object, change reference to value, encapsulate collection]
conditional: [transition, checkability, requirement]
---

# Stop exposing a mutable representation

Adapted from rows C11 and C18 of the combined decomposition-moves survey (DM:
`docs/research/decomposition-moves.md` in the Grove repository), which the
synthesis merges as row EK2.5. The cases below are invented; they are neither
executions nor results. Selection comes first: read the route, its
preconditions and the near miss before the application. The [guide](guide.md)
owns the vocabulary, questions and counter-move rules this entry answers to.

A unit owns some state and keeps a rule over it, but its interface hands out
references into that state, or stores references its callers keep. Clients can
then change the state without going through the owner, and the rule depends on
every client's behaviour. The move closes those paths. It has three
deliveries: **private fields** with operations for every write the owner
allows; **defensive copies** at the boundary, both of what comes in and of
what goes out; and **immutable values**, so that a shared reference cannot be
used to change anything (C18).

Where the exposed reference or public field was never published, each client
write becomes an owner operation, and the move closes a path no one was
promised. Where the interface offers it, the field or the returned reference
is a published element whoever currently uses it, even when every known client
is inside the change or none is known. Closing it then drops the write it
allows, the live view of the owner's later changes it gives, and the mutable
form it returns, each as a separate published element. That branch earns no
preservation credit, and its [requirement change](#requirement-change) record
and the owner's decision must be complete before the move is applied there.

## Selection

**Entanglement.** A timetable unit keeps "no two bookings of one room
overlap". Its `bookings()` operation returns its internal list, and a
calendar-sync unit appends imported bookings to that list directly. The
timetable's check never runs for them, and an overlap appears. Whether the rule
holds now depends on every client that holds the list.

### Route: split-invariant

**Choose when:** A unit owns state and a named rule over it; its interface
returns, or its constructor keeps, references through which other units can
change that state; each write those units make can become an owner operation,
or is not needed; and copies or immutable values are affordable where they
replace sharing. Where the interface offers the public field or returned
reference, whoever currently uses it, its owner also authorises the recorded
[requirement change](#requirement-change). Check
[the preconditions](#conditions), especially the owner condition and the
writes condition.

**Predicate origin:** adapted. **Evidence:** [Evidence](#evidence), mechanism
claim. The three deliveries and the local checkability of the invariant are
DM C11's (MIT 6.005; Fowler 2016); immutable values as a cure for aliasing
bugs are DM C18's (Fowler 2016). The writes condition is synthesis.

**Routing answer:** yes.
**Question revision:** 2.
**Routing rationale:** the `split-invariant` question asks whether one owner
can serialise every invariant-threatening operation within the required
resource bounds. Here the owner already exists, and the move makes it the only
party that can change the state; with immutable values, no party changes it
after construction. Where one owner cannot serialise the writes, the move is
unavailable and the `no` stream's partitioned alternatives apply.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

**Boundary effect:** none. The owner keeps its state, and clients' implicit
write access, which no unit owned, comes back under the owner as explicit
operations. Nothing now under one owner is separated, so the current-unit
regroup counter-move is not owed.

<a id="conditions"></a>
### Conditions and route scope

The route above is this entry's only tag; every condition applies to it.

**Signals:**

- `split-invariant`: an accessor returns an internal collection or object that
  callers can change, or a constructor stores an object its caller keeps.
- `split-invariant`: the owner's rule is found broken, and the write that broke
  it is in a client, not in any of the owner's operations.
- `split-invariant`: a value is shared between units, and a change one unit
  makes to it appears, unexpectedly, in another.

| Precondition | Type | Evidence needed; enabling work if absent |
|---|---|---|
| One unit is the state's decided owner, and it keeps a named rule that some client write could break | Well-formedness | Name the owner and the rule. If several units hold and write the state with no decided owner, first [make ownership exclusive](entry-make-ownership-exclusive.md). If every value the state can hold is valid, no rule is at stake and the move removes no obligation |
| Every path by which a reference into the state leaves or enters the owner is listed | Well-formedness | Trace returned values, stored constructor arguments, callbacks and events. A missed path leaves a writer outside the owner |
| Each write a client makes through an exposed reference either becomes an owner operation that keeps the rule, or is not needed | Preservation | List the writes. A write the interface's own statement already excluded because it breaks the rule had no defined outcome before; a write the statement permitted, even one that breaks the rule, is a published promise and takes the Authority row's branch. A write clients need becomes an operation |
| No client relies on seeing a shared value change under it | Preservation | Where a client reads another's writes through the shared reference, the state is shared on purpose; see the near miss. Where the interface offers the reference as a live view of later changes, that view is a published element even if no client relies on it now, and replacing it with a copy takes the Authority row's branch |
| The copies, or the allocation of new immutable values, cost what the workload allows | Quality | Estimate copy sizes and frequency. DM C18 names copying, allocation and resource limits as its costs |
| Closing a published public field or returned reference is authorised | Authority | A published field or reference is part of the interface's contract whoever currently uses it, even when every known writer is inside the change, has moved to the owner operations or none is known, and even when every known consumer's need survives. Take the test from the interface's own statement, once for each element: does it offer the write, the live view of later changes, and the mutable form it returns to parties outside the change? Where it offers any, the owner decides for that element, even if it is called incidental, and the [requirement change record](#requirement-change) is completed first. Without the record and the decision, keep the path as it is; adding the owner operations beside it drops nothing. An element never published needs only the finding that it was not, and exempts only that element |

**Contraindications and alternatives.** If no unit is the decided owner, this
move has nothing to protect; decide ownership first
([make ownership exclusive](entry-make-ownership-exclusive.md)). If clients
read each other's writes through the reference on purpose, closing it breaks
that behaviour; give the state an owner that publishes changes, or keep the
sharing. If copying is too costly, prefer immutable values with structural
sharing, or narrow the interface to operations that return no reference; no
surveyed source measures that trade-off.

**Near miss.** An invented spreadsheet engine passes one cell-values table to
its formula evaluator and its chart renderer; the renderer draws whatever the
table holds when it is asked. A designer proposes returning a copy of the
table. It looks like representation exposure: a client holds the owner's
internal state. But the renderer writes nothing, and it must see the
evaluator's latest values; a copy would draw stale charts. The distinguishing
fact is the shared-change condition: the reader relies on seeing changes. The
entanglement is not a rule broken by client writes, and the move does not
apply.

**Forces.** The owner's rule becomes checkable against its own operations
alone (DM C11). Values that cannot change can be shared without aliasing bugs
(DM C18). The costs are copying and allocation, resource limits, and an
interface that must now offer an operation for every write clients need.
(DM C11, C18)

## Application

1. Name the owner, its rule, and every path by which a reference into its
   state leaves or enters it.
2. List each write clients make through those references, and decide for each
   whether it becomes an owner operation or is not needed.
3. Choose a delivery per path: make the field private and add operations, copy
   at the boundary, or make the value immutable.
4. Move clients one at a time to the new operations or values, replaying each
   client's scenarios.
5. Close a path only when its write, its live view and its mutable form were
   each never published, on that finding for each, and no client inside the
   change still uses it. Where any of them is published, the path stays, with
   all three, until the requirement record and the owner's decision authorise
   closing it, even when every known client has moved or none is known.
6. Record the owner's rule and the checks it now makes on each write.

**Transition (conditional field).** The interface offers a returned reference
or a public field to parties outside the change, or consumers outside it use
one, known or not. Where its write, its live view or its mutable form is
published, add the owner operations beside the exposed path first, and keep the
path's behaviour unchanged. Reads move to copies or immutable values, and
writes move to the new operations, one consumer at a time. Each step is a
supported stopping state; the rule holds only for writes that go through the
owner. The end condition says when the path's owner may close it, never whether
a record is owed: closing it drops the published elements whoever has moved. It
is observable, such as no write through the path over a stated window with every
inventoried consumer moved, and it never stands in for the requirement record
or the owner's recorded decision.

**Verification benefit (conditional field).** The property is the owner's rule
over its state. Once no reference escapes, or the escaping values are
immutable, the rule is checked against the owner's operations only, and no
client's code needs reading to establish it (DM C11). The composition
obligation that remains is that every reference path is closed: a missed
accessor, a stored argument or a reflective write reopens it. The support is
one survey's advocacy-level sources; no measurement exists for this invented
case.

<a id="requirement-change"></a>
**Requirement change (conditional field).** Mandatory when the interface
offers a public field or a returned reference, as a published outcome, and the
move would remove a write it allows, the live view of the owner's later changes
it gives, or the mutable form it returns. It is mandatory even when every known
writer is inside the change, has moved to the owner operations or none is
known, since the promise was published whoever currently uses it, and even when
an owner operation meets each consumer's need: the same outcome through a
different call is not the same published element, so the field's or
reference's own form is recorded as dropped. Each element is tested separately.
Where one was never published, record that finding instead for that element
and leave the rest of its record empty; the finding exempts only that element.
A path that stays offered exempts only what it still delivers, while it stays;
the owner operations are not that retention. A write the interface's own
statement already excluded because it breaks the rule had no promised outcome
and earns no credit either way; a write the statement allowed is promised even
if it breaks the rule. Keep the record with the campaign's requirement record,
apart from the decomposition work, so that dropping the capability does not
pass for a simplification.

- **Current promise:** the published field or accessor, as stated, and which of
  the write, the live view and the mutable form it offers, and any observed
  behaviour consumers rely on beyond the statement, such as the writes
  consumers perform through it.
- **Proposed revision:** the closed path, the owner operations offered in its
  place, and each write, live view or mutable form named as dropped, with the
  stage at which it is dropped.
- **Classification:** whether each dropped element is a required user outcome,
  an external compatibility constraint, an incidental choice or a proposed
  revision (DM C58), with the evidence. A still-published write, live view or
  form needs its contract owner's decision even if labelled an incidental
  choice. Only an evidenced never-published incidental choice, or an authorised
  revision, lets this branch proceed. An outcome the interface was owed to give
  but never published still needs its accounting and its owner's approval for a
  drop.
- **Affected consumers:** each inventoried consumer that writes through or
  reads from the path, and whether an owner operation meets its need, and any
  whose use the inventory cannot see; or the finding that none is known, which
  does not retract the promise.
- **Authorising owner:** the party who owns the published interface, and the
  recorded decision. The branch stays a proposal until it exists.
- **Alternatives that keep the promise:** keep the exposed path, with all three
  elements, beside the owner operations, since adding them drops nothing while
  it stays; keep it for outside consumers while closing it inside the change;
  or leave the design as it is. Register these as alternatives before the
  revision is chosen.

## Result

**Contracts.** The owner is the only party that can change its state. Its
interface returns copies or immutable values, never a writable reference, and
it copies or refuses mutable values it is given. Each write clients need is an
owner operation that keeps the rule. Where the exposed path's write, live view
or mutable form was published, the requirement record names what is dropped,
who authorised it and the closing condition, whoever has moved; a path that
stays offered keeps all three with its old contract.

**Preserved obligations.** Preserve each client's observable behaviour on
writes that kept the rule, and the rule itself.

| Obligation | Disposition and discharger | Check |
|---|---|---|
| Keep the rule against clients' writes | Moved from every client holding a reference to the owner; removed as a client obligation | No path outside the owner can change the state |
| Perform the writes clients need | Moved into owner operations | Each listed write's scenario, before and after |
| Copy or allocate new values | Introduced at the owner's boundary | Cost against the workload |
| Write through a published path | Unchanged while the path stays offered. Where the path's write was published, closing it drops it whoever has moved or none is known, on the owner's recorded authorisation, with no preservation credit, even where an owner operation meets each consumer's need; the operation is a different element and does not stand in for it. Never published: removed on that finding | The interface's own statement for the write; the requirement record and the owner's decision. The consumer inventory supplies the affected consumers and never decides publication |
| Live view of the owner's later changes, and the mutable form returned | Unchanged while the path stays offered. Where either was published, replacing it with a copy or an immutable value drops it, on the same record and decision, with no preservation credit. Never published: replaced on that finding, for that element only | The interface's own statement for each element; the requirement record and the owner's decision |

**Costs and failure modes.** Copying and allocation; a larger interface; stale
copies where a reader expected to see changes. The move fails when a path is
missed, and when clients shared the state on purpose.

## Check and recovery

Check **preservation** by replaying each client's scenarios, including every
listed write, before and after. These are proposed checks, not results.

Check **improvement** by trying to change the owner's state from outside it:
through each accessor's result, each stored argument and each shared value.
Falsifiers include a remaining writable path, a client that now works from a
stale copy, a rule check that still depends on client code, a published field
or returned reference closed, or its live view or mutable form replaced, with an
empty requirement record because the inventory showed no writer, and a path
closed because only one of its published elements was found unpublished.

**Inverse/recovery.** Return the internal reference from the accessor, or the
mutable value, and restore clients' direct writes; the rule is again kept by
every client. A published path that was closed is restored as an interface
change for its consumers, on the owner's decision, and restoring it does not
undo the recorded drop.

## Relations

Targets without admitted entries are deliberately named, unlinked alternatives.

| Type | Target | Condition and reason |
|---|---|---|
| `requires` | [Make ownership exclusive](entry-make-ownership-exclusive.md) | No unit is yet the state's decided owner |
| `alternative-to` | [Carry the guarantee in the value](entry-carry-the-guarantee-in-the-value.md) | The rule is a fact intrinsic to one value that clients re-check, rather than a rule clients can break by writing |
| `alternative-to` | An owner that publishes changes to readers (unlinked) | Readers must see the owner's changes as they happen |
| `alternative-to` | Baseline: leave as is | No client writes through the exposed references, and none is expected to |
| `inverse-of` | Change a value to a reference: one shared object looked up by identifier (unlinked) | Holders must see one entity's changes as they happen, the shared-change condition; this entry's recovery returns the shared reference |

## Evidence

**Origin.** Adapted from DM's C11 and C18 transformations, merged as the
synthesis's row EK2.5. The routing predicate, preconditions, near miss, cases
and field structure are our synthesis. They are not quotations or claims that
the cited authors endorsed this entry. No source code, diagram or long passage
is reproduced.

| Claim | Support and limits |
|---|---|
| Immutable values as an existing delivery; identity and construction limits | Evans's [DDD Reference](https://www.domainlanguage.com/wp-content/uploads/2016/05/DDD_Reference_2015-03.pdf), printed pp. 11–12, freshly read for the catalogue-solutions register's CS-09 (A). Value Objects' attribute/logic focus and immutability recommendation are consistent in general form with the existing immutable-values delivery. Entities preserves identity/lifecycle distinctions even when attributes agree. Neither identity absence nor the recommendation establishes this entry's decided owner, threatened rule, writable boundary references, replaceable writes, affordable allocation or preserved client observations. Standalone Classes (p. 23) supplies no specific harmful edge; Closure of Operations (p. 24) supplies same-type results, not checked construction or a guarantee over every result. Those proposals are recorded without adoption. No exclusive-ownership, restricted-construction, concurrency or verification-saving claim follows. |
| Private fields, defensive copies and immutable values remove representation exposure, so invariants can be checked locally | DM C11 and DM-A row 11 (§7.2): MIT 6.005 2015 and Fowler 2016 (A). One survey; the survey records the sources in its table and bibliography and quotes neither; no failure case is stated |
| Immutable value objects remove aliasing bugs, at the cost of copying, allocation and resource limits | DM C18 and DM-A row 18 (§7.3): Fowler 2016 (A). One survey, one source |
| C11 and C18 are one mechanism, C18 being one of C11's deliveries | Survey and synthesis inference, following the synthesis row EK2.5; C11's own row lists immutable values among its deliveries |
| The owner, writes and shared-change preconditions; the published-path branch | New synthesis, applying DM C58's classification and the requirement-field pattern settled by `seed-contract-weakening-k142`, keyed on publication of the field or reference, whoever currently uses it, not on the writer inventory (`publication-scoping-access-and-calls-k550`) |
| The immutable-values delivery is catalogued as a code refactoring with a stated inverse | Fowler's Change Reference to Value, and its inverse Change Value to Reference, each card marked the "inverse of" the other (cards, summary access). Its motive, *Refactoring* 2nd ed. ch. 3, Mutable Data: "If a variable contains some data with internal structure, it’s usually better to replace the entire structure rather than modify it in place, using Change Reference to Value (252)." Via the catalogue-moves register, CM-24 (A). Supports the immutable-values delivery and the third signal |
| Sharing a reference is often the right choice, which is where the move does not apply | Fowler's inverse is for "a class with many equal instances that you want to replace with a single object" (1st-ed. summary), and his ValueObject bliki: "In many situations using references rather than values makes sense." Via the catalogue-moves register, CM-24 (A). Supports the shared-change precondition and the near miss; it states no condition of its own |
| Returning an internal collection is catalogued as a refactoring target | Fowler's Encapsulate Collection (card; summary access). Via the catalogue-moves register, CM-48 (A). Our reading: an accessor that returns the internal collection is the first signal, and the refactoring's add and remove operations are the private-fields delivery |
| Exposed data leaves the owner unable to keep its rule, and writes should become named owner operations | Schwentner: anaemic entities "cannot ensure their consistency since they don’t encapsulate their data but expose it openly." (Heal Entity Anemia), and Replace Setter's mechanics: "Model with your domain experts the corresponding business process to find out what the right name for the new method will be." (full access). Fowler: "We like to use Remove Setting Method (331) as soon as we can—sometimes, just trying to find clients of a setter helps spot opportunities to reduce the scope of a variable." (*Refactoring* 2nd ed. ch. 3). Via the catalogue-moves register, CM-48 (A). Supports the writes precondition. A setter is itself an owner operation rather than an escaped reference, so Remove Setting Method, Remove Setter and Replace Setter give no alias |
| Static search can miss a write path | Schwentner, in the setter entries: "Warning: you may not find all calls with static code analysis, as many frameworks rely on getters and setters to work their dynamic magic." Via the catalogue-moves register, CM-48 (A). Supports the every-path precondition and the reflective write in the verification benefit |
| An object's state changes only through its public interface | Riel's heuristic 9.2: "Do not change the state of an object without going through its public interface." (the author's 1996 list; summary access, the chapter not read). Via the catalogue-forces register, CF-42 (A). Supports the Contracts and the writes precondition at the object scale: each write clients need is an owner operation. It is a one-line rule with no case of an escaped reference, and it gives no alias |
| Parties that pass immutable data are loosely coupled | Dahan's observation, as quoted on Service Cutter's card for its criterion CC-10 Mutability: "When you find something immutable, that is an indication that there is some loose coupling between the two sides passing immutable data." Via the catalogue-forces register, CF-42 (A). Supports, in general form only, the Forces' claim for values that cannot change: the sentence names no scale and no aliasing, which is the Forces' own reason. **The criterion itself supports no field here.** CC-10 reads: "Immutable information is much simpler to manage in a distributed system than mutable objects. Immutable nanoentities are therefore good candidates for the published language shared between two services." (thesis §4.2, §9.4.2; full access; the register reports that the tool never implemented its two communication criteria, of which this is one). Its only stated case is data shared between services. Our reading: such data crosses as a copy, so no reference escapes and this route's reference clause is false there; the record does not say how the data crosses. The hazard is then a copy that goes out of date, which this entry lists among its own costs, not a rule broken by a client's write, so that case is not this move. [Link to related data instead of embedding it](entry-link-to-related-data-instead-of-embedding-it.md) carries the criterion. **Recorded, not adopted:** the source's preference, "Service decomposition should be done in a way that favors sharing immutable nanoentities over mutable ones.", as a condition. It ranks candidates for publication and states no case in which a value that changes must not be shared, and this entry's near miss is such sharing kept on purpose |
| **Recorded, not adopted:** integration through a private interface, as a signal | Khononov: "Intrusive coupling occurs when private interfaces are used for integration." (the record cites coupling.dev; summary access, the book not read). Via the catalogue-forces register, CF-05 (A), whose record proposes it and Riel's heuristic 2.7 as signals here. The sentence names no write and no rule over the state, so this route's clauses are not shown for it. By our reading, a consumer that only reads a provider's private representation encodes it, which is the entanglement of [hiding a changeable decision](entry-hide-a-changeable-decision.md), where the sentence is cited. A signal that does not tell the two apart is not added. Riel's 2.7 is listed in the register without a quotation and supports no field |
| State that clients can reach and change, and an accessor that returns an internal structure (the Entanglement and the first signal): what the design-smell catalogues say | Ganesh, Sharma & Suryanarayana distinguish two degrees of deficient encapsulation. The second: "Vulnerable encapsulation: It occurs in the case when implementation details of an abstraction are exposed (or implementation details are inadequately protected) making it vulnerable to misuse or corruption of its state." (their 2013 article; the condensed form of the entry; A). Our reading: it is consistent with the Entanglement in general form, and no more: it names no rule over the state, no reference that leaves the owner and no client that writes. It is as consistent with the signals of [making ownership exclusive](entry-make-ownership-exclusive.md), where one unit's write corrupts state that another also holds, and its first clause with the Entanglement of [hiding a changeable decision](entry-hide-a-changeable-decision.md). It is cited once, here, since the harm that it names is the corruption of state; a visible trade-off. The design-review checklist of the same authors' book has this indicator: "The class returns handle to one or more of its internal data structures through public methods" (the authors' checklist; no chapter of the book read; A). It is consistent with the first signal, and no more: it does not say that a caller can change what is returned. Its authors say of the checklist's indicators that "these are merely indicators of potential problems - you need to dig deeper and analyze further to confirm if they are actual problems or not." (register §5.1). Via the catalogue-smells register, CS-10 |
| **Recorded, not adopted:** an accessibility wider than is required, and any public field, as signals, with what was found of exposed data; the course notes' exceptions | The first of the two degrees: "Lenient encapsulation: An encapsulation is lenient when the declared accessibility of one or more members of an abstraction is more permissive than actually required." The catalogue-smells register proposes the two degrees as two signals that are often merged (CS-10). The lenient degree is not added. It describes access that is declared and not required, so by its own terms it shows a path and no client that writes through it; where no client writes through an exposed path and none is expected to, the baseline relation leaves the design as it is. A detector, by our reading the design-smell detector of Sharma et al. 2020, flags any public field (the register's report). That rule is not added either: the contrast is a record with public, mutable fields and no rule over them, which the rule would flag and which the owner-and-rule condition refuses. No precision is cited for the detector, whose validation the register gives as against volunteers' manual findings on one project and reads as a test of presence (its §4.5). *What was found of exposed data.* Palomba et al. 2018 found no change-proneness effect within a class for data that is not private (the register's report; 395 releases of 30 projects, instances validated by hand). Palomba et al. 2014 list it among the smells that developers generally do not perceive as design problems; [hiding a changeable decision](entry-hide-a-changeable-decision.md) quotes that sentence, with the study's general statement on conscious choices, which is as consistent with the contrast, the baseline relation and the near miss here. Neither finding measures a rule broken by a client's write, which is this entry's entanglement, and the record has no finding on faults for exposed data. They are cited neither for nor against the entry's claims. **Secondary exceptions.** Course notes on the design-smell book, which the register paraphrases without a quotation, excuse access between a nested class and its enclosing class, direct field access chosen for performance, and a low-level helper that no outside client uses; the register proposes the last as a near miss. The book was not read, so none is adopted (register §8.1), and the tests for a near miss were not reached. The entry already keeps an exposed path, or counts a cost of closing one, in these fields: state over which no rule holds, a client that relies on seeing a shared value change, and a published path whose closing is not authorised, in the route and the preconditions; the second contraindication's kept sharing; the near miss and the contrast; the baseline relation; the unlinked inverse; the requirement record's alternatives that keep the promise; the exposed path that stays while a consumer still writes through it; the recovery; and, as costs, copying and allocation, resource limits, a larger interface and stale copies. As paraphrased, the nearest to the helper is the baseline relation, and to field access chosen for performance the cost of copies, though the notes speak of access and not of copying; no field is near the nested class. The record lists Riel's heuristics 2.5, 2.6, 2.7 and 9.2 without a quotation. The rows above already quote 9.2 and record 2.7, through the catalogue-forces register, and neither is cited again. The signals, the contraindications and the near miss are unchanged. Via CS-10 (A; M for the studies) |
| A change that one unit makes to a shared value appears, unexpectedly, in another (the third signal), and values that cannot change can be shared (the Forces): what two smell catalogues say of mutable and of global data. **Recorded, not adopted:** wrapping global data, as this move | Jerzyk & Madeyski call mutable data harmful because it can unexpectedly fail other parts of the code (their catalogue; full access; A). That is compatible with the third signal and states less: it speaks of other parts of the code, and of no value that units share. It is as compatible with the first signal of [making ownership exclusive](entry-make-ownership-exclusive.md), and is cited once, here, where the signal has its word; a visible trade-off. Fowler says that global data which is guaranteed never to change after the program starts is relatively safe, if the language can enforce the guarantee (*Refactoring* 2nd ed. ch. 3; the publisher's excerpt; A). That is consistent with the Forces' claim for values that cannot change, and no more: the Forces have neither his qualifier nor his condition. [Making inputs explicit](entry-make-inputs-explicit.md) has a variable that is written once and not again in several fields, and judges there whether a boundary is obstructed and not whether the data is safe; the sentence is cited once, here; a visible trade-off. The catalogue-smells register proposes the sentence as a near miss of the first entry linked above, whose row records why it is not one. **The remedy.** The register paraphrases Fowler's first remedy for global data as wrapping it and narrowing its scope, and maps it to this entry. The paraphrase shows no clause of the route, which asks for a unit that owns the state and keeps a named rule over it, and for references that leave or enter that owner. Global data, as Fowler describes it, has no owner whose interface a reference leaves, and the first precondition sends state with no decided owner to the first entry linked above. By our reading his own sentence for the remedy is the one that [hiding a changeable decision](entry-hide-a-changeable-decision.md) already quotes, through the catalogue-moves register's CM-08, and it is not cited again. The register quotes two of his further remedies for mutable data, which [separating a query from a modifier](entry-separate-query-from-modifier.md) and [deriving redundant state](entry-derive-redundant-state.md) already quote, and another sentence of the same passage is in the row above for the immutable-values delivery. **Listed without a quotation, and supporting no field:** a globally accessible static member, from the design-review checklist, which the evidence register's disposition for CS-10 left to this record. Riel's 9.2 is quoted in the row above from the catalogue-forces register, and is not cited again. The signals, the contraindications and the near miss are unchanged. The evidence register's disposition for CS-21 has the quotations. Via the catalogue-smells register, CS-21 (A) |
| Values that cannot change can be shared; operations behind an interface can hide concurrent access | Mattson, Sanders & Massingill's Data Sharing (PLoP 2000) says read-only data needs no access protection because it is not modified. This is consistent with the immutable-values Forces, within that read-only scope, and no more; a read-only handle to data another task changes is not an immutable value. Their Shared Data predecessor (InseparableDependencies, PLoP 2003) recommends an abstract data type and a concurrency protocol; Our Pattern Language recommends a well-defined API for safe concurrent access. Both are consistent with the private-fields-and-operations delivery, and no more: an API or a lock alone does not establish that every writable reference path is closed. Via the catalogue-coordination register, CC-08 (A). No protocol, classification step, route, alias or relation is added |
| **Recorded, not adopted as a new delivery:** task-boundary copies, copy-in/copy-out and locked references | Russell et al.'s Workflow Data Patterns records value and reference transfers and visibility scopes, and observes that few surveyed shared repositories offer effective concurrency control. Via the catalogue-coordination register, CC-66 (A, product survey). The finding is compatible with the Entanglement's need to control client writes, but names no decided owner, named rule or escaped owner reference. By-value transfer is already defensive copying only where this entry's full conditions hold; copy-in/copy-out must also account for writeback through owner operations. A locked writable reference retains an outside writer and contradicts the Contracts' absence of writable references. Task-local scope alone establishes neither this move nor preservation. No Application variant or locking alternative is added |
| The routing answer, boundary effect and near miss | New synthesis |
| This catalogue form improves selection or transfer | Hypothesis only; no application or comparative result for this entry |

The support is advocacy-level teaching and practitioner material from one
survey's corpus; no report measures the move or records a failed application.

**Mining provenance.** Exact material used: the repository survey
`docs/research/decomposition-moves.md` §8.2 row C11 and §8.3 row C18, and
`docs/research/decomposition-moves-a.md` rows 11 and 18 and its bibliography
entries for MIT 6.005 and Fowler 2016. Access is survey-mediated, with no
fresh read of either source.

The catalogue-moves merge used `docs/research/catalogue-moves-a.md` CM-24, §1
(access and licences) and §4 (inverse pairs). Its access was summary: Fowler's
cards, the chapter 3 excerpt, a first-edition summary and the ValueObject
bliki. The quotations are the register's, which it checked against its saved
source texts; the book is summarise-only, so nothing here adapts its wording.
The value-to-reference direction is named as an unlinked inverse and not
admitted as an entry: its sources give a one-line trigger and one trade-off
sentence, and no condition, transition or near miss. It is not merged into
[hold an identity and resolve it explicitly](entry-hold-an-identity-and-resolve-it-explicitly.md),
whose holder keeps an identity rather than a shared referent.

A second catalogue-moves merge used the same register's CM-48 and §1. Its access was summary for
Fowler's cards, chapter 3 excerpt and first edition, and full for Schwentner's
web catalogue, which carries no licence; nothing here adapts either wording.
The register files CM-48 under `caller-obligation`, secondary
`split-invariant`. No route is added: the entry's one route already takes the
split rule, and a caller-obligation reading would add a predicate this text
does not state. Fowler's Hide Method (first edition, p. 303) narrows an
operation's visibility and returns no reference, so it is not evidence here.

The catalogue-forces merge used `docs/research/catalogue-forces-a.md` CF-42
and §1 (access and licences). Its access was full for the Service Cutter
thesis and summary for Riel's heuristics list. The quotations are the
register's, which it checked against its saved source texts. The thesis and
Riel's list are summarise-only; the tool's criteria data is Apache 2.0, and
nothing here adapts either wording. The register files CF-42 under
`caller-obligation`; as with CM-48, no route is added. The criterion's name,
Mutability, gave no alias: it names what suits data for publication, not this
move. Criteria judge what crosses a
boundary and preserve nothing, so this entry's preservation preconditions stay
its own. Riel's 2.7 and Khononov's contract coupling are listed in this
record without a quotation. Both are also CF-05's, whose record proposes
Riel's 2.7 and intrusive coupling as signals for this entry.
`forces-hiding-and-variation-k268` disposed of that proposal from CF-05's
record: neither is adopted, for the reason its evidence row gives. Khononov's
material is summarise-only and is briefly quoted.

The catalogue-smells merge used `docs/research/catalogue-smells-a.md` CS-10,
with the register's §1, §4.3 to §4.5, §5.1, §5.3, §8.1 and §9. Its access
was full for Ganesh, Sharma & Suryanarayana's article, in which the entry is
printed in a condensed form; summaries for the design-smell book, of which
no chapter was read, the checklist being the authors' own; and open for
Palomba et al.'s two studies. The quotations are the register's, which it
checked against its saved source texts, and the finding on change-proneness
is its report. Every source is summarise-only, and each is briefly quoted
or paraphrased and none adapted. The
course notes on the book are secondary and are paraphrased. Deficient,
Leaky and Violated Encapsulation, Indecent Exposure and Insider Trading name
a situation, not this entry's mechanism, so none gives an alias; the alias
rep exposure, which the entry already carries, is unchanged. The register
files CS-10 under `shared-decision` and, where the exposed part is mutable
state under a rule, under `split-invariant`, this entry's route; no route is
added. The record states no preserved property. Its other sentences are
cited in `hide-a-changeable-decision` or recorded in the evidence register's
disposition for CS-10, which also lists what was not adopted.

A second catalogue-smells merge used the same register's CS-21, with its §1
and §5.3. Its access was full for Jerzyk & Madeyski's catalogue and open for
the publisher's excerpt of Fowler's chapter 3. The catalogue's entry text is
MIT-licensed and may be adapted with its copyright notice; Fowler's chapter
is summarise-only. Both are paraphrased here and neither is quoted or
adapted; the quotations are in the evidence register's disposition for CS-21.
Mutable Data and Global Data name a situation, so neither gives an alias.
The register files CS-21 under `split-invariant`, this entry's route, and no
route is added. The record states no preserved property.

The catalogue-coordination merge used `docs/research/catalogue-coordination-a.md`
CC-66 and CC-08, with §1 (access and licences), §4.2 and §4.6 (restrictions
and changed promises), §5.3 (source accounting) and §9 (references). Access
here is register-mediated: WFDP's report and pages, PPP's pre-book PLoP
papers and OPL's pages were read by the mining session, not freshly retrieved
for this merge. PPP's book chapters were not read. All three are
summarise-only; the additions paraphrase the checked passages and adapt no
wording. The register's class-to-entry mapping is not a predicate or proof
of applicability. Its disposition records the classification's selection
owner and the classes not merged here. No existing survey-mediated evidence
row is replaced and no grade is upgraded.

The catalogue-solutions contribution uses CS-09 and §4.1's Entities, Value
Objects, Standalone Classes and Closure of Operations referrals, with §1–2's
access and rights. Evans's Reference printed pp. 11–12, 16 and 23–24 and the
CC BY 4.0 cover licence were read from the saved primary PDF. The addition is
fresh paraphrase, with no quotation, code, diagram or adapted passage. Existing
CM-24 value-object evidence is retained with its original access; another
summary does not exercise that entry or prove runtime enforcement. The
repository's `docs/catalogue-evidence/solutions-invariant-and-identity-k531.md`
records every referring source row and unchanged-meaning locator mapping.

**Lifecycle/trial rationale.** Active after seed admission; untested because no
actual application of this entry has been recorded. Known uses of this exact
entry: none.

**Admission record.** Author: the commissioned seed session
`seed-ownership-and-aliasing-k149`. Admitter: the same session, acting under
the repository owner's scope grant for the seed catalogue
(`strategy-catalogue-k29`). Independence: **self-admitted** — author and
admitter are one session, so admission supplies no independent support.
Rationale: the full entry was read against the entry form; `split-invariant`
answers `yes` because the move makes the decided owner the only writer; the
spreadsheet near miss tests the shared-change (preservation) condition. The
evidence register holds the record.

**Revision record.** Substantive revision 1, the first admitted text. Consumers
identify this text by its enclosing VCS commit or export digest. An editorial
change by `moves-invariants-and-effects-k198` merged the catalogue-moves
register's CM-24: one alias for an established name, the catalogue's evidence,
and the inverse the recovery already described, as a named, unlinked relation.
No claim changed. A further editorial change by `caller-obligation-merges-k208`
merged CM-48: one alias for an established name and the catalogues' evidence.
No claim changed. An editorial change by `forces-caller-obligation-k266`
merged the catalogue-forces register's CF-42 as evidence for the Contracts
and the writes precondition, and Dahan's observation for the Forces in general
form, with no alias or route, recording that the mutability criterion's
service-scale case is not this move. No claim changed. An editorial change by
`forces-hiding-and-variation-k268` recorded the catalogue-forces register's
CF-05 proposal, intrusive coupling and Riel's 2.7 as signals, as not adopted.
No claim changed. An editorial change by `smells-placement-and-exposure-k322`
merged the catalogue-smells register's CS-10 as evidence, with no alias,
signal, contraindication, near miss, route or relation. The vulnerable
degree of deficient encapsulation is consistent with the Entanglement in
general form, and a review checklist's indicator with the first signal, and
no more. An accessibility wider than is required and any public field as
signals, with what studies found of exposed data, and the course notes'
exceptions, are recorded as not adopted. No claim changed.
An editorial change by `smells-invariants-k329` merged the catalogue-smells
register's CS-21 as evidence, with no alias, signal, contraindication, near
miss, route or relation. A smell catalogue's sentence on mutable data is
compatible with the third signal and states less, and Fowler's on global
data that never changes is consistent with the Forces' claim for values that
cannot change, and no more. Wrapping global data is recorded as not adopted
as this move. No claim changed.
An editorial change by `coordination-access-discipline-k374` merged CC-08's
read-only and API recommendations as limited evidence consistent with existing
deliveries, and recorded CC-66's transfer proposal and survey finding without
adding a delivery. No predicate, routing answer, condition, mechanism,
obligation, preservation or check claim changed; revision 1 and the seed
admission remain current. No exposure or effectiveness result follows.

An editorial change by `solutions-invariant-and-identity-k531` merges CS-09's
general-form immutable-value evidence only. Identity distinctions, standalone
classes and same-type results supply no additional selection or guarantee
contract. No predicate, route, condition, delivery, obligation, preservation
or check changes; substantive revision 1, seed admission and untested standing
remain current. No alias or exposure is added.

Substantive revision 2, by `publication-scoping-access-and-calls-k550`, is
material. It keys the `requirement` field on publication of the public field or
returned reference, not on whether every writer is inside the change: the
record is owed even when every known writer has moved to the owner operations or
none is known, and each of the write, the live view and the mutable form is
tested for publication separately, exempting only itself. An owner operation
that meets a consumer's need does not make the field's own form unrecorded. The
incidental-label sentence is replaced by the contract owner's decision for any
still-published element. The Authority precondition and the writes and
shared-change preconditions, Application step 5, the Transition and its end
condition, the Contracts text, the preserved-obligation rows, the falsifiers,
the recovery and the positive case state the same test. Routes, aliases,
relations, questions, sources and quotations are unchanged. Revision 1 had no
recorded application, so no exposure is carried.

An editorial change by `publication-scoping-access-and-calls-k566`
(integrating review `publication-scoping-access-and-calls-review-k565`) states
the interface evidence behind the invented positive case's mutable-form
finding. The case had concluded that the write, the live view and the mutable
form were unpublished from two findings, and it now gives the mutable form its
own, with the contrasting statement that would leave it published. The
requirement field, the Authority row and the obligation rows already tested the
three elements separately, so no claim, precondition, obligation, route, alias,
relation, question or source changed; substantive revision 2 and its admission
remain current.

**Agent premise.** The human-era premise is that programmers lose track of who
holds a reference. An agent reading one client may not see that it writes the
owner's state, which would favour the move; it may also regenerate copies
cheaply. Both are hypotheses for the trials, not documented evidence.

## Examples

**Invented positive case.** An invented timetable unit returns its internal
bookings list, and two clients append to it. Add a `book(room, slot)`
operation that checks for overlap; `bookings()` returns an immutable view.
Move both clients to `book`, one at a time, replaying their imports. The
timetable's interface statement offers `bookings()` as a read of the schedule,
returning a sequence of bookings to read. It states neither that the returned
list may be written nor that it tracks later changes, and it does not offer the
result as a list that callers may sort, filter or edit in place. Read
separately, that is a finding for each of the write, the live view and the
mutable form, so none was published: the list is then closed on those
findings, with no requirement record. A statement that typed the result as a
mutable list, even one that promised no write-through and no live view, would
leave the mutable form published, and the record and the owner's decision
owed for that element alone. Had the statement offered the list to separately released consumers as
writable, the record and the owner's decision would be owed before it was
closed, even if the two clients were its only known writers.

**Invented contrast.** An invented geometry library's `Point` is a record whose
two fields are public and mutable, and a designer proposes making it immutable
because "points are exposed". The library keeps no rule over a point: every
pair of numbers is a valid point, and nothing breaks when a client changes
one. Unlike the near miss, which fails the shared-change (preservation)
condition, this case fails the owner-and-rule (well-formedness) condition: no
rule exists for client writes to break, and the move removes no obligation.
