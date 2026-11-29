---
id: dual-write-backfill-and-switch
substantive-revision: 2
title: Move a store by dual write, backfill and switch (online migration)
kind: enabling
entanglements: [transition-obstacle]
origin: adapted
lifecycle: active
trial: untested
admission: self-admitted
aliases: [online migration, dual write and backfill, double writes during migration]
conditional: [transition, requirement]
---

# Move a store by dual write, backfill and switch

Adapted from row S17 of the existing-system survey (ES:
`docs/research/existing-system-recomposition-a.md` §5.3 in the Grove
repository), which the synthesis carries as row EK11.16. The cases below are
invented; they are neither executions nor results. Selection comes first: read
the route, its preconditions and the near miss before the application. The
[guide](guide.md) owns the vocabulary, questions and counter-move rules this
entry answers to. The skill's existing-system path owns the movement and
consistency record, mixed versions, recovery and the retirement record this
entry relies on, and the dual-write reconciliation instrument and its limits.

The move carries data from an old store to a new one while the system keeps
taking writes. The application writes every change to both stores, a backfill
copies the data written before that began, reads switch to the new store once
it is shown complete and equal, then writes switch, and finally the old store
is deleted. At each stage one store is the authoritative one. Writing both
stores is not atomic: a write can reach one and miss the other, and two
writers can reach the two stores in different orders. So the second store is
a copy, never a second authority. Reconciliation repairs it while nothing
reads it, and once readers are served from it a write it misses must not be
accepted. Dual writing is not a default (the path's Movement and consistency
row). Stripe moved
hundreds of millions of records this way without downtime (Xu 2017, via ES
§4.2).

## Selection

**Entanglement.** An invented library consortium keeps each member's loans
as a list inside the member record, in one relational table. The target gives
loans their own store, keyed by loan, so that the lending and fines services
can own them apart from membership. The system takes loans and returns all
day, the member table holds years of history, and a stop in writes long
enough to convert it all is not acceptable. The data has to move while it is
still being written.

### Route: transition-obstacle

