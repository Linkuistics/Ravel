---
id: orchestrate-the-flow
substantive-revision: 1
title: Orchestrate the flow instead of choreographing it
kind: re-conception
entanglements: [implicit-composition]
origin: adapted
lifecycle: active
trial: untested
admission: self-admitted
aliases: [explicit orchestration, orchestration instead of choreography, process manager, workflow coordinator]
conditional: [transition]
---

# Orchestrate the flow instead of choreographing it

Adapted from row C55 of the combined decomposition-moves survey (DM:
`docs/research/decomposition-moves.md` in the Grove repository), with the
event-flow findings of the design-representations survey (DR:
`docs/research/design-representations-a.md`). The synthesis carries it as row
EK7.2. The cases below are invented; they are neither executions nor results.
Selection comes first: read the route, its preconditions and the near miss
before the application. The [guide](guide.md) owns the vocabulary, questions
and counter-move rules this entry answers to.

A business flow runs across several parts, each reacting to another's events
and emitting its own (choreography). No part holds the flow: "it can be hard
to see such a flow as it's not explicit in any program text. Often the only
way to figure out this flow is from monitoring a live system" (DR §2.2, citing
Fowler 2017). The move puts one coordinator in charge of the flow: it keeps
each flow instance's progress and sends commands to the participants, which no
longer need to know what comes next, and the flow is visible in one place (DM
C55).

DM's support is advice, and the advice is a vendor's: "no one ever has a clear
overview" with peer-to-peer event chains (DM-A §4.4, citing Rücker & Schimak
2017, from a vendor of orchestration software). DR adds one first-hand reason
for the move: Netflix left peer-to-peer choreography because process flows
were "embedded" in several applications, with "tight coupling and assumptions
around input/output, SLAs etc" and "Almost no way to systematically answer
"How much are we done with process X"?" (DR §2.2, citing the Netflix Conductor
documentation). That is the builders' account of their own orchestrator. The
documented counter-case also involves an orchestrator: a monitoring pipeline
built on a workflow service hit "a hard scaling limit at around 5% of the
expected load" and was regrouped into one process (DM-A §2.4, citing Kolny
2023). The survey found no accessible first-hand post-mortem of choreography.

## Selection

**Entanglement.** An invented library-lending system runs a reservation flow
across a catalogue, a member-account and a notification service. Each reacts
to the previous one's event. When a reservation stalls, no service knows where
it stopped, and adding a step for fines means changing which events two
services listen to.

### Route: implicit-composition

