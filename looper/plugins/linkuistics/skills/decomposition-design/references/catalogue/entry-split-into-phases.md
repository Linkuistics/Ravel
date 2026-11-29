---
id: split-into-phases
substantive-revision: 3
title: Split a computation into phases joined by an intermediate representation (Split Phase)
kind: re-conception
entanglements: [shared-decision]
origin: adapted
lifecycle: active
trial: untested
admission: self-admitted
aliases: [split phase, introduce an intermediate representation, communicating programs via an intermediate stream]
conditional: [transition, checkability]
---

# Split a computation into phases joined by an intermediate representation

Adapted from rows C20 and C52 of the combined decomposition-moves survey (DM:
`docs/research/decomposition-moves.md` in the Grove repository), which the
synthesis carries together as row EK1.7. The cases below are invented; they
are neither executions nor results. Selection comes first: read the route, its
preconditions and the near miss before the application. The [guide](guide.md)
owns the vocabulary, questions and counter-move rules this entry answers to.

One computation does two things at once: it reads one structure and produces
another, or it works out one kind of result while it works out a second. The
move splits it into two phases. The first builds an intermediate
representation; the second consumes it. That representation is the only thing
the phases share. Fowler names the move Split Phase: it "allows us to think
separately about the different needs in each phase … and each phase can be
tested independently" (Fowler 2015, via DM-A). Jackson reached the same
structure from a different problem: where input and output structures clash,
decompose "the original program into two or more programs communicating by
intermediate data structures" (Jackson 2001, via DM-A).

## Selection

**Entanglement.** Two concerns are interleaved in one computation, so each is
known wherever the other is. A report generator parses input records and
lays out pages in the same loop, and a change to the page layout means
reading the parsing code, and the reverse. The code walking one structure
keeps flags and counters to track where it is in the other. Neither concern
can be checked without inputs and expectations for both.

### Route: shared-decision

