---
id: replicate-and-switch-with-a-reverse-stream
substantive-revision: 2
title: Replicate to the new store and switch, keeping a reverse stream
kind: enabling
entanglements: [transition-obstacle]
origin: adapted
lifecycle: active
trial: untested
admission: self-admitted
aliases: [replication-based migration, logical before physical, reverse replication, bidirectional replication for rollback]
conditional: [transition, requirement]
---

# Replicate to the new store and switch, keeping a reverse stream

Adapted from row S18 of the existing-system survey (ES:
`docs/research/existing-system-recomposition-a.md` §5.3 in the Grove
repository), which the synthesis carries as row EK11.17. The cases below are
invented; they are neither executions nor results. Selection comes first: read
the route, its preconditions and the near miss before the application. The
[guide](guide.md) owns the vocabulary, questions and counter-move rules this
entry answers to. The skill's existing-system path owns the movement and
consistency record, mixed versions, cutover, recovery and the retirement
record this entry relies on.

The move carries data from an old store to a new one by the database's own
replication, so the application writes only one store at a time. The new store
follows the old one as a replica; reads can be compared against it; at the
switch, once it holds every write the old one accepted, it becomes the writer;
and a reverse stream then keeps the old store current, so that switching back
remains possible after the cutover. Where the move splits one store into
several, the split is first expressed on the one store, where undoing it is a
configuration change, and only then made physical. Figma partitioned and then
sharded its databases this way, to avoid "complex solutions like
double-writes" (Liang 2023; Steele 2024; via ES §4.2).

## Selection

**Entanglement.** An invented seed bank's catalogue keeps accessions,
germination tests and loans to growers in one database, which is at its size
limit. The target puts germination tests in a database of their own. The
catalogue takes writes all day, several services read and write it, and the
team wants a way back after the split, since a fault found a week later
would otherwise mean restoring from backups and losing the week's writes.

### Route: transition-obstacle

**Choose when:** Reaching the target moves persisted data from an old store
to a new one, or splits one store into several, while the system keeps
accepting writes; the database can replicate from the old store to the new
one, and back again, between the versions and engines involved; and one
routing point decides which store the application reads and writes, and can
switch it by configuration. Check [the preconditions](#conditions),
especially the reverse stream with the actual clients and the switch point.

**Predicate origin:** adapted. **Evidence:** [Evidence](#evidence), mechanism;
the predicate adapts S18's preconditions (database-level replication; a proxy
or routing layer), and the reverse-stream qualification is synthesis from
S18's failure mode and ES §4.3.

**Routing answer:** yes.
**Question revision:** 1.
**Routing rationale:** the `transition-obstacle` question asks whether
externally held state or consumers must move to reach the target. This move
exists to move persisted state, so the fact holds whenever it applies. A
change with the data left in its store has nothing for it to do; that is the
`no` branch, served by the seam entries with the store unmoved. Consumers
that reach the data through the component are not asked to move; a client
connected directly to the old store is a consumer outside the change, and it
must be reconnected through the routing point, which is also the `yes` fact.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

**Boundary effect:** parameter-dependent; the trigger is whether the routing
point stays in the target. The component that owns the data owns it before,
during and after, and the application writes one store at every stage. The
replica, the reverse stream and any logical partitioning are migration
machinery, and the stopping states are judged under the existing-system path.
How the data is divided among the target's stores is the effect of the
redesign's own mechanism and is assessed with it. If the routing point is
removed after retirement, so that the application connects to its store as it
did before, no responsibility has changed owner. If it stays, it holds the
choice of store for each read and write, which the application's connection
held before, as a unit apart from the application, and the current-unit
regroup is owed (see Relations), as it is for a kept seam in
`branch-by-abstraction` and `intercept-at-the-edge`. An undecided trigger
reserves the regroup.

<a id="conditions"></a>
### Conditions and route scope

The route above is this entry's only tag; every condition applies to it,
except the last, which applies only where the old store's direct form (its
schema, location or access, for reading or writing) was published, whoever
uses it today.

