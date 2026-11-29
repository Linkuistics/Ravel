---
id: partition-components-under-one-separation-mechanism
substantive-revision: 2
title: Partition components in space and time under one separation mechanism
kind: re-conception
entanglements: [joint-verification]
origin: adapted
lifecycle: active
trial: untested
admission: self-admitted
aliases: [separation kernel, spatial and temporal partitioning, partitioned architecture, mixed-criticality partitioning]
conditional: [checkability, transition]
---

# Partition components in space and time under one separation mechanism

Adapted from row D19 of the combined compositional-reasoning survey (CR:
`docs/research/compositional-reasoning.md` in the Grove repository), which the
synthesis carries as row EK10.6. The cases below are invented. They are not
executions or results. Selection comes first: read the route, its preconditions
and the near miss before the application. The [guide](guide.md) owns the
vocabulary, questions and counter-move rules that this entry answers to.

Components that share a platform, and whose failures matter to different
degrees, are each given a fixed allocation of memory and of processor time, and
they interact only through channels that one mechanism, a separation kernel or a
partitioning layer, mediates. A component's property is then checked against its
own partition and the declared channels, and not against everything that could
run beside it. Each partition can be developed and assured to the level its own
criticality needs. The obligation that the components do not disturb each other
does not go away: it moves wholly into the mechanism.

The move buys separate assurance and pays for it at the mechanism. CR-A quotes
Rushby's statement of both halves: partitioning lets each partition be
"developed and certified to the level appropriate to its criticality", and it
"elevates its criticality to at least that of the most critical function
supported". The mechanism has to be assured once, to the highest level. What the
mechanism's model leaves out, such as timing channels through hardware state it
does not manage, is left behind, and the survey records an instance.

## Selection

**Entanglement.** An invented greenhouse controller runs on one board. A control
loop opens a vent when the pressure reading passes a limit, a telemetry uploader
sends readings to a server, and a dashboard shows them to the grower. The
property to be checked is that the vent opens within a stated time of an
overpressure reading. The loop's check has to allow for anything the uploader or
the dashboard might do: a stray write into the loop's buffers, an overrun that
holds the processor, a fault in a network library. Nobody can finish the check
without assuring the whole board to the loop's level, and each new feature added
to the uploader reopens it.

### Route: joint-verification