**Choose when:** One computation interleaves two concerns; the concerns form
a sequence, so the second needs only a result the first can finish before the
second starts, with nothing passed back; that result can be stated as an
intermediate representation that carries everything the second concern needs
without the first's internals; a change or a check touches one concern
without the other; and the two phases would not both encode a layout or
access structure of the intermediate that is itself a decision likely to
change.
Check [the
preconditions](#conditions), especially the sequence condition and the
independent-change condition.

**Predicate origin:** adapted. **Evidence:** [Evidence](#evidence), mechanism
claim. The move is Fowler's Split Phase via DM C20 and Jackson's communicating
programs via DM C52; the sequence condition is Fowler and Beck's own routing
rule for Split Phase, via the strategy-catalogues survey; the
independent-change condition is synthesis from C20's cost column ("the format
must evolve with both"); its representation clause is synthesis from Parnas's
comparison of a processing-order decomposition with a hidden-decision one, via
the catalogue-forces register (CF-20).

**Routing answer:** either.
**Question revision:** 2.
**Routing rationale:** the `shared-decision` question asks whether all
affected parties can consult one runtime decision owner within the required
latency and availability bounds. After the split, the shared decision is the
intermediate format, and its definition has one design-time owner. The move
works on both answers, with a different obligation on each. Under `yes`, the
phases are built and deployed together against one definition of the format,
and a format change lands in both at once. Under `no`, the phases run apart,
as Jackson's programs joined by an intermediate file can: each interprets a
versioned format locally, and version skew between the phase that writes it
and the phase that reads it is the obligation. Reading the format as the
shared decision, and the two branches, are our synthesis.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

**Boundary effect:** separates. Two concerns held in one computation, under
one owner, become two phases joined by a format, so the current-unit regroup
alternative is owed: keep both concerns in one computation, and compare.

<a id="conditions"></a>
### Conditions and route scope

The route above is this entry's only tag; every condition applies to it.

**Signals:**

- `shared-decision`: one loop both reads one structure and builds a
  differently shaped one, and keeps flags or counters to track its position
  in the second while it walks the first. In Jackson's method this is a
  structure clash, "immediately recognisable by difficulty in completing a
  part of the JSP design procedure" (Jackson 2001, via DR-A).
- `shared-decision`: a change to one concern, such as output layout or an
  input dialect, requires reading and retesting the code of the other.
- `shared-decision`: a test of one concern must build inputs and expectations
  for both.

| Precondition | Type | Evidence needed; enabling work if absent |
|---|---|---|
| The two concerns can be named, with the structure each walks or produces | Well-formedness | Name each concern and its structure. If there are three, split one pair at a time |
| The concerns form a sequence: the second needs only what the first can finish before it starts, and passes nothing back | Well-formedness | Trace each piece of data the second concern uses to where the first produces it. Data flowing back from the second to the first is the source's "back-and-forth", and this move does not apply; see the near miss |
| The intermediate representation can carry everything the second concern needs, without the first's internals | Well-formedness | Write the format. If the second phase needs the first phase's working state, that state belongs in the format as a deliberate contract, or the move does not apply |
| Some change or check touches one concern without the other, and the two phases would not both encode a layout or access structure of the intermediate that is itself a decision likely to change | Quality | Name the change scenarios or the history. If every change alters the format, both phases change every time; see the contrast. List the decisions likely to change and mark any about how the intermediate's items are arranged or reached that both phases' code would encode: a change to one of them lands on both phases, however many other changes stay in one phase; see the second near miss. A form that one phase alone encodes, while the other reaches the intermediate through operations that stay the same when the form changes, is that phase's hidden decision and passes, since a change to it lands on one phase. The clause concerns the form the phases encode, not which items the format carries: new items are the format's evolution, which the Forces, the contrast and, under `no`, versioning address |
| The extra structure and pass fit the computation's time and memory bounds | Quality | Estimate the intermediate's size and the second pass. Where it does not fit, deliver the phases as an inverted pair or a stream (see [Application](#application)) and check that bound again |
| The composed phases produce the same output as the original computation | Preservation | Compare the outputs, and any errors and partial outputs callers can observe, on the same inputs |
| The owner of the intermediate format is named, and any consumer outside the change is authorised | Authority | If the intermediate is stored or exposed beyond the two phases, it becomes a published contract; see the transition below |

**Contraindications and alternatives.** If the concerns call back and forth
rather than forming a sequence, create a module for each concern and move
functions into it, as Fowler and Beck route this case (via SC-A); [split by
reason for change](entry-split-by-reason-for-change.md) is that move. If the
second part should decide how much of the first part's output is produced,
[separate production from
acceptance](entry-separate-production-from-acceptance.md) instead. If one of
the two concerns is an effect, such as I/O, time or delivery, [separate
calculation from effects](entry-separate-calculation-from-effects.md), which
carries the freshness and failure contract an effect needs. If every change
crosses the format, keep the concerns together. If both phases would encode a
layout or access structure of the intermediate that is itself a decision
likely to change, keep the concerns together, or state the intermediate as
one owner's operations so that only the owner encodes the form, as [hide a
changeable decision](entry-hide-a-changeable-decision.md) does for the
proposed phases.

**Near miss.** A template engine's scanner splits text into tokens and its
parser builds a tree, all in one pass. A designer proposes a lexing phase
that produces a token list and a parsing phase that consumes it. But the
scanner must know whether the parser is inside a code block to decide
whether a brace is text or syntax, so the parser's state flows back to the
scanner on every token. The distinguishing fact is the sequence condition:
the second concern passes something back. Keep the scanner and the parser
in one computation, or give them modules with an explicit interface between
them, rather than an intermediate token list.

A second near miss tests the representation clause. A build tool reads
source files in one loop that records each file's imports in lists it keeps
and, once the last file is read, orders the builds from those lists. A
designer proposes a scanning phase that writes an import table as a list of
fixed-width rows, one per file and its imports, and a planning phase that
reads the rows and orders the builds. The concerns form a sequence, the table
carries all the planner needs, and a change to the ordering rule touches only
the planner, so a reader could take the route to hold. But the table's
access structure is already expected to change: large repositories need a
reverse index, from each file to the files that import it. That change would
land on both phases, since each encodes the row form. The distinguishing fact
is the representation clause of the independent-change condition. For the
pass as it stands, keep the concerns in one computation, the regroup in
Relations. If the split is still wanted, state the table as one owner's
operations, such as "record an import" and "the files that import this one",
with the lookup's cost in the owner's contract as that entry's performance
contraindication asks. The owner may be a unit of its own or the scanning
phase; either way only the owner encodes the form, and this route can be read
again. That owner is [hide a changeable
decision](entry-hide-a-changeable-decision.md)'s move applied to the
proposal: its predicate holds for the phases as proposed, where two units
would encode the form, and is false for the current pass, whose clause of two
or more units fails.

**Forces.** Each phase can be understood, changed and tested on its own, and
the intermediate format is a stated contract that can be examined directly.
The costs are an extra structure and pass, a format that must evolve with
both phases, and, where the phases run apart, the versions of that format to
manage. (DM C20, C52) Against the hiding alternative, phases joined by a
format pass control between units rarely, which Parnas records as the phase
design's efficiency; the price is that a change to the form both phases
encode changes every phase (CF-20).

<a id="application"></a>
## Application

1. The designer names the two concerns and traces which data the second uses
   from the first.
2. The designer writes the intermediate format: every item the second
   concern needs, and nothing of the first concern's working state.
3. Extract the first phase so that it builds the intermediate and returns
   it; leave the second concern where it is, reading from the intermediate.
4. Extract the second phase over the intermediate alone, and compose the two
   behind the original entry point. Compare outputs on the same inputs.
5. Where the intermediate is too large to hold, keep the two phases as
   written but run them interleaved, so each item passes from the first to
   the second as it is produced. Jackson calls this program inversion, via
   the survey; the description here is ours.

**Transition (conditional field).** For an existing system, the original
entry point stays and composes the two phases, so its callers see no change.
The supported stopping state is both phases behind the original entry point,
with the intermediate held privately between them. Storing the intermediate
or exposing it to other consumers is a further change: it publishes the
format, and its owner must then keep versions both phases and those
consumers can read.

## Result

**Contracts.** The first phase's contract states its input and the
intermediate it produces. The second phase's contract states what it
produces from that intermediate. The intermediate format is the contract
between them. The composition behaves as the original computation.

**Preserved obligations.** Preserve the original computation's outputs, its
errors and any partial output callers can observe, on every input.

| Obligation | Disposition and discharger | Check |
|---|---|---|
| Read and interpret the input structure | Moved to the first phase | Checks of the first phase against the intermediate it produces |
| Produce the output structure | Moved to the second phase | Checks of the second phase from hand-built intermediates |
| Carry everything the second phase needs | Introduced, as the intermediate format, owned by its named owner | Both phases build against the format alone |
| Keep the format readable by both phases as they change | Introduced for the format's owner; under `no`, a versioning obligation | A check that each phase accepts the format versions it may meet |
| Produce the same output as before | Moved to the composition behind the original entry point | Output comparison on the same inputs |

**Costs and failure modes.** An extra structure and pass. A format that
changes with every request moves the entanglement into the format rather
than removing it. A format that grows to carry one phase's working state
exports that state. No failure report was found for Split Phase; the survey
records that its search budget ran out before a dedicated search, so that
silence is weak (DM-A).

## Check and recovery

Check **preservation** by running the original computation and the composed
phases on the same inputs, including malformed input and the partial output
callers see on error. These are proposed checks, not results.

Check **improvement** by replaying a recorded change to one concern and
seeing that only one phase and none of the format changed, by walking each
listed change to the intermediate's form through the phases, and by testing
each phase alone. Falsifiers include a change to one concern that alters the
format, a listed change to the intermediate's form that lands on both phases,
data that must flow back from the second phase, and a phase test that still
needs the other phase.

**Verification benefit (conditional field).** The local properties are each
phase's behaviour: the first checked against the intermediate it produces,
the second checked from given intermediates. The composition's end-to-end
property still needs both phases, and each phase's contract over the format
becomes an assumption of the other's. Under `no`, agreement on the format's
version is a further joint obligation. No joint-extent counts or savings
have been measured for this invented case.

**Inverse/recovery.** Fuse the phases back into one computation, keeping
the original entry point. While the intermediate is private, this reverts
the change without effect for callers. Once it is stored or exposed, its
other consumers need a replacement source or a retired format.

## Relations

Targets without admitted entries are deliberately named, unlinked alternatives.

| Type | Target | Condition and reason |
|---|---|---|
| `alternative-to` | [Separate production from acceptance](entry-separate-production-from-acceptance.md) | The first part's output is open-ended and the second part decides how much of it is produced |
| `alternative-to` | [Separate calculation from effects](entry-separate-calculation-from-effects.md) | One of the two concerns is an effect executed under a freshness and failure contract |
| `alternative-to` | [Split by reason for change](entry-split-by-reason-for-change.md) | The concerns call back and forth rather than forming a sequence, so they need modules, not an intermediate |
| `alternative-to` | [Hide a changeable decision](entry-hide-a-changeable-decision.md) | The phases as proposed would each encode a layout or access structure of the intermediate that is itself a decision likely to change; state the intermediate as one owner's operations instead |
| `alternative-to` | Baseline: leave as is | Every change crosses both concerns, or the concerns are never changed or checked apart |
| `alternative-to` regroup | Keep both concerns in one computation (unlinked) | The concerns do not form a sequence, the format would change with every request, or both phases would encode a form of the intermediate that is likely to change |
| `inverse-of` | Fuse the phases back into one pass (unlinked) | The format changes with every request, a change to the form both phases encode lands on both, or the extra pass breaks a bound that inversion cannot recover |

## Evidence

**Origin.** Adapted from the combined research's C20 and C52
transformations, merged here as one mechanism. The routing predicate,
preconditions, near miss, cases and field structure are our synthesis. They
are not quotations or claims that the cited authors endorsed this entry. No
source code, diagram or long passage is reproduced.

| Claim | Support and limits |
|---|---|
| Message-linked processing stages compose through an input/output boundary | Catalogue-solutions CS-27: Hohpe/Woolf, [Pipes and Filters](https://www.enterpriseintegrationpatterns.com/patterns/messaging/PipesAndFilters.html), public problem/core solution and processing explanation (bounded reconsultation of saved primary text; A). General-form consistency for the existing intermediate-linked composition mechanism only. A common message interface establishes neither a sufficient intermediate, no feedback, independent change/check nor a form free of shared changeable representation decisions. The source permits rearranging connections without editing filters; this is no semantic reordering or preservation guarantee. Delivery, in-flight state, failure and recovery remain unqualified. No pipeline alias or implicit-composition route is added. |
| Split one computation into two phases linked by a data structure, so each phase can be thought about and tested separately | DM C20 and DM-A §2.2 (quotation) and §7.3 row 20, reporting Fowler 2015 and Fowler 2018 (A/R). One survey |
| The costs are an extra structure and pass, and the format must evolve with both phases; no counterexample was found | DM C20's cost and failure columns; DM-A's search-silence list records that no failure report was found for Split Phase and calls the silence weak |
| Where input and output structures clash, decompose into programs communicating by intermediate data, optionally with program inversion; IBM's OS/360 access method with this clash was "the hardest to design and … the last to be delivered" | DM C52 and DM-A §2.2 (quotations), §2.4 and §7.7 row 46, reporting Jackson 1975 (read through Jackson 2001) and Jackson 2001 (R/A). DR-A §2.5 reports the same source's clash-recognition quotation (R). One source, two surveys |
| Split Phase applies when the two aspects "naturally form a sequence"; with "more back-and-forth in the calls", create modules and move functions | SC-A §2.3, quoting Fowler & Beck 2018 (A). The same author family as C20, so it corroborates the rule's statement, not its effect |
| Failed first decompositions in the surveys were fixed by changing the composition mechanism, with Hughes and JSP as the cases | DM §9's pattern statement; a synthesis across the surveys' worked cases, not a measured result |
| Boundaries that follow the order of processing are rejected, and in a phase design whose modules share a data form, a change to that form changes every module | Parnas's criterion: "the order in time in which processing is expected to take place should not be used in making the decomposition into modules." ("The Criteria" and "Conclusion"; full). His observation of the phase decomposition: "the interfaces between the modules are the fairly complex formats and table organizations described above", and a storage change "would result in changes in every module!" (full). Ousterhout: "Temporal decomposition: one of the most common causes of information leakage - Code structure reflects the order in which operations execute" (CS 190 notes; summary). Via the catalogue-forces register, CF-20 (A: the KWIC comparison is a thought experiment; R for the translator project Parnas reports, one report). Supports the representation clause of the independent-change condition, the second near miss, the hiding alternative and the change walk-through in the improvement check. The register reads the conflict as partial: the entry survives the warning through its independent-change condition and its contraindication for a format every change crosses, and the sources sharpen that condition by Parnas's own test, the list of decisions likely to change. Read literally, Parnas's criterion also forbids the sequence condition's use of processing order as a condition for the cut; that disagreement stands, and this entry keeps the condition, from Fowler and Beck, on the evidence above. Parnas's other side, that in the phase design "there is relatively infrequent transfer of control between modules", supports the Forces' efficiency sentence; his remark that it was "a useful abstraction for systems with on the order of 5,000-10,000 instructions" is not adopted as a scale bound. The register records that no source reports a case where a phase split was the right cut |
| **Recorded, not adopted:** the sequence condition as a signal for a unit that changes for two reasons; the routing rule read at its source | The catalogue-smells register's CS-03 read the second edition's chapter on smells in the publisher's excerpt, in full, and has whole the two sentences of which the row above on when Split Phase applies quotes two phrases through the strategy-catalogues survey. They are Fowler and Beck's remedy for divergent change: where the two aspects form a sequence, Split Phase, with a data structure between the two; where the calls go back and forth, modules and Move Function. It is the same passage of the same authors, read at its source, and no second source. The register proposes the sequence condition as a signal that routes an observation of divergent change to this entry. It is not added. This entry's signals describe one computation that interleaves two concerns, and the sequence is asked by the route's second clause and by the sequence precondition; a signal that restated a precondition would add nothing, and a new signal would be a material change. The authors' example of a sequence is data got from a database and then processed. By our reading the first of those is an effect, and the third contraindication sends a pair of concerns of which one is an effect to [separating calculation from effects](entry-separate-calculation-from-effects.md); a note in the evidence register gives the point to the maintainer. Via the catalogue-smells register, CS-03 (A) |
| Merging C20 and C52 as one mechanism, the `either` routing answer and its branch obligations, the independent-change condition, the template-engine and build-tool near misses, the description of inversion and the cases | New synthesis. The survey names program inversion without describing it. The representation clause, its scope to the form the phases encode rather than the items the format carries, and the build-tool case apply Parnas's comparison |
| This catalogue form improves selection or transfer | Hypothesis only; no application or comparative result for this entry |

**Mining provenance.** Exact material used: the repository survey
`docs/research/decomposition-moves.md` §8.3 row C20, §8.7 row C52 and the §9
worked-case table and pattern; the underlying survey
`docs/research/decomposition-moves-a.md` §2.2 (the Split Phase and
communicating-programs moves with their quotations), §2.4 (the OS/360 case),
§7.3 row 20, §7.7 row 46 and its search-silence list;
`docs/research/design-representations-a.md` §2.5 on structure clashes; and
`docs/research/strategy-catalogues-a.md` §2.3 on Fowler and Beck's routing.
Access is survey-mediated, not a fresh primary-source read. No primary text
is quoted beyond the surveys' short quotations.

The catalogue-forces merge used `docs/research/catalogue-forces-a.md` CF-20,
§1 and §8.1. Access was full for Parnas's 1972 paper and summary for
Ousterhout's course notes. The quotations are the register's. ACM's notice
permits non-profit republication with reference, the notes are
summarise-only, and nothing here adapts either's wording. The criterion's
name gave no alias: it names a force against a cut, not this move. The
register's other CF-20 sources, Parnas 1979 and Moseley & Marks, support no
field; the CF-20 disposition in the evidence register says why.

The catalogue-smells merge used `docs/research/catalogue-smells-a.md` CS-03
and §1. That register read the publisher's excerpt of Fowler's chapter 3 in
full; the chapter is summarise-only, and the new row paraphrases it. No
alias. The register files CS-03 under `shared-decision`, this entry's route.

Catalogue-solutions CS-27 reconsulted the saved primary EIP Pipes and
Filters problem/core solution and processing explanation. Fresh summaries only;
the footer licenses specified core elements, not all surrounding prose. No
source text, diagram or code is adapted. The external record
`docs/catalogue-evidence/solutions-stage-and-presentation-protocols-k537.md` owns
unsupported fields, full-contract comparisons and locator mapping.

**Lifecycle/trial rationale.** Active after seed admission, and again after
the admissions of revisions 2 and 3; untested because no actual application of this
entry has been recorded. Known uses of this exact entry: none. The OS/360
case and the KWIC comparison remain source evidence only.

**Admission record.** Author of revision 1: the commissioned seed session
`seed-intermediates-and-dispatch-k147`, acting under the repository owner's
scope grant for the seed catalogue (`strategy-catalogue-k29`). Author and
admitter of revision 2: the admission session `forces-step-coordination-k264`,
acting under the repository owner's commission for the catalogue's admission
leaves (`catalogue-breadth-k20`). Author and admitter of revision 3: the
integration session `forces-step-coordination-k276`, integrating review
`forces-step-coordination-k275`, under the same commission.
Independence: **self-admitted** — each revision was authored and admitted by
one session, so admission supplies no independent support. Rationale: the full entry was read against the entry
form; C20 and C52 are merged because both join two concerns by an
intermediate that is their only contract; the `either` answer follows because
the format has one design-time owner whether the phases are deployed together
or apart. The representation clause leaves that answer unchanged: it asks
whether a form both phases encode is a decision likely to change, which is
the same design-time fact on both branches, and it leaves new items in the
format to the Forces and, under `no`, to versioning. The template-engine near
miss tests the sequence condition (well-formedness); the build-tool near miss
tests the representation clause of the independent-change condition
(quality), a change to the table's access structure; and the contrast tests
that condition's other clause, a format that every request crosses by adding
items. The evidence register holds the record.

**Revision record.** Substantive revision 3. Consumers identify this text by
its enclosing VCS commit or export digest. Revision 1 was the first admitted
text; an editorial change by `worked-examples-k30` named the worked example
in Examples. Revision 2, by `forces-step-coordination-k264`, merges the
catalogue-forces register's CF-20. The route and the independent-change
precondition add the representation clause, scoped to the layout or access
structure the phases encode and not to the items the format carries. Added
with it: its predicate origin, a second near miss, a contraindication, an
`alternative-to` relation to `hide-a-changeable-decision`, the representation
case in the regroup and inverse relations, a change walk-through and
falsifier in the improvement check, Parnas's efficiency point in the Forces,
an Evidence row on Parnas and Ousterhout that records the disagreement over
the sequence condition, and a sentence in the positive example. The routing
answer, the sequence condition, the first near miss and the contrast's text
are unchanged; the contrast now tests the independent-change condition's
other clause. Revision 3, by `forces-step-coordination-k276` integrating
review `forces-step-coordination-k275` F1, states the clause as it applies
to a form that both phases would encode, where revision 2's route and
precondition excluded a form that either phase encoded while its falsifier,
hiding relation and inverse row tested both. A form one phase alone encodes,
the other reaching it through stable operations, is that phase's hidden
decision and passes. The contraindication, the regroup row and the build-tool
near miss's remedy follow. The mechanism, sequence condition, routing answer,
near misses' cases and contrast are unchanged. An editorial change by
`smells-reasons-and-size-k327` recorded the proposal of the catalogue-smells
register's CS-03, the sequence condition as a signal for a unit that changes
for two reasons, as not adopted, and noted that register's reading of Fowler
and Beck's routing rule at its source. No signal, alias, contraindication,
route or relation was added. No claim changed.

**Editorial locator update (solutions-stage-and-presentation-protocols-k537).**
Substantive revision 3, current admission and untested exposure remain.
Only the Evidence row, provenance and this locator note are added;
selection, necessary answers, conditions, mechanism, obligations, checks,
relations and examples retain their original bytes. The external record
`docs/catalogue-evidence/solutions-stage-and-presentation-protocols-k537.md` maps
the previous parent locator to this task's enclosing commit. No application
or efficacy claim follows.

**Agent premise.** The human-era premise is that a person can hold only one
concern in mind at a time, so a phase that holds one is easier to change. An
agent may read an interleaved computation without that difficulty, which would
weaken the benefit for understanding; a stated intermediate format may still
give an agent a narrower task and a direct check for each phase. Both are
hypotheses for the trials. The extra pass is a machine cost and is unchanged
by who writes the code.

## Examples

**Invented positive case.** A web server's log tool reads access-log lines
in three dialects and reports latency percentiles per endpoint. One loop
detects the dialect, extracts fields, normalises endpoint paths and updates
running percentile estimates. Split it: the first phase turns lines into
records of endpoint, status and latency; the second computes the percentiles
from those records. Adding a fourth dialect changes only the first phase; a
new statistic changes only the second. The records stay a private list whose
form no expected change touches, so the representation clause holds. Compare the reports from the old tool
and the two phases on the same logs.

**Invented contrast.** A converter turns spreadsheet exports into a partner's
JSON feed. A designer proposes a phase that reads rows into records and a
phase that writes records as JSON. The concerns form a sequence, so the near
miss's condition holds. But every request in the converter's history has
been a new column that the partner wants, which changes the reader, the
record and the writer together. The independent-change condition fails; the
split would add a format to change on every request. Leave the converter as
one computation.

**Worked example.** The skill's `references/example-entangled-design.md` replays Hughes's Newton example, where a changed composition mechanism made the separation possible. It is a replay, not an application record, and leaves this entry untested.