**Signals:**

- `transition-obstacle`: a store must be split, upgraded or moved to another
  engine while it takes writes, and the database offers replication between
  the old and new stores.
- `transition-obstacle`: a store move needs a way back after the cutover,
  not only before it.
- `transition-obstacle`: a dual write was planned, and its write paths are too
  many or too scattered to change safely.

| Precondition | Type | Evidence needed; enabling work if absent |
|---|---|---|
| The database replicates from the old store to the new one, and the new one can be read while it follows | Well-formedness | Name the replication mechanism and test it on the actual versions and engines. Where none exists between them, use [dual write, backfill and switch](entry-dual-write-backfill-and-switch.md) instead |
| One routing point decides which store each read and write goes to: a database proxy, or routing in one data-access layer inside the code; it switches by configuration, and every client goes through it | Well-formedness | Put the routing in place first. A data-access layer inside the code is [branch by abstraction](entry-branch-by-abstraction.md)'s seam. A client that connects to the old store directly is not switched, and keeps writing the old store after the switch |
| The switch has a point at which the new store holds every write the old one accepted and before it accepts its own; the replica keeps up with the write rate, so that point arrives, and the brief write pause it needs is acceptable | Preservation | Measure replication lag under peak writes. ES's S18 row gives its cost as "~30 s / ~2% of requests per operation" without naming the operation or its source; that the switch pauses writes is our reading of that cell and of the one-writer rule. The requirement that a copy outpace the write rate is stated by the Butterfly method's authors for their own transformer (ES S20); applying it to a replica is our inference |
| The reverse stream, from the new store back to the old, is set up and exercised with the actual clients and version pair before the switch, and its window is stated | Well-formedness | Rehearse it under the path's recovery row, with the supported reader/writer pairs under its State and mixed versions row. GitHub replicated backward from MySQL 8.0 to 5.7, which "MySQL … does not explicitly support", and for clusters with heterogeneous clients "we saw backwards replication break in a matter of hours" (Liu, Rogart & Wu 2023, via ES §4.3). Without a working reverse stream this move does not apply: a one-way switch is an irreversible crossing, under the path's rule for irreversible boundaries |
| The preservation claim between the stores is declared and checked before the switch: reads compared against the replica under the stated relation | Preservation | Declare it under the path's preservation claim. Facebook ran three checks continuously, during migration and after, including replaying captured queries against both engines (Matsunobu 2017, via ES §4.2) |
| Where the move splits one store, the division can be expressed on the one store first, as views or logical partitions routed like the target, so that it can be exercised and undone by configuration | Quality | Express it logically first: "Rolling back logical sharding when we found bugs was a simple configuration change" (Steele 2024, via ES §4.2). A division that cannot be expressed so is exercised only by the physical split, with the reverse stream as its only way back. A quality unknown here makes the move a bounded probe |
| Every reader of the old store is inventoried and served through the routing point or fed from the new store before the old store and the reverse stream are retired | Preservation | Inventory readers under the path's discovery rule, including reports and other teams' direct connections. The inventory says who must move and when the old store may be retired; it does not say whether the old store's direct form was published, which is the last row's fact |
| A named migration owner runs the switch, holds the recovery window and retires the old store and the reverse stream, against a removal condition stated before replication starts, which names the requirement record where one is owed | Authority | Name them first. Figma took "roughly nine months to shard our first table" (Steele 2024, via ES §4.2) |
| Where the old store's direct form (schema, location or access, for reading or writing) was published and the move stops offering any element of it rather than serving it from the new store, the data's contract owner authorises that, even when every reader and writer is inside the change, none is known, or all have moved | Authority | The [requirement change](#requirement-change) record below. Without the decision the old form stays offered: writes are not switched away from a published direct write form, and the old store is not retired while a published direct read form is in use or offered |

**Contraindications and alternatives.** If the database cannot replicate
between the old and new stores, and the application's write paths can all be
found, [dual write, backfill and switch](entry-dual-write-backfill-and-switch.md).
If the store can stop taking writes for as long as a conversion takes,
convert offline and switch once, naming that mechanism and a single-event
batch under the existing-system path. If a reverse stream cannot be made to
work, a one-way replication and switch is not this move but an irreversible
crossing under the path's rule.
If both stores are to stay in the target, agreeing, the second is a derived
view of one authority:
[one authoritative log with derived views](entry-one-authoritative-log-with-derived-views.md).
Keeping both stores writable at once, each replicating to the other, is not
this move: at every stage one store takes the application's writes. ES
records "update consistency across heterogeneous stores" as an "open research
challenge" (S21), about gateways; reading it as stores that both take writes
is our gloss. If no one will own the retirement of the old store and
the reverse stream, leave the design as is.

**Near miss.** An invented parking-permit service moves its database to a
new major version. The team replicates from the old version to the new,
compares reads for two weeks, and plans a reverse stream for rollback, tested
with the permit service. It looks ready. But the council's payments
reconciliation and two reporting tools also connect to the database, with
older client libraries, and nobody has run the reverse stream while they are
connected. The distinguishing fact is a reverse stream not exercised with the
actual clients, which fails the reverse-stream precondition, as GitHub's
heterogeneous clusters did. Rehearse it with every client connected. If it
cannot be made to work, the switch is irreversible and this move does not
apply; crossing without a way back is the path's decision for the cutover
authority, not this entry's.

**Forces.** The application writes one store throughout, so there is no
write-path refactoring and no dual-write consistency to repair, and recovery
stays open after the cutover while the reverse stream holds (Matsunobu
2017; Steele 2024; via ES §4.3). The price is dependence on what
the database can replicate, a brief write pause at each switch, and a move
"bounded by database capability" rather than by code cost (ES S18's agent-era
note, a hypothesis). Reverse
replication can be unsupported, or break within hours under heterogeneous
clients (ES S18).

## Application

1. The designer names the data, the old store and the target division. The
   migration owner names the replication mechanism, the routing point, the
   readers and writers of the old store, whether the old store's direct form
   was published, and the removal condition.
2. **Logical first, where the store splits.** Express the division on the
   old store, as views or logical partitions, and route through them. Undo is
   a configuration change (Steele 2024, via ES §4.2).
3. **Replicate.** The new store follows the old one as a replica. The old
   store stays authoritative and takes every write.
4. **Compare.** Reads go to both stores with the old result returned and
   differences recorded (see Relations), under the declared relation, until
   the comparison is clean over the declared window.
5. **Switch.** At a moment when the replica holds every write the old store
   accepted, writes pause briefly, the routing point sends reads and writes
   to the new store, which becomes authoritative, and the reverse stream
   starts from it to the old store. Reads and writes switch together here,
   unlike the reads-before-writes order of ES §3.3: the comparison in step 4
   is the reads-first step, and serving reads from a lagging replica before
   the switch would show readers stale data. That reason is our synthesis;
   where readers accept the replica's lag, reads may switch first. Where the
   old store's direct write form was published, the switch ends it, so the
   requirement record and its owner's decision come first; a direct writer
   moved to the routing point has had that form dropped, not preserved.
6. **Retire.** When the removal condition holds, the owner stops the reverse
   stream, retires the old store under the path's retirement row, which is
   an irreversible crossing under its rule, and removes the routing point or
   keeps it by decision. Where the old store's direct form was published,
   retiring it drops it even when every reader has moved, so the requirement
   record with its owner's decision is complete before the old store goes.

**Transition (conditional field).** Every stage runs against the live system.
Stopping states: before the move; the division expressed logically on the
old store; the new store replicating, with the old one authoritative; after
the switch, the new store authoritative with the reverse stream keeping the
old one current; and after retirement. Each is operable, and in each the
record names the authoritative store. The logical state is acceptable as a
final state if its owner accepts that the store has not moved. The
replicating state is not a final state: stopping there means stopping
replication, which returns to the state before it. The post-switch state
keeps a second store and a stream to operate, and is judged as a kept state
with its upkeep if it stalls. The migration owner is the temporary owner of
the replica, the reverse stream, the routing point and the old store. The
removal condition is observable: the recovery window has closed, no client
has connected to the old store over a stated period, every inventoried
reader is served through the routing point or fed from the new store, the
requirement record that drops the old store's published direct form is
complete with its owner's decision, and the routing point's fate, removed or
kept, is decided. The condition says when the owner may retire the old store,
never whether a record is owed: retiring a published form drops it whoever
has moved, and so does the switch for a published direct write form. A direct
form that was never published ends without one. Before
the switch, recovery is stopping replication; the old store never stopped
being authoritative. After it, recovery is switching back over the reverse
stream, for the version pair and window rehearsed; a broken stream leaves
only restoration, under the path's recovery rules. After retirement there is
none short of restoring from a copy.

<a id="requirement-change"></a>
**Requirement change (conditional field).** Mandatory when the move stops
offering any element of the old store's published direct form (its schema,
location or access, for reading or writing): the direct write access the
switch ends, a direct read form or a freshness the reverse-stream-fed old
store cannot keep, and the old store's retirement. It is mandatory even when
every known reader and writer is inside the change, none is known, or every
one has moved to the new store's form, since the promise was published
whoever currently uses it: removing the published form is a drop even after
every consumer moved. Keeping a form offered, or serving it through the
routing point or in its old form from the new store, exempts only the
elements it still delivers; a form whose one guarantee is revised drops that
guarantee and no more. Where the old store's direct form was never published,
record that finding instead and leave the rest empty. Keep the record with
the campaign's requirement record, apart from the decomposition work, so that
dropping a form does not pass for a simplification.

