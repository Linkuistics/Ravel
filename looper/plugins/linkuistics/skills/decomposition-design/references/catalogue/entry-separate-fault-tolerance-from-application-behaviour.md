---
id: separate-fault-tolerance-from-application-behaviour
substantive-revision: 3
title: Separate fault tolerance from application behaviour (verified system transformers)
kind: re-conception
entanglements: [joint-verification]
origin: adapted
lifecycle: active
trial: untested
admission: self-admitted
aliases: [verified system transformer, verified transformers, idealised network semantics, fault tolerance as a transformer]
conditional: [checkability, transition, requirement]
---

# Separate fault tolerance from application behaviour

Adapted from row D13 of the combined compositional-reasoning survey (CR:
`docs/research/compositional-reasoning.md` in the Grove repository), which the
synthesis carries as row EK10.5. The cases below are invented. They are not
executions or results. Selection comes first: read the route, its preconditions
and the near miss before the application. The [guide](guide.md) owns the
vocabulary, questions and counter-move rules that this entry answers to.

A distributed application is written and checked against an idealised network:
messages arrive once and in order, and nodes do not fail. Its properties are
stated and proved in that setting, without the faults. A separate, reusable
transformation then takes any system written for the idealised setting and
produces one that tolerates the faults, with a stated theorem that the
application's properties in a named class carry over. Properties outside that
class that remain required still need their own delivery argument; dropping a
published one needs the branch's requirement record and authority. The application's covered proof
does not grow with the faults, and the argument about those faults is made once
in the transformation and reused for each application that goes through it.

The move moves an obligation to the transformer and leaves three behind: the
transformer's own proof, which can be very large; a trusted shim that binds the
verified system to the real network and machines; and the assumption that the
faulty semantics the transformer is proved against is the network's. CR records
the transformer's cost as the price, and its reuse as the payoff.

## Selection

**Entanglement.** An invented replicated ledger keeps balances on several nodes.
Its transfer logic is simple, but every step of the logic is interleaved with
message loss, duplication, reordering and node crashes, and the property to be
checked is that no balance goes negative and every accepted transfer is applied
once. The proof of the transfer logic has to consider every fault at every step,
and the argument about retries, duplicates and leader change is repeated inside
each operation's check. Adding a second application, an inventory, means doing it
again.

### Route: joint-verification

