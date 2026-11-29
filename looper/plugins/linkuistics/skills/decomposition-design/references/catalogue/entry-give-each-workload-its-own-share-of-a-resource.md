---
id: give-each-workload-its-own-share-of-a-resource
substantive-revision: 5
title: Give each workload its own share of a shared resource (bulkheads)
kind: re-conception
entanglements: [missing-decision]
origin: adapted
lifecycle: active
trial: untested
admission: self-admitted
aliases: [bulkheads]
conditional: [requirement, transition]
---

# Give each workload its own share of a shared resource

Adapted from candidate CC-37 of the catalogue-coordination mining register
(`docs/research/catalogue-coordination-a.md` in the Grove repository), which
read Nygard's *Release It!* Bulkheads pattern through the author's slides and
Neri et al.'s refactorings for microservice smells in full. Both are
summarise-only, so this entry summarises them and quotes only the register.
The cases below are invented. They are not executions or results. Selection
comes first: read the route, its preconditions and the near miss before the
application. The [guide](guide.md) owns the vocabulary, questions and
counter-move rules that this entry answers to.

Here a **workload** is the work that draws on a resource on behalf of one
party or for one purpose, such as the requests of one client group or the
calls to one supplier. Several workloads draw on one pool of a resource, such
as threads, connections, processors or servers, and nobody has decided how
much of it each may hold. One workload's surge, or its work waiting on
something slow while it holds units, can take the whole pool, and the other
workloads stall with it. The move makes that decision: it gives each
workload, or each group of workloads whose failures may be joined, its own
share of the pool, enforced apart from the others and sized from what that
workload is owed, and it names what a workload's work ends in when its share
is used up. A surge or a slow supplier then exhausts one share, and the other
workloads keep theirs.

