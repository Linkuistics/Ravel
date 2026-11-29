---
id: delegate-an-obligation-to-a-trusted-component
substantive-revision: 1
title: Delegate an obligation to an existing trusted component, as a stated environment assumption (ownership move to an external party)
kind: requirement
entanglements: [requirement-coupling]
origin: adapted
lifecycle: active
trial: untested
admission: self-admitted
aliases: [ownership move to an external party, delegate to a trusted component]
conditional: [requirement, transition, checkability]
---

# Delegate an obligation to an existing trusted component

Adapted from row D21 of the combined compositional-reasoning survey (CR:
`docs/research/compositional-reasoning.md` in the Grove repository), which the
synthesis carries as row EK8.8. The cases below are invented. They are not
executions or results. Selection comes first: read the route for your tag, its
preconditions and the near miss before the application. The [guide](guide.md)
owns the vocabulary, questions and counter-move rules that this entry answers
to.

This is a **requirement** move. It adds a hard requirement on every
deployment, and that requirement can drop environments the system supports
today. The obligation is **moved outside the system, not discharged**: the
component that takes it stays in the trusted base, and nothing in the system
checks it. Its [requirement change](#requirement-change) field states what must
be decided before it is applied.

## Selection

**Entanglement.** The system builds and verifies its own mechanism for a
guarantee, such as atomic durable writes, isolation or tamper evidence. It does
so because it promises to run where no component supplies that guarantee.
Most of the system then couples to the mechanism: its recovery paths, its
invariants and its verification obligations. An existing component that some
or all deployments already trust supplies the same guarantee. The promise to
support the other environments forces the system to keep owning the
guarantee.

### Route: requirement-coupling

**Choose when:** A named obligation is delivered by a mechanism the system
owns; an existing component, already trusted and maintained by another owner,
states a guarantee that implies the obligation; the system keeps its own
mechanism only because it supports, or might support, environments without
that component; and the owner of the deployment promise can authorise a hard
requirement for the component. Check [the preconditions](#conditions),
especially guarantee coverage and the deployment inventory.

**Predicate origin:** adapted. **Evidence:** [Evidence](#evidence), mechanism
claim. CR D21 cites one repository case and the seL4 allocation-policy
move. The predicate's form is our synthesis.

**Routing answer:** either.
**Question revision:** 2.
**Routing rationale:** the `requirement-coupling` question asks whether the
coupling arises from a promised atomic result across independently failing
parties. CR's repository case delegated transactionality, which is a promised
atomic result across crash and independent failure, so it answers `yes`. The
allocation-policy case delegated a policy obligation and promised no atomic
result, so it answers `no`. The move is the same in both cases.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

**Boundary effect:** separates. Before the move, the system owns the
guarantee's mechanism and its verification. After it, the external
component's owner delivers the guarantee, and the system owns two things: its
correct use of the component, and the stated environment assumption. One
responsibility under the system's owner is therefore split across two owners.
The current-unit regroup counter-move is owed. Its nomination is to keep the
mechanism in the system, as one owner (see Relations).

<a id="conditions"></a>
### Conditions and route scope

Conditions below apply to the one route.

**Signals:**

- `requirement-coupling`: a large part of the system, or of its verification
  obligations, exists to rebuild a guarantee that a common platform component
  already provides.
- `requirement-coupling`: a design principle states that another component
  "owns" a guarantee. The system still carries a fallback that implements the
  guarantee itself for environments without that component.

| Precondition | Type | Evidence needed; enabling work if absent |
|---|---|---|
| The component's stated guarantee implies the obligation, under the way the system will use the component | Well-formedness | Compare the obligation with the component's documented guarantee, clause by clause, including failure and recovery behaviour. A weaker guarantee leaves a gap the system still owes. Add that gap to the system's own obligations, or do not delegate |
| The component already exists and is already trusted, and its owner maintains and discharges its guarantee | Quality | Name the component's owner and how its guarantee is established. A component the team must build or verify itself moves the obligation without removing any work (Klein et al. 2009, via CR). An unsupported prediction makes this a probe candidate |
| Every deployment the system supports is inventoried against the component | Preservation | List supported deployments and whether each already has the component. Deployments without it lose support. That loss is recorded as dropped, not preserved |
| The obligation is classified before the requirement changes | Preservation | The calling process's classification of the promise (DM C58). The deployment promise may be an external compatibility constraint, which the move cannot drop without its owner |
| The system can detect a missing or misconfigured component and refuse to run without it | Well-formedness | Add a start-up or deployment check. Silently running without the assumption leaves the obligation unowned |
| The owner of the deployment promise authorises the hard requirement | Authority | The stated requirement tells operators what they must now provide. The owner of the deployment promise decides |

**Contraindications and alternatives.** If the component's guarantee does not
cover the obligation, keep the obligation in the system, or delegate only the
covered part and keep the remainder. If a deployment that must stay supported
lacks the component, keep the system's own mechanism. Stating the environment
assumption without deleting the mechanism is also an option
([State what a component assumes of its environment](entry-state-environment-assumptions.md)).
If the obligation should move to a participant inside the system's protocol
rather than to a platform component, assign it to the participant with
authority over its evidence
([Assign each obligation to its authority](entry-assign-obligation-to-its-authority.md)).
If the in-system mechanism is small and stable, leave the design as it is.

**Near miss.** A payment-event consumer must process each event exactly once.
It keeps a table of processed event identities and checks every event against
it. The team proposes to delete the table, because the message broker offers
"guaranteed delivery". That looks like a trusted component taking over the
obligation. But the broker's guarantee is at-least-once delivery, so a
redelivered event would be processed twice. The distinguishing fact is the
guarantee coverage (well-formedness). Keep deduplication in the consumer, or
delegate only delivery and keep deduplication as the system's obligation.

**Forces.** Delegation can delete a whole mechanism, its recovery paths and its
verification obligations. It adds a hard requirement on deployments, and some
environments lose support. The delegated component stays in the trusted base:
the system's verification no longer covers it, and its failures are the
system's failures. (CR D21; Klein et al. 2009, via CR-A §5)

<a id="requirement-change"></a>
**Requirement change (conditional field).** Complete this record before
applying the move. Keep it with the campaign's requirement record, apart from
the decomposition work, so that the change cannot pass for a simplification.

- **Current promise:** the environments in which the system runs and delivers
  the obligation. Include environments that it runs in by observed behaviour,
  not only by documentation.
- **Proposed revision:** the system runs only where the named component is
  present and configured, and it refuses to start elsewhere. State the
  environment assumption in the words of the component's guarantee.
- **Classification:** state the deployment promise's class under the calling
  process's classification (DM C58), with its evidence. Record the owner's
  decision to keep or retire it separately from its class.
- **Affected consumers:** each deployment or operator without the component,
  and what it would need to adopt it. Also list the system's promises that
  relied on the in-house mechanism's behaviour beyond the obligation, such as
  its recovery timing or storage format.
- **Authorising owner:** the party who owns the deployment promise, and the
  recorded decision. The move stays a proposal until that decision exists.
  Where every supported deployment already has the component, record that
  nothing is dropped. The stated assumption is still a published contract
  change that the owner authorises.
- **Alternatives that keep the promise:** keep the in-system mechanism, state
  the assumption without deleting it, or delegate only in deployments that have
  the component and keep the mechanism elsewhere. Leaving the design as it is
  also remains available. Register these before the revision is chosen.

## Application

1. The designer names the obligation, the in-system mechanism that delivers
   it, and the parts of the system and its checks that couple to that
   mechanism.
2. The designer names the candidate component and its owner, and compares
   the component's guarantee with the obligation clause by clause.
3. The designer inventories supported deployments against the component,
   classifies the deployment promise and completes the requirement change
   record.
4. The owner of the deployment promise decides. Without that decision the
   move stays a proposal, and the in-system mechanism remains the baseline.
5. The system states the environment assumption, adds a check that refuses
   to run without the component, routes the obligation's uses to the
   component and deletes its own mechanism.

**Transition (conditional field).** Deployments outside the change still run
on the old mechanism. First publish the environment requirement and add the
start-up check in reporting mode, so that it counts deployments without the
component. Then give those deployments a migration path onto the component.
Each of these is a supported stopping state: running both paths behind the
check is the temporary state, and the system's owner is the temporary owner
of both. Delete the mechanism, and make the check refuse, only when the report
shows no remaining deployment needs the mechanism, or when the owner has
authorised dropping those that do. Deleting it earlier strands those
deployments.

**Verification benefit (conditional field).** The property is the obligation
the component now delivers. Before the move it lay inside the system's
verification boundary. After it, the system is checked for correct use of the
component under the stated assumption, and it is no longer checked for the
guarantee itself. The obligation remains in the trusted base: the component's
own owner and evidence discharge it, not the system's checks. What remains
for composition is the assumption's discharge in each deployment, which the
start-up check covers only for presence and configuration. Count the deleted
obligations, but judge the trusted base as a whole. A system whose own checks
shrink while its trusted base grows by an unverified component has not reduced
its verification burden.

## Result

**Contracts.** The system guarantees its behaviour in every environment where
the stated assumption holds, and refuses to run elsewhere. The component's
owner guarantees the delegated property, as the component's documentation
states it. Operators must provide the component. The requirement record names
the dropped environments, who authorised the change, and the assumption's
exact wording.

**Preserved obligations.** Preserve the obligation's outcome in every
environment that stays supported, and every system behaviour that did not
depend on the deleted mechanism.

| Obligation | Disposition and discharger | Check |
|---|---|---|
| Deliver the delegated guarantee | Moved to the component's owner, outside the system. It is still in the trusted base | The clause-by-clause coverage comparison, and the component's own evidence |
| Implement and verify the in-house mechanism | Removed: no party owes it once the mechanism is deleted | Inspection that no code path or check still depends on it |
| Run and deliver the obligation in environments without the component | Dropped for those environments, on the owner's recorded authorisation, with no preservation credit | The requirement record and the deployment inventory |
| Provide and configure the component | Introduced for operators | The start-up check and the deployment documentation |
| Use the component correctly | Introduced in the system | The system's tests against the component under the stated assumption |
| Behaviour that depended on the mechanism beyond the obligation, such as recovery timing | Revised in the same requirement record, or moved to a named owner | The derived-promise list in the requirement record |

**Costs and failure modes.** Some environments lose support. A guarantee
misread as covering the obligation leaves a gap nobody checks. Failures or
changes in the component become the system's failures, and a version change
in the component can weaken the guarantee under it. Deleting the mechanism
makes a later return to the unsupported environments a rebuild.

## Check and recovery

Check **preservation** by running the system's existing behaviour tests
against the component in each supported environment, including crash and
failure tests for the delegated obligation. Also confirm that the deployment
inventory matches the requirement record. A failure test that passed on the
in-house mechanism and fails on the component, and a supported deployment the
inventory missed, falsify preservation. These are proposed checks, not results.

Check **improvement** by listing the mechanism's code, recovery paths and
verification obligations before the move and after deletion. Falsifiers are
an obligation that the system's own checks must still cover, which means the
delegation is only partial, and a new unverified component in the trusted base
that is as large as the deleted mechanism.

**Inverse/recovery.** While the mechanism still exists behind the reporting
check, recovery disables the requirement and nothing else changes. After
deletion, restoring support for environments without the component is a new
requirement change and a rebuild of the mechanism. The component-backed path
can remain beside the rebuilt mechanism.

## Relations

Targets without admitted entries are deliberately named, unlinked
alternatives.

| Type | Target | Condition and reason |
|---|---|---|
| `alternative-to` | Baseline: leave as is | The mechanism is small and stable, or the owner does not authorise the hard requirement |
| `requires` | Classify the obligation before changing it: the calling process's classification of the promise (DM C58; a process step, not an entry) | Every application; the classification decides whether dropped environments may be dropped |
| `alternative-to` regroup | Keep the obligation and its mechanism in the system, under one owner (unlinked) | A supported deployment lacks the component, or the component's guarantee does not cover the obligation; the system keeps owning the guarantee |
| `alternative-to` | [State what a component assumes of its environment](entry-state-environment-assumptions.md) | State the assumption without deleting the mechanism. No obligation moves |
| `alternative-to` | [Assign each obligation to its authority](entry-assign-obligation-to-its-authority.md) | The obligation belongs to a participant inside the protocol, not to a platform component |
| `alternative-to` | [Restate a requirement in observable terms](entry-restate-a-requirement-in-observable-terms.md) | The obligation refers to the world outside the machine, so a stated domain assumption, rather than a component, carries it |
| `inverse-of` | Rebuild the mechanism in the system (unlinked) | Environments without the component must be supported again; a new requirement change |

## Evidence

**Origin.** Adapted from CR's D21 design choice. The routing predicate,
precondition typing, requirement change record, near miss, cases and field
structure are our synthesis. They are not quotations or claims that the cited
authors endorsed this entry. No source code, diagram or long passage is
reproduced.

| Claim | Support and limits |
|---|---|
| Delegating an obligation to an existing trusted component deletes it from the system under design, at the price of a stated environment assumption and a hard deployment requirement | CR D21 and CR-A §8.3: one repository record (R), letter R. The survey reports that the repository deleted about four thousand lines of transaction machinery this way, and a modelled protocol's obligations with them. Low to moderate: one case, in the survey's own corpus |
| The delegated component stays in the trusted base; moving an obligation out of the verified part does not remove it | CR D21; CR-A §5.2 quotes Klein et al. 2009 (R) on seL4's allocation policy: moving it to user level means only the mechanism needs proof, but the allocator stays in the trusted computing base |
| The same move appears as partitioning kernels and verified libraries | CR-A §8.3 places the case beside them (§5). This entry cites them only as the survey's placement |
| Ownership moves to an external party were the largest simplifications in the corpus's one LLM-iterated decomposition | DI §15 and DI-A §10.4: survey inference over one case, labelled as one case |
| The routing answer, the precondition typing, the transition's reporting stage and the near miss | New synthesis |
| This catalogue form improves selection or transfer | Hypothesis only; no application or comparative result for this entry |

**Mining provenance.** Exact material used: the repository survey
`docs/research/compositional-reasoning.md`, §10.3 row D21 and its register row
for the repository record. Also used: the underlying
`docs/research/compositional-reasoning-a.md` §5.2 and §8.3, and
`docs/research/design-iteration.md` §15 with `design-iteration-a.md` §10.4.
Access here is survey-mediated, with no fresh read of Klein et al. 2009. CR
reports that the repository record was read by one survey only. No primary
text is quoted beyond the surveys' short quotations.

**Kind.** CR's source classification is "requirement / re-conception". This
entry classifies the actual transformation as `requirement`. What makes the
move possible is the changed deployment promise. Deleting the mechanism
follows from it, and needs no separate move. Where no deployment loses
support, the record says so, as `offer-a-weaker-opt-in-variant`'s does.

**Lifecycle/trial rationale.** Active after seed admission. Untested, because
no actual application of this entry has been recorded. Known uses of this
exact entry: none. The source-reported cases remain source evidence only.

**Admission record.** Author: the commissioned seed session
`seed-environment-assumptions-k157`. Admitter: the same session, acting under
the repository owner's scope grant for the seed catalogue
(`strategy-catalogue-k29`). Independence: **self-admitted**. The author and the
admitter are one session, so admission supplies no independent support.
Rationale: the full entry was read against the entry form.
`requirement-coupling` answers `either`, because the source cases differ on
whether the delegated obligation is an atomic cross-failure result. The
triggered `requirement` field and the declared `transition` and `checkability`
fields are present. The broker near miss tests guarantee coverage
(well-formedness). The contrast tests a different fact: whether the component
is existing and already trusted (quality). The evidence register holds the
record.

**Revision record.** Substantive revision 1, the first admitted text.
Consumers identify this text by its enclosing VCS commit or export digest.

**Agent premise.** The human-era premise is that owning a mechanism is safer
than depending on an external component, because the team understands its own
code, and that migrating deployments is costly. An agent can rebuild a
mechanism cheaply, so building a mechanism is not the expensive part.
Verifying the mechanism and keeping it correct across changes are. Deleting
the mechanism therefore still removes the dominant cost. An agent can also
write the clause-by-clause coverage comparison quickly, but it may read a
component's guarantee more generously than the component's documentation
states it. Both are hypotheses for the trials.

## Examples

**Invented positive case.** A document-signing service keeps its own
append-only record store, with hash chaining, crash recovery and a
verification suite for each. It keeps that store so that it can run on plain
file storage. The inventory finds that every supported deployment except two
legacy installations already runs a managed ledger database. That database's
owner certifies it for an append-only, tamper-evident journal with atomic
appends. The comparison finds the journal's guarantee covers "each signed
record is durable, ordered and tamper-evident". The service owner authorises
the hard requirement, and the two legacy installations get a migration period.
The service reports missing ledgers at start-up. When no deployment reports a
missing ledger, the check starts refusing, and the chaining, recovery code and
their verification suite are deleted. The ledger stays in the trusted base.

**Invented contrast.** A team moves an access-control policy out of its core
service into a new sidecar that it writes and runs itself, and calls the
policy "delegated". The service's own checks shrink, but the sidecar is new,
the team owns it, and the policy's obligation is now owed by the sidecar. No
work is removed; it only moves across a process boundary. This tests the
existing-and-trusted (quality) condition, not the near miss's guarantee
coverage: the sidecar's guarantee may fully cover the policy. Keep the policy
where its owner verifies it, or treat the sidecar as an ordinary split with
its own boundary effect.