- **Current promise:** the old store's schema, location and access, for
  reading and writing, as published, and any support window stated for them.
- **Proposed revision:** the new store's form, with each element of the old
  form that stops being offered, at the switch or at retirement, named as
  dropped.
- **Classification:** whether each element of direct access to the old store
  is a required user outcome, an external compatibility constraint, an
  incidental choice or a proposed revision (DM C58), and the evidence.
  Calling a published element incidental does not bypass its contract owner:
  any still-published element needs that owner's decision. Only an evidenced
  never-published incidental choice, or an authorised revision, lets this
  branch proceed; an owed never-published outcome still needs its accounting
  and its owner's approval for a drop.
- **Affected consumers:** each inventoried reader and writer that uses a
  dropped element, and any the inventory cannot see; or the finding that none
  is known, which does not retract the promise.
- **Authorising owner:** the party who owns the data's published contract,
  and the recorded decision. The branch stays a proposal until that decision
  exists.
- **Alternatives that keep the promise:** serve each published element of the
  old form through the routing point or in its old form from the new store,
  which exempts only what it delivers, or leave the data where it is.
  Register these as alternatives before the revision is chosen.

## Result

**Contracts.** The component's contract for the data is unchanged; the store
behind it is new, or divided as the target requires. Where the old store's
direct form was published, it is offered as before until the requirement
record drops it with its owner's decision. After retirement one store holds
each part of the data, and it is authoritative.

