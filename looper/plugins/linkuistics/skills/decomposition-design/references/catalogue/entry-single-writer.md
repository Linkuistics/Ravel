---
id: single-writer
substantive-revision: 3
title: Give each datum a single writer (the single-writer principle)
kind: re-conception
entanglements: [split-invariant]
origin: adapted
lifecycle: active
trial: untested
admission: self-admitted
aliases: [single-writer principle, one execution context owns all mutations, singular update queue]
conditional: [transition, requirement]
---

# Give each datum a single writer

Adapted from row C34 of the combined decomposition-moves survey (DM:
`docs/research/decomposition-moves.md` in the Grove repository). The synthesis
carries it as row EK2.8. The cases below are invented; they are neither
executions nor results. Selection comes first: read the route, its
preconditions and the near miss before the application. The [guide](guide.md)
owns the vocabulary, questions and counter-move rules this entry answers to.

Several concurrently running contexts, such as threads, processes or request
handlers, each mutate the same data, and each must take part in the locking or
retry protocol that keeps its invariant. The move gives the data one execution
context that performs every mutation: "that item of data should be owned by a
single execution context for all mutations" (Thompson 2011, via DM-A §2.2).
Other contexts send it requests, or read copies it publishes. The writers
still genuinely need to write; what changes is that their writes arrive as
requests the one context applies in order.

