---
id: restate-a-requirement-in-observable-terms
substantive-revision: 1
title: Restate a requirement over phenomena the machine can observe, with the domain assumption stated (problem frames; introduce an accuracy goal)
kind: requirement
entanglements: [requirement-coupling]
origin: adapted
lifecycle: active
trial: untested
admission: self-admitted
aliases: [restate over shared phenomena, introduce an accuracy goal, defined estimate]
conditional: [requirement, transition, checkability]
---

# Restate a requirement in observable terms

Adapted from row C59 of the combined decomposition-moves survey (DM:
`docs/research/decomposition-moves.md` in the Grove repository), which the
synthesis carries as row EK8.2. The cases below are invented. They are not
executions or results. Selection comes first: read the route for your tag, its
preconditions and the near miss before the application. The [guide](guide.md)
owns the vocabulary, questions and counter-move rules that this entry answers
to.

This is a **requirement** move. The machine stops promising the original
requirement directly. It promises a specification over what it can observe,
and the original requirement then holds only while a stated domain assumption
holds. The move earns no preservation credit where that assumption fails. Its
[requirement change](#requirement-change) field states what must be decided
before it is applied.

## Selection

**Entanglement.** A requirement refers to something the machine cannot
observe or control, such as the physical stock in a bin, or to the future,
such as "after the last digit". No machine specification alone can satisfy
it. So the machine cannot be specified or checked apart from the world it
serves: every proposal couples it to more of that world, or leaves its
correctness undefined. The coupling comes from the requirement's wording, not
from a design choice.

### Route: requirement-coupling

**Choose when:** A requirement refers to a phenomenon the machine neither
observes nor controls, or to the future; a defined estimate over phenomena the
machine shares with its environment, together with a stated domain
assumption, implies the requirement; each gap that the assumption leaves can
be given its own explicit requirement and owner, or named as an anomaly; and
the requirement's owner can authorise the restatement. Check
[the preconditions](#conditions), especially the implication and the
assumption's truth in the domain.

**Predicate origin:** adapted. **Evidence:** [Evidence](#evidence), mechanism
claim. The source cases are the warehouse and telephone cases of Zave and
Jackson 1997, and Letier and van Lamsweerde's 2002 tactics.

**Routing answer:** either.
**Question revision:** 2.
**Routing rationale:** the `requirement-coupling` question asks whether the
coupling arises from a promised atomic result across independently failing
parties. The source cases fall on both sides. In the warehouse case, the
machine's record and the physical stock must agree, and shipping failures
change the stock independently of the record, which gives `yes`. The telephone
case refers to the future inside one party, and nothing fails independently,
which gives `no`. The move applies in both cases.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

**Boundary effect:** separates. Before the move, the machine nominally owns
the whole requirement. After it, the machine owns its specification over the
shared phenomena. The domain carries the stated assumption, and each new
explicit requirement, such as a periodic count, has its own owner. One
responsibility is therefore split across several owners. The current-unit
regroup counter-move is owed. Its nomination is to make the phenomenon
observable to the machine, so that one owner keeps the requirement (see
Relations).

<a id="conditions"></a>
### Conditions and route scope

Conditions below apply to the one route.

**Signals:**

- `requirement-coupling`: nobody can say how to test the machine against a
  requirement, because the requirement names a state of the world that the
  machine never sees.
- `requirement-coupling`: designs for one requirement keep adding sensors,
  feeds or manual steps to the machine's core, and it still cannot guarantee
  the result.

| Precondition | Type | Evidence needed; enabling work if absent |
|---|---|---|
| The requirement refers to a phenomenon the machine neither observes nor controls, or to the future | Well-formedness | List the requirement's phenomena and mark each as shared with the machine, controlled by it, or neither (Zave & Jackson 1997, via DM-A). If every phenomenon is already shared, nothing needs restating |
| A defined estimate over shared phenomena and a stated domain assumption together imply the requirement | Well-formedness | Write the implication: the machine specification plus the domain assumption implies the requirement (Jackson 2000, via DM-A). If no assumption closes it, add new explicit requirements, or do not apply the move |
| The domain assumption holds in the domain, and its known exceptions are named | Preservation | Gather domain evidence, such as loss rates, sensor faults or human behaviour. An assumption that is known to fail routinely does not preserve the requirement |
| Each gap the assumption leaves is covered by a new explicit requirement with an owner, or is named as an anomaly | Preservation | For each exception, name the requirement that detects or repairs it, such as a periodic count, and who owns it. Otherwise record the anomaly in the requirement change record |
| The requirement is classified before it is restated | Preservation | The calling process's classification of the promise (DM C58). The restatement changes what the machine promises, even where the original was never achievable |
| The requirement's wording, not a design choice, is what forces the coupling | Quality | Show that no machine specification alone can satisfy the requirement, or that each proposal couples the machine to more of the world. An unsupported prediction makes this a probe candidate |
| The requirement's owner authorises the restatement | Authority | The owner of the requirement decides. A design session alone cannot decide which exceptions the users will accept |

**Contraindications and alternatives.** If the phenomenon can be made
observable at an acceptable cost, for example with a sensor or a feed from its
owner, make it shared instead, and the machine keeps the requirement. If the
assumption is known to fail routinely, restate nothing yet. Either make the
phenomenon observable, or change the promise outright
([Weaken an over-specified promise](entry-weaken-an-over-specified-promise.md)).
If the requirement already refers only to shared phenomena, leave it as it
is. If a trusted component, rather than the world, is what the requirement
relies on, delegate to it
([Delegate an obligation to a trusted component](entry-delegate-an-obligation-to-a-trusted-component.md)).

**Near miss.** A tool-lending library's catalogue promises to show which tools
are on the shelf. Restating it as "tools not checked out", under the
assumption "every removal passes the checkout desk", looks like the warehouse
case. But members routinely take tools from an unstaffed after-hours rack
without checking them out. The assumption is known to be false, so the
restated specification does not imply the requirement. The distinguishing
fact is whether the assumption holds in the domain (preservation). Make the
rack observable, or change the promise with its owner.

**Forces.** The restatement gives the machine a specification that it can
satisfy and that can be checked. It makes the domain assumption and each gap
explicit. The original requirement now holds only while the assumption holds.
New requirements, and their owners, are needed to cover the gaps, and users
may observe the named anomalies. (DM C59; Zave & Jackson 1997; Letier & van
Lamsweerde 2002)

<a id="requirement-change"></a>
**Requirement change (conditional field).** Complete this record before
applying the move. Keep it with the campaign's requirement record, apart from
the decomposition work, so that the change cannot pass for a simplification.

- **Current promise:** the requirement as stated, with its unobservable or
  future phenomena marked.
- **Proposed revision:** the machine's specification over shared phenomena,
  defined as an estimate in the positive terms of the original, such as the
  "expected quantity" in a bin. Include the stated domain assumption, and each
  new explicit requirement with its owner.
- **Classification:** state the requirement's class under the calling
  process's classification (DM C58), with its evidence. Record the owner's
  decision to keep or retire it separately from its class.
- **Affected consumers:** each user or system that relies on the original
  requirement, and which of the named anomalies it can observe. Also list the
  promises derived from the requirement.
- **Authorising owner:** the party who owns the requirement, and the recorded
  decision. The move stays a proposal until that decision exists.
- **Alternatives that keep the promise:** make the phenomenon observable, so
  that the machine keeps the requirement, or leave the design as it is.
  Register these before the revision is chosen.

## Application

1. The designer lists the requirement's phenomena and marks which the machine
   shares, which it controls, and which lie outside it or in the future.
2. The designer defines an estimate over the shared phenomena and writes the
   domain assumption that links it to the requirement.
3. The designer lists the assumption's known exceptions. Each gets a new
   explicit requirement with an owner, or is named as an anomaly.
4. The designer classifies the requirement and completes the requirement
   change record. The requirement's owner decides. Without that decision the
   move stays a proposal.
5. The machine is specified and checked against the estimate alone. The
   assumption is checked by its own evidence, and each new requirement is
   checked by its owner.

**Transition (conditional field).** Where a system already publishes the
original requirement, its users rely on the stronger wording. Publish the
restated specification, the domain assumption and the named anomalies before
anything changes. Put the new explicit requirements, such as a periodic count
and its correction, into operation while the old wording still stands. Each of
these is a supported stopping state. Retire the old wording only after the
owner's decision. Until then, the old wording is still promised to its users,
although no mechanism guarantees it.

**Verification benefit (conditional field).** The property is the machine's
specification over shared phenomena. Before the move no machine-only check
existed, because the requirement referred to the world. After it, the machine
can be checked in isolation against its specification. The composition
obligations that remain are the domain assumption, which only domain evidence
can check, and each new explicit requirement, which its owner checks. The
requirement is established only by the three together. A machine that passes
its own check shows nothing about the requirement where the assumption fails.

## Result

**Contracts.** The machine guarantees its specification over the shared
phenomena. The domain assumption is stated and not guaranteed by the machine.
The owners of the new explicit requirements guarantee them. The requirement
record names the restatement, the assumption, the anomalies users may observe,
and who authorised the change.

**Preserved obligations.** Preserve the original requirement wherever the
domain assumption holds, and every machine behaviour that did not depend on
the old wording.

| Obligation | Disposition and discharger | Check |
|---|---|---|
| Deliver the original requirement | Moved: to the conjunction of the machine's specification, the stated domain assumption and the new explicit requirements | The written implication, and each part's own check |
| Deliver the requirement where the domain assumption fails | Dropped, on the owner's recorded authorisation, with no preservation credit. Each case is named as an anomaly, or covered by a new explicit requirement | The requirement record's anomaly list |
| Satisfy the specification over shared phenomena | Introduced in the machine | The machine's tests against the estimate |
| Detect and correct the gaps the assumption leaves, such as a periodic count | Introduced, as new explicit requirements with named owners | Each owner's check, such as a count reconciled with the estimate |
| Keep the domain assumption true, or report when it fails | Introduced in the domain. The machine does not guarantee it | Domain evidence, such as observed loss rates |

**Costs and failure modes.** The requirement fails where the assumption
fails, and restating it does not change that. A weakly evidenced assumption
turns a real gap into an unnoticed one. The new requirements need owners and
effort, and the anomalies are visible to users. A restatement can pass for a
simplification if the dropped cases are not recorded.

## Check and recovery

Check **preservation** by confirming the written implication and testing the
domain assumption against domain evidence, including its named exceptions.
Also confirm that each exception has an owner or an anomaly record. An
exception found in the domain that has neither falsifies preservation. So does
a user who relied on a case the record drops without naming it. These are
proposed checks, not results.

Check **improvement** by showing that the machine can be checked against its
specification with no model of the unobservable phenomena. Falsifiers are a
machine check that still needs the unobservable phenomenon, and an estimate
that is not defined in shared phenomena alone.

**Inverse/recovery.** Before the old wording is retired, withdrawing the
restatement changes no machine behaviour. After retirement, restoring the
original wording is a new requirement change. It needs the phenomenon made
observable, or it returns the coupling.

## Relations

Targets without admitted entries are deliberately named, unlinked
alternatives.

| Type | Target | Condition and reason |
|---|---|---|
| `alternative-to` | Baseline: leave as is | The requirement already refers only to shared phenomena, or its owner does not authorise the restatement |
| `requires` | Classify the obligation before changing it: the calling process's classification of the promise (DM C58; a process step, not an entry) | Every application; the classification decides whether the restatement may proceed |
| `alternative-to` regroup | Make the phenomenon observable to the machine, so that one owner keeps the requirement (unlinked) | A sensor, feed or report from the phenomenon's owner is affordable. The machine then specifies against the phenomenon directly |
| `alternative-to` | [Weaken an over-specified promise](entry-weaken-an-over-specified-promise.md) | The assumption is known to fail routinely, and the owner accepts a weaker promise outright |
| `alternative-to` | [Delegate an obligation to a trusted component](entry-delegate-an-obligation-to-a-trusted-component.md) | What the requirement relies on is a trusted component's guarantee, not the world outside the machine |
| `alternative-to` | [State what a component assumes of its environment](entry-state-environment-assumptions.md) | The assumption concerns the order of calls or messages at an interface, not phenomena in the world |
| `inverse-of` | Restore the original wording (unlinked) | Users need the unrestated requirement; a new requirement change that needs the phenomenon made observable |

## Evidence

**Origin.** Adapted from DM's C59 transformation. The routing predicate,
precondition typing, requirement change record, near miss, cases and field
structure are our synthesis. They are not quotations or claims that the cited
authors endorsed this entry. No source code, diagram or long passage is
reproduced.

| Claim | Support and limits |
|---|---|
| A requirement over phenomena the machine cannot observe is restated as a defined estimate, with new explicit requirements for the gap and a stated domain assumption | DM C59 and DM-A §3.2 report Zave & Jackson 1997 (A): the warehouse's expected quantity in a bin, with new requirements for shipping failure and periodic stock inventories, where "refinement is not possible" before the restatement |
| A requirement that refers to the future is restated over present events | DM-A §3.2 reports Zave & Jackson 1997 (A): the last dialled digit becomes a digit followed by four seconds of silence |
| The machine's specification and the domain properties together imply the requirement | DM-A §3.1 and DM §10.1 report Jackson 2000 (A) |
| Goals that no single agent can monitor or control are refined into subgoals that one agent each can realise, with tactics such as Introduce Accuracy Goal | DM-A §3.2 reports Letier & van Lamsweerde 2002 (T, with case studies), including a theorem that five unrealisability conditions are complete |
| The restatement fails when the domain assumption does | DM C59's stated failure mode; DM-A row 51 |
| The machine's specification is the system's responsibility and the domain assumption is not (the Contracts and the Boundary effect) | Benveniste et al.'s contract theory (CSD; A for its method), read by the catalogue-coordination register (CC-49): "Some requirements are under the responsibility of the system under development ... Other requirements are not under the responsibility of the system". The record does not say which of CSD's two texts, the 2018 monograph or INRIA report RR-8147, holds the sentence. Consistent with the Contracts, which say that the machine does not guarantee the domain assumption, and with the Boundary effect's split of one responsibility across owners, and no more. The sentence says nothing of phenomena the machine cannot observe, of an estimate or of the implication |
| The routing answer, the precondition typing, the regroup nomination and the near miss | New synthesis |
| This catalogue form improves selection or transfer | Hypothesis only; no application or comparative result for this entry |

The move's sources are one survey's corpus (DM-A only). DM records no
disagreement, and DR reports no accessible industrial evaluation of problem
frames. CSD, in the contract-theory row, is consistent with two fields and
supports no part of the move itself.

**Mining provenance.** Exact material used: the repository survey
`docs/research/decomposition-moves.md`, §8.8 row C59 and its case table. Also
used: the underlying `docs/research/decomposition-moves-a.md` §3.1, §3.2 and
row 51, and `docs/research/design-representations-a.md` §2.5 on shared
phenomena and control. Access here is survey-mediated, with no fresh read of
the primaries. No primary text is quoted beyond the surveys' short quotations.

The catalogue-coordination merge used `docs/research/catalogue-coordination-a.md`
CC-49 and §1 (access and licences). The register read CSD's method chapters
and meta-theory in full. It holds none of the quotations that the rows above
credit to DM, so those rows stay the survey's. The quotation credited to it is
its own, checked against its saved source texts. The record grades CSD's
methodological claims A without assigning its sentences; the letter on that
row is our assignment. CSD is summarise-only, and
nothing here adapts its wording. The evidence register's disposition for CC-49
lists the rest.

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
independent failure. The triggered `requirement` field and the declared
`transition` and `checkability` fields are present. The lending-library near
miss tests whether the assumption holds (preservation). The contrast tests a
different fact: whether the phenomenon is already shared (well-formedness).
The evidence register holds the record.

**Revision record.** Substantive revision 1, the first admitted text.
Consumers identify this text by its enclosing VCS commit or export digest. An
editorial change by `coordination-environment-assumptions-k369` merged the
catalogue-coordination register's CC-49 as evidence: CSD's split of
requirements by responsibility, consistent with the Contracts and the Boundary
effect and no more. No alias, signal, precondition, route or relation was
added. No claim changed.

**Agent premise.** The human-era premise is that listing phenomena and
writing domain assumptions is specialist requirements work, which teams skip.
An agent can list phenomena, and draft the implication and its exceptions,
cheaply. It cannot supply domain evidence that it does not have, and a drafted
assumption may read as settled when nobody has checked it. Both are hypotheses
for the trials.

## Examples

**Invented positive case.** A parking garage's display promises to show the
number of free spaces. The machine sees only the entry and exit gates. The
team had proposed a sensor in every bay, wired into the display's core, and
still could not say how to test the display. The restatement is: the display
shows capacity minus entries plus exits since the last recount. The domain
assumption is that every car passes a gate sensor. Its known exception is a
missed sensor reading. A new requirement covers it: the attendant recounts
nightly and resets the estimate. The garage owner authorises the change. The
display is now tested against gate events alone. The assumption is checked
against the recount differences.

**Invented contrast.** A shop's system promises to send a receipt when a
payment settles. The payment provider already sends the machine a settlement
event, so the phenomenon is shared. Restating it adds a domain assumption and
removes no coupling. This tests the unobservable-phenomenon
(well-formedness) condition, not the near miss's assumption truth. Leave it
as it is.
