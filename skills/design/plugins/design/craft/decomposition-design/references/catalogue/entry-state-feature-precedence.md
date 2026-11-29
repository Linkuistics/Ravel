---
id: state-feature-precedence
substantive-revision: 3
title: Compose features by explicit precedence
kind: re-conception
entanglements: [implicit-composition]
origin: adapted
lifecycle: active
trial: untested
admission: self-admitted
aliases: [compose by explicit precedence, feature precedence, explicit precedence, feature composition order]
conditional: [transition, requirement]
---

# Compose features by explicit precedence

Adapted from row C56 of the combined decomposition-moves survey (DM:
`docs/research/decomposition-moves.md` in the Grove repository), with the
feature-interaction findings of the compositional-reasoning survey (CR:
`docs/research/compositional-reasoning.md`). The synthesis carries it as row
EK7.3. The cases below are invented; they are neither executions nor results.
Selection comes first: read the route, its preconditions and the near miss
before the application. The [guide](guide.md) owns the vocabulary, questions
and counter-move rules this entry answers to.

Several features are specified independently, and each is correct alone. When
two apply to the same situation their combination does something neither
specification states: one undoes, repeats or pre-empts the other. The move
states the composition's precedence: which feature acts first, and which wins
where they overlap, and each interaction is classified as wanted or unwanted
(DM C56, citing Jackson 2000 and Zave 2009). Our reading is that the
classification then lives in the composition rather than in guards that each
feature carries against the others; the source does not state that contrast. The source's cost
line is that the interactions do not go away: "Feature interactions are
inevitable in any nontrivial feature-oriented description" (DM-A §1.6, citing
Zave 2009). Precedence decides them; it does not remove them.

The evidence is thin and from one survey's corpus. DM-A names the move "as in
problem frames and Distributed Feature Composition" (DM-A §2.2) and gives no
worked case or failure. CR records that the size of the problem is contested:
one review finds that "The addition of new features nearly always requires a
modification of the original service", and that formal methods "have not yet
delivered any clear advances"; a counter-measurement found only 3 of 28
apparent interaction faults in real systems to be real interactions (CR-A
§2.3, citing Calder et al. 2003 and Garvin & Cohen 2011). Jackson's problem
analysis, in DM-A's paraphrase, notes that composing subproblems raises
concerns of its own (DM-A §3.1, citing Jackson 2000).

