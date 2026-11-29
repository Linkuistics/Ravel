# Solutions process and gather: CS-32–33

This commissioned `solutions-process-and-gather-k539` slice of
`catalogue-solutions-k42` disposes of CS-32–33 from the
[solutions register](../research/catalogue-solutions-a.md), preserving that
register. The owner's catalogue-breadth commission supplies editorial authority.
The decisions are self-authored and supply no independent admission,
application or efficacy support.

## Dispositions and scope

| Candidate | Disposition | Actual contribution |
|---|---|---|
| CS-32 | Merged editorially; complete standalone process move not admitted | `orchestrate-the-flow`, revision 1: process-state/dispatch and existing central-cost consistency only. No durable execution, recovery, compensation or commit protocol. |
| CS-33 | Merged editorially; complete split/scatter/gather move not admitted | `run-local-transactions-with-compensations`, revision 5: AG2 compensation/failure-handling consistency only. EIP distribution and reduction receive no saga credit. No parallel-compensation, full/partial-join or result-selection protocol. |

The register's primary `step-coordination` labels nominate inspection. They do
not establish externally required order/agreement or an entry's full predicate.
CS-32 contributes to the existing `implicit-composition` entry without adding
a secondary route. No alias, relation, semantic field, substantive revision,
admission, delivery, example or trial exposure changes. Only Evidence,
provenance and editorial locator notes change in two entries; removing those
insertions restores every original parent byte. Every entry remains untested.
No new move earns a scheduled review here.

## Source consultation and rights

Reconsulted saved k41 primary texts, rather than refetching. Every text begins
with its source URL. These are bounded new readings of the same sources, not
independent corroboration or current platform audits. Durable URLs and section
locators below survive deletion of the temporary reading aids.

