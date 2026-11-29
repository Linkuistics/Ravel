---
id: coordinate-only-the-non-confluent-pairs
substantive-revision: 6
title: Coordinate only the operation–invariant pairs that are not confluent (invariant confluence analysis)
kind: re-conception
entanglements: [step-coordination, split-invariant]
origin: adapted
lifecycle: active
trial: untested
admission: self-admitted
aliases: [invariant confluence, I-confluence analysis, classify operation–invariant pairs, table of operations against invariants, coordination avoidance]
conditional: [transition, requirement]
---

# Coordinate only the non-confluent operation–invariant pairs

Adapted from row C39 of the combined decomposition-moves survey (DM:
`docs/research/decomposition-moves.md` in the Grove repository) and row D16 of
the combined compositional-reasoning survey (CR:
`docs/research/compositional-reasoning.md`). The synthesis carries them as row
EK3.1. The cases below are invented; they are neither executions nor results.
Selection comes first: read the route for your tag, its preconditions and the
near miss before the application. The [guide](guide.md) owns the vocabulary,
questions and counter-move rules this entry answers to.

Several units, such as replicas, partitions or services, each accept
operations on shared data, and today either every operation coordinates with
the others or none does. The move writes a table of every operation against
every invariant and asks, pair by pair, whether independently accepted
operations, once their results are merged, can still violate the invariant.
A pair that cannot is confluent and needs no coordination; only the pairs that
are not confluent pay for it. The result is exact where it applies: invariant
confluence is "a necessary and sufficient condition for safe,
coordination-free execution" (Bailis et al. 2014, via DM-A §1.3). What it
establishes is that such an execution exists. "I-confluence ensures that a
coordination-free implementation exists."; it does not make the implementation
one, since "using locking would not be coordination-free" (Bailis et al.
2014, via the catalogue-coordination register, CC-11). The classification
holds for the merge the paper assumes, one that is commutative, associative
and idempotent.

The move is only as safe as its invariant list. Coordination keeps invariants
"even when the designer does not know what they are"; without it, designers
"must be explicit about all the invariants, which is both challenging and
prone to error" (Brewer 2012, via DM-A §1.3). An invariant left off the table
is not checked by it, and confluence is "undecidable in general" (Whittaker &
Hellerstein 2018, via DM-A §1.3), so some pairs stay unclassified. This entry
records operation restatements that make a pair confluent. Other
`step-coordination` `no` entries can remove within-phase ordering without
establishing confluence under this entry's merge, so they need not use this table.

## Selection

**Entanglement.** An invented multi-region booking service coordinates every
write across regions, so a region cut off from the others stops accepting
bookings. The team knows that "a room is never double-booked" needs agreement,
but nobody has listed which of the other rules do, so every operation pays for
the one rule that needs it.

### Route: step-coordination

