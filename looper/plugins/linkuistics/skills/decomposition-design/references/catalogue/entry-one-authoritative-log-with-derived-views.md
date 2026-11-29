---
id: one-authoritative-log-with-derived-views
substantive-revision: 3
title: Replace dual writes with one authoritative log and derived views
kind: re-conception
entanglements: [split-invariant]
origin: adapted
lifecycle: active
trial: untested
admission: self-admitted
aliases: [log as the source of truth, event sourcing, replace dual writes with a log]
conditional: [transition, requirement]
---

# Replace dual writes with one authoritative log and derived views

Adapted from row C35 of the combined decomposition-moves survey (DM:
`docs/research/decomposition-moves.md` in the Grove repository). The synthesis
carries it as row EK2.9. The cases below are invented; they are neither
executions nor results. Selection comes first: read the route, its
preconditions and the near miss before the application. The [guide](guide.md)
owns the vocabulary, questions and counter-move rules this entry answers to.

**The practical record is mostly against the full style.** The one
multi-system study found reports perceptions, not outcomes, and names five
challenges; a first-hand year calls the result "extremely coupled and yet
excruciatingly opaque" (DM-A §4.5). Read the contraindications before the
application.

An application writes each change to several stores, such as a database, a
search index and a cache, and each must end up saying the same thing. Dual
writes give "permanent inconsistency" when one write succeeds and another
fails or they interleave (Kleppmann 2015, via DM-A §2.2). The move makes one
append-only log of changes the only thing the application writes. Every store
becomes a view built by consuming the log in order, and can be rebuilt from
it. The views agree eventually, and a reader of a view may not see its own
write yet.

