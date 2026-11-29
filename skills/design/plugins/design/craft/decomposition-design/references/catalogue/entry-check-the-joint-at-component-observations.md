---
id: check-the-joint-at-component-observations
substantive-revision: 1
title: Check the joint at the components' observations, and place each claim with the scope whose action it is
kind: re-conception
entanglements: [joint-verification]
origin: adapted
lifecycle: active
trial: untested
admission: self-admitted
aliases: [compose at observations, observation not machinery, system model at component observations, whose action is it]
conditional: [checkability, transition]
---

# Check the joint at the components' observations

Adapted from row D22 of the combined compositional-reasoning survey (CR:
`docs/research/compositional-reasoning.md` in the Grove repository), which the
synthesis carries as row EK10.18. The cases below are invented. They are not
executions or results. Selection comes first: read the route, its preconditions
and the near miss before the application. The [guide](guide.md) owns the
vocabulary, questions and counter-move rules that this entry answers to.

The components of a system and the **joint**, the part that composes them and
has actions of its own, are ordered by dependency, with the joint at the top.
Each has a machine-checked design model. A claim is placed by asking **whose
action it is**, not which scope owns the thing it names or which model can state
it: it goes to the highest scope its text names, and the joint takes only claims
that no single component delivers alone. The joint's model reads each component
through its **observations**, the facts readable at the component's boundary,
never through its steps. The obligation moves, and part of it lands on the
components' contracts: each must expose the observation that decides a joint
claim, and a claim that cites a lower scope's claim inherits that claim's
narrowings. The evidence is one repository's own modelling record, on one
subject.

## Selection

**Entanglement.** An invented warehouse service has three components in a
fixed dependency order, stock, orders (which depends on stock) and dispatch
(which depends on orders), and a fulfilment workflow above them that composes
them: among other things it cancels an order and asks stock to release the
order's reservation. Each has a design model under a model checker. The claim
that a cancelled order never keeps a reservation was filed with stock, because
stock owns reservations. To state it, stock's model imported orders'
cancellation steps and the workflow's release call, and the property then
restated stock's own release branch: no change the team could make to the
model made it fail. The cancellation is the workflow's action, so the claim
belongs to the joint. The joint's model reads two facts, whether an order is
cancelled and whether it holds a reservation, and nothing of either component's
steps. Stock's contract did not expose the second fact, so it is added.

### Route: joint-verification

