---
id: expand-migrate-contract
substantive-revision: 3
title: Expand, migrate, contract (parallel change)
kind: enabling
entanglements: [transition-obstacle]
origin: adapted
lifecycle: active
trial: untested
admission: self-admitted
aliases: [parallel change, expand and contract, transition period, new interface old implementation, deprecate obsolete interfaces]
conditional: [transition, requirement]
---

# Expand, migrate, contract

Adapted from row S4 of the existing-system survey (ES:
`docs/research/existing-system-recomposition-a.md` §5.1 in the Grove
repository), which the synthesis carries as row EK11.4. The cases below are
invented; they are neither executions nor results. Selection comes first: read
the route, its preconditions and the near miss before the application. The
[guide](guide.md) owns the vocabulary, questions and counter-move rules this
entry answers to. The skill's existing-system path owns kept stopping states,
mixed-version rules and the retirement record this entry relies on.

The move has three phases. **Expand**: the provider adds the new form of an
interface beside the old one and serves both. **Migrate**: each consumer moves
from the old form to the new at its own pace. **Contract**: once no consumer
uses the old form, the provider removes it. The recurring failure is the third
phase never running (ES §3.4). Where the old form is published, offered by the
provider's contract to parties outside the change, removing it drops a
promise, even when every known consumer has moved to the new form or none is
known, and its [requirement change](#requirement-change) record must be
complete first.

## Selection

**Entanglement.** A provider's interface must change incompatibly: a renamed
operation, a changed parameter or result shape, a new data format. Its
consumers cannot all change in the same working step as the provider. They
are released separately, owned by others, or simply too many for one step
that keeps the system working. Changing the provider breaks every consumer
not yet changed; waiting for all of them blocks the target.

### Route: transition-obstacle

**Choose when:** Reaching the target changes an interface incompatibly; some
consumers of the old form cannot change in the same working step as the
provider; the old and new forms can be told apart at the interface, so the
provider can serve both; and a named owner will run the contract step against
a removal condition stated before the expand step. Check
[the preconditions](#conditions), especially coexistence and the contract
step's owner.

**Predicate origin:** adapted. **Evidence:** [Evidence](#evidence), mechanism
and failure mode; the predicate adapts S4's precondition (old and new forms can
coexist), and the owner-before-expand qualification is synthesis from S4's
named failure and ES §3.4.

**Routing answer:** either.
**Question revision:** 1.
**Routing rationale:** the `transition-obstacle` question asks whether
externally held state or consumers must move to reach the target. The move
applies in both cases. Published consumers, other teams' code or clients
released on their own schedules moving to the new form is the `yes` branch,
and so are the readers and writers of a versioned message or record format. Callers all held
inside one codebase, but too many to change in one step that keeps the system
working, move no externally held consumer: that is the `no` branch, where the
obstacle is the size of the step. Applicability implies neither answer, and
neither answer decides whether the old form was published: that is the
requirement record's test, whoever currently uses the form.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

**Boundary effect:** none. The provider owns the interface before, during and
after, and serves both forms while they coexist. Each consumer keeps its own
responsibility and changes only which form it calls. No responsibility leaves
its current owner, and no current grouping is separated, so no regroup is
owed. Moving stored data that the old form wrote is a state move, assessed as
its own move.

<a id="conditions"></a>
### Conditions and route scope

The route above is this entry's only tag; every condition applies to it,
except the last, which applies only where the old form is published.

**Signals:**

- `transition-obstacle`: an interface change is blocked because some
  consumers are released, owned or deployed separately from the provider.
- `transition-obstacle`: a wide internal rename or signature change cannot
  land in one step that keeps the build and the suite green.

| Precondition | Type | Evidence needed; enabling work if absent |
|---|---|---|
| Old and new forms can be told apart at the interface: a request, message or record shows which form it uses | Well-formedness | Give the new form a distinct name, version or tag. A changed meaning under an unchanged name cannot coexist with the old one |
| Serving both forms leaves the old form's contract unchanged for consumers that have not moved, including where both forms read and write shared state | Preservation | Run the old form's tests and traffic before and after the expand step. Where both forms touch shared state, record the supported reader/writer pairs under the existing-system path's mixed-version rules |
| The consumers of the old form are inventoried, and each one's use of either form is observable | Preservation | Record which consumer calls which form before migrating. An unknown consumer surfaces only at the contract step, as a failure |
| A named owner runs the contract step, against a removal condition stated at the expand step | Authority | Name them before expanding. Without an owner the expand step only adds a second form (ES §3.4); leave the design as is instead |
| Where the old form is published, its owner authorises retiring it and each earlier loss of a published element, such as a ratchet's refusal of a published party's new use | Authority | The requirement change record below, under the existing-system path's retirement rule. The decision is owed whoever currently uses the form, including after every inventoried consumer has moved or when none is known, and a label of incidental choice does not waive it. Serving registered clients from the old form does not stand in for it. Without the decision the old form stays, and the target is a permanent compatibility boundary, not a transition |

**Contraindications and alternatives.** If every caller is inside one change
that can land working, change the interface and all its callers together; the
extra phases buy nothing (ES §4.5, Linux's in-tree rule). That saves the
phases, not the record: where the old form was published, changing it in one
step still drops it, and the requirement record is owed. If some consumers
will never move and the owner accepts carrying the old form, keep it
permanently behind a compatibility boundary
([contain compatibility at a boundary](entry-contain-compatibility-at-a-boundary.md))
and label it permanent, not transitional. A format version that consumers read
is an interface and fits this move; moving the stored data itself to a new
store is a state move with its own authoritative writer:
[dual write, backfill and switch](entry-dual-write-backfill-and-switch.md). If
no one can own the contract step, leave the design as is: an unexecuted contract
step can leave the system "worse" off (Sato 2014, via ES).

**Near miss.** A parcel-tracking interface's `weight` field is to mean
kilograms instead of pounds, keeping its name and type. It looks like an
interface change that consumers must adopt at their own pace. But a request
cannot say which meaning it uses, so the provider cannot serve both. The
distinguishing fact is that the forms cannot be told apart, which fails the
coexistence precondition. Add a `weight_kg` field as the new form; the move
then applies.

**Forces.** The provider can change without breaking anyone, and every phase
is releasable. It pays for two forms while they coexist, and the migrate phase
is the longest one where consumers are external (ES S4). The contract step is
the one most often skipped (ES §3.4).

## Application

1. The designer names the interface, the old and new forms, and the
   consumers of the old form, and the migration owner names the contract
   step's owner and its removal condition.
2. **Expand.** The provider adds the new form beside the old, serves both,
   and records which consumer uses which form. The old form's checks pass
   unchanged.
3. **Migrate.** Each consumer moves to the new form in its own step, checked
   by its own tests. The use record shows the move.
4. **Contract.** When the removal condition holds, and for a published form
   the requirement record is complete with its owner's decision recorded,
   even if every inventoried consumer has moved or none is known, the contract
   step's owner removes the old form and the code that served it. The
   removal condition says when the owner may remove the form, never whether a
   record is owed.

The gating that keeps the contract step running is the completion gates'
concern (see Relations): a ratchet against new uses of the old form, and a
turndown with enforcement. A ratchet over uses inside the change is internal.
One that refuses a new use by a party the old form was published to stops
offering that part of the promise, so it falls under the requirement record,
and the owner's decision comes before the ratchet is enforced, not only before
the contract step.

**Transition (conditional field).** Stopping states: before the change; after
the expand step, both forms served and consumers on either; during migration;
and after the contract step. Each is operable. The expanded state is
acceptable as a final state only if its owner accepts carrying both forms,
and it is then a permanent compatibility boundary with its upkeep recorded,
not a stalled transition. The contract step's owner is the temporary owner of
the old form and its serving code. The removal condition is observable, such
as no use of the old form over a stated window with every inventoried
consumer moved. A ratchet against new uses by a party the form was published
to is enforced, for a published form, only once the requirement record covers
it. It says when the owner may retire the form, never whether a
record is owed: for a published form the requirement record's authorisation
also holds, because retiring the form drops it whoever has moved or if none is
known. Before the contract step, a consumer can move back to the old
form. After it, restoring the old form is a new expand step. Where the new
form writes data the old readers cannot read, recovery follows the
existing-system path's mixed-version and recovery rules.

<a id="requirement-change"></a>
**Requirement change (conditional field).** Mandatory where the old form is
published: the provider's contract offers it to parties outside the change,
such as separately released clients, other teams' code or other organisations'
integrations, or where a ratchet would refuse a new use by such a party. It is
mandatory even when every known consumer is inside the
change, has moved to the new form or none is known, since the promise was
published whoever currently uses it. Where the old form was never published,
record that finding instead and leave the rest empty. An old form that stays
offered exempts only the published elements it still offers. While the old
endpoint serves registered clients, a ratchet that refuses a new use by a party
the form was published to has already ended part of the offer, so the record
covers that earlier loss separately from the form's eventual retirement. Keep
the record with the campaign's requirement record, apart from the
decomposition work, so that dropping a form does not pass for a simplification.

- **Current promise:** the old form's published contract and any support
  window stated for it.
- **Proposed revision:** the new form's contract, with the old form named as
  dropped at the contract step, and any new-use offer a ratchet ends earlier
  named as dropped when the ratchet is enforced.
- **Classification:** whether the old form is a required user outcome, an
  external compatibility constraint, an incidental choice or a proposed
  revision (DM C58), and the evidence. A still-published old form needs its
  contract owner's decision even if labelled an incidental choice. Only an
  evidenced never-published incidental choice, or an authorised revision, lets
  this branch proceed. A never-published outcome the old form was owed to
  deliver still needs its accounting and its owner's approval for a drop.
- **Affected consumers:** each inventoried consumer of the old form, and any
  whose use the inventory cannot see; or the finding that none is known, which
  does not retract the promise.
- **Authorising owner:** the party who owns the provider's published contract,
  and the recorded decision.
- **Alternatives that keep the promise:** keep the old form permanently behind
  a compatibility boundary, or leave the design as is.

## Result

**Contracts.** While both forms exist, the provider serves each under its own
contract, and each consumer relies on the form it calls, except a published
party's new-use offer that a ratchet has ended. After the contract step, the
provider serves the new form only. Where the old form was published, the
requirement record names it as dropped, with any new-use offer a ratchet ended
earlier, and who authorised each, whether or not a known consumer remained.

**Preserved obligations.** Every consumer's behaviour through the form it
calls, while that form exists.

| Obligation | Disposition and discharger | Check |
|---|---|---|
| Serve the old form's contract | Unchanged, by the provider, until the contract step, except a published party's new-use offer that a ratchet ends earlier, which is dropped on the owner's recorded authorisation with no preservation credit although the form stays offered. Then, where the old form was never published, removed once every caller has moved; where published, dropped on the owner's recorded authorisation, with no preservation credit, whether or not a known consumer remains | The old form's tests while it exists; the use record and requirement record when a ratchet is enforced and at the contract step |
| Serve the new form's contract | Introduced for the provider | The new form's tests |
| Keep the forms consistent where they share state | Introduced for the provider, while both exist | The supported reader/writer pairs, exercised where the existing-system path's rules require it |
| Record which consumer uses which form | Introduced for the migration owner | The use record matches the inventory |
| Move each consumer | Introduced for each consumer's owner | That consumer's tests on the new form |
| Run the contract step | Introduced for the named owner | The old form and its serving code are absent once the removal condition holds |

**Costs and failure modes.** Two forms to maintain and test; confusion over
which form is current (ES S4). A migrate phase that never ends keeps both
forms indefinitely, and one partly finished migration makes consumers
suspicious of taking part in the next (Larson 2018a, via ES §3.4). Removing a
published old form drops it, even after every inventoried consumer has moved
or when none is known, so the owner's decision gates the contract step.

## Check and recovery

Check **preservation**: the old form's tests and traffic are unchanged by the
expand step, and each consumer's tests pass after its move. These are
proposed checks, not results.

Check **improvement**: after the contract step, one form remains, the old
form's serving code is gone, and no consumer calls the old form. Falsifiers
include an old form still served after its removal condition held, a new use
of the old form during migration, a consumer first found by the contract
step's failure, and a published old form removed, or a published party's
new use refused by a ratchet, with no requirement record because every
inventoried consumer had moved or none was known.

**Inverse/recovery.** Before the contract step, withdraw the new form once no
consumer uses it; the old form is unchanged, except that a published new-use
offer a ratchet ended returns only by a new decision of its owner. After the
contract step,
restoring the old form is a new expand step, and data written only in the new
form stays in it. A published old form that was dropped returns only by a new
decision of its owner.

## Relations

Targets without admitted entries are deliberately named, unlinked alternatives.

| Type | Target | Condition and reason |
|---|---|---|
| `alternative-to` | Baseline: leave as is | The interface change is not needed, or no one can own the contract step |
| `alternative-to` | Change the interface and every caller in one step (unlinked) | Every caller is inside one change that can land working |
| `alternative-to` | Compatibility contained at a boundary: keep the old form permanently: [contain compatibility at a boundary](entry-contain-compatibility-at-a-boundary.md) (EK11.18) | Some consumers will never move, and the owner accepts carrying the old form |
| `alternative-to` | [Dual write, backfill and switch](entry-dual-write-backfill-and-switch.md), reconciling the stores (EK11.16) | The stored data itself must move to a new store, rather than an interface or format version change |
| `alternative-to` | [Branch by abstraction](entry-branch-by-abstraction.md) | The interface can stay; only the implementation behind it changes |
| `creates-need-for` | A ratchet against new uses of the old form: the existing-system path's retirement row (not a catalogue entry) | Every application; the contract step needs a gate as well as an owner (ES §3.4) |
| `creates-need-for` | [Deprecate with enforcement](entry-deprecate-with-enforcement.md) | Every application; the contract step needs a gate as well as an owner (ES §3.4) |
| `inverse-of` | Withdraw the new form (unlinked) | Structural only, before the contract step; after it, restoring the old form is a new expand step |

## Evidence

**Origin.** Adapted from ES's S4 transition strategy. The routing predicate
adapts S4's precondition; its qualifications, the typed preconditions, the
near miss, cases and field structure are our synthesis. They are not
quotations or claims that the cited authors endorsed this entry. No source
code, diagram or long passage is reproduced.

| Claim | Support and limits |
|---|---|
| Concurrent old/new service while consumers migrate | MAP [Two in Production](https://api-patterns.org/patterns/evolution/TwoInProduction), Context/Solution/Example/Related Patterns, via catalogue-evolution CE-19 (fresh public primary read; A). General-form mechanism evidence only. A fixed rolling version count and cutting off laggards on the next release are not adopted: neither supplies this entry's inventory, owner, removal evidence or authorisation. Reported known uses remain unread leads, not applications of this entry |
| Three phases implement a backward-incompatible interface change safely, and the migrate phase is the longest for external clients | ES §3.1 and S4: Sato 2014 (A), crediting Kerievsky 2006. Pattern writing, not a reported evaluation |
| An unexecuted contract step can leave the system "worse" off than before | ES §3.1 and §13: Sato 2014 (A). ES §13 records the disagreement over whether a transition must finish (Fowler 2004a; Müller 2020) |
| The removal step is the one most often skipped | ES §3.4: Rahman et al. 2016 (M), cited in S4 for the skipped contract step though its subject is release toggles; Wright 2020 ch. 15 (A), that advisory deprecation never finishes; Calçado 2015 (R); Larson 2018a (A) |
| Migration windows for external consumers are long | ES §4.2 and §4.5: Ambler & Sadalage 2006 (A), database transition periods of quarters or years; the Python 2 sunset (R); Kula et al. 2018 (M), client lag |
| Callers inside one change can move with the interface | ES §4.5: Linux kernel documentation (A), which changes in-tree callers with the interface |
| The database form: a transition period in which both the old and the new access are served, then the old form and its scaffolding are removed The catalogue-wide device of *Refactoring Databases* (A, with first-hand practice claims). Fowler & Sadalage 2016, "Evolutionary Database Design": "A transition phase is a period of time when the database supports both the old access pattern and the new ones simultaneously. This allows older systems time to migrate over to the new structures at their own pace." Ambler & Sadalage 2006, chapter 3 excerpt: "When the transition period has expired, the original schema plus any scaffolding code is removed and the database retested." Rename Column's synchronisation trigger "must be invoked by any change to the data row", which is this entry's shared-state obligation. Via the catalogue-moves register, CM-80 |
| The forms can coexist only when they can be told apart; a changed meaning under a kept interface needs a new one | OORP, Deprecate Obsolete Interfaces (A): the move is feasible because "The old and the new interfaces can coexist for a period of time." (L883), and "If you want to keep the interface but change the semantics, you may need to introduce a new component and deprecate the old one." (L938). The second supports the near miss. Via the catalogue-moves register, CM-80 |
| The contract step needs an owner, a removal condition and a gate | OORP: "Clients are free to ignore deprecation." (L928) and "It can be hard to decide when to really retire a deprecated component." (L936). Ambler's agiledata.org essay (§8): "Requires capability to schedule, and then execute upon, removal of refactoring scaffolding once systems that access the data source are updated." Via the catalogue-moves register, CM-80 (A) |
| Not every change needs a window, and a window for external consumers is long | Ambler & Sadalage 2006, chapter 3 excerpt: "Not all database refactorings require a transition period.", and the period "typically" runs "several quarters, if not years". Via the catalogue-moves register, CM-80 (A). The first supports the contraindication for callers inside one change; the second is the same book as the Ambler & Sadalage 2006 row above, not a second strand |
| The routine-scale form, for callers inside one codebase | Beck's New Interface, Old Implementation tidying (free draft post; A): "Implement the interface you wish you could call & call it. Implement the new interface by simply calling the old one", with "(you can inline the implementation later after migrating all other callers)". Opdyke's thesis orders additions before deletions inside one refactoring (§8.5; A). Via the catalogue-moves register, CM-80. Both support the `no` branch |
| A limit on preserving behaviour at every step | Opdyke: "There are cases where states of temporary inconsistency might be desirable, for example when replacing one algorithm with another." (§11.2; A), via the catalogue-moves register, CM-80. Recorded, not adopted: where the implementation is replaced behind a kept interface, [branch by abstraction](entry-branch-by-abstraction.md) is the named alternative |
| Other catalogues use the device inside their own moves | *Interface Refactoring Catalog*: redirect stubs and deprecation in Move Operation, Rename Endpoint and Extract Information Holder (A; summarised, as the catalogue is CC BY-ND). Fowler's Parallel Change bliki entry, by Danilo Sato, is Sato 2014 above and adds no independent strand. Via the catalogue-moves register, CM-80 |
| Stages that each leave a working system are worth having | Rechtin: "Complex systems will develop and evolve within an overall architecture much more rapidly if there are stable intermediate forms than if there are not." (Rechtin 1997; full). Via the catalogue-forces register, CF-80 (A). Supports, in general form, what the Forces count as a benefit, that every phase is releasable, and what the Transition field asks of each stopping state, that it is operable. It does not show that this move's phases are releasable, which is the entry's own claim, and Rechtin claims faster evolution, which this entry does not. The sentence names no interface, supplier or exposure, so no route tells the entries that route `transition-obstacle` apart for it. It is cited here, in the first entry the register names for the candidate, and in no other. That is a visible trade-off: [branch by abstraction](entry-branch-by-abstraction.md) counts a releasable system among its own Forces with no such source beside it. Beck's sentence on reversible decisions, from the same record, is cited in [separate exposure from deployment](entry-separate-exposure-from-deployment.md), whose Forces state that benefit |
| **Recorded; supports no field:** re-architecting after release to clients | Lakos: "Once released to clients, however, the already arduous task of re-architecting a subsystem will invariably become qualitatively more intractable, often insurmountably so." (the record gives a CppCon 2016 slide and *Large-Scale C++* Vol. I §2.3 for his strand, at summary access, and does not say which holds the sentence). Via the catalogue-forces register, CF-80 (A). The sentence speaks of re-architecting a subsystem after its release. It names no interface that changes and no consumer that cannot change in the provider's step, so it states neither clause of the Entanglement. It is consistent with the Entanglement and the first signal, and no more is claimed. It is as consistent with the other entries whose consumers are outside the change, such as [contain compatibility at a boundary](entry-contain-compatibility-at-a-boundary.md) and [deprecate with enforcement](entry-deprecate-with-enforcement.md), and is recorded once, here. The record does not say whether he considers a staged change, so "often insurmountably so" is recorded as his and is not read as a limit on this move |
| **Recorded, not adopted:** when to make a cut that is hard to reverse | Beck: "The value of tidying peaks just before the behavior change the tidying facilitates." Lakos: "Good physical design must be introduced / from the inception of an application." (the slide's line break). Via the catalogue-forces register, CF-80 and §4.4 (A). The register records that the sources disagree on when to decide a boundary, and reads the disagreement as partly one of scope, which is its inference: Lakos and Rechtin speak of physical or system architecture, Beck of code-level structure. Each of the two sentences is its author's advice on when to act. Neither is a condition here: the route is taken when an interface must change, whenever that is. Beck also says, with nothing on timing: "There are irreversible structure changes, or at least expensive-to-reverse structure changes, like extracting a service. Be more careful with those." That is consistent with the care this entry puts round the contract step, after which restoring the old form is a new expand step: an owner, a removal condition and, for a published form, a recorded authorisation. No more is claimed, since the sentence names no step of this move and no condition. Rechtin cites studies in which "75-90 percent of the end cost was determined up front", which the register did not read |
| Applied per unit small enough that all three phases fit one step, with an agent loop | ES §3.3 and §9.5: this repository's earlier modularity refactor plan (commit `8244f430a2ce`; R, one subject). Grove is a reserved trial system and this is its own repository's record, so the evidence is not independent of this catalogue and stays out of the examples |
| The coexistence and owner qualifications, the `either` answer and the published-form branch | New synthesis from those sources and the requirement-field pattern of `coarsen-a-chatty-interface`; no measured retrieval or application result |
| Removing the published old form at the contract step drops it whoever has moved, and the removal condition says only when the owner may retire it; a ratchet that refuses a published party's new use drops that offer when enforced, even while the old form stays offered | New synthesis: the guide's Conditional fields rule and the spec's `dropped` disposition applied to this entry's contract step and ratchet; no source quoted, no efficacy claim |
| This catalogue form improves selection or transfer | Hypothesis only; no application or comparative result for this entry |

**What each source preserves.** Beck's tidying and Opdyke's order preserve
the behaviour of one routine's callers inside one codebase, the `no` branch
only. OORP and the *Interface Refactoring Catalog* preserve an interface's
clients through the window, and OORP only as far as advisory deprecation
reaches them. *Refactoring Databases* preserves a schema's "behavioral and
informational semantics" (ch. 1, via the register) for every application that reads it, by
synchronisation scaffolding while both forms exist. This entry's preservation
claim, every consumer's behaviour through the form it calls while that form
exists, is the database form's. No source preserves a consumer's behaviour
after the contract step, and neither does this entry. The catalogue-forces
sources cited here (CF-80) are an observation, a heuristic and advice on
when to act, and preserve nothing.

**Terminology.** OORP's "published" interface is unstable and visible only
inside a subsystem, and its "public" interface is stable and system-wide
(Distinguish Public from Published Interface, L806). That is the reverse of
this entry's usage, in which a published form is one the provider's contract
offers to parties outside the change, whoever currently uses it. The terms are
not merged by spelling.

**Mining provenance.** Exact material used: the repository survey
`docs/research/existing-system-recomposition-a.md`, §3.1, §3.3, §3.4, §4.2,
§4.5, §5.1 row S4, §8.7, §9.3, §9.5 and §13, and the synthesis
`docs/research/decomposition-synthesis-a.md` §8.2 row EK11.4. The
classification categories are DM C58's, as the admitted requirement entries
state them. Access here is
survey-mediated, not a fresh primary-source read. No primary text is quoted
beyond the survey's short quotations, and no permission to reproduce primary
prose, code or figures is inferred from survey access.

The catalogue-moves merge used `docs/research/catalogue-moves-a.md` CM-80.
Access was full for OORP's Migration patterns, Beck's newsletter post,
Opdyke's thesis, the *Interface Refactoring Catalog* entries, Fowler and
Sadalage's 2016 article and *Refactoring Databases*' Rename Column entry;
partial for that book's chapter 3 excerpt; and a summary for the rest of it. The quotations are the register's, which it checked
against its saved source texts. OORP is CC BY-SA and the *Interface
Refactoring Catalog* CC BY-ND; the others are summarise-only. Their wording
is quoted, not adapted.

The catalogue-forces merge used `docs/research/catalogue-forces-a.md` CF-80,
§1 (access and licences), §4.4 and §5.3. Access was full for Rechtin's 1997
paper and for the free posts of Beck's newsletter, and summary for Lakos. The
quotations are the register's, which it checked against its saved source
texts. Lakos's CppCon 2016 slides permit adaptation and the rest is
summarise-only; nothing here adapts any source's wording. No alias: the
candidate names a force on a cut, not this move. The record lists Khononov's
legacy case, Service Cutter's Predefined Service and Kapferer's existing
services without a quotation, so none supports a field through it; the
evidence register's CF-80 disposition accounts for each. Beck's sentence on
a sequence of reversible decisions, from the same record, is cited in
`separate-exposure-from-deployment`.

**Lifecycle/trial rationale.** Active after seed admission; untested because
no actual application of this entry has been recorded. Known uses of this
exact entry: none. The source-reported uses remain source evidence only.

**Admission record.** Author: the commissioned seed session
`seed-coexisting-forms-k176`. Admitter: the same session, acting under the
repository owner's scope grant for the seed catalogue (`strategy-catalogue-k29`).
Independence: **self-admitted** — author and admitter are one session, so
admission supplies no independent support. Rationale: the full entry was read
against the entry form; the `either` answer follows because the move applies
whether the consumers that move are external or internal; the `requirement`
field is scoped to the published-form branch. The parcel-weight near miss
tests coexistence (well-formedness), distinct from the contrast's
one-step condition. The evidence register holds the record.

**Revision record.** Substantive revision 1, the first admitted text. Consumers
identify this text by its enclosing VCS commit or export digest. An editorial
change by `seed-completion-gates-k177` split the completion-gate row in two,
named the existing-system path's ratchet as the first row's target, and
linked the now-admitted deprecate-with-enforcement entry (EK11.23); no claim
changed. An editorial change by `seed-edge-interception-k183` linked the
now-admitted contain-compatibility-at-a-boundary entry (EK11.18) in the
permanent-boundary `alternative-to` row and its contraindication, keeping the
condition; no claim changed. An editorial change by `seed-state-moves-k184`
linked the now-admitted dual-write-backfill-and-switch entry (EK11.16) in the
state-move `alternative-to` row and its contraindication, keeping the
condition; no claim changed. An editorial change by `moves-transition-k197`
merged the catalogue-moves register's CM-80. It added three aliases, the
catalogues' evidence, a paragraph on what each source preserves and a note on
OORP's reversed terms. No claim changed. An editorial change by
`forces-transition-k270` merged the catalogue-forces register's CF-80:
Rechtin's stable intermediate forms as evidence, in general form, for the
releasable phases the Forces count as a benefit and the operable stopping
states the Transition field asks for, with no alias, route or relation.
Lakos's observation on release to clients is recorded as supporting no
field, and the sources' advice on when to make a cut that is hard to reverse
as not adopted. No claim changed.

Editorial evidence by `evolution-production-versions-k512` adds CE-19's
general-form coexistence support only. Substantive revision 1, its admission
and untested standing remain. Source access, unadopted policy and old/new
locator mapping: `docs/catalogue-evidence/evolution-production-versions-k512.md`
in the Grove repository. No alias, route or removal rule changes.

Substantive revision 2 is material: the `requirement` field is keyed on
publication, not on the consumer inventory, and holds even when every known
consumer is inside the change or has moved or none is known; its Classification
sentence states that a still-published form needs its contract owner's
decision whatever its label. The introduction, the authority precondition, the
contraindication, Application step 4 and its ratchet note, the Transition's
removal condition, Contracts, the obligation row, costs, falsifier, recovery,
the terminology note and both examples agree. Route, question revision,
aliases and relations are unchanged, and no source support changes.

Substantive revision 3 is material (review
`publication-scoping-compat-forms-review-k560`, F1): an old form that stays
offered no longer exempts the record wholesale. It exempts only the published
elements it still offers, so a ratchet's refusal of a published party's new
use is recorded although registered clients are still served. The Authority
precondition, the requirement paragraph, Contracts, the serving obligation
row and its check, the recovery and the evidence claim agree. Route,
question revision, aliases and relations are unchanged, and no source support
changes.

**Agent premise.** The human-era premise is that the contract step is skipped
because removal is labour-intensive and unrewarded, and its authors move on
(Rahman et al. 2016; Meinicke et al. 2020; ES §8.7). Documented evidence:
automated removal exists (Ramanathan et al. 2020, R, pre-LLM; Nikolov et al.
2025, R), and cheap generation moves the bottleneck to review (Wright 2020
ch. 22; Nikolov et al. 2025; ES §3.4). Hypothesis: agents make the migrate and
contract phases cheap to produce, so the contract step fails for want of an
owner and a gate rather than effort. Agents lose context between sessions, so
the use record and the removal condition must be written down (ES §3.4,
hypothesis).

## Examples

**Invented positive case.** A weather-station network's upload interface
takes a local-time `time` string. It is to take a UTC `observed_at` instead.
Stations belong to site owners, who update their firmware when they choose.
The network serves both fields and records which form each station sends; the
data-platform lead owns the contract step, with the condition that no station
has sent `time` for ninety days. The network's owner records the retirement
decision. The `time` field was published to station owners, so retiring it
drops it even once every station sends `observed_at`, or if no station were
known to send it. Test that the use record covers every registered station
before treating a quiet window as the condition.

**Invented contrast.** A report generator's internal `format_total` function
is to take a currency. It was never published, its nine callers are in the same
module, and one commit changes them all with the suite green. No consumer is
outside the step, so the extra phases add a second form and a removal to own
for nothing, and no requirement record is owed. Unlike the
near miss's indistinguishable forms, this fails the one-step condition: change
them together.