**Choose when:** Operations on shared data are ordered or agreed across units;
the promise that callers rely on is a set of invariants over that data, not
the order of the operations themselves; every invariant can be written down;
and the coordination has a named cost that fails a requirement, such as
availability during a partition or latency. Check
[the preconditions](#conditions), especially the complete-list condition and
the unclassified-pair condition.

**Predicate origin:** adapted. **Evidence:** [Evidence](#evidence), mechanism
claim. The table and the pair-by-pair classification are DM C39 (Brewer 2012;
Bailis et al. 2014); the residue's coordination and the complete-list
obligation are CR D16.

**Routing answer:** no.
**Question revision:** 1.
**Routing rationale:** the `step-coordination` question asks whether the
ordering or agreement is required by the external promise. The move applies to
the operations for which it is not: a confluent pair needs no agreement to
keep the promise. The table is also how a reader whose answer is `unknown`
settles it pair by pair; pairs that come out `yes` keep their coordination,
and the yes-stream entries apply to them.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

### Route: split-invariant

**Choose when:** An invariant constrains data that several units update; a
required availability or latency bound forbids routing every threatening
operation through one owner; and the invariant and operations can be written
precisely enough to classify each pair. Check [the preconditions](#conditions).

**Predicate origin:** adapted. **Evidence:** [Evidence](#evidence), mechanism
claim; the distinction between the operation and the invariant as what decides
confluence is Bailis et al.'s, via DM-A §1.3.

**Routing answer:** no.
**Question revision:** 2.
**Routing rationale:** the `split-invariant` question asks whether one owner
can serialise every invariant-threatening operation within the required
resource bounds. Where it can, a single owner is the simpler answer and the
yes-stream entries apply. Where it cannot, the table finds the operations that
threaten no invariant under merge and lets them run without that owner,
leaving only the non-confluent residue to serialise, partition or escrow.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

**Boundary effect:** none. The units that accept operations already exist, and
each keeps its responsibilities. The move changes which of their operations
must agree before completing; it separates no responsibility from its current
owner, so the current-unit regroup counter-move is not owed.

<a id="conditions"></a>
### Conditions and route scope

Conditions below apply to both routes.

**Signals:**

- `step-coordination`: every operation on some data takes a global lock,
  consensus round or cross-region transaction, and nobody can say which rule
  that protects.
- `step-coordination`: a partition or a slow peer stops operations that touch
  no rule the peer could break.
- `split-invariant`: invariants are enforced by application checks that read
  and then write, such as a uniqueness check before an insert, and concurrent
  requests break them. Checks of this kind were "almost worthless in
  preventing integrity errors" under 64 concurrent processes (Bailis et al.
  2015, via DM-A §1.3).

| Precondition | Type | Evidence needed; enabling work if absent |
|---|---|---|
| Every invariant the data must keep is written down, including those that serial execution keeps implicitly | Well-formedness | List them from specifications, schema constraints, tests and consumer expectations. An invariant missing from the list is unprotected once its operations stop coordinating. An incomplete list leaves the move inapplicable |
| Every operation on the data is listed, with its effect | Well-formedness | Trace the writes. An unlisted operation is not classified and must keep coordinating |
| The merge of independently accepted results is defined, and is commutative, associative and idempotent | Well-formedness | State how two units' results combine, such as set union or a stated conflict rule, and show that the order and the repetition of merges do not change the result; the theorem assumes such a merge. Confluence is a property of the operation, the invariant and the merge together. A merge without these properties leaves the classification unsupported |
| The implementation exposes invariant-valid merged states, not fractured related writes | Preservation | IC's inherited model assumes atomically visible merges. Qualify actual writer/publication and reader behaviour, including partial arrival, against every listed invariant; a whole-state confluence argument does not establish those observations. [Atomic visibility](entry-publish-related-writes-with-atomic-visibility.md) is a possible discharger only under its complete predicate and runtime qualifications; neither its name nor RAMP qualifies an implementation. Missing visibility evidence keeps the coordinated path |
| Each pair is classified confluent, not confluent, or unclassified, with the argument | Well-formedness | Classify by argument or by a check. Confluence is undecidable in general; an unclassified pair keeps its coordination |
| The promise is the invariants, not the order of the operations | Preservation | Name each consumer's need. A consumer that relies on seeing operations in one global order has an ordering promise, which the move does not remove |
| Each published read promised no more than a unit's local state between merges, or keeps a coordinated path | Preservation | Name each read and read its published contract for the freshness it promised, not whether its known readers would tolerate local state; a read that promised one agreed current state takes the [requirement change](#requirement-change) branch whoever reads it. A read that needs only the writes of its own session can be served by routing that session to the same unit each time (stickiness), with no coordination between sessions, while the session can reach that unit. When it cannot, routing alone does not return the session's writes: the read waits, fails or is served without them. Where that outcome changes one a published promise fixes (a successful read without the writes, where every successful read was promised its session's writes, or a wait or failure, where the read was promised to succeed), or where a read promised one agreed current state, it takes the [requirement change](#requirement-change) branch |
| The coordination removed was failing a named requirement | Quality | Name the bound, such as availability during a partition or latency. Without one, the table costs the invariant list and buys nothing |
| Serving reads from local state is authorised | Authority | Where a published read promised one agreed current state, the owner decides, and the [requirement change record](#requirement-change) is completed first |

**Contraindications and alternatives.** If the invariants cannot all be
written, [keep the coordination](entry-keep-the-coordination.md): a consistent system keeps invariants the
designer never named, and this move gives that protection up. If one owner can
serialise every threatening operation within the bounds, prefer
[give each datum a single writer](entry-single-writer.md) or
[one consistency unit per invariant](entry-one-consistency-unit-per-invariant.md).
If a pair is not confluent, change the operation so that it is:
[make updates commute](entry-make-updates-commute.md),
[use a convergent replicated data type](entry-use-a-convergent-replicated-data-type.md)
or [accumulate, then coordinate once](entry-accumulate-then-coordinate-once.md).
If the pair is a numeric bound,
[split it into shares](entry-split-a-numeric-bound-into-shares.md). If a
stronger condition that each unit checks alone would imply the pair's
invariant, [strengthen it into local invariants that imply
it](entry-strengthen-a-cross-owner-invariant-into-local-ones.md). If the pair is
a specific identity the promise need not name, weaken the promise with
[weaken an over-specified promise](entry-weaken-an-over-specified-promise.md).
A merged counter that commutes still needs a separate argument that its bound
holds (DM-B, via DM C39).

**Near miss.** An invented single-site clinic scheduling service runs every
write in one serialisable database transaction, and a designer proposes an
operation–invariant table to "reduce coordination". It looks like the
entanglement: operations are ordered across concurrent requests. But the
clinic has one site, no availability requirement during a network partition
and no latency complaint. The distinguishing fact is the named-cost (quality)
condition: the coordination fails no requirement, so the table would cost the
full invariant list and relieve nothing.

**Forces.** The table replaces a blanket rule with a pair-by-pair one, and
only the pairs that need agreement pay for it; in one benchmark, "ten of twelve
of TPC-C's invariants are I-confluent" (Bailis et al. 2014, via the register,
CC-11; earlier reported by DM-A §1.3). Against that, every invariant must be written, an omission is silent, some
pairs cannot be classified, and the result holds only under the paper's
definitions of availability and convergence (CR-B, via CR §4.9). The CALM
theorem states the same boundary for programs: consistent coordination-free
implementations exist exactly for programs expressible in monotonic logic, but
it "falls short of being a constructive result" (Hellerstein & Alvaro 2020, via
DM-A §1.3).

## Application

1. List every invariant the data must keep, including those serial execution
   keeps without anyone naming them; record where each came from.
2. List every operation, its effect and how two units' results merge, and
   show that the merge is commutative, associative and idempotent.
3. Build the table: for each operation and invariant, classify the pair as
   confluent, not confluent or unclassified, with the argument.
4. Give each non-confluent or unclassified pair its coordination: keep it, or
   change the operation with one of the entries under
   [Relations](#relations) and reclassify.
5. Remove coordination from one confluent operation at a time, from its
   implementation as well as its classification: a lock or an agreement left
   in place keeps the coordination. Qualify exposed merged states under the
   visibility precondition before removing protection. Replay concurrent and
   partitioned scenarios against every listed invariant.
6. Record the table, the merge rule and each published read's promised
   freshness with the design;
   route by session each read that needs only its own session's writes, and
   record what that read does when the session's unit is unreachable.

**Transition (conditional field).** Where the running system coordinates every
operation, remove coordination one confluent operation at a time, and keep the
old path available until its scenarios pass. Where stored data may already
violate an invariant the list has just named, check and repair it before that
invariant's operations stop coordinating. A read that relies on its own
session's writes is routed by session before the operations it reads stop
coordinating. A published read that promised one agreed current state keeps its
coordinated path whoever reads it now, and a session read whose published
promise the unreachable-unit outcome would change keeps the coordinated path,
until the requirement record for its branch is complete.

<a id="requirement-change"></a>
**Requirement change (conditional field).** Mandatory on two branches. On the
local-read branch, a published read promised one agreed current state of the
data, and a unit that no longer coordinates serves it from its own state before
merge. On the session-unit branch, a published promise fixes what a session's read
does with its own writes, and the read's outcome while the unit holding them
is unreachable changes that outcome: a successful read without those writes,
where every successful read was promised them, or a wait or failure, where the
read was promised to succeed. Waiting or failing under a promise that names
only the writes keeps it, and is not this branch. Each branch is mandatory even
when every known reader is inside the change or none is known, and even when
every known reader would tolerate a unit's local state, since the promise was
published whoever currently uses it or notices. Where a read's published
contract itself permits a unit's local state, so it never promised the agreed
state, and no session read's unreachable-unit outcome changes a published
one, or the read keeps a coordinated path, record that finding for that read
instead and leave the rest empty. Keep
the record with the campaign's requirement record, apart from the
decomposition work, so that divergent reads do not pass for a simplification.

- **Current promise:** the published read and the agreement it promised; on
  the session-unit branch, the session's writes in every successful read, its
  success while its unit is unreachable, or both, as published.
- **Proposed revision:** the read returns the serving unit's state, which may
  lack other units' operations until they merge; on the session-unit branch,
  the read, while its unit is unreachable, succeeds without the session's
  writes, or waits or fails.
- **Classification:** whether the promise this branch drops, the agreed read
  or the session promise the outcome changes, is a required user outcome, an
  external compatibility constraint, an incidental choice or a proposed
  revision (DM C58), with the evidence. A still-published read or session
  promise needs its contract owner's decision even if labelled an incidental
  choice. Only an evidenced never-published incidental choice, or an authorised
  revision, lets this branch proceed. A never-published outcome the data was
  owed to deliver still needs its accounting and its owner's approval for a
  drop.
- **Affected consumers:** each reader that relied on the agreed state, or on
  the session promise that the outcome changes; also any whose use the
  inventory cannot see, or the finding that none is known, which does not
  retract the promise.
- **Authorising owner:** the party who owns the published contract, and the
  recorded decision. The branch stays a proposal until it exists.
- **Alternatives that keep the promise:** serve that read through a
  coordinated path; or leave the design as it is.

## Result

**Contracts.** A written table of operations against invariants, with each
pair classified and argued. The classification shows that a
coordination-free implementation of a confluent pair exists; the
implementation built is one only where it takes no lock or agreement for that
pair. Confluent operations then complete on one unit without agreement, and
the stated merge keeps every listed invariant. Non-confluent and unclassified
pairs keep coordination. A session whose reads need its own writes is routed
to the unit that holds them, and is served with them only while it can reach
that unit.

**Preserved obligations.** Preserve every listed invariant and each consumer's
needed outcome.

| Obligation | Disposition and discharger | Check |
|---|---|---|
| Keep each listed invariant under concurrency | Moved from blanket coordination to the merge, for confluent pairs; kept by coordination for the rest | Concurrent and partitioned scenarios replayed against every listed invariant |
| Keep invariants nobody listed | Dropped: serial execution kept them implicitly, and the table does not | The list's provenance; the move is inapplicable until the list is complete |
| Write and maintain the invariant list and table | Created, with the designer; each new operation or invariant adds a row or column | The table is current for every listed operation |
| Keep a bound on a merged value, such as a counter's limit | Kept by coordination or by a separate argument; commuting alone does not keep it | The bound's argument, named per pair |
| Let a session read its own writes | Moved from coordination to session routing (stickiness), for reads that need only their own session's writes, while the session can reach its unit. A published promise whose outcome the read changes while that unit is unreachable, the writes in every successful read or the read's success, is dropped on the session-unit branch, on the owner's recorded authorisation, with no preservation credit | A session's read after its own write, with the other units partitioned away, returns that write. With the session's own unit made unreachable, the read's outcome is recorded and compared with the published promise: a success without the write against a promise of the writes, or a wait or failure against a promise of success, has its requirement record |
| Read one agreed current state | Kept through a coordinated read; dropped on the local-read branch, on the owner's recorded authorisation, with no preservation credit, whether or not a known reader remains | The published read contract and the requirement record; the reader inventory scopes who is affected, not whether a record is owed |

**Costs and failure modes.** The invariant list and table, and their upkeep;
unclassified pairs; readers that see a unit's local state; sessions that must
stay with their unit, whose reads wait, fail or lack their writes when it is
unreachable; and a result that holds only under the paper's model of
availability and convergence. The move fails where an invariant is missing
from the list, where a merge rule is not what the implementation does, where
the implementation of a confluent operation still coordinates, as a lock does,
and where an omitted application requirement
makes the analysed invariants the wrong ones (CR-B, via CR D16).

## Check and recovery

Check **preservation** by replaying concurrent and partitioned scenarios for
each operation that no longer coordinates, checking every listed invariant
after merge, and comparing each consumer's outcome with the coordinated
design. These are proposed checks, not results.

Check **improvement** with one recorded change: partition one unit from the
others. Do confluent operations still complete there, and do only the
non-confluent and unclassified pairs wait? Falsifiers include an invariant found broken after a
merge, a new operation added with no row in the table, a confluent operation
recorded as no longer coordinating that still waits on another unit under the
partition, coordination kept
on a confluent pair "to be safe" with no named reason, and a published read
served from a unit's local state with no requirement record because every
known reader tolerated it.

**Inverse/recovery.** Restore coordination for the affected operation, or for
all of them. A broken invariant found after the fact needs its own repair of
the data.

## Relations

Targets without admitted entries are deliberately named, unlinked alternatives.

| Type | Target | Condition and reason |
|---|---|---|
| `enables` | [Make updates commute](entry-make-updates-commute.md) | The table names a non-confluent overwrite or order-dependent aggregate that deltas or a combiner could make confluent |
| `enables` | [Use a convergent replicated data type](entry-use-a-convergent-replicated-data-type.md) | The table names replicated data whose operations could commute under a known type's merge |
| `enables` | [Accumulate, then coordinate once](entry-accumulate-then-coordinate-once.md) | The table names deletes or overwrites whose ordering matters only at one late point |
| `enables` | [Split a numeric bound into shares](entry-split-a-numeric-bound-into-shares.md) | The table names a non-confluent numeric bound |
| `enables` | [Strengthen a cross-owner invariant into local invariants that imply it](entry-strengthen-a-cross-owner-invariant-into-local-ones.md) | The table names a non-confluent pair whose invariant a stronger condition at each unit could imply, such as uniqueness of values the units choose, or a graph's shape |
| `alternative-to` | [Give each datum a single writer](entry-single-writer.md) | One context can serialise every threatening operation within the bounds |
| `alternative-to` | [Weaken an over-specified promise](entry-weaken-an-over-specified-promise.md) | A non-confluent pair exists only because the promise names a specific value, order or identity no consumer needs, and that entry's own recorded owner decision revises the promise |
| `alternative-to` | [Keep the coordination: a real or faster distributed transaction](entry-keep-the-coordination.md) | The invariants cannot all be written, or developer effort against eventual consistency outweighs the latency cost |
| `alternative-to` | Baseline: leave as is | The coordination fails no requirement |

## Evidence

**Origin.** Adapted from the combined research's C39 transformation and D16
design choice. The routing predicates, preconditions, near miss, cases and
field structure are our synthesis. They are not quotations or claims that the
cited authors endorsed this entry. No source code, diagram or long passage is
reproduced.

| Claim | Support and limits |
|---|---|
| Invariant confluence is necessary and sufficient for coordination-free execution of the specified invariant and transaction set | DM C39; CR D16 and CR §4.9: Bailis et al. 2014 (T), read by DM-A, DM-B, CR-A and CR-B from the same paper. Shared, so the surveys' agreement is correlated. Scope: the paper's definitions of availability and convergence (CR-B). The register's full read of the paper (CC-11) holds no quotation of the necessary-and-sufficient wording, so this row stays the surveys' |
| The theorem holds for a commutative, associative and idempotent merge and for transactions known in advance, and it establishes that a coordination-free implementation exists, not that the one built is (the merge precondition, the operation-list precondition, the opening paragraphs, the Contracts, Application steps 2 and 5, the Costs and a falsifier) | Bailis et al. 2014 (T: the theorem and its claims, with proofs not mechanised): "we assume this merge operator is commutative, associative, and idempotent"; "For now, we assume transactions are known in advance"; "I-confluence ensures that a coordination-free implementation exists."; and "simply because these invariants are I-confluent does not mean that all execution strategies will scale well: for example, using locking would not be coordination-free." Via the register, CC-11. The merge assumption narrows the merge precondition, and the existence sentence the Contracts and the implementation clauses (revision 2). The known-transactions assumption is the operation-list precondition, which revision 1 already stated |
| The pair of operation and invariant decides confluence; some pairs need coordination | DM-A §1.3 (Bailis et al. 2014): uniqueness when inserting a chosen value, auto-increment identities and foreign keys under deletion need it; foreign keys under insertion, secondary indexes and materialised views do not. The register's reading of IC's Table 2 (§5), sixteen pairs with their claims, agrees and adds pairs: equality and inequality on a record, a lower bound under increment, an upper bound under decrement and containment in a set, list or map are confluent; a lower bound under decrement, an upper bound under increment and an exact size under mutation are not. That reading is the register's paraphrase, not a quotation, and it cites the table rather than the appendix's Claims 5 and 11, whose slips the register records (§4.12). FERAL (Bailis et al. 2015, M: 67 Rails applications) measured where the applications' own validations lose confluence: "Under insertions, 86.9% of built-in validation occurrences as I-confluent. Under deletions, only 36.6% of occurrences are I-confluent." Via the register, CC-11. The register notes that the paper gives a second share, with denominators it does not explain (§4.12); the figures are one paper's counts under its own classification |
| The table of operations against invariants, and its cost | Brewer 2012 (A), quoted in DM-A §1.3. The register holds no quotation of Brewer; the next row gives the primary's own statement of the cost |
| The move is only as safe as its invariant list and its operation list, and where either may be incomplete the coordination is kept (the complete-list and operation-list preconditions, the dropped-invariants obligation row, the keep-the-coordination contraindication and the contrast) | Bailis et al. 2014: "Our techniques are predicated on the ability to correctly and completely specify invariants and inspect user transactions"; "If invariants are incorrectly or incompletely specified, an I-confluent database system may violate application-level correctness."; and "If users cannot guarantee the correctness and completeness of their invariants and operations, they should opt for a more conservative analysis or mechanism such as employing serializable transactions." Of the benchmarks in its own case study: "It is possible (even likely) that these benchmarks are underspecified". Via the register, CC-11. These state fields the entry already has, and add none. No study measures how often invariant lists are complete in practice; the paper calls "the further study of real-world invariants" a "necessary area for future investigation" (via the register, CC-11) |
| Confluence is undecidable in general | Whittaker & Hellerstein 2018 (T), quoted in DM-A §1.3. The register holds no quotation of it. Whittaker & Hellerstein add that "to date, the task of identifying whether or not an object actually is invariant confluent has remained an exercise in human proof generation." and Bailis et al. 2014 that a labelling can be sound without being complete: "Any pairs labeled as I-confluent can be marked as safe, while, for soundness (but not completeness), any unrecognized operations or invariants can be flagged as potentially non-I-confluent." Via the register, CC-11. Both are consistent with the classification precondition and the unclassified pair that keeps its coordination, and no more. The labelling and the interactive checker are instruments that the register's §5.1 assigns to this entry's check; its closing slice disposes of them |
| Coordination-free consistent programs are exactly the monotonic ones; not constructive | CALM: Hellerstein & Alvaro 2020 (A, restating Ameloot et al. 2013, T), via DM-A §1.3 and CR-A §5.1. Independent of Bailis. The register holds the constructive-limit sentence in its CC-14 record, not in CC-11, so the row stays the surveys' here |
| Application checks that read then write break under concurrency | Bailis et al. 2015 (M/X, 67 Rails applications), via DM-A §1.3. Supports the signal only. The register's record adds the paper's stress test, in which an application-level uniqueness check let duplicates through, "the microbenchmark duplicate count remains below 700", while a database index gave "we observed no duplicates" (via the register, CC-11). Still the signal only. The register holds no quotation of the 64-process sentence, which stays DM-A's |
| A merged counter still needs a separate bound argument | DM-B's tension paragraph (Bailis et al. and the author's exposition), via DM C39 |
| An omitted application requirement invalidates the result's relevance | CR-B, via CR D16 |
| A read that needs recency needs coordination, and per-session guarantees do not, given a session that stays with its replicas (the freshness precondition, the requirement branch, the two read obligation rows, Application step 6, the Transition and the Costs) | Bailis et al. 2014: "it is well known that recency guarantees are unachievable with transactional availability [9, 22, 29]. Thus, if application reads face these requirements, coordination is required." On sessions, which must keep affinity, or stickiness, with a given set of replicas: "These guarantees are also expressible in the I-confluence model and do not require coordination between different users' or sessions' transactions." Via the register, CC-11. The recency sentence is evidence for the freshness precondition and the agreed-read obligation row, which already keep such a read coordinated or send it to the requirement branch; no separate contraindication is added. The session sentence is adopted as the stickiness clauses and the session obligation row (revision 2). The record does not list the session guarantees; a read of the session's own writes is our reading of the class. The sentence's affinity is the condition that the session reaches its replicas; what the read does when it cannot, and the session-unit branch for a promise whose outcome that changes, are our reading (revisions 3 and 4) |
| Where the pairs were classified, most needed no coordination, and one prototype gained throughput (the Forces) | Bailis et al. 2014 (T+X): "ten of twelve of TPC-C's invariants are I-confluent under the workload transactions and, more importantly, compliant TPC-C can be implemented without any synchronous coordination across servers." Whittaker & Hellerstein, on their own prototype (X): "10x to 100x more throughput than linearizable replication for low-coordination workloads". Via the register, CC-11. One group's benchmark and prototypes, with no comparison against another design method. CC-13's implementation case is accounted for in the next row |
| Classification distinguishes the coordination-free remainder from retained ID-assignment coordination (Application steps 3 and 5 and the retained-coordination contract) | Bailis et al. 2014, §6.1, Avoiding New-Order Coordination, via register CC-13: T for the classification claim, "only the ID assignment operation is non-I-confluent; the remainder of the operations in the transaction can execute coordination-free." The source describes how New-Order can use a temporary unique non-sequential ID for RAMP updates, then atomically increment the district's counter for a sequential ID and record the mapping in a lookup table before commit. The register does not locate that table's owner or establish that the prototype executed this exact technique. Reads join through the mapping; the benchmark's sequential-ID requirement is kept. X applies to the reported less-than-0.2% prototype lock-wait figure, the same measurement counted under CC-06 and in [atomic visibility's Evidence](entry-publish-related-writes-with-atomic-visibility.md#evidence), not a second experiment. One author-chosen benchmark, no second case or design-method comparison. The technique supports no general temporary-identity, failure-safe commit, reader-transparency or contention-reduction protocol; map/join and qualified visibility duties remain. No growing-set restatement is established, so accumulation's full predicate is unsupported |
| A non-confluent pair can be made confluent by restating its operation, and each restatement gives something up (the contraindication that sends such a pair to change the operation, and Application step 4) | Four restatements, via the register, CC-12. Bailis et al. 2014 distinguish "grant this record this specific, unique ID" from "grant this record some unique ID", and call the difference subtle (T). Hellerstein & Alvaro: "an immutable variable is a simple monotonic pattern: it transitions from being undefined to its final value, and never goes back.", with the cost that assignment "makes it extremely hard to take advantage of the CALM theorem to analyze systems written in traditional imperative languages!" (A). Shapiro et al.: "tag each added element uniquely, without exposing the unique tags in the interface. When removing an element, all associated unique tags observed at the source replica are removed, and only those." (T). Our reading: the system-chosen value is the specific-identity case the contraindication sends to weakening the promise, which drops the caller's choice and carries that entry's requirement record; the set-once value is monotonic for one assignment, but two units that each set the same variable once, to different values, hold both after merge, so it makes the pair confluent only where one unit assigns the variable or concurrent assignments agree; otherwise choosing the value needs a stated rule, or the late decision that accumulating, then coordinating once, requires, with its known contributors and late point, and the quotation states none of these conditions; and the tagged insertions are a set with a stated add–remove rule, the convergent type's first precondition, which drops a removal's effect on additions it did not observe, an outcome that entry's merge-outcome precondition and requirement field govern. Bailis et al. also hold that "the CRDT OR-Set does not—by itself— enforce invariants" (register §4.11), which is why step 4 reclassifies the pair. The fourth restatement, cascading a delete to the records that reference it (IC's Table 2), drops the survival of a record inserted concurrently with the delete (the register's reading, §4.6). No admitted entry carries it, and this entry does not prescribe it |
| The routing answers, near miss, boundary effect and local-read branch | New synthesis |
| Qualifying actual merge/publication observations, with the conditional atomic-visibility referral | Authored implementation qualification, informed by CC-06 and the admitted atomic-visibility entry's IC model/implementation account. Its complete predicate and protocol remain separate; no new runtime proof or experiment is supplied |
| This catalogue form improves selection or transfer | Hypothesis only; no application or comparative result for this entry |

**Mining provenance.** Exact material used: the repository surveys
`docs/research/decomposition-moves.md` §8.5 row C39;
`docs/research/decomposition-moves-a.md` §1.3's coordination paragraphs and
row 34 (§7.5); `docs/research/decomposition-moves-b.md` row M14 and its tension
paragraph on coordination avoidance; `docs/research/compositional-reasoning.md`
§4.9 and §10 row D16; `docs/research/compositional-reasoning-a.md` §5.1's
"make operations commute, confluent or monotone" item; and
`docs/research/compositional-reasoning-b.md`'s design-choice row for invariant
confluence. At admission, access was survey-mediated, not a fresh
primary-source read, and short quotations were the surveys' quotations of
their sources.

Revision 2 used `docs/research/catalogue-coordination-a.md` CC-11 and CC-12,
with the register's §1, §4.1, §4.2, §4.6, §4.11, §4.12 and §8.3. That register
read Bailis et al. 2014 in full (the arXiv extended version, with its
appendix), Bailis et al. 2015 and Whittaker & Hellerstein for the sections its
record names, Hellerstein & Alvaro 2020 in full and Shapiro et al.'s report in
full. Bailis et al. 2014 and Whittaker & Hellerstein carry licences that allow
no derivatives, and the others are summarise-only or attribution licences, so
each is summarised in our own words with short attributed quotations. Wherever
an evidence row above names the register, its quotations are the register's
checked quotations of those papers. Each other quotation is still the
surveys', and its row says so. The register's §5.1 rows on static labelling
and on interactive checking name this entry's check as their owner, and are
dispositions of the closing slice of `catalogue-coordination-k38`. The
records' proposals that were not adopted, and the reasons, are in the evidence
register's dispositions for CC-11 and CC-12.

An editorial merge by `coordination-commit-step-and-phase-boundaries-k377`
adds CC-13's source-described implementation technique to Evidence only. Access is
through that register's full primary read, not a new primary fetch here;
the short quotation is one of its checked IC quotations. Neither temporary
identity nor a late commit point becomes a general Application step or a new
route. The accumulation-variant proposal is not adopted because that entry
requires restating steps as growing facts. The durable evidence register
holds the unchanged-revision locator mapping. At that merge, revision 4's substantive
admission and original admitter remained current; the merge added no application
exposure or independent support.

**Lifecycle/trial rationale.** Active after seed admission, and again after the
admission of revisions 2, 3, 4, 5 and 6. Untested, because no actual application of this entry
has been recorded. Known uses of this exact entry: none. The benchmark, the
prototypes and the applications measured remain source evidence only.

**Admission record.** Author and admitter of revision 1: the commissioned
seed session `seed-coordination-avoidance-k151`, acting under the repository
owner's scope grant for the seed catalogue (`strategy-catalogue-k29`). Author
and admitter of revision 2: the admission session
`coordination-confluence-k361`, acting under the repository owner's commission
for the catalogue's admission leaves (`catalogue-breadth-k20`). Author and
admitter of revision 3: the integration session `coordination-confluence-k393`,
under the same commission, applying review `coordination-confluence-k392`.
Author and admitter of revision 4: the integration session
`coordination-confluence-k395`, applying review `coordination-confluence-k394`
under the repository owner's explicit authorisation of a third draft of the
session-unit branch, which the series bound had referred to the owner.
Author and admitter of revision 5: integration session
`coordination-commit-step-and-phase-boundaries-k495`, applying review k480
under the repository owner's commissioned catalogue-maintenance scope.
Author and admitter of revision 6: the maintenance session
`publication-scoping-incidental-label-a-k552`, under the repository owner's
commission for the catalogue's maintenance leaves (`catalogue-breadth-k20`),
applying the referral from review `publication-scoping-consistency-reads-review-k567` (F4).
Independence: **self-admitted** — each revision was authored and admitted by
one session, so admission supplies no independent support.
Rationale: the full entry was read against the entry form; `step-coordination`
answers `no` because the move removes agreement only where the promise does
not need it, and `split-invariant` answers `no` because the move serves where
one owner cannot serialise; the clinic near miss tests the named-cost
condition. Revision 2 narrows the merge precondition to the merge the theorem
assumes, says that the classification shows a coordination-free
implementation exists and that the one built must take no lock or agreement
for a confluent pair, and adds session routing for a read that needs only its
own session's writes, as an obligation the move moves from coordination.
Revision 3 limits that routing to a session that can reach its unit, and sends
a published promise that the read succeeds when the unit is unreachable to a
second requirement branch; the improvement check lets unclassified pairs wait.
Revision 4 triggers that branch by the published outcome the unreachable-unit
read changes, so a safety-only promise of the session's writes is dropped by a
successful read without them and kept by waiting or failure, and classifies
the promise the branch names.
No route, routing answer or question revision changes; the near miss still fails
the named-cost condition, and the contrast the complete-list condition. The
evidence register holds the record.

Revision 5 repeats full admission after narrowing the cross-entry claim to
confluent restatements and qualifying implementation visibility. Both routes,
answers and question revisions are unchanged; the clinic near miss still
fails the named-cost condition and the contrast the complete-list condition.
Atomic visibility is a conditional implementation referral, not a new route
or a universal prerequisite. The durable register records the whole-entry read.

Revision 6 repeats full admission after re-keying the local-read branch on what
a published read's contract permits and repairing the incidental-label
sentence. Both routes, answers and question revisions are unchanged; the clinic
near miss still fails the named-cost condition and the contrast the
complete-list condition.

**Revision record.** Substantive revision 6. Consumers identify this text by
its enclosing VCS commit or export digest. Revision 1 was the first admitted
text. On revision 1, an editorial change by
`seed-operation-restructuring-k152` linked the now-admitted shares move (DM
C38); no claim changed. An editorial change by
`seed-transactional-coordination-k153` linked the now-admitted
keep-the-coordination (DM C41) alternative; no claim changed. Revision 2, by
`coordination-confluence-k361`, merges the catalogue-coordination register's
CC-11, its primary read of Bailis et al. 2014 with three supplements, and
CC-12, its four restatements of an operation. Added: the commutative,
associative and idempotent merge, in the merge precondition, Application step
2 and the positive example; the existence of a coordination-free
implementation, against the one built, in the opening paragraphs, the
Contracts, Application step 5, the Costs, a falsifier and the positive
example; and session routing, in the freshness precondition's enabling work,
Application step 6, the Transition, the Contracts, the Costs and an obligation
row. Evidence rows were added, from the register's checked quotations, for
the theorem's assumptions and existence claim, the invariant and operation
lists, recency and sessions, the measured cases and the restatements; the
Forces' benchmark quotation moved to the primary, and each earlier row whose
quotation the register does not hold says so. Revision 1 had no recorded application, so
no exposure is carried. Revision 3, by `coordination-confluence-k393`,
integrating review `coordination-confluence-k392`: the freshness precondition,
Application step 6, the Transition, the Contracts, the session obligation row
and its check, and the Costs now hold session routing to a session that can
reach its unit, and the requirement field gains the session-unit branch for a
published promise that the read succeeds when that unit is unreachable (F1);
the improvement check lets unclassified pairs wait, as the Contracts do (F4).
Editorial in the same revision: the restatements' evidence row no longer
claims that a set-once value makes a pair confluent where concurrent
assignments may disagree (F2), and the positive example states the loan and
return facts that its set-union merge needs (F3). Revision 2 had no recorded
application, so no exposure is carried. Revision 4, by
`coordination-confluence-k395`, integrating review `coordination-confluence-k394`
on the repository owner's authorisation: the session-unit branch of the
requirement field, the freshness precondition, the Transition and the session
obligation row and its check now trigger the branch by the published outcome
that the read's unreachable-unit outcome changes, the session's writes in every
successful read or the read's success, rather than by a promise of success
alone (F1); the Classification, Current promise and Affected consumers bullets
name the promise the branch drops, not only the agreed read (F2). Revision 3
had no recorded application, so no exposure is carried. On revision 4, an
editorial change by `coordination-local-invariants-k371` linked the
now-admitted strengthen-a-cross-owner-invariant-into-local-ones entry (the
catalogue-coordination register's CC-05) as the move the table enables for a
non-confluent invariant that a stronger condition at each unit implies, in
the contraindication and in Relations, as the shares entry was linked; the
disposition of CC-11 had deferred this row until that entry was admitted. No
claim changed.

Revision 5, by `coordination-commit-step-and-phase-boundaries-k495`, adds the
visibility Preservation condition and its Application pointer (F2), and
removes the universal claim about other no-stream entries (F4). Editorially,
the CC-13 row distinguishes source-described capability from demonstrated
implementation, T classification from X measurement, and the shared CC-06
experiment (F1/F2). Revision 4 had no application; no exposure carries forward.

Revision 6, by `publication-scoping-incidental-label-a-k552`, repairs two
publication-scoping defects as one material change. First, the Classification
bullet no longer lets an incidental label stand in for a still-published
promise's owner decision: any still-published read or session promise needs its
contract owner's decision, only an evidenced never-published incidental choice
or an authorised revision lets the branch proceed, and an owed never-published
outcome still needs its accounting and approval for a drop. Second, on the
referral from review `publication-scoping-consistency-reads-review-k567` (F4),
the local-read branch's exemption and the freshness Preservation precondition
were keyed on whether known readers tolerate a unit's local state, so a read
that promised one agreed state could leave the record empty once every known
dashboard user accepted a stale value; they are now keyed on what the published
read's contract permits, so a contract that itself permits local state stays a
sound exemption and readers' tolerance never retracts the promise. The two
session-unit outcomes, a successful read without the session's writes and a
wait or failure, and their distinction are kept. The Affected consumers bullet,
the Transition, Application step 6, the agreed-read obligation row, a falsifier
and the weakening relation row follow. The routes, routing answers, near miss,
contrast and source rows are unchanged, and no quotation was added. Revision 5
had no recorded application, so no exposure is carried.

**Agent premise.** The formal condition does not depend on who writes the
code (DM-A §1.3). DM-B's row states that cheap agents expand the alternative
operations worth trying while leaving the condition unchanged; that is a
hypothesis for the trials. The load-bearing step, writing every invariant
including the implicit ones, is the step Brewer calls error-prone; whether an
agent lists implicit invariants more or less completely than a human is
untested.

## Examples

**Invented positive case.** An invented multi-branch library lends copies to
members. Its invariants are: a loan names an existing member; a copy is on
loan to at most one member; and a member's loans reference existing copies.
Its records are facts that are never deleted: a loan, with its own identifier,
names a copy and a member, and a return names the loan it ends. A copy's
current loan is its loan with no return. Branches merge their whole record
sets by set union, which is commutative, associative and idempotent, so a
recorded return survives every merge and a stale branch cannot revive the loan
it ended. Adding a loan against an existing member is confluent with the
first, and recording a return is confluent with all three, because it only
ends a loan. Lending a copy is not confluent with the second: two branches
could each lend the last copy. The design coordinates only the lending of a
copy, by giving each copy a home branch that approves a loan only when its own
records show every earlier loan of the copy returned. Every other operation takes no lock across
branches and completes at the local branch during a network cut.

**Invented contrast.** An invented payments ledger runs across regions and its
team wants to stop coordinating. Its written invariants are few, but its
auditors rely on rules that serial execution has always kept, such as "no
account's daily outflow exceeds its limit", and nobody can yet list them all.
There is a failing availability requirement, unlike the near miss. The
failing condition is the complete-list condition: until the rules are written,
keep the coordination.