Where every published read's contract permits the views' lag, the move keeps
every promise, whoever currently reads it and whether or not every known reader
would accept a stale value. Where a published read promised that a writer sees
its own write, or a freshness the lag can exceed, and that read is now served
from a view, the move drops the promise. That branch earns no
preservation credit, and its [requirement change](#requirement-change) record
must be complete before the move is applied there.

## Selection

**Entanglement.** An invented recipe site writes each new recipe to its
database, then to its search index, then to a recommendation store. When the
index is down, the recipe is saved but never found; when two edits race, the
index keeps the older text. The rule "every store reflects the same recipes"
spans three stores, each written by the application, and no store can check
it alone.

### Route: split-invariant

**Choose when:** A named rule requires several stores to reflect the same
changes; the application writes each store itself; every store's content can
be computed by consuming an ordered record of the changes; and every published
read of a store has a contract that permits it to lag the record. Check [the preconditions](#conditions),
especially the rebuildable-view condition and the read-your-writes condition.

**Predicate origin:** adapted. **Evidence:** [Evidence](#evidence), mechanism
claim. The dual-write failure and the log with derived views are DM C35's
(Kleppmann 2015); the eventual-consistency and no-read-your-writes contract is
DM C35's resulting-contract column.

**Routing answer:** yes.
**Question revision:** 2.
**Routing rationale:** the `split-invariant` question asks whether one owner
can serialise every invariant-threatening operation within the required
resource bounds. The log is that owner: it fixes one order for every change,
and each view follows that order, so no two writers can leave stores
disagreeing in a way the log does not resolve. Where one log cannot carry the
write rate or order, the move is unavailable, and the `no` stream's
partitioned alternatives apply.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

**Boundary effect:** separates keeping each store current from the unit that
makes changes. Before, the application wrote every store; afterwards, it
appends to the log and each view's builder owns its view. A responsibility
under one owner is separated, so the current-unit regroup alternative is owed:
keep the stores that must agree under one transaction owner (see
[Relations](#relations)).

<a id="conditions"></a>
### Conditions and route scope

**Signals:**

- `split-invariant`: stores that should agree disagree after a partial
  failure, and the repair is a reconciliation job that rereads one store to fix
  another.
- `split-invariant`: two writers' changes reach two stores in different
  orders, and the stores disagree about which change came last.

| Precondition | Type | Evidence needed; enabling work if absent |
|---|---|---|
| Each store's content can be computed by consuming the changes in order | Well-formedness | Write each view's builder. A store written as a side effect that cannot be replayed, such as a sent email or a payment, is not a view; see the outbox alternative |
| Every writer of every store is listed | Well-formedness | Trace the writes. A writer that bypasses the log creates a store the log does not explain |
| Each published read's contract permits a view that lags the log, including a writer reading its own change | Preservation | Name each published read's freshness promise. Readers' tolerance does not retract it: a read published as showing a writer its own write, or within a freshness the lag can exceed, needs that read served from the log's owner, or the stores kept in one transaction, or the requirement record completed first |
| Observable behaviour is preserved once views catch up | Preservation | Replay change sequences and compare every store after the views settle, before and after the move |
| The change format can be versioned, views rebuilt, and data erased where required | Quality | Plan event versioning, projection rebuilds and erasure from an append-only record: three of the five challenges reported across 19 systems (Overeem et al. 2021, via DM-A §4.5) |
| The team can reason about flows that are "not explicit in any program text" | Quality | Name where each flow will be documented and how it survives the tooling (DM-A walk-away table). An unsupported prediction makes the move a probe candidate |
| Retiring a published read-your-writes or freshness guarantee is authorised | Authority | Where a published read promised a writer its own change, or a freshness the lag can exceed, the owner decides, and the [requirement change record](#requirement-change) is completed first |

**Contraindications and alternatives.** If a published read promises writers
their own changes, whether or not a known reader relies on it, or
the stores are few and can share a database, keep them under one transaction
owner with
[one consistency unit per invariant](entry-one-consistency-unit-per-invariant.md).
If the second write is a message rather than a view, use the
[transactional outbox](entry-transactional-outbox.md). If the only redundant
store is a computable answer inside one store, use
[derive redundant state](entry-derive-redundant-state.md). If the goal is only
to move data between stores during a migration, dual writes with backfill
([dual write, backfill and switch](entry-dual-write-backfill-and-switch.md)) or
replication
([replicate and switch](entry-replicate-and-switch-with-a-reverse-stream.md))
are the transition techniques (ES survey §4.2), not this design.
Practitioners warn that the full style is rarely worth it: Fowler, of the
related read-model style, "For most systems CQRS adds risky complexity"
(via DM-A §4.5).

**Near miss.** An invented shop saves each order and then emails the customer
a confirmation; sometimes the order commits and the email is lost. A designer
proposes a log with the email as a derived view. It looks like a dual write:
two outcomes must agree. But an email cannot be rebuilt by replaying the log
without sending it again. The distinguishing fact is the rebuildable-view
condition: the second outcome is an external effect, and the design needs a
message sent if and only if the order commits, which the outbox supplies.

**Forces.** One ordered record removes the cross-store rule from the writer and
makes each store rebuildable (Kleppmann 2015). The costs are eventual
consistency with no read-your-writes, event versioning, projection rebuilds,
erasure from an immutable record, a steep learning curve and missing tooling
(Overeem et al. 2021), and coupling hidden in the log: "extremely coupled and
yet excruciatingly opaque" (Kiehl 2019). Both reports are via DM-A §4.5; the
study measures practitioners' perceptions, not outcomes.

## Application

1. Name the stores that must agree, the rule, and every writer of each.
2. Define the change record: what one entry says, its identity and its
   version.
3. Write each view's builder from the change record, and state its lag.
4. Make the application append to the log instead of writing a store, one
   store at a time, building that store from the log and comparing it with the
   old one.
5. Remove the application's direct writes once each view matches.
6. Record the log's owner, the change format, each view's builder and lag, and
   the erasure and rebuild procedures.

**Transition (conditional field).** Existing stores hold data the log never
recorded. Seed the log from a snapshot of the authoritative store, or build
each new view from a snapshot plus the log. Run each view beside its old store
and compare before switching readers; dual running catches some semantic
differences between stores and misses others (ES survey §4.2). Published reads
keep their current form until the freshness branch's requirement record is
complete, whether or not a known reader relies on it.

<a id="requirement-change"></a>
**Requirement change (conditional field).** Mandatory on the
freshness branch: a published read promised that a writer sees its own
change, or a freshness bound the view's lag can exceed, and the move serves
that read from a view that can lag. The branch is keyed on what the read published, not
on which readers are known or on whether every reader would accept a stale
value. Where no published read promised this, or the read is served from the
log's owner, record that finding instead and leave the rest empty. Keep the record with the
campaign's requirement record, apart from the decomposition work, so that the
lag does not pass for a simplification.

- **Current promise:** the published read and its read-your-writes or
  freshness guarantee.
- **Proposed revision:** the read returns the view's state, with its lag
  stated.
- **Classification:** whether the promised read-your-writes, or the freshness
  bound, is a required user outcome, an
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
- **Alternatives that keep the promise:** serve that read from the
  authoritative store; keep that store and the view in one transaction; or
  leave the design as it is.

## Result

**Contracts.** The application appends each change to one ordered log. Each
store is a view built from the log in order, with a stated lag, and can be
rebuilt from it. Views agree once they have consumed the same prefix of the
log.

**Preserved obligations.** Preserve every store's settled content and each
reader's view at the freshness it needs.

| Obligation | Disposition and discharger | Check |
|---|---|---|
| Keep the stores in agreement | Moved from the writer's dual writes to the log's order and each view's builder | Stores compared after the views settle |
| Repair stores after a partial failure | Removed as reconciliation; replaced by rebuilding a view from the log | A view rebuilt from the log equals the running one |
| Version, rebuild and erase | Introduced, owned by the log's owner | The versioning and erasure procedures exercised |
| Let a writer read its own change | Where a published read promised it, dropped on the freshness branch, on the owner's recorded authorisation, with no preservation credit, whether or not a known reader remains; kept where that read is served from the authority. Not owed where no read promised it | The published read's contract and the requirement record; the reader inventory scopes who is affected, not whether a record is owed |
| Keep each published read within its promised freshness | Where a published read promised a bound the view's lag can exceed, dropped on the freshness branch, on the owner's recorded authorisation, with no preservation credit, whether or not a known reader remains; kept where the lag stays within the bound or the read is served from the authority | The view's measured lag against each published bound, and the requirement record; a comparison of contents after catch-up cannot establish the bound |

**Costs and failure modes.** Eventual consistency; event versioning; rebuild
time; erasure from an append-only record; infrastructure the design cannot run
without; flows hidden in the log. The move fails where a store is an
unreplayable effect, where a reader needs its own write, and where the team
cannot trace a flow through the log.

## Check and recovery

Check **preservation** by replaying change sequences and comparing each store
after its view settles, before and after the move. These are proposed checks,
not results.

Check **improvement** with one recorded change: add a new store that must agree
with the others. Does it need only a new view builder, with no change to the
writer? Falsifiers include a writer still writing a store directly, a view that
cannot be rebuilt, a flow that nobody can trace without running the system, and
a published read-your-writes or freshness promise served from a view with no
requirement record because every known reader would accept the lag.

**Inverse/recovery.** Restore the application's writes to each store, freeze
the log, and keep a reconciliation job for the disagreement the dual writes
bring back.

## Relations

Targets without admitted entries are deliberately named, unlinked alternatives.

| Type | Target | Condition and reason |
|---|---|---|
| `alternative-to` regroup | [Put each invariant's state in one consistency unit](entry-one-consistency-unit-per-invariant.md) | The stores that must agree can share one database and be updated in one transaction; readers keep read-your-writes |
| `alternative-to` | [Transactional outbox](entry-transactional-outbox.md) | The second outcome is a message or an external effect, not a rebuildable view |
| `alternative-to` | [Derive redundant state](entry-derive-redundant-state.md) | The redundant answer lives inside one store and can be computed there |
| `alternative-to` | [Separate reads from mutation ownership](entry-separate-reads-from-mutation-ownership.md) | The problem is a read shape, not stores that disagree; a read model need not be built from a log |
| `alternative-to` | Baseline: leave as is, with a reconciliation job | Disagreement is rare, detectable and cheap to repair |

## Evidence

**Origin.** Adapted from the combined research's C35 transformation. The
routing predicate, preconditions, near miss, cases and field structure are our
synthesis. They are not quotations or claims that the cited authors endorsed
this entry. No source code, diagram or long passage is reproduced.

| Claim | Support and limits |
|---|---|
| Dual writes give "permanent inconsistency"; append to a log and derive views | DM C35 and DM-A row 30 (§7.5), and DM-A §2.2 quoting Kleppmann 2015 (A). One survey's corpus (A only) |
| Views are eventually consistent, with no read-your-writes | DM C35's resulting-contract column |
| Five challenges: event versioning, a steep learning curve, lack of technology, rebuilding projections, privacy | DM-A §4.5: Overeem et al. 2021 (M; 19 systems and 25 engineers; perceptions, not outcomes) |
| "extremely coupled and yet excruciatingly opaque" | DM-A §4.5: Kiehl 2019 (R; one first-hand year) |
| "For most systems CQRS adds risky complexity" | DM-A §4.5 and its disagreement table: Fowler 2011 (A); said of the related read-model style |
| Flows are not explicit in program text; projections and replay need the infrastructure | DM-A's walk-away table (event sourcing and CQRS: partial) |
| Dual running catches some store differences and misses others; replication as an alternative to dual writes for migration | ES survey §4.2 (`docs/research/existing-system-recomposition-a.md`): Discord, Figma (R). Cited for the transition only |
| The routing answer, near miss, boundary effect and freshness branch | New synthesis |
| This catalogue form improves selection or transfer | Hypothesis only; no application or comparative result for this entry |

**Mining provenance.** Exact material used: the repository surveys
`docs/research/decomposition-moves.md` §8.5 row C35;
`docs/research/decomposition-moves-a.md` row 30 (§7.5), §2.2's
state-ownership paragraph quoting Kleppmann 2015, §4.5's long-term experience
table, its walk-away table and its disagreement table; and
`docs/research/existing-system-recomposition-a.md` §4.2. Access is
survey-mediated, not a fresh primary-source read. Short quotations are the
surveys' quotations of their sources.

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
against the entry form; `split-invariant` answers `yes` because the log orders
every change; the order-confirmation near miss tests the rebuildable-view
condition. The counter-evidence is carried as the first warning,
contraindications and costs. The evidence register holds the record.

**Revision record.** Substantive revision 3. Consumers identify this text by
its enclosing VCS commit or export digest. Revision 1 was the first admitted
text. An editorial change by `seed-state-moves-k184` linked the now-admitted
dual-write-backfill-and-switch (EK11.16) and
replicate-and-switch-with-a-reverse-stream (EK11.17) entries in the
contraindication that names the migration techniques, keeping its wording; no
claim changed. Revision 2, by `publication-scoping-incidental-label-b-k553`,
repairs the requirement branch's Classification bullet under the guide's
Conditional fields rule: a still-published promise labelled incidental needs
its contract owner's decision, only an evidenced never-published incidental
choice or an authorised revision lets the branch proceed, and an owed
never-published outcome still needs its accounting and approval for a drop.
Changed with it as a material claim: the opening claim, the route's last
clause, the lag precondition, the contraindication and the Transition were
keyed on whether readers tolerate or rely on the lag, and are keyed on what
each published read promised, so a readers' tolerance never retracts a
published read-your-writes or freshness guarantee; the field's trigger covers
a freshness the lag can exceed as well as read-your-writes; Affected
consumers says an empty inventory retracts no published guarantee; the
obligation row, a new falsifier and the positive case agree. The routes,
routing answers, signals, near miss, contrast and relations are unchanged, and
no quotation was added. Revision 1 had no recorded application, so no
exposure is carried.

Revision 3, by `publication-scoping-incidental-label-b-integrate-k572`
integrating review `publication-scoping-incidental-label-b-review-k571` (F6),
accounts for the freshness the widened field recognises: the field's branch is
named the freshness branch, Classification asks about the promised read-your-
writes or freshness bound, and Result gains an obligation row for keeping each
published read within its promised freshness, checked by the view's measured
lag, since a comparison of contents after catch-up cannot establish it. The
read-your-writes row is owed only where a read promised it. The routes, routing
answers, signals, near miss, contrast and relations are unchanged, and no
quotation was added. No earlier revision had a recorded application, so no
exposure is carried.

**Agent premise.** The reported costs are partly human: a steep learning curve
and flows that people cannot trace. An agent may learn the style cheaply, but
flows "not explicit in any program text" are as hidden from an agent reading
one unit as from a person. Both are hypotheses for the trials; the machine
costs (versioning, rebuilds, erasure) do not depend on who does the work.

## Examples

**Invented positive case.** An invented library catalogue writes each book
change to its database, a search index and a public feed, and the three
drift apart after outages. Append each change to a log; the database, index and
feed are built from it, and each states its lag. The index's published read
promises results within minutes of a change and none for a writer's own edit
at once, so no published promise is dropped; the readers' habits are not the
test.

**Invented contrast.** An invented banking app writes each transfer to its
ledger and to the balance shown on the next screen, and the customer must see
the new balance immediately. Every store is rebuildable from the changes,
unlike the near miss. The failing condition is the read-your-writes condition:
keep the ledger and balance in one transaction instead.
