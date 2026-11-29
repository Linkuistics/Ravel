---
id: shrink-a-unit-to-its-true-invariants
substantive-revision: 3
title: Shrink a consistency unit to its true invariants (split at a genuine consistency boundary)
kind: redraw
entanglements: [split-invariant]
origin: adapted
lifecycle: active
trial: untested
admission: self-admitted
aliases: [small aggregates, remove false invariants, split at a genuine consistency boundary]
conditional: [transition, requirement]
---

# Shrink a consistency unit to its true invariants

Adapted from row C31 of the combined decomposition-moves survey (DM:
`docs/research/decomposition-moves.md` in the Grove repository), which the
synthesis carries as row EK2.2. The cases below are invented; they are neither
executions nor results. Selection comes first: read the route, its
preconditions and the near miss before the application. The [guide](guide.md)
owns the vocabulary, questions and counter-move rules this entry answers to.

One consistency unit holds state that several rules are believed to tie
together, so every update to any part of it serialises against every other.
Some of those rules are "false invariants": they need not hold at the end of
every operation. The move re-identifies which rules are true invariants,
splits the unit so that each true invariant has its own owner, and gives each
demoted rule a separate, stated cross-owner policy with its delay, such as an
update after the fact (Vernon 2011, parts I–II, via DM C31). Splitting a
shared invariant without that policy is invalid (DM-B M6).

