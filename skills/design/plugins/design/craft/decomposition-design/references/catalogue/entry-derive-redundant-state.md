---
id: derive-redundant-state
substantive-revision: 3
title: Derive redundant state instead of storing it (separate essential from accidental state)
kind: re-conception
entanglements: [split-invariant]
origin: adapted
lifecycle: active
trial: untested
admission: self-admitted
aliases: [separate essential from accidental state, one authority with derived copies, replace derived variable with query, use official data source]
conditional: [transition, requirement]
---

# Derive redundant state instead of storing it

Adapted from row C19 of the combined decomposition-moves survey (DM:
`docs/research/decomposition-moves.md` in the Grove repository). The synthesis
carries it as row EK2.6. The cases below are invented; they are neither
executions nor results. Selection comes first: read the route, its
preconditions and the near miss before the application. The [guide](guide.md)
owns the vocabulary, questions and counter-move rules this entry answers to.

**The evidence is weak, and the entry says so.** The move rests on one
argument-grade source, read by both halves of the survey, so the agreement is
correlated rather than corroborated. That source's authors call their full
architecture "a purely hypothetical approach … not in any way been proven in
practice". The disclaimer is of that architecture, not of deriving one
redundant stored answer, but no surveyed source supplies practical evidence
for the move either.

Several stored answers must stay equal to a function of the same inputs: a
total beside its lines, a count beside its list, a status beside the records
it summarises. Every unit that writes an input must also update each stored
answer, so the rule "the answer equals its function of the inputs" is kept by
cooperation. The move keeps the inputs as the one authority and computes each
answer from them, on demand or into a cache with a stated freshness contract.
The answer stops being state anyone writes.