**Preserved obligations.** Every reader's and writer's behaviour through the
routing point, at every stage, with the authoritative store named, and every
published element of the old store's direct form while it is offered. A
published element that the switch or the retirement stops offering is not
preserved; it is dropped, as the reader row says.

| Obligation | Disposition and discharger | Check |
|---|---|---|
| Hold the data authoritatively | Moved from the old store to the new at the switch, by the migration owner | The stage record names one authoritative store at every point |
| Keep the new store current before the switch | Introduced for the replication, bounded by its lag | Lag measured under peak writes; the comparison window |
| Route each read and write to the store the stage names | Introduced for the routing point's owner | The routing configuration matches the stage record |
| Keep the old store current after the switch | Introduced for the reverse stream, for the stated window | The stream rehearsed with the actual clients and version pair |
| Serve every reader of the old store | Reconnected through the routing point, or fed in its old form from the new store, for the elements that route delivers. Where the old store's direct form was published, a reader or writer moved to the new form, a direct write form ended at the switch and the retired old store are each dropped on the owner's recorded authorisation with no preservation credit, whether or not a known consumer remains; where it was never published, nothing is dropped and the record says so | The reader inventory; no direct connection to the old store over the stated period; the requirement record where a published element was dropped |
| Retire the old store and the reverse stream | Introduced for the named owner | Both are absent once the removal condition holds |