Where every published read's contract permits the published copies' freshness,
the move keeps every promise, whoever currently reads the data and whether or
not every known reader would accept a stale value. Where a published read
promised the current value, or a freshness the copy's lag can exceed, and is
now served from a published copy, the move drops that promise. That branch earns no preservation credit, and its
[requirement change](#requirement-change) record must be complete before the
move is applied there.

## Selection

**Entanglement.** An invented ticketing service runs many request handlers,
each of which reserves seats by locking the seat map, checking availability and
writing the reservation. The rule "no seat is reserved twice" is kept by every
handler's use of the lock. A new handler for group bookings takes two locks in
a different order, and the service deadlocks under load. Every handler must
know the locking protocol, and no handler can check the rule alone.

### Route: split-invariant

**Choose when:** A named invariant constrains data that several concurrent
contexts mutate; the contexts genuinely need their writes applied, so the
sharing is not accidental; every mutation can be expressed as a request one
context applies; and one context can apply the full request rate within the
latency the workload requires. Check [the preconditions](#conditions),
especially the request-form condition and the throughput condition.

**Predicate origin:** adapted. **Evidence:** [Evidence](#evidence), mechanism
claim. One execution context owning all mutations, with others sending
requests or reading published copies, is DM C34's (Thompson 2011; Fowler 2011
on LMAX). The throughput condition is DM C34's cost column.

**Routing answer:** yes.
**Question revision:** 2.
**Routing rationale:** the `split-invariant` question asks whether one owner
can serialise every invariant-threatening operation within the required
resource bounds. The move makes one execution context that serialising owner;
its cost is the throughput ceiling of one context, which is the bound the
question names. Where one context cannot carry the write rate, the move is
unavailable, and the `no` stream's partitioned alternatives apply.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

**Boundary effect:** none. The mutations of one datum move from several
contexts into one; each former writer keeps its other work and sends requests.
Gathering mutations under one owner separates nothing, so the current-unit
regroup counter-move is not owed.

<a id="conditions"></a>
### Conditions and route scope

**Signals:**

- `split-invariant`: several contexts take locks, or retry on conflict, to
  change the same data, and failures show deadlocks, lost updates or contention
  on that data.
- `split-invariant`: adding a new kind of write to the data requires learning
  and joining a locking protocol that other writers define.

| Precondition | Type | Evidence needed; enabling work if absent |
|---|---|---|
| A named invariant relates writes made by different contexts | Well-formedness | State the rule. Writes that each keep their own rule, already made atomic by the platform, have nothing for one writer to serialise |
| Every mutation of the data, and every context that performs one, is listed | Well-formedness | Trace the writes. A missed writer keeps mutating outside the one context |
| Each mutation can be sent as a request whose effect depends only on the data and the request | Well-formedness | Write each request. A writer that must read other data it owns in the same step brings that data into the request, or keeps a cross-owner operation |
| Each published read is met by a reply from the writer or by a published copy, at a freshness its contract permits | Preservation | Name each published read's freshness promise. Readers' tolerance does not retract it. A read published as showing a writer its own write, or the current value, gets it in the writer's reply, or its requirement record is completed first |
| Observable behaviour is preserved, including the outcome each writer saw | Preservation | Replay concurrent scenarios before and after; conflicting writes now resolve in the writer's order, which must be one the old protocol allowed |
| One context carries the write rate within the required latency | Quality | Measure or estimate the request rate and the per-request cost. The throughput ceiling is DM C34's stated cost |
| Serving a published read from a published copy is authorised | Authority | Where a published read promised the current value, or a freshness the copy's lag can exceed, the owner decides, and the [requirement change record](#requirement-change) is completed first |

**Contraindications and alternatives.** If one context cannot carry the write
rate, partition the data so each part has its own single writer, with
[one consistency unit per invariant](entry-one-consistency-unit-per-invariant.md),
or [split a numeric bound into shares](entry-split-a-numeric-bound-into-shares.md). If the sharing
is accidental, and no party needs another's writes, give each its own state
instead with [make ownership exclusive](entry-make-ownership-exclusive.md). If
queries must join the writer's data with other data, the joins move into the
application (DM C34's cost column); weigh that against the locking removed.

**Near miss.** An invented logging library has many threads appending lines to
one file, and a designer proposes a single writer thread. It looks like
concurrent mutation of one datum. But the lines carry no invariant across each
other beyond "each line is whole", which the operating system's append already
keeps. The distinguishing fact is the named-invariant condition:
there is no cross-writer rule for one owner to serialise, so the move buys
latency and a queue for nothing it discharges.

**Forces.** One writer removes the locking protocol from every other context
and makes write conflicts resolve in one order (Thompson 2011). The costs are
a throughput ceiling, requests in place of direct writes, readers served from
published copies, and joins moved into the application (DM C34). The
surveyed support is one practitioner blog and one architecture description
(Fowler 2011 on LMAX), with no failure case stated.

## Application

1. Name the data, its invariant, and every context that mutates it.
2. Write each mutation as a request; include any other data the request needs.
3. Choose the writer context, and how readers are served: a reply to the
   requester, a published copy, or both.
4. Route one writer's mutations through the writer context at a time; replay
   its concurrent scenarios.
5. Remove the lock or retry protocol once no context writes directly.
6. Record the writer, the request forms and the published copies' freshness.

**Transition (conditional field).** Where contexts outside the change write
the data, keep the lock while writers move to requests one at a time; the
writer context takes the lock too until the last direct writer has moved.
Published reads keep serving the current value, or the freshness they
promised, until the published-copy branch's requirement record is complete,
whether or not a known reader relies on them.

<a id="requirement-change"></a>
**Requirement change (conditional field).** Mandatory on the
published-copy branch: a published read promised the current value of the
data, or a freshness the copy's lag can exceed, and the move serves it from a
copy the writer publishes, which can lag. The branch is keyed on what the read
published, not on which readers are known or on whether every reader would
accept a stale value. Where readers are served by the writer's replies, or no
published read promised the current value or a freshness the copy's lag can
exceed, record that finding instead and leave the rest empty. A published read
that promised only a bounded lag the copy stays within is such a case; one
whose bound the copy can exceed is not, whoever currently reads it. Keep the record with the campaign's requirement record, apart from the
decomposition work, so that the lag does not pass for a simplification.

- **Current promise:** the published read and its freshness.
- **Proposed revision:** the read returns the latest published copy, with its
  lag stated.
- **Classification:** whether the freshness is a required user outcome, an
  external compatibility constraint, an incidental choice or a proposed
  revision (DM C58), with the evidence. Any still-published promise needs its
  contract owner's decision, even if labelled incidental. Only an evidenced
  never-published incidental choice, or an authorised revision, lets this
  branch proceed. An owed never-published outcome still needs its accounting
  and its owner's approval for a drop.
- **Affected consumers:** each reader that relied on the current value or its
  freshness. An empty inventory, or all known readers inside the change, does
  not authorise dropping a published guarantee.
- **Authorising owner:** the party who owns the published contract, and the
  recorded decision. The branch stays a proposal until it exists.
- **Alternatives that keep the promise:** serve the read as a request to the
  writer, at the throughput cost; or leave the design as it is.

## Result

**Contracts.** One execution context performs every mutation of the data, in
the order it receives requests. Others send requests and receive replies, or
read copies it publishes with a stated lag.

**Preserved obligations.** Preserve each writer's outcome and the invariant.

| Obligation | Disposition and discharger | Check |
|---|---|---|
| Keep the invariant against concurrent writes | Moved from every writer's locking to the one context's order | Concurrent scenarios replayed; no direct writes remain |
| Join the locking or retry protocol | Removed from every other context | No lock on the data outside the writer |
| Join the data with other data in one query | Moved into the application | Each former join has a named replacement |
| Read the current value, or within the published freshness | Kept through the writer's replies; dropped on the published-copy branch, on the owner's recorded authorisation, with no preservation credit, whether or not a known reader remains | The published read's contract and the requirement record; the reader inventory scopes who is affected, not whether a record is owed |

**Costs and failure modes.** A throughput ceiling; request messages and
queues; published copies that lag; joins in the application. The move fails
where one context cannot carry the write rate, where a mutation needs data the
request cannot carry, and where a reader needs a current value at a rate the
writer cannot serve.

## Check and recovery

Check **preservation** by replaying concurrent scenarios before and after, and
comparing each writer's observed outcome. These are proposed checks, not
results.

Check **improvement** with one recorded change: add a new kind of write. Does
it need anything beyond a new request and its handling in the writer? Falsifiers
include a context still writing directly, a lock kept "just in case", a
writer queue that grows under the normal load, and a published current-value
or freshness promise served from a published copy with no requirement record
because every known reader would accept the lag.

**Inverse/recovery.** Let contexts write directly again under the restored
lock, and retire the writer context.

## Relations

Targets without admitted entries are deliberately named, unlinked alternatives.

| Type | Target | Condition and reason |
|---|---|---|
| `alternative-to` | [Make ownership exclusive](entry-make-ownership-exclusive.md) | The sharing is accidental; no context needs another's writes |
| `alternative-to` | [Put each invariant's state in one consistency unit](entry-one-consistency-unit-per-invariant.md) | One context cannot carry the whole write rate; partition by invariant, each part with its own writer |
| `alternative-to` | [Split a numeric bound into shares](entry-split-a-numeric-bound-into-shares.md) | One context cannot carry the write rate, and the invariant is a numeric bound |
| `alternative-to` | [One authoritative log with derived views](entry-one-authoritative-log-with-derived-views.md) | The writes must also reach other stores; the log is the single writer's durable form |
| `alternative-to` | Baseline: leave as is | The locking protocol is stable, small and rarely extended |

## Evidence

**Origin.** Adapted from the combined research's C34 transformation. The
routing predicate, preconditions, near miss, cases and field structure are our
synthesis. They are not quotations or claims that the cited authors endorsed
this entry. No source code, diagram or long passage is reproduced.

| Claim | Support and limits |
|---|---|
| One execution context owns all mutations; others send requests or read published copies | DM C34 and DM-A row 29 (§7.5): Thompson 2011 (A), quoted in DM-A §2.2; Fowler 2011 on LMAX (R). One survey's corpus (A only) |
| A throughput ceiling; joins move into the application | DM C34's cost column. The survey states no failure case |
| Others send requests and receive replies, at the cost of request messages (the Contracts and the Costs), in general form: a data manager in front of a database that several services access. **Recorded, not adopted:** that remedy as this move at the scale of services, and *always applicable* as its condition | Neri et al. give, as one of three remedies for a database that several services access, a data manager that becomes the only service to reach the database. They call it always applicable, at the price of some communication overhead (a review of the literature, which by the catalogue-smells register observed no remedy in a system; A). The register calls it this entry's move at service scale. It shows no clause of the route: the source names no invariant over the data, no writes that the services need applied, no request form and no rate that one context can carry. This entry's mechanism is one execution context that applies every mutation in the order in which requests arrive, and a service that alone reaches a store is not said to be one context. The remedy is compatible with the Contracts, in which others send requests and receive replies, and with the cost of request messages, in general form, and no more. It is as compatible with the Contracts of [one consistency unit per invariant](entry-one-consistency-unit-per-invariant.md), with the contrast of [consolidating a deployment](entry-consolidate-deployment-keep-the-logical-boundary.md), which gives a shared table one owner first, and with a decision hidden behind one owner, which is how the row of [insert an intermediary](entry-insert-an-intermediary.md) for the catalogue-forces register's CF-21 read the data banker. It is cited once, here, where the register maps it; a visible trade-off. **A disagreement in part, recorded.** A remedy that is always applicable disagrees with this entry where one context cannot apply the request rate within the required latency, and where no rule relates the writers' writes, which is the near miss. The source gives no instance, so the route, the preconditions and the near miss are unchanged. The register's proposals for this entry and two others, the shared database as a signal and the three remedies as a routing question, are recorded in the first of the entries linked above, as not adopted. The evidence register's disposition for CS-20 has the quotations. Via the catalogue-smells register, CS-20 (A) |
| One execution context applies every mutation in the order it receives them, and others send requests (the mechanism claim and the Contracts), at the scale of one process; a leader that decides for a replica group, in general form; the throughput ceiling (the sixth precondition and the Costs) | Joshi's Singular Update Queue, as the catalogue-coordination register's CC-10 record quotes it: "Implement a work queue and a single thread working off the queue.", for state that "needs to be updated by multiple concurrent clients" by "one-at-a-time changes" (*Patterns of Distributed Systems*, the site's summaries and the publisher's sample; A). By the record, the book's index cross-refers the pattern to the "Single Writer Principle". Evidence for the mechanism claim and the Contracts, and the source of the alias *singular update queue*, since the name denotes this entry's mechanism. Its before-state asks that the state be "safely updated" and names no rule, so it shows the route's second clause and not its first. Leader and Followers: "Select one server in the cluster as a leader. The leader is responsible for taking decisions on behalf of the entire cluster and propagating the decisions to all the other servers." That is consistent with the Contracts, one party that decides and others that receive what it publishes, in general form, and no more: its before-state is when updates made on several servers become visible to clients, not concurrent writers under a named rule, so it gives no alias and the route is not widened to a replica group. Joshi's cost, "it's possible that the leader may get overloaded if too many requests are sent to it", is consistent with the throughput precondition and the Costs, and no more: it names no rate and no latency. *Our Pattern Language*'s MVC: "The controller is the only piece that writes directly to the model and preserves correctness." (full; A). It is consistent with the Contracts in general form, and no more: the controller is not said to be one execution context or to apply requests in order, and no rule is named. The record's known uses, Kafka, ZooKeeper, etcd and Raft, come from the book's index, which shows that a chapter discusses a system and not what it says; they are no known uses of this entry. The register holds no quotation of Thompson or of Fowler on LMAX, so the first row stays the surveys' |
| **Recorded, not adopted:** the obligations that a leader creates, as an obligation row; an access barrier, as a precondition of enforcement; a delegate, as an Application variant | The catalogue-coordination register's CC-10 and CC-04 records. *What a leader creates.* The CC-10 record lists failure detection, succession, fencing and the commit point as obligations that a leader creates and does not discharge, with Joshi's "But the point of getting a distributed system to work is what happens when things don’t go well." The list is the register's inference from the names of other patterns, and the sentence is general. This entry states no failure of the writer itself, and a row for it would be new, which is material. The register's CC-09 record, fencing a role's holder by epoch and lease, owns the move that discharges one of these obligations and proposes a contraindication here for a writer that can be cut off; the Evidence row below settles that proposal. *The barrier.* Richardson: "Without some kind of barrier to enforce encapsulation, developers will always be tempted to bypass a service’s API and access it’s data directly." It is consistent with the listing precondition, under which a missed writer keeps mutating outside the one context, and with the falsifier of a context still writing directly, and no more: it predicts a temptation and reports no case, and the per-service credentials that the register proposes as the barrier are named in its inference, not quoted. A precondition of enforcement would be new. The catalogue-smells register's CS-54 disposition cites the sentence in [restricting dependencies to declared paths](entry-restrict-dependencies-to-declared-paths.md). *The delegate.* *The Hard Parts*' delegate technique: "One service owns the data, the other makes service calls.", with "Consider owner by primary domain or by operational characteristic." (glosses that the register holds as secondary). It is compatible with the Contracts, in which others send requests, in general form, and as compatible with the outside-writer row of [one consistency unit per invariant](entry-one-consistency-unit-per-invariant.md). A service is not said to be one execution context, and the condition is advice with no case that names no clause of the route |
| **Recorded, not adopted:** a universal writer-failure contraindication from CC-09 | CC-09 proposes rejecting a writer that can be partitioned away and pointing to epochs/leases. This entry's complete predicate concerns one execution context applying every mutation, with request-form, reader, preservation and throughput conditions. It does not require a replaceable distributed role. Partition possibility alone therefore supplies no universal contraindication. Where the design separately replaces such a role, [fence a replaceable role with epochs and leases](entry-fence-a-replaceable-role-with-epochs-and-leases.md) is a nomination only when both bounded tenure and stale-effect rejection are needed and its complete grant/effect/expiry/outcome/progress conditions qualify. Neither entry implies the other's whole predicate. This settles the CC-10 failure-policy referral without adding a route, obligation row or relation here. Failure detection, successor selection and commit policy are not discharged by naming a writer or issuing a grant |
| The routing answer, near miss, boundary effect and published-copy branch | New synthesis |
| This catalogue form improves selection or transfer | Hypothesis only; no application or comparative result for this entry |

**Mining provenance.** Exact material used: the repository surveys
`docs/research/decomposition-moves.md` §8.5 row C34; and
`docs/research/decomposition-moves-a.md` row 29 (§7.5), §2.2's
state-ownership paragraph quoting Thompson 2011, and its bibliography entry for
Fowler 2011. Access is survey-mediated, not a fresh primary-source read. Short
quotations are the surveys' quotations of their sources.

The catalogue-smells merge used `docs/research/catalogue-smells-a.md` CS-20,
with the register's §1, §5.2, §6, §8.1 and §8.2. Its access was open for the
preprint of Neri et al.'s review; the published version was not read. The
source is summarise-only, and it is paraphrased here and not quoted. Data
manager names a remedy that the register hands to the coordination cluster,
and it gives no alias here. The register files CS-20 under `split-invariant`,
this entry's route, and no route is added. The record states no preserved
property. The record's other sentences, and what was not adopted, are in the
evidence register's disposition for CS-20.

The catalogue-coordination merge used `docs/research/catalogue-coordination-a.md`
CC-10 and CC-04, with the register's §1 and §5.3. That register read the site's summaries of Joshi's *Patterns of Distributed Systems*,
the publisher's sample and the book's index, no chapter of the book; the pages of
*Our Pattern Language*, MVC in full and Actors in summary; and Richardson's pattern
pages in full. *The Hard Parts*' glosses are secondary, and the register read no
chapter text. All are summarise-only, and nothing here adapts their wording.
Wherever an evidence row above names the register, its quotations are the
register's checked quotations. Singular update queue denotes this entry's
mechanism and becomes an alias. Leader and Followers, Actors and the data
ownership techniques give none. The records' other sentences, and what was not
adopted, are in the evidence register's dispositions for CC-04 and CC-10.

**Lifecycle/trial rationale.** Active after seed admission; untested because no
actual application of this entry has been recorded. Known uses of this exact
entry: none.

**Admission record.** Author: the commissioned seed session
`seed-authoritative-state-k150`. Admitter: the same session, acting under the
repository owner's scope grant for the seed catalogue (`strategy-catalogue-k29`).
Author and admitter of revision 2: the maintenance session
`publication-scoping-incidental-label-b-k553`, under the repository owner's
commission for the catalogue's maintenance leaves (`catalogue-breadth-k20`).
Author and admitter of revision 3: the integration session `publication-scoping-incidental-label-b-integrate-k572`, integrating review `publication-scoping-incidental-label-b-review-k571`, acting under the same commission. Independence: **self-admitted** — each revision's author and admitter are one
session, so admission supplies no independent support. Rationale: the full entry was read
against the entry form; `split-invariant` answers `yes` because one context
serialises every mutation, and the throughput ceiling is the question's bound;
the logging near miss tests the named-invariant condition. The evidence
register holds the record.

**Revision record.** Substantive revision 3. Consumers identify this text by
its enclosing VCS commit or export digest. Revision 1 was the first admitted
text. Revision 2, by `publication-scoping-incidental-label-b-k553`, repairs
the requirement branch's Classification bullet under the guide's Conditional
fields rule: a still-published promise labelled incidental needs its contract
owner's decision, only an evidenced never-published incidental choice or an
authorised revision lets the branch proceed, and an owed never-published
outcome still needs its accounting and approval for a drop. Changed with it as
a material claim: the opening claim, the reader precondition and the
Transition were keyed on whether readers accept the copies' freshness, and are
keyed on what each published read promised, so a readers' tolerance never
retracts a published current-value or freshness guarantee; the field's trigger
covers a freshness the lag can exceed as well as the current value; Affected
consumers says an empty inventory retracts no published guarantee; the
obligation row, a new falsifier and the positive case agree. The routes,
routing answers, signals, near miss, contrast and relations are unchanged, and
no quotation was added. Revision 1 had no recorded application, so no exposure
is carried. An editorial change by `seed-operation-restructuring-k152` linked the
now-admitted shares alternative (DM C38); no claim changed.
An editorial change by `smells-invariants-k329` recorded, from the
catalogue-smells register's CS-20, a data manager in front of a shared
database as compatible with the Contracts and a cost in general form, and no
more, and as not adopted as this move at the scale of services, with the
source's *always applicable* as a disagreement in part. No alias, signal,
contraindication, route or relation was added. No claim changed.
An editorial change by `coordination-ownership-and-writers-k364` merged the
catalogue-coordination register's CC-10 as evidence for the mechanism claim, the
Contracts and the throughput ceiling, with the alias singular update queue, and
recorded the obligations that a leader creates, an access barrier from CC-04 and
a delegate from CC-04 as not adopted. No signal, precondition, contraindication,
cost, obligation row, route or relation was added. No claim changed.

An editorial change by `coordination-epochs-and-leases-k376` settles CC-09's
writer-failure proposal as recorded, not adopted, with a conditional nomination
of the new composite. This adds Evidence only: no predicate, condition,
contraindication, obligation, relation or revision changes. At that change the
original admission/admitter and untested status remained.

An editorial correction by `coordination-epochs-and-leases-k479` replaces the
older pending CC-09 referral with a pointer to that settlement. At that
change revision 1, the original admission/admitter and untested status
remained; design claims were unchanged.

Revision 3, by `publication-scoping-incidental-label-b-integrate-k572`
integrating review `publication-scoping-incidental-label-b-review-k571` (F1),
repairs the freshness widening's own exemption: the field said to leave the rest
empty when "no published read promised the current value", which a bounded-lag
promise satisfies, so the exemption now reads that no published read promised
the current value or a freshness the copy's lag can exceed, and says that a
bound the copy can exceed is not exempt whoever currently reads it. The
Transition keeps serving the freshness a published read promised, and the
obligation row covers the published freshness. The routes, routing answers,
signals, near miss, contrast and relations are unchanged, and no quotation was
added. No earlier revision had a recorded application, so no exposure is
carried.

**Agent premise.** The source argues from machine costs (contention and
locking), which do not depend on who writes the code. An agent adding a new
write path may not know a locking protocol that other writers define, which
would favour the move. That is a hypothesis for the trials.

## Examples

**Invented positive case.** An invented auction service has bid handlers that
lock each auction to check the rising-price rule. Give each auction one writer
context: handlers send bids as requests, the writer accepts or rejects each in
order and replies, and the listing page reads a published copy that lags by up
to a second, which its published read already allows, so no published promise
is dropped. The auctions' total bid rate is within one context's capacity.

**Invented contrast.** An invented stock exchange's order book for one popular
instrument receives more orders than one context can match in the required
latency. There is a cross-order invariant, unlike the near miss. The failing
condition is the throughput condition: keep coordination, or partition the
book by a rule the market accepts.