Where no published operation lets consumers write the stored answer, the move
keeps every promise, whoever currently writes it. Where a published operation
let consumers write the answer directly, whether as an override or as a write
that succeeds only for the value the function gives and refuses another,
deriving it drops that operation even when every known writer is inside the
change or none uses it. That branch earns no preservation credit, and its
[requirement change](#requirement-change) record must be complete before the
move is applied there.

## Selection

**Entanglement.** An invented library system stores each member's number of
loans beside the loan records. The lending unit increments the number, the
returns unit decrements it, and an overdue-writeoff unit deletes loan records
without touching it. Months later the numbers disagree with the records, and
the loan limit is enforced on the wrong figure. Each writer of loans must know
the rule, and no unit can check it alone.

### Route: split-invariant

**Choose when:** A named rule requires a stored answer to equal a function of
other stored inputs at every read; the answer is written by more than one unit,
or by a unit other than the inputs' owner; the function can be stated from the
inputs alone, or from a named snapshot of them; and computing it, directly or
into a cache refreshed under a stated contract, fits the read workload. Check
[the preconditions](#conditions), especially the pure-function condition and
the recalculation-cost condition.

**Predicate origin:** adapted. **Evidence:** [Evidence](#evidence), mechanism
claim. Keeping authoritative inputs and deriving results, with the
named-inputs contract, is DM C19's (Moseley & Marks 2006, via DM-A row 19 and
DM-B M3). The recalculation-cost and freshness conditions are DM C19's cost
column (DM-B M3).

**Routing answer:** yes.
**Question revision:** 2.
**Routing rationale:** the `split-invariant` question asks whether one owner
can serialise every invariant-threatening operation within the required
resource bounds. After the move, the only writes are to the inputs, which
their owner serialises; the derived answer cannot disagree with them because
nobody writes it. Where the inputs themselves span owners that cannot be
serialised, the move does not reach the rule, and the `no` stream's
partitioned alternatives apply.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

**Boundary effect:** none. Writers lose the obligation to update the stored
answer; the derivation belongs to the inputs' owner, or to a cache that owner
declares. No responsibility under one owner is separated, so the current-unit
regroup counter-move is not owed.

<a id="conditions"></a>
### Conditions and route scope

**Signals:**

- `split-invariant`: a stored count, total, flag or status disagrees with the
  records it summarises, and the repair is a script that recomputes it.
- `split-invariant`: adding a new way to change the inputs requires finding
  every stored answer that depends on them, and a review misses one.
- `split-invariant`: a unit's operations read a stored answer, and its tests
  must set up both the inputs and a matching answer.

| Precondition | Type | Evidence needed; enabling work if absent |
|---|---|---|
| The answer is a function of current inputs, or of a named snapshot of them, and of nothing else | Well-formedness | Write the function. An answer that records a past fact, such as a price agreed at a date, is essential state, not redundant; keep it stored |
| Every reader and writer of the stored answer is listed | Well-formedness | Trace the answer's reads and writes. A missed writer is a published override or a bug; classify it before removing it |
| Each reader's need is met by the derived value, at the freshness it requires | Preservation | Name each reader's freshness need. A reader that needs a value consistent with a write it just made needs synchronous derivation or a cache refreshed in the same step |
| Observable behaviour is preserved where the stored answer was correct | Preservation | Replay reads before and after on states where the stored answer agreed with its inputs. Where it disagreed, the old behaviour was the bug; record each such difference |
| Recalculating, or refreshing a cache, costs what the read workload allows | Quality | Estimate the function's cost and read rate. "Recalculation may be prohibitive" (DM-B M3); a cache then needs its own invalidation and freshness contract |
| Retiring a published write to the answer is authorised | Authority | Where consumers could set the answer directly, the owner decides, and the [requirement change record](#requirement-change) is completed first |

**Contraindications and alternatives.** If recalculation is too expensive and
no cache contract fits, keep the stored answer, but give one small trusted
unit sole responsibility for keeping it in sync with its inputs (King 2019, via
DM-A §2.2, for denormalised representations). If the answer records a fact
about the past, it is not redundant, and the move does not apply. If the
inputs live in separate stores that must each be updated, deriving one answer
does not remove those writes; see
[one authoritative log with derived views](entry-one-authoritative-log-with-derived-views.md).

**Near miss.** An invented invoicing unit stores each line's unit price
beside a reference to the product, whose catalogue price can change. A
designer proposes deriving the line price from the catalogue. It looks like a
redundant answer: the stored price usually equals the catalogue's. But the
invoice must show the price agreed when it was issued. The distinguishing
fact is the pure-function condition: the line price is a function of the
catalogue at issue time, a past fact, not of current inputs. It is essential
state.

**Forces.** One authority removes a cross-writer rule and the repair scripts it
needs; readers' tests set up inputs only (DM-B M3). The costs are recalculation,
or a cache and its invalidation and freshness contract (DM C19). The source's
wider claim, that separating essential from accidental state frees logic from
"contamination", is argument-grade and unproven in practice by its authors'
own account (Moseley & Marks 2006, via DM-A §1.3 and §2.2).

## Application

1. Name the stored answer, its inputs and the function relating them; confirm
   it depends on current inputs only.
2. List every reader and writer of the answer, each reader's freshness
   need, and whether a published operation lets consumers write the answer.
3. Choose the delivery: compute on each read; or cache, stating who
   invalidates or refreshes it and how stale a read may be.
4. Add the derivation beside the stored answer and compare the two on live
   reads; record each disagreement as an old bug or a missed input.
5. Move readers to the derivation one at a time, then remove the writers'
   updates to the answer, then the stored answer. A published write to the
   answer stays working until the override branch's record is complete.
6. Record the function, the delivery and any freshness contract.

**Transition (conditional field).** Where stored records or consumers outside
the change read the answer, keep it readable as a derived field with the same
name while writers stop updating it; a published write to the answer keeps
working until the override branch's requirement record is complete, whether or
not a known consumer uses it. Compare the
stored and derived values before switching readers, because stored answers
that have drifted change what readers see.

<a id="requirement-change"></a>
**Requirement change (conditional field).** Mandatory only on the
published-write branch: a published operation let consumers write the answer,
either to a value other than its function of the inputs (an override) or only
to the value the function gives, with a stated result for any other, and
deriving the answer retires that operation. It is mandatory even when every
known consumer is inside the change or none writes the answer now, and whether
or not the operation could ever set a value the derivation cannot compute,
since the operation and its success and failure contract were published
whoever uses it. Where no published operation writes the answer, record that
finding instead and leave the rest empty. Keep the record with the campaign's
requirement record, apart from the decomposition work, so that dropping the
write does not pass for a simplification.

- **Current promise:** the published write, with its result for a value the
  function does not give, and the consumers' observed use of it.
- **Proposed revision:** the answer is always derived; the write is retired.
- **Classification:** whether the write is a required user outcome, an
  external compatibility constraint, an incidental choice or a proposed
  revision (DM C58), with the evidence. Any still-published promise needs its
  contract owner's decision, even if labelled incidental. Only an evidenced
  never-published incidental choice, or an authorised revision, lets this
  branch proceed. An owed never-published outcome still needs its accounting
  and its owner's approval for a drop.
- **Affected consumers:** each consumer that sets the answer, and what it
  needs instead, or the finding that none is known, which does not retract the
  published write.
- **Authorising owner:** the party who owns the published contract, and the
  recorded decision. The branch stays a proposal until it exists.
- **Alternatives that keep the promise:** model an override as an input of
  its own, so the function becomes "the override if set, else the computed
  value"; keep a write that only confirms the function's value offered, with
  its stated result for another value, over the derived answer; or keep the
  stored answer under one trusted unit.

## Result

**Contracts.** The inputs have one owner. Each derived answer is a stated
function of them or of a named snapshot, computed on read or cached under a
stated freshness contract. No unit writes a derived answer.

**Preserved obligations.** Preserve every reader's view where the stored
answer was correct, at the freshness it needs.

| Obligation | Disposition and discharger | Check |
|---|---|---|
| Keep the answer equal to its function of the inputs | Removed: nobody writes the answer | Derived and formerly stored values compared on live reads |
| Update the answer on every input change | Removed from every writer | No writer references the answer |
| Serve reads at the required freshness | Moved to the derivation, or to the cache's owner under its contract | Each reader's freshness need checked against the contract |
| Accept a published write to the answer | Dropped on the published-write branch, on the owner's recorded authorisation, with no preservation credit, whether or not a known consumer remains and whether or not it could set another value than the function's; kept where an override becomes an input or a confirming write stays offered | The published operation and the requirement record; the consumer inventory scopes who is affected, not whether a record is owed |

**Costs and failure modes.** Recalculation, or a cache with its invalidation
and freshness contract. The move fails where the answer records a past fact,
where recalculation is too costly and no freshness contract fits, and where a
reader needs a value no derivation delivers in time.

## Check and recovery

Check **preservation** by comparing derived and stored values on live reads
before switching readers, and by replaying readers' scenarios after. These are
proposed checks, not results.

Check **improvement** with one recorded change: add a new way to change the
inputs. Does it need any change to the answer's code? Falsifiers include a
writer still updating a shadow copy, a cache whose invalidation misses an
input, a reader that now sees a stale value it did not see before, a
published write retired with no requirement record because no known consumer
used it, and a published write retired with no record because it could only
confirm the value the function gives.

**Inverse/recovery.** Store the answer again, restore the writers' updates,
and backfill it from the derivation.

## Relations

Targets without admitted entries are deliberately named, unlinked alternatives.

| Type | Target | Condition and reason |
|---|---|---|
| `alternative-to` | [Make ownership exclusive](entry-make-ownership-exclusive.md) | The copies need not stay equal to the original; give each holder its own |
| `alternative-to` | [One authoritative log with derived views](entry-one-authoritative-log-with-derived-views.md) | The inputs and answers live in separate stores, and eventually consistent views suffice |
| `alternative-to` | [Put each invariant's state in one consistency unit](entry-one-consistency-unit-per-invariant.md) | The answer is not a function of the inputs but a rule relating stored facts; keep them under one owner |
| `alternative-to` | Keep the stored answer under one trusted unit (unlinked) | Recalculation is too expensive and no cache contract fits (King 2019; at schema scale, Ambler & Sadalage's calculated column kept by a trigger) |
| `inverse-of` | Store a calculated copy kept by one maintainer: introduce a calculated column with its trigger (unlinked) | Recalculation proves too costly after the move; the stored answer returns under one maintainer rather than every writer, as in the trusted-unit alternative |
| `alternative-to` | Baseline: leave as is | Every writer is in one unit that keeps the answer correct, and it is not expected to change |

## Evidence

**Origin.** Adapted from the combined research's C19 transformation. The
routing predicate, preconditions, near miss, cases and field structure are our
synthesis. They are not quotations or claims that the cited authors endorsed
this entry. No source code, diagram or long passage is reproduced.

| Claim | Support and limits |
|---|---|
| Keep authoritative inputs and derive results; a result is a function of named inputs or a named snapshot | DM C19, DM-A row 19 and DM-B M3: Moseley & Marks 2006 (A). **Correlated**: both survey halves read the one source (DM §6.1) |
| The authors disclaim practical evidence for their full architecture | DM C19 and DM §6.1, quoting Moseley & Marks 2006. The disclaimer concerns the whole architecture; no surveyed source reports practice with this move either way |
| Recalculation may be prohibitive; caches need invalidation and freshness contracts; performance can justify stored derivations | DM-B M3's cost column (survey synthesis on the source) |
| A small trusted module keeps denormalised representations in sync | DM-A §2.2, quoting King 2019 (A); stated there for representations, applied here as the fallback |
| Stateful code "contaminates" the logic that calls it | DM-A §1.3, quoting Moseley & Marks 2006 (A) |
| The move is catalogued at the code and schema scales: compute a derived variable on read, and use an entity's official source instead of a local copy, by direct access or by replication | Fowler's Replace Derived Variable with Query (card, summary access), motivated in *Refactoring* 2nd ed. ch. 3, Mutable Data: "Mutable data that can be calculated elsewhere is particularly pungent"; Ambler & Sadalage's Use Official Data Source, "Use the official data source for a given entity, instead of the current one which you are using" (intent and two diagrams, summary access). Via the catalogue-moves register, CM-22 (A). Our reading: the two diagrams are this entry's compute-on-read and cache deliveries |
| The stored direction is catalogued too, and each source states the deciding condition only on its own side | Ambler & Sadalage's Introduce Calculated Column, "Introduce a new column based on calculations involving data in one or more tables", kept current by Add Trigger for Calculated Column (intents and diagrams, summary access; A). Its intent gives no reason; the performance motive is the register's inference (CM-22, §4). Fowler gives only the derive side's reason, that such data is unnecessary. The shared condition is this entry's synthesis: the pure-function condition on both sides, and the recalculation-cost condition between them (DM-B M3; King 2019). Our reading: the trigger is the contraindication's one trusted unit, so the calculated column is that alternative at schema scale and, applied after this move, its inverse |
| Data that can be re-derived from the inputs is accidental state, and the system works correctly without it | Moseley & Marks's Table 1 classes derived data as accidental: "Data of this kind can always be re-derived (from the input data — i.e. from the essential state) whenever required."; their removability test holds that the system "should still function completely correctly" with the accidental but useful parts removed (*Out of the Tar Pit*, §6, §7; full). Via the catalogue-forces register, CF-30 (A). Supports the pure-function precondition and the near miss: an answer that is a function of current inputs can be removed and re-derived, and one that cannot be re-derived is not redundant. Our reading: the near miss's agreed price cannot be re-derived from current inputs once the catalogue price changes, so Table 1 does not class it as derived. **The same source** as the DM rows above, now read in full by the register: a more exact reading, not independent corroboration. **Recorded, not adopted:** their test that "if the user doesn't even know what something is (e.g. a thread pool or a loop counter ...) then it cannot possibly be essential" as a signal. A user can know both a stored total and a stored agreed price, so the test does not tell a derived answer from essential state; re-derivability, which the precondition states, does |
| Performance can require a stored derivation, kept apart from the logic and maintained by infrastructure | Moseley & Marks name performance as a reason accidental state is needed, and would "leave it to a completely separate infrastructure (on which our system will eventually run) to maintain." (§6, §7.2.3, §7.3.1; full). Via the catalogue-forces register, CF-30 and CF-71 (A). Supports the recalculation-cost precondition and the cache delivery: a cache the inputs' owner declares, which no writer of the inputs maintains (Boundary effect; Contracts). In their architecture only that infrastructure maintains such state, so the source supports this entry's end state, not its route's before-condition of several writers |
| The routing answer, near miss, boundary effect and override branch | New synthesis |
| This catalogue form improves selection or transfer | Hypothesis only; no application or comparative result for this entry |

**What each source preserves.** Fowler's refactorings keep observable
behaviour. A database refactoring keeps "both its behavioral and informational
semantics" (Ambler & Sadalage, ch. 1, via the register's CM-08). Neither states
a freshness: this entry's freshness precondition is its own, and Use Official
Data Source's replicated variant meets it only for readers that accept the
replica's lag (our reading).

**Mining provenance.** Exact material used: the repository surveys
`docs/research/decomposition-moves.md` §8.3 row C19 and §6.1's correlation
table; `docs/research/decomposition-moves-a.md` row 19 (§7.3), §1.3's
contamination quotation and §2.2's representation paragraphs, including King
2019's denormalisation remark; and `docs/research/decomposition-moves-b.md`
row M3. Access is survey-mediated, not a fresh primary-source read. Short
quotations are the surveys' quotations of their sources.

The catalogue-moves merge used `docs/research/catalogue-moves-a.md` CM-22, §1
(access and licences), §4 (inverse pairs and duals) and §8.1. Its access was
summary for Fowler (a card and the chapter 3 excerpt) and for Ambler &
Sadalage (intents and diagrams), and names only for Zimmermann's Normalize and
De-normalize, which gave no alias because normalisation also covers splits
that store no derived answer. The quotations are the register's, which it
checked against its saved source texts. Both books are summarise-only, so
nothing here adapts their wording. Ambler & Sadalage's remark that Use Official
Data Source, not Move Column, is the true refactoring where another database is
the official repository concerns placement and is cited for CM-02.

The catalogue-forces merge used `docs/research/catalogue-forces-a.md` CF-30,
CF-71 (for Moseley & Marks's infrastructure remedy) and §1. Access was full
for Moseley & Marks's paper, the source DM C19 already rests on. The
quotations are the register's, which it checked against its saved source
texts. The paper is summarise-only, and nothing here adapts its wording. The
criterion's name gave no new alias; "separate essential from accidental
state" was already one. The proposals not adopted are listed in the
register's disposition for CF-30.

**Lifecycle/trial rationale.** Active after seed admission; untested because no
actual application of this entry has been recorded. Known uses of this exact
entry: none.

**Admission record.** Author: the commissioned seed session
`seed-authoritative-state-k150`. Admitter: the same session, acting under the
repository owner's scope grant for the seed catalogue (`strategy-catalogue-k29`).
Author and admitter of revision 2: the maintenance session
`publication-scoping-incidental-label-a-k552`, acting under the repository
owner's commission for the catalogue's maintenance leaves
(`catalogue-breadth-k20`). Author and admitter of revision 3: the maintenance
session `publication-scoping-incidental-label-a-integrate-k570`, integrating
review `publication-scoping-incidental-label-a-review-k569`, under the same
commission. Independence: **self-admitted** — each revision's author and
admitter are one session, so admission supplies no independent support. Rationale: the full entry was read
against the entry form; `split-invariant` answers `yes` because only the
inputs are written and their owner serialises them; the historical-price near
miss tests the pure-function condition. The weak and correlated evidence is
stated at the top of the entry. The evidence register holds the record.

**Revision record.** Substantive revision 3. Consumers identify this text by
its enclosing VCS commit or export digest. Revision 1 was the first admitted
text. Revision 3, by `publication-scoping-incidental-label-a-integrate-k570`
(review k569 F3), keys the requirement branch on a published write to the
answer, not on a write able to set a value the function cannot give: the
introduction and the Transition already said any published write, while the
field was "mandatory only" where the operation allowed another value, so a
published `set-total` that accepts only the sum and refuses the rest could be
retired with no record. The introduction, the requirement paragraph, its
Current promise and Classification bullets, the alternatives bullet, the
obligation row and a falsifier agree. The route, routing answer, near miss,
contrast and relations are unchanged, and no quotation was added. Revision 2
had no recorded application, so no exposure is carried. Revision 2, by `publication-scoping-incidental-label-a-k552`, repairs the
override branch's Classification bullet under the guide's Conditional fields
rule: a still-published promise labelled incidental needs its contract owner's
decision, only an evidenced never-published incidental choice or an authorised
revision lets the branch proceed, and an owed never-published outcome still
needs its accounting and approval for a drop. Changed with it as a material
claim: the opening claim that the move keeps every promise "where every writer
is inside the change" is keyed on whether a published operation lets consumers
write the answer, not on who writes it now; the branch is mandatory whether or
not a known consumer sets the answer; the Transition keeps a published write
working until the record is complete, where it had kept only the writes of
consumers who used it; Application steps 2 and 5, Affected consumers, the
obligation row and a falsifier agree. The route, routing answer, near miss,
contrast and relations are unchanged, and no quotation was added. Revision 1
had no recorded application, so no exposure is carried. On revision 1, an
editorial change by `moves-invariants-and-effects-k198` merged the catalogue-moves
register's CM-22: two aliases for established names, the catalogues' evidence,
the calculated column as the trusted-unit alternative's schema form and as a
named, unlinked inverse, and what each source preserves. No claim changed.
An editorial change by `forces-effects-and-verification-k265` merged the
catalogue-forces register's CF-30, with CF-71's infrastructure remedy, as
evidence for the pure-function and recalculation-cost preconditions, the near
miss and the cache delivery; the user-knowledge test is recorded as a signal
not adopted. No claim changed.

**Agent premise.** DM-B records the human premise that people struggle with
combinations of state, and notes that cheap code generation does not itself
remove those combinations, though it may lower the cost of derived
implementations. An agent that edits one writer may not know the stored
answers that depend on its input, which would favour the move. Both are
hypotheses for the trials.

## Examples

**Invented positive case.** An invented project tracker stores each project's
percentage complete, updated by the task unit and by an import job. Derive it
from the tasks on read; the project list reads a cache refreshed when any task
changes, and states that it may lag one refresh. The import job stops writing
the percentage.

**Invented contrast.** An invented analytics dashboard stores a yearly total
computed from ten billion events; recomputing it on each read would take
minutes. The answer is a function of current inputs, so the pure-function
condition holds, unlike the near miss. The failing condition is the
recalculation-cost condition: keep the stored total under one trusted
aggregation unit, with a stated refresh schedule.
