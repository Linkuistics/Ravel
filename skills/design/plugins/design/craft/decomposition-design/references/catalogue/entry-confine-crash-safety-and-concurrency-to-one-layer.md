---
id: confine-crash-safety-and-concurrency-to-one-layer
substantive-revision: 1
title: Confine crash safety and concurrency to one transaction layer (verify the rest sequentially)
kind: re-conception
entanglements: [joint-verification]
origin: adapted
lifecycle: active
trial: untested
admission: self-admitted
aliases: [transaction layer, atomic storage abstraction, sequential reasoning above a transaction system, crash-safe layer]
conditional: [checkability, transition]
---

# Confine crash safety and concurrency to one transaction layer

Adapted from row D4 of the combined compositional-reasoning survey (CR:
`docs/research/compositional-reasoning.md` in the Grove repository), which the
synthesis carries as row EK10.2. The cases below are invented. They are not
executions or results. Selection comes first: read the route, its preconditions
and the near miss before the application. The [guide](guide.md) owns the
vocabulary, questions and counter-move rules that this entry answers to.

The reasoning about what happens when operations run at the same time, and when
the system crashes part-way through one, is gathered into one layer that offers
atomic transactions. Every operation above it is written as a transaction and
checked as a sequential function against that interface, as though nothing else
ran and nothing crashed in the middle. The layer carries the whole of the hard
argument: its own contract, its crash and recovery behaviour, and its handling
of concurrent transactions. The move differs from [taking concurrency out of
the verified scope](entry-take-concurrency-out-of-the-verified-scope.md) in
what it keeps: that move removes concurrency and pays in the requirement, and
this one keeps concurrency and crash recovery and pays in one expensive,
reusable layer.

The move moves an obligation and leaves some behind. CR classes it "M, D": the
crash and concurrency argument moves to the layer, and properties that the layer
does not prove, such as liveness, are dropped from what is claimed.

## Selection

**Entanglement.** An invented notes store keeps a tree of notes on disk. Clients
create, rename and append to notes at the same time, and the machine may lose
power in the middle of any operation. The property to be checked is that the
tree is well formed after every operation and after every crash and recovery.
Each operation's check has to consider every other operation's steps between its
own, and every point at which the machine may stop, and the logic that the
operation exists for, such as resolving a path, is lost under it. The checks
grow with the number of operations and every operation carries the whole
argument.

### Route: joint-verification

