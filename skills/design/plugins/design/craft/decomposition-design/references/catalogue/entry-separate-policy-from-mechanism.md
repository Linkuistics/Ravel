---
id: separate-policy-from-mechanism
substantive-revision: 1
title: Separate policy from mechanism (the mechanism says what can be done, the policy what should)
kind: re-conception
entanglements: [shared-decision]
origin: adapted
lifecycle: active
trial: untested
admission: self-admitted
aliases: [policy/mechanism separation]
conditional: [transition, checkability]
---

# Separate policy from mechanism

Adapted from row C5 of the combined decomposition-moves survey (DM:
`docs/research/decomposition-moves.md` in the Grove repository), which the
synthesis carries as row EK1.5. The cases below are invented; they are neither
executions nor results. Selection comes first: read the route, its
preconditions and the near miss before the application. The [guide](guide.md)
owns the vocabulary, questions and counter-move rules this entry answers to.

A mechanism has choices built into it: which request to serve next, whether to
retry, how long to keep something. The move splits the component in two. The
mechanism states what can be done, as operations and the facts needed to
choose among them; a separate policy decides what should be done, and the
mechanism consults it when a choice is due. In Lampson's wording, via the
survey, "The mechanism is what the system can do… and the policy is what the
system should do" (Lampson 2020, via DM-A).

## Selection

**Entanglement.** The choices a mechanism makes are welded into how it works.
Changing a retention rule means changing the storage engine; supporting a
second customer's retry rule means a branch inside the job runner; a test of
the runner's mechanics must also exercise its current rule. Everyone who
depends on the mechanism shares its one policy, and every policy change is a
change to the mechanism and to everything that must be rechecked with it.

### Route: shared-decision

**Choose when:** A mechanism embeds a policy choice that must vary
independently of the mechanism, because several policies are needed or the
policy changes on its own schedule; the mechanism can state what can be done
as operations and the facts a policy needs, without exposing its internals;
and the mechanism can consult a separate policy owner each time a choice is
due within the mechanism's latency and availability bounds. Check [the
preconditions](#conditions), especially the consultation-bound condition and
the arbitration condition.

**Predicate origin:** adapted. **Evidence:** [Evidence](#evidence), mechanism
claim. The separation and its definition are via DM C5 (Levin et al. 1975,
abstract only; Lampson 2020); the consultation-bound and arbitration
conditions come from the same row's failure column (Heiser & Elphinstone
2016).

**Routing answer:** yes.
**Question revision:** 2.
**Routing rationale:** the `shared-decision` question asks whether all
affected parties can consult one runtime decision owner within the required
latency and availability bounds. The separated policy is that owner: the
mechanism consults it whenever a choice is due, at the mechanism's own rate.
The source's counter-case is exactly a consultation that could not meet its
bound: every attempt to export an operating-system kernel's scheduling policy
to user level failed, "generally due to intolerable overheads" (Heiser &
Elphinstone 2016, via DM-A). Where evidence shows the bound cannot be met, the
move is unavailable, and the `no` stream's alternatives apply, including
keeping the policy in the mechanism. Reading the separation as runtime
consultation is our synthesis.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

**Boundary effect:** separates. A choice and the mechanism that acts on it,
now under one owner, become two units, so the current-unit regroup alternative
is owed: keep the policy in the mechanism, which is the source's own
counter-move for scheduling, and compare.

<a id="conditions"></a>
### Conditions and route scope

The route above is this entry's only tag; every condition applies to it.

**Signals:**

- `shared-decision`: a request to change a rule, such as an ordering,
  retention or retry rule, is a change to the mechanism's code.
- `shared-decision`: branches keyed on a customer, tenant or deployment select
  different rules inside one mechanism.
- `shared-decision`: a mechanism's tests must fix its current rule in order to
  check its mechanics, and change whenever the rule changes.

| Precondition | Type | Evidence needed; enabling work if absent |
|---|---|---|
| The policy choice can be named, with the point in the mechanism where it is made | Well-formedness | List each choice point and what is chosen there. A choice that is made everywhere in the mechanism is not yet one policy |
| The mechanism can state what can be done, and the facts needed to choose, without exposing its internals | Well-formedness | Write the choice point's inputs and options as an interface. If a policy would need the mechanism's internal state, see the arbitration condition |
| Several policies are needed, or the policy changes on its own schedule | Quality | Name the policies or the change history. A single rule nobody wants to vary buys nothing from separation; see the contrast |
| The mechanism can consult the policy within its latency and availability bounds at the rate choices are due | Quality | Estimate the choice rate and the consultation cost against the bound. Scheduling at kernel rate is the source's failure case (Heiser & Elphinstone 2016, via DM C5) |
| The policy can decide from what the mechanism exposes, without arbitrating resources the mechanism alone can see | Well-formedness | If the policy must weigh competing users of a resource using state only the mechanism holds, the source records that such a policy stays in the mechanism (DM C5) |
| Behaviour under the current policy is preserved | Preservation | Run the mechanism with the current rule expressed as the separated policy and compare outcomes on the same inputs |
| The owners of the mechanism and of each policy are named, and the change is authorised | Authority | Policy owners may differ from the mechanism's owner; name who may change each |

**Contraindications and alternatives.** If the consultation cannot meet the
mechanism's bounds, keep the policy in the mechanism (the survey's regroup,
EK9.8, which is recorded as a disposition and not as an entry: this entry's
consultation-bound and arbitration conditions carry it); L4 kept scheduling in
the kernel for twenty years of deployment (DM C5). If the policy must
arbitrate a resource using state only the mechanism holds, it stays there. If users need a capability
the mechanism hides rather than a choice they can replace, [open the
implementation](entry-open-the-implementation.md) or, following Lampson's
"Don't hide power" (via DM-A), expose the capability. If the upper part adds
capability rather than choosing among the mechanism's options, [build it on
the simpler mechanism](entry-build-on-the-simpler-mechanism.md).

