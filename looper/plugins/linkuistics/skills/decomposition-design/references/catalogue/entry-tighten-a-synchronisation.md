---
id: tighten-a-synchronisation
substantive-revision: 3
title: Tighten a synchronisation so the composition performs a follow-up its parties repeat (tighten)
kind: requirement
entanglements: [caller-obligation]
origin: adapted
lifecycle: active
trial: untested
admission: self-admitted
conditional: [requirement, transition]
---

# Tighten a synchronisation so the composition performs a follow-up its parties repeat

Adapted from candidate CM-60 of the catalogue-moves mining register
(`docs/research/catalogue-moves-a.md` in the Grove repository), which read
Jackson's concept design moves (NFM 2022, his blog and talk decks) in full.
No licence was found for that material, so this entry summarises it in its own
words and quotes only the register's quotations. The cases below are
invented. They are not executions or results. Selection comes first: read the
route, its preconditions and the near miss before the application. The
[guide](guide.md) owns the vocabulary, questions and counter-move rules that
this entry answers to.

Jackson names two dual moves on how concepts compose: "Tighten increases the
synchronization between concepts; loosen weakens it." (blog, via the register,
CM-60). This entry is the tightening side. Parties who use two parts
together perform one action of the first, the trigger, and then, by hand and
each for themselves, an action of the second, the follow-up. Some forget it.
Jackson's case is a video-call product: "Unfortunately, people often forget to
lower their hands" (§5.4, via the register). The move states the coordination
once, as a rule the composition executes: when the trigger occurs and a stated
condition over the parts' states holds, the follow-up follows with its data.
Neither part learns of the other.