**Choose when:** A named property of one component can be disturbed by other
components that share its memory, processor time or devices, and the components
differ in how much assurance their failures demand; the components can be given
fixed allocations of memory and of time, and can interact through declared
channels only; and one mechanism can be built or obtained that enforces the
allocations and mediates the channels, and can be assured to at least the highest
level of any component it separates. Check [the preconditions](#conditions),
especially the channel condition and the mechanism-level condition.

**Predicate origin:** adapted. **Evidence:** [Evidence](#evidence), mechanism
claim. The move, its stated price and its named limits are Rushby's,
Fisher et al.'s and Ge et al.'s via CR D19 and CR-A §2.3, §2.4 and §5. The
requirement that every path between partitions be a declared channel, and the
condition that the model's uncovered channels be listed, are synthesis.

**Routing answer:** yes.
**Question revision:** 1.
**Routing rationale:** the `joint-verification` question asks whether the named
property depends on interference between state owners. Before the move it does:
components that share memory and processor time can each overwrite, delay or
starve the others, and the mechanism exists to take that interference out of
each component's check. Where the components already share nothing that can
disturb the property, for example because they run on separate processors with
no shared memory or bus, there is no interference to remove and the entry is
outside the `yes` stream. The move is not offered under `no`, because the source
evidence is of separating components that were coupled. Placing the move under
the interference fact is the synthesis's EK10 placement, not a property the
sources state.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

**Boundary effect:** separates the components' shared execution resources into
one allocation for each. Before, the components share one address space, one
scheduler and one set of devices, so each component's property is exposed to all
the others' behaviour. Afterwards, each has its own allocation and the mechanism
owns the separation. A responsibility under one owner, the arbitration of the
shared platform, is separated across the allocations and the mechanism, so the
current-unit regroup alternative is owed (see [Relations](#relations)).

<a id="conditions"></a>
### Conditions and route scope

The route above is this entry's only tag; every condition applies to it.

**Signals:**

- `joint-verification`: one component's check has to allow for stray writes,
  overruns or faults in components that share its platform, and the assurance of
  the whole platform would have to rise to the level of its most critical
  component (a survey-side inference from Rushby's statement of what
  partitioning avoids, in CR-A §5).
- `joint-verification`: the requirement states timing for a component, such as
  a rate, latency, jitter or duration of access to a shared resource, which the
  other components' use of that resource can change (CR-A §2.3, Rushby 1999:
  temporal partitioning must hold "the rate, latency, jitter, and duration of
  scheduled access" to shared resources).

| Precondition | Type | Evidence needed; enabling work if absent |
|---|---|---|
| Every interaction between partitions goes through a declared channel that the mechanism mediates | Well-formedness | List each shared resource and each way one component reaches another: shared memory, messages, devices, interrupts, clocks. Each is either a declared channel with a direction and a message contract, or is removed. An undeclared path makes each partition's check false, and no check of a partition finds it. This is the entry's condition, not a source claim |
| The mechanism enforces both allocations, memory and processor time, and states what each guarantees | Well-formedness | State the spatial guarantee (a partition cannot read or write another's memory except by a channel) and the temporal one (a partition cannot change another's share or timing of the processor and other shared resources). A mechanism that isolates memory and not time leaves the temporal half of the property to another argument |
| The channels and hardware state that lie outside the mechanism's model are listed, and each is either covered by another argument or accepted | Preservation | CR-A §2.3 records that seL4's information-flow proof "does not exclude channels through state of which the kernel is unaware", and that the instruction-set abstraction "abstracts these resources away … the abstraction leaks … leading to timing channels" (Ge et al. 2019). List the shared caches, buses and devices the mechanism does not manage, and the properties that could leak or slow through them. A property that stays claimed across partitions but rests on an uncovered channel has been dropped without a record |
| The mechanism is assured to at least the highest criticality of any partition it separates | Quality | Give the mechanism's assurance case at that level. Rushby's price is that the mechanism "elevates its criticality to at least that of the most critical function supported". The survey gives no figure for this cost |
| Each partition's property depends only on its own component and the declared channels' contracts | Well-formedness | Restate each partition's property so that its check uses the channel contracts as the environment. CR-A's D19 row records that checking interacting partitions "needs further development", without a locator for the phrase; a property that spans partitions stays a composition obligation across the channels and is not discharged by the mechanism |
| The components can be moved into partitions, with their interactions rewritten as channels | Well-formedness | For each component that reaches another directly, name the channel that replaces the reach and the interface change it needs. A component that needs to share dense mutable state with another may belong in one partition ([merge units that change together](entry-merge-units-that-change-together.md)) |
| The owner of the platform accepts the mechanism's assurance level and the channel-only interaction | Authority | The named owner decides which components are separated and which may share a partition, and the criticality assigned to each |

**Contraindications and alternatives.** If the components already share nothing
that can disturb the property, no mechanism is needed and the baseline holds. If
the interference is between entries into one component, on state that one owner
can serialise, [take concurrency out of the verified
scope](entry-take-concurrency-out-of-the-verified-scope.md) or [give the state a
single writer](entry-single-writer.md); partitioning does not act inside a
partition. If a platform component that another owner maintains already states
the separation guarantee and can be trusted as it stands, the obligation may be
[delegated to it](entry-delegate-an-obligation-to-a-trusted-component.md), and
the platform stays in the trusted base. If the components are tightly coupled
and their properties need each other's state, separating them leaves the joint
obligation across the channels; keeping them together and checking them jointly
is the unchanged baseline. If the requirement is confidentiality across
partitions and the platform's shared hardware state is not covered by the
mechanism, the move does not give it (the contrast below).

**Near miss.** An invented report generator and a log shipper run on one server,
are maintained by one team and need the same level of assurance. The report
generator's property is that its totals match the ledger, and it has no timing
bound. The two share processor time, which looks like the entanglement: co-resident
components with a checked property. But the property does not depend on what the
log shipper does, because sharing the processor changes only how long a report
takes. The route's premise fails, and a partitioning mechanism would add a
component to trust and assure for nothing. Treat the report's check as the
function of its inputs that it already is.

**Forces.** Each partition is checked against its own allocation and the channels,
and can be assured at its own level. The mechanism carries the obligation that the
components do not disturb one another, at the highest level any of them needs. The
price is the mechanism's assurance, the rewriting of interactions as channels,
and the channels and hardware state the mechanism does not model. The evidence is
an argument, a report of one seL4-based system holding against a red team, and
an account of what the seL4 proof left out (CR D19: A, R, R, "Moderate").

## Application

1. The designer names each component's property and criticality, the resources
   the components share, and every way one component reaches another.
2. The designer fixes the partitions: a memory region and a time allocation for
   each, and the channels, each with a direction, a message contract and a rate.
3. The mechanism's spatial and temporal guarantees are stated, together with the
   channels and hardware state its model does not cover and the hardware contract
   it assumes.
4. The mechanism is assured to at least the highest criticality among the
   partitions, and each partition is assured to its own level with the channel
   contracts as its environment.
5. Any property that spans partitions is checked across the channels as a
   composition obligation, and its cost is recorded.
6. The record names the observation that would end the arrangement: an
   undeclared path between partitions, a budget overrun, or a required property
   that rests on a channel outside the model.

**Transition (conditional field).** Where the components already run together and
depend on each other's direct access, introduce the channels first, inside the
one domain, and rewrite the interactions to use them before any partition is
made. Run each component's tests against the channel form, then move components
into partitions one at a time. The supported stopping states are the original
shared domain, the channel form in one domain, and the full partitions with the
mechanism assured. A consumer that relies on a shared structure's latency or on
direct access is a consumer of the interface being changed, and migrates only when
its channel exists.

**Verification benefit (conditional field).** The property is the one named for
each component, and the boundary is its partition. The proxy for joint extent is
the set of components whose behaviour a check must allow to interfere: every
co-resident component before, and the channels' contracts and the mechanism's
guarantee after. The claimed benefit is that each component can be assured
separately, at its own level, and it rests on Rushby's argument and on one system's
report; no count of components or cost saved is available. The composition
obligations that remain are the mechanism's assurance at the highest level, the
channel contracts and the checks of properties that span partitions, the channels
outside the mechanism's model, and the hardware contract the mechanism assumes.

## Result

**Contracts.** Each component runs in a partition with a fixed memory region and
time allocation, and interacts with other partitions only through declared
channels. The mechanism enforces the allocations and mediates the channels, and
states what it guarantees and what its model omits. Each partition's property is
stated over its own component and the channel contracts.

**Preserved obligations.** Preserve each component's specified behaviour, the
interfaces consumers use, the properties that span components, and the
confidentiality or timing properties the requirement states.

| Obligation | Disposition and discharger | Check |
|---|---|---|
| Each component's functional property | Retained, checked against its partition and the channel contracts | The per-partition check, at the component's own assurance level |
| One partition does not disturb another's memory or time | Moved to the mechanism | The mechanism's assurance case, at the highest criticality |
| Every path between partitions is a declared channel | Introduced for the platform | The list of shared resources and access paths against the mechanism's configuration |
| Properties that span partitions | Retained as composition obligations across the channels | A check over the channel contracts; the survey records this as needing further development |
| Timing and confidentiality through hardware state the mechanism does not model | Not carried by the mechanism; covered by another argument, or accepted in the record | The list of uncovered channels and the requirement's dependence on each |
| The hardware contract the mechanism assumes | Introduced as an environment assumption | The assumption stated, as in [state the environment's assumptions](entry-state-environment-assumptions.md) |

**Costs and failure modes.** The mechanism is assured at the highest level, and the
survey reports no figure for that. Interactions become channels,
which changes interfaces and adds latency where components used to call each
other directly. A path that reaches another partition without a channel makes the
partition checks false. A channel the model omits can leak information or delay
another partition: the reported case is timing through state the kernel does not
manage. Properties across partitions are not discharged by the mechanism.

## Check and recovery

Check **preservation** by running each component's tests against its partition
and channels, by listing every shared resource and confirming each is partitioned
or a declared channel, and by confirming that each uncovered channel has a record.
These are proposed checks, not results.

Check **improvement** by comparing what each component's assurance must cover
before and after, and by attacking the separation: a component given control of
one partition tries to write, delay or read another. The one reported system was
tried this way and held (Fisher et al. 2017, via CR-A §2.4). Falsifiers include an
undeclared path, a partition that overruns its time allocation and delays
another, a property that rests on an uncovered channel, and a mechanism whose
assurance falls below a partition's level.

**Inverse/recovery.** Return to the shared domain by merging the partitions and
removing the channels, and assure the whole to the highest level. Recovery is
cheap where the channel form was kept beside the old calls and costly where
components were rewritten against the channels, and the record should say which
before the choice is made.

<a id="relations"></a>
## Relations

Targets without admitted entries are deliberately named, unlinked
alternatives.

| Type | Target | Condition and reason |
|---|---|---|
| `alternative-to` | Baseline: leave as is | The components share nothing that can disturb the property, or all need the same assurance and are checked together |
| `alternative-to` regroup | Keep the components in one shared execution domain and assure it jointly to the highest criticality among them (unlinked) | Where the baseline runs the components together, give them one owner of the platform's arbitration and compare the assurance. If the scoped design has no shared platform, record that structural fact rather than invent a pair |
| `alternative-to` | [Take concurrency out of the verified scope](entry-take-concurrency-out-of-the-verified-scope.md) | The interference is between entries into one component, and running each entry to completion is affordable |
| `alternative-to` | [Give shared state a single writer](entry-single-writer.md) | The interference is over state one owner can serialise, inside what would be one partition |
| `alternative-to` | [Delegate an obligation to a trusted component](entry-delegate-an-obligation-to-a-trusted-component.md) | A platform component that another owner maintains already states the separation and can be trusted as it stands |
| `composes-with` | [State the environment's assumptions](entry-state-environment-assumptions.md) | The mechanism's hardware contract and the uncovered channels are assumptions about the environment |
| `composes-with` | [Merge units that change together](entry-merge-units-that-change-together.md) | Components that need each other's dense state may belong in one partition, which nominates merging them for comparison; where that entry's whole predicate holds for them they are one unit, and that need does not settle its test, reason, consumer or cluster conditions |
| `inverse-of` | Merge the partitions back into one execution domain (unlinked) | The channels cost more than the separation saves, or a required property spans the partitions |

## Evidence

**Origin.** Adapted from CR's D19 design choice, carried as the synthesis's row
EK10.6 under joint verification scope. The routing predicate, the channel and
uncovered-channel conditions, preconditions, near miss, cases and field structure
are our synthesis. They are not quotations or claims that the cited authors
endorsed this entry. No source code, diagram or long passage is reproduced.

| Claim | Support and limits |
|---|---|
| Partitioning lets each partition be "developed and certified to the level appropriate to its criticality", and the mechanism "elevates its criticality to at least that of the most critical function supported"; the obligation moves wholly into the mechanism, which is verified once to the highest level | CR-A §5 quotes Rushby 1999 (A: argument without reported evidence). CR-A's bibliography marks the read partial. CR names Rushby 1981 as well; CR-A quotes only 1999. The catalogue-coordination register (CC-44) read the 1999 report's §2 and §3 in full, and holds neither quotation, so both stay CR-A's |
| Temporal partitioning must hold "the rate, latency, jitter, and duration of scheduled access" to shared resources | CR-A §2.3, Rushby 1999 (A: argument without reported evidence). The catalogue-coordination register holds no quotation of it |
| Components share a platform as if they were separate machines, and one mechanism lets them do so. Rushby 1981 proposes that "secure systems should be conceived as distributed systems in which security is achieved partly through the physical separation of their individual components and partly through the mediation of trusted functions performed within some of those components", and that a kernel exists "simply to allow such a 'distributed' system to actually run within a single processor" | Rushby 1981, read in full by the catalogue-coordination register (CC-44), from the author's copy (A: an argument, and one kernel). Evidence for the mechanism claim and the Boundary effect. The same record says that "policy enforcement is not the concern of a security kernel". That is consistent with a mechanism that enforces allocations and mediates channels, and no more: the entry says nothing about where policy sits, and no field is added |
| One partition's software cannot affect another's: "The behavior and performance of software in one partition must be unaffected by the software in other partitions" | Rushby 1999, as the catalogue-coordination register's CC-44 record quotes it (A). Evidence for the Contracts and for the obligation row that moves non-disturbance to the mechanism. *Performance* covers the temporal half that the second precondition states |
| Each component's property is set so that the components together meet the system's: "The task of the system designer is then to identify and formulate the security properties that must be required of each component individually so that, in combination, they enforce the security policy required of the system overall" | Rushby, as the catalogue-coordination register's CC-44 record quotes it; the record does not say which of the two texts holds it (A). Consistent with Application step 1 and the precondition that each partition's property depends only on its own component and the channels, and no more. The register proposes the task as an Application step. It is not adopted, because the entry keeps a property that spans partitions as a composition obligation and does not derive component properties from the system's |
| Restriction removes obligations from the mechanism: devices are owned by partitions and DMA is excluded, so "almost all responsibility for I/O can be removed from the SUE" | Rushby, as the catalogue-coordination register's CC-44 record paraphrases the device rules and quotes the outcome; the record does not say which of the two texts holds it (A). Evidence for the first precondition, under which each shared resource becomes a declared channel or is removed. The register proposes it for the Examples. It is not adopted there, because this entry's cases are invented. The register reads the refusal of DMA against the requirement field (its §4.2): the refusal changes how co-resident components reach devices, an interface inside the system that the transition and the sixth precondition cover |
| Partitioning restricts design freedom, and the restriction is what gives compositionality: "design freedom in these dimensions is curtailed when partitioning is a primary system goal. This is not necessarily a bad thing, however, because the restrictions imposed by partitioning are exactly those that prevent unexpected interactions among system components thereby promoting compositionality" | Rushby 1999, as the catalogue-coordination register's CC-44 record quotes it (A). Evidence for the Forces and for the cost of rewriting interactions as channels |
| Whether the mechanism must separate time depends on the domain | The catalogue-coordination register (CC-44 and §4.11) records that the 1981 kernel places denial of service outside its scope, while the 1999 report makes temporal partitioning a requirement. That is the register's paraphrase of a disagreement between one author's two texts. It is consistent with the second precondition, under which a mechanism that isolates memory and not time leaves the temporal half to another argument, and no more |
| Red teams given root in a Linux partition on an seL4-based vehicle "were unable to break out of their partition or disrupt the operation of the vehicles in any way" | CR-A §2.4, Fisher, Launchbury & Richards 2017 (R, a first-hand account of one program's system). CR-A's bibliography marks the read full. One system, and an attack that did not succeed, not a proof |
| seL4's information-flow proof "does not exclude channels through state of which the kernel is unaware"; the instruction-set abstraction "abstracts these resources away … the abstraction leaks … leading to timing channels" | CR-A §2.3. The first quotation has no locator in that bullet; the second is attributed to Ge et al. 2019. CR-A's table letters Ge et al. R and its bibliography letters the read X, and the entry uses only the two quotations |
| Checking interacting partitions "needs further development" | CR-A's D19 row, without a locator for the phrase. It is cited as the row's own limit and not as a result |
| The survey places the seL4 allocation-policy delegation beside partitioning kernels as versions of one move | CR-A §8.3. This entry keeps the two as separate identities and cites the placement as the survey's only |
| The two first-hand accounts are not independent corroboration | CR-A places an seL4-based vehicle (Fisher et al.) beside the seL4 proof's omission and Ge et al.'s account of the timing channel, and does not say how the accounts relate. Neither is counted as corroborating the other. Rushby's argument is the only support the survey does not place beside seL4, and it reports no evidence |
| The `yes` routing answer, the channel and uncovered-channel conditions, the greenhouse and kiosk cases | New synthesis |
| This catalogue form improves selection or transfer | Hypothesis only; no application or comparative result for this entry |

**Mining provenance.** Exact material used: the repository survey
`docs/research/compositional-reasoning.md`, §10.3 row D19; the underlying
`docs/research/compositional-reasoning-a.md`, §2.3 (real time, timing), §2.4 (the
red-team result), §5 (the single separation mechanism), §8.3 (its placement) and
the D19 row of its design-choice table. CR-B does not treat the row. At
admission, access was survey-mediated, with no fresh read of Rushby, Fisher et
al. or Ge et al.

The catalogue-coordination merge used `docs/research/catalogue-coordination-a.md`
CC-44, with the register's §1, §4.1, §4.2, §4.11, §5.1 and §5.3. That register
read Rushby's SOSP 1981 paper §1 to §4 and his 1999 report §2 and §3 in full,
from the author's copies. Both are summarise-only. Wherever an evidence row
above names the register, its quotations are the register's checked quotations
of those primaries. Each other quotation is still the survey's, and its row says
so. The register read neither Fisher et al. nor Ge et al. The record's proposals
that were not adopted, and the reasons, are in the evidence register's
disposition for CC-44.

**Lifecycle/trial rationale.** Active after seed admission. Untested, because no
actual application of this entry has been recorded. Known uses of this exact
entry: none. The reported kernel and vehicle remain source evidence only.

**Admission record.** Author: the commissioned seed session
`seed-partitioning-k170`. Admitter: the same session, acting under the
repository owner's scope grant for the seed catalogue (`strategy-catalogue-k29`).
Independence: **self-admitted**. The author and the admitter are one session, so
admission supplies no independent support. Rationale: the full entry was read
against the entry form. It is admitted as its own entry because it has a contract
(fixed allocations and mediated channels), its own selection fields and its own
failure case (a channel the mechanism's model omits), which no neighbouring
entry carries. The Boundary effect separates the platform's shared resources into
allocations, and the typed regroup alternative is present. No `requirement` field
is declared: the move changes interfaces inside the system, which the transition
covers, and drops no promise that a consumer outside it holds; if a published
latency or a shared structure that a consumer outside the system relies on were
lost, the branch would need the field and a repeat admission. The report-generator
near miss tests the route's premise (interference), and the kiosk contrast tests
the uncovered-channel condition (preservation). The evidence register holds the
record. Author and admitter of revision 2: the maintenance session `merge-imperative-b-k579`, a child of `merge-inverse-whole-predicate-k242`, acting under the repository owner's commission for the catalogue's maintenance leaves (`catalogue-breadth-k20`), with no review leaf, self-admitted in the same way.

**Revision record.** Substantive revision 1, the first admitted text. Consumers
identify this text by its enclosing VCS commit or export digest.
An editorial change by `coordination-verification-upgrades-k359` merged the
catalogue-coordination register's CC-44 as an evidence upgrade. Five evidence
rows were added from the Rushby texts that the register read. Two existing rows
now say that the register holds no quotation for them. The provenance now says
what that register read. The kernel's policy-free scope, the per-component
property task as a step, and the minimal kernel as an example are recorded as
not adopted. No alias, signal, precondition, contraindication, cost, obligation
row, route or relation was added. No claim changed. Substantive revision 2, by `merge-imperative-b-k579` under `merge-inverse-whole-predicate-k242` (classification record `docs/catalogue-evidence/merge-inverse-whole-predicate-k242.md`), is material: the `composes-with` row to merging said that components that need each other's dense state belong in one partition, a categorical claim on a fact that is none of merging's tests with no hand-over. The row now says they may belong in one partition, nominates merging them for comparison, hands the choice to that entry's whole predicate and says that the need does not settle its test, reason, consumer or cluster conditions. The preconditions cell with its hedged pointer, the contraindication for tightly coupled components, the unlinked regroup and inverse rows and the Boundary effect were read and left. The routes, preconditions, near miss and other relations were read and left, and no quotation was added. Revision 1 had no recorded application, so no exposure is carried.

**Agent premise.** CR D19's agent-premise column reads "Unchanged". The
mechanism's assurance level is set by the most critical function it supports, not
by who writes its proof, and the channels the model omits are facts about the
hardware. Whether cheaper proof labour would move the case for a large mechanism
is a hypothesis for the trials.

## Examples

**Invented positive case.** In the greenhouse controller above, the board runs
three partitions under a small separation kernel. The control loop has its own
memory region and a fixed slot of processor time in every cycle. The uploader and
the dashboard have their own regions and slots. The loop sends readings on one
one-way channel to the uploader, and the dashboard reads a copy through a second
channel. The kernel is assured to the loop's level, and the loop's overpressure
property is checked against its own partition and the two channel contracts, with
no reference to the uploader's network library. The record lists what is outside
the kernel's model: the shared cache and the bus, accepted because the requirement
is safety and states no confidentiality. It names the end of the arrangement: an
uploader budget overrun seen in testing, or a new requirement that readings stay
private from the dashboard.

**Invented contrast.** An invented payment kiosk has a partition that holds card
keys and another that runs third-party advertising. The kernel gives each its own
memory and time, and the requirement is that the advertising cannot learn anything
about the keys. Unlike the near miss, the components do interfere. The shared
cache is state the kernel does not manage, and contention through it can carry
information across the partition boundary. The uncovered-channel condition fails
instead (preservation): the property rests on a channel outside the mechanism's
model. Keep the keys on separate hardware, or add an argument that covers the
cache, before claiming the property.
