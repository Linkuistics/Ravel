---
id: migrate-through-a-read-through-bridge
substantive-revision: 2
title: Migrate data through a read-through bridge (make a bridge to the new town)
kind: enabling
entanglements: [transition-obstacle]
origin: adapted
lifecycle: active
trial: untested
admission: self-admitted
aliases: [make a bridge to the new town, the bridge to the new town, data bridge]
conditional: [transition, requirement]
---

# Migrate data through a read-through bridge

Adapted from OORP's Make a Bridge to the New Town (Demeyer, Ducasse &
Nierstrasz, *Object-Oriented Reengineering Patterns*, Migration Strategies),
which the catalogue-moves register carries as CM-82
(`docs/research/catalogue-moves-a.md` §3.11 in the Grove repository). The
cases below are invented; they are neither executions nor results. Selection
comes first: read the route, its preconditions and the near miss before the
application. The [guide](guide.md) owns the vocabulary, questions and
counter-move rules this entry answers to. The skill's existing-system path
owns the movement and consistency record, recovery and the retirement record
this entry relies on.

The move carries data from an old store to a new one object by object, while
the system keeps running. Every read and write of the data passes through a
bridge. Writes go to the new store. A read finds the object in the new store,
or, "if the data have not already been migrated" (OORP), reads it from the old
store through the bridge. A sweep copies whatever no read or write has moved,
and when nothing is left the bridge and the old store are removed. Authority
is held per object, not per stage: an object's authoritative store is the old
one until it is copied or written, and the new one from then on. Nothing is
written to both stores, so nothing needs reconciling. Instead, no reader may
reach the old store around the bridge, a copy must never overwrite a write,
and a delete must leave a mark the bridge can see.

## Selection

**Entanglement.** An invented city's parking service keeps two million
permits, most long expired, in a document store it is retiring. The target
puts permits in a relational store behind the same permits service. Permits
are issued and renewed all day. A full copy at the measured rate would take
weeks, and the service must start using the new store's queries for new
permits now. Most old permits will never be read again, but any of them may
be, when a disputed fine comes in.

### Route: transition-obstacle

