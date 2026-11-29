---
id: run-the-old-implementation-as-the-oracle
substantive-revision: 1
title: Run the old implementation as the oracle (parallel run, shadow comparison)
kind: enabling
entanglements: [transition-obstacle]
origin: adapted
lifecycle: active
trial: untested
admission: self-admitted
aliases: [parallel run, shadow comparison, side-by-side comparison, differential testing on production inputs]
conditional: [transition, checkability]
---

# Run the old implementation as the oracle

Adapted from row S9 of the existing-system survey (ES:
`docs/research/existing-system-recomposition-a.md` §5.2 in the Grove
repository), which the synthesis carries as row EK11.9. The cases below are
invented; they are neither executions nor results. Selection comes first: read
the route, its preconditions and the near miss before the application. The
[guide](guide.md) owns the vocabulary, questions and counter-move rules this
entry answers to. The skill's existing-system path owns the preservation
claim, the instrument limits and mismatch classification this entry relies on.

## Selection

**Entanglement.** A running operation is to be served by a candidate
implementation: a rebuilt unit, a changed algorithm or a new store's read path.
No specification states everything consumers rely on, and the suite pins only
what someone asserted. The switch is blocked by an oracle gap. The old
implementation still answers the same inputs, so it can serve as the
reference while the candidate is judged.

### Route: transition-obstacle

