---
id: state-environment-assumptions
substantive-revision: 1
title: State what an interacting component assumes of its environment, including legal input orders (assume–guarantee interfaces; interface automata)
kind: enabling
entanglements: [caller-obligation]
origin: adapted
lifecycle: active
trial: untested
admission: self-admitted
aliases: [assume-guarantee interface, expose a protocol]
conditional: [checkability, transition]
---

# State what a component assumes of its environment

Adapted from rows D7 and D34 of the combined compositional-reasoning survey
(CR: `docs/research/compositional-reasoning.md` in the Grove repository), which
the synthesis carries as rows EK5.10 and EK5.11. This entry merges them as one
mechanism. The cases below are invented. They are not executions or results.
Selection comes first: read the route for your tag, its preconditions and the
near miss before the application. The [guide](guide.md) owns the vocabulary,
questions and counter-move rules that this entry answers to.

## Selection

**Entanglement.** A component interacts with its environment over time: its
callers, a peer, or a channel. It behaves correctly only when that environment
follows rules that nobody has stated, such as which calls or messages may come
next, how many may be outstanding, or what may arrive before an
acknowledgement. The interface states only value types and what the component
guarantees. Each party in the environment learns the rules from the
implementation or from failures, and a guarantee stated without its assumption
cannot be met by any implementation, because no component behaves properly in
a sufficiently hostile environment.

### Route: caller-obligation