Where every outcome the order suppresses was never published as a feature's
behaviour, the move keeps every promise. Where one was published, the order
stops delivering it, whether or not a known user relies on it and whether or
not the overlap table classes the interaction unwanted: that classification is
the designer's reading, and the contract owner decides. That branch earns no
preservation credit and proceeds only once its [requirement
change](#requirement-change) record is complete.

## Selection

**Entanglement.** An invented mail client has three features written
separately: a spam filter, a forward-everything rule and a vacation
auto-reply. Each has its own tests and passes them. Together, the client
auto-replies to spam and forwards messages the filter would have discarded,
and the vacation feature has grown a check for "is this spam?" that duplicates
the filter's rule.

### Route: implicit-composition

**Choose when:** Independently specified features act on the same events or
data, and their overlaps produce behaviour no feature's specification states;
each unwanted interaction arises within one event and can be resolved by
deciding which feature acts first or wins on it, without arbitrating claims
that features make on shared state across events; and the overlaps can be
enumerated well enough to classify each as wanted or unwanted. Check [the preconditions](#conditions), especially the stateless
resolution condition.

**Predicate origin:** adapted. **Evidence:** [Evidence](#evidence), mechanism
claim. The move and its result, interactions classified as wanted or unwanted,
are DM C56 (Jackson 2000; Zave 2009, via DM-A row 50 and §2.2). The
enumeration condition rests on the source's "inevitable" and on CR's contested
prevalence; the stateless resolution condition is our synthesis.

**Routing answer:** no.
**Question revision:** 2.
**Routing rationale:** the `implicit-composition` question asks whether the
required composition needs a shared mutable state owner. The move applies when
it does not: the features may act on shared data that already has its owner,
but what the composition lacks is only a stateless precedence on each event,
and an order supplies it without any party holding composition state. Where
features make competing claims on shared state across events, so that some
party must arbitrate between claims as they arrive, the composition needs that
arbiter, and the `yes` stream's state-owning entries apply: [insert an
intermediary](entry-insert-an-intermediary.md) or [orchestrate the
flow](entry-orchestrate-the-flow.md).
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

**Boundary effect:** separates each feature's knowledge of the other features
from the feature. Before, a feature carried guards against the others ("is
this spam?"); afterwards, the composition's precedence holds that knowledge
and each feature is specified as if alone. A responsibility under one owner is
separated, so the current-unit regroup alternative is owed: where two
features' interaction is wanted and intricate, merge them into one feature
that states the combined behaviour.

<a id="conditions"></a>
### Conditions and route scope

**Signals:**

- `implicit-composition`: each feature passes its own tests, but a
  combination of features does something no specification mentions.
- `implicit-composition`: a feature contains a check whose only purpose is to
  detect that another feature applies.
- `implicit-composition`: adding a feature means editing existing features so
  that they defer to it.

| Precondition | Type | Evidence needed; enabling work if absent |
|---|---|---|
| The features' overlaps can be listed, and each classified as wanted or unwanted | Well-formedness | Tabulate the features against each other and the events they share. Interactions are "inevitable" (DM C56, citing Zave 2009), so an unlisted overlap is an open question, not a clean result |
| Every unwanted interaction is resolved by an order on the current event, without composition state | Well-formedness | For each overlap, write which feature acts first or wins on that event. If features compete for shared state across events and their claims must be arbitrated as they arrive, this entry does not apply; use a state-owning entry |
| Each feature's own behaviour, where no other feature applies, is preserved | Preservation | Replay each feature's tests alone, before and after |
| The overlap outcomes that precedence chooses are authorised | Authority | Where a lower-precedence feature's published outcome no longer occurs in an overlap, the owner decides, whether or not the overlap table classes the interaction unwanted and even when no known user relies on the outcome, and the [requirement change record](#requirement-change) is completed first |
| The composition's order is where every reader of a feature will find it | Quality | Name the one place the precedence is stated; a precedence spread across configuration hides the composition again |

**Contraindications and alternatives.** If features compete for shared state
across events and their claims must be arbitrated, [insert an
intermediary](entry-insert-an-intermediary.md) that owns it, or [orchestrate
the flow](entry-orchestrate-the-flow.md) where the interaction is a
multi-step process. If two features interact on almost every event and
readers always reason about them together, compare merging them (the regroup
in Relations). Those facts are signals, and merging's whole predicate decides:
at least one of its two-sided tests met by a recorded observation or a stated
scenario, the reason the features were separated no longer holding, with no
isolation, trust, scaling or independent-ownership need keeping them apart, no
other consumer depending on them staying apart, and a merged unit that joins no
larger coupled cluster. Readers reasoning about them together bears on one of
those tests, and neither fact shows that nothing keeps them apart. If the
features are separately developed concepts whose actions trigger one another,
rather than overlapping handlers of the same events, [connect them by
synchronisations](entry-connect-concepts-by-synchronisations.md). If an overlap
cannot be classified because the requirement itself is unclear, return it as a
requirement question.

**Near miss.** An invented ticketing site has a members' presale feature and a
general-sale feature, specified separately, and for a week both sell from the
same seat map. They conflict, and a designer proposes a precedence: presale
wins. It looks like the entanglement: two independently specified features
overlap. But the two never act on the same event: each request arrives on its
own, and the conflict is two streams of requests claiming the same seats over
time. The distinguishing fact is the routing fact: the composition needs an
owner that arbitrates seat claims as they arrive, so the `yes` stream
applies.

**Forces.** One stated order keeps each feature simple, lets a new feature be
added by placing it in the order, and puts the resolution of each overlap
where it can be read (DM C56). The costs are that interactions remain and
must be enumerated, that the order suppresses a lower feature's outcome in each
overlap, and that the evidence is advocacy and one research programme's
report; CR records disagreement about how common real interactions are (CR-A
§2.3).

## Application

1. List the features and the events or data each acts on; tabulate the
   overlaps.
2. Classify each overlap as wanted or unwanted, with the scenario.
3. For each unwanted overlap, write which feature acts first or wins, and
   check that the answer depends only on the current event.
4. State the precedence in one place: the composition's order.
5. Remove from each feature the guards whose only purpose was to detect
   another feature.
6. Record each overlap outcome that changed, and complete the requirement
   change record for any published one, whether or not a known user has relied
   on it.

**Transition (conditional field).** Users and integrations outside the change
may rely on today's accidental overlap outcomes. Replay recorded overlap
scenarios under the old and the new composition, and publish each changed
outcome before cut-over; announcing a change does not authorise dropping a
published outcome, which needs its owner's decision first. Remove a feature's
guard only when the composition's order covers its overlap.

<a id="requirement-change"></a>
**Requirement change (conditional field).** Mandatory only on the suppression
branch: in an overlap, the order stops a lower-precedence feature delivering
an outcome that was published as its behaviour. It is mandatory even when no
known user relies on the outcome, and even when the overlap table classes the
interaction unwanted, since the promise was published whoever currently uses it
and the classification is the designer's, not the contract owner's. Where every
suppressed outcome was never published as behaviour, record that finding
instead and leave the rest empty. This branch is our synthesis; the surveyed
sources do not discuss published promises. Keep the record with the campaign's requirement record,
apart from the decomposition work, so that a lost outcome does not pass for a
simplification.

- **Current promise:** the lower feature's outcome, as published, in the
  overlap scenario.
- **Proposed revision:** the higher feature's outcome in that scenario, and no
  outcome from the lower one.
- **Classification:** whether the outcome is a required user outcome, an
  external compatibility constraint, an incidental choice or a proposed
  revision (DM C58), with the evidence. A still-published outcome needs its
  contract owner's decision even if labelled an incidental choice or classed
  unwanted in the overlap table. Only an evidenced never-published incidental
  choice, or an authorised revision, lets this branch proceed. A
  never-published outcome the feature was owed to deliver still needs its
  accounting and its owner's approval for a drop.
- **Affected consumers:** each user or integration that relied on the lower
  feature in that overlap; also any whose use the inventory cannot see, or the
  finding that none is known, which does not retract the promise.
- **Authorising owner:** the party who owns the features' published
  behaviour, and the recorded decision. The branch stays a proposal until it
  exists.
- **Alternatives that keep the promise:** a different order; a merged feature
  that delivers both outcomes; or leave the design as it is.

## Result

**Contracts.** Each feature is specified as if alone. The composition states
the order in which features act and which wins in each listed overlap, and
the classification of every listed overlap.

**Preserved obligations.** Preserve each feature's behaviour where no other
applies, and every published overlap outcome unless its change is authorised.

| Obligation | Disposition and discharger | Check |
|---|---|---|
| Detect that another feature applies | Moved from the features' guards to the composition's order | No feature names another |
| Resolve each unwanted overlap | Moved to the composition's order | Each listed overlap replayed |
| Find the overlaps | Introduced; the overlap table discharges it, and it stays open | Each new feature's overlaps added before it ships |
| A lower feature's published outcome in an overlap | Kept, or dropped on the owner's recorded authorisation, with no preservation credit, whether or not the overlap is classed unwanted and whoever relies on it | The published behaviour, the overlap scenarios and the requirement record |

**Costs and failure modes.** An overlap table that must be kept; lower
features' outcomes suppressed in overlaps; interactions that no stated order
can resolve. The move fails where resolving an overlap needs claims on
shared state arbitrated across events, and where the overlaps cannot be listed.

## Check and recovery

Check **preservation** by replaying each feature's scenarios alone and each
listed overlap, before and after. These are proposed checks, not results.

Check **improvement** with one recorded change: add a feature. Does it need
only its own specification and a place in the order? Falsifiers include an
existing feature edited to defer to it, an overlap found after release that
the table did not list, an overlap whose resolution needs state, and a
published outcome suppressed because the overlap table classed the interaction
unwanted or no known user relied on it, with no owner's decision.

**Inverse/recovery.** Restore the features' guards and remove the stated
order; keep the overlap table as the record of what was learned. A dropped
outcome returns only as a new offer under its owner's decision; the
requirement record stays.

## Relations

Targets without admitted entries are deliberately named, unlinked alternatives.

| Type | Target | Condition and reason |
|---|---|---|
| `alternative-to` regroup | [Merge two interacting features into one current unit](entry-merge-units-that-change-together.md) | Their interaction is wanted and intricate, and readers always reason about both |
| `alternative-to` | [Insert an intermediary](entry-insert-an-intermediary.md) | Resolving the overlap needs shared state, such as a resource both features claim |
| `alternative-to` | [Orchestrate the flow](entry-orchestrate-the-flow.md) | The features are steps of one multi-step process whose progress needs an owner |
| `alternative-to` | [Connect concepts by synchronisations](entry-connect-concepts-by-synchronisations.md) | The parts are concepts whose actions trigger one another, not overlapping handlers of one event |
| `inverse-of` | Restore the features' guards (unlinked) | The order suppressed an outcome the owner will not give up |
| `alternative-to` | Baseline: leave as is | The features rarely overlap, and each overlap is already handled acceptably |

## Evidence

**Origin.** Adapted from the combined research's C56 transformation, with the
compositional-reasoning survey's feature-interaction findings. The routing
predicate, preconditions, near miss, cases and field structure are our
synthesis. They are not quotations or claims that the cited authors endorsed
this entry. No source code, diagram or long passage is reproduced.

| Claim | Support and limits |
|---|---|
| Compose independently specified parts by explicit precedence; interactions are classified as wanted or unwanted | DM C56; DM-A row 50 and §2.2: Jackson 2000 and Zave 2009, graded R in DM C56 and row 50 and A/R in §2.2. One survey's corpus (A only); no worked case or failure stated |
| Feature interactions are inevitable in any nontrivial feature-oriented description | DM-A §1.6: Zave 2009 (R) |
| Composing subproblems raises concerns of its own | DM-A §3.1: Jackson 2000 (A), the survey's paraphrase, not a quotation |
| Feature interaction is pervasive, and formal methods have not delivered clear advances; a counter-measurement found 3 of 28 apparent interaction faults real | CR-A §2.3 and CR §8.2: Calder et al. 2003 (A), Garvin & Cohen 2011 (M). The survey leaves the prevalence open |
| The routing answer, the stateless resolution condition, the guard contrast, the near miss, the suppression branch and its keying on what was published rather than on the overlap's classification | New synthesis |
| This catalogue form improves selection or transfer | Hypothesis only; no application or comparative result for this entry |

**Mining provenance.** Exact material used: the repository surveys
`docs/research/decomposition-moves.md` §8.7 row C56;
`docs/research/decomposition-moves-a.md` row 50, §1.6's overlapping-domain
item, §2.2's precedence item and §3.1's problem-analysis item; and
`docs/research/compositional-reasoning-a.md` §2.3's feature-interaction item,
with `docs/research/compositional-reasoning.md` §8.2. Access is
survey-mediated, not a fresh primary-source read. Short quotations are the
surveys' quotations of their sources.

**Lifecycle/trial rationale.** Active after seed admission; untested because no
actual application of this entry has been recorded. Known uses of this exact
entry: none.

**Admission record.** Author: the commissioned seed session
`seed-stated-composition-rules-k155`. Admitter: the same session, acting under
the repository owner's scope grant for the seed catalogue
(`strategy-catalogue-k29`). Independence: **self-admitted** — author and
admitter are one session, so admission supplies no independent support.
Rationale: the full entry was read against the entry form;
`implicit-composition` answers `no` because a stateless order on each event
supplies the missing composition; the ticketing near miss tests the routing
fact (claims arbitrated across events), and the home-automation contrast tests
the enumeration condition. The evidence register holds the record. Author and
admitter of revision 2: the maintenance session
`publication-scoping-consistency-reads-k551`, acting under the repository
owner's commission for the catalogue's maintenance leaves
(`catalogue-breadth-k20`), self-admitted in the same way. Author and admitter of revision 3: the maintenance session `merge-imperative-b-k579`, a child of `merge-inverse-whole-predicate-k242`, acting under the repository owner's commission for the catalogue's maintenance leaves (`catalogue-breadth-k20`), with no review leaf, self-admitted in the same way.

**Revision record.** Substantive revision 2. Revision 1 was the first admitted
text. Revision 2, by `publication-scoping-consistency-reads-k551`, repairs the
entry's requirement scoping under the guide's Conditional fields rule. Changed
as a material claim: the suppression branch no longer exempts an outcome that
was already unwanted, since the unwanted classification belongs to the
designer and a published outcome's drop needs its contract owner's decision;
the introduction, the Authority precondition, Application step 6, the
Transition, the requirement paragraph with its Classification and Affected
consumers bullets, the obligation row, the falsifiers and the Inverse/recovery
paragraph follow. The incidental-label sentence is replaced by the contract
owner's decision for any still-published outcome. The route, routing answer,
signals, near miss, contrast, relations and source rows are unchanged, and no
quotation was added. Revision 1 had no recorded application, so no exposure is
carried. An editorial change by `publication-scoping-consistency-reads-k568`,
integrating review `publication-scoping-consistency-reads-review-k567` F3, gave
each outcome the invented positive case suppresses its own publication premise,
for the replies and for the forwarding, and added the contrast that would leave
either published. The requirement field, the Authority row and the obligation
row already tested each suppressed outcome separately, so no claim,
precondition or obligation changed. Before revision 2,
`seed-stated-composition-rules-k160` replaced the contrast editorially: its
earlier garage case failed the same arbitration fact as the near miss; the
new case fails the enumeration condition. No mechanism, predicate, answer,
preservation or check claim changed. Consumers identify this text by its
enclosing VCS commit or export digest. An editorial change by `seed-merge-moves-k166` linked the now-admitted merge-units-that-change-together (DM C66) regroup alternative in Relations; no claim changed. Substantive revision 3, by `merge-imperative-b-k579` under `merge-inverse-whole-predicate-k242` (classification record `docs/catalogue-evidence/merge-inverse-whole-predicate-k242.md`), is material: the contraindication said that if two features interact on almost every event and readers always reason about them together, they are to be merged, on two facts with no hand-over. It now compares merging them, takes those facts as signals, lists that entry's whole predicate and says that readers reasoning about them together bears on one of its tests and that neither fact shows that nothing keeps the features apart. The typed regroup row and the Boundary effect's owed regroup, which only nominate the merge, were read and left. The routes, preconditions, near miss and other relations were read and left, and no quotation was added. Revision 2 had no recorded application, so no exposure is carried.

**Agent premise.** Feature guards are a human-era way of keeping each
feature's author aware of the others. An agent adding a feature can read every
existing feature, so it may find overlaps more cheaply than a human; whether
it finds the ones that matter, rather than the ones a table lists, is a
hypothesis for the trials. The interactions themselves belong to the
requirements and do not change with who writes the code.

## Examples

**Invented positive case.** In the invented mail client, the composition
states the order for each arriving message: the spam filter acts first and a
discarded message reaches no other feature; forwarding acts next; the
vacation reply acts last, on the messages the filter kept. Every overlap
arises within one message and is settled on it. The vacation feature's spam
check is removed.
The overlap table lists the three pairs. Each outcome the order suppresses
gets its own publication read. The users' documentation already said spam is
never answered, so the suppressed replies were never published as behaviour;
and the forwarding rule was documented as forwarding the messages that reach
the inbox, so forwarding discarded spam was never published either. No
published outcome changes. One outcome's finding does not carry to the other:
had the documentation promised replies to every message, or an archive copy of
every incoming message, dropping either would need the owner's decision even
though the table classes it unwanted.

**Invented contrast.** An invented home-automation hub lets each household
write its own rules, such as "when motion is seen, turn the hall light on" and
"at night, keep every light off". A designer proposes a fixed precedence among
rule types. Every overlap arises within one sensor event, and an order on that
event would settle it without composition state. But households write and
change rules after release, so the overlaps cannot be listed or classified as
wanted or unwanted before they occur. The failing condition is the enumeration
(well-formedness) precondition: an unlisted overlap stays an open question,
and each household's overlaps return as requirement questions for it rather
than as a precedence the designer can state.
