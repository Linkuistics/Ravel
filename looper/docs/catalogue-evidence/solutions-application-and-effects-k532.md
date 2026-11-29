# Infrastructure, messaging and ML boundaries: bounded dispositions

## Scope and standing

`solutions-application-and-effects-k532` disposes of CS-11–14 in
`docs/research/catalogue-solutions-a.md`. The README solutions block owns the
final rows; the research register remains unchanged. CS-11/12 merge limited
editorial consistency evidence into
[purposeful-ports](../../plugins/linkuistics/skills/decomposition-design/references/catalogue/entry-purposeful-ports.md),
substantive revision 1. CS-13 merges general-form mechanism evidence into
[separate-calculation-from-effects](../../plugins/linkuistics/skills/decomposition-design/references/catalogue/entry-separate-calculation-from-effects.md),
revision 3. CS-14 is rejected as an incomplete standalone nomination. Missing
selectable contracts do not imply that the source patterns cannot be useful.

Reviser: k532 under the owner's commissioned admission scope. Seed authors,
admitters, self-admitted standing, active lifecycle and untested exposure remain.
Headers, selection/application contracts, obligations, checks, relations, agent
premises and examples are unchanged. Only Evidence rows, provenance and
editorial revision notes change. No new move earns a scheduled review; no
in-session reviewer is materialised. No architectural decision, ADR, glossary
or behaviour-shaping skill rule changes. No deployed application is claimed.

## Source access and rights

Reading on 7 October 2026 follows register §1–2. New wording is fresh summaries;
no quotation, code, diagram or adapted passage is reproduced. Temporary saved
fetches are reading aids; the durable links and exact extents below suffice.

