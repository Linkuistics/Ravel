---
id: connect-concepts-by-synchronisations
substantive-revision: 5
title: Isolate concepts and connect them by explicit synchronisations
kind: re-conception
entanglements: [implicit-composition]
origin: adapted
lifecycle: active
trial: untested
admission: self-admitted
aliases: [concepts and synchronisations, concept design, isolate concepts, explicit synchronisations]
conditional: [transition, requirement]
---

# Isolate concepts and connect them by explicit synchronisations

Adapted from row C57 of the combined decomposition-moves survey (DM:
`docs/research/decomposition-moves.md` in the Grove repository), with the
coordination-view findings of the design-representations survey (DR:
`docs/research/design-representations-a.md`). The synthesis carries it as row
EK7.4. The cases below are invented; they are neither executions nor results.
Selection comes first: read the route, its preconditions and the near miss
before the application. The [guide](guide.md) owns the vocabulary, questions
and counter-move rules this entry answers to.

Features know each other's implementation: one calls into another, reads its
data or waits on its internal steps, so none can be understood, changed or
generated alone. The move makes each a concept with its own state and actions
and no reference to any other concept, and states every interaction as a
synchronisation rule: when an action of one concept occurs, and a stated
condition holds, an action of another follows, with the data that flows
between them. Concepts expose actions; the composition separately specifies
triggering and data flow (DM C57). Concept design's bar is that "a concept
can't fail because of a bug in another concept" (DM-A §1.1, citing Jackson
2022).

The costs are the originators' own report: "the extreme granularity of
synchronizations, and the fragmentation of the conditions under which an
action is invoked, made it harder to understand the full context of a series
of actions at a glance"; the synchronisations "required some iteration" while
concept generation "almost all completed successfully in a single shot"; and
"We have yet to conduct a systematic comparison" (DR §2.3 and DM-A §5.4,
citing Meng & Jackson 2025). Where an engine interprets the rules, its
semantics become a trusted dependency: "rules alone do not remove that
dependency" (DM-B, walk-away check). Every evaluation of concept design is by
its own authors (DM-A §3.5), and the main case study is shared by both halves
of the DM survey, so it is one source, not a corroboration.

