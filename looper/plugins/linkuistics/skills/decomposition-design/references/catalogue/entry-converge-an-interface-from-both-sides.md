---
id: converge-an-interface-from-both-sides
substantive-revision: 1
title: Converge an interface specification against its provider and its clients (two-sided specification)
kind: process
entanglements: [joint-verification]
origin: adapted
lifecycle: active
trial: untested
admission: self-admitted
aliases: [two-sided specification, interface convergence, multi-sided validation]
conditional: [checkability, process]
---

# Converge an interface specification against its provider and its clients

Adapted from the specification loop in Appel et al. 2017, §3(a)(ii), which the
design-iteration survey carries as its interface-convergence loop (DI:
`docs/research/design-iteration.md` §10.1 in the Grove repository) and the
synthesis names as a process entry to seed (§8.4). This is a bounded
subordinate procedure, not a design move. It works on one candidate's written
interface contract and changes no code or model. The cases below are
invented; they are neither executions nor results. Selection comes first:
read the route, its preconditions and the near miss before the application.
The [guide](guide.md) owns the vocabulary, questions and counter-move rules
this entry answers to. The redesign loop owns selection, alternatives,
comparison, judgement, application and the exit.

## Selection

**Entanglement.** A candidate draws an interface between a provider and its
clients, and each client has a property of its own to establish. The client's
property can be checked only by reading the provider's implementation,
because the interface's specification is too weak to carry what the client
needs. Or the specification was drafted from a client's side, and the
provider does not meet it. The parties are the provider, every client that
relies on the interface, and any other party whose actions the specification's
assumptions constrain. The shared knowledge is what the provider guarantees
and what it assumes of its callers, which nobody has yet checked from both
sides.

### Route: joint-verification

