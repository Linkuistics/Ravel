# Solutions delivery and commit: CS-34–37

This commissioned `solutions-delivery-and-commit-k540` slice of
`catalogue-solutions-k42` disposes of CS-34–37 from the
[solutions register](../research/catalogue-solutions-a.md), leaving it unchanged.
The catalogue-breadth commission supplies editorial authority. Decisions are
self-authored; they supply no independent admission, application or efficacy
support. Current entry contracts control over familiar pattern names.

## Dispositions and scope

| Candidate | Disposition | Actual contribution |
|---|---|---|
| CS-34 | Merged editorially; complete duplicate-receipt move not admitted | `transactional-outbox`, revision 3: duplicate detection as one existing repeat-absorption form, not idempotence as a sufficient witness. |
| CS-35 | Rejected as an incomplete standalone nomination | Persistence and disconnected-subscription retention have distinct scopes and leave the complete delivery/effect/transition contract unqualified. No evidence merge. |
| CS-36 | Merged editorially; complete transaction-boundary moves not admitted | `transactional-outbox`, revision 3: transactional sender enqueue visibility delayed until commit, in general form only. No paired state/message or distributed-transaction credit. |
| CS-37 | Rejected as an incomplete standalone nomination | Conditional versioned-row writes do not establish one execution-context writer, a proved library or a complete external-effect protocol. No evidence merge. |

Primary `step-coordination` labels nominate inspection; they establish neither
an externally required agreement nor any entry's full predicate. Secondary
labels receive no route. Only one entry's Evidence, provenance and editorial
locator note change. Removing the three insertion spans restores every original
parent byte. No new move, alias, route, necessary answer, relation, obligation,
semantic field, substantive revision, admission, example or trial exposure
changes. Every entry remains untested. No new move earns a review leaf.

## Source consultation and rights

Saved k41 primary texts were reconsulted, without refetching. Each saved text
begins with its source URL. These are bounded readings of the same sources,
not independent corroboration, a current product/API audit or reproduced
engineering evidence. Durable locators below survive deletion of the temporary
aids. The source claims here are A: architectural arguments/assertions.

