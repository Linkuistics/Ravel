---
id: allocate-compatible-subcontracts
substantive-revision: 2
title: Allocate compatible subcontracts before independent development (contract decomposition)
kind: redraw
entanglements: [joint-verification]
origin: adapted
lifecycle: active
trial: untested
admission: self-admitted
aliases: [contract decomposition, contract quotient]
conditional: [checkability, transition]
---

# Allocate compatible subcontracts before independent development

Contents: [Selection](#selection) · [Application](#application) ·
[Result](#result) · [Check and recovery](#check-and-recovery) ·
[Relations](#relations) · [Evidence](#evidence) · [Examples](#examples).

Adapted from Benveniste et al., *Contracts for System Design* (CSD), through
CC-47 and CC-48 of `docs/research/catalogue-coordination-a.md` in the Grove
repository. One mechanism allocates a system obligation to separately
implementable contracts. Quotient is a qualified way to derive a missing
contract within that mechanism, not a universally available operator.
The [guide](guide.md) owns selection and counter-move accounting. All cases,
qualification steps and cost comparisons below are authored synthesis and
untested; no application or integration-cost saving is reported.

The composition owner writes a system contract C, allocates subcontracts Ci
and establishes that their defined composition refines C and is compatible.
Each implementation owner then owes its own Ci. Correct integration follows
only within the chosen theory, actual wiring and discharged environment
assumptions. The contract check replaces the covered implementation-level
integration argument; it does not remove implementation conformance or any
uncovered resource, progress, fault or observable-outcome obligation.

## Selection

**Entanglement.** An invented sample-processing instrument promises that every
accepted sample produces one correctly associated result. Its ingest, analyser
and display teams develop against one system specification. The specification
does not allocate identity, handoff, result production and display duties to
contracts sufficient for independent implementation. An analyser replacement
therefore reopens reasoning about the ingest and display internals.

### Route: joint-verification

**Choose when:** A named system guarantee currently requires reasoning about
several parts together because no qualified allocation of sufficient local
contracts supports their independent implementation or replacement; the owner
can allocate that guarantee to consistent subcontracts in a contract theory
whose composition and refinement semantics cover the actual interaction;
their composition can be shown defined, compatible and refining the system
contract; each implementation and actual environment can be held to the
allocated obligations; all affected published outcomes are preserved; and
the complete allocation and upkeep address the named joint-reasoning burden
within required bounds. Check [all conditions](#conditions), including the
extra quotient condition when existing parts constrain derivation.

**Predicate origin:** adapted. **Evidence:** [Evidence](#evidence), mechanism
claim. CSD's independent implementation/refinement properties support the
mechanism. The actual-world qualification, publication preservation, missing
allocation and cost predicate are synthesis, not a claim of source efficacy.

**Routing answer:** either.
**Question revision:** 1.
**Routing rationale:** the question asks whether the named property depends
on interference between state owners. The allocation can cover such
interference in its chosen semantics, or a sequential pipeline whose system
result needs several parts without shared mutable state. Both need the same
allocation/refinement contract. Interference is neither required nor excluded;
unknown retrieves this entry without supplying qualification. The source
supports contract composition, not this catalogue routing rule.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

**Boundary effect:** the system obligation acquires explicit local owners
and a composition owner instead of relying on one joint implementation
argument. It separates responsibility even if existing files and teams stay
put. Name the actual baseline holders. If distinct current units jointly
discharge that responsibility, or their ownership is unknown, the current-unit
regroup is owed. If one current unit alone holds it, record that scoped fact;
combining newly proposed parts is recovery, not a current-unit regroup.

<a id="conditions"></a>
### Conditions and route scope

This entry has one route; both derivation forms owe every common condition.

**Signals:**

- `joint-verification`: replacing a part requires reopening other parts'
  internals because their contracts do not allocate the system guarantee.
- `joint-verification`: checking a system claim still needs several parts'
  internals because existing components constrain a missing part without a
  qualified local contract that completes the claim.

**Terms.** A consistent contract has at least one legal implementation;
a compatible contract has at least one legal environment, under the chosen
theory. Neither establishes actual implementation conformance.

| Precondition | Type | Evidence needed; enabling work if absent |
|---|---|---|
| The system contract faithfully states the named guarantee and its legal environments | Well-formedness | Record observations, sorts/alphabets, state, faults, timing and progress extent. The contract owner confirms correspondence with required behaviour. A property omitted by the representation remains owed; writing a convenient theorem does not qualify it |
| A concrete theory supplies the required implementation, environment, refinement and composition relations | Well-formedness | Name the theory and establish that its laws apply to these interfaces, wiring and effects. For each assumption, identify whether it constrains legal environments, conditions a guarantee, or both, as that theory defines; a guarantee condition alone assigns no environment duty. Composition must be defined, not merely a syntactic conjunction. Account for shared state and channels. Missing semantics return modelling or interface work |
| Every subcontract is consistent, and the composition is compatible and refines C | Preservation | The composition owner establishes consistency of each Ci, the composition/refinement result and legal-environment compatibility. An empty implementation set can make an implication vacuous; compatibility alone does not prove consistency. Failure returns a different allocation, not independent-development credit |
| The actual environment is legal for the composite and all actual parts conform to their subcontracts | Preservation | Assign and discharge actual environment, wiring, adapter, implementation and failure obligations. A possible legal environment is not evidence about the deployed one. Circular assumptions need the chosen theory's full justification; progress is not supplied by circular eventual-reply assumptions |
| Every published outcome remains supported at every exposed stage | Preservation | Compare accepted inputs, results, visibility, order, refusal, timing, progress, failure, recovery and resource bounds at system and already published part interfaces. Stronger local contracts cannot silently narrow them. Any changed published outcome returns separate requirement work with prior contract-owner authority, irrespective of consumer inventory; it is outside this preservation route |
| Shared resources and properties beyond the contract semantics have qualified owners and checks | Preservation | Name CPU/device/memory budgets, schedulability, fairness, external effects and unmodelled faults as applicable. Establish their coverage independently or include them under a theory that actually proves it. Contract compatibility grants no resource isolation or universal scheduling result |
| A quotient used for a missing part exists in this concrete theory and yields a usable compatible completion | Well-formedness | Record C, the existing-parts contract K and its grouping, and the theory's quotient law/existence premises. Derive Q = C/K; establish a consistent selected contract D refining Q, defined compatible D composed with K, actual K conformance and refinement to C. No quotient, an inconsistent residual or an inadequate K returns manual allocation or another move; it is not a vacuous completed derivation |
| Partition, checks, implementation impact and upkeep fit required bounds | Quality | Compare the unchanged joint-development/check baseline with contract synthesis, compatibility/refinement, local checks, resource checks, all tried allocations and recurring maintenance. Record limits before a probe under the guide. Unknown quality permits only that funded probe after every hard qualification; no proof-cost saving follows from fewer parts |
| Contract and implementation owners accept the allocation and its change policy | Authority | Name who owns C, each Ci, the environment and composition evidence, and who authorises exposure. A later local refinement must establish the applicable refinement premises. A changed interface, theory, wiring, environment or assumption invalidates dependent evidence and needs requalification |

**Contraindications and alternatives.** If a sound allocation cannot be found,
retain the joint check and nominate the local regroup below. If the parties
stay fixed and only one provider's written specification needs reconciliation
against its clients, [converge it from both sides](entry-converge-an-interface-from-both-sides.md)
under that entry's complete fixed-party predicate. If the problem instead is
costly interleavings with small, tight safety interfaces and qualified premise
checks, [split the joint check](entry-split-a-joint-check-along-small-tight-interfaces.md)
without changing the software obligation allocation. Neither alternative is
qualified by a contract's presence alone. A quotient unavailable in the chosen
theory leaves manual subcontract choice possible; no derivation shortcut is
claimed. An uncovered platform obligation stays joint until enabling work
establishes coverage.

**Near miss.** The sample instrument already has compatible sufficient
subcontracts and current composition evidence, but nobody has proved that its
new analyser meets its assigned contract. There is no missing allocation:
repeating decomposition would only recreate it. Discharge that implementation
obligation; contract theory does not excuse the missing proof.

**Forces.** Local implementation freedom is bought with a stronger explicit
allocation, consistency, composition evidence and change discipline.
Contract checking can itself explode, and partition choice remains the
designer's work. No universal automatic partition algorithm is supplied.
Do not freely reassociate a composition: the general theory gives only a
directed sub-associativity relation. Establish the direction needed for the
proposed hierarchy, or recheck it; associativity needs additional premises.
Shared resources and deployed environments may still dominate integration.

## Application

1. The contract owner states C and the named joint burden, records the
   baseline parties/obligation holders and complete observable outcomes, and
   funds comparison with the unchanged baseline and owed counter-moves.
2. The composition owner names the concrete semantics and coverage, chooses
   a small candidate allocation and records every part's local duty, legal
   environments, interfaces and grouping. For existing K, quotient derivation
   is optional only after its additional condition qualifies; otherwise choose
   the missing subcontract manually. A derived residual is not an implementation.
3. Establish consistency, defined composition, compatibility and refinement
   to C. Separately establish every resource, progress and external-effect
   obligation beyond that result. Reject an unqualified allocation before
   publishing it as an independent-development boundary.
4. Assign the contracts. Each owner implements or qualifies its part and
   establishes conformance. The composition owner establishes actual wiring
   and environment legality; the deployment owner qualifies exposed stages.
5. Assemble the covered system argument from these results. Retain every
   uncovered integration check. Compare complete costs and record the
   falsifier that would end the arrangement.
6. Reuse composition evidence only while its contracts, theory, environment
   and wiring remain valid. Prove local refinement/conformance for changes;
   a change outside its premises reopens the affected allocation and checks.

**Transition (conditional field).** Record old contracts, implementations,
state/consumer inventory and the holder of each live obligation. Check-only
drafting exposes nothing and leaves the baseline running. Implementation
delivery follows the guide's [counter-moves](guide.md#counter-moves): each mixed
stage needs defined composition,
compatibility/refinement, actual conformance, state/identity custody and all
published outcomes before exposure. A legacy part counts as K only with a
qualified contract and conformance; tests alone leave unproved scope explicit.
Keep baseline checks until replacement evidence covers their extent. A safe
stopping state keeps the old qualified path, or a separately qualified stage
with named recovery custody and preserved outcomes. If the baseline itself is
unsafe, or rollback would lose state/effects or change promised progress, do
not assume return is safe: establish a supported recovery/stopping state
before exposure. Missing evidence returns enabling work. Irreversible effects
need qualified compensation/forward recovery; the allocation grants neither.

## Result

**Contracts.** C remains the system obligation. Each implementation owner
owes Ci; the composition owner owes coverage, consistency, composition and
actual environment/wiring evidence. Every guarantee is conditional only on
the assumptions justified by the selected semantics and actual composition.
An optional quotient defines a residual specification, with no claim that
it exists in all contract theories or manufactures conforming code.

| Obligation | Disposition and discharger | Check |
|---|---|---|
| System guarantee C | Retained by system owner | Composite refinement plus actual conformance and environment discharge |
| Covered integration argument over implementations | Replaced conditionally by composition owner | Contract-level result under the applicable theory; no uncovered claim removed |
| Local implementation conformance | Retained/allocated to each part owner | Each actual implementation meets its assigned contract |
| Allocation, consistency and compatibility | Introduced at composition owner | Nonvacuous subcontracts, defined composition, legal environment and refinement |
| Existing K and optional residual | Retained/introduced at existing and missing-part owners | K conformance; quotient premises; D conformance and compatible completion |
| Shared resources, progress and outside effects | Retained with explicitly named owners | Coverage inventory and separate checks where the theorem does not cover them |
| Published outcomes, transition and recovery | Retained by contract/deployment owners | Outcome comparison and qualified stages/stopping states |
| Partition search and recurring change discipline | Introduced at design/composition owners | All tried partitions, total cost and evidence invalidation on premise changes |

**Costs and failure modes.** Unsatisfiable contracts, incompatible assumptions,
unproved legacy conformance, omitted failure paths or resource contention can
defeat the result. Stronger local obligations can inadvertently change a
published outcome. Theory-specific refinement can be mistaken for arbitrary
behavioural weakening or restructuring. Search, proof and maintenance can cost
more than the joint baseline. Component count alone measures none of these.

<a id="verification-benefit"></a>
## Check and recovery

**Verification benefit (conditional field).** The narrower claim is conditional:
within a justified contract theory, compatible subcontracts whose composition
refines C let conforming implementations establish the covered system contract
without another joint implementation proof of that same extent. Implementations,
legal environments, composition semantics, consistency and uncovered duties
remain assumptions/obligations, not savings. Bounded checks establish only their
declared bound. Tests may refute conformance but do not certify the universal
result. The composition result is reusable only while its premises stay valid.

Check **preservation** by tracing every required outcome to C and every Ci,
establishing the contract-level result, local conformance and actual
environment/resource coverage. Include failure/recovery and mixed stages.
A small matched-bound joint check can expose a modelling mismatch but cannot
replace universal premises with a passing test.

Check **improvement** against the joint baseline using the total allocation,
search, compatibility/refinement, local, resource and upkeep costs. Falsifiers
include a local change still requiring neighbour internals, a contract larger
than the coupled model, an actual illegal environment, an inconsistent subcontract,
an omitted published outcome, or total cost exceeding the required limit.
These are proposed observations, not executed application results.

**Inverse/recovery.** Withdraw the independent-development claim and restore
the joint argument for affected parts. Recombining proposed contracts is not
automatically sound under sub-associativity: check the new grouping. Any
implementation rollback separately qualifies state/effect custody and complete
outcomes under Transition; until then use the qualified stopping/recovery owner.

## Relations

| Type | Target | Condition and reason |
|---|---|---|
| `alternative-to` | Baseline: leave as is | Retain the qualified joint arrangement where allocation adds no affordable benefit |
| `alternative-to` regroup | Keep the actual current units under one contract and integration owner (unlinked) | Where distinct baseline units hold the system duty, nominate their regroup with sufficient ownership, interface, resource, outcome and transition contracts. Unknown holders retain this nomination. A single current owner has no current split to regroup; record that fact. This is not undoing newly allocated contracts |
| `alternative-to` | [Split a joint check only along small, tight interfaces](entry-split-a-joint-check-along-small-tight-interfaces.md) | Fixed parts, costly interleavings, small tight safety assumptions and actual premise discharge qualify that whole predicate; this entry instead allocates independent-development obligations |
| `alternative-to` | [Converge an interface specification against its provider and clients](entry-converge-an-interface-from-both-sides.md) | Fixed checkable provider/clients and an inconclusive one-sided specification qualify that whole predicate; no software allocation changes during its probe |
| `composes-with` | [Check the joint at component observations](entry-check-the-joint-at-component-observations.md) | After allocation, a separately qualified design-model claim may remain at a joint with actions of its own above dependency-ordered components. No component delivers it alone; each exposes a deciding boundary observation established by its model. Placement, no imported steps, citation narrowings, checker cost and observation authority still qualify that entry's whole predicate. Allocation proves no observation or joint-action claim; it removes only its covered integration argument |
| `inverse-of` | Recombine the proposed subcontracts and restore a joint argument (unlinked) | Composition or upkeep fails; check the grouping and independently qualify any software rollback |

## Evidence

**Origin.** Adapted from CSD's contract allocation and residual derivation.
Selection, routing, hard qualification, preservation, recovery, regroup,
checks, examples and cost conditions are authored synthesis. Quotient is a
derivation variant with the same resulting allocation, not a second admitted
software pattern. No source code, diagram or substantial text is reproduced.

| Claim | Support and limits |
|---|---|
| "Compatible contracts can be independently implemented" | CC-47's checked CSD quotation, confirmed in the author's monograph §4.4 Property 3 (printed p.167). Theory (T in the register), conditional on its definitions; consistency and actual conformance remain separate duties |
| Independent refinement; residual derivation; limits of regrouping | CSD, via CC-47/CC-48; scoped primary confirmation in §4.4 Properties 4–5 and §4.5 Axiom 3/Property 7. These formal laws qualify reuse/derivation, not practical cost or arbitrary reassociation |
| Quotient is not supplied by every theory; partition and shared-resource limits | CC-47/CC-48 Costs and Obligations; primary confirmation in §5.1's historical A/G limitation and §8.3.6 (printed pp.260–268): the authors' Modal Interface compatible quotient is not established as the meta-theory adjoint; their true quotient remains open there, with a modified approach noted. §2.2 (p.141) assigns architectural choice to the designer; §8.6 (p.276) lacks a guideline specifically for its Modal Interface subalphabet choice. No current universal impossibility follows. Scheduling and industrial claims remain register-mediated |
| This allocation reduces total integration time or proof cost | Unsupported hypothesis: CC-47 reports no public reduction data; second-hand industrial deployment claims do not establish this exact entry's known use or efficacy |
| Progress beyond a contract theory's covered scope remains a separate obligation | Hüttel et al., *Foundations of Session Types and Behavioural Contracts*, institutional author manuscript §§7.1/7.5, through catalogue-evolution CE-11. Selected saved manuscript sections re-read (survey of T results, not independently re-proved). Ordinary session typing can leave deadlocks across interleaved sessions; stronger systems need additional dependency/type premises. This corroborates the existing uncovered-progress precondition and obligation row only. No claim that all session systems lack progress, that session types instantiate CSD allocation/quotient, or that checking becomes cheaper follows |
| Full predicates, routing either, checks, lifecycle/recovery and illustrations | New synthesis; no deployed application, tool execution or proof of these authored cases |

**Mining provenance.** Used CC-47/CC-48, §4.1, §5.1's contract-checks row,
§5.3's CSD accounting, §6 and §8.1/§8.3 of the unchanged coordination register.
It reports full access to the named sections of the 2018 monograph and 2012
RR-8147, with other chapters partial. This session's primary read is limited
to the passages listed above in the
[author's 2018 copy](https://people.rennes.inria.fr/Albert.Benveniste/pub/ContractsMonograph2018.pdf).
The HAL report was access-denied and a mirror fetch timed out; neither was
re-read. The 2018 source has author copyright and no reuse licence in the
register; reuse is summary plus one short checked quotation. The source check
is correlated with the mining register and upgrades no efficacy claim.

The editorial CE-11 contribution uses `docs/research/catalogue-evolution-a.md`
§3.7 and §2's TYPE access record. The institutional manuscript's selected
§§3.2, 4.1, 5.1 and 7.1/7.5 were re-read from the mining pass's saved copy;
this was not a fresh authenticated retrieval or a re-proof. Its
[primary locator](https://pure.itu.dk/ws/portalfiles/portal/82370304/huttel.lanese.etal_fondations_session_types.pdf)
and access/rights limitations are recorded in
`docs/catalogue-evidence/evolution-readiness-and-protocol-k509.md` in the Grove
repository. No primary wording, code or figure is adapted.

**Lifecycle/trial rationale.** Active after full editorial admission;
untested because no actual application of revision 2 exists. Known uses of
this exact entry: none. Theory is not an application record.

**Admission record.** Revision-2 author and admitter: `coordination-contract-decomposition-k498`,
under the repository owner's commissioned `catalogue-coordination-k38`
maintenance scope. Independence: **self-admitted**. The whole entry was read
against the guide: its sole route accepts either factual answer, with unknown
retrieval distinct from fit; the near miss fails the absent-allocation premise;
the contrast fails consistency rather than that premise. Quotient has extra
qualification without a second route. Separating duties owes a local current-unit
regroup for split/unknown baseline holders. Checkability and transition are
declared. There is no requirement field: this move preserves complete published
outcomes and returns any proposed change to separate authority work. The durable
register records admission and the locator. The alias `contract quotient`
names only the qualified missing-part derivation variant. Revision 1/k386
and its k491 review remain historical records; this admission is self-admitted.

**Revision record.** Substantive revision 2 repairs assumption accounting,
signal scope and the observation-neighbour relation and repeats full admission.
Its enclosing VCS commit or catalogue export digest identifies the text;
revision 1/k386 carries no application exposure forward.

Editorial contribution by `evolution-readiness-and-protocol-k509`: CE-11
adds consistency evidence for the already stated uncovered-progress scope.
No mechanism, predicate, obligation, preservation, check, routing or example
changes. Revision 2, k498's admission and untested exposure remain current;
the durable k509 record maps the earlier and current locators. Protocol
specification, actual endpoint conformance and retained checking remain distinct.

**Agent premise.** §8.3 hypothesises that agents could enumerate and check
candidate decompositions more cheaply. Neither contract validity, completeness,
authority nor actual conformance changes with who proposes the split. This
entry claims no agent saving, automated partition method or theorem discovery.

## Examples

**Invented positive case.** The instrument owner allocates unique sample
identity/handoff to ingest, identity-preserving analysis to the analyser and
one result observation per accepted sample to display. A named model covers
all outcomes, including invalid input, failed analysis and recovery; contracts
include the progress premises instead of mutually assuming eventual replies.
The proposed record establishes consistent contracts, compatible composition
refining C, each actual implementation and the real environment. Device and
queue budgets retain separate owners/checks. The comparison prices all candidate
allocations and checks against joint reasoning before any benefit verdict.
If ingest/display already exist, deriving an analyser residual is permitted
only with the chosen theory's quotient law and qualified K; it still needs an
implementable selected D, actual analyser conformance and compatible completion.
These are proposed qualifications, not executed proofs or measurements.

**Invented contrast.** The same instrument's proposed analyser contract
requires both a result for every accepted sample and no result for any sample
the ingest actually accepts in a legal environment admitting such a sample.
This still needs an allocation, unlike the near miss. Consistency fails:
the analyser contract has no legal implementation.
A vacuous composition implication or derived residual does not rescue the
allocation. Revise it or keep the joint baseline; changing the accepted-sample
promise requires separate contract-owner authority and is no preservation win.
