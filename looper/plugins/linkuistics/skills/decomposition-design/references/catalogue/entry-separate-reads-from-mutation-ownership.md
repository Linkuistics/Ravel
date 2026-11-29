---
id: separate-reads-from-mutation-ownership
substantive-revision: 3
title: Separate the read representation from mutation ownership (command–query responsibility segregation)
kind: re-conception
entanglements: [split-invariant]
origin: adapted
lifecycle: active
trial: untested
admission: self-admitted
aliases: [CQRS, command query responsibility segregation, read model]
conditional: [transition, requirement]
---

# Separate the read representation from mutation ownership

Adapted from row C22 of the combined decomposition-moves survey (DM:
`docs/research/decomposition-moves.md` in the Grove repository). The synthesis
carries it as row EK2.10. The cases below are invented; they are neither
executions nor results. Selection comes first: read the route, its
preconditions and the near miss before the application. The [guide](guide.md)
owns the vocabulary, questions and counter-move rules this entry answers to.

**Most systems should not use this move.** Its support is one practitioner
argument. Against it are a practitioner's warning, "For most systems CQRS adds
risky complexity" (Fowler 2011), a study of 19 systems naming five challenges,
and a first-hand year's report (all via DM-A §4.5). The entry exists to tell
the few cases where it fits from the many where it does not. Read the
contraindications before the application.

Mutable state was grouped under owners to suit how it is read or navigated,
such as the screen that shows it or the object graph a report walks, not to
suit the rules its writes must keep. A rule's state then ends up across owners
drawn for reads. The move serves reads from a distinct representation whose
shape and freshness are declared, so that the owners of writes can be drawn
around their invariants and keep them (DM-B M8).