The move buys that containment with pooled capacity: units idle in one share
cannot serve another workload's surge. Where a workload's work is published,
the outcome past its share replaces the service it got from units that the
other workloads left idle, whether or not a known consumer relied on it. That
branch earns no preservation credit, and proceeds only once its
[requirement change](#requirement-change) record is complete.

## Selection

**Entanglement.** An invented ticketing service runs one pool of a hundred
worker threads. Three workloads draw on it: seat searches from the website,
which are owed an answer within a second; bookings, each of which calls a
payment supplier with a two-second time limit; and a partner's availability
feed, which arrives in bursts. The pool's size was chosen, but nobody has
decided how many threads any workload may hold. When the partner sends a
burst, or the payment supplier slows so that every booking holds its thread
for two seconds, that workload takes every thread, and searches queue behind
it and miss their second. A surge or a slow supplier of one workload has
become a failure of the others, and no party decided that it should.

### Route: missing-decision

**Choose when:** Several workloads, each named by the party or purpose it
serves, draw on one pool of a resource whose units any of them can hold, such
as threads, connections, request slots, processors or servers; no share of
the pool has been chosen for any workload or for a group that includes it, in
the code, the configuration in force or the design record, so a workload holds
as much of the pool as it takes; one workload can hold all of the pool, by a
surge in its demand or by holding units while its work waits, at a time when
another workload is owed work that needs part of it, either an outcome within
a stated time or an availability that a party is promised; the pool can be
divided into shares, each enforced apart from the others, with each piece of
work assigned to its share by a fact known when it arrives; and an outcome
can be named for a workload's work when its share is used up, which the
parties it serves can be told. Where a workload's work is published and what
it gives when its demand passes its share would change, the owner of that
work also authorises the recorded [requirement change](#requirement-change).
Check [the preconditions](#conditions), especially the chosen-share,
exhaustion, enforcement and shared-pool conditions.

**Predicate origin:** adapted. **Evidence:** [Evidence](#evidence), mechanism
claim. The division into pools, processors or servers, its capacity price and
its governance are Nygard's, and the partitions within which a failure stays
are Neri et al.'s, all via the register's CC-37. The chosen-share,
exhaustion, enforcement and shared-pool conditions are our synthesis.

**Routing answer:** yes.
**Question revision:** 1.
**Routing rationale:** the `missing-decision` question asks whether the
missing decision concerns composition between parties. The missing decision
here is how much of a shared pool each workload may hold, and so how one
workload's surge or slow supplier reaches the others, which compose only
through the pool; it concerns their composition, and the route requires
several workloads. Where one workload alone draws on the pool, there is no
composition to decide, and the entry is outside the `yes` stream; it is not
offered under `no`. The answer does not tell this move from resizing a share
already chosen; the route's chosen-share clause does, since the vocabulary's
`missing-decision` key excludes a known but costly or contradictory decision.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

**Boundary effect:** parameter-dependent; the trigger is the delivery that
enforces the shares. Before, the pool's owner arbitrates every unit among all
the workloads by contention: whichever work takes a unit first holds it. Where
each share is a pool of its own, processors bound to it or servers dedicated
to it, the one pool's arbitration is divided across as many units as there are
shares, each arbitrated apart under its own interface, and a responsibility
under one owner is separated. Where the shares are limits on each workload's
holdings in the one pool, checked before a unit is taken, the pool's owner
keeps the arbitration and enforces the limits through its own acquisition
interface, and nothing is separated. An undecided delivery is treated as
separating. Either way, no current-unit regroup is owed: the baseline already
holds the arbitration in one unit under one owner, so there are no baseline
units to combine, and the one pool is the baseline itself. Recombining shares
that the move created is the inverse (see [Relations](#relations)). Keeping
one pool under an admission policy is an ordinary alternative, not a regroup.

<a id="conditions"></a>
### Conditions and route scope

The route above is this entry's only tag; every condition applies to it.

**Signals:**

- `missing-decision`: an incident or a trace shows one workload's surge, or
  its waits on a slow supplier, followed by other workloads that share its
  pool becoming slow or failing, though their own demand and suppliers did
  not change.
- `missing-decision`: while one workload's work is slow, every unit of a
  pool of threads, connections or request slots is held by that workload's
  work, and the work of other workloads waits for a unit.
- `missing-decision`: a pool that several workloads draw on has an overall
  size in its configuration, and no limit for any workload is set in the
  code, the configuration or the design record.

| Precondition | Type | Evidence needed; enabling work if absent |
|---|---|---|
| Several workloads draw on one pool whose units any of them can hold | Well-formedness | Name the pool, its unit and its size, and each workload that draws on it, by the party or purpose it serves. If one workload alone draws on the pool, no other is exposed to it, and the move does not apply; see the near miss |
| No share of the pool has been chosen for any workload, or for a group that includes it | Well-formedness | Read the code, the configuration in force and the design record. The pool's overall size, or a limit that a library or platform sets for every user alike, is not a share: it bounds the pool, but no one decided how the pool is divided among the workloads. A share chosen for a workload fails this condition whether or not it fits what the workload is owed: resizing it is a known decision, which the guide's vocabulary distinguishes from a missing one, and it is outside this entry. Where the record cannot tell whether a share was set, the condition is unknown; read the configuration that the running system uses |
| One workload can hold all of the pool while another workload is owed work that needs part of it | Quality | Name the workload that can take the pool and how: a surge in its demand, or units held while its work waits on something slow, such as a supplier, a lock or a disk. Name the other workload and what it is owed: an outcome within a stated time, or an availability that a party is promised. Observe the pool with the first workload surging, and then with its supplier slow. If no workload's demand and holding time together can reach the pool's size at any rate the system accepts, or no workload is owed anything that the pool's exhaustion would deny, the shares remove no harm. An unsupported prediction makes this a probe candidate |
| The pool can be divided into shares, each enforced apart from the others, and each piece of work assigned to its share when it arrives | Well-formedness | Name the mechanism: a separate pool of threads or connections for each share, processors bound to each, servers dedicated to each, or a limit on each share's holdings in the one pool that is checked before a unit is taken. Name the fact, known when work arrives, that assigns it to its share, such as its client or the supplier it calls. If the resource cannot be divided, as with one lock or one thread that serves every request in turn, or the work's workload cannot be told when it arrives, the move does not apply as stated |
| Every other pool that the workloads' work holds while it runs is divided the same way, or is listed as still shared | Quality | List the pools beneath the divided one: the connections to a database or a supplier that every share's work uses, a disk, a lock. A workload that exhausts a listed pool still stalls the others there, so the shares move the exhaustion rather than remove it. Divide each such pool the same way, or record it as still shared, with the harm left in it |
| An outcome can be named for a workload's work when its share is used up, which the parties it serves can be told | Well-formedness | Name it: the work waits for a unit of its own share within a stated bound and then gets a stated outcome; or it is refused at once; or it is deferred, with how the parties it serves learn when it ends; or it gives a stated degraded result. Where work can find a share used up after it has begun, for example when it needs a second unit from another divided pool, name the outcome at that point too, including any effect already applied. If no outcome but the work's completion will do for a workload whose share can be used up, the coupling comes from what it is owed; see the contraindication for a workload owed completion at any demand |
| Whenever each workload's demand is within its share, its work ends as it did before, once the transition window has ended | Preservation | Compare each workload's outcomes before and after, with each workload's demand within its share, including its failures. The window itself is exposure, which the Transition field names: a limit in the one pool that counts every unit held can avoid it by the change's timing, and otherwise an outcome within a share that the window can deny is dropped for the window, on the authorisation the obligation accounting names |
| Changing a published outcome is authorised, and the shares are decided by a party with authority over every workload they divide | Authority | Where a workload's work is published and what it gives when its demand passes its share changes, its owner decides, and the [requirement change record](#requirement-change) is completed first. Where the workloads have different owners, the shares and their order of priority are decided by a party with authority over all of them, or agreed by their owners, and the record names who |

**Contraindications and alternatives.** If one workload alone draws on the
pool, its exhaustion harms only that workload, and this entry does not apply;
where its work waits on a remote call, whether that call needs a bound is
[stating a failure rule for a remote
call](entry-state-a-failure-rule-for-a-remote-call.md)'s question. Where a
workload holds units while it waits on a remote call with no bound chosen,
that entry's predicate can hold as well: a bound limits how long each wait
holds a unit, and does not stop many waits within it from holding them all,
which is where the two compose; each is taken on its own predicate. If a
workload whose share can be used up is owed completion at any demand, a share
breaks that promise whenever its demand passes the share: leave the pool
shared, and record that each workload's promise depends on the others'
demand. If the harm is to a checked property of components on one platform
that differ in the assurance their failures demand, and one mechanism can be
assured to the highest level among them, [partition them under one separation
mechanism](entry-partition-components-under-one-separation-mechanism.md) on
that entry's own predicate; this entry claims no assurance. If service from
idle units must be kept, keep one pool and let its owner arbitrate it under
an admission policy that lets a workload use units the others leave idle (the
admission-policy row in [Relations](#relations)): it keeps pooled capacity, and does
not reclaim units already held by work that waits. If a share has already
been chosen, this entry does not apply: resize it against what the workload
is owed as the known decision it is. If no workload can hold the whole pool,
or nobody is owed anything its exhaustion would deny, leave the design as it
is.

**Near miss.** An invented reporting job runs alone in its own process with
a pool of eight threads, and each thread reads from a data warehouse. When
the warehouse slows, all eight threads wait on it and the job runs late.
Nobody decided how the pool is shared, which looks like a pool that one slow
supplier exhausts with no share chosen. But only one workload draws on the
pool: nothing else in the process needs a thread, and the lateness is the
job's own. The several-workloads condition fails. Whether the job's calls to
the warehouse need a bound is another entry's question, asked on its own
predicate.

**Forces.** Each workload can exhaust only its own share, so a surge or a
slow supplier of one workload reaches the others no further than the pools
left shared. The price is pooled capacity, since units idle in one share
cannot serve another's surge; shares that have to be sized and kept, where
one too small fails work that the pool would have served and one too large
protects nobody; an outcome past each share that the parties a workload
serves must handle; a decision on priorities across the workloads' owners;
and the pools beneath that stay shared unless they are divided too. (The
capacity price, the governance across organisational boundaries and the
sizing as an economic decision are Nygard's, via the register, CC-37; the
rest is our synthesis.)

## Application

1. The designer names the pool, its unit and its size; each workload that
   draws on it, by the party or purpose it serves; what each workload is
   owed; and the workload that can take the pool, with how it does so.
2. The designer confirms that no share has been chosen, by reading the code,
   the configuration in force and the design record, and names the pool's
   overall size and any limit that applies to every user alike.
3. The designer groups the workloads: each gets a share of its own, or
   workloads whose failures may be joined share one, so that a failure
   reaches at most the workloads in its group. The designer sizes each share
   from what its workloads are owed and how long their work holds a unit,
   weighing what each is worth to the parties it serves, and records the
   reason with each size.
4. The designer names the outcome for a workload's work past its share.
   Where the workload's work is published, the requirement change record is
   completed first. Where the workloads have different owners, the party
   with authority over all of them, or their owners together, decide the
   shares and their priority.
5. Each share is enforced apart from the others, by its own pool, its own
   processors or servers, or a limit on its holdings checked before a unit
   is taken, and each piece of work is assigned to its share by a fact known
   when it arrives.
6. The designer lists every other pool that the work holds while it runs,
   and divides each the same way or records it as still shared.
7. The shares, their sizes and reasons, the outcome past each and the pools
   left shared are recorded in the design record, so the decision is no
   longer missing.

**Transition (conditional field).** The parties that each workload serves
act on what its work gives them, and today a workload in a surge can be
served from units the others leave idle. No state of theirs moves: the
change is in what a workload's work gives when its demand passes its share.
A workload's outcome past its share takes effect only after its requirement
change record is complete and the parties it serves have been told. A party
that cannot act on the outcome is listed in the record, and the workload's
owner decides before the share takes effect.

*Stopping states.* The one shared pool and the full set of shares are
supported stopping states. A share given to some workloads changes the rest
as well: the units reserved for it are no longer open to them, so the
workloads still sharing what remains hold, together, a smaller pool than
before, past which their work waits or fails where it was served. A state in
which some workloads have shares and the rest share what remains is
therefore the move applied with the rest as one group (Application step 3),
and it is a supported stopping state only when that remainder meets the
move's conditions as a share does: it is sized against what its workloads are
owed, the outcome past it is named, and, where their work is published and
what it gives past the remainder changes, its requirement change record is
complete and its parties told, before the first share is given. Otherwise the
partly divided pool is not a stopping state.

*Work that holds units when a share takes effect.* A limit checked before a
unit is taken binds only work that takes a unit afterwards: it does not
reclaim units already held, and neither does dividing a pool whose units are
held. Until, in every divided pool, no unit is held that the shares' limits
do not count, no share holds more than its size, and no work admitted before
the change can still take a unit that the shares' limits do not count, the
containment in the Contracts does not hold. That window is the intermediate
composition, and this one test is both its end and its retirement. Its last
part needs evidence that no observation of the pools supplies: work admitted
before the change can hold no unit for a while and then take one, through the
old pool or a pool beneath, when it needs a further unit after it has begun.
The evidence is that such work has completed, that each unit it can still
take passes the limit of its own workload's share, or that every path by
which it would take an uncounted unit is closed to it. In the last case the
outcome that work then gets, with any effect it has already applied, is one
the window can deny, accounted for as below. A count of the units held, however
long it is observed, is not that evidence. Under a limit in the one
pool, new work of a workload whose earlier work already holds its share or
more gets the outcome past its share, and work of a workload within its share
can wait for units still held by another's earlier work and, where the
outcome past its share is a bounded wait, receive that outcome. Under
separate pools, a workload's earlier and new work together can hold more
than its share, across the old pool, its new one and any pool beneath them,
and work within another's share can be denied wherever it needs units that
earlier work still holds, such as the old pool's units before they are given
to the new pools, or a pool beneath. The Preservation condition is not
established in the window.

Whether a window exists depends on the delivery. A limit on each share's
holdings in the one pool that counts every unit each workload's work holds,
including units taken before the limit took effect, which requires that work
admitted earlier can be assigned to its workload, leaves no unit uncounted,
so the pool's owner can avoid the window by making the change take effect
only at a moment when the units held, workload by workload, fit the shares,
checked as the change takes effect rather than before it. Separate pools, processors
or servers, and a limit that does not count units taken before it, do not
count what earlier work still holds: a new share admits up to its size
whatever its workload's earlier work holds in the old pool, and the old
pool's units are no part of any share. Fitting the sizes then does not avoid
the window; it lasts until no work admitted before the change holds, or can
still take, a unit that no share counts. For separate pools that is not
reached when the old pool holds no such work, but only when, beside holding
no uncounted unit, that work has completed, takes its further units under
its own workload's share's limit, or can no longer take an uncounted unit
from the old pool or any pool beneath. Where a window exists, an outcome within a workload's share that the
window can deny is dropped for the window, with no preservation credit, on
the authorisation that the [requirement change](#requirement-change) and the
obligation accounting name, obtained before the change takes effect, like
the gate on an outcome past a share. A change planned with no window that
finds holdings over the shares as it takes effect has a window, and waits
until that authorisation exists. The pool's owner records whether the change was
taken with no window or with one. A bound on how long earlier work runs as a
whole limits the window, where reaching it ends that work and its further
takes, and not only the wait of a party it serves. A bound on how long it holds a unit, such as a bound
on a remote call's wait, does not by itself, since the work can take another
unit afterwards. Where no bound on the work exists, the pool's owner names
how the window ends. The pool's owner owns
the window. Merging the shares back into one pool is safe during or after
the window, since it returns units to contention rather than holding any;
withdrawing some shares leaves a partly divided pool, supported only as the
stopping states above allow; where
an outcome past the share was published, restoring pooled service is the
contract change named under Inverse/recovery.

<a id="requirement-change"></a>
**Requirement change (conditional field).** Mandatory when a workload's work
is published and what it gives changes: past its share, service from units
that the other workloads left idle is replaced by the stated outcome; or,
where the change is taken with a transition window (see the Transition
field), an outcome within its share that the window can deny is lost until
the window ends. Publication triggers the record even where every known
consumer is inside the change. Where the workload's work was never published
and every consumer is inside the change, record that finding instead; where
a window can deny an outcome within a share that a party inside the change
is owed, also name that party, the window and the pool owner's approval, and
leave the rest empty. Keep the record with the campaign's
requirement record, apart from the decomposition work, so that dropping
pooled service does not pass for a simplification.

- **Current promise:** each workload's published outcomes, as stated, and
  any observed behaviour that the parties it serves rely on, such as being
  served during a burst from capacity the other workloads leave idle.
- **Proposed revision:** the shares, their sizes and the outcome past each,
  with service from units outside a workload's share named as dropped; and,
  where the change is taken with a window, each outcome within a share that
  the window can deny named as dropped until it ends, with the bound on its
  length or how it ends.
- **Classification:** whether service from units outside the share is a
  required user outcome, an external compatibility constraint, an incidental
  choice or a proposed revision (DM C58), and the same for each outcome
  within a share dropped for a window, with the evidence. Any still-published
  promise needs its contract owner's decision, even if labelled incidental.
  Only an evidenced never-published incidental choice, or an authorised
  revision, lets this branch proceed. An owed never-published outcome still
  needs its accounting and its owner's approval for a drop.
- **Affected consumers:** each party served by a workload whose share can be
  used up, and each party served by work within a share that a window can
  deny, what it does when it is served late or refused, and whether it can
  act on the stated outcome.
- **Authorising owner:** the party who owns the workload's published
  outcomes, and the recorded decision; where the workloads have different
  owners, the agreement on shares. The branch stays a proposal until that
  decision exists.
- **Alternatives that keep the promise:** leave the pool shared; keep one
  pool under an admission policy that lets a workload use units the others
  leave idle, where that policy keeps the promise; take the change with no
  window, where the delivery allows it (see the Transition field), which keeps
  each outcome within a share through the change but not service past it; or
  leave
  the design as it is. Register these as alternatives before the revision is chosen.

## Result

**Contracts.** Once the transition window has ended (see the Transition
field), each workload's work holds units of its own share only, and of the
pools listed as still shared. Within its share, its work ends as it
did before. Past its share, its work gets the stated outcome, and the other
shares are untouched. A surge or a slow supplier of one workload exhausts its
own share and any pool left shared, and no other share. Where a published
outcome changed, the requirement record names the dropped service from idle
units, any outcome within a share dropped for the window, and who authorised
them.

**Preserved obligations.** Preserve each workload's outcome whenever its
demand is within its share, once the transition window has ended.

| Obligation | Disposition and discharger | Check |
|---|---|---|
| Decide how much of the pool each workload may hold, and what its work ends in past that | Introduced for the pool's owner, with the workloads' owners where they differ. Before the move no party owed it: that is the missing decision | The shares, their sizes and reasons, and the outcome past each in the design record |
| Keep each workload's work within its own share | Introduced for the mechanism that enforces the shares | A test with one workload surging, and then with its supplier slow: its work holds no unit outside its share, and the other shares stay free |
| Give each workload's work the outcome it gave before, while its demand is within its share | Unchanged, by the system, once the transition window has ended or where the change is taken with no window | Each workload's outcomes compared before and after, with its demand within its share |
| Give each workload's work within its share its outcome during a transition window | Dropped for the window only, where one exists and can deny that outcome, with no preservation credit: where the work is published, on its owner's recorded authorisation; otherwise, on the approval of the owner of the party owed that outcome, or of the pool's owner where that party is inside the change; removed only where the accounting states why no party was owed it | Where published, the requirement record naming the window, its bound or end, and the owner's decision; otherwise the accounting's statement of who was owed the outcome, with the approval or the reason |
| Serve a workload's demand beyond its share from units that the other workloads left idle | Dropped where the workload's work is published, on the owner's recorded authorisation, with no preservation credit. Where the work was never published and every consumer is inside the change: dropped, on the approval of the pool's owner, where a party was owed that service; removed only where the accounting states why no party owed it, such as a workload whose demand never passes its share | Where published, the requirement record and the owner's decision; otherwise the accounting's statement of who was owed the service, with the approval or the reason |
| Act on the stated outcome past the share | Introduced for each party served by a workload whose share can be used up, to which the outcome is new | Review of each party's handling of the outcome |
| Keep the other workloads served while one exhausts a pool that is not divided | Unchanged for every pool listed as still shared: this move does not discharge it | The list of shared pools; a test with one workload surging, observing each listed pool |
| End the transition window: release the units that work admitted before the change holds and the shares' limits do not count, and those held beyond a share; establish that such work can take no further unit that the shares' limits do not count; and claim the shares' containment only afterwards | Introduced for the pool's owner, for the transition only, and retired when no unit is held that the shares' limits do not count, no share holds more than its size, and no work admitted before the change can still take a unit that the shares' limits do not count | In each divided pool, the units held by work admitted before the change and not counted by the shares' limits observed until none remains, which for separate pools means the old pool; each share's holdings observed against its size; evidence, which no count of holdings gives, that each piece of work admitted before the change has completed, takes its further units under its own workload's share's limit, or can no longer take an uncounted unit by any path, with the outcome it then gets and any effect it has already applied accounted for; the improvement check run only once all three hold in every divided pool |
| Size each share against its workloads' demand, and resize it when the demand changes | Introduced for the pool's owner | The sizes and reasons in the record; each share's use observed against its size |
| Answer the work under each supplier's contract | Unchanged, by each supplier | The suppliers' contracts |

**Costs and failure modes.** Units idle in one share cannot serve another
workload's surge, so at a peak the system serves less than one pool of the
same size would, or needs more units for the same service. A share smaller
than its workload's demand within what it is owed fails work that the pool
would have served; one larger than any surge protects nobody and strands
units. Shares across owners need a decision on priorities that someone must
make and keep. A pool beneath the divided one that stays shared still joins
the workloads' failures. Work assigned to the wrong share takes another
workload's units.

## Check and recovery

Check **preservation** by comparing each workload's outcomes before and
after with its demand within its share, including the failures it returns,
and by confirming against the requirement record each party that was served
from idle units before. These are proposed checks, not results.

Check **improvement**, once the transition window has ended, by driving one
workload past its share in a test, and then making its supplier slow, and observing that the other workloads give
their owed outcomes within their owed times, that their shares stay free,
and that the surging workload's work past its share gets the stated outcome.
Falsifiers are another workload that still stalls, which points to a pool
left shared or to work assigned to the wrong share; work of one workload
holding units outside its share; an outcome past the share other than the
stated one; a share that refuses work at a demand its workload was owed; and,
in a state where only some workloads have shares, a workload sharing the
remainder that gets an outcome past it that no record names.

**Inverse/recovery.** Merging the shares back into one pool returns every
workload to contention for the whole, and withdraws the outcome past each
share. It is safe at any point, including during a transition window, since
it frees units rather than holding them. Where a workload's work is published and its outcome past the share
was authorised, restoring pooled service is a contract change.

<a id="relations"></a>
## Relations

Targets without admitted entries are deliberately named, unlinked
alternatives.

| Type | Target | Condition and reason |
|---|---|---|
| `alternative-to` | Baseline: leave as is | One workload alone draws on the pool; no workload can hold the whole pool; nobody is owed anything its exhaustion would deny; or a workload whose share can be used up is owed completion at any demand |
| `alternative-to` | Keep one pool, arbitrated by its owner under an admission policy across the workloads (unlinked) | Its owner admits each workload's work under a stated policy, such as a priority among the workloads, that lets a workload use units the others leave idle. It keeps pooled capacity, and does not reclaim units already held by work that waits. It changes a policy of the one pool and combines no baseline units, so it is not a current-unit regroup, which this entry does not owe (see the Boundary effect). Compare the two on the same surge and slow-supplier tests |
| `composes-with` | [State a failure rule for a remote call](entry-state-a-failure-rule-for-a-remote-call.md) | A workload holds units while its work waits on a remote call. A bound limits how long each wait holds a unit, and the shares keep many waits within the bound from holding the other workloads' units. Each entry is taken on its own predicate |
| `alternative-to` | [Partition components under one separation mechanism](entry-partition-components-under-one-separation-mechanism.md) | The harm is to a checked property, such as a component's timing, of components on one platform that differ in assurance, and one mechanism can be assured to the highest level among them. That entry separates memory and time for the property's check; this one divides a pool for the workloads' availability and claims no assurance |
| `inverse-of` | Merge the shares back into one pool (unlinked) | The capacity stranded in the shares costs more than the containment is worth, or no workload turns out to exhaust the pool; a contract change where an outcome past a share was published |

## Evidence

**Origin.** Adapted from the catalogue-coordination register's CC-37, which
read the bulkhead as a variant of
[partitioning components under one separation
mechanism](entry-partition-components-under-one-separation-mechanism.md) with
no assurance claim, or as part of its unmapped group CC-U2 because the driver
is resilience, and left the choice to admission. This entry takes neither:
that entry's predicate denies the bulkhead, and the before-state is an absent
decision that the `missing-decision` key names (see Kinds considered). The
routing predicate, preconditions, near miss, cases, application steps and
field structure are our synthesis. They are not quotations or claims that the
cited authors endorsed this entry. No source code, diagram or long passage is
reproduced, and no source's wording is adapted.

| Claim | Support and limits |
|---|---|
| A workload's failure can be confined to the workloads that share its part of the system (the move and Application step 3) | Neri et al.: "the microservices forming an application should be logically and/or physically partitioned so as to ensure that the failure of a microservice can be propagated at most to the other microservices in the same partition". Via the register, CC-37 (A: a review of 41 studies, with no system observed). Consistent with the move, and with grouping workloads whose failures may be joined, and no more: the sentence partitions services, not a pool's units, and says neither how partitions are chosen nor what work past a partition ends in |
| The division can be made at several scales: threads, processors and servers (the enforcement precondition and Application step 5) | Nygard's slides list "Thread pools within a process", "CPUs in a server (CPU binding)" and "Server pools for priority clients". Via the register, CC-37 (R: the author's production experience, read through his slides, with no case in the record). Evidence for the mechanism claim. The limit on a share's holdings in one pool, checked before a unit is taken, is our addition, and no source in the record states it |
| Shares give up pooled capacity (the Forces, the dropped obligation row and the Costs) | Nygard: "Capacity tradeoff: less resource sharing across pools." Via the register, CC-37 (R). The register lists pooled capacity among the guarantees the candidate drops (its §4.6). Evidence for the Forces and the Costs. The catalogue-smells register's CS-81 holds the same line, and [stating a failure rule for a remote call](entry-state-a-failure-rule-for-a-remote-call.md) cites it there for its own claim, that a bound does not keep concurrent waits from taking a resource; it is cited here for the price of the shares |
| Sizing shares weighs what each workload is owed and worth (the sizing in Application step 3) | Nygard: "Partitioning is both an engineering and an economic decision. It depends on SLAs the service requires and the value of individual consumers." Via the register, CC-37 (R). Consistent with Application step 3 and the Forces, and no more: it says what the sizing depends on, not how a size is chosen. Sizing from how long work holds a unit is our synthesis |
| Shares across owners need a decision on priorities (the authority precondition and Application step 4) | Nygard: "Governance needed to define priorities across organizational boundaries." Via the register, CC-37 (R). Evidence for the authority precondition's second half; the register reads it as an obligation moved to governance |
| A bulkhead limits cascading failures that cannot be avoided | Neri et al., by the catalogue-smells register's CS-81: "if cascading failures cannot be avoided, they should at least be limited by exploiting bulkheads". Cited in [stating a failure rule for a remote call](entry-state-a-failure-rule-for-a-remote-call.md), for its bulkhead row, and not again here; consistent with the Forces, and no more |
| How often the signals mislead, and whether a share improves anything | None measured. Neri et al.'s count of mentions (13 for the bulkhead, by the catalogue-smells register's report) is of writing, not of systems; no source in the record reports an application's outcome |
| The chosen-share, exhaustion, enforcement and shared-pool conditions, the overall size that is not a share, and the exclusion of a share already chosen | New synthesis. The exclusion applies the vocabulary's distinction between a missing decision and a known but costly or contradictory one, as [stating a failure rule for a remote call](entry-state-a-failure-rule-for-a-remote-call.md) does for a bound already chosen |
| The routing answer, boundary effect, admission-policy alternative, near miss and requirement branch | New synthesis, applying the requirement-field pattern settled by `seed-contract-weakening-k142`, scoped by publication and not by the consumer inventory, as the guide's Conditional fields rule requires |
| This catalogue form improves selection or transfer | Hypothesis only; no application or comparative result for this entry |

**Kinds considered.** The register's §3 table types the candidate
`missing-decision`; its record gives `implicit-composition`, for failure
composition, or unmapped, for resilience. This entry routes only
`missing-decision`: the vocabulary's key names an absent guarantee or failure
rule, and the before-state, a pool that several workloads draw on with no
share chosen for any of them, is that absence, readable in the configuration
and the design before anything runs. Availability is why the absence matters
to the workloads' parties, as a required availability or latency bound is in
the routes of [coordinating only the non-confluent
pairs](entry-coordinate-only-the-non-confluent-pairs.md) and of
[splitting a numeric bound into shares](entry-split-a-numeric-bound-into-shares.md);
the catalogue-smells admission of CS-81 refused the unmapped reading on the
same ground. The vocabulary lets `implicit-composition` apply beside
`missing-decision` where the absent decision is how existing parts compose.
Its question asks whether the composition needs a shared mutable state owner,
and this move answers by dividing the shared pool, so a route there would
answer `no`; no source in the record states that negation for a case, and
the entry does not route it. A reader who classifies an instance under that
key keeps that rationale and reaches this entry by its identity.

**Distinctions.** [Partitioning components under one separation
mechanism](entry-partition-components-under-one-separation-mechanism.md)
holds the nearest field, a signal on a component whose timing others' use of
a shared resource changes. Its route asks for a checked property, for
components that differ in the assurance their failures demand, and for one
mechanism assured to the highest level among them, and routes
`joint-verification`. The bulkhead claims no assurance, and its harm is to
the workloads' availability, so that predicate denies it; the two are
alternatives where both hold. [Stating a failure rule for a remote
call](entry-state-a-failure-rule-for-a-remote-call.md) bounds one caller's
wait, and its second signal, a caller whose threads are all held by calls
waiting on a slow supplier, is the nearest text in the catalogue to this
entry's. A bound does not keep many waits within it from holding a whole
pool, which that entry leaves as an obligation it does not discharge; this
entry discharges it for the pools it divides, and the two compose.
[Splitting a numeric bound into
shares](entry-split-a-numeric-bound-into-shares.md) divides a bound over data
among units because routing every threatening operation through one owner
breaks an availability or latency bound; here one owner already enforces the
pool's size, and the shares divide its capacity among the workloads.
[Inserting an intermediary](entry-insert-an-intermediary.md) puts work
pending between parties under an owner of its own, and divides no capacity.
[Giving each client group its own
interface](entry-give-each-client-group-its-own-interface.md) divides an
interface, not a resource. [One owner for
cleanup](entry-one-owner-for-cleanup.md) bounds one resource's lifetime, not
how a pool is shared. [Consolidating deployment and keeping the logical
boundary](entry-consolidate-deployment-keep-the-logical-boundary.md) joins
units in one process, and its isolation record asks whether any unit needs
its own failure domain; a share of servers is one answer to that question.

**What each source preserves.** Neither source states what a workload keeps
within its share. Nygard names the capacity given up; Neri et al. name the
partition within which a failure may still spread. This entry's preservation
condition, each workload's outcome whenever its demand is within its share,
is its own.

**Mining provenance.** Exact material used: the catalogue-coordination
register `docs/research/catalogue-coordination-a.md`, CC-37, with its Scope
and use, §1 (access and licences), §2.1 (the quotation check), §3.10 (CC-U2),
§4.6, §5.3 and §9, and the catalogue-smells register
`docs/research/catalogue-smells-a.md`, CS-81, for Neri et al.'s count and
bulkhead sentence. Access was full for Neri et al.'s preprint and summary for
Nygard: the register held his texts from the catalogue-smells register, the
publisher's first-edition extracts and the author's slides, blog and one
interview, and read no chapter of either edition (§1, §9). The bulkhead lines
are from the slides. The register's quotation check matched each quotation
against a saved text of the named source (§2.1); those texts are the passes'
working copies and are not in the repository, so this admission relies on
the register's account. Every source quoted here is summarise-only, and the
quotations are the registers'. Bulkheads is Nygard's name for the mechanism
and gives the alias. The record's other strands, and what was not adopted,
are listed in the evidence register's disposition for CC-37.

**Lifecycle/trial rationale.** Active after mining admission. Untested,
because no actual application of this entry has been recorded. Known uses of
this exact entry: none. The sources report no case in the record, so there is
no source-reported case either.

**Admission record.** Author: the commissioned admission session
`coordination-remote-call-and-bulkheads-k367`. Admitter: the same session,
acting under the repository owner's commission for the catalogue's admission
leaves (`catalogue-breadth-k20`). Independence: **self-admitted** — author
and admitter are one session, so admission supplies no independent support.
Rationale: the full entry was read against the entry form. `missing-decision`
answers `yes`, because the decision concerns how the workloads that share a
pool compose through it. The route's chosen-share clause, not the answer,
separates the move from resizing a share already chosen. The Boundary effect
is parameter-dependent on the delivery, and no regroup is owed under either
value, because the baseline already holds the pool's arbitration in one unit
(from revision 2). The `requirement` field is triggered on the branch
where a published outcome changes, and is present, scoped to that branch;
the `transition` field is triggered by parties outside the change and by the
units that work holds when a share takes effect, and names the stopping
states, the remainder's conditions in a partly divided pool, the window
until no unit is held that the shares' limits do not count and no share holds
more than its size, and the gate before a share takes effect (from revision
2); whether a window exists depends on the delivery, and an outcome within a
share that the window can deny is dropped for it with no preservation credit
(from revision 3); and the window ends only on evidence that work admitted
before the change can take no further uncounted unit, not on an observation
that none is held (from revision 4). The
reporting-job near miss tests the several-workloads (well-formedness)
condition. That is a different fact from the contrast, which tests whether
the pool's exhaustion costs anyone anything (quality). The evidence register
holds the record. A `review-impl` step followed this admission, since the
entry carries a pattern no admitted entry carries. Revision 2 was authored and
admitted by `coordination-remote-call-and-bulkheads-k408`, integrating that
review, `coordination-remote-call-and-bulkheads-k407`; the `review-impl` step
`coordination-remote-call-and-bulkheads-k409` read it. Revision 3 was authored
and admitted by `coordination-remote-call-and-bulkheads-k410`, integrating
that review on the repository owner's decision, since both its findings
repeated the transition clause that k407 had found failing; the `review-impl`
step `coordination-remote-call-and-bulkheads-k411` read it. Revision 4 was
authored and admitted by `coordination-remote-call-and-bulkheads-k412`,
integrating that review on the repository owner's decision, since its one
finding was a third failure of the same clause. Revision 5 was authored and
admitted by the maintenance session `publication-scoping-incidental-label-a-k552`,
under the repository owner's commission for the catalogue's maintenance
leaves (`catalogue-breadth-k20`); it is likewise self-admitted, and the whole
entry was read again against the entry form for the publication-scoping sweep.

**Revision record.** Substantive revision 5. Consumers identify this text by
its enclosing VCS commit or export digest. Revision 1 was the first admitted
text. Revision 2, by `coordination-remote-call-and-bulkheads-k408`,
integrates review `coordination-remote-call-and-bulkheads-k407`. Changed: the
Transition field treats the workloads left sharing a partly divided pool as a
group whose remainder must meet the move's conditions before such a state is
supported, and names the window in which work admitted before the change
still holds units beyond its share, with its exposure, owner, end and
recovery (F1); the Contracts, the Preservation precondition and the preserved
obligations hold once that window has ended, an obligation row and a
falsifier cover it, and the improvement check waits for it. The Boundary
effect is parameter-dependent on the delivery, and the one-pool admission
policy is an ordinary `alternative-to`, not a regroup, since the baseline has
no units to combine (F2). Revision 3, by
`coordination-remote-call-and-bulkheads-k410`, integrates review
`coordination-remote-call-and-bulkheads-k409` on the repository owner's
decision. Changed: the window has one end and retirement test, that no unit
is held which the shares' limits do not count and no share holds more than
its size; the change can avoid the window by its timing only under a limit in
the one pool that counts every unit held, and separate pools always have one,
which lasts until the old pool holds no work admitted before the change (F1);
an outcome within a share that the window can deny is dropped for the window
with no preservation credit, through the requirement record where the work is
published and the pool owner's approval otherwise, with its own obligation
row (F2). Revision 4, by `coordination-remote-call-and-bulkheads-k412`,
integrates review `coordination-remote-call-and-bulkheads-k411` on the
repository owner's decision. Changed: the window's end and retirement test
also requires that no work admitted before the change can still take a unit
that the shares' limits do not count, shown by its completion, by its further
units passing its own workload's share's limit, or by every path to
uncounted units being closed to it, and not by a count of units held; a
bound on how long a unit is held no longer limits the window, a bound that
ends the work as a whole does; the
window's obligation row and its check follow (F1). Revision 5, by
`publication-scoping-incidental-label-a-k552`, repairs the requirement
branch's Classification bullet under the guide's Conditional fields rule: a
still-published promise labelled incidental needs its contract owner's
decision, only an evidenced never-published incidental choice or an authorised
revision lets the branch proceed, and an owed never-published outcome still
needs its accounting and approval for a drop. The positive case now records
the product owner's decision beside the label. The publication trigger, the
requirement paragraph, Affected consumers, the Transition's gates and the
obligation rows already keyed on publication and were read and left. Revision
4 had no recorded application, so no exposure is carried. No route, routing
answer, question revision, signal, alias or source quotation changed in any
revision.

**Agent premise.** The human-era premise is that a designer who configures
one pool for a service does not ask how its workloads share it, and that the
omission shows only when one workload surges or its supplier slows. An agent
that writes the configuration would likely take the same single pool, or a
library's default. That is a hypothesis for the trials. An agent can list
the pools and the workloads that draw on each cheaply, from the code and the
configuration; it cannot read off them what each workload is owed or worth,
which is where the sizes come from, so the choice of shares stays a
requirement question whoever writes the code.

## Examples

**Invented positive case.** In the ticketing service above, the designer
gives searches forty threads, bookings forty and the partner feed twenty,
from what each is owed and how long its work holds a thread: searches an
answer within a second at their peak rate, bookings an answer within three
seconds while each may hold its thread for two, and the feed nothing within a
time. Past its share, a search waits up to two hundred milliseconds for a
thread of its own and then shows a stated busy page; a booking waits up to a
second and then fails with a stated message; a feed request is refused at
once with a status that tells the partner to retry later. All three are
published, and a burst of any of them was served from idle threads before,
so the requirement record names that service as dropped for each. The
product owner, who owns the searches' and bookings' requirements, classifies
it as incidental for both, whose shares cover their peak demand, and records
the decision to drop it, since a label alone authorises nothing; the
partnership's owner authorises it for the feed. All three workloads also use
one pool of database connections, so the designer divides it the same way.
Tests with a burst from the partner, and then with the payment supplier
slow, show searches answering within their second and their threads free.

**Invented contrast.** An invented batch host runs an export job and a
cleanup job on one pool of threads, and nobody decided how they share it.
When the export surges, the cleanup waits and runs later. Nobody is owed the
cleanup by a time, and the export is owed nothing that the cleanup could
take. Shares would leave threads idle and protect no one. This tests the
exhaustion condition, which is about cost, rather than the near miss's
several workloads. Leave it as it is.