**Choose when:** A named component interacts with its environment over time;
its guarantee holds only if the environment follows an unstated rule about
what may occur and in what order; the parties in the environment reconstruct
that rule from the implementation, from failures or from each other; the rule
can be stated as a safety property over events or variables visible at the
interface; and every environment currently relied on already satisfies it.
Check [the preconditions](#conditions), especially the safety condition and the
visibility condition.

**Predicate origin:** adapted. **Evidence:** [Evidence](#evidence), mechanism
claim. The two-sided interface with safety assumptions is Abadi and Lamport's
via CR D7, and the protocol as legal input orders is de Alfaro and Henzinger's
via CR D34. The merge and the qualifications are our synthesis.

**Routing answer:** either.
**Question revision:** 1.
**Routing rationale:** the `caller-obligation` question asks whether callers
duplicate an execution or recovery protocol. When several callers each learn
and follow the same unstated order of calls, they duplicate an execution
protocol, which gives `yes`. Two peers that are each other's only environment
may rely on an unstated rule without any duplication, which can give `no`. The
move applies in both cases.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

**Boundary effect:** none. The environment already owes the rule, and the
component already relies on it. The move states the rule in the interface and
leaves each party's responsibilities where they were. Discharging the
assumption becomes a stated composition obligation; it was an unstated one.
The current-unit regroup counter-move is not owed by this entry.

<a id="conditions"></a>
### Conditions and route scope

Conditions below apply to the one route.

**Signals:**

- `caller-obligation`: each caller of a component follows the same order of
  calls, such as open, configure, then start, and nothing in the interface says
  that another order is wrong.
- `caller-obligation`: a failure is traced to an environment that sent
  something the component did not expect, and the fix is made in that one
  caller rather than stated for all of them.

| Precondition | Type | Evidence needed; enabling work if absent |
|---|---|---|
| The component interacts over time, so its assumption concerns a history of calls or messages, not one call's inputs | Well-formedness | Trace the interaction. If each call's needs can be established from the preceding result alone, state a precondition instead ([State each operation's precondition and postcondition](entry-state-pre-and-postconditions.md)) |
| Each assumption that a guarantee relies on circularly is a safety property: it says what must not happen, not what must eventually happen | Well-formedness | Classify each assumption. A liveness assumption, such as "the peer eventually replies", cannot be assumed circularly without further side conditions. State it as a separate composition obligation with its own argument |
| The assumption and the guarantee can be stated over events or variables visible at the interface | Well-formedness | If stating either needs a component's internal state, expose enough interface-visible state first, or keep the parts together and check them jointly (CR D10, unlinked) |
| Every environment currently relied on already satisfies the stated assumption | Preservation | Check each caller or peer against the assumption, by trace, monitor or review. An environment that does not narrows what the component promises: that is a requirement change ([Weaken an over-specified promise](entry-weaken-an-over-specified-promise.md)) |
| Composition checks each actual environment against the assumption, not only that some environment could satisfy it | Preservation | Name who discharges each assumption in each composition: the other party's guarantee, or a check of the actual environment |
| The environment's parties reconstruct the rule, or failures come from its violation | Quality | Count the parties that follow or rediscover the rule, or the failures traced to it. An unsupported prediction makes this a probe candidate |
| Publishing the assumption is authorised | Authority | A stated assumption tells consumers outside the change what they may no longer do. The component's owner decides it |

**Contraindications and alternatives.** If the parts are tightly coupled, the
assumptions that separate them will be loose, and a check against loose
assumptions can cost more than a joint check. Keep them together and check
them jointly (CR D10, unlinked). If the interaction is interference over shared
state rather than an exchange of calls or messages, use
[rely and guarantee conditions](entry-give-each-thread-a-rely-and-a-guarantee.md)
(CR D8). If each call stands alone, a precondition is
enough ([State each operation's precondition and postcondition](entry-state-pre-and-postconditions.md)).
The theory's own authors report having applied it mainly to toy examples, and
say that for most practical applications decomposition suffices. Budget for
that, and do not expect the stated assumptions to make a joint check
unnecessary.

**Near miss.** Two services each send their next request only after the
other's reply. Each one's documented rule, "the peer will reply", looks like an
environment assumption to state, with each service guaranteeing a reply under
it. But "will reply" is a liveness property. Assumed circularly, it lets each
service's check conclude that it will send, while the pair, each waiting for
the other, does nothing. The distinguishing fact is liveness, which fails the
safety (well-formedness) condition. State the safety part, such as "never two
requests outstanding", and argue progress separately.

**Forces.** A stated assumption lets each side be checked alone and makes its
discharge a named composition obligation. An assumption can be too weak to
prove the guarantee or too strong for real environments, and choosing it is the
hard part. Complete composition rules need auxiliary assertions, which belong
on the interface. An interface can say which inputs may occur, but not which
must occur. Compatibility shows only that some environment could make two
components work together. (CR D7, D34)

## Application

1. The designer traces the interaction and writes down each rule that the
   component relies on and that the environment follows today: legal orders,
   outstanding-request bounds, and what may arrive when.
2. The designer classifies each rule as safety or liveness. Safety rules become
   the stated assumption. Liveness rules become separate composition
   obligations.
3. The designer states the component's guarantee under that assumption, over
   the same interface-visible events or variables.
4. The designer checks each current environment against the assumption. An
   environment that violates it stops the move for that rule and returns a
   requirement question.
5. For each composition, the designer names who discharges each assumption:
   the other party's guarantee, or a check or monitor of the actual
   environment.
6. The component is checked against its guarantee under the assumption alone,
   and the discharge is checked at composition.

**Transition (conditional field).** Consumers outside the change already
interact with the component. Publish the assumption without changing
behaviour, and add a monitor that reports violations before anything rejects
them. The documented assumption and the reporting monitor are supported
stopping states. The component's owner enforces the assumption only once the
reports show that no consumer violates it. A consumer that does violate it
turns this branch into a requirement change, which the owner decides.

**Verification benefit (conditional field).** The property is the component's
guarantee under its stated assumption. The boundary is the component's
interface. The component can be checked in isolation against the assumption,
and a change inside it re-checks only it. The composition obligations that
remain are to discharge each assumption against the other party's guarantee or
the actual environment, to argue liveness and progress separately, and to state
any auxiliary assertions on the interface. Checks against loose assumptions
have cost more than monolithic checks in automated studies, so the joint extent
left by the stated assumptions is the measure, not the number of interfaces.

## Result

**Contracts.** The component states what it assumes of its environment and
what it guarantees when the environment meets that assumption, over the same
interface-visible events or variables. The environment's parties know which
orders are legal. Each composition names who discharges each assumption.
Liveness is argued separately.

**Preserved obligations.** Preserve the component's behaviour in every
environment currently relied on, and every guarantee that a consumer relies
on.

| Obligation | Disposition and discharger | Check |
|---|---|---|
| Follow the legal order of calls or messages | Unchanged in each party of the environment, and now stated | A monitor or trace check against the stated assumption |
| Deliver the guarantee when the environment meets the assumption | Unchanged in the component, and now stated | The component's check against its guarantee under the assumption |
| Discharge each assumption in a composition | Unchanged, and now a named composition obligation of the other party's guarantee or of the actual environment | A composition check that each assumption follows from the named discharger |
| Ensure progress: that required inputs and replies eventually occur | Unchanged, as a separate argument | A named liveness argument or test |
| Rediscover the rule from the implementation or from failures | Removed from each party that now reads the stated assumption: no party still owes it | The count of parties that follow the rule without a stated source |

**Costs and failure modes.** Writing assumptions and auxiliary assertions costs
effort, and a guessed assumption may be too weak or too strong. A liveness rule
stated as a circular assumption makes the reasoning unsound. A compatibility
result is weaker than a check of the actual deployment. Loose assumptions make
separate checks more expensive than a joint one.

## Check and recovery

Check **preservation** by running every current environment against the stated
assumption with a reporting monitor, and the component's existing behaviour
tests, before and after publication. These are proposed checks, not results.

Check **improvement** by counting the parties that follow the rule without a
stated source, which should fall, and by checking the component alone against
its guarantee under the assumption. Falsifiers are a current environment that
the monitor reports as violating the assumption, a guarantee that fails under
the assumption, a circular assumption that turns out to be a liveness property,
and a composition whose discharge needs one component's internal state.

**Inverse/recovery.** Before enforcement, withdrawing the stated assumption
changes no behaviour. After enforcement, weakening the assumption only widens
what the environment may do and is safe when the guarantee still holds.
Strengthening it is a requirement change.

## Relations

Targets without admitted entries are deliberately named, unlinked
alternatives.

| Type | Target | Condition and reason |
|---|---|---|
| `alternative-to` | Baseline: leave as is | The interaction is already enforced by construction, so no party can take an illegal order |
| `alternative-to` | [State each operation's precondition and postcondition](entry-state-pre-and-postconditions.md) | Each call's needs can be established from the preceding result, with no interaction over time |
| `alternative-to` | Keep tightly coupled parts together and check them jointly (CR D10; unlinked) | The assumptions that separate the parts would be loose |
| `alternative-to` | [Give each thread a rely and a guarantee](entry-give-each-thread-a-rely-and-a-guarantee.md) | The interaction is interference over shared state |
| `alternative-to` | [Weaken an over-specified promise](entry-weaken-an-over-specified-promise.md) | Some current environment violates the rule, so stating it would narrow the promise |
| `inverse-of` | Withdraw the stated assumption (unlinked) | The assumption proves wrong before enforcement; a contract change after publication |

## Evidence

**Origin.** Adapted from CR's D7 and D34 design choices, merged here as one
mechanism. The routing predicate, preconditions, near miss, cases and field
structure are our synthesis. They are not quotations or claims that the cited
authors endorsed this entry. No source code, diagram or long passage is
reproduced.

| Claim | Support and limits |
|---|---|
| An interacting component's interface states its environment assumption beside its guarantee; a guarantee alone would be "difficult or impossible to implement" | CR D7; CR-A §1.1 quotes Abadi & Lamport 1995 (T). Protocols "cannot be specified simply in terms of a precondition" (Abadi & Lamport 1993, T, via CR-A §1.1) |
| Circular assume–guarantee reasoning is sound when the assumptions are safety properties; liveness needs further side conditions | CR D7; CR-A §1.6 and §2.1 on Abadi & Lamport 1993, 1995 and McMillan 1999 (T), including the two components that each wait for the other |
| Complete rules need auxiliary assertions, which can be stated on the interface; circular rules cannot be both sound and complete | CR D7; CR-A §2.1 on Namjoshi & Trefler 2010 and Maier 2003 (T) |
| Interface automata state legal input orders; components are compatible if some environment makes them work together; an interface says which inputs may occur but not which must | CR D34; CR-A §1.6 and §2.3 and CR-B's design-choice row on de Alfaro & Henzinger 2001 (T). CR labels it correlated: one theorem, cited by both underlying surveys |
| The theory's authors applied it mainly to toy examples | CR D7; CR-A §2.1 quotes Abadi & Lamport 1995 and Kurshan via Lamport (T, R) |
| Loose assumptions can make separate checks cost more than a monolithic check | CR D9 and its §5.3 evidence, cited here only as a limit; the move D9 itself is [split a joint check along small, tight interfaces](entry-split-a-joint-check-along-small-tight-interfaces.md) |
| The component owes what it guarantees, and not what it assumes (the Contracts, and Application steps 1 and 3) | Benveniste et al.'s contract theory (CSD; A for its method), read by the catalogue-coordination register (CC-49): "Some requirements are under the responsibility of the system under development ... Other requirements are not under the responsibility of the system". The record does not say which of CSD's two texts, the 2018 monograph or INRIA report RR-8147, holds the sentence. Consistent with those fields, and no more: the sentence says nothing of interaction over time or of legal orders, and a requirement that is not the system's responsibility is not thereby the environment's. The register proposed the split as an Application step; steps 1 and 3 already write down the rules the component relies on and the guarantee |
| **Recorded, not adopted:** a progress assumption inside a two-sided specification | The property-pattern survey data of Dwyer et al. (PSP; M), CC-49: "Acquired locks are released assuming that callbacks return", one of three such records in the survey data. By our reading, "return" is a progress assumption with a progress guarantee under it. This entry keeps liveness out of the stated assumption and argues it separately (Application step 2 and the Contracts), whether or not it is relied on circularly; the safety precondition covers only the circular case. The record does not say where the specifications came from or how they were used, so it gives no case against that rule. The register finds that no PSP pattern places an obligation on a party (its §6) |
| **Recorded, not adopted:** strong and weak assumptions | CSD (T), CC-49: "legal environments are constrained by strong assumptions only, whereas the conjunction of strong and weak assumptions is required to guarantee G". Each assumption this entry states both limits the environment and conditions the guarantee, and its Boundary effect says that the environment already owes it. A weak assumption conditions the guarantee, makes no environment illegal, and is owed by no party, so the split would narrow the Boundary effect and the first obligation row. It would also change Application step 4 and the preservation precondition, which now stop the move for a rule that a current environment breaks and send it to [weaken an over-specified promise](entry-weaken-an-over-specified-promise.md); a weak assumption would be stated in the contract with that environment still legal. The Transition already makes a documented, unenforced assumption a supported stopping state. These are changes to fields, and the record names an industrial case without saying which of the four rules it supports. By our reading, the split bears on the compatibility of the register's CC-47, which the record states without saying which assumptions constrain an environment |
| **Recorded, not adopted:** combining several viewpoints' contracts for one component | CSD, CC-49: "assumptions must not be conjuncted". This entry states one contract, its assumptions and its guarantee, for a component, and has no step that combines several contracts for it. The record's reading, that viewpoints conjoin guarantees and keep assumptions separate, is the register's; it quotes only the clause above. The register maps viewpoints to CC-49 alone |
| **Recorded, not adopted:** a platform's assumptions, stated as vertical contracts | CSD (A), CC-49: "When design is being performed at a considered layer, implicit assumptions regarding other layers (e.g., computing resources) are typically invoked by the designer without having these explicated". The sentence's one example, computing resources, is not among the parties that the Entanglement names (callers, a peer or a channel). The register proposed it as a precondition, reading a platform assumption as an environment assumption. That would widen the environment to a platform's resources, which need not be a safety property over interface-visible events, as the safety and visibility preconditions require. CSD states such assumptions as a contract of their own kind, which this entry does not have. No route in the catalogue states a platform's assumptions |
| **Recorded, supports no field:** how much of a requirement set the style can express | CSD (R, second-hand), CC-49: "70-80% of the requirements can be expressed using the style we have developed here". This entry claims no share, and the figure is about CSD's own style. It does not qualify the Contraindications' report of toy examples, which concerns Abadi and Lamport's theory and the checks it enables, not how many requirements can be written down |
| D7 and D34 are one mechanism, and differ from D33 | Our synthesis, following CR-A §1.1 and §1.6, which list them as items of one account of what an interface must carry |
| The routing answer, the boundary effect, the preconditions' form and the near miss's framing | New synthesis |
| This catalogue form improves selection or transfer | Hypothesis only; no application or comparative result for this entry |

**Mining provenance.** Exact material used: the repository survey
`docs/research/compositional-reasoning.md`, §10.2 rows D7, D34, D9 and D10.
Also used: the underlying `docs/research/compositional-reasoning-a.md` §1.1,
§1.6, §2.1 and §2.3, and `docs/research/compositional-reasoning-b.md` on
interface automata. Access here is survey-mediated, with no fresh read of the
primaries. No primary text is quoted beyond the surveys' short quotations.

The catalogue-coordination merge used `docs/research/catalogue-coordination-a.md`
CC-49 and §1 (access and licences). The register read CSD's method chapters
and meta-theory in full and chapters 6, 8 and 9 in part, and PSP's site and
survey data in full; both PSP papers were blocked. The record grades CSD's
theory T and its methodological claims A without assigning its sentences; the
letters on the rows above are our assignment. The register holds none of the quotations that the rows
above credit to CR, so those rows stay the survey's. The quotations credited
to it are its own, checked against its saved source texts. CSD and PSP are
summarise-only, and nothing here adapts their wording. The register's names
for CSD's rely–guarantee mapping and stochastic budgets carry no sentence and
support no field. The evidence register's disposition for CC-49 lists the
rest.

**Kind.** CR's source classification of both rows is re-conception. This entry
classifies the actual transformation as `enabling`: it records a rule that
already binds the parties, so that separate checking and later moves can rely
on it (catalogue spec, Move kinds). Exposing interface-visible state for
auxiliary assertions may itself be a re-conception, and it is returned as
enabling work.

**Lifecycle/trial rationale.** Active after seed admission. Untested, because
no actual application of this entry has been recorded. Known uses of this
exact entry: none. The source-reported cases remain source evidence only. The
cases CR reports are, by their authors' account, mostly toy examples; CSD's
industrial claims are second-hand and attach to no field here.

**Admission record.** Author: the commissioned seed session
`seed-protocol-contracts-k138`. Admitter: the same session, acting under the
repository owner's scope grant for the seed catalogue (`strategy-catalogue-k29`).
Independence: **self-admitted**. The author and the admitter are one session, so
admission supplies no independent support. Rationale: the full entry was read
against the entry form. `caller-obligation` answers `either`, because the
predicate admits callers who each follow one unstated order and peers that rely
on a rule without duplication. The mutual-wait near miss tests the safety
(well-formedness) condition. That is a different fact from the contrast, which
tests whether any party reconstructs the rule (quality). The evidence register
holds the record.

**Revision record.** Substantive revision 1, the first admitted text. Consumers
identify this text by its enclosing VCS commit or export digest. An editorial change
by `seed-interface-specification-styles-k172` linked the now-admitted
give-each-thread-a-rely-and-a-guarantee entry (CR D8) in the contraindication and in
Relations, and linked the now-admitted D9 entry in the evidence row that had said the
move belongs to another kind's seed; no claim changed. An editorial change by
`coordination-environment-assumptions-k369` merged the catalogue-coordination
register's CC-49 as evidence: CSD's split of requirements by responsibility,
which steps 1 and 3 already make, is consistent with the Contracts and those
steps and no more. PSP's callback record (a progress assumption inside a
two-sided specification), strong and weak assumptions, the combination of
viewpoints' contracts and vertical contracts are recorded as not adopted, and
a practitioners' figure supports no field. No alias, signal, precondition,
step, route or relation was added. No claim changed.

**Agent premise.** The human-era premise is that stating assumptions is expert
work, and that the proof search it enables is too costly for most systems. CR
records that agents may propose assumptions cheaply, and that a wrong
interface guess in an assume–guarantee proof leads to a failed proof rather
than a wrong one. It also records that protocol synthesis might become cheaper
while existence remains weaker than correct deployment. Whether agents choose
assumptions tight enough to make the separate checks cheaper is untested. All
are hypotheses for the trials.

## Examples

**Invented positive case.** A telemetry uploader accepts batches from three
sensor front ends. It works only if each front end sends a batch, waits for the
acknowledgement, and never has two batches outstanding. Each front end's
author learned that rule by reading the uploader, and a fourth front end
recently lost data by sending early. State the uploader's assumption, "at most
one unacknowledged batch per front end", a safety property over the send and
acknowledge events. State its guarantee under that assumption: "each
acknowledged batch is stored once". A monitor finds that all three current
front ends satisfy the assumption, so it is published. Progress, that each
batch is eventually acknowledged, is argued separately from the uploader's
retry timer.

**Invented contrast.** A file-writing library hands out a handle whose type
permits only open, then any number of writes, then close. No caller can take
another order, and no caller reconstructs the rule. Stating it again as an
environment assumption adds a second statement and removes no party's work.
This tests the quality condition rather than the near miss's safety. Leave it
as it is.