Where the read representation is current at every read, or every published
read's contract permits its declared lag, the move keeps every promise,
whoever currently reads it and whether or not every known reader would accept a
stale value. Where a published read promised a writer its own change, or a
freshness the lag can exceed, and that read now comes from a lagging
representation, the move drops the promise. That branch earns no preservation
credit, and its [requirement change](#requirement-change) record must be
complete before the move is applied there.

## Selection

**Entanglement.** An invented clinic system groups each patient's
appointments, prescriptions and invoices under a patient record, because the
front-desk screen shows them together. The rule "a prescription's dose stays
within the limit for the patient's other prescriptions" is kept by the
patient record, but the pharmacy unit also writes prescriptions through its
own stock records, drawn to suit the pharmacy's stock screen. Two owners write
prescriptions, both drawn for screens, and neither can check the dose rule
alone.

### Route: split-invariant

**Choose when:** A named invariant's state spans owners because ownership was
drawn to serve a read or navigation shape; the owners can be redrawn around
the invariant; the read shape cannot then be served by an ordinary query over
the redrawn owners' state; and the published reads can be served by a separate
representation at a declared freshness that each read's contract permits. Check [the preconditions](#conditions),
especially the read-shape condition and the second-model condition.

**Predicate origin:** adapted. **Evidence:** [Evidence](#evidence), mechanism
claim. The read shape dictating ownership, the distinct read representation,
the declared shape and freshness, and the single-store exception are DM C22's
(Vernon 2011, part II, via DM-B M8). The counter-evidence is DM-A's (§4.5).

**Routing answer:** yes.
**Question revision:** 2.
**Routing rationale:** the `split-invariant` question asks whether one owner
can serialise every invariant-threatening operation within the required
resource bounds. The move frees the owners of writes from the read shape, so
each invariant's writes can be given one owner that serialises them; reads
never threaten the invariant. Where no one owner can serialise the redrawn
writes, freeing reads does not help, and the `no` stream's partitioned
alternatives apply.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

**Boundary effect:** separates serving reads from owning writes. Before, each
owner served the reads of its state; afterwards, a read representation
serves them. A responsibility under one owner is separated, so the current-unit
regroup alternative is owed: where the read shape coincides with a true
invariant, merge the read-shaped owners into one unit that serves both (see
[Relations](#relations)).

<a id="conditions"></a>
### Conditions and route scope

**Signals:**

- `split-invariant`: an owner's boundary is justified by a screen or report
  ("they are shown together"), and a rule over its state is also written
  through another owner.
- `split-invariant`: a proposal to redraw owners around an invariant is
  rejected because a screen or report would then need data from several
  owners.

| Precondition | Type | Evidence needed; enabling work if absent |
|---|---|---|
| Ownership follows a read or navigation shape, not the invariant | Well-formedness | Name the read that justified each owner and the invariant that spans them. If owners already follow invariants, there is nothing for the move to free |
| The owners can be redrawn so one owner holds each invariant's state | Well-formedness | Design the redrawn owners first, with [one consistency unit per invariant](entry-one-consistency-unit-per-invariant.md) |
| The read cannot be served by an ordinary query over the redrawn owners' state | Quality | Try the query. "A simple single-store query may need no second model" (DM-B M8); a query or database view that meets the read's cost is not a second model |
| Each published read's contract permits the read representation's declared freshness | Preservation | Name each published read's freshness promise. Readers' tolerance does not retract it. A read published as showing a writer its own write, or within a freshness the lag can exceed, is served from the owner, or its requirement record is completed first |
| Observable behaviour is preserved, including each read's content once current | Preservation | Replay reads before and after, comparing contents after the representation catches up |
| The team can maintain a second model and its relationship to the owners | Quality | Name who keeps the representation's definition in step with the owners' and how it is checked. The reported challenges are a steep learning curve, missing tooling and rebuilding projections (Overeem et al. 2021, via DM-A §4.5) |
| Serving a published read from a lagging representation is authorised | Authority | Where a published read promised a writer its own change, or a freshness the lag can exceed, the owner decides, and the [requirement change record](#requirement-change) is completed first |

**Contraindications and alternatives.** In most systems, keep one model: an
ordinary query or view over the owners' stores serves the read, and the
practitioner warning against the style applies (Fowler 2011, via DM-A §4.5).
If the read shape only enlarged one owner, shrink it with
[shrink a unit to its true invariants](entry-shrink-a-unit-to-its-true-invariants.md),
which assembles readings from the parts. If the problem is stores that
disagree after writes, not a read shape, see
[one authoritative log with derived views](entry-one-authoritative-log-with-derived-views.md).
If navigation between owners is what lets one owner write another's state, use
[hold an identity and resolve it explicitly](entry-hold-an-identity-and-resolve-it-explicitly.md).

**Near miss.** An invented shop's order screen shows the customer's name
beside each order, and a designer proposes a separate read model for the
screen. It looks like a read shape spanning owners. But orders already refer
to customers by identity, each owner keeps its own rules, and the screen joins
them in one query. The distinguishing fact is the read-shape condition:
ownership does not follow the screen, so there is no invariant for the move to
free, and a second model would add only cost.

**Forces.** Owners drawn by invariants keep their rules; reads get the shape
they need without distorting writes (DM-B M8). The costs are additional models,
joins or projections, stale reads and duplicated definitions (DM C22), and the
reported challenges of the related event-sourced style (DM-A §4.5). The
evidence is one practitioner argument against a practitioner warning and a
perception study; no outcome data exists either way (DM-A disagreement table).

## Application

1. Name the invariant, the owners it spans, and the read that justified each
   owner.
2. Redraw the owners around the invariant; list the reads that no longer fit.
3. For each such read, first try an ordinary query or view over the redrawn
   owners. Stop here for every read it serves.
4. For each remaining read, define the read representation: its shape, its
   source owners, how it is kept current and its declared freshness.
5. Build it beside the old read, compare contents, then switch readers one at
   a time.
6. Record each representation's definition, source and freshness, and who keeps
   it in step with the owners.

**Transition (conditional field).** The old owners serve reads until each read
representation is built and compared; writes move to the redrawn owners one
invariant at a time. Published reads keep being served by the owners until
the lagging-read branch's requirement record is complete, whether or not a
known reader relies on them.

<a id="requirement-change"></a>
**Requirement change (conditional field).** Mandatory on the lagging-read
branch: a published read promised that a writer sees its own change, or a
freshness the lag can exceed, and the move serves it from a representation that
can lag. The branch is keyed on what the read published, not on which readers
are known or on whether every reader would accept a stale value. Where the
representation is current at every read, or no published read promised this,
record that finding instead and leave the rest empty. Keep the record with the campaign's
requirement record, apart from the decomposition work, so that the lag does not
pass for a simplification.

- **Current promise:** the published read and its freshness.
- **Proposed revision:** the read comes from the representation, with its lag
  stated.
- **Classification:** whether the freshness is a required user outcome, an
  external compatibility constraint, an incidental choice or a proposed
  revision (DM C58), with the evidence. Any still-published promise needs its
  contract owner's decision, even if labelled incidental. Only an evidenced
  never-published incidental choice, or an authorised revision, lets this
  branch proceed. An owed never-published outcome still needs its accounting
  and its owner's approval for a drop.
- **Affected consumers:** each reader that reads its own writes or relies on
  the freshness. An empty inventory, or all known readers inside the change,
  does not authorise dropping a published guarantee.
- **Authorising owner:** the party who owns the published contract, and the
  recorded decision. The branch stays a proposal until it exists.
- **Alternatives that keep the promise:** serve that read from the owner; keep
  the representation current within the write; or leave the design as it is.

## Result

**Contracts.** Each invariant's writes have one owner, drawn around it.
Reads that an ordinary query cannot serve come from a representation that
declares its shape, source and freshness. Commands keep explicit owners.

**Preserved obligations.** Preserve each invariant and each read's content once
current.

| Obligation | Disposition and discharger | Check |
|---|---|---|
| Keep the invariant across read-shaped owners | Moved to the one owner drawn around it | Writes to the invariant's state go through that owner only |
| Serve the read shape | Moved from the owners to the read representation, or to an ordinary query | Contents compared after catch-up |
| Keep the representation in step with the owners | Introduced, owned by a named party | A definition change in an owner is reflected, or refused, in the representation |
| Let a writer read its own change | Where a published read promised it, dropped on the published lagging-read branch, on the owner's recorded authorisation, with no preservation credit, whether or not a known reader remains; kept where the read comes from the owner. Not owed where no read promised it | The published read's contract and the requirement record; the reader inventory scopes who is affected, not whether a record is owed |
| Keep each published read within its promised freshness | Where a published read promised a bound the representation's lag can exceed, dropped on the published lagging-read branch, on the owner's recorded authorisation, with no preservation credit, whether or not a known reader remains; kept where the lag stays within the bound or the read comes from the owner | The representation's measured lag against each published bound, and the requirement record; a comparison of contents after catch-up cannot establish the bound |

**Costs and failure modes.** A second model and its maintenance; projections;
stale reads; duplicated definitions. The move fails where an ordinary query
would have served the read, where readers need their own writes, and where the
team cannot keep two models in step.

## Check and recovery

Check **preservation** by comparing each read's content before and after, once
the representation has caught up, and by replaying writes that the invariant
constrains. These are proposed checks, not results.

Check **improvement** with one recorded change to an invariant: does it touch
only its owner? And with one recorded change to a screen: does it touch only
the read representation? Falsifiers include a write still made through a
read-shaped owner, a representation whose definition has drifted from its
owners', and a published read-your-writes or freshness promise served from the
representation with no requirement record because every known reader would
accept the lag.

**Inverse/recovery.** Serve the reads from the owners again, and retire the
representation. The redrawn owners can stay: they do not depend on it.

## Relations

Targets without admitted entries are deliberately named, unlinked alternatives.

| Type | Target | Condition and reason |
|---|---|---|
| `enables` | [Put each invariant's state in one consistency unit](entry-one-consistency-unit-per-invariant.md) | Owners can be drawn around an invariant once reads no longer need them shaped otherwise |
| `alternative-to` regroup | [Put each invariant's state in one consistency unit](entry-one-consistency-unit-per-invariant.md) | The read shape coincides with a true invariant: merge the read-shaped owners into one unit that serves both |
| `alternative-to` | [Shrink a unit to its true invariants](entry-shrink-a-unit-to-its-true-invariants.md) | The read shape enlarged one owner; shrink it and assemble readings from the parts |
| `alternative-to` | [Hold an identity and resolve it explicitly](entry-hold-an-identity-and-resolve-it-explicitly.md) | Navigation between owners, not a read shape, lets one owner write another's state |
| `alternative-to` | [One authoritative log with derived views](entry-one-authoritative-log-with-derived-views.md) | Several stores disagree after writes; the read representations are views of one log |
| `alternative-to` | Baseline: an ordinary query or view over the owners | The query meets the read's cost; the usual case |

## Evidence

**Origin.** Adapted from the combined research's C22 transformation. The
routing predicate, preconditions, near miss, cases and field structure are our
synthesis. They are not quotations or claims that the cited authors endorsed
this entry. No source code, diagram or long passage is reproduced.

| Claim | Support and limits |
|---|---|
| Distinct read projections can leave commands with an explicit existing write owner during migration | Cloud Adoption [CQRS](https://kgb1001001.github.io/cloudadoptionpatterns/Coexistence-Patterns/Command-Query-Responsibility-Separation/), solution / adapter / event-backbone / CDC paragraphs, via catalogue-evolution CE-32 (fresh public primary read; A). General-form mechanism evidence only. Legacy business rules remain behind the write adapter; this supplies neither read-shaped ownership, feasible invariant redraw, the ordinary-query exclusion nor declared freshness/preservation. Its event-log topology is recorded, not adopted as a definition of all CQRS or this entry's procedure |
| A navigation or query shape dictates mutable ownership; serve reads through a distinct representation; reads declare shape and freshness; commands keep explicit owners | DM C22 and DM-B M8: Vernon 2011, part II (A, practitioner argument). One source |
| Extra models, joins, projections; stale reads; duplicated definitions; a simple single-store query may need no second model | DM C22's cost column (DM-B M8) |
| "For most systems CQRS adds risky complexity" | DM-A §4.5 and its disagreement table: Fowler 2011 (A) |
| Five challenges across 19 systems; "extremely coupled and yet excruciatingly opaque" | DM-A §4.5: Overeem et al. 2021 (M; perceptions, not outcomes); Kiehl 2019 (R). Both concern event sourcing with CQRS, not a read model alone |
| Support with caveats from Young and Fowler 2005 | DM-A's disagreement table; the survey records the caveats, not their text |
| The separation is catalogued at the API scale, driven by query cost rather than by ownership | Stocker & Zimmermann's Segregate Commands from Queries, also known as "Introduce Command Query Responsibility Segregation (CQRS)" (full access). Its before-condition is an endpoint that "cohesively bundles all operations dealing with a particular domain concept", some modifying state and some only retrieving it, with smells including "Expensive queries slow down the execution of write operations"; its mechanics move the read-only operations to "a new endpoint, the Read Model API", and then decide on the data stores. Via the catalogue-moves register, CM-25 (A). Its trigger names no invariant and no read-shaped ownership, so the catalogue's name gives no alias here; the CQRS alias was already carried |
| Choose the consistency deliberately | Stocker & Zimmermann: "Decide between strict and eventual consistency consciously" (Segregate Commands from Queries). Via the catalogue-moves register, CM-25 (A). Supports the freshness precondition and the lagging-read branch |
| **Recorded, not adopted:** published read models add data coupling | Stocker & Zimmermann: "read models and event messages sent as Data Transfer Objects (DTOs) over APIs increase the data coupling between clients and providers". Via the catalogue-moves register, CM-25 (A). It belongs to publishing the read representation over an API, a delivery this entry does not prescribe, so it is not added to the costs |
| The routing answer, near miss, boundary effect and lagging-read branch | New synthesis |
| This catalogue form improves selection or transfer | Hypothesis only; no application or comparative result for this entry |

**What each source preserves.** Vernon's argument keeps each invariant with
the owner drawn around it (DM-B M8). Stocker & Zimmermann's refactoring keeps
the interface: "The messages and operations stay the same when applying this
refactoring", though the resource address may change and a gateway or version
mediator keeps old clients working. Our reading: that mediator is
[contain compatibility at a boundary](entry-contain-compatibility-at-a-boundary.md),
and the catalogue states no invariant the endpoints' owners keep. This entry's
preservation preconditions are its own (catalogue-moves register §8.1).

**Mining provenance.** Exact material used: the repository surveys
`docs/research/decomposition-moves.md` §8.3 row C22;
`docs/research/decomposition-moves-b.md` row M8; and
`docs/research/decomposition-moves-a.md` §4.5's long-term experience table,
its walk-away table and its disagreement table. Access is survey-mediated, not
a fresh primary-source read. Short quotations are the surveys' quotations of
their sources.

The catalogue-moves merge used `docs/research/catalogue-moves-a.md` CM-25, §1
(access and licences), §4 (inverse pairs) and §8.1. Its access was full for
the *Interface Refactoring Catalog*. The quotations are the register's, which
it checked against its saved source texts. The catalogue is CC BY-ND, so it is
summarised and briefly quoted, never adapted. Its stated inverse, Merge
Endpoints ("Merge Endpoints reverts it"), is this entry's recovery at the API
scale; it gets no relation row, because the admitted entry that carries Merge
Endpoints as an alias merges units that change together, a different route.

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
against the entry form; `split-invariant` answers `yes` because freeing
ownership from the read shape lets one owner serialise each invariant; the
order-screen near miss tests the read-shape condition. The counter-evidence is
carried as the first warning and contraindication. The evidence register holds
the record.

**Revision record.** Substantive revision 3. Consumers identify this text by
its enclosing VCS commit or export digest. Revision 1 was the first admitted
text. Revision 2, by `publication-scoping-incidental-label-b-k553`, repairs
the requirement branch's Classification bullet under the guide's Conditional
fields rule: a still-published promise labelled incidental needs its contract
owner's decision, only an evidenced never-published incidental choice or an
authorised revision lets the branch proceed, and an owed never-published
outcome still needs its accounting and approval for a drop. Changed with it as
a material claim: the opening claim, the route's last clause, the freshness
precondition and the Transition were keyed on whether readers accept the lag,
and are keyed on what each published read promised, so a readers' tolerance
never retracts a published read-your-writes or freshness guarantee; the
field's trigger covers a freshness the lag can exceed as well as
read-your-writes; Affected consumers says an empty inventory retracts no
published guarantee; the obligation row, a new falsifier and the positive case
agree. The routes, routing answers, signals, near miss, contrast and relations
are unchanged, and no quotation was added. Revision 1 had no recorded
application, so no exposure is carried. An editorial
change by `moves-invariants-and-effects-k198` merged the catalogue-moves
register's CM-25 as evidence, with no alias, recording one cost without
adopting it and stating what each source preserves. No claim changed.

Editorial CE-32 evidence by `evolution-state-transition-k514` retained, at
that change, substantive revision 1, the seed admission and untested standing;
revision 2, above, is current now. The direct
public draft read supplies only the existing distinct-read/explicit-command-owner
mechanism in general form; no alias, route, condition, step or promise changes.
The research register's CE-32 and CAP-S11 strand, unsupported fields and
old/new locator mapping are recorded in
`docs/catalogue-evidence/evolution-state-transition-k514.md` in the Grove
repository. No source prose, code or figure is reproduced or adapted.

Revision 3, by `publication-scoping-incidental-label-b-integrate-k572`
integrating review `publication-scoping-incidental-label-b-review-k571` (F6),
accounts for the freshness the widened field recognises: Result gains an
obligation row for keeping each published read within its promised freshness,
checked by the representation's measured lag, since a comparison of contents
after catch-up cannot establish it, and the read-your-writes row is owed only
where a read promised it. The routes, routing answers, signals, near miss,
contrast and relations are unchanged, and no quotation was added. No earlier
revision had a recorded application, so no exposure is carried.

**Agent premise.** DM-B records the human premise that people avoid duplicated
models, and the hypothesis that agents may maintain them cheaply, provided
their relationship stays checkable. The reported costs include a steep
learning curve, which may matter less to an agent, and missing tooling and
rebuilds, which do not depend on who does the work. All are hypotheses for the
trials.

## Examples

**Invented positive case.** In the invented clinic, draw one prescriptions
owner around the dose rule. The front-desk screen and the pharmacy's stock
screen each need prescriptions joined with other owners' data at a volume one
query cannot serve, so each gets a read representation refreshed on every
prescription change, declared current within seconds. Neither screen's
published read promises more than that, so no published promise is dropped; its
users' habits are not the test.

**Invented contrast.** An invented staff rota grouped shifts under each
department because the rota screen shows departments, and the rule "no one
works two overlapping shifts" spans departments. Ownership follows the screen,
unlike the near miss. Redraw shifts under a per-person owner; the rota screen
is then one query over shifts grouped by department. The failing condition is
the second-model condition: an ordinary query serves the read, so no read
representation is built.
