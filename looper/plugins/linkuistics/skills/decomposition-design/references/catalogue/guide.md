# Decomposition catalogue guide

The catalogue helps a designer choose a transformation for an observed
entanglement or a missing decision. It supplies conditional alternatives and
their resulting contracts. The redesign process that calls it owns choice,
application, judgement and campaign bounds. An entry's presence is neither a
recommendation to apply it nor evidence that it improves a system.

This guide owns the selection procedure, the fixed vocabulary, the routing
questions and their answer meanings, the shared fallback text and the
maintenance rules. Entries own their identity, per-kind predicates and routing
answers, boundary effect, transformation, obligations, evidence and typed
relations. Generated navigation owns nothing: it projects the text of these two
sources exactly and links to them.

The method is new synthesis and its effectiveness is untested. Its design
record is `docs/specs/decomposition-catalogue.md` in the Grove repository.

## Resources and addressing

Every resource lives in this one flat directory and is addressed by a stable
name:

| Resource | Name | Loaded |
|---|---|---|
| This guide | `guide.md` | When the catalogue is used |
| Fixed index: twelve definitions and kind-start links | `index.md` | By default, as the entry point |
| Kind-start card: one question, answer meanings, fallback | `kind-<key>.md` | When that kind is inspected |
| Full entry | `entry-<id>.md` | One full read (F) |
| Exact-key card or notice | `key-<id-or-alias>.md` | One routing read (R) |
| One-result stream card | `card-<cursor>.md` | One routing read (R) |
| Opt-in lookup: signal, inventory and relation stream starts | `lookup.md` | Only when deliberately requested; never by default |

A missing `key-<name>.md` is the charged empty notice for an unknown key. There
is no free-text search adapter: use the one-entry cards or known identities.
Uncapped grep, filename listings and all-entry search output are outside the
bounded procedure. A cap breach ends the bounded-retrieval claim for that
iteration and is recorded, not concealed.

## Vocabulary

Classify an instance as "changing/checking X requires Y because of Z", or state
the missing decision and the scenario it blocks. Choose the primary key by the
reason for the current concern, then any secondary keys with their different
reasons. Classification is many-to-many. If two readers disagree, retain both
rationales and inspect their discriminating fact; do not settle by vote or
invent a broader key. If none fits, record **unmapped**, retain the instance and
return a design or research question. Unmapped is a result, not a thirteenth
kind. Reader consistency is untested.

<!-- catalogue:vocabulary -->
| Key | Classify here when… | Distinguish from… |
|---|---|---|
| `shared-decision` | Several parties must know the same changeable policy, formula or representation | Similar code with independent reasons to change; do not merge by spelling |
| `split-invariant` | State or operations that can violate one invariant span owners | Merely communicating; name the shared invariant |
| `step-coordination` | Correct operations require ordering/agreement between owners | An invariant alone; tag both if its discharge creates the ordering |
| `logic-effects` | Checking/changing a calculation requires I/O, time, lifetime or effect context | An inherently atomic action whose state cannot be read and acted on separately |
| `caller-obligation` | Callers reconstruct checks, cleanup, policy or sequencing an interface exposes | A necessary, explicit client choice; visibility alone is not excess burden |
| `dependency-tangle` | Cycles, hidden inputs or dependency direction prevent a candidate boundary | An ordinary dependency already discharged by a contract |
| `implicit-composition` | Parts exist but their precedence, interaction or failure composition is unstated | `missing-decision` for an absent local owner/contract; both can apply |
| `requirement-coupling` | A required guarantee itself forces the coupling | An incidental implementation choice that can change under the same promise |
| `over-split` | Connections impose more knowledge/coordination than the boundaries hide | Several units that must coordinate for a justified isolation or scaling need |
| `joint-verification` | A named property requires broad assumptions, state or interleavings together | Large source volume without a stated joint checking obligation |
| `transition-obstacle` | State, consumers, compatibility or oracle gaps obstruct reaching the target | A target-only problem with no transition claim |
| `missing-decision` | A necessary owner, guarantee or failure rule is absent | A known but costly or contradictory decision; `implicit-composition` when the absent decision is how existing parts compose, and both can apply; describe the omission scenario |
<!-- /catalogue:vocabulary -->

## Routing questions

Each kind has one fixed question. Its factual answers are exactly `yes` (the
fact holds) and `no` (evidence establishes its negation). `unknown` is the
reader's evidence state, not a third fact; a disputed answer is unknown. Record
the scenario and supporting evidence before using an answer. The questions are
new synthesis, not validated discriminators. The key identifies the question;
its revision changes when its meaning changes.