Where the direct calls and the parts' internals were never offered to anyone
outside the change, replacing them with synchronisations keeps every promise.
Where a part's direct call, the effect a caller was promised by making it, or
a read of its state (a table, view or schema that outside parties read) was
published, removing that call or making that state private to a concept stops
the part delivering a published outcome, whether or not a known caller still
uses it: publication and the
current caller inventory are different facts. That branch earns no
preservation credit, and proceeds only once its [requirement
change](#requirement-change) record is complete.

## Selection

**Entanglement.** An invented recipe-sharing site has a recipe module that,
when a recipe is saved, calls the notification module directly, reads the
follower list from the user module's tables and updates the search index
inline. Changing how followers are stored breaks recipe saving, and no module
can be read or regenerated without the others.

### Route: implicit-composition

**Choose when:** Parts interact through each other's implementation, and the
interactions are stated nowhere except in those calls; each part's state can
be owned by it alone, with the interaction expressible as rules of the form
*when this action occurs, and this condition over the concepts' states holds,
that action follows with this data*; and no two concepts must change their
states atomically together. Check [the preconditions](#conditions),
especially the rule-expressible, the no-atomic-pair and the trusted-semantics
conditions.

**Predicate origin:** adapted. **Evidence:** [Evidence](#evidence), mechanism
claim. The move, its resulting contract and its costs are DM C57 (Meng &
Jackson 2025; Jackson 2022; Perez De Rosso & Jackson 2016, via DM-B M15 and
DM-A §§1.1, 3.2 and 5.4). The trusted-semantics condition is DM §5.6's
reading of DM-B's walk-away check. The no-atomic-pair condition is our
synthesis.

**Routing answer:** either.
**Question revision:** 2.
**Routing rationale:** the `implicit-composition` question asks whether the
required composition needs a shared mutable state owner. The move serves both
answers, with a different obligation on each, and DM §5.6 separates the two
variants. On the `no` branch, the rules are a notation carried out by plain
glue code that calls the concepts' actions: every piece of state belongs to
one concept, and the rules read concepts' states without holding any. The
obligation is that each rule's condition reads only concepts' states. On the
`yes` branch, an engine interprets the rules: it triggers the actions, passes
their data and orders them, and it owns that execution state. The obligation
is that its semantics are stated and trusted, because the rules alone do not
remove that dependency. Where an interaction needs state that belongs to
neither the concepts nor such an engine, such as work pending between parts
or a multi-step flow's progress, [insert an
intermediary](entry-insert-an-intermediary.md) or [orchestrate the
flow](entry-orchestrate-the-flow.md).
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

**Boundary effect:** separates each part's knowledge of the others from the
part. Before, a part named and called the others and read their data;
afterwards, each concept knows only its own state and actions, and the
synchronisations hold every connection. A responsibility under one owner is
separated, so the current-unit regroup alternative is owed: where two
baseline parts are always read and changed together, keep them in one unit
that owns their interaction internally. Merging two concepts the split
created is the inverse recovery, concept design's merge dual of a split
(DM-A §2.1, citing Jackson 2022), not this alternative.

<a id="conditions"></a>
### Conditions and route scope

**Signals:**

- `implicit-composition`: a part cannot be read, changed or regenerated
  without reading another part's internals.
- `implicit-composition`: the only statement of how two features interact is
  a call buried in one of them.
- `implicit-composition`: changing one feature's data representation breaks
  another feature.

| Precondition | Type | Evidence needed; enabling work if absent |
|---|---|---|
| Each concept's state can be owned by it alone, with actions as its only interface | Well-formedness | Write each concept's state and actions. Data read by two concepts is either one concept's state, read through a rule's condition, or a sign that the split is wrong |
| Every interaction is expressible as a synchronisation rule | Well-formedness | Write each interaction as when–condition–then. An interaction that needs its own pending or progress state belongs to an intermediary or a coordinator |
| No two concepts must change their states atomically together | Well-formedness | For each synchronisation, ask whether a failure between the triggering and the triggered action leaves a state a requirement forbids. Where one does, the pair needs [the coordination kept](entry-keep-the-coordination.md) or one concept; synchronisations run actions one after another (our synthesis) |
| The synchronisation semantics are stated and trusted | Well-formedness | Name what executes the rules and state its semantics. Where an engine interprets them, it is a trusted dependency; the rules alone do not remove it (DM §5.6, adopting DM-B's verdict) |
| Readers can still follow a series of actions end to end | Quality | Name the view or trace that reconstructs a series of actions across synchronisations; the originators found fine granularity made the full context harder to see (DM C57) |
| Each existing feature's observable behaviour is preserved | Preservation | Replay each feature's scenarios, including action sequences that are invalid, before and after; synchronisation testing exposed omitted conditions, including an invalid creation sequence (DM-B, AI evidence table, citing Meng & Jackson 2025) |
| A direct call into a part, an effect a caller was promised by making it, or a published read of a part's state may be dropped where published | Authority | Name the part's owner; for each direct call into the part, effect and read of its state that the move will end, whether it is part of a published interface, from the interface's own statement rather than from the caller search; and every known caller outside the change that uses it. Where any is published, the owner decides and the [requirement change record](#requirement-change) is completed first, even when no known caller remains |

**Contraindications and alternatives.** If an interaction needs state of its
own, [insert an intermediary](entry-insert-an-intermediary.md) or [orchestrate
the flow](entry-orchestrate-the-flow.md). If the parts already have their own
states and the only problem is which acts first on a shared event, [compose
them by explicit precedence](entry-state-feature-precedence.md), which needs
no rule engine. If two baseline parts are always changed and read together,
the regroup in Relations is owed for comparison: they stay in one unit only
where merging's whole predicate holds for them, and changing and reading
together are two of its tests, not the reason the boundary can go. If the
fragmentation of
control flow costs readers more than the independence gains, keep the direct
calls. If two concepts must change their states atomically together,
synchronisations alone do not supply it; see [keep the
coordination](entry-keep-the-coordination.md).

**Near miss.** An invented bookshop has an order feature that, inside one
database transaction, takes payment and reserves stock, so that no order is
ever paid without stock or reserved without payment. A designer proposes two
concepts, Payment and Stock, and a synchronisation "when Payment.take, then
Stock.reserve". It looks like the entanglement: one feature reaches into two
others' data. But the published promise is that the two changes happen
together or not at all, and a synchronisation runs one action after the
other. The distinguishing fact is the no-atomic-pair condition: the pair
needs its coordination kept, or one concept, not a rule between two.

**Forces.** Concepts can be read, changed and generated alone, as the case
study reports for generation, and the composition is stated in one kind of
artefact (DM C57; DR §2.3). The entry claims no narrower or independent
check; whether per-concept checking pays is a trial hypothesis. The costs are
a trusted rule engine, control flow reconstructed across many small rules,
synchronisations that took iteration to get right, and evidence that is one
originator-evaluated case study, one small experiment and the originator's
essays (DM C57; DM-A §3.5).

## Application

1. List the features and, for each, the state it owns and the actions it
   offers; move any state two features share to one of them, or return the
   split as a design question.
2. Write each existing interaction as a synchronisation: the triggering
   action, the condition over the concepts' states and the triggered action
   with its data.
3. State what executes the synchronisations and its semantics.
4. Replace one direct call with its synchronisation, and replay that
   interaction's scenarios, including invalid sequences.
5. Remove each concept's references to the others once its interactions are
   rules.
6. Provide a view or trace that follows a series of actions across the
   synchronisations.
7. A direct call into a part that was published, an effect that a published
   call promised, or a published read of a part's state that step 1 or step 5
   ends, is dropped only after the requirement record drops it with the owner's
   decision, even when every known caller has moved or none is known. The calls
   that the parts make to each other, which steps 4 and 5 replace, are the
   parts' own, and replacing them with synchronisations that still produce the
   promised effect needs no record. Ending a published effect does need one,
   whoever the callers are and whether or not they are inside the change: the
   promise was made to whoever calls the published action. Where none of the
   calls, effects and reads that the move ends was published, the record states
   that finding instead.

**Transition (conditional field).** Callers outside the change keep calling
the parts directly until each moves; a part's action must behave the same
whether a direct call or a synchronisation invokes it. Run both paths for one
interaction at a time and compare effects. The end condition says when the
part's owner may remove a direct call or make a read of its state private: a
caller inventory shows that no caller or reader outside the change still uses
it, and, where it was published, the requirement record that drops it is
complete with the owner's decision. Removing a published call or read drops it
whoever has moved, so the inventory never decides whether a record is owed.

<a id="requirement-change"></a>
**Requirement change (conditional field).** Mandatory when the move removes a
direct call into a part, an effect a caller was promised by making it, or a
read of the part's state, such as a table or view that outside parties read,
that was part of the part's published interface. It is mandatory even when every
known caller has moved to the synchronisations or none is known, since the
promise was published whoever currently uses it. Where none of the calls, promised effects and reads that the move ends was
published, record that finding instead and leave the rest empty. Where any one
of them was published, the record is owed for that element even if the others
were never published. Keep the
record with the campaign's requirement record, apart from the decomposition
work, so that dropping a call does not pass for a simplification.

- **Current promise:** the part's published interface, including each direct
  call and what a caller may rely on its making, such as its result or the
  effects it triggers in other parts, and each published read of its state.
- **Proposed revision:** the concept's actions as its interface, with each
  direct call, promised effect and published read of state that the
  synchronisations and the concept's private state no longer deliver named as
  dropped.
- **Classification:** whether each dropped call, promised effect or read is a
  required user outcome, an external compatibility constraint, an incidental
  choice or a proposed revision, and the evidence. Calling an element
  incidental does not bypass its contract owner: any still-published call,
  effect or read needs that owner's decision. Only an evidenced
  never-published incidental choice, or an authorised revision, lets this
  branch proceed.
- **Affected consumers:** each known caller or reader outside the change that
  uses a dropped call, effect or read, and whether it can invoke the concept's
  action, rely on the synchronisation or read what the concept still offers
  instead; or the finding that none is known, which does not retract the
  promise.
- **Authorising owner:** the party who owns the part's published interface, and
  the recorded decision. The branch stays a proposal until that decision
  exists.
- **Alternatives that keep the promise:** keep the direct call beside the
  synchronisation, which is the baseline stopping state of the transition, or
  keep the direct calls for that interaction; keep the published table, view or
  schema offered beside the concept's private state, as a view over it, so the
  read stays; keep a promised effect delivered by a synchronisation. Register
  these as alternatives before the revision is chosen.

## Result

**Contracts.** Each concept owns its state and exposes actions, and names no
other concept. The synchronisations state every interaction: trigger,
condition, triggered action and data. The engine's semantics are a stated,
trusted dependency.

**Preserved obligations.** Preserve each feature's observable behaviour,
including its rejection of invalid action sequences, and every published
element while it exists. A published direct call that is removed is not
preserved; it is dropped, as the last row says.

| Obligation | Disposition and discharger | Check |
|---|---|---|
| Know which other part to call, and when | Moved from each part to the synchronisations | No concept names another |
| Execute the interactions as stated | Moved to the engine's semantics, a trusted dependency | The semantics are stated; each rule replayed |
| Reject invalid sequences across concepts | Moved to the synchronisations' conditions | Invalid sequences replayed |
| Follow a series of actions end to end | Introduced; the view or trace discharges it | A reader can name every action one request causes |
| Offer each direct call into a part, the effects a caller was promised by making it, and each published read of its state | Where the call stays beside the synchronisation, unchanged. Where never published and every caller is inside the change, removed with those callers. Where published and removed, dropped on the owner's recorded authorisation with no preservation credit, whether or not a known caller remains | The caller inventory; the published interface; the requirement record where one was dropped |

**Costs and failure modes.** A trusted engine; fragmented control flow;
iteration on the synchronisations; small concepts that must be read together
anyway. The move fails where an interaction needs its own state, where two
concepts must change atomically together, and where readers cannot follow a
series of actions. Removing a published direct call, or making a published read of a part's state
private, drops it, even where no caller is known to use it.

## Check and recovery

Check **preservation** by replaying each feature's scenarios, including
invalid sequences, before and after. These are proposed checks, not results.

Check **improvement** with one recorded change: change one concept's state
representation. The permitted boundary is that concept and the conditions of
the rules that read its state; nothing else changes. Falsifiers include
another concept edited, a rule's trigger, triggered action or data flow
rewritten for the representation change, the condition of a rule that does
not read the changed concept edited, a series of actions nobody can
trace, and a published direct call, promised effect or read of a part's state ended
with no requirement record because no caller outside the change was found.

**Inverse/recovery.** Restore the direct calls for the interactions whose
rules could not be made correct; keep the concepts' separate states where they
held. A published call, effect or read already dropped returns only by a new
decision of its owner.

## Relations

Targets without admitted entries are deliberately named, unlinked alternatives.

| Type | Target | Condition and reason |
|---|---|---|
| `alternative-to` regroup | [Keep the interacting baseline parts in one current unit](entry-merge-units-that-change-together.md) | The two are always read and changed together; one unit owns their interaction internally |
| `alternative-to` | [Insert an intermediary](entry-insert-an-intermediary.md) | An interaction needs pending work or subscribers held between the parts |
| `alternative-to` | [Orchestrate the flow](entry-orchestrate-the-flow.md) | The interactions form a multi-step flow whose progress needs an owner |
| `alternative-to` | [Compose by explicit precedence](entry-state-feature-precedence.md) | The parts overlap on shared events and need only an order, not rules between actions |
| `composes-with` | [Keep the coordination](entry-keep-the-coordination.md) | Two concepts must change their states atomically together, which rules alone do not supply |
| `inverse-of` | [Merge two concepts the split created](entry-merge-units-that-change-together.md) | That entry's whole predicate holds for the two concepts: at least one of its two-sided tests met by a recorded observation or a stated scenario, the reason the split was made no longer holding, no other consumer depending on them staying apart, no isolation, trust, scaling or independent-ownership need keeping them apart, and a merged unit that joins no larger coupled cluster; concept design's merge dual of a split (DM-A §2.1). Being read, changed and synchronised together is a signal for considering the merge, and none of it shows the reason or the other conditions |
| `inverse-of` | Restore the direct calls (unlinked) | The rules could not be made correct, or the fragmented flow cost readers more than independence gained |
| `alternative-to` | Baseline: leave as is | The features are few, change together, and no one needs to regenerate or change one alone |

## Evidence

**Origin.** Adapted from the combined research's C57 transformation, with the
design-representations survey's findings on coordination views. The routing
predicate, preconditions, near miss, cases, transition, requirement branch and
field structure are our synthesis. They are not quotations or claims that the cited authors endorsed
this entry. No source code, diagram or long passage is reproduced.

| Claim | Support and limits |
|---|---|
| Independent state-and-action concepts connected by synchronisation rules; concepts expose actions, and the composition specifies triggering and data flow | DM C57; DM-B M15: Meng & Jackson 2025 (R, one case study, originator-evaluated). Shared by both DM halves (**Corr.**): one source, not corroboration |
| Fine granularity made the full context harder to understand; synchronisations required iteration; no systematic comparison yet | DR §2.3 and DM-A §5.4: Meng & Jackson 2025 (R) |
| Synchronisation testing exposed omitted conditions, including an invalid creation sequence; the synchronisation semantics are part of the trusted design | DM-B, AI evidence table and walk-away check: Meng & Jackson 2025 (R) |
| A concept can't fail because of a bug in another concept | DM-A §1.1: Jackson 2022 (A) |
| Concept moves come in dual pairs, including split and merge | DM-A §2.1: Jackson 2022, *Concept Design Moves* (A) |
| A redesign with concepts that stop interfering, tested in a small experiment | DM-A §3.2: Perez De Rosso & Jackson 2016 (X, N=11) |
| The walk-away verdicts differ: full for the notation, a trusted engine for the interpreted variant | DM §5.6, a combiner inference adopting DM-B's verdict for the engine variant |
| Every evaluation of concept design is by its own authors | DM-A §3.5 |
| The routing answer and its two branches, the rule-expressible and no-atomic-pair conditions, the near miss and the transition field | New synthesis |
| The requirement trigger on publication of a direct call, a promised effect or a read of a part's state rather than on the caller inventory, with one exemption covering all three; the transition's end condition, which says when the owner may remove the call and never whether a record is owed; the authority precondition, Application step, obligation row and falsifier that carry them | New synthesis. The branch applies the pattern settled by `seed-contract-weakening-k142`, as in `give-peers-a-higher-level-owner`, and `replace-inheritance-with-delegation` revision 2 |
| This catalogue form improves selection or transfer | Hypothesis only; no application or comparative result for this entry |

**Mining provenance.** Exact material used: the repository surveys
`docs/research/decomposition-moves.md` §8.7 row C57 and §5.6;
`docs/research/decomposition-moves-a.md` §1.1's concept-design bar, §2.1's
concept-design moves, §3.2's Gitless row, §3.5's evaluation note and §5.4's
concept-design item; `docs/research/decomposition-moves-b.md` M15, its AI
evidence table and its walk-away check; and
`docs/research/design-representations-a.md` §2.3. Access is survey-mediated,
not a fresh primary-source read. Short quotations are the surveys' quotations
of their sources.

**Lifecycle/trial rationale.** Active after seed admission; untested because no
actual application of this entry has been recorded. Known uses of this exact
entry: none.

**Admission record.** Author: the commissioned seed session
`seed-stated-composition-rules-k155`. Admitter: the same session, acting under
the repository owner's scope grant for the seed catalogue
(`strategy-catalogue-k29`). Independence: **self-admitted** — author and
admitter are one session, so admission supplies no independent support.
Rationale: the full entry was read against the entry form;
`implicit-composition` answers `either`: `no` for the notation variant,
where the rules hold no state, and `yes` for the engine variant, where the
engine owns execution state as a trusted dependency (DM §5.6); the bookshop
near miss tests the no-atomic-pair condition. Revision 2 was authored and
admitted by the integration session `seed-stated-composition-rules-k160` under
the same scope grant, after the review `seed-stated-composition-rules-k159`
read revision 1; it remains self-admitted. Revision 3's author and admitter is
`publication-scoping-facade-retirement-a-k545`, acting under the repository
owner's commission for the catalogue's maintenance leaves
(`catalogue-breadth-k20`); it remains self-admitted. Revision 4's author and
admitter is the integration session `publication-scoping-facade-retirement-a-k556`
under the same commission, after the review
`publication-scoping-facade-retirement-a-review-k555` read revision 3; it
remains self-admitted. Revision 5's author and admitter is the maintenance session `merge-inverse-rows-k576`, a child of `merge-inverse-whole-predicate-k242`, under the commission for the catalogue's maintenance leaves (`catalogue-breadth-k20`), with no review leaf; it remains self-admitted. Its `requirement` field is
triggered by the branch that removes a published direct call, by publication
and not by the caller inventory. The evidence register holds the record.

**Revision record.** Substantive revision 5, by `merge-inverse-rows-k576` under
`merge-inverse-whole-predicate-k242` (classification record
`docs/catalogue-evidence/merge-inverse-whole-predicate-k242.md`),
repairs two sites that stated part of merging's predicate. The inverse row to
merging said the two concepts are always read, changed and synchronised
together, which is a signal and two of merging's two-sided tests; it now
requires that entry's whole predicate: a test, the reason the split was made
no longer holding, no other consumer depending on the concepts staying apart,
no isolation, trust, scaling or independent-ownership need keeping them apart,
and a merged unit that joins no larger coupled cluster. The contraindication
that kept two baseline parts in one unit because they are always changed and
read together now says the regroup in Relations is owed for comparison and
that merging's whole predicate decides. The typed regroup row, the Boundary
effect's owed regroup, the routes, preconditions, near miss, examples and
other relations were read and left, and no quotation was added. Revision 4
had no recorded application, so no exposure is carried.
Substantive revision 4 repairs the review's F1
(`publication-scoping-facade-retirement-a-review-k555`). Revision 3 widened the
trigger to a published read of a part's state and to a promised effect, but the
empty-record exemption still named only a published call, so a part with
private internal calls and a published read-only table could make the table
private and take the empty-record exit; and Application step 7 restored a
caller-inventory test by exempting the parts' own calls unless a caller
"outside the change" was promised their effect. The exemption, the
Classification, Affected consumers, alternatives, transition end condition,
falsifier, costs, recovery and positive case now name the call, the promised
effect and the read together; step 7 says that replacing the calls with
synchronisations that still produce a promised effect needs no record, and that
ending a published effect does, whoever the callers are; and the alternatives
include keeping the published read offered. Routes, questions, predicates,
aliases and relations are unchanged. Revision 3 repaired the publication scoping
(`requirement-branch-publication-scoping-k223`, its classification record
`docs/catalogue-evidence/requirement-branch-publication-scoping-k223.md`). The field also covers a published read of a part's state (a table, view or schema) that the move makes private to a concept. The
entry declared no `requirement` field, though its transition removed a direct
call "only when no caller outside the change still uses it", which drops a
published call on an inventory basis. It now declares the field, scoped to the
branch that removes a published direct call or a promised effect. The
introduction, a new authority precondition, a new Application step, the
transition's end condition, the obligation rows, the costs, the falsifiers and
the recovery state the same test: publication triggers the record, whoever
currently uses the call, and the caller inventory says only when the owner may
remove it. The positive case states that its direct calls were never
published. The entry's routes, questions, predicates, aliases and relations
are unchanged. Revision 2's change: revision 1's improvement check
permitted edits to the conditions of rules reading the changed concept and
then counted any rewritten synchronisation as a falsifier, so one change could
pass and fail it. Revision 2 states one permitted boundary, the concept and
those rules' conditions, and makes the falsifiers exclude exactly that
boundary; the example shows it. Revision 1 had no recorded application, so no
exposure is carried. Consumers identify this text by its enclosing VCS commit
or export digest. An editorial change by `seed-merge-moves-k166` linked the now-admitted merge-units-that-change-together (DM C66) regroup alternative in Relations; no claim changed.

**Agent premise.** The case study is itself an agent-generation architecture:
each concept was generated in a restricted context, which the surveys find
promising but untested against any comparison (DM-B M15; DM-A §5.4). Whether
per-concept contexts help agents more than they cost in synchronisation
iteration, and whether an agent reconstructs a fragmented series of actions
more easily than a human, are hypotheses for the trials. The engine's
semantics are a trusted dependency whoever writes the rules.

## Examples

**Invented positive case.** In the invented recipe-sharing site, Recipe,
Follow, Notification and Search become concepts with their own state. Two
synchronisations state the interactions: when Recipe.save, then
Search.index with the recipe's text; when Recipe.save and the author has
followers in Follow, then Notification.send to each. Follow's storage changes
without touching Recipe: only the second rule's condition, which reads Follow,
is updated, and both rules' triggers, actions and data stay as they were. A
trace view lists every action one save causes.
The site never promised that a saved recipe is searchable in the same
transaction, so no pair of concepts must change atomically. The recipe,
notification and user modules are internal to the site, and none of the
direct calls, promised effects or table reads was part of a published
interface, so nothing published is dropped, and the requirement record states
that finding.

**Invented contrast.** An invented settings page implements theme choice and
its live preview in one module, and the two always change together. A
designer splits the module into Theme and Preview concepts joined by six
synchronisations. Every change to one edits the other's rules, and readers
must trace six rules to see one click. The failing condition is the
follow-end-to-end (quality) condition: keep the module as one unit, as the
regroup relation says.