**Costs and failure modes.** Beyond the forces above: a replica that falls
behind under load, so that the switch point never arrives; a reverse stream
that breaks after the switch, leaving restoration as the only recovery; a
client connected to the old store directly, outside the routing point; a
second store and stream kept for good; and a published direct form retired,
or its direct write access ended at the switch, with no record because every
reader and writer had moved or none was known.

## Check and recovery

Check **preservation**: before the switch, compare reads against the replica
under the declared relation, and measure replication lag; rehearse the
reverse stream with the actual clients. After the switch, the component's
own tests and traffic are unchanged. These are proposed checks, not results.

Check **improvement**: the move's own claim is that the data is in the new
stores alone, with one authoritative writer, and nothing depends on the old
store or the reverse stream. Falsifiers include a write accepted by the old
store after the switch, a client found connected to the old store after the
removal condition held, a reverse stream still running with no owner's
decision, and a published direct form of the old store retired, or a direct
write form ended at the switch, with no requirement record because every
consumer had moved or none was known. Whether the new division decomposes better is the redesign's check.

**Inverse/recovery.** Before the switch, stop replication and drop the
replica; the old store is unchanged. After it, and within the rehearsed
window, switch the routing back to the old store, which the reverse stream
kept current. Switching back re-offers a published direct form the switch
ended, so it is within the requirement record's decision only where that
decision says so; otherwise it needs a new decision of the owner. After retirement, the move cannot be undone short of restoring
the old store from a copy. A published direct form that was dropped returns
only by a new decision of its owner.

## Relations

Targets without admitted entries are deliberately named, unlinked alternatives.

| Type | Target | Condition and reason |
|---|---|---|
| `alternative-to` | Baseline: leave as is | The data does not need to move, or no one will own the retirement of the old store and the reverse stream |
| `alternative-to` | [Dual write, backfill and switch](entry-dual-write-backfill-and-switch.md) | The database cannot replicate between the old and new stores, and the application's write paths can all be found |
| `alternative-to` regroup | Remove the routing point after retirement, so that the application chooses its store as it did before (unlinked) | The routing point would stay while each read and write has one fixed store; compare its upkeep and hop with a direct connection |
| `alternative-to` | Convert offline during a write outage and switch once: a movement mechanism and a single-event batch under the existing-system path (not a catalogue entry) | The store can stop taking writes for as long as the conversion takes |
| `alternative-to` | [One authoritative log with derived views](entry-one-authoritative-log-with-derived-views.md) | Both stores are to stay in the target, agreeing |
| `composes-with` | [Branch by abstraction](entry-branch-by-abstraction.md) | The routing point is a data-access layer inside the code rather than a database proxy |
| `composes-with` | [Run the old implementation as the oracle](entry-run-the-old-implementation-as-the-oracle.md) | Before the switch, each read goes to both stores and the old result is returned; reads only, under that entry's effect-isolation condition |
| `creates-need-for` | Recovery over the reverse stream, rehearsed for the version pair: the existing-system path's recovery row (not a catalogue entry) | Every application; the reverse stream is the move's way back after the switch |
| `creates-need-for` | Retirement of the old store and the reverse stream with an owner and removal evidence: the existing-system path's retirement row (not a catalogue entry) | Every application; the move otherwise keeps two stores and a stream |
| `inverse-of` | Switch the routing back to the old store over the reverse stream (unlinked) | Structural only, within the rehearsed window and before retirement |

