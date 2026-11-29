---
id: decompose-a-compound-operation
substantive-revision: 3
title: Decompose a compound operation into the effects callers need (scalable commutativity rule)
kind: re-conception
entanglements: [step-coordination]
origin: adapted
lifecycle: active
trial: untested
admission: self-admitted
aliases: [decompose a compound operation into what callers need, split a compound operation, scalable commutativity rule]
conditional: [transition, requirement]
---

# Decompose a compound operation

Adapted from row C28 of the combined decomposition-moves survey (DM:
`docs/research/decomposition-moves.md` in the Grove repository). The synthesis
carries it as row EK3.7. The cases below are invented; they are neither
executions nor results. Selection comes first: read the route, its
preconditions and the near miss before the application. The [guide](guide.md)
owns the vocabulary, questions and counter-move rules this entry answers to.

An interface offers an operation that bundles several effects or answers, and
callers invoke it even when they need only part of what it does. The parts
they do not need touch shared state that other operations also touch, so the
operation fails to commute with them, and concurrent callers must agree on an
order. The move offers operations that do only what each caller needs, so
that the caller names what it needs and the rest is never performed.

The source's examples are POSIX calls. `posix_spawn` replaces fork followed
by exec, and `stat` returns only the fields the caller asks for (Clements et
al. 2013, via DM-A §2.2). The reasoning is the scalable commutativity rule:
"Whenever interface operations commute, they can be implemented in a way that
scales" (Clements et al. 2013, via DM-A §1.3). In the survey's reading, this
"makes scalability a property of the interface" rather than only of its
implementation (DM-A §1.3). The source also
states its limit: commutativity "suffices for conflict-free accesses, but it
may not be necessary".

The unit of the move is the effect, not the call. `posix_spawn` is one call
in place of two, but it performs fewer effects than the pair it replaces.

## Selection

**Entanglement.** An invented document store offers one `open` operation that
returns a document's content, its edit history and a live count of its
current readers. A search indexer calls it millions of times and uses only the
content, but each call updates the reader count, so indexing and ordinary
readers contend on that counter and are ordered by it.

### Route: step-coordination