| Surface | Read extent and credit |
|---|---|
| Eric Evans, [DDD Reference](https://www.domainlanguage.com/wp-content/uploads/2016/05/DDD_Reference_2015-03.pdf), 2015 | Complete selected summaries reread in saved primary `/tmp/grove-k528-ddd.pdf`/`.txt`: printed pp. 10, 13–14 (PDF indices 16, 19–20). Cover licence remains CC BY 4.0. A: teaching argument, not measured efficacy. P. 10 supplies only domain/infrastructure isolation consistency evidence. Domain Events and Services are unadopted comparisons/referrals. The full 2004 book remains unread. |
| Buschmann/Henney, [POSA tutorial](https://www.dre.vanderbilt.edu/~schmidt/POSA-tutorial.pdf) | Saved primary PDF/text `/tmp/grove-k41-posa.*` reread: slide labels 37–40 and 47–48 (paired-slide PDF indices 19–20 and 24). These are slide labels, not PDF page numbers. Layers and Broker arguments/examples are comparisons without field credit. All five full books remain unread. Copyrighted author slides; no adaptation grant established; summary only. |
| Hohpe/Woolf, [Service Activator](https://www.enterpriseintegrationpatterns.com/patterns/messaging/MessagingAdapter.html) and [Messaging Gateway](https://www.enterpriseintegrationpatterns.com/patterns/messaging/MessagingGateway.html) | Current public problem/core solution and motivation read through the book-continuation notices. A: arguments/illustration only. Limited boundary consistency credit, no complete entry admission. EIP's permission covers named core elements under CC BY 4.0, not all surrounding prose. Summaries only; full book remains unread. |
| Hohpe/Woolf, [Recipient List](https://www.enterpriseintegrationpatterns.com/patterns/messaging/RecipientList.html) | Current public motivation/core solution and two-part explanation read through the book-continuation notice. A, including illustrative recipients. Only the general two-responsibility distinction is credited; no delivery guarantee. Same bounded EIP rights. |
| EIP referring pages | Saved primary public text reread through the first book-continuation notice: [Message Endpoint](https://www.enterpriseintegrationpatterns.com/patterns/messaging/MessageEndpoint.html), [Channel Adapter](https://www.enterpriseintegrationpatterns.com/patterns/messaging/ChannelAdapter.html), [Command Message](https://www.enterpriseintegrationpatterns.com/patterns/messaging/CommandMessage.html), [Content Enricher](https://www.enterpriseintegrationpatterns.com/patterns/messaging/DataEnricher.html), [Message Dispatcher](https://www.enterpriseintegrationpatterns.com/patterns/messaging/MessageDispatcher.html). These are comparisons without additional credit. Enricher's following cloud implementation and linked code are unmined. Book chapters remain unread. Same EIP rights; summaries only. |
| Fehling et al., Cloud Computing Patterns | Saved public [Loose Coupling](https://www.cloudcomputingpatterns.org/loose_coupling/), [Message-oriented Middleware](https://www.cloudcomputingpatterns.org/message_oriented_middleware/) and [Three-Tier Cloud Application](https://www.cloudcomputingpatterns.org/three_tier_cloud_application/) Context/Solution summaries reread. A: broker, asynchronous transport and scaling arguments, without field credit. Related delivery names do not establish their contracts. Book and other bodies remain unread. No adaptation grant established; summary only. |
| Washizaki, Uchida, Khomh and Guéhéneuc, [Studying Software Engineering Patterns for Designing Machine Learning Systems](https://arxiv.org/pdf/1910.04736v2), 2019, v2 | Public PDF opened; saved `/tmp/grove-k41-ml.pdf`/`.txt` reread for method, Table II, §V.A/B and validity. Table II and Figure 2 inspected in a local rendering of PDF page 4 after web screenshot failed. A for recommendations, M for inventory/survey method, not pattern efficacy. No adaptation grant established; summary only. Original [9]/[17] bodies, later 2022 article and companion data remain unmined. |

AG1's agent-adapter row remains register-mediated, summary-only evidence;
its detailed body was not read. Earlier CM-30/31, CS-30/31 (smells), CC-58
and CE-05/26 evidence retain their original access and correlation limits.
Rereading a source already reached through a register is not independent
corroboration. No browser, spoofed user agent, personal identifier or wall
workaround was used. No current framework/API support claim is made.

## Candidate decisions and unsupported fields

**CS-11.** Evans's isolation argument is consistent in general form with the
ports entry's existing Entanglement and checking signal. Domain services have
contracts in domain language but need not be pure calculations or adapters.
Layer order, Broker location mediation and cloud tiers have different
purposes; they are recorded without adopting a layer/service/broker contract.
For this isolation contribution, purposeful ports is the editorial home; it
is not credited again to the calculation entry. The source's domain layer
can retain stateful operations, while the latter needs explicit values and
separate execution. This placement is a bounded editorial choice, not proof
that all domain isolation is a port transformation.

Application-purpose operations, real/simulated adapter agreement, failure and
ordering semantics, required bounds, scope authority and a replacement oracle
remain unqualified. Isolation does not make remote and local failure semantics
identical. Layers alone do not establish a mutual-use cycle, useful lower
slice, per-edge use argument, independent change axes or a verified layer.
Enrichment may compute from supplied fields, consult time or access external
data: its name does not establish a pure calculation or safe hoisting. No
secondary dependency, phase or joint-verification route is added.

**CS-12.** The gateway's business operation and activator's transport handling
are consistent with the ports entry's existing interaction-definition step
and mechanism separation. They supply neither its full selection predicate
nor all result, error, ordering and conformance duties. No activator, endpoint,
channel-adapter or dispatcher alias is added. A service invocation may mutate;
one-way and request/reply variants need different outcome duties. Channel
Adapter can reach data or several application layers, not necessarily a
purposeful operation. Dispatcher can select performers and run them concurrently;
that does not establish a pure decision or single writer. Command packaging
alone does not prove successful or exactly-once effects.

Message duplicates, correlation, missing/late replies, timeout, cancellation,
partial effects, resource bounds and recovery remain unsupported. An interface
that belongs to an application does not by itself establish inversion's
policy ownership, detail-free signatures and conformance on every path.
Domain Events describe past facts and out-of-order propagation; notification
is not an atomic state/message commit. CS-21/24/35/42 retain later ownership.
No new port contract, runtime guarantee, migration or obligation row is added.

**CS-13.** The two-part explanation is consistent in general form with the
existing calculation/execution distinction only. Its illustrative recipient
cases are not recorded applications of this entry. Selection may still consult
mutable membership, policy, time or external information. The published
explanation does not define a protected snapshot, accepted age, explicit
complete result variants, atomic decide/send operation, total interpretation
or recoverable partial-send protocol. Repeating dispatch can duplicate effects;
structurally recombining the parts cannot undo a sent message.

No phase variant, intermediate format, caller-obligation tag or Recipient List
alias is admitted. A recipient list can be an intermediate only if it is
sufficient, has no feedback and avoids shared changing representation under
qualified costs and preservation. The source's note that implementations often
combine the parts is not a new contraindication. Existing atomicity and
quality conditions still govern. Compare selected sets and partial sends is a
proposed register check, not a validated source test or result.

**CS-14.** The study recommends clear APIs, three responsibility layers and
unit/component checks. Its worked pattern descriptions summarise earlier
sources and omit implementation/known uses. Figure 2 distinguishes business,
runtime and development flows; it does not establish a single one-way sequence.
Neither clear APIs nor typed data by itself establishes application-purpose
vocabulary, adapter semantics, a sufficient phase intermediate or no feedback.
No complete move, alias, route or evidence row is credited.

Preserved training/serving meaning, model/version lifetime, input distribution,
state and randomness, external results/failures, owner authority, resource bounds,
transition and a discriminating oracle remain unqualified. Table-only names
are leads, not new admissions. Inventory-method evidence measures what was
collected, not improvement from these moves. Reopen with a concrete boundary
and supported contract/selection/preservation/check fields; a new synthesis
would need explicit labelling and scheduled review rather than silent completion.

All four inherit register §1's absent routing implication, instantiated
obligation/authority ledger, regroup/delivery comparison and actual trial.
Layer count and component size establish no separate verification benefit.
Classic advice assumes human debugging/coordination costs. Cheaper agent-written
adapters or tests may change those costs but do not discharge realism,
freshness or recovery; any comparative agent benefit remains a trial hypothesis.

## Whole-predicate comparisons

Bounded comparisons with current contracts follow route/signal extraction over
all authored entries, using two term groups (domain/infrastructure/transport,
messaging/recipients/ML/pipelines/layers and application/mechanism/intermediate/
sequence/effects). Each search uses the existing extraction/positive and
empty-term controls. This is maintenance discovery, not a bounded application
lookup or exhaustive proof of no possible fitting entry. Named contracts were
read through their preservation/check/recovery obligations and near misses.
Unknown premises do not prove inapplicability for a later qualified system.

| Entry and revision | Complete-contract comparison |
|---|---|
| `purposeful-ports`, 1 | Needs mechanism protocol/format/error dependence, purpose-specific interactions and a real adapter meeting required semantics; simulated conformance, meaningful change/check scenario and authorised owners qualify it. CS-11 supplies only isolation consistency; CS-12 supplies business-facing boundary consistency. CS-14's clear APIs do not establish purpose vocabulary or real/simulated agreement. CS-13 supplies no port transformation. Existing query-wrapper near miss still distinguishes mechanism-shaped interfaces; no predicate or necessary `either` answer changes. |
| `separate-calculation-from-effects`, 3 | Needs meaningful policy over explicit values, a qualified snapshot, separately preservable execution, accepted scope and manageable shell cost. Its caller tag additionally requires duplicated execution/recovery and preserved caller choices. CS-13 supplies the general responsibility distinction only. CS-11's domain isolation and CS-12's invocation may retain effects; CS-14's inference can retain state, time and randomness. None establishes snapshot/failure/atomicity or the caller predicate. The last-seat race and policy-free-core contrast still distinguish preservation and quality failures. |
| `split-into-phases`, 3 | Needs interleaved concerns forming a one-way sequence, a complete intermediate, an independent change/check, no shared changeable layout/access representation, affordable extra pass, preserved outputs/errors and format authority. A recipient list or ML object/API may be a format without meeting that conjunction. ML's multiple flows establish no no-feedback fact. The parser feedback and shared-changing-layout near misses remain; no phase, format or versioning duty is adopted. |
| `invert-a-dependency`, 1 | Needs a policy/detail obstruction, a policy-owned abstraction with no detail-only imports, actual replacement/check need, every implementation's failure semantics and authorised ownership transfer. A business interface, activator or domain layer does not establish the signatures, edge direction or conformance. The pricing-type near miss remains. No dependency route or field credit. |
| `lift-effects-before-extracting`, 1 | Needs a specific input call whose arguments are available first, earlier acquisition preserving observations/bounds, an orchestrating owner that avoids caller fetch duplication and authorised extraction. Content Enricher can consult the environment or another system, with no proof acquisition can move earlier; message sending is an output. No hoisting contract or alias. |
| `slice-into-levels`, 1 | Needs a present/intended mutual-use cycle, one self-sufficient lower slice, every edge satisfying Parnas's four allowed-use conditions, preserved shared state/behaviour and authorised owners. Layers and tier diagrams establish none of that whole contract. Broker location independence and scalable tiers do not prove a useful lower slice or eliminate a cycle. No merge or secondary route. |

Earlier actual dispositions control. CM-30's service and state-moving Smart UI
forms are distinct; CM-31/14 and smells CS-30/31 retain their limited ports
credits. CC-58's Process Control direction and hardware-failure omissions remain
unadopted; the fresh sources do not retroactively repair them. CE-05 retains
its provider-state-independent calculation credit and CE-26 its boundary/lifetime
distinction. Register §6's Our Pattern Language/other prior leads are not freshly
mined here. Existing publication-authority work keeps its k223/k242/k443 ownership.

## Every referring source row and handoff

These are source referrals, not additional admissions. Final §4 accounting
remains k543's. Slash shorthand is expanded; rows referring several candidates
inherit each actual disposition and preserve remaining owners.

| Register row | Actual credit and handoff |
|---|---|
| §4.1 Layered Architecture, p. 10 → CS-11 | Editorial isolation consistency evidence only; no layering/port/pure-calculation predicate admitted. |
| §4.1 Domain Events, p. 13 → CS-12/35 | Fact/ordering field recorded without adoption here; no atomic publication, exactly-once effect or replay proof. CS-35 remains k540's. |
| §4.1 Services, p. 14 → CS-11/16 | Domain-language contract and placement argument recorded without adoption; no port semantics or pure core. CS-16 remains k533's. |
| §4.2 Message Endpoint → CS-12 | Public conversion/send/receive mediation recorded without adoption; no new endpoint contract/alias. |
| §4.2 Channel Adapter → CS-12/21 | Application API/data and layer access recorded without adoption; model translation and CS-21 remain k535's. |
| §4.2 Command Message → CS-12/42 | Operation intent recorded without adoption; packaging proves no successful effect. CS-42 format/outcome ownership remains k542's. |
| §4.2 Recipient List → CS-13 | Editorial two-responsibility consistency evidence only; no selection/snapshot/partial-send or phase contract admitted. |
| §4.2 Content Enricher → CS-11 | Computed/environment/external-data cases recorded without adoption; name establishes neither pure derivation nor safe input hoisting. Following implementation is unmined. |
| §4.2 Messaging Gateway → CS-12 | Editorial consistency with existing business-interaction definition and mechanism separation only; complete port/conformance predicate unqualified. |
| §4.2 Message Dispatcher → CS-12/24 | Consumer-to-performer selection/concurrent execution recorded without adoption. CS-24 routing/registration remains k536's. |
| §4.2 Service Activator → CS-12 | Editorial transport-handling/service-invocation consistency only; one-way/two-way forms add no outcome or recovery guarantee. |
| §4.3 POSA Layers and Broker → CS-11 | Responsibility layering and location mediation recorded without adoption; distinct contracts, paired-slide locators and full-book limits retained. |
| §4.3 CCP Loose Coupling and Message-oriented Middleware → CS-11/12/35 | Broker and asynchronous transport fields recorded without adoption; delivery/order semantics still required. CS-35 remains k540's; no second field credit. |
| §4.3 CCP Three-Tier Cloud Application → CS-11 | Independently scalable responsibility tiers recorded without adoption; scaling placement supplies no calculation/port predicate. |
| §4.3 AG1 agent adapter → CS-12/21 | Register-mediated summary-only lead recorded without adoption. Detailed body unread; CS-21 remains k535's. |
| §4.3 ML Table II inventory → CS-14 | Rejected incomplete nomination; §V.A/B and method/validity boundaries retained. No table-only body, primary efficacy or second admission inferred. |

The complete §4.1–4.3 tables were read, including rows with indirect/combined
references. The Shalloway/Trott Bridge introduction row's CS-12 explicitly
belongs to the **smells** register, not solutions CS-12: a raw token match would
misclassify it as a seventeenth referring row. It is an unmined-body lead for
independent variation axes, with no new Bridge move or fresh access here.
The enumeration retains this namespace exclusion rather than silently dropping
it. Other §3 joint-verification/transition fields and §5/§6 unread leads
retain the closing child's accounting; source presence gives no new rights or
independent support.

## Revision and locator mapping

| Earlier locator | Current locator | Unchanged-meaning rationale |
|---|---|---|
| `entry-purposeful-ports.md` at parent `5e0914efba054e028adb6b683810acb2ea670be5` (substantive revision 1) | Same file at the commit recording `solutions-application-and-effects-k532`, revision 1 | Two bounded consistency Evidence rows, provenance paragraph and editorial revision note only. All pre-Evidence contract, header, original evidence, lifecycle/admission, agent premise and examples retained. No new failure, service, layer or transport obligation. |
| `entry-separate-calculation-from-effects.md` at the same parent (substantive revision 3) | Same file at the commit recording `solutions-application-and-effects-k532`, revision 3 | One general-form mechanism Evidence row, provenance paragraph and editorial revision note only. Original clauses/evidence and standing retained; no snapshot, partial-send, phase or caller contract added. |

The recording commit supplies the durable new locator without a
self-referential hash. Regenerate after the last entry edit. Every entry
remains untested; no efficacy grade or application changes.

## Validation

Validation results are recorded after the frozen principal run. Catalogue
accounting does not establish deployed preservation, retrieval efficacy or
verification savings. The graph CLI refused startup because an active
pre-coordination/unverified generation prevented admission; direct Markdown
and primary-source reading supplied evidence, with no graph coverage claim.

- `task catalogue:generate`, then `task catalogue:check`: exit 0; 2120 views
  generated/checked after the last entry edit. Changed digest-bound navigation
  names are generated output, not new entries or predicates.
- `task check`: exit 0; all twelve principal groups pass. Its 109 Rust
  summaries report 1481 passed, zero failed and ten ignored. All six books
  pass with `final=true` and zero deferred lines. The catalogue group checks
  2120 views again. Ignored native/network cases and subprocess fixtures are
  distinguished from the direct Rust pass totals; no deployment is exercised.
- `task catalogue:unlinked`: 124 entries, 318 rows (124 baseline, 194 others).
  Removing the ports entry's calculation/effects relation link from a copy
  produces 319 rows. Counter comparison retains every original tuple with
  multiplicity and adds only `purposeful-ports` / `alternative-to` / Separate
  calculation from effects. The copy is passed directly to the kept script;
  the Taskfile's unlinked wrapper does not forward a directory argument.
- The kept disposition task enumerates all 43 candidate headings. CS-01–14
  each have one final row; CS-15–43 each have zero, as expected live work.
  The global task therefore returns a failure for incomplete cluster accounting,
  not a failed disposition of this leaf. Each of the 14 completed rows is
  deleted and duplicated individually in copies: the kept script reports
  exactly that candidate as zero/two with every other candidate unchanged
  (28 controls). A separate incremental checker rejects the same mutations.
- Every §4 row is enumerated and slash references expanded before classifying
  candidate ownership. All sixteen owned source referrals uniquely match the
  record, including each later owner. Deletion/duplication of each row is
  detected individually (32 controls). The explicitly foreign smells CS-12
  Bridge row remains a recorded namespace exclusion, not a missing referral.
- Deleting only the added Evidence insertion blocks restores each edited
  entry's **entire original bytes**, including prior evidence, pre-Evidence
  contracts, headers, admission/lifecycle, agent premises and examples. The
  initial control used a strict endpoint for half-open insertion ranges and
  treated adjacent Evidence rows as separate blocks; inspection corrected
  those instrument assumptions before the successful completed run. Task's
  wrapped nonzero exit is interpreted using the kept script's item output.
- All 124 authored entries still declare `trial: untested`. The research
  register is byte-identical; SHA-256
  `5a6e38c2fd4c6b6dee8c880fde01fce8e8fa0d5c1a0627243f196d2014457628`.

The frozen principal run hashes all 4748 paths returned by `jj file list`,
following tracked symlinks to their targets. Subjects include entries, guide,
generated views, research/evidence records, schema, Taskfile, briefs/task,
manifests, Rust sources, fixtures and check scripts. Every per-path hash and
complete path set match before and after the run. The sorted JSON manifest's
SHA-256 is `e9a038a056f339da27c937a3eb92d9d6b21bac46496926866c279be1f5a87674`.
One process writes the principal log; no measured subject is edited during
that run. External dependencies/tool state, build/VCS metadata and dynamic
fixture output are outside the subjects. This validation result text and
final task/node reporting are written afterward; retirement follows that
reporting window. Session-local `/tmp/grove-k532-*` logs, copy controls,
source rendering, process sample and manifests are not required durable
artifacts. These checks provide no application, selection or efficacy claim.