**Choose when:** A named property must hold under concurrent operations and
under crashes, and each operation's check is dominated by that reasoning and not
by the operation's own logic; the operations can be written as atomic
transactions against a layer that offers atomicity, isolation and crash
recovery; that layer can be built and checked as one component with a stated
contract; and what the layer does not prove, and what lies beneath it, is named.
Check [the preconditions](#conditions), especially the transaction-shape
condition and the layer-contract condition.

**Predicate origin:** adapted. **Evidence:** [Evidence](#evidence), mechanism
claim. The move, its cost ratios and its unproved properties are Chajed et al.'s
via CR D4 and CR-A §5.2. The requirement that operations fit a transaction shape,
and the condition on what lies beneath the layer, are synthesis, from the
survey's price and from a bug found below a verified layer.

**Routing answer:** yes.
**Question revision:** 1.
**Routing rationale:** the `joint-verification` question asks whether the named
property depends on interference between state owners. Before the move it does:
concurrent operations, and a crash and its recovery, interfere with an operation
over the same stored state, and the layer exists to take that interference out
of the operations' checks. Where the operations do not interfere, for example
because each worker owns disjoint state and nothing is lost at a crash, the
entry is outside the `yes` stream. It is not offered under `no`.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

**Boundary effect:** separates the handling of concurrency and crashes from the
operations that had carried it. Before, each operation owns its whole argument
about interleavings and recovery. Afterwards, the layer owns it, and each
operation owns only its own logic as a transaction. A responsibility under one
owner is separated across two, so the current-unit regroup alternative is owed
(see [Relations](#relations)).

<a id="conditions"></a>
### Conditions and route scope

The route above is this entry's only tag; every condition applies to it.

**Signals:**

- `joint-verification`: each operation's check has to consider interleavings
  with other operations and every crash point, and the effort is in that argument
  and not in the operation's logic (CR-A §5.2: DaisyNFS "isolates crash safety
  and concurrency reasoning to a transaction system … so that the rest of the
  file system can be verified with sequential reasoning").
- `joint-verification`: the same crash and concurrency argument is repeated,
  with small variations, in many operations' checks, and each change to the
  storage assumptions touches all of them.

| Precondition | Type | Evidence needed; enabling work if absent |
|---|---|---|
| Each operation can be written as a transaction against the layer, so that its check needs no other operation's intermediate state | Well-formedness | Write each operation as begin, steps, commit against the layer's interface. An operation that must observe another's partial effects, or that is meant to interleave, does not fit, and needs its own argument. This is the entry's condition, not a source claim |
| The layer's contract is stated: atomicity, isolation, and what state survives a crash | Well-formedness | Write the contract that higher layers may rely on, as text and as the specification the layer is checked against. The higher layers see "a simpler disk interface" only if the contract says what that is (CR-B, on FSCQ) |
| The layer's crash and recovery behaviour is proved against stated storage assumptions | Preservation | Prove the layer's recovery relative to the storage's stated behaviour, and state that behaviour. If the layer is trusted and not proved, this is [delegating to a trusted component](entry-delegate-an-obligation-to-a-trusted-component.md), and the entry's benefit does not apply |
| Properties the layer does not prove are named: liveness, deadlock-freedom, fairness | Preservation | List what consumers rely on that the layer does not establish. DaisyNFS did not prove liveness or deadlock-freedom of its transactions (Chajed et al. 2022). A property that stays claimed but is proved nowhere has been dropped without a record |
| What lies below the layer is inside the trusted base or covered by another check | Preservation | List the drivers, bindings and glue beneath the layer and how each is checked or trusted. A crash-testing study found a data-loss bug in a verified file system caused by an optimisation in an unverified binding beneath it (Mohan et al. 2018, via CR-B) |
| The layer's proof effort is affordable against the operations' savings | Quality | Estimate the layer's proof and the operations' proofs. The one reported system ran at about 20 lines of proof per line of code in the layer and about 2 in the rest (Chajed et al. 2022). Where the operations are few, the layer may cost more than it saves |
| The layer's owner is named, and the trusted base is accepted | Authority | Name who owns the layer's contract and the storage assumptions, and who decides when a higher-layer operation needs more than the contract gives |

**Contraindications and alternatives.** If the requirement allows one entry at a
time and can afford the latency, [taking concurrency out of the verified
scope](entry-take-concurrency-out-of-the-verified-scope.md) avoids building the
layer, at the price of the requirement. If a transactional store already exists
and can be trusted as it stands, [delegate the obligation to it and state the
assumption](entry-delegate-an-obligation-to-a-trusted-component.md) instead of
proving a layer. Layering alone does not make the move work: CR-B reports that
FSCQ's earlier layered language and compiler approach was abandoned because its
specifications were difficult to express and use, and that crash conditions and
separation over logical address spaces were material to the approach that
succeeded. If the crash and concurrency argument is small and tight to one
operation, keeping it there and checking jointly is the baseline.

**Near miss.** An invented cache-warming job has workers that each own a disjoint
range of keys, and its per-operation checks are slow. It looks like a check
dominated by concurrency, because many workers run at once. But no worker touches
another's keys and nothing is lost if one stops, so the property does not depend
on interference. It fails the route's premise, and a transaction layer would add
a component that the checks do not need. Treat the slowness as another cause:
ownership is already exclusive.

**Forces.** The operations are checked as sequential functions, and a change
above the layer stays above it (CR-B, on FSCQ: async writes changed about 1,000
infrastructure lines and over half the logging code and proofs, "with no changes
above the preserved abstraction"). The price is a layer that is far more costly
to check than everything above it, a claim set that omits what the layer does not
prove, and a base below the layer that stays trusted. The evidence is
two verified file systems, and CR records it as from one research group (CR D4:
"Moderate, one research group"; CR-A: "Weak (one system)"), so it is not counted
as independent corroboration.

## Application

1. The designer names the property and lists the concurrent and crash-time
   interference each operation's check carries.
2. The designer writes the layer's contract: the transaction interface, its
   atomicity and isolation, and what survives a crash, against stated storage
   assumptions.
3. Each operation is rewritten as a transaction against that interface, and any
   that does not fit is set aside with its own argument.
4. The layer is built and its crash, recovery and concurrency behaviour is
   checked against its contract.
5. Each operation is checked as a sequential function against the contract,
   and the layer's unproved properties and its trusted base are recorded.
6. The record names the observation that would end the arrangement: an operation
   that cannot be a transaction, or a layer cost that exceeds what it saves.

**Transition (conditional field).** Where operations exist that already handle
concurrency and crashes themselves, and consumers depend on their behaviour, the
layer is introduced beneath them without changing what they promise. Move one
operation at a time onto the layer, with its old form as the reference, and run
both on the same recorded interleavings and crash points before the old form is
retired. The supported stopping states are the operations as they are, and a mix
of operations on the layer and operations still carrying their own argument, with
the layer's contract covering only the former. An operation that stays outside
the layer is not covered by the sequential check.

**Verification benefit (conditional field).** The property is the one named for
each operation, checked sequentially against the layer's contract, and the layer
is checked once against its own. The boundary is the layer's interface. The proxy
for joint extent is the interleavings and crash points a check must consider:
none for an operation above the layer, all of them for the layer. The claimed
benefit is the reported ratio of about 2 to 20 lines of proof per line of code
between the rest and the layer, one system's figure. The composition obligations
that remain are that each operation is a transaction as the contract requires,
that liveness and deadlock-freedom are argued elsewhere or dropped, and that the
storage assumptions and the layers beneath hold. No count of operations moved
shows a saving.

## Result

**Contracts.** The layer offers atomic, isolated transactions with a stated
crash and recovery behaviour, against stated storage assumptions. Each operation
above it is a transaction whose property is checked sequentially against that
contract. Properties the layer does not prove are recorded as argued elsewhere or
as dropped. The layers and drivers beneath are in the trusted base or checked
otherwise.

**Preserved obligations.** Preserve each operation's specified behaviour, the
property after every crash and recovery, and every consumer-relied property that
the layer or another argument establishes.

| Obligation | Disposition and discharger | Check |
|---|---|---|
| Each operation's own logic | Retained above the layer | The per-operation sequential check against the contract |
| Atomicity and isolation of concurrent operations | Moved to the layer | The layer's check against its contract |
| Crash safety and recovery | Moved to the layer, relative to the storage assumptions | The layer's recovery proof; the stated storage behaviour |
| Liveness and deadlock-freedom of transactions | Not proved by the layer in the reported system; argued elsewhere, or dropped with a record and no preservation credit | The record for the property |
| Each operation fits the transaction shape | Introduced for each operation | Review of each operation as begin, steps, commit |
| Correctness of what lies below the layer | Retained in the trusted base or another check | The listed bindings, drivers and the checks applied to them |

**Costs and failure modes.** The layer's check is costly, about ten times the
proof-to-code ratio of the rest in the one reported system, and it is paid before
any operation gains. A change to the storage assumptions or to the crash model
changes the layer, and every proof above stays valid only if the contract does
not. A property outside the contract, such as liveness, is unchecked at every
level. A defect below the layer, in a binding or driver, is outside every proof:
the reported system's data-loss bug came from an unverified binding and not from
the verified core. The layer is a reused component only if its contract fits
more than one client.

## Check and recovery

Check **preservation** by running each operation, in its transaction form, on
recorded interleavings and crash points against its old form where one exists, by
checking the layer against its contract, and by confirming each unproved property
has its argument or its recorded drop. Crash-test what lies beneath the layer,
since no proof above reaches it. These are proposed checks, not results.

Check **improvement** by comparing the effort per operation before and after, and
by counting the arguments about interleavings and crash points that each
operation's check still needs. Falsifiers include an operation that needs another's
intermediate state, an operation whose check still reasons about a crash, a
layer whose cost exceeds what its clients save, and a failure found in a
component beneath the layer.

**Inverse/recovery.** Return an operation to carrying its own argument by moving
it off the layer, with its old form as the reference. Recovery is safe for as
long as the old form is kept and run for operations not yet retired. Removing the
layer once every operation depends on it is a redesign.

<a id="relations"></a>
## Relations

Targets without admitted entries are deliberately named, unlinked
alternatives.

| Type | Target | Condition and reason |
|---|---|---|
| `alternative-to` | Baseline: leave as is | The crash and concurrency argument is small and tight to one operation, or the layer costs more than it saves |
| `alternative-to` regroup | Keep concurrency and crash handling in each operation and check them jointly (unlinked) | Where the baseline holds the argument inside each operation, give the operations that share the storage one owner of it and compare the checks. If the scoped design has no such operations, record that structural fact rather than invent a pair |
| `alternative-to` | [Take concurrency out of the verified scope](entry-take-concurrency-out-of-the-verified-scope.md) | The requirement allows one entry at a time and the latency can be afforded, so the layer need not handle concurrency |
| `alternative-to` | [Delegate an obligation to a trusted component](entry-delegate-an-obligation-to-a-trusted-component.md) | A transactional store already exists and can be trusted as it stands, instead of a layer proved here |
| `composes-with` | [Verify in thin layers, one state view each](entry-verify-in-thin-layers-one-state-view-each.md) | The layers above the transaction layer can be split further, each with one view of the state |
| `composes-with` | [Give shared state a single writer](entry-single-writer.md) | The layer's concurrency may itself be arranged through one writer for each region of state |
| `inverse-of` | Move each operation's crash and concurrency argument back into the operation (unlinked) | The layer's contract cannot express what an operation needs, and the operation carries its own argument |

## Evidence

**Origin.** Adapted from CR's D4 design choice, carried as the synthesis's row
EK10.2 under joint verification scope. The routing predicate, the transaction-shape
and below-the-layer conditions, preconditions, near miss, cases and field
structure are our synthesis. They are not quotations or claims that the cited
authors endorsed this entry. No source code, diagram or long passage is
reproduced.

| Claim | Support and limits |
|---|---|
| DaisyNFS "isolates crash safety and concurrency reasoning to a transaction system … so that the rest of the file system can be verified with sequential reasoning"; the proof-to-code ratio is "20×" for the transaction system and about "2×" for the rest; liveness and deadlock-freedom of transactions are not proved | CR-A §5.2 and §3.6 (proportions) report Chajed et al. 2022 (R, a first-hand account of one system). CR-A's D4 row grades the evidence "Weak (one system)"; CR grades it "Moderate, one research group" |
| Putting crash recovery behind an atomic storage abstraction lets higher layers reason about a simpler disk, at the price of proving the lower layer's crash and recovery behaviour and its relation to the storage assumptions | CR-B's design-choice table reports FSCQ (Chen et al. 2015; Experience). CR's D4 row records the evidence as from one research group, so the DaisyNFS and FSCQ accounts are not counted as independent |
| FSCQ's async-write change touched about 1,000 infrastructure lines and over half the logging code and proofs, "with no changes above the preserved abstraction" | CR-B, on FSCQ (Chen et al. 2015, §§7.4, 8) |
| FSCQ's earlier layered language and compiler approach was abandoned because its specifications were difficult to express and use; crash conditions and separation over logical address spaces were material to the approach that succeeded | CR-B, on FSCQ. It is a counter-case: layering alone did not suffice |
| A bounded crash-testing study found an FSCQ data-loss bug caused by an optimisation in the unverified C–Haskell binding | CR-B (Mohan et al. 2018, via CrashMonkey/ACE §6.2). The result does not refute the verified core's theorem; it shows the boundary beneath the layer |
| In three verified distributed systems, defects sat at the interface between verified and other components: specifications, shims and tools | CR-A §2.4, reporting Fonseca et al. 2017 (M). It concerns distributed systems, not file systems; it is context for the below-the-layer condition, not corroboration of D4 |
| The `yes` routing answer, the transaction-shape condition, the notes-store and cache-warming cases | New synthesis |
| This catalogue form improves selection or transfer | Hypothesis only; no application or comparative result for this entry |

**Mining provenance.** Exact material used: the repository survey
`docs/research/compositional-reasoning.md`, §10.3 row D4; the underlying
`docs/research/compositional-reasoning-a.md`, §5.2 (the DaisyNFS and layer
entries), its §3.6 proportions passage, §2.4 and the D4 row of its design-choice
table; and `docs/research/compositional-reasoning-b.md`, its design-choice row on
crash recovery behind an atomic storage abstraction, its FSCQ and CrashMonkey
records and the passage after them. Access here is survey-mediated, with no fresh
read of Chajed et al., Chen et al. or Mohan et al. No primary text is quoted
beyond the surveys' short quotations.

**Lifecycle/trial rationale.** Active after seed admission. Untested, because no
actual application of this entry has been recorded. Known uses of this exact
entry: none. The reported file systems remain source evidence only.

**Admission record.** Author: the commissioned seed session
`seed-verified-layering-k169`. Admitter: the same session, acting under the
repository owner's scope grant for the seed catalogue (`strategy-catalogue-k29`).
Independence: **self-admitted**. The author and the admitter are one session, so
admission supplies no independent support. Rationale: the full entry was read
against the entry form. It is admitted apart from EK10.1 because it keeps
concurrency and crash recovery and confines them to a proved layer, where EK10.1
removes concurrency and drops guarantees; the two have different contracts,
prices and failure cases, and each names the other as an alternative. It is
admitted apart from EK10.5 because its layer is a component the operations sit
on, and EK10.5's transformer is a semantics-preserving change of a whole system.
The Boundary effect separates the argument from the operations, and the typed
regroup alternative is present. No `requirement` field is declared: the move
changes no consumer-visible promise, and a property the layer does not prove is
recorded as a preservation obligation, not as a dropped promise; if a published
liveness promise were affected, the branch would need the field and a repeat
admission. The cache-warming near miss tests the route's premise (interference),
and the small-store contrast tests the layer's cost (quality). The evidence
register holds the record.

**Revision record.** Substantive revision 1, the first admitted text. Consumers
identify this text by its enclosing VCS commit or export digest.

**Agent premise.** CR D4's agent-premise column, from CR-B: reusable automation
may cut the authoring of the layer's proof, but failure semantics still have to
be represented. That is a hypothesis for the trials. Whoever writes the proof, the
storage assumptions and the crash model are decisions about the world, and the
layers beneath the verified one are checked by tests or trusted, not by the
layer's proof.

## Examples

**Invented positive case.** In the notes store above, a journal layer offers
atomic multi-block transactions with isolation between concurrent transactions.
Its contract says what a crash leaves on disk, against the disk's stated
behaviour, and its recovery is proved against that contract. Create, rename and
append are rewritten as transactions, and each is checked as a sequential
function: path resolution and tree updates are argued without any other client or
any crash point. The record notes that transaction liveness is not proved, and
that the disk driver beneath the journal is in the trusted base and is
crash-tested. A later change to the journal's write ordering changes the layer
and leaves the operations' checks alone.

**Invented contrast.** An invented settings service has three operations on a
small file, and the crash requirement is that the file is either the old or the
new version. A transaction layer with a proved recovery would cost far more than
the three operations' checks together, and a trusted, atomic file replacement
already exists in the platform. Unlike the near miss, the property does depend on
crash interference. The cost condition fails instead (quality): the layer is more
work than the whole of what sits above it. State the atomic-replace assumption
and delegate the obligation.