| Source | Actual consultation extent and evidence |
|---|---|
| Hohpe/Woolf, [Idempotent Receiver](https://www.enterpriseintegrationpatterns.com/patterns/messaging/IdempotentReceiver.html), `/tmp/grove-k41-fetches/a269d655270af36b.txt` | Public problem/solution, definition and duplicate-removal versus idempotent-semantics paragraph through the book referral. No atomic identity/effect, retention or later-message proof. |
| Fehling et al., [Idempotent Processor](https://www.cloudcomputingpatterns.org/idempotent_processor/), `/tmp/grove-k41-fetches/9bbde2a7f0e77966.txt` | Entire saved short overview, problem, Context and Solution plus related-pattern list. Eventual-consistency reads and at-least-once delivery motivate detection or repeatable semantics. The register's Result locator is not a separate Result heading in this saved text; no unseen Result/body is credited. |
| Hohpe/Woolf, [Guaranteed Delivery](https://www.enterpriseintegrationpatterns.com/patterns/messaging/GuaranteedMessaging.html), `/tmp/grove-k41-fetches/0255ccdd75827c3a.txt` | Public problem/solution and successive-store persistence/acknowledgement paragraph through the book referral. The persistence chain supplies no business-state transaction or application-effect atomicity. |
| Hohpe/Woolf, [Durable Subscriber](https://www.enterpriseintegrationpatterns.com/patterns/messaging/DurableSubscription.html), `/tmp/grove-k41-fetches/ca099e8db3b04476.txt` | Public problem/solution and active/disconnected subscription behaviour through the book referral. Retention while disconnected is not a new active-consumer processing guarantee. |
| Hohpe/Woolf, [Transactional Client](https://www.enterpriseintegrationpatterns.com/patterns/messaging/TransactionalClient.html), `/tmp/grove-k41-fetches/7acfc319ead88f9f.txt` | Public problem/solution and sender/receiver transaction-boundary paragraphs. Sender enqueue and receiver removal are deferred to their respective commits; the page permits different implicit/explicit boundaries at opposite ends. The saved SQS visibility-timeout comparison was also exposed and is recorded without current-platform credit or reuse; linked documentation remains unread. |
| Fowler, [Unit of Work](https://martinfowler.com/eaaCatalog/unitOfWork.html), `/tmp/grove-k41-fetches/8335b4eda586a583.txt` | Entire public intent and motivation through Chapter 11 referral: changed-object tracking, database writes, concurrency concerns, small-call cost and business transactions spanning requests. Chapter body remains unread. Tracking work is not proof every external resource can commit with it. |
| Fehling et al., [Transaction-based Processor](https://www.cloudcomputingpatterns.org/transaction_based_processor/), `/tmp/grove-k41-fetches/f5afe5d2cf19500f.txt` | Entire saved overview, problem, Context and Solution plus related-pattern list. Extends a transaction from queue receipt/removal to supported processing, or across storage read/process/write. No separate Result heading is present in this saved text; arbitrary external effects are not qualified. |
| Srinivasan, [Runtime Architecture Patterns v2](https://arxiv.org/html/2605.20173v2), `/tmp/grove-k41-fetches/acdbe492e6396aa7.txt` | §3 P3/P5, §4.2's three spine predicates, §5.2 P3/P5 failure signatures and §8.2 threshold/replay limitations. Adjacent P2/P4/P6 material was exposed but receives no new credit. A preprint assertion, not peer-reviewed efficacy evidence. One-hour and retry-count conventions remain the author's; linked papers, audit, incidents and reference implementation are uninspected. |

EIP permits specified core elements under CC BY 4.0, not surrounding prose.
No adaptation grant is verified here for CCP, Fowler, AG2 or SOAD. All additions
are fresh attributed summaries. No quotation, code, figure or adapted asset is
reproduced. Full EIP/CCP/PoEAA books and linked implementations remain unread.
Other referring DDD/EIP/CCP/SOAD strands are register-mediated only, as the
source-accounting table below states. No browser, spoofing, personal identifier,
login or wall workaround was used. Different pages within one catalogue and
repeat referrals are correlated evidence, not independent support.

## Candidate decisions and unsupported fields

**CS-34: duplicate receipt.** Both EIP and CCP distinguish detection from
semantics that tolerate repeated execution. This is consistent only with the
existing deduplication form. Neither mathematical idempotence nor a message's
same result under immediate repetition establishes an observable no-op after
intervening work. The existing outbox counterexample still holds: absolute
values delivered as 100, 80, 100 can restore stale state. A stateless forwarder
can also repeat an external email while leaving its own state unchanged.
Those are the entry's existing synthesis, not observations from these sources.

A remembered key needs a qualified scope and lifetime, atomicity with the
protected effect or equivalent exclusion, and concurrent/crash recovery.
Recording first can lose work; acting first can repeat it after a crash.
Neither ordering is admitted as a new protocol here. Missing for a complete
new move: instantiated effect/identity, changed-argument/reused-key outcomes,
retention/eviction and old-key migration, result replay, late/concurrent receipt,
all downstream effects, bounds, authority, preservation oracle, migration and
stopping/recovery contract, regroup/delivery comparison and example/contrast.
The register's proposed crash checks are inference, not executed results.

**CS-35: retained delivery duties.** Guaranteed Delivery retains a stored copy
through successive handoffs until receiver acknowledgement. Durable Subscriber
retains published messages while a subscription is disconnected; it expressly
changes no active-subscriber behaviour. These are different promises. Receipt,
acknowledgement and successful processing must be related by the actual design;
a retained message is not an atomic state change or an exactly-once external
effect. Queue durability does not replace the producer's paired state/message
transaction, consumer repeat absorption or every owner's commit participation.

No complete new persistence move or evidence merge is justified here. Missing:
instantiated subscription/message identity and owed audience, acknowledgement
meaning and crash boundaries, ordering and duplicate/lost/unknown outcomes,
expiry/discard authority, retained obligations on unsubscribe or abandonment,
capacity/availability bounds, durable recovery, external-effect custody,
store/broker migration and safe stopping state, preservation oracle and
qualified example/contrast. Domain Events and Event Message add event meaning,
not commit proof; a bridge adds another retention/replication boundary, not
semantic translation or end-to-end atomicity. Those strands stay recorded
without fresh primary credit. K543 owns final noncandidate accounting.

**CS-36: three transaction scopes.** Fowler tracks database-affecting objects
through a business transaction. EIP lets a client control queue boundaries:
committing a send and committing receipt/removal are distinct local operations.
CCP extends a transactional context to processing resources that actually
participate. Neither the source names nor their grouping prove all business
state, broker state and external effects share one commit protocol.

Only EIP's commit-delayed enqueue receives general-form consistency credit
against the outbox's existing atomic write step. No credit is given for paired
business-state/message atomicity, eventual relay publication, no phantom/lost
message, consequence direction or consumer outcomes. The receive-side statement
is recorded without a new consumer protocol. Visibility timeout is a separate
redelivery approach, not a distributed transaction; no current SQS behaviour
is verified or used. Unit of Work and CCP receive comparison-only status here.

Missing for complete transaction-boundary moves: exact resource participants
and supported boundaries, one qualified atomicity/isolation/recovery contract,
nonparticipating external effects and unknown outcomes, required external
agreement/classification, cost/latency/blocking evidence, replay and durable
recovery, concurrent writes, authority, ownership migration, stopping state,
preservation oracle, regroup/delivery comparison and example/contrast. A local
commit cannot silently stand in for all-owner atomicity or acceptable undo.
SOAD's driver/alternative referrals remain register-mediated, with no new credit.

**CS-37: versioned proposals.** AG2 P5 makes a durable row authoritative and
rejects stale conditional writes. P3 makes an append-only log authoritative,
with consumers' replay under changing models/prompts retaining distinct duties.
Externalising state does not by itself prove useful boundary separation or
preservation. Several workers can propose CAS mutations; a serialised store
acceptance point is not one execution context that applies every mutation in
request-arrival order. No single-writer evidence merge or alias follows.

A row version is not a model/schema compatibility contract, a finite role
lease or an effect-time fence at every downstream receiver. Stale row rejection
cannot undo an external effect already sent by a losing worker. Retrying CAS
also needs a qualified liveness/cost contract. The paper's retry threshold and
row-splitting remedy do not justify splitting a cross-row invariant; no such
rule is admitted. Nor does timestamp-based late-event rejection authorise
losing an owed outcome. The source's one-hour predicate is explicitly a setting
convention. No new policy gate is imposed by its method signoff advice.

Missing: instantiated workflow/property, transition validity and every writer,
version/identity and timer lifecycle, acceptance/effect atomicity and custody,
worker purity evidence, stale/rejected/duplicate/unknown outcomes, retry bounds
and progress, live external waits, authority, complete crash/replay semantics,
schema/model migration, transition/stopping/recovery and preservation oracle,
regroup/delivery comparison and example/contrast. The reported framework audit
is not decomposition efficacy. Reopen any rejected complete move with a bounded
sourced/application contract or explicitly commissioned labelled synthesis.

Near-free agent construction/testing may change production costs. Even if
checking equivalence were free, retained messages, external effects, published
promises and contract-owner authority remain independent duties. No source
here demonstrates selection efficacy, explanation improvement or proof savings.

## Whole-predicate comparisons

The edited entry was read in full; the named comparisons' full routes and
condition tables were inspected. Maintenance searches over authored routes and
signals, with extraction/empty-term controls, supplied leads; they are not
funded campaign retrieval or exhaustive absence evidence.

| Entry and revision | Whole-predicate comparison and retained obligations |
|---|---|
| [transactional-outbox](../../plugins/linkuistics/skills/decomposition-design/references/catalogue/entry-transactional-outbox.md), 3 | Both routes retain required state/message agreement, separate store/channel, same-transaction capacity, consequence direction, every consumer's observable no-op, accepted delay/order, preservation, load and published at-most-once authority. CS-34 supports only the detection form; CS-36 only commit-delayed enqueue consistency. CS-35 lacks paired atomic writes; CS-37 row CAS supplies no relay/effect contract. Payment authorisation still fails consequence direction, and a repeatable absolute-value handler still fails no-op after later work. |
| [keep-the-coordination](../../plugins/linkuistics/skills/decomposition-design/references/catalogue/entry-keep-the-coordination.md), 1 | Required external agreement/classification, failed or more costly avoidance, every owner's actual participation in one protocol, acceptable latency/blocking, preservation and authority qualify together. Local queue/database boundaries, retained messages and conditional row writes establish none of the cross-owner conjunction. No evidence credit or secondary route. Published availability/latency and failure recovery remain. |
| [single-writer](../../plugins/linkuistics/skills/decomposition-design/references/catalogue/entry-single-writer.md), 1 | A named invariant, genuine concurrent writes, every mutation expressible as a data/request-only operation, one context carrying the full rate, qualified reader freshness, preserved writer outcomes and authority all qualify. CS-37 supplies no one-context execution or request-order contract; serialised CAS alone is insufficient. No evidence credit. Logging that the platform already makes atomic still fails the cross-writer-rule condition. |
| [put-distribution-in-the-interface](../../plugins/linkuistics/skills/decomposition-design/references/catalogue/entry-put-distribution-in-the-interface.md), 3 | An effectful operation across independent failure, unknown outcomes, costly lost/repeated effects or caller recovery, and service key recognition/first-outcome replay throughout permitted retries qualify. Preservation, changed-argument/reused-key outcomes and published-outcome authority remain. CS-34's detection summary supplies neither caller-owned retry/key protocol nor qualified lifetime and returned outcome; no alias, route or credit. Safe repeatability must cover intervening writes, not mere immediate idempotence. |
| [one-consistency-unit-per-invariant](../../plugins/linkuistics/skills/decomposition-design/references/catalogue/entry-one-consistency-unit-per-invariant.md), 1 | True end-of-operation invariant, complete state/mutator inventory, one permanent owner, affordable rate/size, identity-only outside references, preservation and accepted grouping qualify. A transaction name or one versioned row supplies none of the complete inventory/ownership/bounds conjunction. CS-36/37 add no credit beyond k531's actual grouping consistency. |
| [one-authoritative-log-with-derived-views](../../plugins/linkuistics/skills/decomposition-design/references/catalogue/entry-one-authoritative-log-with-derived-views.md), 1 | Required cross-store rule, application dual writes, ordered rebuildable contents, complete writer inventory, readers accepting lag, catch-up preservation, version/rebuild/erasure duties, flow intelligibility and published freshness authority qualify. P3's log name supplies neither those premises nor deterministic replay under changed consumers; external effects are not rebuildable views. No evidence credit or replacement protocol. |
| [keep-state-and-iteration-in-a-verified-library](../../plugins/linkuistics/skills/decomposition-design/references/catalogue/entry-keep-state-and-iteration-in-a-verified-library.md), 2 | Named joint property entangled with persistent mutable state/iteration, full state confinement, matching specification vocabulary and a proved library qualify, plus faithful models/bounded iteration or the language delivery's separately verified types/toolchain. Concurrency, authority and preservation remain. P5's pure-worker assertion proves none of these library contracts; no `joint-verification` route or credit. |
| [confine-crash-safety-and-concurrency-to-one-layer](../../plugins/linkuistics/skills/decomposition-design/references/catalogue/entry-confine-crash-safety-and-concurrency-to-one-layer.md), 1 | Named property dominated by crash/interleaving reasoning, transaction-shaped operations and a proved atomicity/isolation/recovery layer qualify, with storage assumptions, trusted base, unproved liveness/deadlock/fairness, affordable proof effort and authority. Transactional Client/Processor and row CAS establish no proved layer or local proof saving. No credit. |
| [place-a-function-at-the-end-points](../../plugins/linkuistics/skills/decomposition-design/references/catalogue/entry-place-a-function-at-the-end-points.md), 1 | Named end-point criterion, a lower layer unable to complete it, capable end points, preservation and accepted obligation/promise limits qualify. Persistence and idempotence advice do not instantiate the whole path/knowledge/capability predicate. No new evidence credit beyond earlier CC-30's actual broker-limit case. |
| [fence-a-replaceable-role-with-epochs-and-leases](../../plugins/linkuistics/skills/decomposition-design/references/catalogue/entry-fence-a-replaceable-role-with-epochs-and-leases.md), 2 | Both bounded tenure and stale-effect rejection for a named replaceable-role invariant, qualified issuer history, bound grants/epochs, effect-time enforcement at every effect owner, timing assumptions and complete global safety/progress/outcome/authority/transition evidence qualify. A row version or stale timer check supplies no lease, grant scope or all-receiver fence. No alias, secondary route or credit. |

Other search hits concern commutativity, atomic visibility, restricted proof
scope, deployment or compatibility promises absent from these source surfaces;
no applicability or absence claim is made for them. K223/k242/k443 retain their
existing sweeps. Earlier unread OPL/repository/agent and remaining book leads
remain unmined here; source presence does not reopen an earlier disposition.

## Every referring source row and handoff

Enumerated §4's table rows, expanding slash/comma referrals. These are all
thirteen rows referring to CS-34–37 with their full candidate lists. Source
presence supplies no second admission. Final source/noncandidate accounting
remains k543's; the earlier actual contributions and limits are retained.

| Register row | Actual credit and handoff |
|---|---|
| §4.1 Domain Events, p. 13 → CS-12/35 | Register-mediated event fact/order field only for CS-35, no atomic effect or new evidence credit. CS-12 retains k532's actual endpoint-work allocation, without new event-publication credit. |
| §4.2 Guaranteed Delivery → CS-35 | Saved-primary persistence-chain comparison; complete delivery move rejected, no evidence merge. Receipt/acknowledgement is not effect atomicity. |
| §4.2 Messaging Bridge → CS-35 | Register-mediated cross-broker retention/replication field only, no fresh primary read or credit. Migration duties remain unqualified. |
| §4.2 Event Message → CS-35 | Register-mediated fact-notification field only, no fresh primary read or credit. Event publication is not a paired state/effect commit. |
| §4.2 Transactional Client → CS-36 | Saved-primary send-commit timing consistency only in the outbox. Receive/removal boundaries and visibility-timeout contrast remain comparison-only; no current API guarantee. |
| §4.2 Durable Subscriber → CS-35 | Saved-primary disconnected subscription retention; complete nomination rejected, no active-processing or external-effect credit. |
| §4.2 Idempotent Receiver → CS-34 | Existing detection-form consistency only. Semantic idempotence supplies no sufficient observable no-op witness. |
| §4.3 CCP Loose Coupling and Message-oriented Middleware → CS-11/12/35 | Register-mediated delivery/order leads for CS-35, no fresh primary credit. CS-11/12 keep k532's actual effects-boundary/endpoint dispositions; asynchronous exchange is not independence. |
| §4.3 CCP Stateless Component and Stateful Component → CS-37 | Register-mediated external-state versus session-affinity alternatives only. No new source read, single-writer or proved-library credit. |
| §4.3 CCP Idempotent Processor and Transaction-based Processor → CS-34/36 | Saved-primary detection-form consistency for CS-34 only; transaction-resource comparison for CS-36, without outbox atomicity or distributed-transaction credit. |
| §4.3 PoEAA Service Layer; Data Mapper; Unit of Work; Identity Map; Repository; Remote Facade; Separated Interface; Plugin → CS-16/22/36/10/19/17/23/07 | CS-36's Unit of Work is freshly reconsulted for change-tracking/resource-scope comparison only. CS-16/07 retain k533/k530's actual application-protocol and binding consistency; CS-22/23 retain k535's mapper-placement/interface-separation consistency; CS-10 retains k531's complete Identity Map non-admission with no contribution; CS-19 retains k534's PoEAA query-concentration consistency only, and CS-17 its Remote Facade coarse-call consistency with Gateway Aggregation unadopted. No new credit to any other strand. |
| §4.3 AG2 P3 Event-Driven Sequencing; P5 Shared State Machine → CS-37 | Saved-primary alternative source-of-truth and replay/version comparison; complete nomination rejected, no evidence merge. Heuristic thresholds and row-splitting/late-event advice remain unadopted. |
| §4.3 SOAD Tables 10–12, pp. 66–67; Table 15, p. 81 → CS-17/32/36 | Register-mediated driver/alternative leads only for CS-36. CS-17 retains k534's actual granularity comparison and CS-32 k539's actual process-owner consistency, with no SOAD evidence credit. No fresh thesis-body read or complete alternative transformation. |

§3 joint-verification/transition leads, §5's agent lens/disagreements and §6's
unread leads remain k543's accounting. CS-38–43 retain their later owners.
Earlier CS-07/10/11/12/16/17/19/22/23/32 sources are reused at their actual
limited dispositions, never counted as independent corroboration.

## Revision and locator mapping

| Earlier locator | Current locator | Unchanged-meaning rationale |
|---|---|---|
| `entry-transactional-outbox.md` at parent `50ac16f8`, substantive revision 3 | Same file at the commit recording `solutions-delivery-and-commit-k540`, revision 3 | Three Evidence-only insertion spans: one row, provenance paragraph and editorial locator note. Every original parent contract/header/admission/exposure byte remains. |

The enclosing commit supplies the new locator without embedding its own hash.
The README mapping and entry note point here. Source consultation is not
application; the original admissions/substantive revision remain current.
These reversible editorial dispositions earn no new ADR or changed ADR decision.

## Validation

Validation followed the last entry edit and successful regeneration:

- `CARGO_BUILD_JOBS=1 task check` exited 0: all twelve principal checks passed.
  The Cargo workspace section has 109 successful summaries: 1481 passed,
  zero failed and ten ignored. All six walkthrough books passed final
  validation with zero deferred lines; all 2120 catalogue views checked.
- All tracked repository paths plus twelve temporary reading/checking subjects
  were frozen: 4768 paths. The extra subjects were
  `/tmp/grove-k540-controls.py`, `/tmp/grove-k540-final-freeze.py`,
  `/tmp/grove-k540-search.tsv`, `/tmp/grove-k540-readers.tsv` and the eight
  saved primary texts named above. Every path and SHA-256 matched after the
  complete run. Manifest SHA-256:
  `bf982b8bea4f5f02ff69c57f41ae75f03aff4d2e4b7afb58c062aa8e19aeb48e`.
  Installed tools, operating-system/environment state, VCS metadata, ignored
  build outputs and remote sources are outside the freeze. Logs and the
  read-only process sample taken during a quiet loop-driver interval are
  temporary outputs; the run resumed without source edits or intervention.
- Removing the outbox's three Evidence-only insertion spans restores every
  original parent byte. Header, routes, conditions, application, outcomes,
  recovery, original evidence, admission, agent premise and examples remain.
  Enumeration found all 124 entry trial fields untested.
- The kept disposition instrument finds every CS-01–37 once and CS-38–43
  zero times, explicitly still live. Its whole-register exit 1 is expected
  incomplete accounting, not a whole-register pass. Individual deletion and
  duplication of every completed row identify only that candidate's zero/two
  result: 74 controls in the solutions namespace.
- All thirteen source referrals match their complete expanded candidate lists.
  Individual deletion/duplication identifies only the affected row: 26 controls.
  Earlier actual non-adoptions and k543 ownership remain explicit; this is
  owned-referral accounting, not completion of all source inventories.
- `task catalogue:unlinked` reports 124 entries and 318 rows (124 baseline,
  194 others). Removing the value-entry authority-alternative link in a copy
  yields 319 rows, retaining every original tuple/multiplicity and adding only
  `carry-the-guarantee-in-the-value` / `alternative-to` /
  `Assign each condition to its authority`.
- Every per-item candidate/source/unlinked result is identical before and
  after regeneration; complete control logs matched, not merely totals.
- `task catalogue:quotes -- docs/research/catalogue-solutions-a.md` found zero
  added quotation strings and zero unmatched. The research register retains
  SHA-256 `5a6e38c2fd4c6b6dee8c880fde01fce8e8fa0d5c1a0627243f196d2014457628`.
- All local evidence links and the ten compared entry revisions resolve.
  The README has one contiguous table with all 37 completed candidate rows.
  Changed paths comprise five owned authored paths and 3712 generated view
  paths, including cards, exact keys, kinds and index/lookup. The global
  input digest accounts for regeneration beyond this entry's cards.

Ten ignored tests are not newly passed. Structural checks supply no application,
deployed preservation, selection efficacy or proof-cost saving. The graph CLI
refused startup because an active pre-coordination or unverified CBM generation
prevented admission. Direct Markdown and saved primary texts supply this
record; no graph project, generation, coverage or exhaustive symbol claim is made.

Reporting/retirement follow this measurement window. This record, the task
running log and parent handoff change afterwards; entries, generated views
and executable subjects remain frozen. Focused post-report controls and the
three declared reporting-file differences are checked before retirement.

Post-report per-item candidate/source/unlinked controls remained identical,
with zero added/unmatched quotation strings. The frozen-manifest comparison
found only the three declared reporting files changed. Entries, generated
views, executable subjects and the research register remain identical to
the completed principal measurement. Retirement changes only the task filename.