**Choose when:** A named client property can at present be checked only
jointly with a provider's implementation, because the provider's interface
specification, drafted from either side, is not yet shown to be both met by
the provider and sufficient for its clients, and no evidence already shows
that the provider's behaviour lacks what a client needs. The provider and every
client in the comparison scenarios exist as checkable artefacts, code or
models, at recorded revisions. Each side has a check that can establish its
fact. The specification is the candidate's written contract, which may be
revised without changing either party. Check [the preconditions](#conditions),
especially client scope and the fixed parties.

**Predicate origin:** adapted. **Evidence:** [Evidence](#evidence), procedure
claim. Proving a module against its specification, then a client against the
same specification, and revising it when it is "too weak for client use", is
the source's loop. The known-lack, fixed-parties, named-clients and
written-contract qualifications are synthesis.

**Routing answer:** either.
**Question revision:** 1.
**Routing rationale:** the `joint-verification` question asks whether the
named property depends on interference between state owners. The probe needs
no answer to it. For sequential calls the specification is a precondition and
a postcondition. Where the parties interfere, the specification must state the
interference, and every party whose actions it constrains must be named and
checked (the form precondition). The source notes that the closer components
interact, the less clear the distinction between client and implementation
becomes. Where no party is the provider, the probe does not apply, and the
contraindications name the symmetric alternative. These are preconditions,
not routing facts, so the probe applies under either answer.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

**Boundary effect:** none. The provider and its clients are fixed during the
probe, and its revisions are proposals for one candidate's written contract.
No responsibility or invariant changes owner through the probe, and no
regroup is owed. Adopting a revision is the campaign's. An adopted revision
can introduce a caller assumption or remove a guarantee, and it is accounted
for by the candidate that adopts it. A change to a party, or to which party
discharges a clause, is a different candidate with its own boundary effect.

<a id="conditions"></a>
### Conditions and route scope

The route above is this entry's only tag; every condition applies to it.

**Signals:**

- `joint-verification`: a client's proof or model check goes through only
  when the provider's implementation is unfolded into it, not against the
  provider's stated interface.
- `joint-verification`: a provider's specification was written and checked
  alone, and the first client to rely on it cannot establish its own property
  from it.

| Precondition | Type | Evidence needed; enabling work if absent |
|---|---|---|
| The interface belongs to a candidate that the campaign has registered, and the provider and each client are named at recorded revisions | Well-formedness | Name the candidate, the provider and each client, and record their revisions. Without a registered candidate there is nothing for the result to return to |
| Each named client has a stated property of its own that relies on the interface | Well-formedness | Write each client's property first. Without it, nothing shows the specification to be "useful", and the probe can only check the provider |
| The specification's form can state the interaction the parties have, and every party it constrains is named | Well-formedness | For sequential calls, a precondition and a postcondition. If another party changes the provider's state during or between calls, first give the interaction a form that states it ([Give each thread a rely and a guarantee](entry-give-each-thread-a-rely-and-a-guarantee.md), or [State what a component assumes of its environment](entry-state-environment-assumptions.md) for input orders). Name every party whose actions an assumption constrains, whether or not it calls the provider, and check the assumption against each. Otherwise the form, not the parties, produces the conflicts |
| The provider and the clients stay fixed at their recorded revisions throughout | Preservation | A need that only a code or model change would meet ends as a conflict or an unattributed failure under the application's rules, with the change named as a lead; the change is not made. The source re-establishes consistency "by mechanically guided code or proof repairs"; code repairs are application, which the campaign owns. Proof repairs stay inside the probe |
| Each side's check can establish its fact, not only refute it | Quality | Name the prover, or the model checker and its declared bounds. Tests and property-based tests can only refute. The source names property-based testing among the aids that "help to debug specifications early". With tests alone, record results as *not refuted*, and never mark the specification two-sided |
| Every client that relies on the interface in the comparison scenarios is named | Quality | Enumerate the clients from the candidate's composition, not from the first one to hand. The source generalises the check "to multi-sided" "to avoid over-specialization", meaning several implementations as well as several clients. This entry fixes one provider; a second implementation is a second run. A clause removed because no named client uses it can take away a guarantee an unnamed client needs |
| The decision owner allows revisions to the candidate's written contract and names the probe owner | Authority | The probe owner keeps the revision log. If the interface has consumers outside the change, the probe only adds guarantees. Removing a guarantee they may rely on, or adding an assumption they must meet, is a requirement change; record it as a lead for the campaign and the promise's owner, and do not write it |

**Contraindications and alternatives.** If no specification has been written
on either side, the probe has nothing to revise. Draft one first, using
[State each operation's precondition and postcondition](entry-state-pre-and-postconditions.md),
then converge it. If the client's property depends on how several providers'
steps interleave, and not on one interface, route to
[Split a joint check only along small, tight interfaces](entry-split-a-joint-check-along-small-tight-interfaces.md)
or to [Check the joint at the components' observations](entry-check-the-joint-at-component-observations.md).
If evidence already shows that the provider's behaviour lacks what a client
needs, the probe would only re-derive that conflict; generate candidates that
change a party (the near miss). If the parties' roles blur so that each
provides to the others, use
[Give each thread a rely and a guarantee](entry-give-each-thread-a-rely-and-a-guarantee.md),
whose form is symmetric. If only tests are available on a side, use the
comparison step's cheapest discriminating observation instead, and keep the
interface's strength an open question. If the interface is not about to be
relied on, leave it as is.

**Near miss.** A photo-sharing service's candidate puts an upload queue
between its web tier and its thumbnail worker. The queue's documentation
promises at-least-once delivery, and its tests show a message delivered twice
after a reconnect. The worker's property needs each upload processed once.
Converging the queue's specification would end in a conflict that the tests
already show. The distinguishing fact is that evidence already shows the
provider's behaviour lacks the property, so the known-lack qualification
fails. Develop a candidate that changes a party,
for example by making the duplicate visible in the interface
([Put distribution in the interface](entry-put-distribution-in-the-interface.md)).

**Forces.** The source's premise is that a specification written from one
side is usually wrong for the other: "typically one finds that the properties
guaranteed" by it "are too weak for client use", and a specification drafted
while verifying the client is typically "unsatisfiable, or at least not
satisfied by A". Both sides constrain it: "clients cannot assume more than is
specified, and implementations cannot fail to guarantee all that is
specified". Converging against the clients at hand risks fitting them alone.
(Appel et al. 2017, §2(b) and §3(a)(ii).) Baumann et al. 2012 report that
contracts "just strong enough resp. just weak enough" are hard to find (via
CR-A §1.1).

## Application

1. The decision owner names the candidate, the interface, the provider, every
   client in the comparison scenarios and every other party an assumption
   constrains, each at a recorded revision, and each client's own property.
   The decision owner declares the allocation under the process contract
   below. The probe owner names each side's check and its bounds.
2. The probe owner opens the revision log, a plain-text file, with the draft
   specification as revision 0. The draft may come from either side.
3. Each revision is checked in the same order. The provider check comes first
   and is one round. For each clause, the result is *discharged*, *refuted*
   (with the counterexample), or *not discharged* within the per-check limit.
   Unless the provider fails, the pass over the named clients follows, as one
   round. Each client's property is checked with the revision as the only
   description of the provider. Any other named party is checked against the
   assumptions that constrain it. Each result is again discharged, refuted or
   not discharged. If the provider fails, the client pass for that revision is
   marked *skipped*. Each result names the check run's output, such as a file
   or a command record.
4. The probe owner classifies each failure. A provider failure names its
   clause. A client failure is *attributed* when the owner names the guarantee
   the check lacked, or the assumption the client could not establish.
   Otherwise it is *unattributed*: the log records it, and no revision is
   written for it.
5. The probe owner writes the next revision, each change citing the result
   that caused it. For an attributed client failure, the change adds the
   missing guarantee, or relaxes the assumption. For a provider failure on a
   clause that no named client's attributed need cites, the change removes the
   clause. For a provider failure on a clause that a client needs, the change
   is a *sparing assumption*: one under which the provider would not owe the
   clause. Where the interface has consumers outside the change, only the
   first kind of change is written; a removal or a sparing assumption is
   recorded as a lead instead (the authority precondition). A revision may
   combine changes. The next round's checks decide whether each change worked.
6. A need is a **conflict** when the log shows both attempts failing. The
   provider refuted, or did not discharge, a revision that carried the
   guarantee. And a named client failed to establish a revision that carried
   the sparing assumption, or the owner recorded why no sparing assumption can
   be written. The conflict cites those results. It records that these attempts
   failed, not that no revision could meet the need. The next revision leaves
   out the guarantee and its sparing assumption, and the need is not revised
   again. A refutation is a fact
   about the provider as recorded; a result that was not discharged is only an
   unknown. No conflict is marked after the cap.
7. The probe returns to step 3 for each new revision, until the process
   contract's completion or cap. It then returns the log to the owning
   campaign.

**Verification benefit (conditional field).** *Property and boundary:* each
named client's own property, checked against one revision alone, with the
provider checked against the same revision. The boundary is that revision.
The benefit holds only for a revision that is two-sided for the named clients.
*Joint-extent proxies:* none are claimed. A two-sided revision shows that the
named clients' checks no longer read the provider's implementation. It does
not show that any check is smaller, faster or cheaper to repeat, and no source
measured that for this loop. *Remaining composition assumptions:* the provider
composed in the system is the revision checked; clients and other parties that
are not named are unchecked; each checker's own assumptions hold, including
its bounds for a model check; the specification's form states every
interaction the parties have; and the system property that composes the
clients still needs its own composition argument. A two-sided revision shows
nothing about parties or properties outside the log.

**Process contract (conditional field).** *Input:* one registered candidate's
interface; the provider, the named clients and any other constrained party at
recorded revisions; each client's own property; each side's check with its
bounds; a draft specification from either side; and an allocation. *Output:*
one plain-text revision log, kept with the campaign's records. It holds every
revision; each change with the result that caused it; for every revision, the
provider's per-clause result and each named client's result or a skipped mark,
each naming its check run's output; each unattributed failure; and each
conflict with the results it cites. The parties are unchanged. *External
judge:* the probe has no verdict of its own. Each side's check decides one fact
per run: whether that side discharges the current revision. A two-sided
revision is not a behaviour verdict, because whether each client's property is
the required behaviour stays open. The source's own guarantees hold "subject to
appropriateness of the externally visible specifications". Nor is it an
improvement verdict. The campaign's declared judge takes both verdicts on any
candidate that adopts a revision. *Finite allocation:* before revision 0 is
checked, the decision owner declares a number of rounds and a time limit per
check run. They come from the iteration's declared per-iteration spend.
Writing the revisions is writing the candidate's local contract, which the
campaign's investment ceilings count as discovery and decision work (D). The
source states no allocation ("and so on"), so none is inherited. A round is
one provider check or one pass over the named clients, and each spends one.
*Observable exit:* the probe is complete when the latest revision has a
provider result that discharges it and a result for every named client, and
every client failure on it is a recorded conflict or an unattributed failure.
With no client failure, the revision is **two-sided for the named clients**.
Otherwise it is **complete, not two-sided**. Anyone can check either by
reading the log. This completion is a fact about the log and the checks it
records, on fixed parties. It is not the campaign's exit. The goal fact that
ends the campaign is judged by the campaign, and a two-sided revision neither
meets nor refutes it. *Cap consequence:* at the first exhausted allocation,
stop. Mark the latest revision **unconverged**, and mark every side not yet
checked on it as unchecked. Mark no new conflict. Return the log. It claims
neither completion nor a conflict for any need still open. *Return to the
owning campaign:* the log goes to the generation and comparison steps (the
loop's steps 3 and 4) for the candidate that owns the interface. There, the
rule that "an interface needs a provider that can establish its guarantee
under the assumption **and** a composition that can establish the assumption"
is decided on the recorded checks. The campaign may adopt a completed revision
as that candidate's local contract, with its evidence scoped to the named
parties and their revisions. A revision that is complete but not two-sided
does not meet that rule for the clients that failed. An unconverged revision
is a draft, whose open needs are unresolved work. Each conflict and each
unattributed failure returns to selection as a lead, with the scenario that
cannot yet be explained. It may be a guarantee nobody owns, a party whose
behaviour lacks what another needs, or a client's own defect. A change to a
party, or to which party discharges a clause, is a different candidate.
Nothing counts toward N until the campaign registers it while generating
alternatives, and a recorded conflict cannot stand in for that step's
materially different challenger. Revising a published interface's
documentation is application, which the campaign owns. The goal fact, the
campaign's exit and its caps stay the campaign's. The probe cannot extend
them.

## Result

**Contracts.** The probe owner changes no party. After each round the owner
confirms that each party is at its recorded revision. Every check run appears
in the log with its revision, result and output. A revision is marked
two-sided only when the provider and every named client discharged that
revision. The log names each side's check, its bounds and the parties it
covers. The design's own contracts are unchanged until the campaign adopts a
revision.

**Preserved obligations.** Every required behaviour, because no party changes
and no revision is adopted by the probe.

| Obligation | Disposition and discharger | Check |
|---|---|---|
| Every design obligation of the baseline and of the candidate's parties | Unchanged; its current owners | Each party's revision after the probe equals its recorded revision |
| Keeping the parties fixed | Introduced; the probe owner, ending when the log is returned | The same revision comparison after each round |
| A complete record of every check run and every revision | Introduced; the probe owner | Every revision has a provider result and, for each named client, a result or a skipped mark, each naming its check run's output |

No obligation is removed, moved or dropped by the probe. A revision the
campaign adopts is accounted for by the adopting candidate: an added
assumption is introduced for its callers, and a removed guarantee is removed,
or dropped where a consumer outside the change relied on it, with its owner's
authorisation.

**Costs and failure modes.** Specification and proof effort dominate. Baumann
et al. 2012 report that specification, not verification, is the bottleneck
(via CR §4.4). The log can mislead in four ways. A revision can be two-sided
only for the clients named. A model check can discharge a clause only within
its bounds. A clause the provider did not discharge may be true. And a
revision that removes a clause no named client used can leave an unnamed
client without a guarantee it relied on.

## Check and recovery

Check **preservation**: after the probe, the provider and each named party are
at their recorded revisions, and no party's code or model was changed. These
are proposed checks, not results.

Check **improvement**: has the generation or comparison step gained a decided
interface row? A revision marked two-sided should cite a provider result and a
result for every named client on that revision. Every conflict should cite both
of its failed attempts, or the recorded reason no sparing assumption could be
written. The unconverged mark should match the cap it reached. Falsifiers
include these cases:

- a revision marked two-sided whose client check read the provider's
  implementation;
- a conflict that cites only one of its two attempts, or one marked after the
  cap;
- a refuted clause presented as a clause the provider did not discharge, or
  the reverse;
- a two-sided revision presented as covering a client that was not named.

A client named after the probe, which then fails, is the recorded scope
limit, not a falsifier.

**Inverse/recovery.** No inverse is owed: the probe changes no party. If a
party's revision changed during the probe, the fixed-parties precondition
failed. Keep the earlier results in the log as history for the old revision.
Record the new revision, and check the latest specification revision again
from step 3 within the remaining allocation. If a check turns out to have been
misconfigured, mark its results void and rerun them the same way.

## Relations

Targets without admitted entries are deliberately named, unlinked alternatives.

| Type | Target | Condition and reason |
|---|---|---|
| `alternative-to` | Baseline: leave as is | The interface is not about to be relied on, or its strength is not in question |
| `alternative-to` | The comparison step's cheapest discriminating observation (not a catalogue entry) | Only tests are available on a side, so no revision can be shown two-sided |
| `alternative-to` | [Split a joint check only along small, tight interfaces](entry-split-a-joint-check-along-small-tight-interfaces.md) | The client's property depends on several components' interleaved steps, not on one interface |
| `alternative-to` | [Check the joint at the components' observations](entry-check-the-joint-at-component-observations.md) | The claim is the joint's own, over several components composed by a part with actions of its own |
| `alternative-to` | [Put distribution in the interface](entry-put-distribution-in-the-interface.md) | The provider's behaviour is known to lack what the client needs, and the lack is a distribution failure; the near miss |
| `composes-with` | [State each operation's precondition and postcondition](entry-state-pre-and-postconditions.md) | No specification exists yet; that entry drafts one, and this probe converges it |
| `requires` | [Give each thread a rely and a guarantee](entry-give-each-thread-a-rely-and-a-guarantee.md) | Another party changes the provider's state during or between calls, so the specification needs a form that states the interference |

The entry prescribes no replacement. A change to a party that a conflict
calls for is chosen by the campaign, not by the probe.

## Evidence

**Origin.** Adapted from the specification loop in Appel et al. 2017. The
fixed parties, the exclusion of the source's code repairs, the three results
per check, the check order, the revision and conflict rules, the completion,
the cap, the typed preconditions, the near miss, the cases and the field structure
are our synthesis. They are not quotations or claims that the authors endorsed
this entry. No source code, diagram or long passage is reproduced.

| Claim | Support and limits |
|---|---|
| The loop: prove A against its specification; prove a client B relying on it; find it "too weak for client use"; revise it, re-prove A, "and so on"; the result has "been demonstrated both to be implementable (by A) and useful (to B)" | Appel et al. 2017, §3(a)(ii) (A, a position paper; read in full here; also CR-A §1.1 and DI-a §8.1, which read it) |
| A specification drafted from the client's side is typically "unsatisfiable, or at least not satisfied by A" | The same section (A) |
| Two-sided evaluation "should often be generalized to multi-sided" "to avoid over-specialization" | The same section (A); DI-a §8.1 lists over-specialisation to one client as the loop's failure mode |
| The source re-establishes consistency "by mechanically guided code or proof repairs" | The same section (A). Excluding code repairs is our synthesis, because application is the campaign's |
| "Execution inside the proof assistant and property-based testing help to debug specifications early" | The same section (A) |
| Both sides constrain a specification; "The closer components interact, the less clear the distinction between client and implementation becomes" | Appel et al. 2017, §2(b) (A) |
| A verified system's behaviour is established "subject to appropriateness of the externally visible specifications" | Appel et al. 2017, §2(a) (A) |
| Contracts must be "just strong enough resp. just weak enough", and are hard to find; specification, not verification, is the bottleneck | Baumann et al. 2012 (R), via CR-A §1.1 and CR §4.4; not read here |
| Local contracts are too weak for clients until a client's proof strengthens them | CR §4.3 (Moderate for the human half: Appel et al. 2017, Baumann et al. 2012 and others) |
| An interface checked from both sides is a progress signal, graded Low | DI §11 |
| The loop's exit is a fact about the design, unlike most stated loops | DI §10.1; DI-a §8.1 |
| The `either` answer, the qualifications, the check order, the revision and conflict rules, completion and cap identify where and how the probe applies | New synthesis; no measured retrieval or application result |
| The loop helps as claimed | No measured evaluation of the loop was found. The source is a position paper, and its examples are the authors' own projects |
| Consumer-origin expectations and the risk of over-specialising to named clients | Robinson, [Consumer-Driven Contracts](https://martinfowler.com/articles/consumerDrivenContracts.html), Consumer Contracts/Consumer-Driven Contracts/Implementation/Liabilities (A; public primary sections read). Consistent with the existing client-scope condition and unnamed-client limit. It does not establish this entry's fixed-party procedure, fact-establishing checks, completion or cost benefit. Consumer-driven tests alone do not satisfy the quality condition. CE-18/§4.1's disposition record, `docs/catalogue-evidence/evolution-consumer-contracts-k511.md` in the Grove repository, retains their distinct scope |

**Mining provenance.** Exact material used: Appel, Beringer, Chlipala, Pierce,
Shao, Weirich & Zdancewic, "Position paper: the science of deep
specification", *Phil. Trans. R. Soc. A* 375:20160331 (2017), as the PubMed
Central copy PMC5597730, read in full by `seed-bounded-loops-k187`. The
evidence register records its address and digest. Also used: the repository
surveys `docs/research/compositional-reasoning-a.md` §1.1 and §7.2,
`docs/research/compositional-reasoning.md` §4.3 and §4.4,
`docs/research/design-iteration-a.md` §8.1, and
`docs/research/design-iteration.md` §10.1, §11 and §12. The synthesis
`docs/research/decomposition-synthesis-a.md` §8.4 was used too. Short quotations
of Appel et al. are from the article; those of Baumann et al. and Xu et al.
are as CR-A quotes them. Baumann et al. 2012 and Xu et al. 2025 were not read
here.

**Lifecycle/trial rationale.** Active after seed admission; untested because
no actual application of this entry has been recorded. Known uses of this
exact entry: none. The authors' reports of their projects remain source
evidence only.

**Admission record.** Author and admitter: the commissioned seed session
`seed-bounded-loops-k187`, acting under the repository owner's scope grant for
the seed catalogue (`strategy-catalogue-k29`).
Independence: **self-admitted** — author and admitter are one session, so
admission supplies no independent support. Rationale: the full entry was read against
the entry form, the process conditional row and the checkability row. The
three limits on process entries were tested separately. The `either` answer
holds because the probe needs no interference fact. Interference changes only
the specification's form and the parties that must be named, which are
preconditions. The near miss tests a
provider whose behaviour is known to lack the property, which is distinct from
the contrast's unnamed client. The evidence register holds the record,
including which conditional fields were triggered and how each was checked.

**Revision record.** Substantive revision 1; no earlier revision. Consumers
identify this text by its enclosing VCS commit or export digest.
Editorial evidence contribution by `evolution-consumer-contracts-k511`:
`docs/catalogue-evidence/evolution-consumer-contracts-k511.md`, Revision and
locator mapping, in the Grove repository. It adds consistency evidence only;
all contract fields, admission and untested standing retain their meanings
at revision 1.

**Agent premise.** The human-era premise is that specification and proof
effort are scarce, so a specification is revised only when a client's proof
forces it. Documented agent evidence shows the problem the loop addresses.
In one benchmark, "Models generate specifications sufficient for local
correctness but insufficient for compositional soundness" (Xu et al. 2025,
DafnyComp; M, one benchmark, confounded; via CR-A §7.2). Hypothesis: when
checking is cheap, an agent can run the loop over every named client on each
revision, which widens the client scope that human effort kept narrow.
Whether agents keep the parties fixed rather than repair code to fit a
clause is untested.

## Examples

**Invented positive case.** A spreadsheet application's candidate separates
formula evaluation from cell storage behind a `read(cell)` operation. The
named clients are the evaluator and the CSV exporter. The evaluator's property
is that evaluating an acyclic formula returns the value computed from the
current cells. The decision owner allows ten rounds. Revision 0 says `read`
returns the stored value of a written cell. The storage module discharges it,
and so does the exporter. The evaluator fails, attributed to two needs: `read`
must change no cell, and it must give a value for cells never written.
Revision 1 adds both guarantees. The storage module discharges the first and
refutes the second, since reading an unwritten cell raises an error, so the
client pass is skipped. Revision 2 keeps the first and replaces the second
with a sparing assumption: callers read only written cells. The storage module
discharges it. The exporter establishes the assumption, but the evaluator
cannot, because formulas may name empty cells. Both attempts at the empty-cell
need have failed, so the owner marks it a conflict. Revision 3 is revision 0
plus the no-change guarantee. The storage module and the exporter discharge
it, and the evaluator fails only on the conflicted need. The probe is complete,
not two-sided, after seven rounds. The campaign receives a revision that the
provider meets, one conflict and no unattributed failure. The conflict is a
missing failure rule: nobody owns the value of an empty cell. The campaign
develops its own candidates for it, such as a default in storage or handling
in the evaluator.

**Invented contrast.** A drawing application's candidate puts polygon
operations behind a geometry interface. The probe names only the renderer as a
client. It removes a clause promising counter-clockwise vertex order, because
the renderer does not use it, and the revision is two-sided. The
collision-detection module, which also calls `intersect`, relies on that order
and was not named. The converged revision is over-specialised to the renderer.
Unlike the near miss's known lack in the provider, this fails the named-client
condition. Enumerate the clients from the candidate's composition before the
first round, and treat any client named later as unchecked.