**Choose when:** Reaching the target moves persisted data from an old store
to a new one, of the same or a different kind, while the system keeps
accepting writes to it; every write path to that data can be found and
changed to write the new store too; every object can be enumerated for a
backfill and a re-scan; and one store is named authoritative at every stage,
with reconciliation between them. Check [the preconditions](#conditions),
especially the write-path inventory and the authoritative store per stage.

**Predicate origin:** adapted. **Evidence:** [Evidence](#evidence), mechanism;
the predicate adapts S17's preconditions (all write paths interceptable, an
offline backfill, comparison tooling), and the authoritative-store
qualification is the path's Movement and consistency row applied to this
mechanism, our synthesis.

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
during and after; only the store behind it changes. The dual-write path and
the backfill are migration machinery removed at the end, and the stopping
states are judged under the existing-system path. How the data is divided
among the target's stores, if the target splits it, is the effect of the
redesign's own mechanism and is assessed with it. A second store kept in the
target and fed by the application's writes is not an acceptable final state
of this move but a permanent dual write, which
[one authoritative log with derived views](entry-one-authoritative-log-with-derived-views.md)
exists to remove.

<a id="conditions"></a>
### Conditions and route scope

The route above is this entry's only tag; every condition applies to it,
except the last, which applies wherever the old store's form is published,
whoever reads or writes it today.

**Signals:**

- `transition-obstacle`: the target puts data in a different store, table,
  engine or shape, and the system cannot stop taking writes for long enough
  to convert it offline.
- `transition-obstacle`: a store migration was planned as one conversion, and
  its estimate at the measured copy rate exceeds any acceptable write outage.
- `transition-obstacle`: an earlier migration left two stores both written,
  with no record of which one is authoritative.

| Precondition | Type | Evidence needed; enabling work if absent |
|---|---|---|
| Every write path to the data is inventoried and can be changed to write the new store as well: application code, batch jobs, administrative tools, database triggers and other teams' writers | Well-formedness | Route the writes through one persistence seam inside the code first ([branch by abstraction](entry-branch-by-abstraction.md)). Stripe's refactoring of "all code paths where we mutate subscriptions", which it did after its read switch and before its write switch, was "arguably the most challenging part" (Xu 2017, via ES §4.2). A writer that is not found leaves the new store silently behind |
| At every stage one store is named authoritative, and the record says which store's failed write fails the request and how a missed or out-of-order write to the other is found and repaired; from the read switch on, a write the store serving reads did not take is not accepted; and the write switch is one change that every writer follows, at the persistence seam or a single setting | Preservation | Write the path's Movement and consistency record for each stage before the dual write starts: authoritative writer, checkpoint, ordering, retry and duplicate handling, reconciliation and crash repair. S17 names "consistency compromised under dual writes" among its failures. The read-switch and single-flip conditions are our synthesis from the one-authority rule; a writer outside the seam blocks the write switch |
| Every object can be enumerated, so the backfill can copy what was written before the dual write began and a re-scan can find what it missed; the copy finishes within the owner's window at the measured rate | Quality | Measure the copy rate first. At one object a second, Stripe's example of one hundred million objects would take "over three years" in sequence (Xu 2017, via ES §4.2); Discord's rewritten migrator cut a three-month estimate to nine days (Ingram 2023, via ES §4.2). A quality unknown here makes the move a bounded probe, not a rejection |
| The preservation claim between the stores is declared before the read switch: the equivalence relation, the comparison that checks it, and the semantic differences between the two stores that the comparison is looking for | Preservation | Declare it under the path's preservation claim, with the two stores' formats and supported reader/writer pairs under its State and mixed versions row. Slack built "a parallel double-read diffing system" before trusting the new store (Ganguli et al. 2020); Discord's double reads caught one semantic difference, and a second, from tombstones, surfaced about six months after the old store was gone (Vishnevskiy 2017); both via ES §4.2 |
| Every reader of the old store is inventoried, and each is moved to the new store or fed from it before the old store is deleted | Preservation | Inventory readers under the path's discovery rule, including reports, exports and other teams' direct queries, and observe the old store's access over a stated period. Inside the component's own code, Stripe made the old field raise an error before deleting it (Xu 2017, via ES §4.2); using that to find a code path the inventory missed is our reading. Making reads fail for readers outside the change is a planned outage that retires their form: [deprecate with enforcement](entry-deprecate-with-enforcement.md), with the requirement record below, not this step. A reader moved to the new store's form no longer uses the old form, but deleting the old store still retires a published form, and that needs the requirement record whoever has moved |
| A named migration owner runs the read switch, the write switch and the deletion, against a removal condition stated before the dual write starts | Authority | Name them before the first dual write. The long tail sticks: Discord's migration stood "at 99.9999% complete" (Ingram 2023, via ES §4.2) |
| Where the old store's form (its schema, location or access, to read or to write) is published and the move stops offering any element of it rather than serving that element from the new store, its owner authorises retiring it | Authority | Name the owner of the data's published contract, and for each element whether it is part of a published interface, from the interface's own statement rather than from the reader inventory. Where any element is published, the owner decides and the [requirement change](#requirement-change) record is completed first, even when every reader and writer is inside the change or none outside is known. Without the decision the old form stays served, from the new store, to whoever it was published to |

**Contraindications and alternatives.** If the store can stop taking writes
for long enough to convert it, convert it offline and switch once, naming
that mechanism and a single-event batch under the existing-system path; there
is no dual write to keep consistent. If the database can replicate from the
old store to the new one and back again, so that the application writes only
one of them and a way back survives the switch,
[replicate to the new store and switch](entry-replicate-and-switch-with-a-reverse-stream.md);
Figma chose replication to avoid "complex solutions like double-writes"
(Liang 2023, via ES §4.2), and ES records the two families as a disagreement
(§13). If both stores are meant to stay, agreeing, in the target, the second
is a derived view of one authority:
[one authoritative log with derived views](entry-one-authoritative-log-with-derived-views.md).
If what changes is an interface or a format version that consumers read,
with the data staying in its store, use
[expand, migrate, contract](entry-expand-migrate-contract.md). If old and new
applications must each accept writes to the same data at once, this move does
not apply: its second store is a copy of one authority. ES records "update
consistency across heterogeneous stores" as an "open research challenge"
(S21), about gateways between legacy and target stores; reading it as stores
that two applications both write is our gloss. Give the data one writer
first; [single writer](entry-single-writer.md) is one such move, under
`split-invariant`. If no one will own the deletion, leave the design as is.

**Near miss.** In the library system above, the team adds dual writes to the
lending service, backfills the loans store and compares reads for a month
with no mismatch. It looks ready to switch. But the members table has a
database trigger that closes a member's open loans when the membership
lapses, and it writes the old table only. After the read switch, lapsed
members still show open loans in the new store. The distinguishing fact is a
write path outside the inventory, which fails the write-path precondition;
the month of clean reads saw only members who had not lapsed. Move the
trigger's rule into the lending service, or make it write through the same
seam, before the dual write starts.

**Forces.** The system never stops taking writes, each stage can be verified
before the next, and Stripe "never attempted to change more than a few
hundred lines of code at one time" (Xu 2017, via ES §4.2). The price is
refactoring every write path, a backfill whose calendar time is set by
throughput, a comparison harness, and months or years of two stores: Slack
reported 99% of traffic moved "exactly three years" in (Ganguli et al. 2020,
via ES §4.2). Store semantics differ and surface late (ES S17).

## Application

1. The designer names the data, the old and new stores and the target
   division. The migration owner inventories every write path and every
   reader, and states the removal condition.
2. **Dual write.** Every write path writes the old store, which stays
   authoritative, and then the new one. A failure or omission on the new
   store is recorded for reconciliation, as the stage's record says.
3. **Backfill.** A job copies the data written before step 2, from a snapshot
   or in batches, then re-scans to confirm that nothing was missed (Xu 2017,
   via ES §4.2). Reconciliation compares the stores and repairs the new one.
4. **Read switch.** Before switching, reads go to both stores with the old
   result returned and differences recorded (see Relations). When the
   comparison is clean over the declared window and reconciliation shows the
   new store current, reads come from the new store. From here a write that
   the new store does not take fails, or is held until it does, since
   readers now see it; the old store stays authoritative. Reads switch
   before writes (Calçado 2014; Cartwright et al. 2024; via ES §3.3).
5. **Write switch.** In one change at the persistence seam or one setting,
   the new store becomes authoritative. Writes go to it first and then to
   the old store, the "reversed dual write" of S17, so the old store stays
   current while a reader or a fallback still needs it. Where the old
   store's direct write form is published, this switch ends that offer, so the
   owner's recorded decision on the requirement change comes first.
6. **Delete.** Inside the component's code, reads of the old store are made
   to fail loudly. Readers outside the change are found by the inventory and
   by observing access, and are moved or fed, never broken to find them.
   When the removal condition holds, the owner stops the reversed dual write
   and deletes the old store under the path's retirement row. Deletion is
   irreversible, so the path's rule for crossing an irreversible boundary
   applies. Where the old store's form is published, stopping the reversed
   dual write or deleting the store retires it, whoever has moved or if none
   is known, so the owner's recorded decision on the requirement change record
   comes first. The removal condition says when the owner may delete, never
   whether a record is owed.

Where the new store belongs to a new side behind an edge router
([intercept at the edge](entry-intercept-at-the-edge.md)), the router's
switch of a route's reads and then of its writes are this move's read and
write switches, and the dual write is made by whichever side takes the
route's writes.

**Transition (conditional field).** Every stage runs against the live
system. Stopping states: before the move; dual writing, old store
authoritative, with the backfill running or done; reads from the new store,
writes still authoritative on the old; writes authoritative on the new store
with the reversed dual write keeping the old one current; and after deletion.
Each is operable, and in each the record names the authoritative store and,
from the read switch on, the rule that no write is accepted which the store
serving reads did not take. Only the first and the last are acceptable as
final states: any state between them keeps two stores written by the
application, which is the permanent dual write that this entry's boundary
effect excludes, and a stall there is judged as a kept state with its upkeep,
not as progress. The migration owner is the
temporary owner of the dual-write path, the backfill and the old store. The
removal condition is observable: the re-scan finds no missing object, the
comparison has been clean over the declared window, no read of the old store
has occurred over a stated period, and every inventoried reader is moved or
fed from the new store. That condition says when the owner may stop the
reversed dual write and delete the old store, never whether a requirement
record is owed: where the old store's form is published, the first stage that
stops offering an element of it (the write switch, where the old store stops
being authoritative for a published write access; the end of the reversed dual
write, where it stops being current for a published read; or deletion) drops
that element whoever has moved, and the owner's recorded decision comes before
that stage. Before the write switch, recovery is switching reads
back, since the old store was authoritative throughout. After it, recovery
depends on the reversed dual write having kept the old store current, and
follows the path's recovery rules for the version pair. Deletion crosses an
irreversible boundary under the path's rule; after it there is none short of
restoring from a copy, and writes since then are not in it.

<a id="requirement-change"></a>
**Requirement change (conditional field).** Mandatory where the old store's
form (its schema, location or access, to read or to write) is published and
the move stops offering any element of it rather than serving that element
from the new store. It is mandatory even when every reader and writer of the
old store is inside the change, none outside it is known, or every outside
consumer has moved to the new store's form, since the promise was published
whoever currently uses it: removing the published form is a drop even after
every consumer moved. Where the form was never published, judged from the
interface's own statement and not from the reader inventory, record that
finding instead and leave the rest empty. An element that a feed from the new
store keeps offering is exempt only for what the feed still delivers. Keep the
record with the campaign's requirement record, apart from the decomposition
work.

- **Current promise:** the old store's published schema, location and access,
  to read and to write, and what each guarantees, with any support window
  stated for them, whether or not a consumer is known to use them.
- **Proposed revision:** the new store's form, with each element of the old
  form that no feed from the new store delivers named as dropped, at the first
  stage that stops offering it: the write switch, the end of the reversed dual
  write, or deletion.
- **Classification:** whether direct access to the old store is a required
  user outcome, an external compatibility constraint, an incidental choice or
  a proposed revision (DM C58), and the evidence. Any still-published form of
  the old store needs its contract owner's decision, even if labelled
  incidental; only an evidenced never-published incidental choice, or an
  authorised revision, lets this branch proceed. An owed never-published
  outcome still needs its accounting and its owner's approval for a drop.
- **Affected consumers:** each inventoried outside reader and writer, and any
  the inventory cannot see, and whether each can use the new store's form or a
  feed; or the finding that none is known, which does not retract the promise.
- **Authorising owner:** the party who owns the data's published contract,
  and the recorded decision. The branch stays a proposal until that decision
  exists, and the decision comes before the first stage that stops offering a
  published element.
- **Alternatives that keep the promise:** serve each published element of the
  old form from the new store, a feed keeping only what it delivers, or leave
  the data where it is. Register these as alternatives before the revision is
  chosen.

## Result

**Contracts.** The component's contract for the data is unchanged; the store
behind it is new. Where the old store's form was published, each element no
longer offered (the direct write form at the write switch, a direct read at
the end of the reversed dual write, the form at deletion) is named as dropped
in the requirement record, with its owner's decision. After deletion one store holds the data, and it is
authoritative.

**Preserved obligations.** Every reader's and writer's behaviour through the
component, at every stage, with the authoritative store named.

| Obligation | Disposition and discharger | Check |
|---|---|---|
| Hold the data authoritatively | Moved from the old store to the new at the write switch, in one change, by the migration owner | The stage record names one authoritative store at every point |
| Accept no write the store serving reads did not take | Introduced for every write path from the read switch until deletion | Reconciliation shows no write missing from the store serving reads |
| Write every change to the second store | Introduced for every write path while both stores exist, as a repaired copy, never as an atomic pair | Reconciliation over the declared window; the re-scan |
| Copy the data written before the dual write | Introduced for the backfill job | The re-scan finds no missing object |
| Show the new store equal to the old before reads switch | Introduced for the migration owner, under the declared relation | The double-read comparison, clean over the window |
| Serve every reader of the old store | Moved to the new store where the reader is inside the change. Where the old form is published, each element a feed from the new store still delivers is offered unchanged, not a drop; each element it does not deliver, and the form itself where it is retired, including after every reader moved to the new form or where none is known, is dropped on the owner's recorded authorisation, with no preservation credit. Where the form was never published, nothing is dropped and the record says so | The reader inventory, observed access, loud failure of the component's own old-store reads before deletion, and the requirement record where an element was dropped |
| Delete the old store and the dual-write path | Introduced for the named owner | Both are absent once the removal condition holds |

**Costs and failure modes.** Beyond the forces above: two stores to operate
and pay for; a comparison that misses the semantic differences it was not
looking for; a long tail of objects that will not move; and a write path
found only after the switch. Reconciliation sees agreement at the checkpoints
it samples, not missing mutations or divergence between them (the path's
instrument table). Retiring a published old form drops it, even where every
reader has moved or none is known.

## Check and recovery

Check **preservation**: before the read switch, compare reads from both stores
under the declared relation, and reconcile the stores; after each switch, the
component's own tests and traffic are unchanged. These are proposed checks,
not results.

Check **improvement**: the move's own claim is that the data is in the new
store alone, with one authoritative writer and no application code writing
two stores. Falsifiers include an object missing from the new store after the
re-scan, a read of the old store after its removal condition held, a stage
with no named authoritative store, and a dual-write path still running with
no owner's decision, and a published old form retired, or a published element
no longer offered, with no requirement record because every reader had moved
or none was known. Whether the new store's division decomposes better is
the redesign's check.

**Inverse/recovery.** Before the write switch, switch reads back and stop the
dual write; the old store is unchanged and authoritative. After it, and before
deletion, switch writes back to the old store, which the reversed dual write
kept current; data written in a gap in that write is repaired by
reconciliation. Switching writes back re-offers a published direct write form
the write switch ended, so it is within the requirement record's decision only
where that decision says so; otherwise it needs a new decision. After deletion, the move cannot be undone short of restoring
the old store from a copy. A published form or element that was dropped
returns only by a new decision of its owner.

## Relations

Targets without admitted entries are deliberately named, unlinked alternatives.

| Type | Target | Condition and reason |
|---|---|---|
| `alternative-to` | Baseline: leave as is | The data does not need to move, or no one will own the deletion |
| `alternative-to` | Convert offline during a write outage and switch once: a movement mechanism and a single-event batch under the existing-system path (not a catalogue entry) | The store can stop taking writes for as long as the conversion takes |
| `alternative-to` | [Replicate to the new store and switch, keeping a reverse stream](entry-replicate-and-switch-with-a-reverse-stream.md) | The database can replicate from the old store to the new one and back again, so the application writes only one and a way back survives the switch |
| `alternative-to` | [One authoritative log with derived views](entry-one-authoritative-log-with-derived-views.md) | Both stores are to stay in the target, agreeing; a kept dual write is that entry's entanglement |
| `alternative-to` | [Expand, migrate, contract](entry-expand-migrate-contract.md) | What changes is an interface or a format version that consumers read, with the data staying in its store |
| `composes-with` | [Branch by abstraction](entry-branch-by-abstraction.md) | The reads and writes pass through one persistence seam inside the code; the dual write and both switches sit behind it |
| `composes-with` | [Run the old implementation as the oracle](entry-run-the-old-implementation-as-the-oracle.md) | Before the read switch, each read goes to both stores and the old result is returned; reads only, under that entry's effect-isolation condition |
| `composes-with` | [Deprecate with enforcement](entry-deprecate-with-enforcement.md) | Readers outside the change must be found or moved by planned outages; the retired form is then recorded on the requirement branch |
| `creates-need-for` | Reconciliation between the stores: the existing-system path's dual-write reconciliation instrument (not a catalogue entry) | Every application; dual writing is not atomic |
| `creates-need-for` | Retirement of the old store with an owner and removal evidence: the existing-system path's retirement row (not a catalogue entry) | Every application; the move otherwise stalls with two stores written |
| `inverse-of` | Switch reads and writes back to the old store (unlinked) | Structural only, before deletion; it relies on the old store having been kept current |

## Evidence

**Origin.** Adapted from ES's S17 transition strategy. The routing predicate
adapts its preconditions; its qualifications, the typed preconditions, the
near miss, cases and field structure are our synthesis. They are not
quotations or claims that the cited authors endorsed this entry. No source
code, diagram or long passage is reproduced.

| Claim | Support and limits |
|---|---|
| Dual write, backfill from snapshots with a re-scan, read switch verified in production, write switch, an erroring old field, then deletion; small steps throughout | ES §4.2 and S17: Xu 2017 (R), Stripe's subscriptions move; Slack, Discord and Uber report the same shape (Ganguli et al. 2020; Vishnevskiy 2017 and Ingram 2023, both Discord; Schmidt 2015; R). First-hand reports of completed moves by four organisations, not comparisons |
| Refactoring every write path is the hardest part | ES §4.2: Xu 2017 (R), one organisation's report, of the refactor it made between its read and write switches |
| Calendar time is bounded by copy throughput, and faster tooling changes the plan | ES §4.2 and §4.5: Xu 2017; Ingram 2023 (R); ES's transition-term table (inference) |
| Validating equality is part of the move; double reads catch some semantic differences and miss others | ES §4.2 and §6.6: Ganguli et al. 2020; Matsunobu 2017; Liang 2023; Vishnevskiy 2017 (R). Discord's tombstone failure surfaced after retirement |
| The long tail sticks near completion, and store moves take years | ES §4.2: Ingram 2023; Ganguli et al. 2020; Izrailevsky et al. 2016 (R); Ambler & Sadalage 2006 (A) |
| Consistency is compromised under dual writes; replication was chosen to avoid them | ES S17 and §4.2: Liang 2023 (R); ES §13 records the disagreement between the two families |
| Writes cannot be validated by comparing outputs | ES §6.3: Toth 2016; Nielsen & Johnsen 2018 (R); cited for the reads-only comparison before the read switch |
| Reads switch before writes | ES §3.3: Calçado 2014; Cartwright et al. 2024 (R) |
| **Recorded, not adopted:** settling the target's units before moving their data, as a contraindication on order | The catalogue-smells register's CS-70 proposes it for this entry and the other store moves, from the service-based anti-pattern repository's Data-Driven Migration (Bogner et al. 2019; A by that register, a review of 14 articles). The repository names as the smell a migration from a monolith to services that tries to move each service's functionality and its data together, and as its remedy moving the data once the services' granularity has settled. **Read against the route.** Where such a migration moves persisted data to a new store while writes continue, the route's first clause can hold, and no clause of the route reads the order of a data move against a change to the units that use it. The Entanglement already names the services that will own the data, and the near miss's remedy moves a trigger's rule into the lending service, or through the seam, before the dual write starts, for the failure that it names, a write path outside the inventory. That remedy is consistent with the repository's order in its one case, and no more: it moves one rule, not the division of the units. The nearest field is Application step 1, in which the designer names the target division before the move starts. The remedy is consistent with that step, and no more: the step asks that the division be named, not that it have stopped changing. The entry already puts two other moves first: the write-path precondition's cell routes the writes through one persistence seam, for the failure that a writer not found leaves the new store behind, and a contraindication gives the data one writer, since this move's second store is a copy of one authority. The repository states no invariant or failure for its order, and the record gives no case. Orderings between moves are otherwise the existing-system path's, which honours forced dependencies, each with its invariant or failure, and marks the rest convenient and revisable. A contraindication is a new field, so the order is not adopted. [Intercept at the edge](entry-intercept-at-the-edge.md) reports, for interception at an event stream, a copy, then reads, then writes, and the logic last; whether that order and the repository's disagree turns on whether they describe one kind of migration, which the record does not show. The other store moves are not edited, since the register names this entry first. No field is credited. Via the catalogue-smells register, CS-70. The evidence register's disposition for CS-70 has the quotations |
| The authoritative-store, read-switch, single-flip, write-path and reader-inventory qualifications, the edge-router reading of the switches, the `yes` answer and the requirement branch | New synthesis from those sources, the path's Movement and consistency row and the sibling entries' patterns; no measured retrieval or application result |
| Stopping the old store's published form, by the write switch, the end of the reversed dual write or deletion, drops it whoever has moved or if none is known, and the removal condition says only when the owner may delete | New synthesis: the guide's Conditional fields rule and the spec's `dropped` disposition applied to this entry's stopping states; no source quoted, no efficacy claim |
| This catalogue form improves selection or transfer | Hypothesis only; no application or comparative result for this entry |

ES found no evaluated AI-driven migration of persistent data (§15).

**Mining provenance.** Exact material used: the repository survey
`docs/research/existing-system-recomposition-a.md`, §3.3, §4.2, §4.5 (the
transition-term table), §4 (agent lens), §5.3 rows S17 and S21, §6.3, §6.6,
§10, §13 and §15, and the synthesis `docs/research/decomposition-synthesis-a.md`
§8.2 row EK11.16. The classification categories are DM C58's, as the admitted
requirement entries state them. Access here is survey-mediated, not a fresh
primary-source read. No primary text is quoted beyond the survey's short
quotations, and no permission to reproduce primary prose, code or figures is
inferred from survey access.

A later catalogue-smells merge used the register
`docs/research/catalogue-smells-a.md`, CS-70, with its §1, §8.1 and §8.2. Its
access to the service-based anti-pattern repository was its 36 entry files;
the paper was not read. Register §1 lists the repository's own wording as
adaptable (MIT) for this candidate; the row that the merge added paraphrases
it, and nothing is quoted in it.

**Lifecycle/trial rationale.** Active after seed admission; untested because
no actual application of this entry has been recorded. Known uses of this
exact entry: none. The source-reported migrations remain source evidence
only.

**Admission record.** Revision 1's author was the commissioned seed session
`seed-state-moves-k184`, which admitted it under the repository owner's scope
grant for the seed catalogue (`strategy-catalogue-k29`). Revision 2's author
and admitter is `publication-scoping-compat-forms-k547`, under the repository
owner's commission for the catalogue's maintenance leaves
(`catalogue-breadth-k20`). Independence: **self-admitted** — each revision's
author and admitter are one session, so admission supplies no independent
support. Rationale: the full entry was read
against the entry form; the `yes` answer follows because the move exists to
move persisted state. The entry prescribes no replacement: the new store is
the redesign's choice, and the entry moves the data to it. The
`transition` field was checked for every stopping state, the authoritative
store in each, the temporary owner, an observable removal condition and
recovery before and after each switch. The `requirement` field is scoped to
the branch that stops offering a published form of the old store, triggered by
publication and not by the consumer inventory. The trigger near miss tests the write-path inventory
(well-formedness), distinct from the contrast's copy-rate condition
(quality). The evidence register holds the record.

**Revision record.** Substantive revision 1, the first admitted text.
Consumers identify this text by its enclosing VCS commit or export digest. An
editorial change by `smells-transition-k334` recorded the proposal that the
catalogue-smells register's CS-70 makes for this entry, settling the target's
units before moving their data as a contraindication on order, as not
adopted, with no field credited: no clause of the route reads that order,
the source states no failure that it prevents, and the record gives no case. No alias,
signal, precondition, contraindication or relation was added. No claim
changed. Substantive revision 2 is material: the `requirement` field is keyed
on publication of the old store's form and not on consumers outside the
change, so it holds even when every reader and writer is inside the change,
none outside is known, or every outside consumer has moved; a feed exempts
only what it still delivers. The Conditions scope sentence, the Authority row,
the reader-inventory row, Application step 6, the Transition's end condition,
the Classification (any still-published form needs its owner's decision
whatever its label), the obligation row, costs, falsifiers, recovery and
positive case agree. Route, question revision, aliases and relations are
unchanged, and no source support changes.

**Agent premise.** The human-era premise is that the dual-write layer, the
backfill job and the comparison harness are expensive transitional code that
makes a single conversion look cheaper (ES §4, agent lens). Documented
evidence: faster tooling changed Discord's plan from three months to nine
days (Ingram 2023, R; ES S17). Hypothesis: cheap production lowers the price
of the dual-write path and the harness, while data volume, copy throughput
and the comparison window stay calendar time (ES S17; §4.5, the
transition-term table). Hypothesis: agents lose context between sessions, so
the stage record, the write-path and reader inventories and the removal
condition must be written down (ES §4, agent lens; §10). ES found no evaluated
agent-driven data migration (§15).

## Examples

**Invented positive case.** In the library system above, every loan write
already goes through the lending service's repository. The team adds the loans
store behind it, dual-writes with the member table authoritative, backfills
from a nightly snapshot and re-scans. For three weeks every read goes to both
stores and differences are logged; one difference, fines stored as whole pence
in one store and decimals in the other, is fixed before the read switch.
Writes then switch, with the member table kept current. The lending service's
own reads of the member table's loan column raise an error for a month, which
finds one forgotten export job. The consortium's annual report, found in the
table's access log, is fed a view of the loans store in its old shape, and the
column is dropped. The owner's interface statement offers only that
report-facing shape, which the feed still delivers, so nothing published is
dropped and the record says so. Had the statement offered the column itself to
other consumers, dropping it with the table, even after every reader had moved
or when none was known, would have needed the owner's recorded decision
first. Test that the trigger inventory is complete before the first dual
write.

**Invented contrast.** An invented tide-gauge network keeps forty years of
readings, billions of rows, in one table, and wants them in a time-series
store. The write paths are few and all found, and the stores compare well on
a sample. But at the measured copy rate the backfill would take about two
years, longer than the owner will run two stores. Unlike the near miss's
missing writer, this fails the copy-rate condition: speed the copy first, or
reconsider the target. Leaving older readings behind would drop data that
readers rely on, which is a requirement change, not a shortcut.