This is a **requirement** move. A synchronisation "can never make a concept do
an action it would not otherwise allow, and can therefore only restrict which
actions happen." (§2.2, via the register). Tightening therefore removes a
behaviour the parties could observe and choose: the trigger without the
follow-up. The source's trade-off is exactly that: "With tight
synchronization, the user does less but also has fewer options." (blog, via
the register). The entry earns no preservation credit for the history it
drops, and its [requirement change](#requirement-change) record states what
must be decided first. The loosening side is not a separate entry here. Where
[weakening an over-specified
promise](entry-weaken-an-over-specified-promise.md) holds for it whole, with
the weaker promise itself still serving each party that needs the coupled
result, it is that entry's case, and that entry is this entry's inverse.
Where loosening hands the follow-up back to parties that need its result, it
transfers the coordination to them rather than removing it (see the
[recovery](#inverse-recovery)).

## Selection

**Entanglement.** An invented team-chat application lets members pin a
thread to a channel and mark a thread resolved. Its help pages ask members to
unpin a thread when they resolve it. Many do not, so each channel's pinned
list fills with resolved threads, and new members read stale answers first.
Every member who resolves a pinned thread owes the same follow-up, and the
application states the coordination nowhere but in its help pages.

### Route: caller-obligation

**Choose when:** Users, or other parties outside the change, perform a
published action of one part, the trigger, and then an action of another
part, the follow-up, by hand and each for themselves, so that each repeats one
execution protocol; some omit or delay the follow-up, with a named harm; the
follow-up's inputs are available to the composition when the trigger occurs;
the composition can perform the follow-up as a rule, when the trigger occurs
and a stated condition over the parts' states holds, invoking only actions the
follow-up's part allows in that state, with neither part naming the other and
with the rule's failure stated; and either the rule stays an option, off by
default, that each party turns on and can turn off, or, for each party it is
to apply to without its
choice, the condition excludes every case in which that party needs the
trigger without the follow-up, and the owner of the published behaviour
authorises dropping the trigger without the follow-up under the condition.
Check [the preconditions](#conditions), especially the needed-choice, the
available-inputs and the authority conditions.

**Predicate origin:** adapted. **Evidence:** [Evidence](#evidence), mechanism
claim. The move, its before-condition (concepts used together and coordinated
by hand), its trade-off of automation against control and the invariant that
a synchronisation only restricts which actions happen are Jackson's Tighten,
via the register (CM-60). The needed-choice condition applies the
`caller-obligation` key's distinction, a necessary, explicit client choice. It
and the available-inputs, failure and authority conditions are our synthesis.

**Routing answer:** yes.
**Question revision:** 1.
**Routing rationale:** the `caller-obligation` question asks whether callers
duplicate an execution or recovery protocol. Parties that each perform the
follow-up after the trigger duplicate an execution protocol, which is the
question's fact, and this route requires it. The answer is necessary, not
sufficient: a party that needs the trigger alone keeps the rule from applying
to it without its choice. It
also tells the move from its inverse. Once the rule performs the follow-up,
the parties it applies to no longer duplicate the protocol, and the question
answers `no` for them.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

**Boundary effect:** none. Before, each party performs the follow-up for
itself, and no unit of the system owns the coordination. After, one rule in
the composition owns it, and each part keeps its own state and actions and
names no other part. A responsibility that each party held separately comes
under one owner, and nothing now under one owner is separated, so the
current-unit regroup counter-move is not owed. Merging the two parts remains
an alternative where they are always used together (see
[Relations](#relations)).

<a id="conditions"></a>
### Conditions and route scope

The route above is this entry's only tag; every condition applies to it.

**Signals:**

- `caller-obligation`: documentation, onboarding or support answers tell
  every party to perform one action after another, and support records show
  the second forgotten.
- `caller-obligation`: in traces of the trigger, the same follow-up comes
  next for nearly every party, and the parties that skip it cause a harm the
  others avoid.
- `caller-obligation`: parties ask for the follow-up to happen by itself when
  they perform the trigger.

| Precondition | Type | Evidence needed; enabling work if absent |
|---|---|---|
| The trigger, the follow-up and the parties who perform both are named, and the parties are shown to perform the follow-up after the trigger | Well-formedness | Collect traces or records of the two actions per party. A follow-up that only the documentation asks for, and that no trace shows, is not yet a repeated protocol |
| Omitting or delaying the follow-up causes a named harm, and does so repeatedly | Quality | Name the harm and how often the omission occurs; Jackson's before-condition is a forgotten follow-up (§5.4, via the register). An unsupported prediction makes this a probe candidate |
| For each party the rule is to apply to without its choice, the rule's condition excludes every case in which that party needs the trigger without the follow-up | Preservation | Inventory each party's observed use of the trigger without the follow-up, not the documentation alone. Where some parties need it, narrow the condition over the parts' states to exclude their cases. Where no condition does, or the inventory is unknown, the rule goes no further than an option each party turns on and can turn off, which drops nothing and which this condition does not govern. The source's cost is this condition: tight synchronisation leaves "fewer options" (blog, via the register). See the near miss |
| The follow-up's inputs are available to the composition when the trigger occurs, from the trigger's data or the parts' states | Well-formedness | Name each input and where the rule reads it. A follow-up whose inputs only the party can supply at that moment, such as a choice or a document it holds, cannot be a rule; see the contrast |
| The rule invokes only actions the follow-up's part allows in that state, and neither part names the other | Well-formedness | Write the rule as when–condition–then. Jackson's invariant: a synchronisation "can never make a concept do an action it would not otherwise allow" (§2.2, via the register). A follow-up that needs pending or progress state of its own belongs to an intermediary or a coordinator |
| The rule's failure and scope are stated: what parties observe when the follow-up fails or does not run after the trigger, and that states reached without the trigger are not coordinated | Well-formedness | State both in the proposed revision. The register summarises Jackson's Hugo example as a tightened synchronisation that, used carelessly, publishes a file and the files it references at different times (§4.5); by our reading, a rule coordinates only what passes through its trigger. A promise that the two actions happen together or not at all is not a rule's; see the contraindications |
| A follow-up performed by hand after the rule has run, or before the trigger, leaves a state the requirements allow | Preservation | Replay each order. Parties keep their habit after the change, so performing the follow-up again must be allowed and change nothing, and a condition over the parts' states must keep the rule from acting where the follow-up already happened |
| Every other behaviour of both parts, and of each party that reads the follow-up's part, is unchanged | Preservation | Replay each part's scenarios before and after. List the parties that read the follow-up's part or react to its changes, such as a view that counts pinned threads or an integration that listens for unpinning; they now see changes no party requested |
| The owner of the published behaviour authorises dropping the trigger without the follow-up, under the condition, for each party the rule is to apply to without its choice | Authority | Complete the [requirement change](#requirement-change) record and obtain the decision before the rule applies to any such party. The option branch drops nothing and needs no such decision; withdrawing the option, the rule or an opt-out once offered needs a record of its own (see the [recovery](#inverse-recovery)). Without the decision, the rule stays an option each party chooses, or the design stays as it is |

**Contraindications and alternatives.**

- **A party needs the trigger without the follow-up.** That is a necessary,
  explicit choice, which the `caller-obligation` key distinguishes from a
  burden. Narrow the rule's condition over the parts' states so that it
  excludes the needed cases; where no condition separates them, stop at the
  option branch, the rule as an option each party turns on, which keeps the
  promise for every party and is this entry's first stopping state, or leave
  the design as it is. The near miss is this case.
- **A new operation beside the trigger would serve the parties that omit the
  follow-up.** [Coarsen a chatty interface](entry-coarsen-a-chatty-interface.md)
  and [give cleanup one owner](entry-one-owner-for-cleanup.md) each add an
  operation or an owner beside the fine-grained calls under the existing
  contract, and help only the parties that adopt it. Their predicates can hold
  beside this entry's where the parties are client programs. Coarsening's
  holds where named callers complete one task through a series of calls to
  one supplier, sequencing the steps and holding intermediate state between
  them; their decisions between the calls could be made before the first
  call; the exchanges are caused by sequencing or per-call overhead rather
  than by a decision or invariant shared between units; and the exchanges
  cost something. Where the trigger and the follow-up exist because both
  parts encode one decision or invariant, coarsening does not hold, however
  movable the parties are, and its own contraindication regroups the units
  (see the merge row). Cleanup's holds where the follow-up releases a
  resource the trigger acquired, one scope or resource type can release it
  under the existing contract, and no caller needs release timing outside
  that scope. Where either holds, choose it when the parties that omit the
  follow-up can be moved to the new operation: every promise is kept. Choose this entry
  when they keep invoking the trigger itself, as users of an application's
  controls and clients the owner cannot change do, and the owner authorises
  the requirement change.
- **The trigger and the follow-up must happen together or not at all.** A
  rule runs the follow-up after the trigger, so a failure between them leaves
  the trigger alone. Where a requirement forbids that state, [keep the
  coordination](entry-keep-the-coordination.md) or make the two one part's
  action.
- **The follow-up needs state of its own.** Where the coordination holds
  pending work or subscribers between the parts, [insert an
  intermediary](entry-insert-an-intermediary.md); where it is a multi-step
  flow whose progress needs an owner, [orchestrate the
  flow](entry-orchestrate-the-flow.md).
- **The two parts are always used together.** Where
  [merging units that change together](entry-merge-units-that-change-together.md)
  holds for the two parts, and no party needs either alone, merging gives the
  coordination one owner inside one part. It removes the parts' separate use:
  Jackson's merge proposal in a Zoom discussion is "arguably a simpler
  solution, but it eliminates the ability to use muting in a more ad hoc way."
  (blog, via the register, CM-70).
- **The follow-up needs the party's own input, or the omission is rare or
  harmless.** Leave the design as it is; the contrast is the first case.

**Near miss.** An invented document editor lets authors accept every
tracked change at once, and asks them to turn change tracking off when they
do. Many forget, and their later edits are recorded as suggestions that the
next reviewer must wade through. A designer proposes a rule, on for every
author: when an author accepts all changes and tracking is on, turn tracking
off. The authors each
repeat the follow-up; the omission has a named harm; the rule reads only the
editor's state, invokes an action the tracking part allows, and can state its
failure; turning tracking off again is harmless; the editor's owner
authorises the change for every author. But the inventory finds authors who accept all changes
at the end of one review round and keep tracking on for the next. The
distinguishing fact is the needed-choice condition, the only clause the
proposal fails: no condition over the editor's state tells those authors from
the forgetful ones. Stop at the option branch, the rule as an option each
author turns on, or leave the design as it is.

**Forces.** Each party the rule applies to stops owing the follow-up and
cannot forget it, and the coordination is stated once, in the composition,
instead of in every party's habit and the documentation. The source's cost is
the other side of the same fact: "The tighten/loosen pair (Fig. 6) trade off
automation and control." (§3.3, via the register), and the parties have fewer
options. By our reading the costs also include a rule and its executor to
maintain; parties that see an action they did not request, including those
that only read the follow-up's part; a rule that leaves the trigger alone
when the follow-up fails; and, where the composition is stated as
synchronisations, one more rule to trace when following a series of actions.
The source concedes that its moves blur: "The distinctions between the moves
are not always as clear as they might be." (§6, via the register).

<a id="requirement-change"></a>
**Requirement change (conditional field).** Mandatory at the change that
applies the rule to any party that did not choose it, since the trigger
without the follow-up was a published behaviour, whether or not any known
party uses it and whether or not any party is known outside the change. Also
mandatory at each recovery change that withdraws something once offered: the
option to turn the rule on, the rule itself where it applies by default or to
every party, or an opt-out. Each was published when first offered. Where the
rule stays an option that each party turns on and can turn off, record that
finding instead and leave the rest empty. Each branch's record describes that
branch's own change, not the forward one. Keep the record with the campaign's
requirement record, apart from the decomposition work, so that dropping a
behaviour does not pass for a simplification.

- **Current promise:** forward, the trigger's published behaviour, which
  leaves the follow-up to the party, so that a party may perform the trigger
  without it. In a recovery, what is withdrawn: the option to have the rule
  perform the follow-up; the rule's promise that, under the condition, the
  trigger is followed by the follow-up; or the opt-out that lets a party keep
  the trigger alone.
- **Proposed revision:** forward, under the stated condition the trigger is
  followed by the follow-up, with the rule's failure and scope stated, and the
  trigger without the follow-up, under the condition, is named as dropped for
  each party the rule applies to without its choice. Where the forward change
  keeps no opt-out, the option to turn the rule off is also named as dropped
  for each party that had turned it on. Withdrawing the option or
  the rule: the trigger and the follow-up become separate actions again for
  each party the rule no longer applies to, the automatic follow-up is named
  as dropped for them, and each such party that needs the coupled result is
  named as owing the follow-up again; withdrawing the option also names the
  option itself as dropped for every party, including those that never
  turned it on. Withdrawing an opt-out: the rule applies
  to the parties that had taken it, and the trigger without the follow-up is
  named as dropped for them.
- **Classification:** whether the outcome the branch drops is a required user
  outcome, an external compatibility constraint, an incidental choice or a
  proposed revision, and the evidence. Forward and at an opt-out's
  withdrawal, that outcome is the trigger without the follow-up, and forward
  with no opt-out kept, also the chosen parties' option to turn the rule off;
  at the rule's withdrawal, it is the automatic follow-up; at the option's
  withdrawal, it is the option itself, and the automatic follow-up for the
  parties that had turned it on. Any still-published behaviour needs its
  contract owner's decision, even if labelled incidental. Only an evidenced
  never-published incidental choice, or an authorised revision, lets the
  branch proceed. An owed never-published outcome still needs its accounting
  and its owner's approval for a drop.
- **Affected consumers:** each party that performs the trigger; each party
  observed relying on the outcome the branch drops, performing the trigger
  without the follow-up or relying on the rule's follow-up, and what for; and
  each party that reads the follow-up's part or reacts to its changes. The
  finding that none uses the dropped behaviour does not retract it.
- **Authorising owner:** the party who owns the published behaviour of the
  two parts together, and the recorded decision. The move stays a proposal
  until that decision exists.
- **Alternatives that keep the promise:** forward, the rule as an option
  each party turns on; [coarsening](entry-coarsen-a-chatty-interface.md) or
  [one owner for cleanup](entry-one-owner-for-cleanup.md) where their
  predicates hold whole and the parties can be moved to the new operation;
  and leaving the design as it is. In a recovery, keeping what is
  withdrawn, and each branch's own narrower change. Withdrawing the option:
  keep it for the parties that have turned it on. Withdrawing a rule that
  applies by default or to every party: narrow its condition to exclude the
  cases now needed, or return it to an option, off by default, that the
  parties relying on it turn on, which is
  [weakening](entry-weaken-an-over-specified-promise.md)'s case where its
  predicate holds. Withdrawing an opt-out: keep it for the parties that have
  taken it. Register these as alternatives before the revision is chosen.

## Application

1. The designer names the trigger, the follow-up, the parties who perform
   both and the harm of omitting the follow-up, from traces or records.
2. The designer inventories each party's observed use of the trigger without
   the follow-up, and states the rule's condition over the parts' states so
   that it excludes every needed case. Where no condition does, or the
   inventory is unknown, the rule goes no further than the option of step 5.
3. The designer writes the rule: the trigger, the condition, the follow-up
   and the data it takes. The designer names what executes the rule, and
   states its failure and its scope.
4. Where the rule is to apply to any party without its choice, the designer
   registers the alternatives that keep the promise, completes the
   requirement change record, and obtains the owner's decision. Where it
   stays an option, the designer records that finding in the requirement
   field instead.
5. The rule is offered as an option each party turns on and can turn off, and
   each part's scenarios, a follow-up performed by hand after the rule, and an
   injected failure of the follow-up are replayed. The option branch stops
   here, at the first stopping state.
6. Where step 2 found a condition that excludes every needed case and the
   owner authorises it, the rule is applied to parties that have not chosen
   it, at the change the requirement record dates, and the documentation that
   asks parties to perform the follow-up is revised.

**Transition (conditional field).** The trigger is published and parties
outside the change perform it, by habit and by the documentation. Two
stopping states are supported. In the first, the rule is an option each party
turns on and can turn off, off by default; nothing is dropped, and parties
with it off still owe the follow-up. In the second, the rule is on by default
for every party, each of which can turn it off where an opt-out is kept, or it
applies to every party where none is kept. For each party it applies to
without its choice, the
trigger without the follow-up is dropped. The requirement record is due
before the change that turns the rule on for those parties, and the
transition is complete when that change is released. An opt-out, once
offered, is published: withdrawing it later is a requirement change of its
own. In both states, parties that still perform the follow-up by hand are
served, by the precondition that a repeated follow-up is allowed and changes
nothing. The temporary owner of the transition is the owner of the published
behaviour.

## Result

**Contracts.** Each part keeps its own state and actions and names no other
part. The composition guarantees that, under the stated condition, the
trigger is followed by the follow-up for each party the rule applies to, with
the stated failure and scope. A party the rule does not apply to, because the
condition does not hold or the rule is off for it, keeps the trigger and the
follow-up as separate actions. Where the rule applies without a party's
choice, the requirement record names the dropped behaviour and who authorised
it.

**Preserved obligations.** Preserve each part's behaviour in every scenario,
the trigger's other effects, the result of a follow-up performed by hand in
any order, and the functions of the parties that read the follow-up's part.
The trigger without the follow-up is dropped, not preserved, for each party
the rule applies to without its choice.

| Obligation | Disposition and discharger | Check |
|---|---|---|
| Perform the follow-up after each trigger, under the condition | Moved from each party the rule applies to into the rule, executed by the composition. Retained by each party outside the condition or with the rule off, counted and not credited | Replayed triggers under the condition are each followed by the follow-up; the parties still owing it are listed |
| Remember to perform the follow-up | Removed for each party the rule applies to: no party owes it there. Retained where the rule does not apply | Traces after the change show no omission under the rule, other than a stated failure |
| Perform the trigger without the follow-up, under the condition | Dropped for each party the rule applies to without its choice, on the owner's recorded authorisation, with no preservation credit. Retained where the rule is an option not chosen, or an opt-out is taken | The requirement record, dated no later than the change that applies the rule |
| Execute the rule as stated, with its failure and scope | Introduced for the composition's executor. Where an engine interprets rules, its semantics are a trusted dependency, as [connecting concepts by synchronisations](entry-connect-concepts-by-synchronisations.md) states | The rule replayed, and a failure of the follow-up injected after the trigger |
| Each part's own actions and state | Unchanged in each part; the rule invokes only actions the part allows | Each part's scenarios replayed before and after |
| React correctly to changes in the follow-up's part | Retained by each party that reads it or listens for its changes, now including changes the rule makes; counted, not credited as unaffected | Each such party's function replayed with rule-made changes |
| Offer the option to turn the rule on or off | Introduced when first offered, and published from then, whoever uses it. Dropped only at a change that withdraws it, on the owner's recorded authorisation, with no preservation credit | The requirement record for the withdrawn option |

**Costs and failure modes.** Parties lose the trigger alone under the
condition, the source's fewer options. A rule that runs the follow-up after
the trigger leaves the trigger alone when the follow-up fails. A condition
drawn too wide acts where a party needed the choice; one drawn too narrow
leaves the omission in place. Parties that read the follow-up's part see
changes nobody requested. The rule and its executor must be maintained, and
where the composition is many small rules, a series of actions is harder to
follow (the cost that [connecting concepts by
synchronisations](entry-connect-concepts-by-synchronisations.md) records).

## Check and recovery

Check **preservation** by replaying each part's scenarios before and after;
by replaying the trigger with the condition true and false, the follow-up
performed by hand before the trigger and after the rule has run, and a
failure of the follow-up injected after the trigger; and by replaying the
functions of the parties that read the follow-up's part. A party the rule
applies to without its choice, found after the change to need the trigger
alone, falsifies the needed-choice condition; a party that needs it under the
option branch leaves the rule off.
These are proposed checks, not results.

Check **improvement** by replaying a recorded period of triggers. The
permitted boundary is the parties the rule applies to: for them, count the
triggers under the condition that are not followed by the follow-up, which
must be none but stated failures. Count the parties that still owe the
follow-up, those outside the condition or with the rule off, rather than
crediting the move with them. Then change the follow-up once, such as the
data it takes, and confirm that the change lands on the rule, not on each
party's habit or the documentation. Falsifiers include a trigger under the
condition, for a party the rule applies to, with no follow-up and no stated
failure; a part edited to name the other; and a rule needed per party. The
first stopping state, with any mix of parties turning the rule on or leaving
it off, is supported, not a falsifier.

<a id="inverse-recovery"></a>
**Inverse/recovery.** While the rule is an option, each party can turn it off,
and nothing else changes; that is party rollback only. Withdrawing the option,
the rule or an opt-out once offered drops a published behaviour, so it needs
that branch's requirement record, due before the change that withdraws it.
After the rule applies to parties that did not choose it, removing or
narrowing it is Jackson's Loosen, the stated dual (§3.3, via the register).
It is [weakening an over-specified
promise](entry-weaken-an-over-specified-promise.md) only where that entry's
predicate holds whole: the always-on follow-up is classified as not a needed
outcome, and the weaker promise itself serves each party that needs the
coupled result, as a narrower condition that still covers its cases or an
option it turns on, or no party needs it. That entry's stronger variant is
only its transition, which its owner may retire, so it does not serve a lasting
need. Where removing or narrowing the rule instead hands the follow-up back to parties that need the coupled
result, the coordination is transferred, not removed: each such party owes
the follow-up again, the caller obligation this entry removed. That branch is
not weakening's case. Its requirement record names the automatic follow-up as
dropped for those parties, and its improvement claims count them as owing the
follow-up.

<a id="relations"></a>
## Relations

Targets without admitted entries are deliberately named, unlinked
alternatives.

| Type | Target | Condition and reason |
|---|---|---|
| `alternative-to` | Baseline: leave as is | The omission is rare or harmless, a party needs the trigger without the follow-up and no condition separates it, the follow-up's inputs are only the party's, or the owner does not authorise the change |
| `alternative-to` | Offer the rule as an option each party turns on (unlinked) | Some parties need the trigger alone and no condition over the parts' states separates them, or the owner will not drop the behaviour; keeps the promise and helps only the parties that turn it on. It is also this entry's option branch and first stopping state, which the route admits and which needs no owner's decision |
| `alternative-to` | [Coarsen a chatty interface](entry-coarsen-a-chatty-interface.md) | That entry's predicate holds whole: named callers complete one task through a series of calls to one supplier, sequencing the steps and holding intermediate state between them, with decisions they could make before the first call, exchanges caused by sequencing or per-call overhead rather than by a decision or invariant shared between units, and a cost; and the parties that omit the follow-up can be moved to the coarse operation. The fine-grained operations stay, so every promise is kept. Where a shared decision or invariant causes the exchanges, coarsening does not hold; the merge row applies where merging's predicate does |
| `alternative-to` | [Give cleanup one owner](entry-one-owner-for-cleanup.md) | That entry's `caller-obligation` predicate holds: the follow-up releases a resource the trigger acquired, one scope or resource type can release it under the existing contract, and no caller needs release timing outside that scope; and the parties can be moved to that owner |
| `alternative-to` regroup | [Merge the two parts](entry-merge-units-that-change-together.md) | That entry's predicate holds for the two parts, and no party needs either part alone; one part then owns the coordination, and the parts' separate use is lost |
| `composes-with` | [Connect concepts by synchronisations](entry-connect-concepts-by-synchronisations.md) | The parts are concepts whose composition is already stated as synchronisations, or that entry's predicate holds for them; the tightening is one more rule, under that entry's rule-expressible, no-atomic-pair and trusted-semantics conditions |
| `inverse-of` | [Weaken an over-specified promise](entry-weaken-an-over-specified-promise.md) | Jackson's Loosen (§3.3): parties come to need the trigger without the follow-up, or the automation no longer fits, and that entry's `requirement-coupling` predicate holds whole for the rule's promise: the follow-up that always accompanies the trigger is the promised property coupling the parts, classified as not a needed outcome; a weaker promise (a narrower condition, an option, or no rule) lets the parts act apart and itself meets every party's needed outcome, a party that needs the coupled result being served by a narrower condition that still covers its cases or by an option it turns on, or no party needing it; and the owner authorises. No party is handed the follow-up |
| `inverse-of` | Hand the follow-up back to the parties (unlinked) | Jackson's Loosen where removing or narrowing the rule leaves parties that need the coupled result to perform the follow-up themselves: the coordination is transferred to each of them, restoring the caller obligation this entry removed, not removed. A requirement change under this entry's recovery record. Not weakening's case, whose weaker promise must meet every consumer's needed outcome |

## Evidence

**Origin.** Adapted from Jackson's Tighten, via the catalogue-moves register's
CM-60. The routing predicate, preconditions, near miss, cases, application
steps, transition, obligations and field structure are our synthesis. They
are not quotations or claims that the cited author endorsed this entry. No
source code, diagram or long passage is reproduced, and the source's wording
is not adapted.

| Claim | Support and limits |
|---|---|
| Tightening increases the synchronisation between concepts, and loosening weakens it; the two are a dual pair | "Tighten increases the synchronization between concepts; loosen weakens it." (blog); the dual pair (NFM 2022 §3.3). Via the catalogue-moves register, CM-60 and its §4 inverse table (A: worked examples from familiar products). Supports the mechanism and the `inverse-of` row |
| The before-condition is two concepts used together and coordinated by hand, with a follow-up that parties forget | The register's before-condition for Tighten, and the Zoom example: "Unfortunately, people often forget to lower their hands" (§5.4). Via the register, CM-60 (A). Supports the entanglement, the signals and the harm condition |
| Tightening trades control for automation: parties do less and have fewer options | "The tighten/loosen pair (Fig. 6) trade off automation and control." (§3.3); "With tight synchronization, the user does less but also has fewer options." (blog). Via the register, CM-60 (A). Supports the Forces, the needed-choice condition and the requirement kind |
| A synchronisation cannot make a concept act as it otherwise would not; it only restricts which actions happen | "Synchronization can never make a concept do an action it would not otherwise allow, and can therefore only restrict which actions happen." (§2.2). Via the register, CM-60 (A). Supports the allowed-actions condition, the unchanged parts in the Result, and our reading that tightening always drops a behaviour: the trigger without the follow-up |
| A tightened synchronisation used carelessly can leave related actions apart | The register's summary of Jackson's Hugo example: a tightened synchronisation that, used carelessly, publishes a file and the files it references at different times (§4.5). No quotation is recorded. Supports, by our reading, the failure-and-scope condition |
| Merging the parts instead removes their separate use | Jackson's Zoom merge proposal, "arguably a simpler solution, but it eliminates the ability to use muting in a more ad hoc way." (blog). Via the register, CM-70 (A). Supports the regroup row's cost; the register does not record which problem that proposal addresses |
| The moves are not always distinct | "The distinctions between the moves are not always as clear as they might be." (§6), and the Keynote history, a split in the paper (§4.1) and a loosening in the 2024 workshop slides. Via the register, CM-60 (A). This entry classifies a case by its predicate, not by the source's label |
| The routing answer, the needed-choice, available-inputs, failure-and-scope, repeated-follow-up and authority conditions, the requirement trigger on publication, the two stopping states, the near miss, the cases and the obligations | New synthesis. The requirement branch applies the pattern settled by `seed-contract-weakening-k142`, as in `carry-context-in-the-message-payload` |
| This catalogue form improves selection or transfer | Hypothesis only; no application or comparative result for this entry |

The mechanism source is advocacy-level (A): worked examples from familiar
products and the author's observation of designers. No source read measures
whether tightening pays off, how often parties need the dropped behaviour,
or what parties who read the follow-up's part make of rule-made changes.

**Distinctions.** [Connect concepts by
synchronisations](entry-connect-concepts-by-synchronisations.md) states
interactions that already exist, buried in parts that call each other's
implementation, and preserves every feature's behaviour. Its predicate fails
here as written: before tightening, the parts do not interact in the system at
all, and the parties coordinate them. This entry starts where that one ends
and changes which interactions exist, so the two compose. [Define errors out
of existence](entry-define-errors-out-of-existence.md) absorbs a recovery that
callers repeat for one error outcome; the follow-up here is an action after a
successful trigger, not a recovery, so its first clause fails. [Assign each
condition to its authority](entry-assign-obligation-to-its-authority.md)
restates a contract condition that several callers check, or that a party
cannot observe, so that the one participant that can observe and control its
evidence discharges it. The parties here can observe and control the
follow-up and do not check a condition; they perform an action, so that
entry's first clause fails. [Coarsen a chatty
interface](entry-coarsen-a-chatty-interface.md) and [give cleanup one
owner](entry-one-owner-for-cleanup.md) can hold beside this entry for client
programs, and the contraindications state what chooses: whether the parties
that omit the follow-up can be moved to a new operation, under the existing
contract, once coarsening's cause-of-exchanges exclusion is met. [Weaken an
over-specified promise](entry-weaken-an-over-specified-promise.md) carries
the loosening side where no party is handed the follow-up, and is this
entry's inverse there; loosening that hands the follow-up back transfers the
coordination and is an unlinked inverse.

**Kinds considered.** The register proposed `implicit-composition` as the
primary kind: the coordination the parties perform is stated nowhere in the
system. Its question, whether the required composition needs a shared mutable
state owner, does not tell tightening from loosening, and the rule holds no
state of its own unless an engine interprets it, which [connecting concepts by
synchronisations](entry-connect-concepts-by-synchronisations.md) already
routes. The route follows `caller-obligation`, whose question answers `yes`
before tightening and `no` after it. The register's secondary kind,
`requirement-coupling` (the degree of automation promised), is the loosening
side's, where the promise forces the parts to act together; it is the route of
the inverse. A reader who classifies the case under either keeps that
rationale and reaches this entry by key or through the inverse's relation.

**What the source preserves.** Jackson's moves change a concept design and,
by our reading, state what the changed design permits rather than what a
refactoring preserves; register §8.1 asks each admission to state the
invariant for its own scale. His invariant says what tightening keeps: each concept's own actions,
since a synchronisation cannot make a concept act as it otherwise would not.
What it removes is a history the application allowed, the trigger without the
follow-up. This entry records that as dropped, with no preservation credit,
and its preservation conditions (each part's scenarios, a follow-up performed
by hand in any order, the parties that read the follow-up's part) are its
own.

**Mining provenance.** Exact material used: the catalogue-moves register
`docs/research/catalogue-moves-a.md`, CM-60, CM-70 (the Zoom merge trade-off),
§1 (access and licences), §4 (inverse pairs) and §8.1. The register's access
was full for Jackson's preprint, blog posts and three talk decks; the book was
not read. The quotations are the register's, which it checked against its
saved source texts. No licence was found for this material (register §1), so
nothing here adapts its wording. The register records the Keynote history
and the Hugo example by summary only, and they are cited that way.

**Lifecycle/trial rationale.** Active after mining admission. Untested,
because no actual application of this entry has been recorded. Known uses of
this exact entry: none. Jackson's product examples remain source evidence
only.

**Admission record.** Author and admitter of revision 1: the commissioned
admission session `composition-tighten-loosen-k251`. Author and admitter of
revision 2: `composition-tighten-loosen-k254`, integrating review
`composition-tighten-loosen-k253`. Both act under the repository owner's
commission for the catalogue's admission leaves (`catalogue-breadth-k20`).
Author and admitter of revision 3:
`publication-scoping-incidental-label-c-k554`, under the commission for the
catalogue's maintenance leaves (`catalogue-breadth-k20`).
Independence: **self-admitted** — each revision's author and admitter are one
session, so admission supplies no independent support.
Rationale: the full entry was read against the entry form.
`caller-obligation` answers `yes`, because the predicate requires parties
that each perform the follow-up after the trigger, and the answer is `no`
after the move for the parties the rule applies to. The needed-choice and
authority clauses govern each party the rule is to apply to without its
choice, so the option branch, off by default and dropping nothing, is
admitted by the route and reaches the first stopping state through
Application step 5. The
predicates of `connect-concepts-by-synchronisations`,
`define-errors-out-of-existence` and `assign-obligation-to-its-authority` were
each read as written and fail here; those of `coarsen-a-chatty-interface` and
`one-owner-for-cleanup`, restated whole (coarsening's with its
cause-of-exchanges exclusion), can hold beside this one for client programs,
and the overlap is chosen by whether the omitting parties can be moved to a
new operation under the existing contract. Weakening's
`requirement-coupling` predicate holds for loosening only where the weaker
promise itself serves each party that needs the coupled result, by a
narrower condition or an option it turns on, or none needs it; weakening's
stronger variant is only its transition and serves no lasting need.
Loosening that hands the follow-up back transfers the coordination and is an
unlinked inverse. The Boundary effect separates
nothing, so no regroup is owed; the merge row is typed regroup because it is
one. `kind: requirement` triggers the `requirement` field, which is present,
triggered on publication, and describes the forward branch and each recovery
branch (the option, the rule and an opt-out withdrawn) on its own terms; the
`transition` field is triggered by a published trigger that parties outside
the change perform. The tracked-changes near miss tests the needed-choice
(preservation) condition, the only clause its proposal, on for every author
with the owner's authorisation, fails; the
expense contrast tests the available-inputs (well-formedness) condition. The
evidence register holds the record.

**Revision record.** Substantive revision 3 follows revisions 1 and 2.
Substantive revision 1 was the first admitted text.
Substantive revision 2 scopes the route's needed-choice and authority clauses,
their preconditions and Application steps 2, 4, 5 and 6 to the parties the
rule applies to without their choice, so that the option branch reaches its
stopping state, and states the near miss's proposal as on for every author
and the falsifier as scoped to those parties (review k253 F1); narrows the
linked `inverse-of` row and the recovery to loosening under weakening's whole
predicate, in which the weaker promise itself serves each party that needs
the coupled result, and adds an unlinked `inverse-of` row for loosening that
transfers the follow-up back (F2); makes the requirement record describe the
forward branch, including a dropped option to turn the rule off, and each
recovery branch by its own current promise, revision, classification,
consumers and alternatives (F3); and restates coarsening's predicate whole, with its
cause-of-exchanges exclusion, in the contraindication, the requirement
record's alternatives, the Relations row and the Distinctions (F4).
Substantive revision 3, by `publication-scoping-incidental-label-c-k554`,
repairs the requirement record's Classification line under the guide's
Conditional fields rule: any still-published behaviour, whether the trigger
without the follow-up, the option, the rule or an opt-out, needs its contract
owner's decision even if labelled incidental, so that only an evidenced
never-published incidental choice or an authorised revision lets the branch
proceed, and an owed never-published outcome still needs its accounting and its
owner's approval for a drop. The publication-keyed trigger, the Transition, the
Affected consumers line, the obligations, the recovery, the near miss and the
examples were read whole and left, since each already keys the record on
publication and the option branch drops nothing. No route, signal, alias,
relation or quotation changed. The recovery's sentence on weakening's stronger
variant now says its owner may retire it, matching weakening's revision 3,
where it said the variant was retired once no consumer relies on it. Revision 2
had no recorded application, so no exposure is carried.
Consumers identify this text by its enclosing VCS commit or export digest.

**Agent premise.** The human-era premise is that people forget a follow-up,
and that automation relieves their memory at the cost of their options. Where
the parties are agents calling an application's operations, an agent may not
forget within one task, but each new context must be told the protocol again,
and an omission in the instructions repeats in every run. That is a
hypothesis for the trials. An agent can write the rule and the inventory
cheaply; it cannot decide which parties' options to give up. That decision
stays with the owner of the published behaviour, whoever writes the rule.

## Examples

**Invented positive case.** In the team-chat application above, traces show
that most members who resolve a pinned thread unpin it within a day, and the
rest never do. The inventory finds no member or integration that keeps a
resolved thread pinned on purpose, and one integration that posts a message
when a thread is unpinned. The rule is: when a thread is resolved and it is
pinned, unpin it. Unpinning an unpinned thread is allowed and changes
nothing. The application's glue code runs the rule and states that, if
unpinning fails, the thread stays pinned and resolved, as it would have
before. The rule ships as a channel setting, off by default. The owner then
authorises turning it on by default for every channel, with a setting that
turns it off, and the requirement record naming the dropped behaviour, the integration's new
rule-made messages and the retained opt-out. Replay resolving pinned and
unpinned threads, members who unpin by hand before and after resolving, and
an injected unpinning failure.

**Invented contrast.** An invented expenses application asks employees to
attach receipts after they submit a claim, and many forget, so claims bounce.
A rule that attaches a receipt when a claim is submitted looks like the same
fix. But the receipt is the employee's document, and nothing in the
application's state says which one it is. This tests the available-inputs
condition, not the near miss's needed choice: no rule can perform the
follow-up. Leave the design as it is; a reminder, or a claim form that
requires a receipt before submission, is a different change with its own
requirement record.