**Choose when:** A named property of a distributed application depends on how
its nodes and the network fail, and the application's own logic can be stated
and checked against an idealised network without those faults; a transformation
from systems for the idealised network to systems for the faulty one can be
built and proved once, with a statement of which properties it carries; and the
faulty semantics it is proved against is stated and matches the deployment.
The named property must be carried; every other published property is still
delivered, through the transformer or a separate argument, or is dropped only
under the [requirement change](#requirement-change) branch's recorded authority.
Check
[the preconditions](#conditions), especially the property-transfer condition and
the semantics condition.

**Predicate origin:** adapted. **Evidence:** [Evidence](#evidence), mechanism
claim. The move, its benefit to the application and its transformer cost are
Wilcox et al.'s and Woos et al.'s via CR D13 and CR-A §5.2. The requirement that
the transformer state which properties it carries, and the near miss's test of
it, are synthesis, from the survey's price and its trusted-shim and
network-semantics costs. The publication inventory, separate-delivery and
authorised-drop qualifications are synthesis applying the guide's conditional
requirement rule, not a wider claim about the source theorem.

**Routing answer:** yes.
**Question revision:** 1.
**Routing rationale:** the `joint-verification` question asks whether the named
property depends on interference between state owners. Before the move it does:
the nodes' state and the faulty network interfere with each step of the
application, and the transformer exists to take that interference out of the
application's check. Where the application does not run over a faulty network or
several nodes, the entry is outside the `yes` stream. It is not offered under
`no`.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

**Boundary effect:** separates the handling of faults from the application's
behaviour. Before, the application owns its logic and the argument about faults.
Afterwards, the transformer owns the covered fault argument, and the application
owns its behaviour under the idealised network. Retained properties outside the
class stay with their named separate delivery mechanism and argument. A responsibility under one owner is
separated across two, so the current-unit regroup alternative is owed (see
[Relations](#relations)).

<a id="conditions"></a>
### Conditions and route scope

The route above is this entry's only tag; every condition applies to it.

**Signals:**

- `joint-verification`: the application's check has to consider message loss,
  duplication, reordering or node failure at each step, and the effort is in that
  argument and not in the application's logic (CR-A §5.2: Verdi's application
  is verified under an idealised network "without any additional proof burden").
- `joint-verification`: the same fault-handling argument, retries, duplicates and
  leader change, is repeated for each application built on the same replication
  scheme.

| Precondition | Type | Evidence needed; enabling work if absent |
|---|---|---|
| The application can be written and its covered properties stated against an idealised network semantics | Well-formedness | State the idealised semantics, such as reliable ordered delivery without node failure, and the covered properties in it. A property about the faults themselves, such as a stated recovery time, cannot be the route's named transferred property. If it is another published property, its separate delivery or authorised drop still needs accounting |
| A transformer from the idealised setting to the faulty one exists or can be built, with a statement of which properties it carries | Preservation | Write the transformer's theorem: for a system in the idealised setting, the transformed system meets the same properties in the faulty setting, for a named class of properties including the route's named property. A test double that stands in for the network is not a transformer. For each other published property, name its transfer theorem or separate delivery argument, or its authorised drop under the requirement field. An uncovered required property cannot disappear into the idealised check |
| The transformer's proof is affordable and will be reused | Quality | Estimate the proof and the applications that will use it. The reported first proof was "of about 5000 lines … assumed several nontrivial invariants of the Raft protocol", and discharging them took "about 45000 additional lines" (Woos et al. 2016, via CR-A §5.2). The cost pays only if more than one application, or a long life, shares it |
| The faulty semantics the transformer is proved against is stated and matches the deployment | Preservation | State which faults the semantics includes: drops, duplicates, reordering, crashes, partitions. A fault outside the semantics is unchecked at every level, and the assumption is the entry's residual obligation. State it as an [environment assumption](entry-state-environment-assumptions.md) |
| The shim between the verified system and the real network and machines is listed and checked or trusted | Preservation | List the code that sends, receives, stores and restarts. The reported price includes "a trusted shim". A study of three verified distributed systems found 16 bugs, all "at the interface between verified and other components", and none in the verified protocols (Fonseca et al. 2017, via CR-A §2.4) |
| The owner of the transformer and its assumptions is named, and the shim's owner too; any drop of a published property is authorised | Authority | Name who keeps the transformer's theorem, its fault model and the shim. Where the application stops delivering a published property outside the transformer's class, complete the requirement record with the contract owner's decision before exposure, regardless of the consumer inventory. Naming an owner or writing a record alone is not authorisation. Unknown publication, delivery or required authority prevents treating the move as applicable |

**Contraindications and alternatives.** If the application can be expressed so
that its updates commute, [prove convergence once for a replicated data
type](entry-use-a-convergent-replicated-data-type.md) and, for an
operation-based type, let each data type prove only that its operations commute
and do not fail: the same idea of proving the hard
argument once, with far less to prove and a weaker consistency to accept. If a
consensus or replication service already exists and can be trusted as it stands,
[delegate the obligation to it and state the assumption](entry-delegate-an-obligation-to-a-trusted-component.md).
If the hard argument is one concern beneath the operations of a single machine,
such as crashes and concurrent access to storage, [confine it to one
layer](entry-confine-crash-safety-and-concurrency-to-one-layer.md). If the
application is not replicated and has one node, there is nothing to transform.

**Near miss.** An invented order service is tested against a simulated network
that never drops or reorders messages, and its retry logic sits in a library. It
looks like the entanglement solved: the application is checked against an
idealised network. But nothing connects the simulation to the real network, and
no theorem says which properties the retry library carries, so the ideal network
is a test double and not a semantics with a transformer. The property-transfer
condition fails (preservation). What is missing is the transformer and its
statement, not the idealised setting.

**Forces.** The covered application check stops growing with the faults, and the
argument about faults is paid once for as many applications as use it. The price
is the transformer's proof, which in the reported case dwarfed the application's,
a shim that stays trusted and a fault model that stays an assumption. The evidence
is two accounts that share authors and one framework (CR D13: "Moderate"), which
is not independent corroboration.

## Application

1. The designer names the application's properties and the faults the
   deployment has, including the published outcomes, their timing and failure
   terms. Classify each property as carried, separately delivered or proposed
   for an authorised published-property drop, or evidenced as a never-published
   incidental choice with no retained requirement. Preserve required delivery;
   preserve published delivery until the owner's decision exists. Unknown
   publication, delivery or required authority prevents application.
2. The designer states the idealised network semantics and the faulty one, and
   writes the application against the first.
3. A transformer is chosen or built, with a theorem stating which properties it
   carries from the first to the second, and its proof is made once.
4. The covered properties are checked in the idealised semantics and transferred
   by the theorem. Properties outside its class are argued and delivered
   separately where retained, or explicitly dropped under the requirement
   record where published. A never-published incidental choice needs its
   classification evidence, not that record. The idealised proof supplies no
   delivery or preservation credit for uncovered properties.
5. The shim that binds the transformed system to the real network and machines is
   listed, tested and, where possible, checked, and the fault model is recorded as
   an assumption.
6. The record names the observation that would end the arrangement: a retained
   application property with neither transfer nor a separate delivery argument,
   an unauthorised drop, or a fault outside the transformer's semantics.

**Transition (conditional field).** Where a deployed application handles its own
retries, duplicates and failover, and consumers depend on its behaviour, the
transformer is introduced beside that handling and takes over one fault class at
a time. Run the transformed system and the old one on recorded fault traces and
compare the states they reach before any handling is removed from the
application. The supported stopping states are the application as it is, and the
application with the old handling still present for the fault classes the
transformer does not yet cover, with the checked scope stated as the classes it
covers. An application that keeps its own handling is not covered by the
idealised check for that handling. Before exposure of a changed published
outcome, obtain its contract owner's authority and qualify the consumers,
mixed stages and recovery against the retained promises. Retain the old path
where authority or those checks are absent. Recorded traces are bounded
evidence, not a proof of every published outcome.

<a id="requirement-change"></a>
**Requirement change (conditional field).** Applies only where the transformed
application stops delivering a published property outside the transformer's
class. A theorem covering every published property, or a separate argument and
mechanism that still deliver the uncovered ones, does not trigger this field.
Nor does a property that was never published; record that finding with its
evidence. No known consumers, or every known consumer being inside the change,
does not exempt a published property. Keep the record with the campaign's
requirement work, apart from the decomposition result.

- **Current promise:** the published property and its scope, including its
  timing, failure, ordering and recovery terms, as applicable. The register's
  liveness-coverage limit prompts this inventory. Its Byzantine-fault and
  manual-intervention assumptions first require a deployment-semantics check;
  a mismatch prevents application. An independently identified failover or
  tolerance promise still needs delivery accounting, but a framework's
  limitation establishes no application promise or drop.
- **Proposed revision:** the exact outcome the application will deliver
  instead, with its conditions. For example, requiring manual recovery where
  automatic failover was promised changes that outcome; proving safety alone
  establishes no progress guarantee. A weaker statement of the proof while the
  application still delivers the promise is not this branch.
- **Classification and obligation:** classify the old promise, with evidence,
  as a required user outcome, external compatibility constraint, incidental
  choice or proposed revision. Name each obligation actually dropped and give
  it no preservation or verification-saving credit. Dropping a published
  promise requires the contract owner's authorised revision even if it is
  classified as incidental. An evidenced never-published incidental choice
  belongs outside this branch.
- **Affected consumers:** identify dependencies on the old outcome, including
  operators and downstream callers, and the evidence and unknowns in that
  inventory. Consumer adaptation alone authorises no contract change.
- **Authorising owner:** the owner of the published contract and their recorded
  decision on the specific revised outcome, before exposure. The move stays
  inapplicable while required authority is absent or unknown. It does not relax
  the matching fault semantics, transferred named property or shim conditions.
- **Alternatives that keep the promise:** retain the old fault handling and
  check jointly; choose or extend a transformer whose theorem carries the
  property; or provide and check a separate mechanism that still delivers it.
  Each alternative needs its own qualified composition, not just a wider claim.

**Verification benefit (conditional field).** The property is the application's,
checked in the idealised semantics, and the transformer's theorem carries it.
The benefit concerns that covered property only; separate delivery arguments
remain in the whole-system checking burden, and an authorised drop earns no
preservation or checking-saving credit. The boundary is the interface between
the application and the transformer. The proxy
for joint extent is the faults an application's check must consider: none in the
idealised setting, all of them in the transformer. The claimed benefit is that the
application is checked "without any additional proof burden", and it rests on one
framework's reports. The composition obligations that remain are that the transformer
carries the property in question, that the fault model matches the deployment,
and that the shim behaves as assumed. No count of removed fault cases shows a
saving.

## Result

**Contracts.** The application offers its behaviour in the idealised network
semantics, with its properties stated there. The transformer offers a theorem: a
system in that semantics, transformed, meets the same properties, for a named
class, in the faulty semantics. The shim offers the binding to the real network,
and its behaviour is an assumption or is separately checked.

**Preserved obligations.** Preserve the application's specified behaviour and its
retained published properties, assembled from the idealised check and the
transformer's theorem for its class, and separate delivery arguments elsewhere.
An authorised drop is a changed requirement and receives no preservation credit.

| Obligation | Disposition and discharger | Check |
|---|---|---|
| The application's own logic and covered properties | Retained, checked in the idealised network semantics and transferred | The per-application proof and the theorem covering the named class |
| Handling of loss, duplication, reordering and node failure | Moved to the transformer | The transformer's proof against the faulty semantics |
| Properties outside the transformer's class | Not carried; retained and delivered by a named separate mechanism and argument; dropped if published, under the requirement branch with contract-owner authority and no preservation credit; or removed as an evidenced never-published incidental choice with no retained requirement | The separate delivery/composition check; the published outcome, authorised revision and qualified transition in the requirement record; or evidence of the never-published incidental classification |
| The faulty semantics matches the deployment | Introduced as an assumption | The stated fault model against the deployed network and machines |
| Correctness of the shim | Retained in the trusted base or another check | The listed shim and the tests or checks applied to it |
| The transformer's own invariants | Retained in the transformer's proof, which can be very large | The transformer's proof, including the invariants it first assumed |

**Costs and failure modes.** The transformer's proof is far larger than the
application's: in the reported case about 5,000 lines assuming several
invariants, then about 45,000 more to discharge them, for a protocol of about 530
lines of code. A fault outside the semantics fails the deployment condition. A
property outside the transformer's class is unchecked by that theorem; a retained
requirement still needs separate delivery, and a published drop needs authority.
Evidence of a never-published incidental choice establishes neither. Defects
sit in the shim and tools, where a verified protocol reported none. The
transformer pays only when reused, and a single application may not justify it.

## Check and recovery

Check **preservation** by checking the covered application properties in the
idealised semantics and confirming their transfer theorem; check each retained
property outside the class against its separate delivery mechanism and actual
composition. Run the transformed system on recorded fault traces beside the old,
and test the shim. For a dropped published property, check the specific revised
outcome, contract-owner authority and qualified transition separately, with no
preservation credit for the drop. These are proposed checks, not results.

Check **improvement** by comparing the application's check before and after, and
by counting the fault cases each application's check still considers. Falsifiers
include a retained property with neither transfer nor separate delivery, an
unauthorised drop, a fault the deployment has that the semantics omits, a shim
defect, and a transformer proof
that costs more than the applications sharing it save.

**Inverse/recovery.** Return an application to carrying its own fault handling by
bringing the handling back into the application and checking it there. Recovery
is safe while the old handling is kept and run for the fault classes not yet
covered and the resulting composition still meets its retained promises. Once
removed, restoring it is a redesign of the application's check. Restoring an
authorised dropped guarantee needs a mechanism, delivery argument and qualified
transition; changing the requirement record alone does not restore it.

<a id="relations"></a>
## Relations

Targets without admitted entries are deliberately named, unlinked
alternatives.

| Type | Target | Condition and reason |
|---|---|---|
| `alternative-to` | Baseline: leave as is | The application's check with the faults is affordable, or there is only one application and no reuse |
| `alternative-to` regroup | Keep fault handling inside the application and check them jointly (unlinked) | Where the baseline holds the handling in the application, compare that check with the transformed one. If the scoped design has no fault handling of its own, record that structural fact rather than invent a pair |
| `alternative-to` | [Use a convergent replicated data type](entry-use-a-convergent-replicated-data-type.md) | The application's updates can be made to commute, so convergence is proved once and each operation-based type proves only commutativity and no-failure |
| `alternative-to` | [Delegate an obligation to a trusted component](entry-delegate-an-obligation-to-a-trusted-component.md) | A replication or consensus service already exists and can be trusted as it stands |
| `composes-with` | [Confine crash safety and concurrency to one transaction layer](entry-confine-crash-safety-and-concurrency-to-one-layer.md) | Each node's storage beneath the transformed system has its own crash and concurrency argument |
| `composes-with` | [State the environment's assumptions](entry-state-environment-assumptions.md) | The faulty network semantics and the shim's behaviour are assumptions about the environment |
| `inverse-of` | Bring fault handling back into the application (unlinked) | The transformer's class omits a property the application needs, or its cost exceeds what the applications sharing it save |

## Evidence

**Origin.** Adapted from CR's D13 design choice, carried as the synthesis's row
EK10.5 under joint verification scope. The routing predicate, the
property-transfer and semantics conditions, preconditions, near miss, cases and
field structure are our synthesis. They are not quotations or claims that the
cited authors endorsed this entry. No source code, diagram or long passage is
reproduced.

| Claim | Support and limits |
|---|---|
| Verdi separates fault tolerance from the application with verified system transformers, "without any additional proof burden" for the application | Wilcox et al. 2015, read in full by the catalogue-coordination register (CC-41): Verdi lets the developer "first verify their system under an idealized fault model, then transfer the resulting correctness guarantees to a more realistic fault model without any additional proof burden" (T for the transfer, proved in Coq; R for the framework's own systems). CR-A §5.2 had reported it (R). CR grades the row "Moderate"; CR-A grades it "Moderate" |
| The transformer carried the cost: its first proof "of about 5000 lines … assumed several nontrivial invariants of the Raft protocol", and discharging them took "about 45000 additional lines"; the whole Raft verification was "530 lines of code and 50,000 lines of proof" | The catalogue-coordination register (CC-41) read both papers in full. It quotes the first proof as one that "consisted of about 5000 lines and assumed several nontrivial invariants of the Raft protocol", and the follow-up as "530 lines of code and 50,000 lines of proof, excluding code from the core Verdi framework", with "90 system invariants" (R). The record does not say which of the two papers holds the first sentence. The register quotes nothing for "about 45000 additional lines", which stays CR-A §5.2's report of Woos et al. 2016; 5,000 and 45,000 agree with the 50,000 it quotes. The 2015 and 2016 accounts share authors and one framework, so they are not counted as independent |
| Once paid, the transformer is reusable | CR D13's agent-premise column, "The transformer is paid once and reused". It is CR's reading; the surveys report no second application of the same transformer |
| A trusted shim and the network-semantics assumption remain | CR D13's obligations column; CR-A's D13 row |
| In three verified distributed systems, 16 bugs were found, all "at the interface between verified and other components", and "none" in the verified protocols | CR-A §2.4 reports Fonseca et al. 2017 (M). It reviewed and tested three systems, and it is context for the shim condition, not a comparison of transformers. The catalogue-coordination register (CC-41) read the findings in full. It quotes "No protocol bugs were found in the verified systems", which supports the second half. It also quotes a sentence about the assumptions behind the bugs, not the bugs themselves: "these assumptions referred to a small fraction of the trusted computing base, mostly at the interface of verified and unverified components". The count of 16, and *all* at the interface, remain CR-A's report. The register notes that the study's group includes a Verdi co-author |
| Verdi's own shim held an assumption that failed: its server "wrongly assumed that the recv system call would return the entire request in a single invocation" | Fonseca et al. 2017, as the catalogue-coordination register's CC-41 record quotes it (M). One case. It is evidence for the shim precondition and the shim row of the obligation table, and adds no field |
| The theorem's property class and deployment assumptions have distinct limits: "Verdi currently supports verifying safety properties, but not liveness properties, and none of Verdi’s network semantics currently capture Byzantine fault models"; its primary-backup transformer assumes "that machine crashes require manual intervention" | The Verdi papers (Wilcox et al. 2015; Woos et al. 2016), as the catalogue-coordination register's CC-41 record quotes them; the record does not say which paper holds each sentence (T, R). Liveness is evidence for the property-transfer limit; Byzantine faults and manual intervention are evidence for the semantics/deployment assumption. None establishes an application's actual promise or its drop. The register's §4.6 groups these as dropped guarantees; this entry does not adopt that grouping as an application disposition |
| Convergence of replicated data types is proved once, and each operation-based data type proves only that its operations commute and do not fail | CR-A §5.2 reports Gomes et al. 2017 (T). The catalogue-coordination register (CC-15) quotes the per-algorithm obligations as "the commutativity and no-failure properties", which the alternative's revision 2 carries, and its §5.1 limits the model to operation-based types, as the alternative's revision 3 does. Cited as the alternative's own basis, not as corroboration of D13 |
| The `yes` routing answer, the property-transfer and semantics conditions, the ledger and order-service cases | New synthesis |
| A published property outside the class that the application stops delivering needs a branch-scoped requirement record and contract-owner authority; covered or separately delivered properties do not | New synthesis applying the guide's Conditional fields rule and the catalogue spec's Entry contract (`docs/specs/decomposition-catalogue.md` in the Grove repository) to the explicit dropped branch. A never-published incidental choice needs classification evidence, not that record. CC-41 and register §4.6 identify limits, not an application contract or authority. Actual deployed faults outside the theorem's model, or an unmet manual-intervention assumption, prevent application; a requirement revision cannot waive them. No primary is claimed to endorse this accounting |
| This catalogue form improves selection or transfer | Hypothesis only; no application or comparative result for this entry |

**Mining provenance.** Exact material used: the repository survey
`docs/research/compositional-reasoning.md`, §10.3 row D13; the underlying
`docs/research/compositional-reasoning-a.md`, §5.2 (Verdi and the replicated
data types), §3.6 (proportions), §2.4 (Fonseca et al.) and the D13 row of its
design-choice table. `docs/research/compositional-reasoning-b.md` does not treat
the row. At admission, access was survey-mediated, with no fresh read of Wilcox
et al., Woos et al. or Fonseca et al.

The catalogue-coordination merge used `docs/research/catalogue-coordination-a.md`
CC-41, with the register's §1, §4.3, §4.6, §5.1, §5.2 and §5.3. That register
read Wilcox et al. 2015 §2 to §9, Woos et al. 2016 §1 to §7 and Fonseca et
al.'s findings in full, from the authors' copies. All three are summarise-only.
Wherever an evidence row above names the register, its quotations are the
register's checked quotations of those primaries. Each other quotation is still
the survey's, and its row says so. The register read no primary for the replicated
data types or for CR D13's agent-premise column. The record's proposals that
were not adopted, and the reasons, are in the evidence register's disposition
for CC-41.

**Lifecycle/trial rationale.** Active after revision 3 repeats admission for the
authority, applicability and property-accounting repairs. Untested, because no actual application
of this entry has been recorded. Known uses of this exact
entry: none. The reported framework remains source evidence only.

**Admission record.** Revision 3 author and admitter:
`fault-transformer-requirement-branch-k500`, under the repository owner's
commissioned catalogue-maintenance leaf. Revision 1's seed admission is retained
in the evidence register under `seed-verified-layering-k169`.
Revision 2's k389 admission remains historical.
Independence: **self-admitted**. The author and the admitter are one session, so
admission supplies no independent support. Rationale: the full entry was read
against the entry form. It is admitted apart from EK10.2 because its unit is a
semantics-preserving transformation applied to a whole system and reused across
applications, with a property-transfer theorem as its contract, where EK10.2's
unit is a layer that the operations sit on; the two carry different preconditions
and failure cases and each names the other as `composes-with`. The Boundary effect
separates fault handling from behaviour, and the typed regroup alternative is
present. The route still answers `joint-verification` yes at question revision 1:
the named property's faulty network and nodes interfere before the move, and
its transfer theorem removes those faults from that application's covered
check. The requirement branch qualifies a different, uncovered published
property; it cannot waive transfer of the named property or deployment semantics.
Unknown required preservation or authority prevents application. `checkability`
and `transition` remain; `requirement` applies only to an actually dropped
published property, irrespective of consumer inventory. Covered properties and
separately delivered properties are not drops. The order-service near miss
tests the property-transfer condition (preservation), and the counter-service contrast tests the reuse
condition (quality). The evidence register holds the record.

**Revision record.** Substantive revision 3 repairs the published-incidental
authority bypass, move-wide unknowns and never-published incidental accounting,
and separates property coverage from deployment-model qualification. These
are conservatively material applicability/disposition repairs; full admission
is repeated. Editorial citation corrections and the historical falsifier
discussion are recorded in the evidence register and k500's durable triage.
No route, question, alias or source-support grade changes.
Substantive revision 2 adds the branch-scoped requirement
field, publication-based authority and complete disposition checks throughout
the route, preconditions, Application, Result, verification benefit and recovery.
Revision 1 admitted an explicit dropped-property branch without that field;
its general preservation sentence did not deny the branch. The new requirement
record is synthesis and supplies no empirical support or preservation credit
for a drop. The evidence register maps the old and new locators.
Substantive revision 1 was the first admitted text. Consumers
identify this text by its enclosing VCS commit or export digest.
An editorial change by `coordination-verification-upgrades-k359` merged the
catalogue-coordination register's CC-41 as an evidence upgrade. Two evidence
rows now cite the primaries the register read. Two rows were added for a shim
case and for the class and fault model that the transformer leaves out. The
provenance now says what that register read. No alias, signal, precondition,
contraindication, cost, obligation row, route or relation was added. No claim
changed. An editorial change by `coordination-accumulate-and-crdt-k362` made the
contraindication, the relation row and the evidence row that describe the
convergent-type alternative name the no-failure property beside commutation,
as that entry's revision 2 does; no claim of this entry changed. An editorial
change by `coordination-accumulate-and-crdt-k398` scoped the same three
restatements to operation-based types, as that entry's revision 3 does; no
claim of this entry changed.

**Agent premise.** CR D13's agent-premise column: the transformer is paid once and
reused. That is CR's reading, not a result. Agent-written proof might lower the
cost of the transformer, and that is a hypothesis for the trials. The fault
model and the shim are decisions and code about the world, and a cheaper proof
does not check them.

## Examples

**Invented positive case.** In the replicated ledger above, the transfer logic is
rewritten for an idealised network in which messages arrive once and in order and
no node fails, and its properties are checked there: no balance goes negative and
each transfer is applied once. A replication transformer, already proved once for
a stated fault model of loss, duplication, reordering and crashes, carries those
properties to the deployed system. The inventory application is written the same
way and goes through the same transformer. The record lists the faults in the
model, the class of properties the theorem carries, and the shim that binds the
system to the sockets and the disk, which is tested and stays in the trusted base.

**Invented contrast.** An invented usage counter has three operations, and every
operation is an increment. Its properties are simple, and no other application
will use its replication scheme. Building a transformer for it would cost far
more than checking the counter with its faults, and its increments commute.
Unlike the near miss, the idealised setting and the transformer could both be
stated. The reuse condition fails (quality). Use a replicated counter whose
convergence is proved once, or delegate replication to a component that can be
trusted.
