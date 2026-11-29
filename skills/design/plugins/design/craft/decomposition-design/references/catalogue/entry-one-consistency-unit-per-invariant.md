---
id: one-consistency-unit-per-invariant
substantive-revision: 1
title: Put each invariant's state in one consistency unit (localise the invariant with its owner)
kind: re-conception
entanglements: [split-invariant]
origin: adapted
lifecycle: active
trial: untested
admission: self-admitted
aliases: [aggregate as consistency boundary, entity group, localise each invariant, regroup invariant-bearing state]
conditional: [transition, checkability]
---

# Put each invariant's state in one consistency unit

Adapted from rows C30 and C32 of the combined decomposition-moves survey (DM:
`docs/research/decomposition-moves.md` in the Grove repository) and row D1 of
the combined compositional-reasoning survey (CR:
`docs/research/compositional-reasoning.md`). The synthesis carries them as rows
EK2.1 and EK2.3. The cases below are invented; they are neither executions nor
results. Selection comes first: read the route, its preconditions and the near
miss before the application. The [guide](guide.md) owns the vocabulary,
questions and counter-move rules this entry answers to.

A rule that must always hold relates state that several units own, so every
unit that can change part of that state must cooperate to keep the rule true.
The move groups the state the rule constrains under one owner, a single
consistency unit, and keeps every operation that can break the rule inside
that unit. Other units refer to it by identity and never update its parts
directly. The unit goes by many names: aggregate, entity, entity group, schema
domain (DM C30). Applied to a proposed split, the same move refuses a split
whose parts would jointly determine the parent's validity, and separates bulky
content that no rule constrains instead (DM C32).

## Selection

**Entanglement.** An invariant's state or the operations that can disturb it
span owners. A seat map and the booking list must agree on which seats are
taken, but the map and the list are updated by different units, so a race
between two bookings can sell a seat twice. Every unit that writes either part
must know the rule, and no unit can check it alone.

### Route: split-invariant