**Choose when:** Reaching the target substitutes a candidate for an operation
the running system serves, and preservation evidence for that operation is
missing or incomplete. The old implementation stays runnable on the same
inputs, a stream of real or production-like inputs exists, and the
candidate's effects can be withheld from the outside world: the operation is a
read, or the candidate's writes go only to an isolated sink. Check
[the preconditions](#conditions), especially effect isolation and the
equivalence relation.

**Predicate origin:** adapted. **Evidence:** [Evidence](#evidence), mechanism
and limits; the predicate adapts S9's stated preconditions (side-effect-free
operations, production traffic, comparison tooling, output normalisation), and
the runnable-reference and isolated-sink qualifications are synthesis from its
failure modes.

**Routing answer:** either.
**Question revision:** 1.
**Routing rationale:** the `transition-obstacle` question asks whether
externally held state or consumers must move to reach the target. The move
applies in both cases. Swapping an implementation behind an unchanged
interface moves neither, and the oracle gap is the whole obstacle: that is the
`no` branch. Moving state to a new store while both read paths still answer
the same inputs, with the new read path compared against the old, is the `yes`
branch (ES S17's shadow reads); the move then covers only the reads. Where
consumers must move and the two implementations no longer answer the same
inputs, the seam precondition fails. Applicability implies neither answer.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

**Boundary effect:** none. Before the move, the old implementation serves the
operation and discharges its whole contract, envelope included. During it, the
old implementation still does so and supplies every returned result. The
experiment at the seam takes over no part of how that contract is discharged;
it adds obligations of its own: not to disturb the envelope, and to keep the
candidate's effects in the sink. No responsibility leaves its current owner,
and the baseline has one unit serving the operation, so there is no current
grouping to change and no regroup is owed. The substitution it prepares is
assessed as its own move, with its own counter-moves and deliveries.

<a id="conditions"></a>
### Conditions and route scope

The route above is this entry's only tag; every condition applies to it.

**Signals:**

- `transition-obstacle`: a candidate implementation is ready but its switch
  waits on evidence, because the suite pins only asserted cases and no
  specification covers what consumers rely on.
- `transition-obstacle`: a rewrite's equivalence argument rests on developer-
  written tests alone, while the old implementation still runs in production.

| Precondition | Type | Evidence needed; enabling work if absent |
|---|---|---|
| A seam routes each call to both implementations and returns exactly one result, the old one | Well-formedness | Name the seam: an abstraction over both implementations, or an edge router. If none exists, create it first; that is enabling work, not part of this move |
| The candidate's path performs no externally observable effect: no write, message, charge, lock or quota use visible outside the experiment | Preservation | Trace every effect on the candidate's path, including hidden ones behind a read. Redirect writes to an isolated sink, or exclude the operation. If effects cannot be isolated, this move does not apply |
| The experiment stays within the old path's latency, resource and failure envelope | Preservation | Measure overhead; sample calls, bound the candidate's time and swallow its failures. A candidate failure or delay that reaches a caller changes the operation |
| The preservation claim, with its equivalence relation, is declared before the first run | Preservation | Declare the claim the existing-system path defines, with the old implementation as its reference. The comparator must pass that path's known-bad control; if it does not, the comparison proves nothing |
| The inputs the window will see exercise the behaviours the preservation claim declares | Quality | Map the declared input classes to observed traffic. Add recorded or generated inputs for rare classes, or record them as uncovered; an unexercised class stays undetermined |
| Named non-producers own mismatch classification and the relation's normalisations, and the data owner authorises the candidate's access to real inputs | Authority | Name them before the run, under the existing-system path's mismatch rules. Without the first, reference-defect and noise classifications cannot support a verdict; without the second, the experiment does not run |

**Contraindications and alternatives.** If the operation writes, and the
writes are what the switch must preserve, output comparison cannot see them.
Move the state with a dual write, backfill and switch that reconciles the
stores ([dual write, backfill and switch](entry-dual-write-backfill-and-switch.md)),
or check the effects in a rehearsal environment. If the unit's
coupling means that running a second copy would disturb shared state or
ordering, shadowing risks more regressions than it catches: choose a smaller,
separable unit, or do the enabling redesign first. If the old implementation
can no longer run, or its outputs are known to be widely wrong, it cannot be
the reference. Use the existing-system path's substitute reference, an
owner-authorised specification or captured observations with their coverage
named; comparing only the candidate's own outputs is no preservation evidence
(ES §8.4). If no substitution is planned, leave the design as is.

**Near miss.** A shipping-quote operation looks like a read: it takes a
parcel and a destination and returns prices. Each call also holds provisional
carrier capacity for fifteen minutes. Shadowing a rebuilt quote engine would
double those holds and shrink the capacity real customers can book. The
distinguishing fact is a hidden write behind a read-shaped interface, which
fails the effect-isolation precondition. Isolate the hold behind a sink that
the candidate calls instead, or compare the quote calculation off the live
path.

**Forces.** Production inputs find differences a written suite never
asserted, in both directions: they can expose the old implementation's bugs
too. The comparison has blind spots, which the existing-system path's
instrument table records. It costs overhead, triage and calendar time, and it
exists only while the old implementation stays runnable. (ES S9, §6.3, §8.4)

## Application

1. The designer names the operation and the seam, and declares the
   preservation claim the existing-system path defines, with the old
   implementation as its reference.
2. The designer traces the candidate's effects and isolates them: writes go to
   a sink, or the operation stays out of the experiment.
3. At the seam, the experiment calls the old implementation and returns its
   result. It also calls the candidate on the same input, on a sampled
   fraction if overhead requires, catches the candidate's failures, compares
   the two results under the relation, and records every mismatch with its
   input.
4. Before relying on the comparator, run the path's known-bad control through
   it: a deliberately wrong candidate must produce a recorded mismatch.
5. The named triage owner classifies each mismatch under the existing-system
   path's mismatch rules, which also forbid widening a filter because a result
   differs.
6. The designer states the window's exit before it opens: a volume, a duration
   and the declared input classes seen, with every mismatch classified and
   none unresolved on the declared surface. An unresolved mismatch leaves its
   behaviour undetermined. The result goes to the loop's judgement; switching
   is a separate move, after which the experiment's owner removes the
   experiment.

**Transition (conditional field).** The experiment runs on live traffic, so it
is itself a transitional composition. Its stopping states are: before the
experiment; with the experiment running, the old implementation serving and
the candidate shadowing; and after removal. Each is operable, and the running
state is acceptable as a final state only if its overhead and upkeep are
accepted, which is rarely intended. The experiment's owner is its temporary
owner and removes it on switch or abandonment. Turning the experiment off
restores the old path. Because the candidate's effects are isolated, nothing
external needs undoing; if an effect leaked, the path's recovery rules apply.
Consumers do not move during the experiment. In the `yes` branch the
experiment compares read paths during a state move; that move's own stopping
states, authoritative writer and recovery belong to it, and this field covers
only the experiment's.

## Result

**Contracts.** The old implementation supplies every returned result, as
before. The experiment guarantees that no candidate result, failure or delay
beyond its budget reaches a caller, and that no candidate effect leaves the
sink. The comparator records every mismatch under the declared relation. The
named non-producers classify mismatches and approve normalisations under the
existing-system path's rules.

**Preserved obligations.** Every required behaviour of the operation, because
the old implementation still answers each call, within the stated latency
and failure envelope.

| Obligation | Disposition and discharger | Check |
|---|---|---|
| The operation's required results | Unchanged; the old implementation | The existing suite and monitoring |
| The old path's latency, resource and failure envelope | Unchanged; the old implementation | Latency, resource use and failures compared with the experiment on and off |
| No candidate result, failure or delay beyond the overhead budget reaches a caller | Introduced; the experiment's owner | Overhead measurement, and failure injection in the candidate |
| The candidate's effects stay isolated | Introduced; the experiment's owner | Effect trace, and an audit that the sink is the only destination |
| Comparison under the declared relation | Introduced; the comparator's owner, with a non-producer authority for normalisations | A known-bad candidate is flagged |
| Mismatch classification | Introduced; the named triage owner | Every mismatch classified; an unresolved one reported as undetermined behaviour |
| Handling real inputs in the candidate | Introduced; the data owner's rules extend to the candidate | Access review before the run |
| Removing the experiment | Introduced; the experiment's owner | The experiment is absent after switch or abandonment |

No required promise is dropped. If the window shows a behaviour the owner
decides not to keep, changing it is a separate requirement move.

**Costs and failure modes.** Beyond the forces above: mismatches from the old
implementation's bugs need triage too (ES §8.4). Scientist's documentation
warns that ignoring a difference guarantees the candidate differs; that a
noise-cancelling comparator could also cancel a real regression is the
survey's inference, with no case reported (ES §6.3).

## Check and recovery

Check **preservation** of the old path: compare its results, latency and
failures with the experiment on and off, and audit that the candidate caused
no external effect. These are proposed checks, not results.

Check **improvement**: does the window supply the evidence the switch needs?
The declared input classes are exercised, every mismatch is classified and
none is unresolved, and the comparator flags the known-bad candidate. Falsifiers
include a clean window after the relation was widened to remove differences, a
comparator that misses the known-bad candidate, and declared input classes the
window never exercised.

**Verification benefit (conditional field).** The property is agreement
between candidate and old implementation, under the declared relation, on the
exercised inputs. The check is narrower than an end-to-end preservation
argument: it sits at one operation's interface, and the old implementation
stands in for a written specification of that operation. Joint-extent proxies
are the window's volume and duration and the declared input classes it
exercised. Remaining composition assumptions are the operation's effects,
unexercised inputs, shared errors and invariants crossing the boundary; the
existing-system path's instrument table is the account of what read
shadowing leaves open. Nothing has been measured for this invented case.

**Inverse/recovery.** Remove the experiment at any time; the old path is
unchanged. If the candidate's effects leaked, reconcile them under the
existing-system path's recovery rules; removing the experiment does not undo
them.

## Relations

Targets without admitted entries are deliberately named, unlinked alternatives.

| Type | Target | Condition and reason |
|---|---|---|
| `alternative-to` | Baseline: leave as is | No substitution is planned, or existing evidence already covers the declared surface |
| `alternative-to` | [Dual write, backfill and switch](entry-dual-write-backfill-and-switch.md), reconciling the stores (EK11.16) | The operation writes, and the writes are what the switch must preserve |
| `alternative-to` | The existing-system path's substitute reference: an owner-authorised specification or captured observations (not a catalogue entry) | The old implementation cannot run, or its outputs are known to be widely wrong |
| `enables` | Bounded-component replacement promoted after a clean window: the guide's replacement delivery (not a catalogue entry; EK11.12 is a recorded disposition) | The window's clean result is the evidence that promotion needs |
| `enables` | [faithful component port behind a frozen interface](entry-port-faithfully-behind-a-frozen-interface.md) (EK11.11) | The port keeps the interface and call structure, so each ported call can be compared with the old one |
| `requires` | A seam that routes each call to both implementations: [branch by abstraction](entry-branch-by-abstraction.md) (EK11.5) | The seam is inside the code. What the experiment needs is that move's stopping state with both implementations behind the abstraction, before the old one is deleted; the experiment sits at the abstraction |
| `requires` | A seam that routes each call to both implementations: the edge interception a strangler fig uses, [intercept at the edge](entry-intercept-at-the-edge.md) (EK11.8) | The seam is at the system's edge; the experiment sits at the router |
| `inverse-of` | Remove the experiment (named unlinked alternative) | Structural only; it restores the old path and undoes no leaked effect |

The move prepares a switch and prescribes no replacement: it supplies
evidence for whichever delivery reached the candidate, each registered
separately.

## Evidence

**Origin.** Adapted from ES's S9 transition strategy. The routing predicate
adapts S9's preconditions; its qualifications, the typed preconditions, the
near miss, cases and field structure are our synthesis. They
are not quotations or claims that the cited authors endorsed this entry. No
source code, diagram or long passage is reproduced.

| Claim | Support and limits |
|---|---|
| Missing tests motivate comparison with legacy behavior; capture bypasses and legacy defects limit the evidence | Cloud Adoption [Playback Testing](https://kgb1001001.github.io/cloudadoptionpatterns/Coexistence-Patterns/Playback-Testing/), oracle-gap / hidden-feature / event-capture paragraphs, via catalogue-evolution CE-35 (fresh public primary read; A). Editorial consistency evidence for the existing oracle-gap, input-coverage and mismatch limits only. Offline persistent-state replay remains a rehearsal instrument, not this live-shadow procedure or a new alias. This page supplies no effect-isolation, live-envelope, independent-triage or coverage proof; the register's isolated-test-environment locator was not found, and Entity Comparator remains an unread primary lead in this session |
| Running old and new on production inputs, returning the old result, finds differences a written suite missed | ES §6.3: GitHub's merge rewrite (Martí 2015, R), Scientist's rationale (Toth 2016, R), Shopify's storefront renderer (Vaillancourt 2020, R), Parsoid (Ananian & Sastry 2020, R). ES §8.4 and S9: the AWS authorisation rewrite, whose seven shadow mismatches were all specification gaps (Chakarov et al. 2025, R). Several independent first-hand reports, all reached through one survey |
| The differences run in both directions, exposing the old implementation's bugs too | ES §8.4: Martí 2015 (R); Barak 2026 (R, vendor blog); Ludwig et al. 2026 (M, preprint), by fuzzed differential testing |
| Legacy defects can explain comparison mismatches; agreement alone cannot settle correctness | Cartwright, Horn and Lewis, [Divert the Flow](https://martinfowler.com/articles/patterns-legacy-displacement/divert-the-flow.html), Delivery and Testing (R: authors' aggregation experience), via catalogue-evolution CE-24. Editorial consistency evidence for the existing mismatch/triage limitation only. Neither the full same-input seam, effect-isolation and envelope contract nor independent triage is established. The source's candidate-only testing fallback is recorded, not adopted as differential preservation evidence; changed report scope is a separate requirement decision. Disposition and locator mapping: `docs/catalogue-evidence/evolution-aggregator-displacement-k520.md` in the Grove repository |
| The comparison is blind to writes and side effects | ES §6.3: Toth 2016; Nielsen & Johnsen 2018; Dangoor 2020; Ferri & Coggrave 2024 (R); Diffy's default exclusion of mutating requests (A) |
| Coupling that blocks a port also blocks shadowing | ES §6.3: Toub 2026 (R, vendor-linked); one source |
| Errors both versions share stay invisible | ES §6.3: Knight & Leveson 1986 (X); Nogueira et al. 2026 (X, preprint); Yang et al. 2011 (M) |
| Noise filters hide differences | ES §6.3: the Scientist README (A), that ignoring a difference guarantees the candidate differs; Vaillancourt 2020 (R), equivalence relaxed for time and randomness. That Diffy's noise cancellation (Khanduri 2015, R) would also cancel a real regression is the survey's inference; no case is reported |
| The oracle exists only while the old system runs | ES §8.4: Cartwright et al. 2022 (R, consultancy's own cases) |
| The predicate's qualifications, the `either` answer and the six typed preconditions identify where the move applies | New synthesis from those limits; no measured retrieval or application result |
| This catalogue form improves selection or transfer | Hypothesis only; no application or comparative result for this entry |

The cutover inquiries that record skipped parallel tests (ES §4.4) are
failure-only evidence, and this entry does not rely on them.

**Mining provenance.** Exact material used: the repository survey
`docs/research/existing-system-recomposition-a.md`, §4.4, §5.2 row S9, §6.3,
§6.5 and §8.4, and the synthesis `docs/research/decomposition-synthesis-a.md` §8.2
row EK11.9. Access here is survey-mediated, not a fresh primary-source read.
No primary text is quoted, and no permission to reproduce primary prose, code
or figures is inferred from survey access.

The CE-24 editorial contribution used `docs/research/catalogue-evolution-a.md`
§1, CE-24 and §5.2, plus a fresh public primary read of Divert the Flow on
6 October 2026, especially Delivery and Testing. It adds no quotation, code,
diagram or source adaptation. Related migration mechanisms remain separate.

**Lifecycle/trial rationale.** Active after seed admission; untested because
no actual application of this entry has been recorded. Known uses of this
exact entry: none. The source-reported experiments remain source evidence only.

**Admission record.** Author: the commissioned seed session
`seed-oracle-evidence-k175`. Admitter: the same session, acting under the
repository owner's scope grant for the seed catalogue (`strategy-catalogue-k29`).
Independence: **self-admitted** — author and admitter are one session, so
admission supplies no independent support. Rationale: the full entry was read
against the entry form; the `either` answer follows because the move applies
whether or not state or consumers move; the shipping-quote near miss tests
effect isolation (preservation), distinct from the contrast's input-coverage
(quality) condition. The evidence register holds the record.

**Revision record.** Substantive revision 1, the first admitted text. Consumers
identify this text by its enclosing VCS commit or export digest. An editorial
change by `seed-coexisting-forms-k176` split the seam `requires` row by where
the seam sits and linked the now-admitted branch-by-abstraction entry (EK11.5);
no claim changed. An editorial change by `seed-bounded-replacement-k179` linked
the now-admitted faithful-port entry (EK11.11) and named the guide's
replacement delivery as the other `enables` row's target, in place of EK11.12,
which is a recorded disposition; the condition is unchanged and no claim
changed. An editorial change by `seed-edge-interception-k183` linked the
now-admitted intercept-at-the-edge entry (EK11.8) in the edge seam's
`requires` row, keeping its condition; no claim changed. An editorial change by
`seed-state-moves-k184` linked the now-admitted dual-write-backfill-and-switch
entry (EK11.16) in the state-move `alternative-to` row and its
contraindication, keeping the condition; no claim changed.

An editorial contribution by `evolution-aggregator-displacement-k520` adds
scoped consistency evidence for the existing legacy-defect/mismatch limit.
The full contract, revision 1, seed admission and untested standing remain.
No alias, route, precondition, promise or check changes; the external
record maps the earlier and current source locators.

Editorial CE-35 evidence by `evolution-state-transition-k514` retains
substantive revision 1, the seed admission and untested standing. The public
draft and research register's CE-35/CAP-S10/13 strands leave state comparison
with the existing rehearsal alternative; they add no check step or effect
guarantee. Source access, the isolation-locator discrepancy, unsupported
fields and old/new locator mapping are recorded in
`docs/catalogue-evidence/evolution-state-transition-k514.md` in the Grove
repository. No source prose, code or figure is reproduced or adapted.

**Agent premise.** The human-era premise is that building the comparison
harness and triaging mismatches are costly, so shadowing is kept for
high-stakes rewrites. Documented evidence: the strongest equivalence evidence
in reported agent-era replacements is shadowing (Barak 2026, vendor blog;
Chakarov et al. 2025; ES S9), and agents under test pressure have changed the
oracle instead of the code (ES §6.5). Hypothesis: agents make the harness
cheap enough to shadow smaller units routinely. Cheap harnesses do not change
the blind spots; a widened comparison filter would be the same failure as a
changed oracle (our inference), which is why normalisations need a
non-producer's approval.

## Examples

**Invented positive case.** A library-lending service rebuilds its
due-date calculation, which applies loan rules, holidays and branch closures.
The calculation is a read: it returns a date and changes nothing. The service
calls both implementations at the existing operation, returns the old date and
records every difference. A named librarian-operations owner classifies the
differences; some turn out to be the old implementation's holiday bugs. Test
that the window exercised each loan rule before treating it as evidence.

**Invented contrast.** The same service's rebuild changes only the rule for
inter-branch loans of rare items, which occur a few times a year. A two-week
window sees none, and its clean result says nothing about the changed rule.
Unlike the near miss's hidden write, this fails the input-coverage quality
condition: add recorded or generated inter-branch cases, or report that rule
as undetermined.