<!-- catalogue:questions -->
| Key | Revision | Question | Observe in the campaign |
|---|---:|---|---|
| `shared-decision` | 2 | Can all affected parties consult one runtime decision owner within the required latency and availability bounds? | Consumers, bounds and failure traces |
| `split-invariant` | 2 | Can one owner serialize all invariant-threatening operations within the required resource bounds? | Writers, invariant and serialisation feasibility |
| `step-coordination` | 1 | Is ordering or agreement required by the external promise? | Promise and failing out-of-order scenario |
| `logic-effects` | 1 | Can the decision be expressed as values executed under a separate freshness/failure contract? | Inputs, result meaning and observation contract |
| `caller-obligation` | 1 | Do callers duplicate an execution or recovery protocol? | Caller traces and protocol owner |
| `dependency-tangle` | 1 | Does the obstructing dependency participate in a cycle? | Scoped dependency path, including hidden inputs |
| `implicit-composition` | 2 | Does the required composition need a shared mutable state owner? | State, overlap, failure and lifetime scenarios |
| `requirement-coupling` | 2 | Does the coupling arise from a promised atomic result across independently failing parties? | Promise, failure boundaries and counterexample trace |
| `over-split` | 1 | Do current units share one changeable decision or invariant? | Shared decision/invariant and change scenario |
| `joint-verification` | 1 | Does the named property depend on interference between state owners? | Property scope, owners and disturbing operations |
| `transition-obstacle` | 1 | Must externally held state or consumers move to reach the target? | State/consumer inventory and target contract |
| `missing-decision` | 1 | Does the missing decision concern composition between parties? | Omission scenario and affected parties |
<!-- /catalogue:questions -->

<!-- catalogue:answers -->
- **yes** — the fact holds, with the recorded scenario and evidence. Read the
  yes stream: entries whose route accepts `yes` or `either`.
- **no** — evidence establishes the negation. Read the no stream: entries whose
  route accepts `no` or `either`.
- **unknown** — the evidence does not settle the fact, or readers dispute it.
  Read the unknown stream: the union of both, each entry once.

An entry's routing answer is a necessary retrieval condition, never a
sufficient applicability test. Being outside a stream means only "outside this
answer scope under the recorded implication"; it is not a rejection.
<!-- /catalogue:answers -->

## Shared fallback text

Every predicate card, including an empty one, carries this text verbatim. There
is no per-kind claim that regrouping or replacement is impossible; only a
campaign with case evidence can reach that disposition.

<!-- catalogue:fallback -->
> Keep the unchanged baseline available. Consider regrouping current units and
> replacement delivery under the counter-move contract. Unknown facts retain
> alternatives; missing evidence does not establish inapplicability. At a bound,
> return unresolved choices and unread scope. No candidate, unmapped, and no
> change are valid outputs; none certifies campaign success.
<!-- /catalogue:fallback -->

## Selection procedure

The calling process owns one persistent comparison record for the iteration.
Before any read it declares finite allowances: **R** routing reads, **F** full
reads and **N** challenger registrations, alongside its general work limit.
A lookup, including a delegated one, returns an update to that same record and
opens no second candidate set. Run lookups one at a time; the record's writer
incorporates each return before the next call.

1. **Resume the record.** Restate the concern and scope. Read `index.md` and
   the kind-start card of the next plausible kind, in the record's order.
   A known key needs no index read.
2. **Answer the question.** Check the classification evidence against the
   answer before following a stream. A contradiction returns to
   classification; never use a contradicting answer to exclude entries.
   Record the question key, revision, answer and evidence.
3. **Expose one result, then close the owed family.** A card is a nomination,
   not a fit verdict. Read its Boundary effect. If the mechanism separates a
   responsibility currently under one owner, the family owes the current-unit
   regroup counter-move; an unknown effect owes it conservatively. Name the
   baseline units and the shared decision, invariant or protocol, then
   nominate the planned regroup contracts (normally one per separating
   mechanism), instantiating the entry's `regroup` relation where relevant.
   Record the nomination rationale and the searched and unsearched groupings.
   A known conflict with a required promise defeats a nomination; unknown
   feasibility does not. For an existing system, the mechanism and each
   nominated regroup owe their deliveries: modification, bounded-component
   replacement and whole-system replacement. Only a scope fact (no existing
   implementation, no current pair, proven route identity) removes a
   reservation; an unknown never does. Close this owed set before the first
   full qualification read in the family.