**Near miss.** A connection pool decides which waiting request gets the next
free connection. A designer extracts that choice into a pluggable
"fairness policy" that the pool calls on every release. But a fair choice
needs the pool's view of every waiter's age, priority and held connections,
so the policy interface grows until it exposes the pool's internals, and each
release waits on the call. The distinguishing fact is the arbitration
condition: the policy arbitrates a shared resource using state only the
mechanism holds. Keep the choice in the pool, and offer a small set of
configured behaviours if some variation is needed.

**Forces.** Policies become replaceable and can be owned, changed and checked
apart from the mechanism, and the mechanism's checks no longer fix one rule.
The costs are the consultation's latency and failure modes, an interface that
must carry the facts a policy needs, and the lost ability to arbitrate inside
the mechanism. The policy's freedom is lost again when it has to move back.
(DM C5; DM-A's regrouping cases)

## Application

1. The designer lists the mechanism's choice points and, for each, what is
   chosen and from what facts.
2. The designer estimates how often each choice is due and whether a
   consultation can meet the mechanism's bounds at that rate. A choice point
   that cannot stays in the mechanism.
3. The designer writes the policy interface for the remaining choice points:
   the options, the facts offered and the answer expected.
4. Express the current rule as the first policy behind that interface, and
   compare the mechanism's behaviour with the embedded rule on the same
   inputs.
5. Remove the embedded rule, then add further policies as they are needed.

**Transition (conditional field).** For an existing system, the current rule
becomes the default policy, so the mechanism's consumers see no change. New
policies are added beside it and selected explicitly. The supported stopping
state is the mechanism with its default policy separated. Any choice point
the consultation cannot serve stays embedded, and that is recorded rather than
hidden.

## Result

**Contracts.** The mechanism's contract states what it can do, its choice
points and what it expects from a policy at each. Each policy's contract
states the choices it makes and from which facts. The composition's behaviour
is the mechanism under the selected policy.

**Preserved obligations.** Preserve the mechanism's observable behaviour under
the current rule, and every outcome consumers could observe, including timing
where a bound is stated.

| Obligation | Disposition and discharger | Check |
|---|---|---|
| Carry out the operations | Unchanged in the mechanism | The mechanism's existing checks, run under a fixed test policy |
| Decide what should be done at each choice point | Moved to the policy | Checks of each policy against its choices |
| Consult the policy within the mechanism's bounds, and act when the policy is unavailable | Introduced for the mechanism | A measurement of consultation cost and a test with the policy unavailable |
| Offer the facts a policy needs at each choice point | Introduced for the mechanism, as its policy interface | Each policy builds against the interface alone |
| Reproduce the current rule | Moved to the default policy | Behaviour comparison with the embedded rule on the same inputs |

**Costs and failure modes.** The consultation adds latency and a failure mode
the embedded rule did not have. A policy interface that keeps growing is a
sign the policy needs the mechanism's internals. A policy that must arbitrate
inside the mechanism cannot be separated at acceptable cost.

## Check and recovery

Check **preservation** by running the mechanism under the default policy and
under the embedded rule on the same inputs, including load at the rate
choices are due. These are proposed checks, not results.

Check **improvement** by adding a second policy without changing the
mechanism, and by checking the mechanism's mechanics under a fixed test
policy. Falsifiers include a second policy that needs a mechanism change, a
consultation that misses the bound, and a policy interface that exposes the
mechanism's internals.

**Verification benefit (conditional field).** The local properties are the
mechanism's mechanics, checked under a fixed test policy, and each policy's
choices, checked against its interface alone. The composition's behaviour
under a given policy, including consultation timing and the policy's
unavailability, remains a joint obligation. No joint-extent counts or savings
have been measured for this invented case.

**Inverse/recovery.** Move the policy back into the mechanism, keeping the
default rule. Before any second policy exists, this reverts the change
without effect. Afterwards, each extra policy either becomes an embedded
branch or is withdrawn, which its users must accept.

## Relations

Targets without admitted entries are deliberately named, unlinked alternatives.

| Type | Target | Condition and reason |
|---|---|---|
| `alternative-to` | [Build on the simpler mechanism](entry-build-on-the-simpler-mechanism.md) | The upper part adds capability rather than choosing among the mechanism's options |
| `alternative-to` | [Open the implementation](entry-open-the-implementation.md) | Users need to choose how the mechanism works, and a characteristic of that choice leaks into their behaviour |
| `alternative-to` | [Move a decision into its scope of control](entry-move-a-decision-into-its-scope-of-control.md) | Callers act on the mechanism's result themselves, rather than the mechanism needing a replaceable choice |
| `alternative-to` | Baseline: leave as is | One rule serves every user and does not change on its own schedule |
| `alternative-to` regroup | Keep the policy in the mechanism (no entry; stop exporting a policy whose boundary costs too much, EK9.8, is carried by this entry's conditions) | The consultation cannot meet the mechanism's bounds, or the policy arbitrates using the mechanism's internal state |
| `inverse-of` | Fold the policy back into the mechanism (no entry; EK9.8) | The separated policy cost more than its freedom was worth; structural only |

## Evidence

**Origin.** Adapted from the combined research's C5 transformation. The
routing predicate, preconditions, near miss, cases and field structure are our
synthesis. They are not quotations or claims that the cited authors endorsed
this entry. No source code, diagram or long passage is reproduced.

| Claim | Support and limits |
|---|---|
| Separate policy from mechanism: the mechanism exposes what can be done, the policy decides what should be done, and policies become replaceable | DM C5 and DM-A row 5 and its move list report Levin et al. 1975 (the Hydra paper, read as an abstract only) and Lampson 2020 (R/A), the source of the quoted definition. One survey only |
| Policy that arbitrates resources stays in the mechanism, and performance is the cost | DM C5's cost column; the survey gives no case beyond L4 |
| Every attempt to export an operating-system kernel's scheduling policy to user level failed, generally because of overheads; L4 kept scheduling in the kernel | DM C5 and DM-A §2.3, §2.4 and §4.6 report Heiser & Elphinstone 2016 (R, twenty years of research and deployment). One system family |
| Lampson's "Don't hide power" and "leave it to the client" | DM-A §1.6 ("Don't hide power") and §3.4 ("leave it to the client"), Lampson 1983 (R/A); cited here only as the alternative of exposing a capability |
| A unit can be split into a part that interprets parameters and a part that implements, so that variation becomes data | The SEI report's Raise the Abstraction Level (§6.3.3, full): "The parameters can be as simple as values for variables or as complex as statements in a specialized language that are subsequently interpreted."; afterwards "Changes to B can be reflected in different parameters being passed to A that A is already equipped to handle.", and the transformation is a split into a part that interprets the parameters and a part that implements A. Kerievsky's Replace Implicit Language with Interpreter (online summary) takes the interpreted form. Via the catalogue-moves register, CM-10 (A). Supports the mechanism for the interpreted form: by our reading the parameter is a policy the mechanism consults, owned by the caller that passes it. Value parameters that A "is already equipped to handle" choose only among options the mechanism already has; by our reading they are the near miss's small set of configured behaviours, not a replaceable policy. **No alias:** the SEI name covers both forms |
| Late binding costs more, and too many binding choices impede change | Cervantes & Kazman, on the deferred-binding tactics this move enables: "putting the mechanisms in place to facilitate that late binding tends to be more expensive." and "Do not introduce so many binding choices that change is impeded because the dependencies among the choices are complex and unknown." (3rd-ed. slides; summary). Via the catalogue-moves register, CM-10 (A). Supports the Forces' interface cost and the baseline alternative for one rule |
| A general mechanism, the specific actions that use it and a grouping policy are separated, so that each is implemented without understanding the others | Ousterhout's undo example, which by the register's account splits three ways, into the general mechanism, the specific actions and the grouping policy: "Each of these categories can be implemented without any understanding of the other categories." (chapter 6 in the author's open extract; full access to the extract, by OCR; the book not read). Via the catalogue-forces register, CF-06 (A: the author's argument and classroom experience). Supports, for that one example, the Forces' claim that a policy can be owned and changed apart from the mechanism; it says nothing of replacing a policy or of checking. The record does not say how the grouping policy reaches the mechanism and names no second policy, so it shows neither the route's consultation clause nor its several-policies clause, which stay this entry's own. **No alias.** The rest of CF-06, an interface shaped by one caller, is admitted as [generalising an interface shaped by one caller](entry-generalise-an-interface-shaped-by-one-caller.md), where the caller calls the provider and the provider consults nothing |
| Reading the separation as runtime consultation, the `yes` routing answer, the consultation-bound condition's general form, the connection-pool near miss and the cases | New synthesis. The survey's evidence for the bound is one kernel-scheduling case; its general form is an extrapolation |
| This catalogue form improves selection or transfer | Hypothesis only; no application or comparative result for this entry |

**Mining provenance.** Exact material used: the repository survey
`docs/research/decomposition-moves.md` §8.1 row C5; and the underlying survey
`docs/research/decomposition-moves-a.md` row 5 of its move table, its move
list (§2.2) quoting Lampson 2020, the §2.3 regrouping list, the §2.4
failed-decomposition table, the §4.6 signal table, and §1.6 and §3.4 on
Lampson 1983. Access is survey-mediated, not a fresh primary-source read; the
Hydra paper was read by the survey as an abstract only. No primary text is quoted beyond the survey's short quotations.

The catalogue-moves merge used `docs/research/catalogue-moves-a.md` CM-10, §1
(access and licences) and §5.1. Its access was full for the SEI report and
HaRe, and summary for Kerievsky's online entry and Cervantes & Kazman's
slides. The quotations are the register's, which it checked against its saved
source texts; the report and the books are summarise-only, so nothing here
adapts their wording. No catalogue source states an inverse, a transition or
what the move preserves, so the entry's own fields stand. The ten
deferred-binding tactics the SEI report lists as enabled are §5.1's
binding-time facets, for `moves-unmapped-and-screened`. HaRe's Generalise a
definition is not evidence here: by our reading it is Fowler's Parameterize
Function at the scale of one definition, CM-11's (`moves-variation`).

The catalogue-forces merge used `docs/research/catalogue-forces-a.md` CF-06
and §1 (access and licences). Its access was full for chapter 6 in the
author's open extract of Ousterhout's book, read by OCR of an image file;
the book was not read. The extract is summarise-only, the quotation is the
register's, which it checked against its saved source text, and nothing here
adapts its wording. The register proposes the undo example as a worked
source for this entry and nothing else for it. The sources that CF-06 lists
without a quotation, Parnas 1979, Lakos and TRIZ's universality principle,
support no field here.

**Lifecycle/trial rationale.** Active after seed admission; untested because no
actual application of this entry has been recorded. Known uses of this exact
entry: none. The source-reported kernel cases remain source evidence only.

**Admission record.** Author: the commissioned seed session
`seed-policy-and-layering-k146`. Admitter: the same session, acting under the
repository owner's scope grant for the seed catalogue (`strategy-catalogue-k29`).
Independence: **self-admitted** — author and admitter are one session, so
admission supplies no independent support. Rationale: the full entry was read
against the entry form; the `yes` answer follows because the separated policy
is a runtime owner the mechanism consults, and the source's counter-case is a
consultation that missed its bound; the connection-pool near miss tests the
arbitration condition (well-formedness), distinct from the contrast's
several-policies condition (quality). The evidence register holds the record.

**Revision record.** Substantive revision 1, the first admitted text. Consumers
identify this text by its enclosing VCS commit or export digest. An editorial
change by `seed-boundary-consolidation-k167` replaced the pointer to a later
seed's EK9.8 entry with the recorded disposition that no such entry is admitted
and that this entry's consultation-bound and arbitration conditions carry it; no
claim changed. An editorial change by `responsibility-placement-merges-k226`
merged the catalogue-moves register's CM-10 as evidence, with no alias. No
claim changed. An editorial change by `forces-general-mechanism-k272` merged
the undo example of the catalogue-forces register's CF-06 as evidence for the
Forces, for that one example, with no alias, route or relation, and linked
the entry admitted for the rest of CF-06. No claim changed.

**Agent premise.** The human-era premise is that separate policies let
different people change rules without touching, or understanding, the
mechanism. An agent that can read and edit the whole mechanism may find an
embedded rule as easy to change as a separate policy, which would weaken the
benefit for change; a separate policy may still narrow what must be rechecked
after a rule change. Both are hypotheses for the trials. The consultation cost
is a machine cost and is unchanged by who writes the code.

## Examples

**Invented positive case.** A batch system's job runner retries a failed job
three times, one minute apart. A reporting team needs no retries, because a
late report is worse than a missing one, and an import team needs retries
over an hour. Failures arrive at most a few times a minute, so consulting a
policy per failure is cheap against the runner's bounds. Give the runner a
retry-policy interface (the job's type, attempt count and last error in; retry
at a time, or give up, out), express the current rule as the default policy,
and add the two teams' policies beside it.

**Invented contrast.** A message archive deletes messages older than seven
years in a nightly sweep, and a designer proposes a pluggable retention
policy. One consultation per message per night is cheap, and the policy needs
only the message's age. But there is one rule, every user of the archive is
bound by it, nobody has asked for another, and it has never changed. Unlike
the near miss, the separation is well formed; the several-policies condition
fails. Leave the rule in the sweep.