## Evidence

**Origin.** Adapted from ES's S18 transition strategy. The routing predicate
adapts its preconditions; its qualifications, the typed preconditions, the
near miss, cases and field structure are our synthesis. They are not
quotations or claims that the cited authors endorsed this entry. No source
code, diagram or long passage is reproduced.

| Claim | Support and limits |
|---|---|
| Replication during coexistence has consistency and operational costs | Cloud Adoption [Data Replication](https://kgb1001001.github.io/cloudadoptionpatterns/Coexistence-Patterns/Data-Replication/), coexistence / synchronous / asynchronous paragraphs, via catalogue-evolution CE-34 (fresh public primary read; A). Consistency evidence for the existing replication/lag cost only. Waiting for target acknowledgement supplies no atomic-equality proof; the source's equality advice and product examples are not adopted. No single-writer inventory, convergent switch, rehearsed reverse stream, retry/deletion order, preservation or retirement authority is established |
| Split logically first, on views, where undoing is a configuration change; split physically later, keeping a reverse replication stream so rollback stays possible after the split | ES §4.2 and S18: Steele 2024; Liang 2023 (R). One organisation's reports, of completed moves |
| Replication chosen over dual writes and long backfills | ES §4.2: Liang 2023 (R); ES §13 records the disagreement with the dual-write reports |
| Bidirectional replication lets the old engine be promoted again; continuous checks during and after the move | ES §4.2 and §4.3: Matsunobu 2017 (R) |
| Reverse replication can be unsupported, and broke within hours for clusters with heterogeneous clients | ES §4.3: Liu, Rogart & Wu 2023 (R), one fleet-wide upgrade |
| Triggerless online schema migration, tested continuously on production replicas | ES S18: Noach 2016 (R), as ES lists it among S18's sources; cited as a further instance only, without detail beyond ES's description |
| A cost of "~30 s / ~2% of requests per operation"; "roughly nine months to shard our first table" | ES S18's cost cell, which names no operation or source; the nine months is Steele 2024 (R), via ES §4.2 |
| A copy must outpace the write rate, or the move does not converge | ES S20: Wu et al. 1997; Bisbal et al. 1999 (A), about the Butterfly method's transformer; applying it to a replica is our inference |
| The one-writer, routing-point and rehearsed-reverse-stream qualifications, reads and writes switching together, the parameter-dependent boundary effect, the `yes` answer and the requirement branch | New synthesis from those sources, the path's Movement and consistency and Recovery rows and the sibling entries' patterns; no measured retrieval or application result |
| Ending a published direct form of the old store, whether at the switch for writes or at retirement, drops it whoever has moved, and the removal condition says only when the owner may retire it | New synthesis: the guide's Conditional fields rule and the spec's `dropped` disposition applied to this entry's transition; no source quoted, no efficacy claim |
| This catalogue form improves selection or transfer | Hypothesis only; no application or comparative result for this entry |

ES found no evaluated AI-driven migration of persistent data (§15).

**Mining provenance.** Exact material used: the repository survey
`docs/research/existing-system-recomposition-a.md`, §3.3, §4.2, §4.3, §5.3
rows S18, S20 and S21, §13 and §15, and the synthesis
`docs/research/decomposition-synthesis-a.md` §8.2 rows EK11.17 and EK11.19.
The classification categories are DM C58's, as the admitted requirement
entries state them. Access here is survey-mediated, not a fresh
primary-source read. No primary text is quoted beyond the survey's short
quotations, and no permission to reproduce primary prose, code or figures is
inferred from survey access.

**Lifecycle/trial rationale.** Active after seed admission; untested because
no actual application of this entry has been recorded. Known uses of this
exact entry: none. The source-reported migrations remain source evidence
only.

**Admission record.** Revision 1's author: the commissioned seed session
`seed-state-moves-k184`; its admitter: the same session, acting under the
repository owner's scope grant for the seed catalogue (`strategy-catalogue-k29`).
Revision 2's author and admitter is `publication-scoping-compat-forms-k547`,
under the repository owner's commission for the catalogue's maintenance leaves
(`catalogue-breadth-k20`). Independence: **self-admitted** — author and admitter are one session, so
admission supplies no independent support, at either revision. Rationale: the
full entry was read against the entry form; the `yes` answer follows because the move exists to
move persisted state. The entry prescribes no replacement: the new store and
its division are the redesign's choice, and the entry moves the data to it.
The `transition` field was checked for every stopping state, the
authoritative store in each, the temporary owner, an observable removal
condition and recovery before and after the switch. The `requirement` field
was scoped at revision 1 to the branch that retires a form outside consumers
use, a moved outside consumer included; revision 2 keys it on publication of
the old store's direct form instead. The parking-permit near miss tests the reverse
stream with the actual clients (well-formedness), distinct from the
contrast's replication condition (well-formedness, a different fact: no
stream in either direction). The evidence register holds the record.