Where no demoted rule was published as holding at the end of each operation
and every published whole-unit read stays offered under its contract, the move
keeps every promise. Where a demoted rule was, the split stops delivering that
timing, whether or not any known consumer relies on it today: publication and
the current consumer inventory are different facts. Where the move ends or
narrows a published whole-unit read, that read is dropped on the same terms,
even if no timing was promised; retiring the model that serves it drops
nothing while a replacement qualified to deliver the same contract keeps the
read offered. Either branch earns no preservation credit and proceeds only once
its [requirement change](#requirement-change) record is complete.

## Selection

**Entanglement.** Rules that span the state of one unit force every operation
on it through one owner, and contention follows: two users updating unrelated
parts conflict, and transactions fail. The designer cannot split the unit
without first knowing which of its rules must hold after every operation and
which may lag.

### Route: split-invariant

**Choose when:** One unit serialises operations that the workload needs to run
independently, beyond its required write rate or latency; the rule that ties
its parts together is not a true invariant, because it may lag the operation
that disturbs it; each part left after the split owns the true invariants on
its own state; and every demoted rule receives a stated cross-owner policy.
Check [the preconditions](#conditions), especially the false-invariant
condition and the cross-owner policy.

**Predicate origin:** adapted. **Evidence:** [Evidence](#evidence), mechanism
claim. The signal (transactional failures in unrelated work), the split and
the cross-owner policy are DM C31's and DM-B M6's, from Vernon 2011. The
test of a true invariant is Vernon 2011, part II, via DM-A. The write-rate
reading is synthesis.

**Routing answer:** no.
**Question revision:** 2.
**Routing rationale:** the `split-invariant` question asks whether one owner
can serialise every invariant-threatening operation within the required
resource bounds. This move applies when the current single owner cannot: its
serialisation of unrelated work is the failure. It removes the rule that made
one owner necessary, by showing the rule may lag. Where one owner can
serialise the operations within the bounds, the baseline stands and the `yes`
stream's alternatives apply.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

**Boundary effect:** separates. The move divides one unit's state and
operations between owners, so the current-unit regroup alternative is owed:
keep the unit whole and accept its contention.

<a id="conditions"></a>
### Conditions and route scope

The route above is this entry's only tag; every condition applies to it.

**Signals:**

- `split-invariant`: users working on unrelated parts of one unit regularly
  see transactional conflicts or failures (Vernon 2011, via DM-A §9).
- `split-invariant`: a unit's write rate or lock time, not its logic, limits
  the workload.
- `split-invariant`: a rule the unit enforces is refreshed or reconciled after
  the fact elsewhere, but still blocks every update inside the unit.

| Precondition | Type | Evidence needed; enabling work if absent |
|---|---|---|
| Each rule tying the parts together is classified as a true invariant or a rule that may lag | Well-formedness | For each, ask whether the user performing the operation is the one who must make the state consistent (Vernon 2011, part II, via DM-A). Unclassified rules block the split |
| No demoted rule was published as holding at the end of each operation, or its dropped timing is recorded and authorised | Authority | Read each demoted rule's published contract for the timing it promised, not whether the consumers known today rely on it; list those consumers as the record's inventory. A published always-consistent guarantee can be dropped only as a recorded requirement change whoever relies on it; see below |
| Every demoted rule has a stated cross-owner policy: who reconciles it, how late, and what readers see meanwhile | Well-formedness | Invalid without it (DM-B M6). Write the policy before the split |
| No proposed part can change state that decides another part's validity | Quality | If children jointly determine the parent's validity, the split merely exports consistency work (DM C32); [keep the cluster in one unit](entry-one-consistency-unit-per-invariant.md) instead |
| Observable behaviour is preserved, apart from any recorded delay in a demoted rule | Preservation | Replay each operation's scenarios before and after; name every reading that now lags |
| Every published whole-unit read stays offered under its contract, or its end or narrowing is recorded and authorised | Authority | Read the published read's contract: the operation, the response and the observation and timing it promised. Retiring the model that serves it is an implementation change while a replacement qualified to deliver that contract keeps the read offered, and the lag of a demoted rule is the other branch's. Ending or narrowing the read is a recorded requirement change whoever has moved; a model whose identity or access is itself published is tested as that published element |
| The unit's owner accepts the split and its messaging machinery | Authority | Messaging, retries, compensation and timers become the owner's to operate (DM C31) |

**Contraindications and alternatives.** If every rule tying the parts together
is a true invariant, splitting only moves the invariant to a cross-owner
protocol; [keep it in one consistency unit](entry-one-consistency-unit-per-invariant.md)
and address contention another way, such as
[split a numeric bound into shares](entry-split-a-numeric-bound-into-shares.md). If a demoted rule's immediate timing was published, the move is a
requirement change whoever relies on it today, and needs its owner's decision;
without that decision, [keep the coordination](entry-keep-the-coordination.md).

**Near miss.** A project-tracking unit holds a backlog item and its tasks.
Task updates conflict with item edits, so a designer splits each task into its
own unit and updates the item's "remaining hours" after the fact. But the
item's status is "done" exactly when every task is done, and reviewers accept
an item only when that holds. Tasks now jointly determine the item's validity,
and completing an item needs a protocol across units nobody has written. The
distinguishing fact is the jointly-determined-validity condition: the tasks
stay with the item, and the bulky task descriptions move out instead (Vernon
2011, part III, via DM-B M7).

**Forces.** Unrelated work stops conflicting, and each smaller unit holds only
what its true invariants need. The costs are messaging, timers or background
machinery to reconcile demoted rules, readings that are not up to date at all
times, and less convenient operations for clients (DM C31). Domain experts are
sometimes more comfortable with delayed consistency than developers (Vernon
2011, part II, via DM-A). The obligation moves to the cross-owner policy
rather than disappearing (synthesis row EK2.2: M).

## Application

1. List every rule the unit enforces, and every operation that can disturb
   each rule.
2. Classify each rule: a true invariant, which must hold at the end of each
   operation, or a rule that may lag.
3. For each rule that may lag and was published as holding at the end of each
   operation, record the requirement change below before continuing, whether or
   not any consumer outside the change is known.
4. Draw the smaller units so that each true invariant's state is in one unit,
   and check that no unit can change state that decides another's validity.
5. For each demoted rule, write the cross-owner policy: the reconciling party,
   the maximum delay, the mechanism, and what readers see in between.
6. Split the unit; units refer to each other by identity; build the
   reconciliation. Retire the read model only where a replacement qualified to
   deliver each published whole-unit read's contract keeps the read offered, or
   as the requirement record drops or narrows the read it serves.

**Transition (conditional field).** Stored records of the old unit are split
into the new units' records, and a read model assembled from the parts serves
the published whole-unit read. Retiring that model is an implementation change
while a qualified replacement, such as composing the read on demand from the
smaller owners, delivers the read's contract; its end condition is that
replacement's qualification. Ending or narrowing the read itself is the
requirement branch below: its end condition says when the owner may retire the
read, never whether a record is owed, since retiring it drops the read whoever
has moved. The published operations that span parts are kept, now
implemented by the reconciliation policy; their result being consistent at once
is the requirement branch below, whoever relied on it.

<a id="requirement-change"></a>
**Requirement change (conditional field).** Mandatory on the branch where a
demoted rule was published as holding at the end of each operation, and on the
branch where the move ends or narrows a published whole-unit read: its offer,
its response, or the observation and timing it promised. Retiring the model
that serves the read does not open the second branch while a replacement
qualified to deliver the same contract keeps the read offered; a model whose
identity or access is itself published is tested as that element. Each branch
is mandatory even when every consumer is inside the change, none is known, or
none relies on the rule's timing today, since the promise was published
whoever currently uses it. Where the rule was never published as holding at
the end of each operation, record that finding for that rule and, where every
published whole-unit read stays offered under its contract, leave the rest
empty. Keep the record with the campaign's requirement
record, apart from the decomposition work, so that the lag and a lost
whole-unit read do not pass for a simplification.

- **Current promise:** the rule as published, including its timing; the
  published whole-unit read and what it returns.
- **Proposed revision:** the rule with its maximum delay and what readers see
  meanwhile; the always-consistent timing is named as dropped, and the
  whole-unit read as dropped where it ends or narrows.
- **Classification:** whether immediate consistency, and the whole-unit read,
  are each a required user outcome, an external compatibility constraint, an
  incidental choice or a proposed revision (DM C58), and the evidence. A
  still-published timing or read needs its contract owner's decision even if
  labelled an incidental choice. Only an evidenced never-published incidental
  choice, or an authorised revision, lets this branch proceed. A never-published
  timing the unit was owed to deliver still needs its accounting and its
  owner's approval for a drop.
- **Affected consumers:** each known consumer of the rule or the whole-unit
  read, and whether the delayed reading or the assembled read meets its need;
  also any consumer the inventory cannot see, or the finding that none is known,
  which does not retract the promise.
- **Authorising owner:** the party who owns the published rule, and the
  recorded decision. The branch stays a proposal until that decision exists.
- **Alternatives that keep the promise:** keep the unit whole; keep the rule
  with a distributed transaction; or leave the design as it is. Register
  these before the revision is chosen.

## Result

**Contracts.** Each smaller unit keeps its true invariants at the end of each
of its operations. Demoted rules hold within their stated delay, reconciled by
their named party. Units refer to each other by identity. Where a demoted rule
was published, the requirement record names the dropped timing and who
authorised it.

**Preserved obligations.** Preserve each operation's observable behaviour,
apart from recorded delays and recorded drops of a published timing or read.

| Obligation | Disposition and discharger | Check |
|---|---|---|
| Keep each true invariant | Retained, by the unit that owns its state | Each operation's scenarios within the unit |
| Keep each demoted rule | Moved to the cross-owner policy, with its delay | Reconciliation scenarios, including failures and retries |
| Keep a published always-consistent timing | Kept by keeping the unit whole or the rule in a distributed transaction; dropped only on the requirement branch, on the owner's recorded authorisation, with no preservation credit, whoever relies on it | The published rule contracts and the requirement record, then the consumer inventory |
| Serve consumers reading the whole unit | Moved to a read model assembled from the parts, or to any replacement qualified to deliver the read's contract; the read ends or narrows only as dropped on the requirement branch, on the owner's recorded authorisation, whoever has moved | Readings compared, with lags named; the published reads and the requirement record |

**Costs and failure modes.** Messaging, retries, compensation and timers; a
reading that lags; less convenient client operations (DM C31). The split fails
when a demoted rule was in fact a true invariant, when no cross-owner policy
is written, and when parts jointly determine each other's validity.

## Check and recovery

Check **preservation** by replaying each operation's scenarios before and
after, and each reconciliation under message loss, duplication and delay.
These are proposed checks, not results.

Check **improvement** with the workload that caused the contention: do
unrelated updates now proceed without conflict? And with one recorded change
to a true invariant: does it touch only its unit? Falsifiers include a demoted
rule whose lag causes a user-visible error, a reconciliation that must lock
several units, conflicts that remain because a true invariant still spans
units, a rule published as holding at the end of each operation that was
demoted with no requirement record because no consumer outside the change is
known to rely on its timing, a published whole-unit read ended or narrowed once
consumers had moved, with no record, and a requirement record opened for a
retired read model whose read stays offered under its contract.

**Inverse/recovery.** [Regroup the invariant-bearing state](entry-one-consistency-unit-per-invariant.md)
into one unit, retire the reconciliation, and restore immediate consistency.
Stored records must be merged back. A dropped timing or whole-unit read returns
only as a new offer under its owner's decision; the requirement record stays.

## Relations

Targets without admitted entries are deliberately named, unlinked alternatives.

| Type | Target | Condition and reason |
|---|---|---|
| `alternative-to` | [Put each invariant's state in one consistency unit](entry-one-consistency-unit-per-invariant.md) | The rules tying the parts are true invariants, or parts jointly determine validity |
| `inverse-of` | [Put each invariant's state in one consistency unit](entry-one-consistency-unit-per-invariant.md) | The split exported consistency work; regroup the invariant-bearing state |
| `alternative-to` | [Split a numeric bound into shares](entry-split-a-numeric-bound-into-shares.md) | The contention comes from one numeric bound that must hold |
| `alternative-to` | [Keep the coordination: a real or faster distributed transaction](entry-keep-the-coordination.md) | The rule must stay immediate, and the commit latency is acceptable |
| `alternative-to` | [Weaken an over-specified interface promise](entry-weaken-an-over-specified-promise.md) | The demoted rule's timing is a published promise that its owner can weaken by a recorded decision |
| `alternative-to` | Baseline: leave as is | The contention is within the workload's bounds |
| `alternative-to` regroup | Keep the unit whole and accept its contention (unlinked) | Every rule is a true invariant, or the reconciliation costs more than the contention |

## Evidence

**Origin.** Adapted from the combined research's C31 transformation. The
routing predicate, preconditions, near miss, cases and field structure are our
synthesis. They are not quotations or claims that the cited authors endorsed
this entry. No source code, diagram or long passage is reproduced.

| Claim | Support and limits |
|---|---|
| Shrink an aggregate to its true invariants after re-identifying the transactional invariants; rules spanning aggregates are not up to date at all times; messaging, timers and background machinery are the cost | DM C31 and DM-A row 28: Vernon 2011, parts I–II (A; the example is fictitious). The catalogue-coordination register's CC-01 record quotes Vernon for the first and last claims (A; it gives Parts I and II and does not say which part holds each sentence): "When trying to discover the aggregates in a bounded context, we must understand the model's true invariants. Only with that knowledge can we determine which objects should be clustered into a given aggregate."; "limit the aggregate to just the root entity and a minimal number of attributes and/or value-typed properties."; the failing before-state, "the large cluster aggregate was designed with false invariants in mind, not real business rules.", for the route's false-invariant clause; and the cost, "Eventual consistency requires the use of some kind of out-of-band processing capability, such as messaging, timers, or background threads." The middle claim stays the surveys'. The same record's "weakening the invariant's consistency since the status can't be consistent by transaction" is consistent with the Costs' reading that lags, and no more |
| Splitting a shared invariant without a separate, stated cross-owner policy is invalid | DM-B M6 (practitioner example, Vernon 2011, part I). DM C31 marks A28 and B-M6 **shared (correlated)**: one source |
| The test of a true invariant; domain experts may accept delayed consistency | Vernon 2011, Part II, as the catalogue-coordination register's CC-03 quotes it (A): "ask whether it's the job of the user executing the use case to make the data consistent." This is evidence for the first precondition's existing question of who must make the state consistent, not a sufficient applicability test. The same record's "tolerate some time delay" is evidence for asking the domain about timing; it gives no maximum delay. DM-A previously reported both. CC-01's definition, "An invariant is a business rule that must always be consistent." (A), still supports classification between a true invariant and a rule that may lag. CC-03 records that other forces can leave the whose-job question inconclusive and that Vernon's Part III case ends unresolved; no reliability or automatic classification claim follows |
| A cross-owner policy has a reconciling party and operating costs; the policy does not disappear with the split | Vernon 2011, Part II, via the catalogue-coordination register's CC-03 (A), describes an event publisher, asynchronous subscribers in separate transactions, retries and compensation or reported failure for intervention. Consistent with the third precondition, Application step 5, the moved-rule obligation and the messaging/retry/compensation Costs, and no more. The record gives neither a maximum delay nor a guarantee that a retry limit or intervention achieves consistency within this entry's stated delay. **Recorded, not adopted:** making this example the mandatory policy, adding four fixed dischargers, prescribing IDDD chapter 10's capped exponential retry pacing, or treating a manual closure as removal of the rule. Those would change the mechanism, obligations or promises; this entry's policy must still qualify under all its existing conditions. Domain Events as a name is not an alias for shrinking a unit |
| A unit stripped bare fails to protect its true invariants | Vernon, as the register's CC-01 record quotes it: "At the other end of the spectrum we could strip all aggregates bare, and as a result fail to protect true invariants." (A). Evidence for the first contraindication, under which splitting a unit whose rules are all true invariants only moves the invariant to a cross-owner protocol. The register proposes Vernon's failure in both directions as a force. Its other half, a unit made "too large" for "compositional convenience", is consistent with the route's false-invariant clause, and no more, and this half is the contraindication, so no force is added |
| A project with no out-of-band mechanism cannot reconcile a demoted rule | Vernon, as the register's CC-01 record quotes it, after the cost sentence in the first row: "What if the project you are working on has no provision for any such mechanism?" (A). Consistent with the sixth precondition, under which the owner accepts the messaging machinery, and with the third precondition's mechanism, and no more: neither says what to do where no mechanism can be had. **Recorded, not adopted:** Vernon's mitigation, which keeps several units in one transaction under user-aggregate affinity because it "tends to prevent the violation of invariants and transactional collisions", as a contraindication with that alternative. It is an assertion with no case, and an alternative that keeps a transaction across the split units would be a new field. The nearest fields are the relation to kept coordination, which keeps the rule immediate across owners, and the regroup that keeps the unit whole. Vernon's other three reasons to break his rules are recorded in [one consistency unit per invariant](entry-one-consistency-unit-per-invariant.md), as exceptions to a rule of one unit per transaction that neither entry states |
| **Recorded, credited to no field:** one team's share of small units | Vernon's second-hand report, as the register's CC-01 record quotes it: "Niclas [Hedhman] reported that his team was able to design approximately 70% of all aggregates with just a root entity containing some value-typed properties." (A). It reports how small one team's units were, not that shrinking them paid or what the split cost, and no field rests on it |
| A split whose children jointly determine the parent's validity merely exports consistency work | DM C32 and DM-B M7 (Vernon 2011, part III); DM-A records the same case as C31's counterexample |
| The obligation moves to the cross-owner policy | Synthesis row EK2.2 (M) |
| The split is catalogued at the model and table scales | Context Mapper's AR-1 Split Aggregate by Entities requires that "The input aggregate must contain at least two entities", and afterwards "All entities become aggregate roots within their own aggregates" (full access). Its page names AR-6 Merge Aggregates as its inverse, which Kapferer 2019 reports is exact only when the original aggregates held one entity each. Ambler & Sadalage's Split Table: "Vertically split (e.g. by columns) an existing table into one or more tables" (intent and diagram, summary access). Via the catalogue-moves register, CM-20 (A) |
| Neither catalogue's trigger is this entry's, so neither supplies an alias | AR-1 applies where an aggregate "contains entities which exhibit an unsatisfying cohesiveness"; Split Table's intent states no trigger. Neither names a rule that may lag, contention or a cross-owner policy. Our reading: a split by entities gives each entity its own unit whatever rules tie them, so applying AR-1 discharges none of this entry's invariant preconditions |
| A split table's records are kept in step for a window, and the split is harder where access is widespread | Ambler & Sadalage's diagrams keep both tables synchronised by triggers until a stated drop date; Fowler & Sadalage 2016: "A more complex case is Split Table, particularly if the access to the table is spread widely across the application code." Via the catalogue-moves register, CM-20 (A). Supports the Transition field. Our reading: the trigger window is the database form of [expand, migrate and contract](entry-expand-migrate-contract.md) |
| No proposed part can change state that decides another part's validity; a rule that may lag has a stated cross-owner policy; a reading lags, and reconciliation needs machinery (the fourth precondition; the route's clauses on a rule that may lag and its policy, with the third precondition; the Costs): what three catalogues say of splitting a database that several services access. **Recorded, not adopted:** that split as this move, and the exceptions to it as contraindications | Neri et al. recommend splitting such a database where the services run separate logic over parts of it that do not overlap, and say that data replicated between the resulting databases then needs mechanisms for eventual consistency, introduced after the split (A; by the catalogue-smells register the review observed no remedy in a system). The register maps the remedy to this entry, on its own reading that no invariant spans the parts. The route's opening clause, one unit that serialises operations that the workload needs to run independently, is not shown. The condition is consistent with the fourth precondition, and no more: the source speaks of parts of a database, and of no validity. The cost is consistent with the route's clauses on a rule that may lag and on its stated policy, with the third precondition and with the Costs, and no more: replicated data that is made consistent in the end is under a rule that lags, but the source does not say that the rule was classified or what readers see meanwhile, and it has the mechanisms come after the split where this entry has the policy written before it. By our reading the remedy is as near [splitting an entity between contexts](entry-split-an-entity-between-contexts-sharing-its-identity.md), whose route has a copy that only one part's changes update, and [making ownership exclusive](entry-make-ownership-exclusive.md), which refuses a copy that must stay equal to its original. It is cited once, here, where the register maps it; a visible trade-off. Taibi, Lenarduzzi & Pahl give three solutions, for which the register quotes no condition: a database for each service, private tables for each in one database, or a private schema for each. They show no clause of a route and are credited to no field of this entry. **The exceptions to a split, read against the fields that keep the unit whole or count a cost of the split.** Tighilt et al. say that sharing eases deployment, increases performance and ensures the consistency of the data, and that a database for each service requires managing several database systems, queries across services and consistency among the databases (A; M by the register's grading of the catalogue). The *Interface Refactoring Catalog* warns of stale data with remote or replicated databases (A). The entry keeps the unit whole in these fields: the routing rationale, where one owner can serialise the operations within the bounds; the Boundary effect's regroup; the cell of the second precondition, for a published promise, and that of the fourth, for parts that jointly determine validity; the first contraindication, for its half that keeps rules that are all true invariants in one unit; the near miss, for the tasks; the Classification, Authorising-owner and Alternatives lines of the requirement record; the relation to one consistency unit as an alternative, the baseline relation and the regroup relation; and the contrast. It counts a cost of the split in these: the cells of the fifth precondition, for readings that now lag, and of the sixth, for the machinery that the owner must operate; the Forces; the read model of the Transition field; the obligations for a demoted rule, for a dropped timing and for consumers that read the whole unit; and the Costs. Left off both lists: the route, a failed clause of which can send a reader to another move; the cells of the first and third preconditions, which ask for work before the split; the second contraindication and the relations to shares, to kept coordination and to a weakened promise, which send a reader to another move; the falsifiers, which test the result; the recovery and the inverse relation, which undo the move; and the Agent premise. Stale data is consistent with the cost of a reading that lags, and consistency among the databases with the machinery of reconciliation, and no more: each speaks of databases, and of no rule that was demoted. Queries across services are credited to no field: they fit the less convenient client operations here no better than the joins that [single writer](entry-single-writer.md) moves into the application. Consistency kept by sharing is credited to no field; the nearest is the first contraindication, and the sentence names no rule. Easier deployment, performance and the management of several database systems are in no field. The register expects Neri et al. and Tighilt et al. to give a contraindication with its alternative. None is added: for consistency and for readings that lag the entry already has a field, a contraindication on deployment, performance or operation would be new, and neither source has an instance in which a split was made and should not have been. The register's proposals for this entry and two others, the shared database as a signal and the three remedies as a routing question, are recorded in [one consistency unit per invariant](entry-one-consistency-unit-per-invariant.md), as not adopted. The signals, the route, the preconditions, the contraindications and the near miss are unchanged. The evidence register's disposition for CS-20 has the quotations. Via the catalogue-smells register, CS-20 |
| The write-rate routing reading, the requirement branch with its keying on what was published rather than on which consumers rely on it, and the near-miss framing | New synthesis |
| This catalogue form improves selection or transfer | Hypothesis only; no application or comparative result for this entry |

The mechanism rests on one practitioner source, read by both surveys, with a
fictitious example. No first-hand post-mortem of an aggregate drawn too large,
and no quantitative study of revising aggregate boundaries, was found (DM-A,
gaps); the catalogue-coordination register's primary read found no source
that measures the effect of resizing a unit (its CC-01 record and §6). The move catalogues read by the catalogue-moves register add listings,
not evidence that the split pays.

**What each source preserves.** Vernon's split keeps each true invariant in
one unit and lets demoted rules lag under a stated policy (DM C31). Context
Mapper guarantees only that "the result is always a correct CML model which
compiles without errors", which is model validity; it does not check the rules
the aggregate enforced. A database refactoring keeps "both its behavioral and
informational semantics" (Ambler & Sadalage, ch. 1). This entry's preservation
precondition, with its recorded delays, is its own, and a tool that applies
AR-1 does not discharge it (catalogue-moves register §8.1; our reading).
The catalogue-smells register's record for CS-20 describes a smell and three
remedies for it, one of them a split, and states no preserved property.

**Mining provenance.** Exact material used: the repository surveys
`docs/research/decomposition-moves.md` §8.5 rows C31 and C32, §4.2 and §9;
`docs/research/decomposition-moves-a.md` row 28, its state-ownership paragraph
and its failed-first-decomposition table; and
`docs/research/decomposition-moves-b.md` M6, M7 and its aggregate-boundaries
worked change. Access is survey-mediated, not a fresh primary-source read.
Short quotations are the surveys' quotations of their sources.

The catalogue-moves merge used `docs/research/catalogue-moves-a.md` CM-20, §1
(access and licences), §4 (inverse pairs and duals) and §8.1. Its access was
full for Context Mapper's AR pages and summary for Ambler & Sadalage's intents
and diagrams and for Fowler & Sadalage 2016. The quotations are the
register's, which it checked against its saved source texts. Context Mapper's
documentation is MIT, but nothing here adapts its wording, and the database
book is summarise-only. The *Interface Refactoring Catalog*'s Extract and
Inline Information Holder, which it names as the API-level counterparts of
AR-1 and AR-6, are cited for CM-43.

The catalogue-smells merge used `docs/research/catalogue-smells-a.md` CS-20,
with the register's §1, §3.13, §4.8, §6 and §8.1. Its access was open for the
preprint of Neri et al.'s review, for the author version of Taibi, Lenarduzzi
& Pahl's taxonomy, for an author's copy of Tighilt et al.'s catalogue and
for the *Interface Refactoring Catalog*. Each is paraphrased here and none is
quoted or adapted; the quotations are in the evidence register's disposition
for CS-20. Shared Persistence names a situation, not this entry's mechanism,
so it gives no alias. The register files CS-20 under `split-invariant`, this
entry's route, and no route is added.

The catalogue-coordination merge used `docs/research/catalogue-coordination-a.md`
CC-01, with the register's §1, §4.2, §4.6, §5.2, §5.3, §6 and §8.1. That
register read Vernon's 2011 essays in full; they allow no derivatives and are
summarised here with short quotations. Wherever an evidence row above names
the register, its quotations are the register's checked quotations of Vernon.
Each other quotation is still the survey's, and its row says so. The
register's §4.6 row for the immediacy of a cross-unit rule is this entry's
requirement branch, and is read with CC-03. The record's proposals that were
not adopted, and the reasons, are in the evidence register's disposition for
CC-01.

The CC-03 editorial merge used the same register's candidate record and §1,
§4.1, §4.6, §5.3, §6 and §8.3. Its quotations of Vernon's Part II are
register-checked, not newly verified against a primary here; the register
also read Part III and the publisher's sample of IDDD chapter 10. VER and
IDDD remain summarise-only. Evans's reference (Aggregates and Domain Events,
pp. 13 and 16) and Helland 2007 (§3) are named supplementary reads; CC-03
quotes no Evans sentence for this entry, and Helland's enqueue sentence is
credited only to the outbox's atomic write. No source is adapted here. These
are correlated Vernon reports, not independent evidence or a trial. The
evidence register owns the remaining source/proposal dispositions. The
publication-scoping defect handed to its repair leaf is repaired in revision 2.

**Lifecycle/trial rationale.** Active after seed admission; untested because no
actual application of this entry has been recorded. Known uses of this exact
entry: none.

**Admission record.** Author: the commissioned seed session
`seed-consistency-boundaries-k148`. Admitter: the same session, acting under
the repository owner's scope grant for the seed catalogue
(`strategy-catalogue-k29`). Independence: **self-admitted** — author and
admitter are one session, so admission supplies no independent support.
Rationale: the full entry was read against the entry form; the `no` answer
follows because the move applies when one owner's serialisation exceeds the
bounds; the task-completion near miss tests the jointly-determined-validity
condition, and the requirement branch is scoped to a published demoted rule.
The evidence register holds the record. Author and admitter of revision 2: the
maintenance session `publication-scoping-consistency-reads-k551`, acting under
the repository owner's commission for the catalogue's maintenance leaves
(`catalogue-breadth-k20`), self-admitted in the same way. Author and admitter
of revision 3: `publication-scoping-consistency-reads-k568`, integrating review
`publication-scoping-consistency-reads-review-k567` under the same commission,
self-admitted in the same way.

**Revision record.** Substantive revision 3. Consumers identify this text by
its enclosing VCS commit or export digest. Revision 1 was the first admitted
text. Revision 2, by `publication-scoping-consistency-reads-k551`, repairs the
entry's requirement scoping under the guide's Conditional fields rule, which
`coordination-follow-up-owner-k375` forwarded from CC-03's reading. Changed as
a material claim: the branch no longer exempts a demoted rule when every
consumer is inside the change or none relies on its timing, since the promise
was published whoever currently uses it; the Authority precondition, the
opening paragraphs, the second contraindication, Application step 3, the
requirement paragraph with its Classification and Affected consumers bullets,
the Preserved obligations and their rows, the falsifiers and the
Inverse/recovery paragraph follow. The incidental-label sentence is replaced by
the contract owner's decision for any still-published timing. The Transition's
read model was kept only until consumers had moved, which let a published
whole-unit read retire on an empty inventory; it now says when the owner may
retire it, and the requirement field records that drop. The route, routing
answer, signals, near miss, contrast, relations other than the weakened-promise
condition's wording, and source rows are unchanged, and no quotation was added.
Revision 1 had no recorded application, so no exposure is carried. Revision 3,
by `publication-scoping-consistency-reads-k568` integrating review
`publication-scoping-consistency-reads-review-k567` F1 and F2, keys the second
branch on a published whole-unit read's ending or narrowing rather than on the
retirement of the model that serves it, so a replacement qualified to deliver
the same contract keeps the read offered and opens no record, and carries that
branch into the introduction's preservation claim and a new Authority row.
Changed as a material claim: the introduction, a whole-unit-read Authority
precondition, Application step 6, the Transition, the requirement paragraph and
its Proposed revision bullet, the whole-unit-read obligation row, the falsifiers
and the positive case follow. The route, routing answer, signals, near miss,
contrast, relations and source rows are unchanged, and no quotation was added.
Revision 2 had no recorded application, so no exposure is carried. Before
revision 2, an editorial
change by `seed-operation-restructuring-k152` linked the now-admitted shares
alternative (DM C38); no claim changed. An editorial change by
`seed-transactional-coordination-k153` linked the now-admitted
keep-the-coordination (DM C41) alternative; no claim changed. An editorial change by `worked-examples-k30` named the worked example in Examples; no claim changed. An editorial change by `moves-invariants-and-effects-k198` merged the catalogue-moves register's CM-20 split side as evidence, with no alias, and stated what each source preserves. No claim changed.
An editorial change by `smells-invariants-k329` recorded, from the
catalogue-smells register's CS-20, the split of a database that several
services access as not adopted as this move. Its condition is consistent
with the fourth precondition, and its cost with the route's clauses on a
rule that may lag, the third precondition and the Costs, and no more. The
record's exceptions to a split are read against two lists of the fields that
keep the unit whole or count a cost of the split. No alias, signal,
contraindication, route or relation was added. No claim changed.
An editorial change by `coordination-consistency-units-k363` merged the
catalogue-coordination register's CC-01 as an evidence upgrade. The first and
true-invariant rows now say what the register quotes of Vernon, and three rows
were added: the bare unit, for the first contraindication; the missing
out-of-band mechanism, consistent with the third and sixth preconditions; and
one team's figure, credited to no field. Vernon's two-sided failure as a force
and user-aggregate affinity as an alternative are recorded as not adopted. The
provenance now says what that register read. No alias, signal, precondition,
contraindication, cost, obligation row, route or relation was added. No claim
changed.

An editorial change by `coordination-follow-up-owner-k375` merged CC-03 as
evidence for the existing ownership question, domain timing enquiry,
cross-owner policy and its machinery costs. The ownership heuristic's limits
are explicit. No alias, route, precondition, mechanism, obligation, promise,
check or example changed; the original substantive admission remains current.

**Agent premise.** The source's argument concerns human teams sizing aggregates
by domain alignment. An agent-friendly size is an additional criterion, not
permission to drop an invariant (DM-B M6); an agent may find a larger
invariant-bearing unit easier than several small units whose composition
protocol it must invent (DM-B). Both are hypotheses for the trials, not
documented evidence.

## Examples

**Invented positive case.** A shared-document service keeps each workspace as
one unit: its documents, its member list and a "total storage used" figure.
Edits to different documents conflict because the storage total must be
updated in the same step. The total is shown on a settings page and checked
nightly against a quota; nobody needs it exact after each edit. Split each
document into its own unit, keep the member list in the workspace unit, and
recompute the total from document sizes within a minute. Record the settings
page's lag; the total's published contract never promised an exact figure, and
the whole-workspace read stays offered, now assembled from the parts, so
nothing published is dropped. Had it promised one, the lag would be a drop to
record even if nobody outside the change read the page; and withdrawing the
whole-workspace read would be a drop whichever clients had moved to part reads.

**Invented contrast.** A warehouse unit holds a bin's stock count and its
reservations, and reservation updates conflict under load. A designer proposes
splitting reservations out and reconciling the count later. But "reserved
never exceeds stock" must hold when each reservation is made, or an order is
promised stock that does not exist. Unlike the near miss, no child decides a
parent's status; here the rule itself is a true invariant, so the
false-invariant condition fails. Keep the bin as one unit, or split its stock
into shares.

**Worked example.** The skill's `references/example-entangled-design.md` replays Vernon's refused Task split as a contrasting case, where this entry fails qualification and the concern is reframed. It is a replay, not an application record, and leaves this entry untested.