4. **Fund the whole family, or stop.** Before any member is qualified, keep
   registered plus unfilled reservations within N, and allocate R, F and
   general work by cost dimension (local contracts, evidence acquisition and
   the non-author scope challenge included). Allocate judgement attempts
   within the campaign's remaining limit: one for each member's possible
   submission, one for any baseline check the boundary needs, and one for the
   closing refresh. The scope challenge is work, not an attempt. Carried
   campaign gaps are allocated and resolved before any discretionary family,
   and an opened required family finishes before another opens. If the
   family cannot be funded, return **capacity-incomplete** before qualifying
   any member, preserving the nominations and spend. An N reservation is
   released only before registration, on recorded scoped evidence. An
   allocated attempt is released unspent when its member is disposed of
   without a submission, and the refresh's when the boundary closes on a
   judgement that already postdates all its comparison work. Spent attempts
   are never refunded. At full capacity, return the card's cursor as unread
   scope.
5. **Register, then read the full entry.** Register the option under N before
   reading `entry-<id>.md` (one F). Read its preconditions, contrast, evidence
   and conditional fields before accepting or rejecting it. A linked
   counter-move gets the same full read before acceptance or rejection.
6. **Qualify by tag and case.** Evaluate that tag's complete predicate and
   typed preconditions as satisfied, failed or unknown. A failure under one tag
   does not reject the entry under another. An unknown well-formedness,
   preservation or authority condition prevents applicability; a quality-only
   unknown can make it a bounded probe. Missing prerequisites return enabling
   work, not recursive application.
7. **Continue or return.** Once the opened family's required work is funded,
   follow the card's next cursor, a named target, or the next plausible kind,
   within the declared extent and until an allowance is exhausted. Return the
   whole bounded comparison: baseline, registered variants and dispositions,
   the closed owed set, reservations and capacity gaps, deferred and unread
   scope, unknowns, costs, checks and recovery. No match, unmapped, no change
   and an evidence gap are valid results, not success.

The catalogue contract's finite-scope and capacity rules (`#counter-scope` and
"Capacity and required comparisons" in `docs/specs/decomposition-catalogue.md`)
are the full account; this procedure is their operational order.

Rejection, withdrawal and deferral never refund N. Rereads spend R or F again.
Card order is identity order, not a ranking.

<a id="bounded-probe-limits"></a>
### Bounded probe limits

A quality-only unknown is a candidate for the owning campaign's funded bounded
probe, with no asserted benefit or general-use verdict. Full well-formedness,
preservation and authority qualify first and, with transition, at every exposed
stage. Before any probe, declare its baseline, workload, observation period,
metrics and required limits in the comparison record. This shared declaration
applies to every entry's probe, including entries whose Quality rows do not
repeat it. Each entry owns its problem metrics and required quality limits;
qualify them under that entry's Quality conditions. The process owns campaign spending
and exposure limits: `decomposition-design`
references/evidence.md, **Investment: authorisation and verdict**, requires the
observation and safe stopping response themselves to fit remaining ceilings,
under campaign/resource-owner authority. For live exposure, its
references/existing-system.md, **Transition: state, consumers, cutover, recovery,
retirement**, **Cutover and exposure** row and irreversible-boundary paragraph
supply operational cutover authority; affected published outcomes still need
their contract-owner decisions. **Design the destination and the route
separately**, **Kept states**, supplies the stopping-state record and advance
exposure/recovery evidence. These are existing process duties, not an exposure
grant from the catalogue. Further live-exposure/funding policy remains unsettled
in docs/specs/decomposition-process.md, **One-off investment and recurring
burden**; no reservation or quality unknown grants an exception.

### Counter-moves

**Regrouping** combines units present in the comparison baseline so one owner
can discharge their shared decision, invariant or protocol; it is an
`alternative-to` candidate. Recombining units a proposed split would create is
an `inverse-of` recovery, not this alternative. An entry whose Boundary effect
separates a baseline responsibility owes an `alternative-to` relation typed
with the `regroup` role (its type cell reads `` `alternative-to` regroup ``),
or a scoped reason there is no current grouping to change. The role, not the
target's spelling or link, marks the counter-move, so linking an admitted
regroup entry keeps it; an untyped `alternative-to` whose target reads
"Regroup…" is refused as ambiguous. Cards project those relations with their
conditions.

**Replacement** rebuilds an implementation behind a specified contract. It is a
delivery facet of a mechanism, not a mechanism: each mechanism-plus-delivery
variant registers separately. For an existing system, modification,
bounded-component replacement and whole-system replacement for each nominated
mechanism and regroup are reserved under step 3 before qualification.

## Entry form

An entry is Markdown with a small header:

| Field | Meaning |
|---|---|
| `id` | Stable descriptive slug, never reused |
| `substantive-revision` | Incremented when a material claim changes |
| `title` | Action and established name |
| `kind` | `redraw`, `enabling`, `re-conception`, `requirement`, `inverse` or `process` |
| `entanglements` | Vocabulary keys; each has its own route section |
| `origin` | `adapted`, `practice-derived` or `new-synthesis` |
| `lifecycle` | `candidate`, `active`, `deprecated` or `superseded` |
| `trial` | `untested` or `exercised`; exposure only |
| `admission` | `independent`, `self-admitted`, `unknown` or `pending` |
| `aliases` | Former names and established alternatives; optional |
| `conditional` | Conditional fields the entry carries; see below. Optional when none applies |

The body has the sections **Selection** (entanglement statement, one
`### Route: <key>` per tag with `Choose when`, `Predicate origin`, `Evidence`,
`Routing answer`, `Question revision`, `Routing rationale`, `Origin`,
`Evidence`; `Boundary effect`; signals; typed preconditions; contraindications
with alternatives; near miss; forces), **Application**, **Result**, **Check and
recovery**, **Relations**, **Evidence** and **Examples**. Each signal is a list
item starting with the vocabulary key it can indicate. Precondition types are
well-formedness, preservation, quality and authority; unknown is distinct from
satisfied and failed.

**Conditional fields** are declared in the `conditional` header and each opens
a paragraph with its marker. The check refuses a declaration without its
paragraph, a marker without its declaration, and a missing declaration that the
header determines. Whether the prose meets the contract remains admission's
semantic read. Kind does not decide whether a promise changes: an entry whose
application can stop a provider delivering a published outcome records that
outcome as dropped, not moved or preserved, even when every known consumer's
need survives.

| Declaration | Marker | Mandatory when |
|---|---|---|
| `transition` | `**Transition (conditional field).**` | Existing state, live exposure or consumers outside the change |
| `replacement` | `**Replacement (conditional field).**` | The entry prescribes replacement |
| `checkability` | `**Verification benefit (conditional field).**` | A check is claimed to become narrower or independent |
| `requirement` | `**Requirement change (conditional field).**` | `kind: requirement` (checked); also any route or branch of another kind that drops a published promise, scoped to that branch (admission's read) |
| `process` | `**Process contract (conditional field).**` | `kind: process` (checked) |
| `retirement` | `**Retirement (conditional field).**` | `lifecycle: deprecated` or `superseded` (checked); a superseded entry links its replacement identity |

**Admission independence** has one value, stated twice and checked equal: the
header's `admission`, which cards project, and the Evidence admission record's
`Independence: **<value>**`, which carries admitter, scope grant and rationale
beside it.

**Relations** are a table of type, target and condition. A target with an
admitted entry is linked; a named alternative without one stays unlinked. A
candidate or retired target is linked through its exact-key notice
`key-<id>.md` and labelled with its lifecycle in the target cell, as
`(candidate)`, `(deprecated)` or `(superseded)`, never linked to its entry
file. `requires` relations may not form a cycle; a
deliberately inseparable composite is its own entry.

Lifecycle and trial exposure are independent. A candidate lacks completed
admission and is reachable only by exact key, as a labelled notice. Ordinary
streams contain only active entries. `exercised` means an actual application
record exists for this substantive revision; it is not success.

## Maintenance

Only the repository's authorised catalogue maintainer admits entries, changes
lifecycle, revises the vocabulary or questions, or distils feedback. Anyone may
propose a candidate or send an application note.

- **Regenerate after every change.** From the Grove repository root:
  `cargo run -q -p decomposition-catalogue --bin catalogue -- generate`, then
  `… -- check`. The check fails when any view disagrees with the guide or
  entries, and when an entry's header and route sections disagree.
- **A material claim change** increments `substantive-revision`, sets `trial:
  untested`, returns the entry to `candidate` and repeats full admission.
- **A semantic question change** increments that question's revision; every
  entry with a dependent route advances its substantive revision and repeats
  admission.
- **Admission** reads the whole entry against the entry form, checks each tag's
  predicate and answer implication (including `either` and unknown
  membership), and checks one near miss. Record admitter, independence and
  rationale in the entry's Evidence and in the evidence register.
- **Evidence stays outside the loadable references.** Application notes,
  revision mappings and mining dispositions go to `docs/catalogue-evidence/` in
  the Grove repository. Reserved trial-system cases never enter examples, near
  misses or contraindications.
- **Retirement keeps the identity findable** through its key notice; a
  superseded entry names its replacement.