**Choose when:** A named invariant constrains state held by more than one
unit, or a proposed split would place that state in more than one unit; one
unit can hold all of that state and perform every operation that can break the
invariant, within the write rate and size the workload requires; and the state
has one permanent owner. Check [the preconditions](#conditions), especially
the true-invariant condition and the write-rate condition.

**Predicate origin:** adapted. **Evidence:** [Evidence](#evidence), mechanism
claim. The grouping, the reference-by-identity contract and the two-sided
sizing failure are DM C30's (Vernon 2011; Evans 2015; Baker et al. 2011). The
proposed-split test is DM C32's (Vernon 2011, part III). The permanent-owner
condition is DM C30's failure column.

**Routing answer:** yes.
**Question revision:** 2.
**Routing rationale:** the `split-invariant` question asks whether one owner
can serialise every invariant-threatening operation within the required
resource bounds. This move makes one unit that serialising owner, and its cost
is a capped write rate for that unit, which is exactly the bound the question
names. Where evidence shows one owner cannot serialise within the bounds, the
move is unavailable, and the `no` stream's partitioned-rights alternatives
apply.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

**Boundary effect:** parameter-dependent on the delivery. Gathering an
invariant's state from several units into one of them combines ownership and
separates nothing. Refusing a proposed split keeps the baseline grouping.
When the invariant's state is carved out of units that keep other
responsibilities, into a new unit, or when bulky unconstrained content is
moved out of the unit, a baseline responsibility is separated, and the
current-unit regroup alternative is owed: merge the current owners whole. An
unknown delivery owes it conservatively.

<a id="conditions"></a>
### Conditions and route scope

The route above is this entry's only tag; every condition applies to it.

**Signals:**

- `split-invariant`: a rule that must hold after every operation relates
  fields that different units update.
- `split-invariant`: concurrent updates through two units produce a state that
  violates a rule each unit checks separately.
- `split-invariant`: a proposed child can change a value that decides whether
  its parent is valid.
- `split-invariant`: a check of the rule must read state from several units
  and then trust that nothing changed before the write.

| Precondition | Type | Evidence needed; enabling work if absent |
|---|---|---|
| The rule is a true invariant: it must hold at the end of every operation, not merely eventually | Well-formedness | Ask whether the user performing the operation is the one who must make the state consistent (Vernon 2011, part II, via DM-A). A rule that may lag is not a true invariant; see [shrink a unit to its true invariants](entry-shrink-a-unit-to-its-true-invariants.md) |
| All the state the invariant constrains, and every operation that can break it, are listed | Well-formedness | Tabulate operations against the invariant. An operation left off the list keeps the invariant split |
| One unit can perform every invariant-threatening operation within the required write rate | Quality | Estimate the unit's write rate under the workload. A unit too large serialises unrelated writes (Baker et al. 2011, via DM C30); if the bound fails, the route's answer is `no` |
| The state has one permanent owner | Well-formedness | State that several parties own together, such as a shared item several users edit, has no single home (DM C30; DM C10's failure column). Ownership must be decided first |
| Every other unit can refer to the unit's state by identity, without updating its parts | Quality | List each outside writer. A writer that needs its update and the invariant's state in one step keeps a cross-unit operation |
| Observable behaviour is preserved, including the invariant | Preservation | Replay each operation's scenarios, including concurrent ones, before and after |
| The owners of the affected units accept the new grouping | Authority | Required whenever state moves between units owned by different parties |

**Contraindications and alternatives.** If the unit would be too large to
serialise its writes, the move trades a violation for contention; seek a
partitioned alternative such as [split a numeric bound into shares](entry-split-a-numeric-bound-into-shares.md), or [keep
the coordination with a distributed transaction](entry-keep-the-coordination.md). If the rule was never a true invariant, [shrink the unit to
its true invariants](entry-shrink-a-unit-to-its-true-invariants.md) instead.
If the state has several permanent owners, first decide ownership; the move
does not apply until one owner exists.

**Near miss.** A project-tracking design keeps a backlog item and its tasks in
one unit because "the item's remaining hours equal the sum of its tasks'
hours". A designer applies this move and makes the whole backlog one unit,
since the tasks of every item also sum into the release burn-down chart.
Every task update now serialises against every other in the release. The
burn-down chart is refreshed after the fact; nobody relies on it being
consistent at the end of each update. The distinguishing fact is the
true-invariant condition: the item total is an invariant, the chart total is
not. The item stays one unit and the backlog does not.

**Forces.** Inside the unit, the invariant is checked and kept by one owner in
one step, and references by identity stop outside units from touching it.
The costs are the unit's capped write rate, and cross-unit operations for any
work that spans units (DM C30). Boundaries drawn too fine force excessive
cross-group operations, and too coarse serialise unrelated writes (Baker et
al. 2011, via DM-A); sizing fails in both directions. A proposed split refused
by this move leaves a larger local reasoning unit, and separating payload
introduces loading rules (DM C32).

## Application

1. Name the invariant and list every piece of state it constrains and every
   operation that can break it.
2. Confirm it is a true invariant: it must hold at the end of each operation.
   Otherwise stop and consider shrinking instead.
3. Choose the owner: an existing unit that already holds most of the state, or
   a new unit.
4. Move the constrained state into the owner and route every listed operation
   through it; outside units keep an identity and ask the owner to act.
5. Separate any bulky content the invariant does not constrain, if keeping it
   would make the unit too large or slow to load.
6. Record the unit, its invariant and its expected write rate.

**Transition (conditional field).** When other units, or stored records, hold
the constrained state today, the new owner first becomes the only writer while
readers keep their current access; stored copies migrate to the owner, and
outside writers move one at a time to requests by identity. Consumers outside
the change keep their published operations, now served through the owner. No
branch of this move drops a published promise: the invariant keeps holding,
and it now holds by construction rather than by cooperation.

## Result

**Contracts.** One unit holds the state an invariant constrains and performs
every operation that can break it; the invariant holds at the end of each of
its operations. Other units refer to it by identity. Its write rate is capped
by its serialisation.

**Preserved obligations.** Preserve every operation's observable behaviour and
the invariant itself.

| Obligation | Disposition and discharger | Check |
|---|---|---|
| Keep the invariant after every operation | Moved from cooperating units to the one owner; removed as a cross-unit obligation | Each listed operation's scenarios, including concurrent ones |
| Perform operations that span this unit and others | Retained, now as cross-unit operations with their own policy | List each; one without a stated policy is an open obligation |
| Serve outside writers | Moved to requests by identity to the owner | No outside unit writes the state directly |
| Load bulky unconstrained content | Moved to a separate unit, when separated | Loading rule stated for each consumer |

**Verification benefit (conditional field).** The local property is the
invariant, checked against the owner's operations only. In the seL4 project,
local changes re-verified at roughly three to five times the size of the code
change, while a feature cutting across invariants that had to hold over the
whole kernel interface cost far more (Klein et al. 2009; Andronick et al. 2012,
R, via CR D1). Invariants that still span owners remain composition
obligations. The support is one project's change-cost record, Moderate and
from one lineage; the proof-size regression is **not** evidence for this lever
(CR §6.2). No measurement exists for this invented case.

**Costs and failure modes.** A capped write rate; cross-unit operations for
work that spans units; a larger local reasoning unit; loading rules for
separated payload. The move fails when the state has no permanent owner, and
when the unit, sized to the invariant, still cannot serialise the workload.

## Check and recovery

Check **preservation** by replaying each invariant-threatening operation,
alone and concurrently, before and after the move. These are proposed checks,
not results.

Check **improvement** with one recorded change to the invariant or to an
operation that threatens it: does it now touch only the owning unit? And does
the invariant's check read only that unit's state? Falsifiers include an
outside unit still writing the state, contention that now blocks unrelated
work, and a new operation that must span units to keep the invariant.

**Inverse/recovery.** Return the state to its former units and restore their
cooperation, or split the unit along the lines it replaced. Stored state
migrated to the owner must be migrated back; the invariant is again owed by
cooperation.

## Relations

Targets without admitted entries are deliberately named, unlinked alternatives.

| Type | Target | Condition and reason |
|---|---|---|
| `alternative-to` | [Shrink a unit to its true invariants](entry-shrink-a-unit-to-its-true-invariants.md) | The rule that ties the state together need not hold at the end of every operation |
| `inverse-of` | [Shrink a unit to its true invariants](entry-shrink-a-unit-to-its-true-invariants.md) | A split that exported consistency work is recovered by regrouping its invariant-bearing state |
| `alternative-to` | [Split a numeric bound into shares](entry-split-a-numeric-bound-into-shares.md) | One owner cannot serialise the workload, and the invariant is a numeric bound |
| `alternative-to` | [Keep the coordination: a real or faster distributed transaction](entry-keep-the-coordination.md) | The state must stay with several owners, and the commit latency is acceptable |
| `alternative-to` | [Make ownership exclusive](entry-make-ownership-exclusive.md) | The state has several owners by accident, not by the domain |
| `alternative-to` | Baseline: leave as is | The cooperating units already keep the invariant, and it is not expected to change |
| `alternative-to` regroup | [Merge the current owners whole](entry-merge-units-that-change-together.md) | The invariant's state is spread over a few units whose other responsibilities change with it |

## Evidence

**Origin.** Adapted from the combined research's C30 and C32 transformations
and the D1 design choice. The routing predicate, preconditions, near miss,
cases and field structure are our synthesis. They are not quotations or claims
that the cited authors endorsed this entry. No source code, diagram or long
passage is reproduced.

| Claim | Support and limits |
|---|---|
| Aggregate-wide rules and synchronous enforcement inside the boundary; source-context limits | Evans's [DDD Reference](https://www.domainlanguage.com/wp-content/uploads/2016/05/DDD_Reference_2015-03.pdf), printed p. 16, freshly read for the catalogue-solutions register's CS-08 (A). Consistent with this entry's existing grouping and within-unit consistency mechanism only. This is the same Evans source already credited through CC-01, not independent corroboration. The complete summary permits internal-member references within one operation and enforcement by a designated framework; neither establishes this entry's exclusive owner discipline or mutable exposure's closed write paths. Its asynchronous cross-boundary updates and one-server placement remain source choices, not requirements added here; this entry retains an explicit policy for every spanning operation, including coordination. The source supplies no complete mutator/alias inventory, affordable workload, accepted owner, preservation oracle or migration protocol. No field, alias or efficacy claim is added. |
| Group an invariant's data under one root or key and keep transactions inside it; references by identity outside; a capped write rate | Vernon 2011 and Evans 2015, as the catalogue-coordination register's CC-01 and CC-02 records quote them (A), for the grouping, the transaction and the reference. Vernon: "A properly designed aggregate is one that can be modified in any way required by the business with its invariants completely consistent within a single transaction." Evans: "Choose one entity to be the root of each aggregate, and allow external objects to hold references to the root only". Vernon narrows the reference to an identity: "Prefer references to external aggregates only by their globally unique identity, not by holding a direct object reference" (CC-02). The record gives Vernon's sentences as Parts I and II and does not say which part holds each. DM C30 and DM-A row 27 are the earlier report; one survey's corpus, and Vernon is shared with DM-B. The capped write rate stays theirs, with the production reports from Megastore, F1, GitHub and Figma (R): the register holds no quotation of it |
| Everything inside the unit is consistent when its operation commits | Vernon, as the register's CC-01 record quotes it: "When the transaction commits, everything inside one boundary must be consistent." (A). Evidence for the Contracts and for the obligation row that moves the invariant to the one owner. Evans's "It is difficult to guarantee the consistency of changes to objects in a model with complex associations." (the same record) is consistent with the Entanglement, and no more |
| Work that spans units is not atomic | Helland 2007, as the register's CC-01 record quotes it: "Atomic Transactions Cannot Span Entities", for an entity that is "a collection of data with a unique key known to live within a single scope of serializability" (A). Consistent with the Costs' cross-unit operations and with the obligation row that retains them with their own policy, and no more: Helland's model has no transaction across entities, where the entry leaves each spanning operation's policy open, a distributed transaction among them. Of its premises Helland says: "We simply assume these are true based on experience." |
| Too-fine boundaries force cross-group operations; too-coarse boundaries serialise unrelated writes; data with no permanent owner does not fit | DM C30's cost column and DM-A, quoting Baker et al. 2011 (Megastore, R); the catalogue-coordination register holds no quotation of Baker et al. Vernon names a failure in each direction in his own terms, as the register's CC-01 record quotes it: "We could fall into the trap of designing for compositional convenience and make them too large. At the other end of the spectrum we could strip all aggregates bare, and as a result fail to protect true invariants." (A). That is consistent with the Forces' "sizing fails in both directions", and no more: Vernon's directions are a unit drawn for convenience and a unit that no longer protects a true invariant, not cross-group operations and serialised writes |
| Refuse a split whose children jointly determine the parent's validity; isolate bulky content separately | DM C32 and DM-B M7: Vernon 2011, part III (A; the example is fictitious). DM-A records the same case as a counterexample to C31. The catalogue-coordination register read the essays in full and holds no quotation of the part III refusal (its CC-01 record quotes only the false-invariant before-state), so the row stays the surveys' |
| Local changes re-verify at roughly 3–5× the code change; invariants spanning owners become composition obligations | CR D1: Klein et al. 2009 and Andronick et al. 2012 (R), Klein et al. 2014; Moderate, one lineage. The quadratic is not evidence for this lever (CR §6.2) |
| The true-invariant test | Vernon 2011, part II, via DM-A §*State ownership and invariants* (A). The catalogue-coordination register's CC-01 record quotes Vernon's definition: "An invariant is a business rule that must always be consistent." and "When discussing invariants, we are referring to transactional consistency." (A; Parts I and II). Evidence for the precondition's first column, a rule that must hold at the end of every operation. The test in its third column, whose job it is to make the state consistent, is quoted only in the register's CC-03 record, which `coordination-follow-up-owner` disposes of; here it stays DM-A's |
| The merge is catalogued at the model and table scales | Context Mapper's AR-6 Merge Aggregates yields "One aggregate containing all objects (entities, value objects, etc.) of the two input aggregates", provided the two hold no domain objects of the same name, and is the stated inverse of AR-1 Split Aggregate by Entities (full access). Ambler & Sadalage's Merge Tables keeps the old tables synchronised by triggers until a stated drop date (intent and diagram, summary access). Via the catalogue-moves register, CM-20 (A). Supports the Transition field's migration of stored copies to the owner (our reading) |
| AR-6's trigger is not this entry's, so it supplies no alias | AR-6 applies where "you may find multiple aggregates containing entities which belong together (for example because they share a common lifecycle)". A shared lifecycle is not a true invariant, and the refactoring checks none. Our reading: a key lookup would lead a lifecycle-driven reader to a route whose true-invariant condition they may not meet |
| State that must be kept consistent is a reason to keep it under one owner, stated as a criterion for where to cut | Service Cutter's CC-9 Consistency Constraint: "A group of nanoentities that have a dependent state and therefore need to be kept consistent to each other.", with Dahan's rule on its card: "If modifying the value of one attribute involves changing the value of another, then those two attributes should fall under the responsibility of the same service." (thesis §4.2; full). Richardson: "the desire to implement an operation using an ACID transaction acts as an attractive force between the operation’s subdomains." (Prefer ACID over BASE; full). *The Hard Parts* asks "Is an ACID transaction required between separate services?" (ch. 7; full). At the code scale, "Connascence of value is when several values must change together." (connascence.io; full). Via the catalogue-forces register, CF-10 (A; Service Cutter's two sample systems are self-judged). Supports the signals and the route's first clause. Our reading: values that must change together need not agree at the end of every operation, so connascence of value is a signal, not the true-invariant condition |
| Whether atomicity is required depends on the operation, and is the business's decision | Richardson: "The strength of the force depends upon the details of an operation."; for a two-step create-then-notify operation, "the lack of ACID transactions is not a significant problem." (Prefer ACID over BASE; full). *The Hard Parts* consolidates the services only "if having a single-unit-of-work ACID transaction is required from a business perspective", and its second worked trade-off keeps them apart for security and will "work out how we can mitigate some of the issues with data consistency" (ch. 7; full). Via the catalogue-forces register, CF-10 (A). Supports the true-invariant precondition, and the contraindication for state that must stay with several owners. Neither source names the mitigation, so neither is evidence for a particular alternative (our reading) |
| The state and the operations are listed by a function-to-table map | *The Hard Parts*' map, "where owner implies writes (and corresponding reads) and access implies read-only access to a table not owned by that function", with the symptom that "every operation in Service B requires access to data in table 5 (owned by Service C)" (ch. 7; full). Via the catalogue-forces register, CF-10 (A). Supports the listing precondition's tabulation of operations against the invariant |
| Encapsulation gives a rule over several units no single enforcer | Moseley & Marks: "encapsulation-based integrity constraint enforcement is strongly biased toward single-object constraints" (*Out of the Tar Pit* §5.1.1; full). Via the catalogue-forces register, CF-11 (A). Supports the Entanglement's claim that no unit can check the rule alone. Their remedy, integrity constraints stated in the logic as "boolean expressions which must hold at all times", is recorded in the register and not adopted: it changes where the rule is stated, not who owns the state |
| **Recorded, not adopted:** a database that several services access, as a signal; three remedies by case, as a question that routes among this entry and two others; services that write disjoint tables in one database, as a near miss; a shared database as a documented pattern, as an exception | Three catalogues of microservice anti-patterns list a database that several services access, and the *Interface Refactoring Catalog* lists a shared database with no clear ownership boundaries (Taibi, Lenarduzzi & Pahl; Tighilt et al.; Neri et al.; A, with M for the first two). The sentences that the catalogue-smells register quotes for the structure do not say that a second service writes, and none names a rule over the data. The first clause of this route asks for a named invariant, and the [guide](guide.md) distinguishes `split-invariant` from units that merely communicate. So the structure shows no clause of the route, and a signal that states it would read a shape and no rule; it is not added. By our reading the nearest entry to the structure as those sources describe it is [splitting an entity between contexts](entry-split-an-entity-between-contexts-sharing-its-identity.md), whose first signal has a table that several contexts use and whose route asks that no invariant relate the parts. The detectors' rules that the register read count the units that access a store, or compare their data sources, and one catalogue's symptoms are, on the register's reading, what another gives as two of its solutions. The function-to-table map in a row above is the one observation in the record that tells a write from a read. *A count, which is none of the register's three kinds of evidence:* 10 of Taibi et al.'s 27 interviewees reported the shared store, at a median perceived harm of 6 of 10, and 5 reported a service that reaches another's private data, at a median of 5 (the register's report). *Three remedies by case.* Neri et al. give a split of the store, a data manager in front of it and a merge of the services. The register proposes the three cases as the question that routes among this entry, [single writer](entry-single-writer.md) and [shrinking a unit to its true invariants](entry-shrink-a-unit-to-its-true-invariants.md). As the record quotes the source, one remedy has a condition that can be observed, one is called always applicable, and one applies where the application was split too much. The question that routes within `split-invariant` is the guide's. It puts this entry and the second in its `yes` stream and the third in its `no` stream, and does not tell the first two apart; the merge is routed by another kind. The proposal is not adopted here, and the guide is not changed. Each remedy is read in the row of the entry that the register maps it to. *A near miss.* The register proposes services that share a database server and write disjoint tables. It is not adopted. That the state is disjoint does not tell the case from this entry's own Entanglement, in which two units update different state under one rule. The fact that does, whether a rule relates the tables, is in no sentence that the record quotes, and the contrast below already tests it. *An exception.* Richardson documents a database that services share, each reaching data that the others own within local transactions, as a pattern, with consistency that those transactions enforce as its benefit (his pattern page; A). It leaves the design as it is. The nearest field is the baseline relation, under which the cooperating units already keep the invariant; the page names no invariant, and it is credited to no field. *What the entry already says of the alternatives.* The Relations send a rule that need not hold at the end of every operation to shrinking, state that has several owners by accident to [making ownership exclusive](entry-make-ownership-exclusive.md), and state spread over a few units whose other responsibilities change with it to a merge of the owners. The signals, the route, the near miss and the Relations are unchanged. The evidence register's disposition for CS-20 has the quotations, the searches and the three tests for a near miss. Via the catalogue-smells register, CS-20 |
| **Recorded, not adopted:** a rule that a transaction changes one unit, as an Application step; Vernon's four reasons to break it, as contraindications; Helland's latent co-location bug, as a failure mode; Evans's boundaries for distribution, as a force; Vernon's diagnostic, as a signal | The catalogue-coordination register's CC-01 record (A for each source). *The rule.* Vernon: "a properly designed bounded context modifies only one aggregate instance per transaction in all cases.", with its consequence for the user interface: "it implies that the user interface should concentrate each request to execute a single command on just one aggregate instance." This entry does not restrict a transaction to one unit: it retains each operation that spans units as an obligation with its own policy. The rule would add a step and narrow that row, and Vernon himself gives four reasons to break it. *The reasons.* Each is an exception to a rule the entry does not state, so none is a contraindication here. A batch of creations that is "semantically no different than creating one at a time repeatedly" threatens no rule that ties state together; a project with no out-of-band mechanism is read in [shrinking a unit to its true invariants](entry-shrink-a-unit-to-its-true-invariants.md), whose precondition on messaging machinery it bears on; an imposed global transaction is the register's CC-18, `keep-the-coordination`'s slice; and query performance is CC-02's, read in [holding an identity](entry-hold-an-identity-and-resolve-it-explicitly.md). *The latent bug.* Helland: "A simple test-case which counts on atomicity with a neighbor in a key-range partitioning will very likely experience that atomicity during the test deployment. Only later when redeployment moves the entities across different scopes of serializability will the latent bug emerge". It is consistent with the obligation row that lists each operation spanning units and calls one without a stated policy open, and no more: the row does not say that a test can mask one. The source reports no case, and its premises are assumed from experience (the row above), so no failure mode is added. *Distribution.* Evans's "Keep an aggregate together on one server." and the second half of his "Use the same aggregate boundaries to govern transactions and distribution." say where a unit is placed: a driver of placement and scale with no vocabulary key (the register's CC-U1), credited to no field. *The diagnostic.* Vernon: "If you are modifying multiple instances in a single transaction, it may be a strong indication that your consistency boundaries are wrong." It is consistent with the first signal, and no more: it names a shape and no rule, and Vernon's own batch case meets the shape where breaking the rule is harmless. A signal that states it would read a shape and no rule, as the CS-20 row above records for a shared database. The signals, the route, the preconditions, the contraindications, the Application and the Costs are unchanged |
| The owner is an existing unit or a new one (Application step 3); the other units' writes become requests to it (the outside-writer row); work that spans units keeps a policy of its own (the spanning-operation row). **Recorded, not adopted:** keeping a shared store, as an alternative with its condition; the choice among a split, a new owner, a delegate and a merge, as a routing question | The catalogue-coordination register's CC-04 record (A for each source). *Two owners.* Wirfs-Brock's tutorial notes, where "more than one object must know the same information to perform an action": "A new object could be created with the responsibility for being the sole repository of this information.", or an existing object "could assume the added responsibility of maintaining the information." (p. 24; full). Each is consistent with Application step 3, an existing unit that already holds most of the state or a new unit, in general form, and no more: the objects must know the information, which names no rule over it and no write, so the route's first clause is not shown. The third remedy in the notes, a collapse, is read in [merging units that change together](entry-merge-units-that-change-together.md). *The Hard Parts*' common ownership, "Solution: create a new service that owns the data.", and its delegate technique are glosses that the register holds as secondary, and are credited to no field. *After the move.* Richardson's database per service: "Keep each microservice’s persistent data private to that service and accessible only via its API. A service’s transactions only involve its database." (pattern page; full). The first sentence is consistent with the Contracts and the outside-writer row, and no more, since it names no invariant. The second is the rule of one unit per transaction, which the row above records as not adopted. His "Implementing transactions that span services - use the Saga pattern." names one policy for the spanning-operation row, consistent with it and no more; the saga is [running local transactions with compensations](entry-run-local-transactions-with-compensations.md), for which the register has a record of its own. *A store kept shared.* The register proposes keeping the store shared as an alternative, with *The Hard Parts*' data-domain condition, "multiple owners (write)" and "high responsiveness", from the authors' workbook slide (secondary), and sets it beside Richardson's two pages, one titled "Pattern: Shared database" and the other naming "The Shared Database anti-pattern" (its §4.7). Several owners is the case that the permanent-owner precondition refuses until ownership is decided, and keeping the store is consistent with the baseline relation, which leaves the design as it is, and no more: the words are a slide's, with no case, and responsiveness is a quality requirement with no vocabulary key. No relation's condition is changed, and the disagreement between the catalogues is recorded and not settled. The row above for the catalogue-smells register's CS-20 has Richardson's pattern page and its benefit. *The choice.* The register proposes the branches' conditions as the choice that this entry's contraindications point between, with the shared store added to Neri et al.'s three remedies. It is not adopted, for the reason that the CS-20 row gives for the three: the question that routes within a kind is the guide's. No source measures any branch; Neri et al.'s weights count mentions in the literature |
| The burn-down near miss, the `yes` routing answer and the boundary-effect reading | New synthesis |
| This catalogue form improves selection or transfer | Hypothesis only; no application or comparative result for this entry |

The grouping rests on advocacy and production reports within one survey's
corpus, and the verification lever on one project lineage. No first-hand
post-mortem of an aggregate drawn too large was found, and Vernon's example is
fictitious (DM-A, gaps). The move catalogues read by the catalogue-moves
register add listings, not evidence that the grouping pays. The
catalogue-coordination register's primary read found no source that measures
the effect of resizing a unit (its CC-01 record and §6), or any branch of the
choice among a split, a new owner, a delegate and a merge (its CC-04 record).

**What each source preserves.** Vernon's grouping keeps the invariant at the
end of every operation inside one unit (DM C30). Context Mapper guarantees
only that "the result is always a correct CML model which compiles without
errors", which is model validity. A database refactoring keeps "both its
behavioral and informational semantics" (Ambler & Sadalage, ch. 1). This
entry's preservation precondition, including the invariant, is its own, and a
tool that applies AR-6 does not discharge it (catalogue-moves register §8.1;
our reading). The criteria sources judge a cut and preserve nothing. Service
Cutter's thesis says its constraints are guaranteed, but the scorer the
catalogue-forces register read weighs them against the other criteria, so a
cut it proposes can still split an invariant (CF-10's limits).
The catalogue-smells register's record for CS-20 describes a smell and three
remedies for it, and states no preserved property. The catalogue-coordination
register's CC-01 record quotes Vernon's commit-time consistency inside one
unit, as the grouping row above gives it; Helland's paper assumes its entity as
a premise and states no refactoring or preserved property.

**Mining provenance.** Exact material used: the repository surveys
`docs/research/decomposition-moves.md` §8.5 rows C30 and C32, §4.2 and §9;
`docs/research/decomposition-moves-a.md` row 27, its state-ownership paragraph
and its boundary-failure paragraph citing Baker et al. 2011;
`docs/research/decomposition-moves-b.md` M7 and its aggregate-boundaries
worked change; `docs/research/compositional-reasoning.md` §10.1 row D1 and
§6.2; and `docs/research/compositional-reasoning-a.md` §3.5. Access is
survey-mediated, not a fresh primary-source read. Short quotations are the
surveys' quotations of their sources.

The catalogue-moves merge used `docs/research/catalogue-moves-a.md` CM-20, §1
(access and licences), §4 (inverse pairs and duals) and §8.1. Its access was
full for Context Mapper's AR pages and summary for Ambler & Sadalage's intents
and diagrams and for Fowler & Sadalage 2016. The quotations are the
register's, which it checked against its saved source texts. Context Mapper's
documentation is MIT, but nothing here adapts its wording, and the database
book is summarise-only. The *Interface Refactoring Catalog*'s Extract and
Inline Information Holder, which it names as the API-level counterparts of
AR-1 and AR-6, are cited for CM-43.

The catalogue-forces merge used `docs/research/catalogue-forces-a.md` CF-10
and CF-11, §1 (access and licences) and §4.1. Its access was full for
Service Cutter's thesis, Richardson's force page, *The Hard Parts* chapter 7,
connascence.io and *Out of the Tar Pit*. The quotations are the register's,
which it checked against its saved source texts. Service Cutter's criteria
data is Apache 2.0 and connascence.io is CC BY-SA 3.0, but nothing here adapts
their wording, and the books are summarise-only. No criterion name became an
alias: each names a force for keeping state together, not this move's
mechanism.

The catalogue-smells merge used `docs/research/catalogue-smells-a.md` CS-20,
with the register's §1, §4.6, §4.8, §5.1, §5.3, §6, §8.1 and §8.2. Its
access was open for the author version of Taibi, Lenarduzzi & Pahl's
taxonomy, for the preprint of Neri et al.'s review, for an author's copy of
Tighilt et al.'s catalogue, for the *Interface Refactoring Catalog* and for
the code of one detector; by the record Richardson's two pattern pages were
read in full. The published versions of the first two were not read, and a
second detector's rule is known from a paper that the register has as
secondary. Each is paraphrased
here and none is quoted or adapted; the quotations are in the evidence
register's disposition for CS-20. The counts of interviewees are the
register's report. Shared Persistence and Inappropriate Service Intimacy
name a situation, not this entry's mechanism, so neither gives an alias. The
register files CS-20 under `split-invariant`, this entry's route, and no
route is added. The record states no preserved property.

The catalogue-coordination merge used `docs/research/catalogue-coordination-a.md`
CC-01, with CC-02 for Vernon's identity sentence, and the register's §1, §4.1,
§4.2, §5.1, §5.2, §5.3, §6 and §8.1. That register read Vernon's 2011 essays
and Helland's 2007 paper in full, the entries of Evans's *Domain-Driven Design
Reference* that it mined in full, and chapter 10 of *Implementing Domain-Driven
Design* from the publisher's sample pages. The essays allow no derivatives and
the book is summarise-only; Evans's reference (CC BY 4.0) and Helland's paper
(CC BY 2.5) permit adapted wording with attribution, but nothing here adapts
it. Wherever an evidence row above names the register, its quotations are the
register's checked quotations of those primaries. Each other quotation is
still the survey's, and its row says so. The record's proposals that were not
adopted, and the reasons, are in the evidence register's disposition for CC-01.

A second catalogue-coordination merge used the register's CC-04, with its §1,
§4.1, §4.7 and §5.3. That register read Wirfs-Brock's tutorial notes and
Richardson's pattern pages in full, and holds *The Hard Parts*' glosses as
secondary: it read the book's contents and the authors' slides, and no chapter
text. All are summarise-only, and nothing here adapts their wording; the
quotations are the register's checked quotations. Data ownership, Database per
Service and Shared Database name a situation or a remedy, not this entry's
mechanism, and give no alias. The record's other sentences, and what was not
adopted, are in the evidence register's disposition for CC-04.

The catalogue-solutions contribution uses CS-08 and §4.1's Entities and
Aggregates referrals, with §1–2's access and rights. Evans's Reference printed
pp. 11–12, 16 and 23–24 and its CC BY 4.0 cover licence were read from the saved
primary PDF. Only p. 16 contributes the source-context row; identity/value
distinctions and the other summaries remain comparisons. Fresh paraphrase,
no added quotation or adapted passage. Earlier survey/register-mediated
evidence keeps its actual access and support. The repository's delivery record
`docs/catalogue-evidence/solutions-invariant-and-identity-k531.md`
records whole-predicate comparisons, unsupported fields and locator mapping.

**Lifecycle/trial rationale.** Active after seed admission; untested because no
actual application of this entry has been recorded. Known uses of this exact
entry: none.

**Admission record.** Author: the commissioned seed session
`seed-consistency-boundaries-k148`. Admitter: the same session, acting under
the repository owner's scope grant for the seed catalogue
(`strategy-catalogue-k29`). Independence: **self-admitted** — author and
admitter are one session, so admission supplies no independent support.
Rationale: the full entry was read against the entry form; the `yes` answer
follows because the move makes one unit the serialising owner and its cost is
the question's resource bound; the burn-down near miss tests the
true-invariant condition. The evidence register holds the record.

**Revision record.** Substantive revision 1, the first admitted text. An
editorial change by `seed-ownership-and-aliasing-k149` linked the
make-ownership-exclusive alternative once it was admitted; no claim changed. An
editorial change by `seed-operation-restructuring-k152` linked the now-admitted
shares alternative (DM C38); no claim changed. Consumers identify this text by
its enclosing VCS commit or export digest. An editorial change by
`seed-transactional-coordination-k153` linked the now-admitted
keep-the-coordination (DM C41) alternative; no claim changed. An editorial change by `seed-merge-moves-k166` linked the now-admitted merge-units-that-change-together (DM C66) regroup alternative in Relations; no claim changed. An editorial change by `worked-examples-k30` named the worked example in Examples; no claim changed. An editorial change by `moves-invariants-and-effects-k198` merged the catalogue-moves register's CM-20 merge side as evidence, with no alias, and stated what each source preserves. No claim changed. An editorial change by `forces-invariants-and-requirements-k262` merged the catalogue-forces register's CF-10 and the *Out of the Tar Pit* strand of CF-11 as evidence, with no alias, and stated what the criteria sources preserve. No claim changed.
An editorial change by `smells-invariants-k329` recorded the catalogue-smells
register's CS-20 as not adopted: a database that several services access as
a signal, three remedies by case as a routing question, services that write
disjoint tables as a near miss, and a shared database as a documented
pattern. No field is credited. No alias, signal, near miss, route or
relation was added. No claim changed.
An editorial change by `coordination-consistency-units-k363` merged the
catalogue-coordination register's CC-01 as an evidence upgrade. The grouping
row now cites Vernon and Evans through the register's checked quotations, and
the capped write rate stays the surveys'. Two evidence rows were added, for
the commit-time consistency and for work across units, and the sizing, refusal
and true-invariant rows now say what the register quotes. The rule of one unit
per transaction, its four exceptions, Helland's latent bug, Evans's placement
and Vernon's diagnostic are recorded as not adopted. The provenance now says
what that register read. No alias, signal, precondition, contraindication,
cost, obligation row, route or relation was added. No claim changed.
An editorial change by `coordination-ownership-and-writers-k364` merged the
catalogue-coordination register's CC-04 as evidence. Wirfs-Brock's new and
existing owners are consistent with Application step 3, and Richardson's
database per service with the Contracts, the outside-writer row and the
spanning-operation row, and no more. A shared store kept as an alternative with
*The Hard Parts*' condition, and the choice among the branches as a routing
question, are recorded as not adopted. No alias, signal, precondition,
contraindication, cost, obligation row, route or relation was added. No claim
changed.

An editorial change by `solutions-invariant-and-identity-k531` merges CS-08's
bounded source-context evidence, explicitly retaining Evans's temporary-reference,
framework and cross-boundary choices without adopting them. The already credited
source supplies no independent corroboration. No predicate, route, precondition,
mechanism, obligation, preservation or check changes; substantive revision 1,
seed admission and untested standing remain current.

**Agent premise.** The sources' arguments concern human teams keeping rules
consistent across code they partly own. An agent editing one unit may not see
a rule enforced by cooperation with another, which would favour the move; a
larger invariant-bearing unit may also suit an agent better than several small
ones whose missing composition protocol it must invent (DM-B, aggregate
boundaries). Both are hypotheses for the trials, not documented evidence.

## Examples

**Invented positive case.** A theatre's booking service stores the seat map in
one table, owned by the venue module, and bookings in another, owned by the
sales module; each checks "no seat is booked twice" against its own table.
Make one performance's seat map and its bookings one unit, owned by a
performance module that performs every booking and release. Other modules hold
the performance's identity. One performance's bookings serialise, which the
expected booking rate allows. Replay two concurrent bookings of one seat
before and after.

**Invented contrast.** A news site's article unit holds the text and its
images. A designer proposes splitting the images into their own
unit and refuses, citing this move, because "the article must be consistent".
No rule relates the images to the text at the end of each operation; the
images are bulky, unconstrained content. Unlike the near miss, the question is
not whether a rule is true but whether one exists: the true-invariant condition
names none. Separating the images is ordinary payload isolation, and this
move's refusal does not apply.

**Worked example.** The skill's `references/example-entangled-design.md` replays Vernon's refused split as a contrasting case, where this entry keeps the invariant with its owner and moves the bulky content out. It is a replay, not an application record, and leaves this entry untested.