| Source | Actual consultation extent and evidence |
|---|---|
| Hohpe/Woolf, [Process Manager](https://www.enterpriseintegrationpatterns.com/patterns/messaging/ProcessManager.html), `/tmp/grove-k41-fetches/fc57d8887632cb28.txt` | Public problem/solution, Routing Slip comparison, hub/reply sequence, bottleneck and overkill discussion through the book referral. A: architectural argument; the page expressly limits its process-design treatment. Sequential/parallel versatility is not a preservation or recovery guarantee. The extraction also exposed AWS/GCP example summaries and Related patterns; these receive no credit and linked implementations remain unread. |
| Hohpe/Woolf, [Splitter](https://www.enterpriseintegrationpatterns.com/patterns/messaging/Sequencer.html), `/tmp/grove-k41-fetches/3b43a5d931429a5f.txt` | Public composite-order context, problem/solution and per-element/subset publication paragraph through the book referral. A. No qualified selection, message-loss, duplicate, lifetime or complete-outcome contract. |
| Hohpe/Woolf, [Composed Message Processor](https://www.enterpriseintegrationpatterns.com/patterns/messaging/DistributionAggregate.html), `/tmp/grove-k41-fetches/ddddbc52a2d95325.txt` | Public order/inventory context, problem/solution and response-aggregation paragraph through the book referral. A. A prescribed reduction algorithm is mentioned, not supplied here as a qualified join or saga. |
| Hohpe/Woolf, [Scatter-Gather](https://www.enterpriseintegrationpatterns.com/patterns/messaging/BroadcastAggregate.html), `/tmp/grove-k41-fetches/953c77e11527725b.txt` | Public problem/solution and recipient-list versus publish/subscribe variants through the book referral. A. The extraction also exposed AWS/Mulesoft/Azure example summaries and sample code; these are recorded without evidence credit or reuse. Linked implementation/framework documentation remains unread; no current API or runtime behaviour is claimed. |
| Hohpe/Woolf, [Message Broker](https://www.enterpriseintegrationpatterns.com/patterns/messaging/MessageBroker.html), `/tmp/grove-k41-fetches/6534cde009c1f8b7.txt` | Public problem/solution, architectural scope, internal routing composition, bottleneck, stateless multiplicity and hierarchy discussion through the book referral. Comparison only; no new evidence merge. A logical routing entity need not be one deployed instance or a mutable process owner. K536's actual routing contribution remains. |
| Srinivasan, [Runtime Architecture Patterns v2](https://arxiv.org/html/2605.20173v2), `/tmp/grove-k41-fetches/acdbe492e6396aa7.txt` | §3 P2, §4.3 P1/P2 coordination-selection predicates and §5.2 P2 failure signatures. A: preprint argument, not peer-reviewed evidence or reproduced audit. Table 1/adjacent P1 material is exposed; P1 retains k538's actual owner-allocation credit. P2 names logged actions, reverse-order compensation, idempotence and narrower steps; those recommendations supply no proof of semantic undo or safe parallel recovery. SagaLLM, ALAS, cited saga papers, audits and reference implementation remain uninspected. |
| Zimmermann, [SOAD thesis](https://ozimmer.ch/assets/SOAD_ArchitecturalDecisionModeling_PhDThesisOlafZimmermann.pdf), Tables 10–12, pp. 66–67; Table 15, p. 81 | Register-mediated only. Integration style, registry, granularity, operation grouping, exchange and transactionality are bundled driver/alternative leads for CS-17/32/36. No fresh thesis-body read or CS-32 evidence credit. K534's CS-17 comparison and k540's CS-36 ownership remain. |

EIP's author permission covers specified core elements under CC BY 4.0,
including problem/solution statements; surrounding prose is copyrighted.
Neither AG2 nor SOAD has a verified adaptation grant here. All additions are
fresh attributed summaries; no quotations, code, figures or adapted assets are
reproduced. No browser, spoofing, personal identifier, login or wall workaround
was used. Full EIP book bodies and linked implementations remain unread.
Different EIP pages are correlated strands from one catalogue; repeating AG2
P1/P2 or a source row does not supply independent support.

## Candidate decisions and unsupported fields

**CS-32: process state and dispatch.** Intermediate results determine subsequent
commands from a hub that retains sequence state. This is consistent with the
existing coordinator/participant contract. The bottleneck/overkill discussion
is consistent with existing central-component costs and runtime bounds.
Neither result dependence nor parallel steps shows that progress is currently
unowned or that required order/branching/failure rules are scattered. A
Process Manager can be proposed for a flow that already has a qualified owner;
its versatility supplies no entanglement by itself. The source's routing
comparison assumes an upfront linear Routing Slip; it does not exclude every
possible qualified data-driven itinerary. K537's CS-28 non-admission remains.

Message Broker has a larger mediation scope, may use stateless internals and
may be replicated or arranged in a hierarchy. Central routing is not the
mutable-progress predicate, nor does a hub supply a cross-owner commit.
Keep its k536 disposition distinct. No new bottleneck threshold, batching
policy, topology, recovery or availability guarantee is adopted.

Missing for a complete new process move: instantiated required outcome/order,
unowned state and scattered rules; participants' qualified commands/results;
capacity and availability evidence; instance/version identity and custody;
duplicate, stale and reordered results; atomic progress/dispatch where owed;
crash replay and uncertain external effects; compensation and abandonment;
authority/obligation ledger; preservation oracle, live-instance handoff,
supported stopping state and recovery; regroup/delivery comparison and a
qualified example/contrast. The register's restart/stranded-step checks are
inference, not source-validated results.

**CS-33: distribute, reduce and undo.** Splitter sends elements or subsets of
a composite input for processing. Composed Message Processor routes those
submessages and combines responses. Scatter-Gather sends a request to several
recipients, with either an explicit recipient list or a subscribed audience.
These are different membership and work-allocation premises. Recipient-list
awareness alone does not seal qualified activation membership; subscription
fan-out does not identify every owed responder or terminal outcome.

Reduction, correlation, completion, publication and undo are separate duties.
No EIP core here establishes local-information full joining, a non-failure
proper-subset threshold, safe late-work reuse, semantic independence, serial
equivalence or externally acceptable compensation. A combined message can
report partial failures without undoing effects. A useful partial answer can
be the original promise, rather than a saga's complete-or-compensated promise.
Failure-triggered continuation is outside the admitted partial-join route.
K537's CS-29 full/partial-promise distinction is reused, not credited again.

AG2 recommends logged compensating actions and identifies failed/repeated or
incorrectly ordered compensation as a concern. That supplies only consistency
with existing compensation and failure-handling duties. Its §4.3 selection
uses alternatives: external side effects, useful partial results despite peer
failure, or costly inconsistent partial writes. None alone establishes every
saga condition. A log does not make an external effect reversible, idempotence
does not make its trace acceptable, and strict reverse order needs an actual
qualified action/dependency history in a concurrent composition. The smaller-
step remedy is an assertion, not a demonstrated benefit or an admitted split
rule. Compensations need their own failure/uncertainty handling and effect
authority; they cannot erase visibility or every published observation.

Parallel work may remain in flight after a peer fails or an answer is returned.
Starting compensation or requesting cancellation proves neither termination
nor prevention of a delayed write after cleanup. The actual design must retain
custody of outstanding work and uncertain original/compensation effects until
qualified discharge or transfer. No partial-result or undo description waives
promised later work, cleanup, progress or observer outcomes.

Missing for a complete new distribution/compensation move: an instantiated
baseline/routing answer; input partition and membership/identity/version
contract; result meaning, truthful failure and full/partial completeness;
duplicate/late/missing/timeout outcomes and publication atomicity; effect and
retry ownership; acceptable undo for each step, irreversible-step placement,
authorised intermediate visibility and dependency-aware recovery; bounds,
authority/obligation ledger, preservation oracle, migration/stopping state,
regroup/delivery comparison and qualified example/contrast. Actual application
is absent. Reopen a bounded sourced/application contract or explicitly
commission labelled synthesis rather than completing it under a pattern name.

Near-free agent construction and testing may change production costs. Even if
equivalence testing becomes free, external state transition, retained effects
and contract-owner authority remain separate assumptions to qualify. AG2's
named systems and reliability assertions supply no comparative evidence for
this method's selection, explanation or verification costs.

## Whole-predicate comparisons

Current contracts control over names and historical revisions. The two edited
entries were read in full; the other entries' complete routes and typed
conditions below were inspected. A maintenance search of every authored
route/signal supplied additional leads with extraction and empty-term controls.
That search is not funded campaign retrieval or exhaustive absence evidence.

| Entry and revision | Whole-predicate comparison and retained obligations |
|---|---|
| [orchestrate-the-flow](../../plugins/linkuistics/skills/decomposition-design/references/catalogue/entry-orchestrate-the-flow.md), 1 | Required multi-step flow, currently unowned shared mutable progress, scattered unstated order/branching/failure and coordinator bounds are a conjunction. Command/report, failed/abandoned-flow preservation, live-instance transition and recovery remain. CS-32 adds only state/dispatch and existing central-cost consistency. Independent reactions still fail flow; an already qualified owner fails unowned progress. No `step-coordination` route or new Process Manager alias. |
| [run-local-transactions-with-compensations](../../plugins/linkuistics/skills/decomposition-design/references/catalogue/entry-run-local-transactions-with-compensations.md), 5 | Required whole outcome or undo, unavailable/too-costly spanning commit, acceptable compensation for each relevant step, safe irreversible placement and tolerated intermediate visibility all qualify. Both routes retain published isolation/exact-undo/refused-command authority, retry, compensation-failure and crash-resumption duties. CS-33 adds only AG2 compensation/failure consistency. Fan-out, an external write or useful partial result supplies none of the missing conjunction. Payroll still fails unavailable commit; printing before a fallible charge still fails acceptable undo. |
| [keep-the-coordination](../../plugins/linkuistics/skills/decomposition-design/references/catalogue/entry-keep-the-coordination.md), 1 | Externally required agreement, avoidance cost/failure, every owner's participation in one commit protocol and acceptable latency/blocking qualify; requirement-coupling also keeps its required/external classification. Central dispatch and reply collection establish no atomic commit or isolation. Published availability/latency authority and failure replay remain. No evidence credit. |
| [let-a-join-decide-from-local-information](../../plugins/linkuistics/skills/decomposition-design/references/catalogue/entry-let-a-join-decide-from-local-information.md), 2 | Required full join, unstated split/report duties, surrounding-state analysis, joint activation state, finite sealed membership, acyclic activation, complete local terminal reports and qualified preservation/bounds are a conjunction. An Aggregator name or recipient count establishes none of the analysis-removal and runtime qualifications. Zero selection, failures, effects, recovery and migration custody remain. No new credit beyond k537's actual distinction. |
| [state-a-partial-joins-late-branch-policy](../../plugins/linkuistics/skills/decomposition-design/references/catalogue/entry-state-a-partial-joins-late-branch-policy.md), 2 | An existing non-failure proper-subset threshold over finite membership, concrete omitted late/repeat/reset composition, cross-arrival state custody and complete qualified lifecycle/preservation/authority must hold. Partial failures or a useful partial answer do not establish that threshold or omission; fail-fast is excluded. Cancellation, uncertain effects, draining and reset remain distinct duties. No secondary route or new credit. |
| [accumulate-then-coordinate-once](../../plugins/linkuistics/skills/decomposition-design/references/catalogue/entry-accumulate-then-coordinate-once.md), 2 | Many delete/overwrite steps force ordering, only the late outcome needs agreement, the steps become growing facts and a sealed contributor/late point exists. Interim-read authority, late invariants, storage and collection duties remain. Gathering replies supplies neither monotonic restatement nor removal of required per-step agreement; no alias or evidence credit. |
| [decompose-a-compound-operation](../../plugins/linkuistics/skills/decomposition-design/references/catalogue/entry-decompose-a-compound-operation.md), 1 | An unnecessary caller effect/answer over shared mutable state causes ordering; narrower caller-required forms must commute in the states used. Splitting composite payloads or narrowing compensation steps establishes neither unnecessary effects nor commutativity. Original compound operation and published outcomes remain. No split alias or evidence credit. |
| [split-into-phases](../../plugins/linkuistics/skills/decomposition-design/references/catalogue/entry-split-into-phases.md), 3 | Independently changeable concerns, no backward transfer, a sufficient intermediate, detail-free second phase and no duplicated changeable layout all qualify. Routing/aggregation graph shape proves none of that conjunction. Intermediate lifetime/version, errors, partial outputs and ownership remain. K537's actual CS-27 credit stays distinct; no new phase credit. |

Other maintenance hits concerned allocation, replacement roles, local response
selection, remote deadlines or verification conditions absent from these
sources. No new claim of their applicability or catalogue absence is made.
Earlier OPL Process Control/Puppeteer/Agent and Repository leads remain unmined;
this slice does not import their bodies or reopen earlier dispositions.
Existing k223/k242/k443 sweeps retain their scope; no duplicate sweep is cut.

## Every referring source row and handoff

Enumerated every §4 table row, expanding slash referrals. These are all seven
rows referring to CS-32/33, with their complete candidate lists. Final
source/noncandidate accounting remains k543's.

| Register row | Actual credit and handoff |
|---|---|
| §4.2 Splitter → CS-33 | Per-element/subset distribution only; no standalone move, commutativity, complete outcome or compensation credit. |
| §4.2 Composed Message Processor → CS-33 | Split/route/reduce composition recorded without qualified join or undo admission. Full book body remains unread. |
| §4.2 Scatter-Gather → CS-33 | Recipient-list and subscribed-audience variants retain distinct membership/control duties. No semantic undo, qualified partial/full join or deployed API claim. |
| §4.2 Process Manager → CS-32 | Existing state/dispatch and central-cost consistency only. Complete process/recovery/commit contract remains unadmitted. |
| §4.2 Message Broker → CS-24/32 | CS-24 keeps k536's routing-knowledge consistency; CS-32 comparison receives no Broker evidence credit. Stateless/multiple/hierarchical routing differs from mutable process ownership. |
| §4.3 AG2 P1 Hierarchical Delegation; P2 Scatter-Gather + Saga → CS-31/33 | CS-31 keeps k538's allocation/outcome-owner consistency. CS-33 receives P2 compensation/failure-handling consistency only, with strict reverse order, idempotence and smaller-step advice recorded without adoption. No second admission, linked-system verification or efficacy credit. |
| §4.3 SOAD Tables 10–12, pp. 66–67; Table 15, p. 81 → CS-17/32/36 | Register-mediated driver/alternative leads only for CS-32; no new evidence credit. CS-17 keeps k534's granularity comparison; CS-36 retains k540 ownership. No full alternative transformation contract or primary thesis read. |

§3 joint-verification/transition fields, §5's disagreements/agent lens and
§6's unread leads remain k543's closing work. CS-34–43 keep their later owners.
CS-29/31's repeated source strands preserve actual limited contributions;
source presence establishes no independent support or second admission.

## Revision and locator mapping

| Earlier locator | Current locator | Unchanged-meaning rationale |
|---|---|---|
| `entry-orchestrate-the-flow.md` at parent `f2647447`, revision 1 | Same file at the commit recording `solutions-process-and-gather-k539`, revision 1 | Three Evidence-only insertion spans; every original contract/header/admission/exposure byte remains. |
| `entry-run-local-transactions-with-compensations.md` at parent `f2647447`, revision 5 | Same file at the commit recording `solutions-process-and-gather-k539`, revision 5 | Three Evidence-only insertion spans; original saga and refusal/authority contracts, admission and untested exposure remain. |

The enclosing commit supplies the new locator without embedding its own hash.
The README mappings and entry notes link here. Source reading is not application;
original admissions and substantive revisions remain. These reversible
editorial decisions earn no new ADR and alter no existing ADR decision.

## Validation

Validation followed the last entry edit and successful regeneration:

- `CARGO_BUILD_JOBS=1 task check` exited 0: all twelve principal checks passed.
  Its Cargo workspace section contains 109 successful summaries: 1481 passed,
  zero failed and ten ignored. All six walkthrough books passed final validation
  with zero deferred lines; all 2120 catalogue views checked.
- All tracked repository paths plus nine temporary reading/checking subjects
  were frozen: 4764 paths. The extra subjects were
  `/tmp/grove-k539-controls.py`, `/tmp/grove-k539-final-freeze.py`,
  `/tmp/grove-k539-search.tsv` and the six saved primary texts named above.
  Every path and SHA-256 matched after the complete run. Manifest SHA-256:
  `27ec44382765fe66f8befcd2330a2c2a44b6a8a841ca3adfeb88c3b839811354`.
  Installed tools, operating-system/environment state, VCS metadata, ignored
  build outputs and remote sources are outside this freeze. Logs remain
  temporary measurement outputs.
- Removing each edited entry's three Evidence-only insertion spans restores
  every original parent byte. Headers, routes, preconditions, application,
  result/recovery, original evidence, admission, agent premise and examples
  remain. Enumeration found all 124 entry trial fields untested.
- The kept disposition instrument finds every CS-01–33 once and every
  CS-34–43 zero times, explicitly still live. Its whole-register exit 1 is
  expected incomplete accounting, not a whole-register pass. Separate deletion
  and duplication of every completed row identify only that candidate's
  zero/two result: 66 item-level controls, within the solutions namespace.
- All seven owned source referrals match their complete expanded candidate
  lists. Individual deletion and duplication identify only the affected source
  row: fourteen controls. Earlier actual non-adoptions and k540/k543 ownership
  remain explicit. This check accounts for the owned referrals, not all sources.
- `task catalogue:unlinked` reports 124 entries and 318 rows (124 baseline,
  194 others). Removing the value-entry authority-alternative link in a copy
  yields 319 rows, retaining every original tuple and multiplicity and adding
  only `carry-the-guarantee-in-the-value` / `alternative-to` /
  `Assign each condition to its authority`.
- Every per-item candidate/source/unlinked result was identical before and
  after regeneration; the complete control logs matched, not merely totals.
- `task catalogue:quotes -- docs/research/catalogue-solutions-a.md` found zero
  added quotation strings and zero unmatched. The research register retains
  SHA-256 `5a6e38c2fd4c6b6dee8c880fde01fce8e8fa0d5c1a0627243f196d2014457628`.
- Every changed path was classified: six owned authored paths and 3712 generated
  view paths, including cards, exact keys, kinds and index/lookup. Foreign-register,
  guide, unrelated-entry and malformed-card controls were rejected. The global
  input digest accounts for regeneration beyond the two entries' own cards;
  no authored route is added. No live review leaf names this producer.

Ten ignored tests are not newly passed. Structural checks supply no entry
application, deployed preservation, selection efficacy or proof-cost saving.
The graph CLI refused startup because a pre-coordination or unverified active
CBM generation prevented admission. Direct Markdown and saved primary text
supply this evidence; no graph project, generation, coverage or exhaustive
symbol claim is made.

Reporting and retirement follow this measurement window. This record, the task
decision log and parent handoff change afterwards; entries, generated views
and executable subjects remain frozen. Focused post-report checks and the
declared reporting-file differences are checked before retirement.

Post-report catalogue and quotation checks passed again. Every per-item
candidate/source/unlinked result remained identical. Comparing with the frozen
manifest found only the three declared reporting files changed: this record,
the task decision log and the parent handoff. Entries, generated views,
executable subjects and the research register remain identical to the completed
principal measurement. Retirement then changes only the task's filename.