**Choose when:** A flow of several steps across parts is required, and its
progress is shared mutable state that no participant owns; the flow's order,
branching or failure handling is spread across event handlers, so it is
stated nowhere; and one coordinator can hold each flow instance's state and
command the participants within the flow's throughput, latency and
availability bounds. Check [the preconditions](#conditions), especially the
coordinator-bound condition.

**Predicate origin:** adapted. **Evidence:** [Evidence](#evidence), mechanism
claim. The move and its cost are DM C55 (Rücker & Schimak 2017; Fowler 2017,
via DM-A row 49 and §4.4). The motivating failure is DR §2.2 (Fowler 2017;
Netflix Conductor documentation). The coordinator-bound condition is from the
documented counter-case (DM-A §2.4, citing Kolny 2023).

**Routing answer:** yes.
**Question revision:** 2.
**Routing rationale:** the `implicit-composition` question asks whether the
required composition needs a shared mutable state owner. The move applies when
it does: each flow instance's progress is that state, and the coordinator owns
it. Where the missing piece is a stateless precedence among parts, the `no`
stream's ordered-composition entries apply and a coordinator holds state the
composition does not need.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

**Boundary effect:** separates the flow's sequencing from the participants.
Before, each participant knew which event starts its step and what to emit
next; afterwards, the coordinator holds the sequence and the participants
carry out commands. A responsibility under several owners' shared knowledge
moves to one new owner, and the participants lose it, so the current-unit
regroup alternative is owed: where the steps can run together, run the flow's
steps in one unit, as the counter-case did.

<a id="conditions"></a>
### Conditions and route scope

**Signals:**

- `implicit-composition`: nobody can say how far a given flow instance has
  progressed without reading logs from several parts.
- `implicit-composition`: adding or reordering a step changes which events
  several participants subscribe to.
- `implicit-composition`: the only description of a business flow is observed
  behaviour in a running system.

| Precondition | Type | Evidence needed; enabling work if absent |
|---|---|---|
| The flow is a required, multi-step process with a stated order and failure handling | Well-formedness | Write the flow: its steps, branches and what happens when a step fails. A set of independent reactions with no required order is not a flow to orchestrate |
| Each participant can accept a command for its step and report the outcome | Well-formedness | Name each step's command and result. A participant that can only react to events needs an adapter first |
| The coordinator's throughput and latency fit the flow's bounds | Quality | Measure or estimate the coordinator's cost per step at the expected load; an orchestrated pipeline hit a scaling limit at about 5% of expected load (DM-A §2.4, citing Kolny 2023) |
| The coordinator's unavailability is acceptable to the flow's bounds | Quality | Name what waits while the coordinator is down and for how long; it is "a new central component" (DM C55) |
| Each flow's observable outcomes are preserved | Preservation | Replay flows, including failing and abandoned ones, before and after |

**Contraindications and alternatives.** If the steps can run in one unit
within its bounds, run them there (the regroup in Relations); the counter-case
is this regroup. If the parties do not form a multi-step flow but only hand
work on, [insert an intermediary](entry-insert-an-intermediary.md) and state
its contract. If the flow's steps must commit together, [keep the
coordination](entry-keep-the-coordination.md); if they commit apart and failed
flows are undone, [run local transactions with
compensations](entry-run-local-transactions-with-compensations.md), whose
coordinator this move can supply. If the coordinator's cost or availability
breaks a bound, the move fails and choreography stays.

**Near miss.** An invented photo-sharing service emits an "uploaded" event, and
thumbnailing, virus scanning and search indexing each react to it. A designer
proposes a coordinator. It looks like the entanglement: several parts react to
events and no one place lists them. But the reactions are independent: none
waits for another, no order is required, and no instance has progress to
track. The distinguishing fact is the flow condition: there is no multi-step
flow, so an intermediary with a stated subscriber list is enough.

**Forces.** One coordinator makes the flow visible, answerable (how far
each instance has got) and changeable in one place (DM C55; DR §2.2). The costs are
a new central component, its throughput and its availability (DM C55; DM-A
§2.4). The evidence for the move is advice, a vendor's, and one first-hand
report from builders of an orchestrator; no choreography post-mortem was
found (DM-A §4.5).

## Application

1. Write the flow: its steps, the order, the branches and each step's failure
   handling.
2. Give each participant a command for its step and a result it reports.
3. Put the coordinator in place for new flow instances, holding each
   instance's progress and sending the commands.
4. Remove each participant's subscription to the previous step's event once no
   running flow depends on it.
5. Expose each instance's progress, and record the flow's definition as its
   one description.
6. Measure the coordinator at the expected load and against the flow's bounds.

**Transition (conditional field).** Flows already in progress under
choreography finish under it: run both paths, route only new instances to the
coordinator, and remove the old subscriptions when the last choreographed
instance completes or is abandoned. Participants that serve other flows keep
their events for those flows.

## Result

**Contracts.** The coordinator owns each flow instance's progress, the order
of steps and the failure handling. Each participant carries out a command and
reports its result, and knows nothing of the other steps.

**Preserved obligations.** Preserve each flow's observable outcomes, including
failed and abandoned flows.

| Obligation | Disposition and discharger | Check |
|---|---|---|
| Know which step comes next | Moved from the participants' subscriptions to the coordinator | No participant subscribes to another step's event for this flow |
| Track each flow instance's progress | Introduced; the coordinator discharges it | Every instance's current step is queryable |
| Handle a failed step | Moved from the participants' handlers to the coordinator's flow definition | Failures replayed at each step |
| Keep the flow running | Moved to the coordinator's availability as well as the participants' | What waits while the coordinator is down, measured against the bound |

**Costs and failure modes.** A new central component; its per-step cost at
load; flows that wait while it is down. The move fails where the coordinator
cannot meet the flow's throughput or latency, and where no required flow
exists to orchestrate.

## Check and recovery

Check **preservation** by replaying flows, including failed and abandoned
ones, before and after. These are proposed checks, not results.

Check **improvement** with one recorded change: add a step to the flow. Does
it need only a change to the flow's definition and a new participant command?
Falsifiers include a participant still listening for another step's event, an
instance whose progress cannot be queried, and a coordinator that misses a
bound at load.

**Inverse/recovery.** Restore the participants' subscriptions and route new
instances back to choreography; let orchestrated instances finish first.

## Relations

Targets without admitted entries are deliberately named, unlinked alternatives.

| Type | Target | Condition and reason |
|---|---|---|
| `alternative-to` regroup | [Consolidate deployment, keep the logical boundary](entry-consolidate-deployment-keep-the-logical-boundary.md) | The steps fit one unit's bounds and deployment; the documented counter-case regrouped an orchestrated pipeline into one process. The target's isolation, trust and scaling record also applies |
| `alternative-to` | [Insert an intermediary](entry-insert-an-intermediary.md) | The parties only hand work on; there is no multi-step flow whose progress needs an owner |
| `composes-with` | [Run local transactions with compensations](entry-run-local-transactions-with-compensations.md) | A failed flow must be undone step by step; the coordinator runs the compensations |
| `inverse-of` | Return the flow to choreography (unlinked) | The coordinator's cost or availability broke a bound |
| `alternative-to` | Baseline: leave as is | The reactions are independent, or the flow is stable and its progress is never queried |

## Evidence

**Origin.** Adapted from the combined research's C55 transformation, with the
design-representations survey's findings on event flows. The routing
predicate, preconditions, near miss, cases and field structure are our
synthesis. They are not quotations or claims that the cited authors endorsed
this entry. No source code, diagram or long passage is reproduced.

| Claim | Support and limits |
|---|---|
| A dedicated coordinator sends commands; the flow is visible in one place; a new central component | DM C55; DM-A row 49: Rücker & Schimak 2017 (A; from a vendor of orchestration software); Fowler 2017 (A). DM records the advice as a vendor's only |
| A choreographed flow is not explicit in any program text | DR §2.2 and DM-A §4.4: Fowler 2017 (A) |
| Netflix left choreography for embedded flows, tight coupling and no answer to "how much are we done" | DR §2.2: Netflix Conductor documentation (R), the builders' account of their own orchestrator |
| An orchestrated pipeline hit a scaling limit at about 5% of expected load and was regrouped into one process | DM-A §2.4: Kolny 2023 (R; archived copy). One first-hand report |
| No accessible first-hand post-mortem of event choreography | DM-A §4.5 and its coverage map |
| Sequencing kept in one unit is easy to find and to change | Parnas: "The sequence in which certain items will be processed should (as far as practical) be hidden within a single module." (1972, decomposition 5; full). Wirfs-Brock's case for centralised control: "Control is easy to locate. Changing the order of task steps is much simpler if all control is concentrated into a single object." (2006 notes; 1994 article; full). Via the catalogue-forces register, CF-21 and CF-22 (A). Supports the Forces' claim that the flow is changeable in one place, and the obligation row that moves knowing which step comes next to the coordinator. Neither source concerns a flow whose instances have progress to track: Parnas's module hides a processing sequence at design time, and Wirfs-Brock's controller is an object in one program. So neither supports the route's progress-state clause, and neither tells this entry from the `no` stream's stateless ordered composition |
| A coordinator decides what is done and handles exceptions, and leaves how to the participants | Wirfs-Brock's delegated control: "Decisions made by controllers will be limited to deciding what should be done and handling exceptions.", and "objects with control responsibilities tend to be coordinators rather than controllers controlling every action." (2006 notes; 1994 article; full). Via the catalogue-forces register, CF-22 (A). Supports the Contracts: the coordinator owns the order and the failure handling, and each participant carries out a command for its step. **Recorded, not adopted:** her symptoms of centralised control, "Controllers becoming dependent on information holders' contents" and "Changes rippling among controller and controlled objects", as a contraindication whose alternative is to delegate decisions to the participants. That alternative is this entry's own contract, so the symptoms mark a misapplication of the move, not a case another entry answers. Adding them as a falsifier would be a material change resting on one comparison of two designs of one system ("How Designs Differ", R: "the design metrics indicate that the data-driven design was more complex, and had more dependencies between objects.") |
| Redesigning an operation's collaboration and repartitioning are alternatives | Richardson: "Sometimes, you can reduce the strength of those forces by redesigning the operation. Alternatively, you might need to repartition the subdomains." (overview post; QCon SF 2022 transcript; full). Via the catalogue-forces register, CF-22 (A). Supports the regroup row in Relations as an alternative to changing how the flow's parts collaborate. The source does not name orchestration as the redesign, so it does not support choosing this move over another collaboration |
| A required flow of several steps with stated failure handling (the first precondition, and the route's first clause in part), under the move's established name (the aliases): what the authors of *The Hard Parts* say of a complicated workflow. **Recorded, not adopted:** a workflow's complexity as a signal, and a hub that takes the participants' logic as a failure mode; with the fields of this entry that leave a choreographed flow as it is, that decline the coordinator for another move, and that count a cost of it | **The remarks.** By the catalogue-smells register's record for CS-60, the authors of *Software Architecture: The Hard Parts* say, in a podcast, that the complexity of a workflow with many possible error conditions has to sit somewhere, and that how complex a workflow is goes closely with how much it needs orchestration (the record does not say which of the two podcasts that the register lists; A). They are consistent with the first precondition, a required process of several steps with its failure handling stated, with the route's first clause, a required flow of several steps across parts, and with the mechanism under the alias that names orchestration, and no more. They name no progress that no participant owns, nothing that is stated nowhere and no bound on a coordinator, and they give no measure of complexity. The Forces say that the evidence for this move is advice and one first-hand report from builders of an orchestrator; these remarks are further advice. **The proposed signal.** The register proposes a workflow's complexity as a signal. None is added. The three signals observe what cannot be found out about a flow, or what a change to it touches; a signal on complexity would widen them, which is material, and the remarks come with no case and no threshold. **The proposed failure mode.** The register proposes, as this entry's failure mode, the hub of Neri et al.'s smell, for a coordinator that takes the participants' decisions as well as the flow's. It is not adopted. Their sentences are of a service bus and name no flow, no coordinator and no progress, so the record does not show that their hub is this entry's coordinator. They are recorded in [inserting an intermediary](entry-insert-an-intermediary.md), with the reasons there. The row above on what a coordinator decides already records Wirfs-Brock's symptoms of centralised control as not adopted, as a misapplication of the move: the Contracts have the coordinator own the order and the failure handling and each participant carry out a command and report its result, and that row reads them as leaving the participants' decisions with the participants. **Other sentences of the record.** The book's warning on too much workflow between services, with its remedy of keeping the services together, is cited in [the consolidation entry](entry-consolidate-deployment-keep-the-logical-boundary.md), which is the target of the regroup relation here. Richardson's page on an operation with complex interactions is listed with no sentence; the row above on redesigning an operation holds what the catalogue-forces register quoted from his writing. A review's sentence that a central point of authorisation tends to become a bottleneck is cited in [the gateway entry](entry-group-services-behind-a-domain-gateway.md); the record does not show that the point is a coordinator, and this entry already counts a central component's throughput and availability. **The fields**, from the entry as it stood before this merge, in its order, for the reading of an exception or a cost. A field with two halves is listed for each. *That leave a choreographed flow as it is, or return to it:* the first precondition, with its cell, for reactions with no required order; the contraindication for a coordinator whose cost or availability breaks a bound; Application step 4, while a running flow depends on a subscription; the Transition, for flows already in progress and for participants that serve other flows; the Inverse/recovery; and the `inverse-of` and baseline relations. *That decline the coordinator for another move or design:* the opening's counter-case, which was regrouped into one process; the routing rationale's last sentence; the Boundary effect's regroup; the contraindications for steps that can run in one unit, for parties that only hand work on and for steps that must commit together; the near miss; the regroup row of the Relations and its `alternative-to` row for an intermediary; the evidence rows on the regrouped pipeline and on redesigning an operation; and the contrast, in which the steps run in one process. *That count a cost of the coordinator:* the opening's counter-case, for its scaling limit; the route's pointer to the coordinator-bound condition; the routing rationale's last sentence, for state that the composition does not need; the third and fourth preconditions, with their cells; the contraindication for a coordinator whose cost or availability breaks a bound; the second sentence of the Forces; Application step 6; the second and fourth rows of the obligations table; the Costs and failure modes; the improvement check's falsifiers; the condition of the `inverse-of` relation; the evidence rows on a new central component and on the pipeline's scaling limit; the last sentence of the Agent premise; and the contrast, for commands that cost more than the steps' own work. *The lists leave out* the route's own clauses, since a failed clause returns no match and names no destination, and the fields above say where each such case goes; the opening's first two paragraphs and the rest of its third; the Entanglement; the Predicate-origin paragraph; the rest of the routing rationale; the Boundary effect's statement; the signals; the second precondition, whose cell is enabling work, and the fifth; the contraindication for steps that commit apart and are undone, and the `composes-with` relation, which point to a move that this one can compose with; the first and last sentences of the Forces; Application steps 1 to 3 and 5; the rest of the Transition; the Contracts; the Preserved-obligations sentence and the first and third rows of the obligations table; the preservation check and the improvement check's question; the Origin paragraph of the Evidence, its other rows, among them the row on what a coordinator decides, and the provenance, lifecycle, admission and revision records; the rest of the Agent premise; and the positive case. No listed field names a coordinator that takes on the participants' decisions. Via the catalogue-smells register, CS-60. The evidence register's disposition for CS-60 has the quotations |
| The move under its established names (the aliases, and the opening's account of a flow that no part holds); a flow whose order and failure handling are spread across the participants (the route's second clause, in part, and the third signal); a flow's progress as state (the route's first clause, in part); where centralised and delegated control fit (the Forces' claim that the flow is changeable in one place, and the second precondition); and what choreography leaves with the participants (the rows of the obligations table on progress and on a failed step): what the catalogue-coordination register adds. **Recorded, not adopted:** a workflow's complexity and choreography's dependency cycles as forces, a coordinator that also takes the participants' decisions as a contraindication, a long chain of delegation as a cost, and a `shared-decision` route | **The definitions.** By the register's record for CC-25, the glossary of *Software Architecture: The Hard Parts* (the publisher's preview; A) says that "A workflow is orchestrated if it includes a service whose primary responsibility is to coordinate the workflow." and that "A workflow is choreographed when it lacks an orchestrator; rather, the services in the workflow share the coordination responsibilities of the workflow." They state the move under the aliases that name orchestration, and the opening's account of a flow in which each part reacts and no part holds the flow, and no more: they name no progress and no bound. **Scatter.** Richardson, of a saga coordinated by choreography: "the implementation of the saga is scattered around the participating services, which can make more complex sagas difficult to understand." (his articles; full; A). The register quotes it in its record for CC-17, and `coordination-sagas-and-keep-k365` handed it here. It states the scatter in the route's second clause, a flow whose order and failure handling are spread across handlers, and is consistent with the third signal, and no more: it does not say that the flow is stated nowhere, and it is said of a saga. **Progress as state.** The workflow control-flow patterns (Russell et al., BPM-06-22 §5; full; A, by the record), of Interleaved Parallel Routing: "it seems that an integrated notion of state is required to effectively implement this pattern", and "Similar comments apply to the Milestone pattern". By our reading this says that a process language needs a state of the process to express two of its patterns. It is consistent with the route's first clause in so far as a flow's progress is state, and no more: it does not say that no participant owns that state or that one coordinator holds it. It is the one sentence this entry cites for that clause; the row on sequencing kept in one unit says that Parnas's and Wirfs-Brock's sentences do not reach it. Register §5.2 screens the construct with a process language's other control-flow constructs, a row for the closing slice. **Where the styles fit.** Wirfs-Brock: "Adopt a centralized style when you want to localize decisions in one place" and "Develop a delegated style when work can be assigned to specialized objects" (the author's articles and tutorial notes; full; A). The first is consistent with the Forces' claim that the flow is changeable in one place, beside her sentence that control is easy to locate, which the row on sequencing kept in one unit already cites; the second with the second precondition, a participant that can accept a command for its step. No more: both are said of objects in one program, as that row says of her other sentences. **What choreography leaves with the participants.** By the record, the authors' slide lists "distributed workflow", "state management", "error handling" and "recoverability" as choreography's costs (the authors' workbook slides; summary; A). They are consistent with the rows of the obligations table that move tracking each instance's progress, and handling a failed step, from the participants to the coordinator, and no more: they are a list on a slide, with no case. **Already cited.** The delegated style's two sentences, her symptom of controllers that depend on information holders' contents and the comparison of two designs of one system are in the row on what a coordinator decides, from the catalogue-forces register; the remarks on a complicated workflow are in the row on what the authors of *The Hard Parts* say, from the catalogue-smells register. None is cited again. That row attributes the remarks to the authors in a podcast, by the record for CS-60; the record for CC-25 attributes them to Ford, in a talk. The two registers differ, and neither attribution is chosen here. **The proposed force.** The record proposes the complexity condition as a force. It is not adopted, for the reasons that the row on the remarks gives for the signal: the Forces would widen, which is material, and the remarks give no threshold and no case. The register's agent lens (§8.3) carries the condition for agents as a hypothesis, as the Agent premise below does. **The cycles.** Richardson, of choreography: "There's cycles in the design in terms of the dependency graph." (CC-17's record; handed here by k365, which records the register's proposal of it as a force). By our reading it is consistent with the check of the first row of the obligations table, in which no participant subscribes to another step's event for this flow, and no more: that row claims no graph without cycles. A force for one would widen the Forces, which is material, and the sentence comes with no case, so it is not adopted. **The proposed contraindication.** The record proposes Wirfs-Brock's costs of centralised control, among them a symptom that the catalogue-forces row did not quote, "Objects becoming indirectly coupled as a result of the controller getting information out of one object and stuffing it into another", and the symptom of The Blob in *AntiPatterns*, "A Single controller class with associated simple, data-object classes." (the authors' briefing slides; summary; A), as a contraindication for a coordinator that also takes the participants' decisions, with the delegated style as its alternative. The row on what a coordinator decides, and the row on the remarks, record the same proposal as not adopted: the alternative is this entry's own contract, so the symptoms mark a misapplication of the move, not a case that another entry answers. The added symptom and The Blob come with no case either. It is not adopted, and The Blob, which names an anti-pattern, gives no alias. **The disagreement** of register §4.9 is recorded: the register reads Wirfs-Brock and Larman as tolerating centralised control under stated conditions, and *AntiPatterns* as making it The Blob's symptom. By our reading both sides speak of the centralised style, in which the controller takes the decisions, and this entry's Contracts follow the delegated one, so neither side is about the coordinator as written. Ford, in the same section: "This is another terrible piece of advice I heard from somebody recently is you should always use choreography." It is consistent with the entry's conditional route and with its baseline and `inverse-of` relations, which keep choreography where the conditions fail, and no more. **Delegation's cost.** Wirfs-Brock: delegated designs "make it harder to find the details. This is particularly true when chains of delegation are long and unobvious." No field counts it. By our reading the coordinator commands each participant directly, so a long chain is not this entry's shape, and the sentence is credited to no field. The catalogue-forces block's row for CF-22 filed her cost of long chains, in another sentence, as dispersed control; the record for CC-25 gives this one to the delegated style. Both are the registers' readings. **No route.** The Kinds line adds `shared-decision`, where the decisions and not only the sequencing move into the coordinator. The Contracts leave the participants' decisions with them, and a route would be material. **Supporting no field.** Larman's conditions for a facade controller and a use-case controller (the sample chapter; A) choose which object receives a system's operations, and name no flow and no progress. Ford's "what you can't do is make the semantic coupling less by implementing it. You can only make it worse." is of a workflow's semantic coupling, which this entry does not claim to lower. *Our Pattern Language*'s Puppeteer and Agent and Repository, and the supplement that register §5.3 maps to CC-25 (WFCTX), are listed with no sentence. The record's Empty field, no measure of either style's defect rate, stands. Via the catalogue-coordination register, CC-25 and CC-17. The evidence register's disposition for CC-25 has the accounting |
| The routing answer, the flow condition, the near miss and the coordinator-bound condition | New synthesis |
| This catalogue form improves selection or transfer | Hypothesis only; no application or comparative result for this entry |
| Agent role allocation and one outcome owner | Liu/Lo et al., [Agent Design Pattern Catalogue v4](https://arxiv.org/html/2405.10467v4), §4.13, and Srinivasan, [Runtime Architecture Patterns v2](https://arxiv.org/html/2605.20173v2), §3 P1/§4.3 (saved primary text; A). Specialised subwork allocation and ownership of combination are consistent with the coordinator/participant division only. Neither establishes this route's required flow, unowned progress, scattered rules or bounds. Voting and feedback-driven debate have different predicates; deterministic merging is not an adopted algorithm or a guarantee of correct inputs. No failure, retry, replacement, termination or effect protocol is added; `docs/catalogue-evidence/solutions-agent-cooperation-k538.md` retains those gaps and complete comparisons. |
| Process state, next-step dispatch and central overhead | Hohpe/Woolf, [Process Manager](https://www.enterpriseintegrationpatterns.com/patterns/messaging/ProcessManager.html), public solution and hub/overkill discussion (saved primary text; A). Intermediate results guide the next step through a state-holding hub; central traffic can bottleneck and general process machinery can obscure simpler routing. Consistent with the existing coordinator/participant contract and central-cost bounds only. Parallel or result-dependent steps establish neither currently unowned progress nor scattered rules, a durable recovery protocol or atomic cross-owner commit. Message Broker may have stateless internals and is not equivalent to this flow owner. No alias, route, protocol or cost field changes; `docs/catalogue-evidence/solutions-process-and-gather-k539.md` retains the complete comparisons and non-adoptions. |

**Mining provenance.** Exact material used: the repository surveys
`docs/research/decomposition-moves.md` §8.7 row C55;
`docs/research/decomposition-moves-a.md` row 49, §2.4's failed-decomposition
table, §4.4's event-flow item and §4.5's style table; and
`docs/research/design-representations-a.md` §1.4 and §2.2. Access is
survey-mediated, not a fresh primary-source read. Short quotations are the
surveys' quotations of their sources.

The catalogue-forces merge used `docs/research/catalogue-forces-a.md` CF-21,
CF-22 and §1. Access was full for Parnas's 1972 paper, Wirfs-Brock's 1994
article and 2006 notes, and Richardson's overview post and QCon transcript;
Wirfs-Brock's book was not read. The quotations are the register's. The
sources are summarise-only, Parnas's ACM notice permitting non-profit
republication with reference, and nothing here adapts their wording. The
criterion names (a hidden processing sequence, the control styles) gave no
alias. The records' other sources, and the proposals not adopted, are listed
in the register's dispositions for CF-21 and CF-22.

The catalogue-smells merge used `docs/research/catalogue-smells-a.md` CS-60,
with what the dispositions for CS-44, CS-45 and CS-55 left to it, and the
register's §1, §5.3, §8.1, §8.2 and §9. By the record's Sources line, its
access was a podcast with the authors of *The Hard Parts*, full for §4.4 of
Neri et al.'s preprint, and compact for Ponce et al.'s preprint, for one
sentence to which the row points in another entry. Nothing is quoted in the
row that this merge added; the quotations are in the evidence register's
disposition for CS-60, where the mining register checked them against its
saved source texts. The sources are summarise-only, and nothing adapts their
wording. The record's names name a situation and give no alias; orchestration
is already among this entry's aliases. Its Kinds line gives this entry's route
first, and `step-coordination`; no route is added. The record states no
preserved property. Its other sources, and what was not adopted, are listed in
its disposition.

The catalogue-coordination merge used `docs/research/catalogue-coordination-a.md`
CC-25, two sentences of its record for CC-17, and its §1, §4.9, §5.2, §5.3 and
§8.3. By the records' Sources lines and register §1, access was full for
Wirfs-Brock's articles and tutorial notes (her book was not read), for
Richardson's articles, for the workflow control-flow patterns report and for
Larman's sample chapter, and a summary for *The Hard Parts* (its glossary in
the publisher's preview, the authors' slides and talks; no chapter text) and
for the briefing slides of *AntiPatterns*. The quotations are the register's,
which it checked against its saved source texts. All the sources are
summarise-only, and nothing here adapts their wording. Choreography,
orchestration, the control styles and The Blob give no alias: orchestration is
already one, and the others name a style or an anti-pattern. The record's
Kinds line gives this entry's route and `shared-decision`; no route is added.
The record states no preserved property, and register §4.2 and §4.6 list no
guarantee for CC-25.

The solutions CS-31 merge reconsulted saved primary text for AG1 §§4.12–4.14
Context through Consequences and AG2 §3 P1/§4.3. Fresh summaries only; no
adaptation grant verified. Named uses, reported audits and linked frameworks
are not independently inspected. Earlier AG1 adapter/format referrals retain
their actual non-adoptions; repeated sections are correlated, not independent
support. `docs/catalogue-evidence/solutions-agent-cooperation-k538.md`
owns access, unsupported cooperation/termination fields and source handoffs.

The solutions CS-32 merge reconsulted saved primary Process Manager text,
from its public problem/solution through the hub, bottleneck and overkill
discussion. EIP licenses named core elements under CC BY 4.0, not surrounding
prose; this addition uses fresh summaries only. Exposed implementation links
are unread and supply no deployed evidence. Message Broker's public discussion
was read for comparison only; SOAD's bundled driver row remains register-mediated.
`docs/catalogue-evidence/solutions-process-and-gather-k539.md` owns access
extents, unsupported fields, source referrals and correlation limits.

**Lifecycle/trial rationale.** Active after seed admission; untested because no
actual application of this entry has been recorded. Known uses of this exact
entry: none.

**Admission record.** Author: the commissioned seed session
`seed-explicit-coordinators-k154`. Admitter: the same session, acting under
the repository owner's scope grant for the seed catalogue
(`strategy-catalogue-k29`). Independence: **self-admitted** — author and
admitter are one session, so admission supplies no independent support.
Rationale: the full entry was read against the entry form;
`implicit-composition` answers `yes` because each flow instance's progress is
shared mutable state the coordinator owns; the photo-upload near miss tests
the flow condition. The evidence register holds the record.

**Revision record.** Substantive revision 1, the first admitted text. Consumers
identify this text by its enclosing VCS commit or export digest. An editorial
change by `seed-boundary-consolidation-k167` linked the now-admitted
consolidate-deployment-keep-the-logical-boundary (DM C69) regroup alternative in
Relations; no claim changed. An editorial change by
`forces-step-coordination-k264` merged Parnas's strand of the catalogue-forces
register's CF-21 and its CF-22 as evidence for the Forces, the Contracts, the
obligation row on the next step and the regroup relation, with no alias. No
claim changed.
An editorial change by `smells-intermediary-failure-modes-k333` merged the
catalogue-smells register's CS-60 as evidence, with no alias, signal,
contraindication, cost, failure mode, route or relation. Two remarks by the
authors of *The Hard Parts* on a complicated workflow are consistent with the
first precondition, with the route's first clause in part and with the move
under its alias, and no more. A workflow's complexity as a signal, and a hub
that takes the participants' logic as a failure mode, are recorded as not
adopted. The row lists the fields that leave a choreographed flow as it is,
that decline the coordinator for another move and that count a cost, and names
what the lists leave out. No claim changed.
An editorial change by `coordination-flow-and-medium-k366` merged the
catalogue-coordination register's CC-25, with two sentences of its record for
CC-17, as evidence, with no alias, signal, precondition, contraindication,
cost, obligation row, route or relation. The definitions of orchestration and
choreography state the move under its aliases; a saga scattered across its
participants states the scatter of the route's second clause; a process
state that two flow patterns need is consistent with the route's first clause
in part; the centralised and delegated styles' conditions, and choreography's
costs on a slide, are consistent with the Forces, the second precondition and
two obligation rows, and no more. A workflow's complexity and choreography's
dependency cycles as forces, a coordinator that takes the participants'
decisions as a contraindication, a long chain of delegation as a cost and a
`shared-decision` route are recorded as not adopted. No claim changed.

An editorial change by `solutions-agent-cooperation-k538` adds only scoped
role-allocation and outcome-owner consistency Evidence. No semantic field,
alias, route, obligation, trial exposure or admission changes. Substantive
revision 1 is retained; `docs/catalogue-evidence/solutions-agent-cooperation-k538.md`
maps the parent source to this commit and records the unchanged-meaning reason.

An editorial change by `solutions-process-and-gather-k539` adds only scoped
process-state/dispatch and existing central-cost consistency Evidence.
Substantive revision 1, original admission and untested standing remain;
`docs/catalogue-evidence/solutions-process-and-gather-k539.md` maps the parent
source to this commit. No design field or route changes.

**Agent premise.** The case for the move is that people cannot see a flow
spread across handlers. An agent working from one participant's code has the
same blind spot, and one flow definition is a small, complete context for it;
that could favour orchestration more for agents than for people. Against it,
an agent that can read every handler and a trace may reconstruct the flow
cheaply. Both are hypotheses for the trials. The coordinator's throughput and
availability are machine costs and do not change.

## Examples

**Invented positive case.** In the invented library-lending system, a
reservation coordinator holds each reservation's step and commands the
catalogue to hold the copy, the account to record the loan and the notifier to
tell the member. A stalled reservation shows its step, and the fines step is
one change to the flow's definition. Measured load is well within the
coordinator's capacity.

**Invented contrast.** An invented video-transcoding pipeline passes each
frame batch through decode, filter and encode steps, and a designer proposes a
coordinator that commands each step per batch. The steps always deploy
together, and the per-batch commands would cost more than the steps' own
work. The failing condition is the coordinator-bound condition: run the steps
in one process, as the regroup relation says.