**Revision record.** Substantive revision 2 is material (author and
admitter `publication-scoping-compat-forms-k547`, under the repository owner's
commission for the catalogue's maintenance leaves, `catalogue-breadth-k20`; the
earlier admission stays historical): the `requirement` field is keyed on
publication of the old store's direct form, not on consumers outside the
change, and holds even when every reader and writer is inside the change, none
is known, or all have moved. It covers the switch's end of a published direct
write form as well as the old store's retirement; the Classification
no longer lets an incidental label stand in for a still-published element's
contract owner. The authority precondition, the conditions' scope sentence,
Application steps 1, 5 and 6, the transition's removal condition, Contracts,
Preserved obligations, the reader row, costs, falsifiers, recovery and the
positive case agree. Route, question revision, aliases and relations are
unchanged, and no source support changes. Revision 1 was the first admitted
text. Consumers identify this text by its enclosing VCS commit or export
digest.

Editorial CE-34 evidence by `evolution-state-transition-k514` retains
substantive revision 1, the seed admission and untested standing. The public
draft and research register's CE-34/CAP-S12 strand support only existing
replication/cost fields; no alias, route, condition, step or recovery promise
changes. Unsupported fields and old/new locator mapping are recorded in
`docs/catalogue-evidence/evolution-state-transition-k514.md` in the Grove
repository. No source prose, code or figure is reproduced or adapted.

**Agent premise.** ES's agent-era note for S18 is a hypothesis: the move is
"unchanged by code cost; bounded by database capability". Its costs are
replication capability, lag, switch pauses and calendar time, which cheap
production does not reduce (ES §4.5, the transition-term table). Hypothesis:
agents lose context between sessions, so the stage record, the routing
configuration, the reverse stream's window and the removal condition must be
written down (ES §4, agent lens; §10). ES found no evaluated agent-driven data
migration (§15).

## Examples

**Invented positive case.** In the seed-bank catalogue above, the team first
routes germination-test tables through their own views and a database proxy
on the one database, and runs a month that way; one report that joined tests
to loans directly is found and moved to the proxy. Then a new database
replicates those tables, reads are compared for two weeks, and at a quiet
hour writes pause, the proxy sends germination tests to the new database,
and a reverse stream keeps the old tables current. Six weeks later, with no
direct connection to the old tables, the owner stops the stream and drops
them. The old tables' direct access was the team's own and never offered to
another party, so the record states that finding; had other teams been
promised that access, retiring it would drop it, even with every reader
moved, and the owner's recorded decision would come first. Test that every
client reaches the tables through the proxy before the switch.

**Invented contrast.** An invented museum ticketing system keeps visits in a
hosted database service that offers no replication stream or change log to
outside systems, and wants them in its own store. Every client uses the
proxy, and a reverse path could be written. But there is nothing for the new
store to follow. Unlike the near miss's unrehearsed stream, this fails the
replication condition: use dual write, backfill and switch, whose write paths
here are all in one booking service.