**Choose when:** A named claim concerns several components that are composed
by a part with actions of its own, and the components and that joint have a
dependency order with the joint at the top; the claim depends on how the
components' states combine under the joint's actions, and no single component
delivers it alone; each component can expose, at its boundary, a fact that
decides its part of the claim without the joint's model reading its steps; and
the checks are design models whose added work a model checker carries. Check
[the preconditions](#conditions), especially the placement condition and the
observation condition.

**Predicate origin:** adapted. **Evidence:** [Evidence](#evidence), mechanism
claim. The placement rule, the observation discipline, the narrowing that a
citation carries and the vacuous property are the repository's placement
decision record and its modelling log, via CR D22 and CR-A §8.1 and §8.2, and
read here directly. The complement of small component models and one model of
the joint, with a checker carrying the added work, is CR-A §6.3's inference.
The warehouse cases and the step that looks for a failing control are synthesis.

**Routing answer:** yes.
**Question revision:** 1.
**Routing rationale:** the `joint-verification` question asks whether the named
property depends on interference between state owners. Before the move it does:
the claim is about how several components' states combine under the joint's
actions, and no component's model can see it without importing another's steps.
Where a claim mentions two components but one of them delivers it alone, reading
a value of the other that nothing changes while it reads, the property does not
depend on interference between owners, the honest answer is `no`, and the
source's own rule places that claim in the one component's model. That is the
near miss below. The source states the placement rule and its costs; placing the
move under the interference fact is the synthesis's EK10 placement, not a
property the source states.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

**Boundary effect:** separates the checking of claims among the scopes by whose
action each is. A claim one component delivers goes to that component's model,
a claim no component delivers alone goes to the joint's, and a claim over every
scope's actions becomes one claim per scope, each over its own actions. What one
model held is divided among several, so the current-unit regroup alternative is
owed: check the coupled components together as one unit, and where they are
separate units, merge them so that one owner delivers the claim (see
[Relations](#relations)). The components, their owners and the joint do not
otherwise change, but the components' contracts may gain observations.

<a id="conditions"></a>
### Conditions and route scope

The route above is this entry's only tag; every condition applies to it.

**Signals:**

- `joint-verification`: each component's model is green, and the defects that
  matter appear only in a model of the joint (in the source, fifteen findings
  about the joint came only from the system-level model, which the campaign had
  predicted before any model existed).
- `joint-verification`: a component's model can state a claim only by importing
  the steps of a scope above it, or a claim is filed with the scope that owns the
  thing it names while the action it constrains belongs to a scope above (the
  placement record's case, which it calls a dependency inversion).

| Precondition | Type | Evidence needed; enabling work if absent |
|---|---|---|
| The components and the joint have a dependency order, with the joint at the top, and each claim is placed at the highest scope its text names | Well-formedness | Look up each term the claim uses and take its owning scope; the highest owner is the claim's place. The source calls this checkable, and falsifiable by exhibiting a term whose owner disagrees. A term whose meaning is split across scopes (the source's *action*) has no single owner, so a claim quantified over it is read in each scope's own admitted set and stated once per scope; without that reading, the source says, the lookup "has nothing to compare". Where the dependencies form a cycle, breaking it is enabling work under `dependency-tangle` |
| A claim at the joint is one no single component delivers alone, and the joint has actions of its own that it constrains | Well-formedness | If one component's actions alone decide the claim, place it in that component's model: the source keeps the joint "for a claim no single crate can deliver, not for any claim that merely mentions two". The source's joint composes the components and has its own actions; it records a claim that two components must jointly deliver with no composing scope as a reason to reopen its rule, not as a case, and this entry claims nothing for it |
| Each component exposes an observation, a fact readable at its boundary, that decides its part of the claim | Well-formedness | Name the smallest observation of each component that decides the claim. If the contract lacks it, adding it is enabling work on the component's contract. If no observation decides the claim without the component's steps, this route fails, and the claim either belongs to that component or needs the components checked together (see the contrast below) |
| No model imports another scope's steps; a step a claim must name is a declared citation to the claim that owns it | Well-formedness | Read each model for a copy of another scope's transitions or internal state. The source: "A model can always answer an obligation by importing enough machinery to state it, at which point its property has no content beyond the import". In its case a component's model imported the machinery of the component above it. Remove the copy and cite the owning claim instead |
| A citation carries the cited claim's narrowings, including the set of actions it was checked over | Preservation | For each citation, record what the cited model covered. In the source, a green over one scope's action set "says nothing about" an action set the citing scope admits and the cited one did not |
| Each observation the joint reads is established by the component's own model | Preservation | Name, for each observation, the claim in the component's model that establishes it. The source reads component models and the joint's model as complements (CR-A §6.3) |
| A model checker, and not a person, carries the work the placement adds | Quality | Record which checker runs each model. CR-A §6.3's case for decomposing models rests on "a model checker, not a person, carrying the work that decomposition adds"; the same section reports Lamport's view that decomposing a proof only adds work when people do it. The evidence is from bounded models of a design, and this entry claims nothing for hand proofs |
| The owner of each component accepts the observation as part of its contract, and someone decides where a contested claim is placed | Authority | Name who may add or change an observation, and who is told when a claim moves between models, since each move changes which scope must deliver the behaviour |

**Contraindications and alternatives.** If the claim depends on the order of
individual steps inside two components, no boundary observation decides it, and
the joint's model either imports the steps or states nothing; check the coupled
components together, which is the kind's unchanged baseline, merge them so that
one owner delivers the claim, or
[split the joint check along small, tight interfaces](entry-split-a-joint-check-along-small-tight-interfaces.md)
where a few shared events carry the interaction. If the question is which party
can observe and control a contract condition's evidence at run time, rather than
where a model of a claim sits,
[assign the condition to its authority](entry-assign-obligation-to-its-authority.md)
first. If the property must be carried down to the code and a refinement is
needed anyway or serves several properties,
[prove it on an abstract specification and refine down](entry-prove-on-the-abstract-specification-and-refine-down.md).

**Near miss.** In the invented warehouse service, the claim that a dispatch
label shows the delivery address the order held when it was dispatched names
orders and dispatch. It looks like a joint claim, and the joint's model would
state it easily. But orders freezes the address when it releases the order for
dispatch, so dispatch reads a value that nothing else changes, and dispatch
alone delivers the claim. The route's premise fails. Place the claim in
dispatch's model, citing orders' observation of the frozen address.

**Forces.** The joint's model is where the claims about the joint are found. In
the source's one campaign, the system-level model produced fifteen findings about
the joint that the component models did not. The price is observations added to
the components' contracts, citations that carry their narrowings, claims restated
once per scope, and claims that cannot be stated at the joint: one ordering clause
about a component's internal step could not be stated in the joint's model and was
recorded as that component's. The joint's model cost more per claim, 0.373 hours
against 0.289 for the component models, a modest difference on one tool family.
Its run cost did not visibly grow as transitions were added, but the log says the
cost law could not be measured at that size, and its claim that a model importing
the components' machinery would have been dearer was not measured. CR grades the
row "Commissioned, one subject", and CR-A "Weak (one subject) but first-party": the
subject is this repository, the record is its own, and CR's combiner reads the
joint-only findings as partly expected by construction.

## Application

1. The designer records the dependency order of the components and the joint,
   and lists the claims that mention more than one scope.
2. For each claim, the designer looks up the owner of each term and places the
   claim at the highest owner. A claim quantified over a term split across scopes
   is restated once per scope. A claim that one component delivers alone goes to
   that component's model.
3. For each claim placed at the joint, the designer names the smallest
   observation of each component that decides it. Where a contract lacks that
   observation, its owner adds it, or the claim is recorded as not stateable at
   the joint and returned to the component whose step it needs.
4. The joint's model is written, or rewritten, to read only those observations
   and the joint's own actions. Any step of a component that a claim must name
   becomes a citation to the claim that owns it, with that claim's narrowings.
   Any model that imported another scope's steps loses the copy.
5. Where a control is available, each claim is given one that makes it fail, and
   a claim no control can make fail is reread for imported machinery. A missing
   control is recorded, not fatal.
6. The record lists, per claim, its place, the observations it reads, its
   citations and its control, with the findings and cost of each model, and names
   what would end the arrangement: a joint claim that no observation decides, or a
   joint model that has to grow a component's steps.

**Transition (conditional field).** Claims and models that already exist are
moved one claim at a time. Each move takes the claim out of one model and puts it
in another, or rewrites it over observations, and deletes any imported copy of
another scope's steps it relied on. An observation added to a contract is new
surface, and consumers of the component see nothing else change. Every
intermediate state is supported: a claim not yet moved stays where it was, with
its old reading recorded, and a claim that no observation decides stops where it
is, and the record says so. No published promise of the components changes, so no
requirement field is triggered; a claim left unchecked is a preservation row, and
the field would be triggered only if an owner chose to drop the behaviour it
guarded.

**Verification benefit (conditional field).** The property is each claim about
the joint, and the boundary is each component's set of observations. The proxy for
joint extent is the state the joint's model holds: the observations and the
joint's own actions, and none of the components' steps. The claimed benefits are
that the joint's model finds the claims no component model can see, and that a
component's model stops carrying claims whose action is another scope's. Both
rest on one campaign on one subject; no source compares the joint's model with one
that imported the components' machinery. The composition obligations that remain
are each observation's establishment in its component's model, the citations and
their narrowings, the claims restated per scope, and the claims that no
observation decides.

## Result

**Contracts.** Each component's contract exposes the observations the joint
reads, and each component's model carries the claims it delivers alone. The
joint's model reads observations and the joint's own actions, and states each
claim no single component delivers. Every citation between models names the cited
claim and its narrowings.

**Preserved obligations.** Preserve the components' behaviour for every consumer,
and every claim that was checked before the move.

| Obligation | Disposition and discharger | Check |
|---|---|---|
| A claim one component delivers | Moved to that component's model | The component's model, with a control where available |
| A claim no single component delivers | Placed at the joint, read over observations | The joint's model, with a control where available |
| Each observation the joint reads is true of the component | Introduced, discharged by the component's model | The component's claim about the observation |
| A claim over every scope's actions | Restated once per scope, each over its own actions | Each scope's model; the record shows every scope has its restatement |
| A cited claim's narrowings | Retained, carried by the citation | The citation names what the cited model covered |
| A claim no observation decides | Retained where it was, recorded as not stateable at the joint | The previous model, kept |
| Components' behaviour for consumers | Retained; added observations are new surface only | The components' existing tests, before and after |

**Costs and failure modes.** A model that imports another scope's steps can state
a claim that says nothing beyond the import; in the source, such a property had no
control able to make it fail. A citation that drops its narrowings makes a
component's green look like evidence about actions it never saw. A claim placed by
the thing it names, not by whose action it is, asks a lower scope to deliver an
upper one's behaviour. A claim that changes truth value when restated in another
model's vocabulary was, in the source's words, "never checkable where it sat".
Added observations enlarge the contracts, and an ordering against a component's
internal step cannot be stated at observations.

## Check and recovery

Check **preservation** by confirming that every claim checked before the move is
checked after it, in exactly one model or once per scope, and by running the
components' existing tests before and after. These are proposed checks, not
results.

Check **improvement** by counting the joint's claims, its findings that no
component model produced, and each model's cost as the components change.
Falsifiers include a claim that no control can make fail and that turns out to
restate imported steps, a joint model that has to grow a component's steps to
state a claim, a citation whose narrowing does not cover the actions the citing
scope admits, and a claim moved to a component that cannot deliver it alone.

**Inverse/recovery.** Return a claim to the model it sat in, with any machinery it
imported, and drop the observation added for it if nothing else reads it. Each
claim moves separately, so recovery is claim by claim and safe at any point.

<a id="relations"></a>
## Relations

Targets without admitted entries are deliberately named, unlinked
alternatives.

| Type | Target | Condition and reason |
|---|---|---|
| `alternative-to` | Baseline: leave as is | The claims are few and already placed by whose action they are |
| `alternative-to` regroup | Check the coupled components together as one unit, and where they are separate units, merge them so that one owner delivers the claim (unlinked) | No observation decides the claim, or the components synchronise on nearly every step; checking them together is the kind's unchanged baseline (CR D10, whose register disposition is that it is not a move). If the scoped design has no separate components, record that structural fact rather than invent a pair |
| `alternative-to` | [Split a joint check along small, tight interfaces](entry-split-a-joint-check-along-small-tight-interfaces.md) | The claim depends on how the components' steps interleave, and a few shared events carry the interaction, so each component can be checked under an assumption about the others |
| `composes-with` | [Assign each contract condition to its authority](entry-assign-obligation-to-its-authority.md) | That entry decides which participant owns a condition by who can observe and control its evidence; this entry then places the model of the claim with that participant. Both rest on this repository's records and are not independent support for each other |
| `composes-with` | [State what a component assumes of its environment](entry-state-environment-assumptions.md) | The component models the joint relies on rest on stated assumptions about their surroundings, which that entry states; the narrowing a citation carries is this entry's, not that one's |
| `alternative-to` | [Prove on the abstract specification and refine down](entry-prove-on-the-abstract-specification-and-refine-down.md) | The property must be carried down to the code, and a refinement is needed anyway or serves several properties |
| `inverse-of` | Return each claim to the model it sat in, with the machinery it imported (unlinked) | The observation proves not to decide the claim, or the owner will not expose it |

## Evidence

**Origin.** Adapted from CR's D22 design choice, carried as the synthesis's row
EK10.18 under joint verification scope. The routing predicate, the control step,
preconditions, near miss, cases and field structure are our synthesis. They are
not quotations or claims that the source's authors endorsed this entry. No source
code, diagram or long passage is reproduced.

| Claim | Support and limits |
|---|---|
| An obligation belongs to the highest scope its text names, with the joint at the top of the dependency order; a scope above may name a lower scope's observation, "a fact readable at the boundary", and never its step; the joint is for "a claim no single crate can deliver"; a property over every scope's actions is "not one obligation but one per scope" | This repository's placement decision record (`docs/adr/obligations-follow-context-not-artifact.md`), read directly here and by CR-A §8.2 (R). One record of one project. Every model, runner and catalogue the record names has been deleted, and the record is kept for its rule |
| "A model can always answer an obligation by importing enough machinery to state it, at which point its property has no content beyond the import"; "*whose action is it*" is the right test; an obligation that "changes truth value under translation was never checkable where it sat" | The same record, from one measured case in which a component's model imported the machinery of the component above it and a property restated the model's own branch "with **no control able to kill it**". CR-A §8.2 reports that these two results have no direct counterpart in the literature it found. The record keeps falsifiability as evidence and not as the placement test, because an imported step can carry a control that fires, and it notes that "a control is not always available" |
| The system-level model produced fifteen material findings "about the joint rather than about either component"; component-local models cost 0.289 hours per obligation against 0.373 for the system-level model | This repository's modelling log (`docs/formalism-findings.md`, H8), read directly here, by CR-A §8.1 and by CR-B. Pre-registered, one subject, one team, one tool family. CR-A reads the cost half as "a modest difference in one family" with overlapping per-slice figures, and CR-B adds that "Different subjects, shared infrastructure and reused model machinery prevent a causal estimate of the benefit of splitting". CR §5.6 grades the result Commissioned, and its combiner reads the joint-only findings as partly expected by construction, since a component model cannot state a claim about the joint; its robust reading is that a campaign modelling only components "will not see the class of defect that motivated this redesign" |
| A model composed at observations "does not pay the transition-count law": after six reachable transitions were added, every command but one stayed within 2.5 times the log's JVM-plus-parse floor | The log's entry 041, read directly here and quoted by CR-A §8.1. The one command outside the band had its bound raised in the same edit, so the two causes are not separable. Entries 040 and 041 both say the cost law could not be measured at that size, and no percentage is carried out of the file. It is one file, with no model importing the machinery to compare against |
| Small models of the parts and one model of the joint that reads each part only through its interface observations are complements, with a model checker carrying the added work | CR-A §6.3, an inference from the log, from ClearSy's move from whole-system refinement models to "a collection of separate models" (Lecomte et al. 2017, R), and from designer decompositions of models (CR D23). CR §11 grades the complement Moderate and its H8 part Commissioned. CR-A §6.3 and CR §11 say that ClearSy's paper does not describe the argument linking its separate models to a system-level conclusion as tool-checked, so on their reading it is not a case of this entry; Lecomte et al. was not read here |
| The routing answer, the control step, the warehouse near miss and cases | New synthesis |
| This catalogue form improves selection or transfer | Hypothesis only; no application or comparative result for this entry |

**Not carried.** CR's D23 (decompose a design model and check each module against
coarsened abstractions of the others, EK10.19), D24 (scope each design model to a
stable interface in the implementation's language, EK10.20), D36 (abstract the
model's data representation, EK10.21) and D37 (reduce interleavings, or bound the
search, EK10.22) are not part of this entry. Each changes the model or the search
and takes the design as an input; the register records each as a disposition.

**Mining provenance.** Exact material used: the repository survey
`docs/research/compositional-reasoning.md`, §10.4 row D22, §5.6, §5.7 and §11; the
underlying `docs/research/compositional-reasoning-a.md`, §6.3, §6's agent lens,
§8.1, §8.2 and its D22 design-choice row; and
`docs/research/compositional-reasoning-b.md`'s account of the repository's design
models. The repository's own records, the placement decision record and the
modelling log's entries 040 to 042 and its H8 synthesis, were read directly, since
they are in this repository. Lecomte et al. was not read here. The repository
records stay out of this entry's examples, near miss and contraindications.

**Lifecycle/trial rationale.** Active after seed admission. Untested, because no
actual application of this entry has been recorded. Known uses of this exact
entry: none. The repository's campaign is source evidence only.

**Admission record.** Author: the commissioned seed session
`seed-model-scoping-k174`. Admitter: the same session, acting under the repository
owner's scope grant for the seed catalogue (`strategy-catalogue-k29`).
Independence: **self-admitted**. The author and the admitter are one session, so
admission supplies no independent support, and the evidence is the repository's
own. Rationale: the full entry was read against the entry form. The
`joint-verification` route answers `yes` because the claim depends on how several
components' states combine under the joint's actions, and the dispatch-label near
miss tests that premise. The contrast in the examples tests the observation
condition (well-formedness), a different fact. The Boundary effect separates the
checking of claims, so the typed regroup is present and unlinked. No `requirement`
field is declared: no promise of the components is dropped. The evidence register
holds the record.

**Revision record.** Substantive revision 1, the first admitted text. Consumers
identify this text by its enclosing VCS commit or export digest.

**Agent premise.** CR D22's agent-premise column reads "Unchanged". The campaign
behind the evidence was driven by agents, so the record is not an unaided-human
baseline (CR-B). CR-A's §6 agent lens takes Batson & Lamport's objection that "we
can't understand a system by studying its components in isolation" as applying to
an agent with a bounded context in the same way, and labels that "Documented for
proofs; a hypothesis for design models". Whether an agent places claims by whose
action they are, or reaches for the machinery a model can import, is untested. All
are hypotheses for the trials.

## Examples

**Invented positive case.** In the warehouse service, the claim that a cancelled
order never keeps a reservation leaves stock's model for the workflow's: the
cancellation is the workflow's action, and neither stock nor orders delivers the
claim alone. Stock's contract gains one observation, whether an order holds a
reservation. The joint's model reads that and orders' cancelled flag, with the
workflow's cancellation and release request, and imports neither component's
steps. A control that lets the release request be lost makes the claim fail.
Stock's model drops the imported cancellation steps and keeps its own claim that a
release request frees the reservation. The record names the end of the
arrangement: a joint claim that needs stock's per-item counters.

**Invented contrast.** In the same service, the claim that no reader ever sees an
item's stock count and an order's line quantity out of step is about the joint,
unlike the near miss. The observation condition fails instead (well-formedness):
the claim depends on the order of individual steps inside stock and inside
orders, and no fact at either boundary decides it. A joint model at observations
would have to import both components' steps, or state a claim with no content.
Check the two components together as one unit, or merge them so that one owner
writes both values.