**Choose when:** Concurrent operations must be ordered or agreed because an
operation performs an effect, or computes an answer, over shared state that
other operations change; the callers of that operation do not need that
effect or answer; the operation can be offered in narrower forms that perform
only what each caller needs; and the narrower forms commute with the other
operations in the states callers use them. Check
[the preconditions](#conditions), especially the caller-need condition and the
commutativity condition.

**Predicate origin:** adapted. **Evidence:** [Evidence](#evidence), mechanism
claim. The split into what callers need and its POSIX examples are DM C28
(Clements et al. 2013); the commutativity check is the rule of the same
paper.

**Routing answer:** no.
**Question revision:** 1.
**Routing rationale:** the `step-coordination` question asks whether the
ordering or agreement is required by the external promise. For the callers
this move serves, it is not: they need part of the operation, and the
agreement comes from the part they do not need. The move adds narrower
operations and keeps the compound one, so no published promise is weakened.
Where the agreement comes from a property the operation promises and no
caller needs, such as the lowest free identifier, [weaken the
promise](entry-weaken-an-over-specified-promise.md) instead, which answers
`yes`.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

**Boundary effect:** none. The provider keeps every effect it performed
before; the move offers them separately. It separates no responsibility from
its current owner, so the current-unit regroup counter-move is not owed.

<a id="conditions"></a>
### Conditions and route scope

**Signals:**

- `step-coordination`: callers invoke an operation and discard most of its
  result or undo part of its effect, and the operation contends on shared
  state that the discarded part touches.
- `step-coordination`: two operations that callers think of as independent
  conflict because one of them also reads or writes state the other changes,
  such as a count, a timestamp or a copy of a whole structure.

| Precondition | Type | Evidence needed; enabling work if absent |
|---|---|---|
| Each caller of the compound operation can name which of its effects and answers it needs | Well-formedness | Record each caller's use. "Callers must know what they need" (DM C28): a caller that cannot say keeps the compound operation |
| Each narrower operation performs a subset of the compound one's effects, with the same meaning for each effect | Preservation | Write each narrower operation's contract against the compound one's. A narrower form that changes an effect's meaning is a new operation, not a decomposition |
| The narrower operations commute with the other operations in the states callers use them | Well-formedness | Check each pair; commutativity is the source's test. A narrower operation that still conflicts buys nothing |
| The compound operation remains, with its promise, whoever currently needs all of it | Preservation | Keep it. Where it is to be retired, the [requirement change](#requirement-change) branch applies, whether or not a known caller needs all of it |
| The contention removed fails a named requirement, such as throughput or latency under concurrency | Quality | Name the bound. Without one, the extra operations cost their surface and buy nothing |
| Retiring the compound operation, or withdrawing a published narrower operation, is authorised | Authority | Only on a retirement or withdrawal branch: the interface owner decides, and the [requirement change record](#requirement-change) is completed first, whoever has moved. A narrower operation never offered outside the change needs evidence of that, such as the interface it was added to, not its label |

**Contraindications and alternatives.** If callers need every effect of the
operation, splitting it only moves the sequencing to them; where the cost is
the number of crossings, [coarsen a chatty
interface](entry-coarsen-a-chatty-interface.md) is the move in the other
direction. If the conflict comes from a property the operation promises and no
caller needs, [weaken the promise](entry-weaken-an-over-specified-promise.md)
rather than adding operations. If the stronger promise must stay the default
and only some callers can opt out, [offer a weaker interface as an
opt-in](entry-offer-a-weaker-opt-in-variant.md), which the same source shows
with `O_ANYFD`. If the operations
conflict over a value they all genuinely update, the conflict is in the data,
not the bundle: [make updates commute](entry-make-updates-commute.md).

**Near miss.** An invented payroll service offers one `close-period` operation
that computes every employee's pay, posts the ledger entries and locks the
period. It contends with late timesheet edits, and a designer proposes
separate compute, post and lock operations. It looks like the entanglement: a
compound operation that conflicts with others. But every caller of
`close-period` needs all three effects, in that order, with no edit between
them. The distinguishing fact is the caller-need condition: the conflict comes
from effects callers need, so splitting leaves the callers to sequence them
and the agreement remains.

**Forces.** Operations that do only what callers need commute with more of the
other operations, and the source argues that commuting operations can be
implemented to scale (Clements et al. 2013, via DM-A §1.3). The costs are a
larger interface, callers who must know what they need, and two forms to
maintain while the compound one remains. The rule is sufficient, not
necessary: an operation that does not commute may still be implementable
without conflict. The surveyed support is one paper with a theorem and
measurements (Clements et al. 2013) from DM-A only; its examples are an
operating-system interface.

## Application

1. List the compound operation's effects and answers, and the shared state
   each touches.
2. Record each caller's use: which effects and answers it needs.
3. Find the effects and answers that conflict with other operations and that
   some callers do not need.
4. Write narrower operations that perform only what each group of callers
   needs, with each effect's meaning unchanged.
5. Check that each narrower operation commutes with the other operations in
   the states its callers use it.
6. Move one caller at a time to its narrower operation and compare its
   results with the compound operation's.
7. Keep the compound operation offered with its promise; retiring it is the
   requirement branch's decision, never a consequence of every caller moving.
   A narrower operation offered outside the change is kept the same way.

**Transition (conditional field).** Add the narrower operations beside the
compound one; callers outside the change keep calling it, and it keeps its
promise. Where the implementation shares state between the two forms, keep
each effect's meaning the same in both; the compound operation's effects stop
only on the retirement branch, never because the last caller of one has moved.
The end condition says when the owner may retire the published compound
operation, never whether a record is owed: the retirement drops it whoever has
moved. A narrower operation offered outside the change is a published form too,
and withdrawing it, including to return callers to the compound operation,
drops it on the same terms.

<a id="requirement-change"></a>
**Requirement change (conditional field).** Mandatory only on a retirement or
withdrawal branch: the compound operation, a published operation, is to be
retired once callers have moved, or a narrower operation offered outside the
change is to be withdrawn. It is mandatory even when every known caller is
inside the change, has moved or none is known, since the operation was
published whoever calls it now. Where the compound operation stays offered and
no published narrower operation is withdrawn, record that finding instead and
leave the rest empty. Keep the record with the campaign's requirement record, apart from
the decomposition work, so that the retirement does not pass for a
simplification.

- **Current promise:** the compound operation and its combined effects, or the
  published narrower operation and the effects it performs alone.
- **Proposed revision:** callers compose the narrower operations and the
  compound operation is no longer offered; or the narrower operation is no
  longer offered and callers use the compound operation.
- **Classification:** whether the compound operation is a required user
  outcome, an external compatibility constraint, an incidental choice or a
  proposed revision (DM C58), with the evidence. Any still-published promise
  needs its contract owner's decision, even if labelled incidental. Only an
  evidenced never-published incidental choice, or an authorised revision, lets
  this branch proceed. An owed never-published outcome still needs its
  accounting and its owner's approval for a drop.
- **Affected consumers:** each caller of the operation retired or withdrawn,
  including any that relied on its effects happening together or on the
  compound operation's effects not happening, or the finding that none is
  known, which does not retract the promise.
- **Authorising owner:** the party who owns the published interface, and the
  recorded decision. The branch stays a proposal until it exists.
- **Alternatives that keep the promise:** keep the compound operation beside
  the narrower ones; or leave the design as it is.

## Result

**Contracts.** Callers name what they need by choosing an operation that
performs only that. Each narrower operation has the same meaning for each
effect as the compound one. The compound operation keeps its promise for
callers that need all of it.

**Preserved obligations.** Preserve each effect's meaning and the compound
operation's promise.

| Obligation | Disposition and discharger | Check |
|---|---|---|
| Order callers of the compound operation against other operations | Removed for callers moved to a narrower operation that commutes; kept for callers of the compound one | Concurrent scenarios with the narrower operations complete in any order with one result |
| Know which effects it needs | Created, with each caller | The caller-use record |
| Keep each effect's meaning | Kept by each narrower operation's contract | Each narrower operation's results compared with the compound one's |
| Maintain two forms | Created, with the provider | Both forms' contracts checked against each other |
| Offer the compound operation | Kept; dropped on the retirement branch, on the owner's recorded authorisation, with no preservation credit, whether or not a known caller remains | The published contract and the requirement record; the caller inventory scopes who is affected, not whether a record is owed |
| Offer a narrower operation published outside the change | Kept; dropped on the withdrawal branch, on the same terms, whether or not a known caller remains; nothing is dropped where it was never published, on evidence | The interface it was added to and the requirement record |

**Costs and failure modes.** A larger interface; callers who must know what
they need; two forms to maintain. The move fails where callers need every
effect, where a narrower operation changes an effect's meaning, and where the
narrower operation still conflicts because the shared state it touches is the
one the callers need.

## Check and recovery

Check **preservation** by comparing each narrower operation's results and
effects with the compound operation's on the same inputs. These are proposed
checks, not results.

Check **improvement** with one recorded change: move one high-volume caller to
its narrower operation and run it concurrently with the operations it used to
contend with. Does the contention it caused disappear? Falsifiers include a
moved caller that needed a dropped effect, a narrower operation that still
conflicts, no measurable change in the named bound, the compound operation
retired with no requirement record because every known caller had moved, and a
published narrower operation withdrawn with no record because no known caller
used it.

**Inverse/recovery.** Move callers back to the compound operation. Where the
narrower operations were never offered outside the change, on evidence,
remove them; nothing is lost while the compound operation remains. A narrower
operation published outside the change stays offered unless its owner records
its withdrawal first, even when every known caller has moved back or none is
known: removing it drops the published form, and a caller sent to the compound
operation gets its other effects too.

## Relations

Targets without admitted entries are deliberately named, unlinked alternatives.

| Type | Target | Condition and reason |
|---|---|---|
| `alternative-to` | [Weaken an over-specified promise](entry-weaken-an-over-specified-promise.md) | The conflict comes from a property the operation promises and no caller needs, and its owner can revise the promise |
| `alternative-to` | [Offer a weaker interface as an opt-in](entry-offer-a-weaker-opt-in-variant.md) | The stronger promise must stay the default, and only some callers can opt out |
| `alternative-to` | [Coarsen a chatty interface](entry-coarsen-a-chatty-interface.md) | Callers need every effect in sequence, and the cost is the number of crossings |
| `alternative-to` | [Make updates commute](entry-make-updates-commute.md) | The conflict is over a value every caller genuinely updates |
| `alternative-to` | Baseline: leave as is | The contention fails no requirement |

The `step-coordination` `no` entries otherwise `require` [Coordinate only the
non-confluent pairs](entry-coordinate-only-the-non-confluent-pairs.md); this
entry does not. Its check is whether interface operations commute in the
states callers use them (Clements et al. 2013), not whether an operation keeps
an invariant once independently accepted results are merged.

## Evidence

**Origin.** Adapted from the combined research's C28 transformation. The
routing predicate, the preconditions, the near miss, the cases and the field
structure are our synthesis. They are not quotations or claims that the cited
authors endorsed this entry. No source code, diagram or long passage is
reproduced.

| Claim | Support and limits |
|---|---|
| A compound operation that forces unneeded sub-effects can be split into what callers need, as with `posix_spawn` and `stat` with chosen fields | DM C28 and DM-A row 25: Clements et al. 2013 (T+M), cited in DM-A §2.2. One survey's corpus (A only) |
| Commuting interface operations can be implemented to scale; scalability is an interface property; commutativity suffices but may not be necessary | Clements et al. 2013, quoted in DM-A §1.3 |
| Callers must know what they need | DM C28's cost column |
| A stronger guarantee can instead be offered with a weaker opt-in | DM C60 (Clements et al. 2013); linked |
| The routing answer, the distinction from weakening a promise, the retirement branch, near miss and boundary effect | New synthesis |
| This catalogue form improves selection or transfer | Hypothesis only; no application or comparative result for this entry |

**Mining provenance.** Exact material used: the repository surveys
`docs/research/decomposition-moves.md` §8.4 row C28 and §8.8 row C60;
`docs/research/decomposition-moves-a.md` row 25 (§7.4), §2.2's "Algorithms
and operations" paragraph citing Clements et al. 2013, and §1.3's quotations
of the scalable commutativity rule. Access is survey-mediated, not a fresh
primary-source read. Short quotations are the surveys' quotations of their
sources.

**Lifecycle/trial rationale.** Active after seed admission; untested because no
actual application of this entry has been recorded. Known uses of this exact
entry: none.

**Admission record.** Author: the commissioned seed session
`seed-operation-restructuring-k152`. Admitter: the same session, acting under
the repository owner's scope grant for the seed catalogue
(`strategy-catalogue-k29`). Author and admitter of revision 2: the maintenance
session `publication-scoping-incidental-label-a-k552`, acting under the
repository owner's commission for the catalogue's maintenance leaves
(`catalogue-breadth-k20`). Author and admitter of revision 3: the maintenance
session `publication-scoping-incidental-label-a-integrate-k570`, integrating
review `publication-scoping-incidental-label-a-review-k569`, under the same
commission. Independence: **self-admitted** — each revision's author and
admitter are one session, so admission supplies no independent support.
Rationale: the full entry was read against the entry form; `step-coordination`
answers `no` because the agreement comes from effects the served callers do
not need, and the compound promise is kept; the payroll near miss tests the
caller-need condition. The evidence register holds the record.

**Revision record.** Substantive revision 3. Consumers identify this text by
its enclosing VCS commit or export digest. Revision 1 was the first admitted
text. Revision 3, by `publication-scoping-incidental-label-a-integrate-k570`
(review k569 F1), extends the requirement branch from retiring the compound
operation to withdrawing a narrower operation offered outside the change: the
recovery had removed the narrower operations with "Nothing is lost", though a
published narrower form was dropped whoever had moved back. The Authority
precondition, Application step 7, the Transition, the requirement paragraph and
its Current promise, Proposed revision and Affected consumers bullets, a new
obligation row, a falsifier and the recovery agree; a narrower operation never
offered outside the change, on evidence, is removed without a record. The
route, routing answer, near miss, contrast and relations are unchanged, and no
quotation was added. Revision 2 had no recorded application, so no exposure is
carried. Revision 2, by `publication-scoping-incidental-label-a-k552`, repairs the
retirement branch's Classification bullet under the guide's Conditional fields
rule: a still-published promise labelled incidental needs its contract owner's
decision, only an evidenced never-published incidental choice or an authorised
revision lets the branch proceed, and an owed never-published outcome still
needs its accounting and approval for a drop. Changed with it as a material
claim: the branch is mandatory whether or not a known caller remains, and
Affected consumers says an empty inventory retracts no promise; the
Transition's wording that effects stay "until the last caller of the effect
you remove has moved" let a published effect stop on the inventory, and now
says the compound operation's effects stop only on the retirement branch, with
the end condition saying when the owner may retire the form; the retention
precondition, Application step 7, the obligation row and a falsifier agree. The
route, routing answer, near miss, contrast and relations are unchanged, and no
quotation was added. Revision 1 had no recorded application, so no exposure is
carried. On revision 1, an editorial
change by `seed-promise-revision-k156` linked the now-admitted opt-in
alternative (DM C60); no claim changed.

**Agent premise.** Recording which effects each caller uses and checking
narrower operations pairwise for commutativity are enumerable steps an agent
could do at scale. That is a hypothesis for the trials. Whether a caller truly needs an
effect, and whether the owner accepts a larger interface, are not things an
agent supplies.

## Examples

**Invented positive case.** An invented messaging service offers
`fetch-inbox`, which returns messages and marks every returned message read.
A backup job fetches every inbox nightly and conflicts with users reading
their mail, because both write the read flags. The service adds `list-inbox`,
which returns messages without marking them; the backup moves to it and no
longer touches the flags, while users keep `fetch-inbox`.

**Invented contrast.** An invented bank offers `transfer`, which debits one
account and credits another. A designer proposes separate debit and credit
operations so that the two accounts are not locked together. The failing
condition is the caller-need condition: every caller of `transfer` needs both
effects, together, and splitting them makes each caller sequence and recover
them. The conflict is in data both effects genuinely change.