**Choose when:** Reaching the target moves persisted data from an old store
to a new one while the system keeps reading and writing it; every read and
write of that data can be made to pass through one bridge, so that no reader
reaches the old store around it; the bridge can tell for every object which
store is authoritative, deletions included; and each object can be mapped
from the old form to the new on its own, within a read's time budget. Check
[the preconditions](#conditions), especially the routed readers, the deletion
marks and the mapping.

**Predicate origin:** adapted. **Evidence:** [Evidence](#evidence), mechanism;
the predicate adapts OORP's problem statement and its mapping trade-off. The
routed-reader and per-object authority qualifications are the path's Movement
and consistency row applied object by object, our synthesis.

**Routing answer:** yes.
**Question revision:** 1.
**Routing rationale:** the `transition-obstacle` question asks whether
externally held state or consumers must move to reach the target. This move
exists to move persisted state out of the old store, so the fact holds
whenever it applies. A change that leaves the data in its store, read and
written in place, has nothing for it to do; that is the `no` branch, served by
the seam entries (`branch-by-abstraction`, `intercept-at-the-edge`) with the
store unmoved.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

**Boundary effect:** none. The component that owns the data owns it before,
during and after; only the store behind it changes. The bridge and the sweep
are migration machinery removed at the end, and the stopping states are
judged under the existing-system path. The one exception to that is
a published form of the old store itself (its schema, location or
direct access): retiring it drops it, and the requirement change below owns
that. OORP applies the move while a
replacement component takes over from a legacy one; that replacement is a
delivery, and which component owns the data in the target is the effect of
the redesign's own mechanism, assessed with it. A bridge kept in the target,
serving reads from two stores for good, is not an acceptable final state of
this move.

<a id="conditions"></a>
### Conditions and route scope

The route above is this entry's only tag; every condition applies to it,
except the last, which applies only where the old store's form is published:
promised or documented to a reader or writer outside the data's owning
component, whether or not any is known today.

**Signals:**

- `transition-obstacle`: the target puts data in a different store, table,
  engine or shape, and the new store must start serving before a full copy
  could finish.
- `transition-obstacle`: most of the old data is rarely read, and copying it
  all before the switch would hold the target back for data few readers need.
- `transition-obstacle`: code that reads and writes the data is to be retired
  while the data is kept; OORP routes a component with many defects to
  replacement through this bridge (Fix Problems, Not Symptoms).

| Precondition | Type | Evidence needed; enabling work if absent |
|---|---|---|
| Every read and write path to the data is inventoried and passes through the bridge: application code, batch jobs, reports, administrative tools and other teams' readers. From the first write that lands in the new store, a reader of the old store sees stale data | Well-formedness | Route the reads and writes through one persistence seam first ([branch by abstraction](entry-branch-by-abstraction.md)). OORP redirects the legacy component's writes "so that the new data stay up-to-date"; that its reads must also pass through the bridge is our synthesis |
| The bridge can tell, for every object, which store is authoritative: the new store for every object it holds or has a deletion mark for, the old store for the rest. A delete leaves a mark in the new store | Well-formedness | Add deletion marks before the bridge takes writes. Without them a deleted object that was never copied is read again from the old store |
| A copy never overwrites a write: an object is copied into the new store, on a read or by the sweep, only if the new store holds nothing for it, and a write to an object not yet copied first obtains the whole object through the bridge | Preservation | Use an insert that fails when the object exists, or a conditional write. A copy that races a write and wins loses the write |
| Each object maps from the old form to the new on its own, the mapping is declared with a comparison that checks it, and the mapping and the second lookup fit a read's time budget | Quality | Measure the mapping on the slowest objects. OORP: "A data bridge can be tricky to implement correctly if there is not a simple mapping between the legacy data and the new data", and its overhead "may or may not be acceptable". Where one object's mapping needs others, copy those first, or use another route |
| Every query readers issue can be answered object by object, or by merging both stores with copied and deleted objects left out of the old store's results | Quality | List the queries that scan, join or aggregate. OORP, quoting Keller, finds stepwise migration uncommon where the data is "a tightly coupled and very woven object net". A query that cannot be merged waits for the sweep |
| Every object in the old store can be enumerated, so a sweep can copy what no read or write has moved, within the owner's window | Quality | Measure the copy rate. Without a sweep, rarely read objects never move and the old store never leaves |
| A named migration owner runs the sweep and the removal, against a removal condition stated before the bridge starts, and accepts that once writes land in the new store, going back needs a copy back | Authority | Name them first. OORP: "Once some of the data has been transferred, it can be hard to go back." Where a way back must survive the first write, use another route (see the contraindications) |
| Where the old store's form is published and the move retires it rather than serving it from the new store, its owner authorises retiring it, even when every known reader and writer is inside the change or none is known | Authority | The [requirement change](#requirement-change) record below, complete before the bridge takes writes. Without the decision the published read form is served from the new store, or the move waits; the old store's direct write access cannot be kept. The owner's decision is needed even where an outside reader has moved to the new form, since removing the form is a drop |

**Contraindications and alternatives.** If a way back to the old store must
survive the first write, keep the old store current until a deliberate
switch: [dual write, backfill and switch](entry-dual-write-backfill-and-switch.md)
keeps it authoritative until the write switch and current after it, and
[replicate to the new store and switch](entry-replicate-and-switch-with-a-reverse-stream.md)
keeps a reverse stream. If some reader cannot be routed through the bridge,
dual writing keeps the old store current for it; this move does not. If the
store can stop taking writes for long enough, convert it offline and switch
once, naming that mechanism and a single-event batch under the
existing-system path. If both stores are meant to stay in the target, the
second is a derived view of one authority:
[one authoritative log with derived views](entry-one-authoritative-log-with-derived-views.md).
If what changes is an interface or a format that consumers read, with the data
staying in its store, use [expand, migrate, contract](entry-expand-migrate-contract.md).
If no one will run the sweep and the removal, leave the design as is.

**Near miss.** In the parking service above, the bridge is in place, writes
go to the relational store, and reads of old permits come through the bridge.
It looks ready. But cancelling a permit that no one has read since the bridge
started deletes nothing in the new store, because the permit was never
copied there. The next read finds nothing new and reads the old store, and the
cancelled permit is valid again. The distinguishing fact is that the bridge
cannot tell an object not yet copied from one deleted, which fails the
per-object authority precondition. Write a deletion mark in the new store on every
cancellation, and have the bridge treat the mark as authoritative.

**Forces.** The new store serves from the start, rarely read data moves only
when read or swept, and no write is made twice. The price is a second
lookup on every read of data not yet copied, a per-object mapping that must be
right on first read, deletion marks, conditional copies, a sweep, and no easy
way back once writes land in the new store (OORP L669–L673).

## Application

1. The designer names the data, the old and new stores and the mapping from
   the old form to the new. The migration owner inventories every read and
   write path, and states the removal condition.
2. **Route.** Every read and write path is made to pass through one
   persistence seam, still backed by the old store alone. The data's tests
   and traffic are unchanged.
3. **Bridge.** Behind the seam, reads look in the new store first and fall
   back to the old store, mapping the object and copying it in if the new
   store holds nothing for it. Writes go to the new store, first obtaining
   the whole object through the bridge where it is not yet there. Deletes
   write a mark. Mapped objects are compared with the old store under the
   declared mapping, on a sample, before the bridge takes writes. Where the old store's form was
   published, the owner's recorded decision on the requirement change is made
   before the bridge takes its first write (step 5 says why).
4. **Sweep.** A job enumerates the old store and copies every object the new
   store holds nothing for, with the same conditional copy.
5. **Remove.** When the sweep has finished and no fallback read has occurred
   over a stated period, the owner removes the fallback, then deletes the old
   store under the path's retirement row. Deletion is irreversible, so the
   path's rule for crossing an irreversible boundary applies. Where the old
   store's form was published, the owner's recorded decision on the
   requirement change precedes the first write to the new store, not only the
   deletion: from that write the old store no longer holds current data for a
   direct reader, and a feed from the new store keeps only a read form.

**Transition (conditional field).** Every stage runs against the live
system. Stopping states: before the move; every path routed through the seam,
backed by the old store alone; the bridge in place, with writes landing in
the new store and the sweep running or not; the sweep finished and the
fallback removed; and after deletion. Each is operable, and in each the
record says which store is authoritative for an object. Only the first, the
second and the last are acceptable as final states: any state with the
fallback in place serves reads from two stores, and a stall there is judged
as a kept state with its upkeep, not as progress. The migration owner is the
temporary owner of the bridge, the sweep and the old store. The removal
condition is observable: every object in the old store is in the new store or
marked deleted there, no fallback read has occurred over a stated period, and
every inventoried reader reaches the data through the seam or is fed from the
new store. That condition says when the owner may delete the old store, never
whether a requirement record is owed: deleting a published old-store form
drops it whoever has moved, and the record and decision exist before the
bridge takes writes. Before the first write lands in the new store, recovery is
removing the bridge: the old store is still authoritative for every object,
and the copies are equal to it. After that, going back needs every object
written or marked in the new store copied back into the old store, a state
move of its own under the path's recovery rules. After deletion there is no
way back short of restoring from a copy.

<a id="requirement-change"></a>
**Requirement change (conditional field).** Mandatory where the old store's
form (its schema, location or direct access) is published and the move
retires it rather than serving it from the new store, or ends a guarantee a
feed from the new store cannot give. It is mandatory even when every known
reader and writer is inside the change or none is known, since the promise was
published whoever currently uses it, and even for an outside consumer moved to
the new store's form: removing the published form is a drop even after every
consumer moved. A feed keeps only what it still delivers; it keeps a read
form, not direct write access to the old store, and not a freshness or
support-window promise it cannot meet. Where the old store's form was never
published, record that finding instead and leave the rest empty. Keep the
record with the campaign's requirement record, apart from the decomposition
work.

- **Current promise:** the old store's published schema, location and access,
  including what a reader or writer may count on from it (freshness, write
  access, any support window stated), whether or not a consumer is known.
- **Proposed revision:** the new store's form, with each element of the old
  form not served from the new store named as dropped before the bridge takes
  writes, and again at deletion for any element a feed was serving.
- **Classification:** whether each published element of the old store's form
  is a required user outcome, an external compatibility constraint, an
  incidental choice or a proposed revision (DM C58), and the evidence. Any
  still-published promise needs its contract owner's decision, even if
  labelled incidental; only an evidenced never-published incidental choice, or
  an authorised revision, lets this branch proceed. An owed never-published
  outcome still needs its accounting and its owner's approval for a drop.
- **Affected consumers:** each inventoried reader and writer of the old store
  outside the data's owning component, and any the inventory cannot see; or
  the finding that none is known, which does not retract the promise.
- **Authorising owner:** the party who owns the data's published contract,
  and the recorded decision. The branch stays a proposal until that decision
  exists.
- **Alternatives that keep the promise:** serve the old read form from the
  new store with every guarantee it carried, keep the old store current by
  another route, or leave the data where it is. Register these before the
  revision is chosen.

## Result

**Contracts.** The component's contract for the data is unchanged; the store
behind it is new. A published form of the old store itself is not part of that
contract and is dropped, with the owner's decision, unless the new store serves
it. While the bridge is in place, each object is served from
its authoritative store. After deletion one store holds the data.

**Preserved obligations.** Every reader's and writer's behaviour through the
component, at every stage, with each object's authoritative store known.

| Obligation | Disposition and discharger | Check |
|---|---|---|
| Hold each object authoritatively | Moved object by object from the old store to the new, at the object's first copy, write or delete, by the bridge | Every object is in exactly one authoritative store; deleted objects stay deleted |
| Serve reads of objects not yet copied | Introduced for the bridge, until the fallback is removed | Reads of uncopied, copied and deleted objects, through the bridge |
| Never let a copy overwrite a write | Introduced for the bridge and the sweep | A copy racing a write, in tests; the conditional copy in review |
| Map each object from the old form to the new | Introduced for the bridge | Mapped objects compared with the old store under the declared mapping |
| Copy every object no read or write moved | Introduced for the sweep | Enumeration finds every old object in the new store or marked deleted |
| Serve every reader of the data | Moved behind the bridge where the reader goes through the component; fed in its old form from the new store, with every guarantee that form carried, where the old store's form is published and kept; a published old-store form retired, including to a reader moved to the new form or to none known, is a drop on the requirement record; direct write access to the old store is dropped | The reader inventory, observed access to the old store, and the requirement record for each published element |
| Remove the bridge and the old store | Introduced for the named owner | Both are absent once the removal condition holds |

**Costs and failure modes.** Beyond the forces above: a reader outside the
bridge that silently reads stale data, which for a published old-store form is
a promise dropped without a decision; a deleted object read again from the
old store; a copy that overwrites a write; a mapping error that is written
into the new store at the object's first read and outlives the bridge; and a
long tail that never moves because no sweep was run.

## Check and recovery

Check **preservation**: before the bridge takes writes, compare objects read
through it with the old store under the declared mapping; after, a read
through the bridge returns every accepted write and no deleted object. These
are proposed checks, not results.

Check **improvement**: the move's own claim is that the data is in the new
store alone, served without a fallback. Falsifiers include a deleted object
served again, a write lost to a copy, a read of the old store from outside
the bridge after the first write, fallback reads after the sweep finished,
a bridge still in place with no owner's decision, and a published old-store
form retired on an empty or fully moved inventory with no requirement record. Whether the new store's
form decomposes better is the redesign's check.

**Inverse/recovery.** Before the first write lands in the new store, remove
the bridge; the old store is authoritative for every object. After it, copy
every object written or marked in the new store back into the old store and
route reads to it, a state move of its own. After deletion, the move cannot be
undone short of restoring the old store from a copy. A published old-store
form that was dropped returns only by a new decision of its owner, not by
copying data back.

## Relations

Targets without admitted entries are deliberately named, unlinked alternatives.

| Type | Target | Condition and reason |
|---|---|---|
| `alternative-to` | Baseline: leave as is | The data does not need to move, or no one will run the sweep and the removal |
| `alternative-to` | Convert offline during a write outage and switch once: a movement mechanism and a single-event batch under the existing-system path (not a catalogue entry) | The store can stop taking writes for as long as the conversion takes |
| `alternative-to` | [Dual write, backfill and switch](entry-dual-write-backfill-and-switch.md) | A way back to the old store must survive the first write, or some reader cannot be routed through one bridge and must keep reading the old store |
| `alternative-to` | [Replicate to the new store and switch, keeping a reverse stream](entry-replicate-and-switch-with-a-reverse-stream.md) | The database can replicate from the old store to the new one and back again, so the application writes only one and a way back survives the switch |
| `alternative-to` | [One authoritative log with derived views](entry-one-authoritative-log-with-derived-views.md) | Both stores are to stay in the target, agreeing |
| `alternative-to` | [Expand, migrate, contract](entry-expand-migrate-contract.md) | What changes is an interface or a format version that consumers read, with the data staying in its store |
| `composes-with` | [Branch by abstraction](entry-branch-by-abstraction.md) | The reads and writes pass through one persistence seam inside the code, and the bridge sits behind it |
| `creates-need-for` | Retirement of the old store with an owner and removal evidence: the existing-system path's retirement row (not a catalogue entry) | Every application; the move otherwise stalls with reads served from two stores |
| `inverse-of` | Copy back every object written in the new store, and read from the old store again (unlinked) | Structural only; before the first write lands, removing the bridge is enough |

## Evidence

**Origin.** Adapted from OORP's Make a Bridge to the New Town, by way of the
catalogue-moves register's CM-82. The routing predicate adapts its problem
statement, mechanism and mapping trade-off; the per-object authority,
routed-reader, deletion-mark, conditional-copy and sweep qualifications, the
typed preconditions, the near miss, cases and field structure are our
synthesis. They are not quotations or claims that the cited authors endorsed
this entry. No source code, diagram or long passage is reproduced.

| Claim | Support and limits |
|---|---|
| Migrate data incrementally while old and new run together: reads fall back to the legacy store for data not yet migrated, legacy writes go to the new component, and the bridge and legacy component are removed once all the data has been transferred | OORP, Make a Bridge to the New Town (A; full; Migration, L608–700): the problem, "How do you incrementally migrate data from a legacy system to its replacement while the two systems are running in tandem?" (L616); the data bridge reads the legacy source "if the data have not already been migrated" (L651); writes are redirected "so that the new data stay up-to-date" (L653); "When all the data have been transferred, remove the bridge and the legacy component." (L655). Pattern writing grounded in industrial projects, asserted rather than reported (register §1). Via the catalogue-moves register, CM-82 |
| The mapping is the hard part, going back is hard, and the overhead may not be acceptable | OORP: "A data bridge can be tricky to implement correctly if there is not a simple mapping between the legacy data and the new data." (L669); "Once some of the data has been transferred, it can be hard to go back." (L671); the performance overhead "may or may not be acceptable" (L673). Via the catalogue-moves register, CM-82 (A) |
| Stepwise migration is uncommon where the data is densely linked | OORP quoting Keller, "a tightly coupled and very woven object net" (L679). Keller was not read here. Via the catalogue-moves register, CM-82 (A) |
| Reported uses | OORP cites Brodie & Stonebraker and Keller as known uses (L686, L689), not read here. The seed catalogue read Brodie & Stonebraker only through a secondary review (its EK11.20 disposition), so no use of this move is reported first-hand in anything read |
| A component with many defects is replaced through this bridge | OORP, Fix Problems, Not Symptoms (Setting Direction, L202–224; A), via the catalogue-moves register, CM-84. The routing is the source's. Its replacement is a delivery facet here, so this entry takes only the kept data, as a signal |
| The per-object authority, routed-reader, deletion-mark, conditional-copy and sweep qualifications, the stopping states, the `yes` answer and the requirement branch | New synthesis from OORP's trade-offs, the path's Movement and consistency row, and the pattern of `dual-write-backfill-and-switch`; no measured retrieval or application result |
| Retiring a published old-store form drops it whoever has moved or is known, a feed keeps only the read form it still serves, and the removal condition says only when the owner may delete | New synthesis: the guide's Conditional fields rule and the spec's `dropped` disposition applied to this entry's branch; no source quoted, no efficacy claim |
| This catalogue form improves selection or transfer | Hypothesis only; no application or comparative result for this entry |

The mechanism rests on one reengineering pattern catalogue. Nothing read here
reports an application of it, compares it with dual writing or replication, or
measures its overhead.

**Mining provenance.** Exact material used: the register
`docs/research/catalogue-moves-a.md`, CM-82 and CM-84 (§3.11), §1 and §9, and
the skill's existing-system path (Transition, the Movement and consistency and
Retirement rows). The register read OORP in full from its LaTeX sources. The
quotations are the register's, which it checked against its saved source
text. OORP is CC BY-SA 3.0; its wording is quoted, not adapted. Its other
name, Keep the Data — Toss the Code, is not an alias: it names the
replacement delivery, and a lookup by it would lead a reader who wants to
rewrite code to a data migration.

**Lifecycle/trial rationale.** Active after admission; untested because no
actual application of this entry has been recorded. Known uses of this exact
entry: none. The source's known uses remain source evidence only, and were not
read.

**Admission record.** Author: the commissioned admission session
`moves-transition-k197`, under `catalogue-moves-k32`. Admitter: the same
session, acting under the repository owner's scope grant for the catalogue's
commissioned admission leaves (`catalogue-breadth-k20`).
Independence: **self-admitted** — author and admitter are one session, so
admission supplies no independent support. Rationale: the full entry was read against the entry
form; stripping the source's replacement delivery and its per-entity batch
leaves a live party, the bridge, that no admitted entry holds, since
`dual-write-backfill-and-switch` names one authoritative store per stage and
writes a second copy; the `yes` answer follows because the move exists to
move persisted state; the `transition` field was checked for every stopping
state, the authoritative store per object, the temporary owner, an observable
removal condition and recovery before and after the first write; the
`requirement` field is scoped as in the dual-write entry. The cancelled-permit
near miss tests per-object authority (well-formedness), distinct from the
contrast's mapping time (quality). The evidence register holds the record.

**Revision record.** Substantive revision 1, the first admitted text.
Consumers identify this text by its enclosing VCS commit or export digest.
Substantive revision 2 is material: the requirement field is keyed on whether
the old store's form was published, not on the inventory of outside readers
and writers, and holds even when every known reader and writer is inside the
change or none is known. The exemption stands only for a form never published
or one a feed still delivers, per element. The Classification states that a
still-published promise needs its contract owner's decision whatever its label.
The introduction, the conditions scope, the authority precondition,
Application step 5, the Transition's removal condition, the contracts, the
obligation row, costs, falsifiers and recovery agree. Route, question
revision, aliases and relations are unchanged, and no source support changes.

**Agent premise.** The human-era premise is that the bridge is tricky
transitional code, correct only with a simple mapping, and that its overhead
and the difficulty of going back make it a hard choice (OORP L669–L673).
Hypothesis: cheap production lowers the price of the bridge, the mapping and
the sweep, while the conditions that make it correct (every reader routed,
deletion marks, copies that never overwrite a write) are reasoning about
concurrency and coverage, not typing, and the sweep's calendar time is set by
throughput. Hypothesis: agents lose context between sessions, so the reader
inventory, the mapping and the removal condition must be written down. The
existing-system survey found no evaluated agent-driven migration of persistent
data (ES §15, as the dual-write entry records).

## Examples

**Invented positive case.** In the parking service above, every permit read
and write already goes through the permits service's repository, and the
document store was never published to any other team: it is a private detail,
so the requirement record holds only that finding. The team
adds the relational store behind it. Reads look there first and fall back to
the document store, mapping the permit and inserting it only if the
relational store holds nothing for it. Renewals write the relational store;
cancellations write a mark. A sweep copies the rest over three weeks, at a
rate the document store's other users can bear. A month with no fallback read
passes, the fallback is removed, and the document store is deleted. Test that
a cancellation of an uncopied permit stays cancelled before the bridge takes
writes.

**Invented contrast.** An invented insurer keeps each policy as a chain of
amendment rows in its old store and wants policies as whole documents in a
new one. Every path goes through one policy service, and deletions are rare
and marked. But building one old policy's document means replaying its chain,
which takes seconds for policies decades old, and the claims desk reads
policies interactively. Unlike the near miss's deletion, this fails the
mapping-time condition: the first read of an old policy would exceed the
desk's budget. Build the documents ahead of the switch, with
[dual write, backfill and switch](entry-dual-write-backfill-and-switch.md),
or sweep the oldest policies before any reader reaches them.
