# Interface guarantees, retrieval and resource ownership: bounded dispositions

## Scope and standing

`solutions-interface-and-retrieval-k534` disposes of CS-17–20 in
`docs/research/catalogue-solutions-a.md`. The README solutions block owns the
four final candidate rows; the research register stays byte-identical.
The contributions are editorial consistency evidence in five existing entries:
CS-17 in `coarsen-a-chatty-interface`; CS-18 in `state-pre-and-postconditions`
and `separate-query-from-modifier`; CS-19 in `hide-a-changeable-decision`;
CS-20 in `one-owner-for-cleanup`. Neither complete nomination nor new delivery
is admitted. This records missing selectable contracts, not a claim that the
source patterns cannot be useful.

Reviser: k534 under the owner's commissioned admission scope. Original
authors/admitters, self-admitted standing, active lifecycle and untested
exposure remain. Only Evidence rows, provenance and editorial revision notes
change. No selection/application field, obligation, check, relation, alias,
agent premise or example changes. No behaviour-shaping skill rule, new review
leaf, in-session reviewer or ADR is earned. Existing k223/k242/k443 work retains
its ownership; these sources do not approve or repair earlier authority defects.

## Source access and rights

Primary reading on 7 October 2026 follows register §1–2. Additions are fresh
summaries, with no quotation, adapted passage, diagram or source code.

| Surface | Read extent and credit |
|---|---|
| Martin Fowler, [Remote Facade](https://martinfowler.com/eaaCatalog/remoteFacade.html), 5 March 2003 | Fresh public intent and complete motivation through the chapter-continuation link. Diagram, linked chapter and full PoEAA book unmined. Copyrighted; no adaptation grant established. A: coarse-call design argument, not measured efficiency or caller simplification. |
| Microsoft, [Gateway Aggregation](https://learn.microsoft.com/en-us/azure/architecture/patterns/gateway-aggregation) | Fresh Context and problem, Solution, Problems and considerations, and When to use. Workload-design table, example implementation, diagrams and linked remedies unmined. Summary only; no asset adaptation licence inferred. A: design guidance. No entry contribution from the multi-backend branch. |
| Eric Evans, [DDD Reference](https://www.domainlanguage.com/wp-content/uploads/2016/05/DDD_Reference_2015-03.pdf), 2015 | Public PDF opened; saved primary `/tmp/grove-k528-ddd.pdf`/`.txt` re-read for complete printed pp. 17, 20–22 and 24 summaries and cover licence. Those pages are PDF indices 23, 26–28 and 30; cover is index 0. CC BY 4.0. A: teaching argument. Pp. 20/22 contribute contract consistency; p. 21 observation consistency; pp. 17/24 comparisons only. Full 2004 book unread. |
| Edward Hieatt and Rob Mee, [Repository](https://martinfowler.com/eaaCatalog/repository.html), 5 March 2003 | Fresh public intent and complete motivation through the chapter-continuation link. Diagram, linked chapter and full book unmined. Copyrighted; no adaptation grant established. A: query-concentration argument only. |
| Stroustrup and Sutter, [C++ Core Guidelines](https://isocpp.github.io/CppCoreGuidelines/CppCoreGuidelines) | Public page opened; saved primary `/tmp/grove-k41-fetches/8117f6cdcbd0c4fa.txt` re-read for complete I.4/I.5/I.13/I.23/I.11/R.1/R.3/CP.20/CP.22 sections: Reasons, examples, notes, alternatives/exceptions and enforcement where present. Exact heading matching distinguishes R.1 from NR.1. Register §2 records the introduction's MIT-style grant. Fresh summaries only. I.5 contributes contract consistency; R.1/R.3/I.11/CP.20 resource-handle consistency. Remaining sections are comparisons. A, not a soundness theorem or runtime-version verification. |
| Liu, Lo et al., [Agent Design Pattern Catalogue v4](https://arxiv.org/html/2405.10467v4); Zimmermann, [SOAD thesis](https://ozimmer.ch/assets/SOAD_ArchitecturalDecisionModeling_PhDThesisOlafZimmermann.pdf) | Register-mediated referrals only; no fresh primary body read or entry credit. Preserve the register's selected §4.3 and Tables 10–12/15 extents respectively. No adaptation grant verified; summaries only. Full agent bodies/389-issue decision model remain unmined. |

No browser, spoofed user agent, personal identifier, login or wall workaround
was used. Temporary saved primary files are reading aids; durable URLs and
locators above survive their removal. Repeated source/register rows supply no
independent corroboration. Opening a document credits no unread continuation.

## Candidate decisions and unsupported fields

**CS-17.** Remote Facade supplies only general-form consistency with the
coarse-call rationale. Internal fine-grained operations need not themselves be
remote. Azure aggregates multiple backends; its single-service alternative is
batching. Fan-out alone supplies neither one supplier nor a shared domain
decision. Gateway availability, bottlenecks, extra latency, partial answers and
cached fallback remain explicit design choices. Its optional separate
aggregation service is distinct from a domain-boundary regroup. The register's
domain-heavy placement gloss is not the fresh page's stated reason for that
alternative. No new cost, failure policy or domain-gateway field is adopted.

Missing: decided-in-advance choices, cause of each exchange, named caller
sequences and retained choices; equivalent results/effects and intermediate
observations; cross-backend freshness/snapshot, timeout, partial-result and retry
semantics; supported migration states, post-effect recovery, resource bounds,
authority and complete obligation accounting. Neither fewer requests nor a
facade implies atomicity. Existing Remote Facade alias remains; Gateway
Aggregation is not a new alias. Reopen its multi-backend strand with its own
complete contract, not by broadening one-supplier wording.

**CS-18.** Credit explicit-contract consistency and pure-observation
consistency separately. Naming intent does not alone state guarantees; body
assertions need not expose an operation contract. Types, bundled arguments and
same-type results establish no enduring intrinsic fact or closed construction
boundary. An assertion identifies no exclusive participant with authority over
its evidence. CPP's array-bound and argument-count advice gets no alias, signal
or threshold. AG1's templating lead retains register-mediated access, not schema
or effect-contract enforcement. Closure of Operations gets no guarantee credit;
k531's CS-09 disposition remains.

Missing: established sequential behaviour, all relied-on accepted inputs and
results, actual postcondition truth, interference and termination/resource
arguments; a named fused operation and burdened callers, same-answer/effect
equivalence and absence of a required atomic pair; exclusive evidence custody,
check-and-act timing and held/violated outcomes; intrinsic lifetime truth,
every construction/mutation path, compatibility, authority and migration.
Evans's command guidance cannot authorise losing an existing return value.
Documenting a contract is distinct from enforcing a new input restriction.
The register's preservation/concurrency checks are proposals, not results.

**CS-19.** Credit query concentration only. A domain-object collection and
declarative client specifications do not establish the hiding entry's named
change axis or the ports entry's real/simulated conformance. Evans's domain
retrieval is a distinct comparison; his proxies and aggregate-root access are
not new catalogue guarantees. Storage ownership names neither transaction-local
identity nor exclusive mutation custody. The register nominates Repository;
Query Object is not newly mined by that nomination or by declarative queries.

Missing: duplicated decision sites, actual change scenarios, abstract query
meaning independent of storage details, representation invariants and closed
write paths; real adapter consistency/order/failure and simulated conformance;
identity, freshness/isolation, lazy-load failure, paging, selection/order and
cost qualification; complete consumer/state inventory, migration, recovery and
authority. Heavy querying is a source motive, not a measured threshold.
Simple access can retain the baseline. Neither Repository nor Query Object
becomes an alias of hiding or ports.

**CS-20.** Credit the existing scope/resource-handle cleanup delivery only.
Deallocation ownership is distinct from exclusive mutable-state custody.
Non-owning views retain lifetime duties; `owner<T*>` is an annotation with raw
pointer semantics, and shared cleanup ownership is not exclusive mutation.
ABI-compatible annotation can retain a manual protocol rather than enforce a
new one. Automatic unlock does not qualify unknown callbacks under a lock;
CP.22 is a separate concurrency warning, with no new field here.

Missing: repeated sites/logic lifetime and actual supported language delivery;
all owners, transfers, borrowed escapes, foreign/unsafe/shared crossings;
required release timing, release order, failing release and partial acquisition;
observable outcome preservation, migration/recovery and interface authority.
No lifetime proof across runtime boundaries, framing theorem or measured
verification saving follows. RAII is a resource delivery, not an alias for
exclusive mutable-state ownership or a newly admitted whole cleanup move.

All four inherit §1's absent routing implication, instantiated authority and
obligation ledger, regroup/delivery comparison and actual trial. Their primary
`caller-obligation` labels nominate inspection; secondary routes need their own
full predicates. Cheap agent production/testing can alter conversion costs, but
does not establish equivalence or remove consumer, state, effect and authority
duties. Agent benefit and verification-cost savings remain hypotheses.

## Whole-predicate comparisons

These compare current contracts, results, checks, recovery, near misses and
contrasts. Unknown premises do not prove a qualified future use impossible.
The kept route/signal instrument searched coarse/aggregation, query/retrieval,
cleanup, precondition, guarantee and owning terms with extraction and empty-term
controls. This is maintenance nomination, not bounded campaign retrieval or an
exhaustive absence claim.

| Entry and revision | Complete-contract comparison |
|---|---|
| [coarsen-a-chatty-interface](../../plugins/linkuistics/skills/decomposition-design/references/catalogue/entry-coarsen-a-chatty-interface.md), 1 | One supplier; caller choices known before the first call; exchanges due to sequencing/overhead rather than a shared decision/invariant; measured/repeated cost; equivalent series result/effect and defined failure; authorised published retirement. Moves the sequence/intermediate state or batches items, checks same-state results and each injected failure, and keeps fine operations during migration/recovery. CS-17 supplies coarse-call consistency only. Azure's several-backend branch lacks the supplier premise and a complete cross-backend contract. Checkout's late user choice still fails well-formedness; cheap local getters still fail quality. |
| [group-services-behind-a-domain-gateway](../../plugins/linkuistics/skills/decomposition-design/references/catalogue/entry-group-services-behind-a-domain-gateway.md), 1 | Named services jointly supply one capability/shared changeable domain concern; one thin interface, feasible traffic, enforceable dependency rule, justified layer, preserved direct outcomes and accepted ownership. Services retain rules; callers move through the gateway, with direct endpoints retained until authorised restriction. Checks compare direct/gateway effects and whether capability changes stop at the boundary; recovery retains direct access while available. CS-17's coincident calls establish none of the shared-concern conjunction. Its unadopted failure/resource choices are not evidence for a domain regroup. Checkout's unrelated services remain the near miss; one stable service remains the baseline/contrast. |
| [state-pre-and-postconditions](../../plugins/linkuistics/skills/decomposition-design/references/catalogue/entry-state-pre-and-postconditions.md), 1 | Requires missing usable conditions, callers reading/re-deriving/guarding, established sequential behaviour, no excluded relied-on inputs and no overpromised result, useful scope and authorised publication. States existing duties without moving them; checks caller discharge and implementation, and retains termination/resources. Reporting precedes enforcement; withdrawal before enforcement changes no behaviour. CS-18 contributes consistency only. Job-queue interference remains the near miss; the tiny adjacent helper remains the quality contrast. No no-narrowing or enforcement exception is added. |
| [separate-query-from-modifier](../../plugins/linkuistics/skills/decomposition-design/references/catalogue/entry-separate-query-from-modifier.md), 1 | Named answer plus observable change, burdened observation callers, same-answer pure query, no required atomic pair, same command effect and authorised result retirement. Query/command stay in one supplier; split checks compare old states/answers and migrated callers. Fused operation remains during migration and for atomic consumers; recovery restores access under its contract. CS-18's p. 21 supplies mechanism consistency only, not the full applicability conjunction. Ticket dispensing remains the atomicity near miss; write's byte count remains the no-burden contrast. |
| [carry-the-guarantee-in-the-value](../../plugins/linkuistics/skills/decomposition-design/references/catalogue/entry-carry-the-guarantee-in-the-value.md), 1 | Intrinsic lifetime fact, downstream reliance/guards, restricted construction on every path, exact accepted inputs/states and authorised published narrowing. Result eliminates guards only within that guarantee; checks compare old acceptance and consumer outcomes, with wrappers/conversions and recovery. Existing consumer-based authority exemptions retain k223's referred defect. CS-18's names, types, array/argument bundling and closure supply no complete lifetime/closed-path conjunction. No contribution. Remote-seat availability remains the near miss; immediate single-site check/use remains the quality contrast. |
| [assign-obligation-to-its-authority](../../plugins/linkuistics/skills/decomposition-design/references/catalogue/entry-assign-obligation-to-its-authority.md), 1 | Named conditions/current dischargers; repetition or an undischargeable duty; exactly one participant observing/controlling evidence at the required moment; correct check-and-act timing, defined violation outcomes, caller discharge and authorised change. Moves conditions in either direction, checks both outcomes/races and migrates/reverses contracts with consumers. CS-18's assertions establish neither exclusivity nor timing; no contribution. The unobservable document-reading near miss and cheap correctly discharged precondition/client-choice alternatives remain. |
| [hide-a-changeable-decision](../../plugins/linkuistics/skills/decomposition-design/references/catalogue/entry-hide-a-changeable-decision.md), 2 | One named decision encoded in several units, changes varying it rather than client operations, an abstract/domain interface, exclusive invariant protection, every client's outcomes and accepted ownership. One design-time owner holds the decision; local replicas retain version/skew duties. Checks exercise actual change and old client outcomes; migration keeps published access, recovery can inline/reopen it. CS-19 contributes query-concentration consistency only, not the complete change/representation/custody conjunction. Field-shaped getters remain the near miss; unchanged/single-owner baseline cases and the entry's leave-it example remain. |
| [purposeful-ports](../../plugins/linkuistics/skills/decomposition-design/references/catalogue/entry-purposeful-ports.md), 1 | Application rules depend on mechanism vocabulary; purpose-specific operations hide it; real adapter preserves consistency/order/failure, simulations conform, change/check benefit repays ceremony, and owners authorise. Moves protocol/error translation to adapters while rules retain decisions. Checks use real failures and common conformance; old/direct and port calls migrate over one mechanism, with state correction separate from structural reversal. CS-19's domain retrieval is consistent with purpose-stating in general form; no second evidence row is chosen for that overlapping wording. It proves no conformance or full route. Renamed query-text calls remain the near miss; direct stable cheap access remains the contrast. |
| [one-owner-for-cleanup](../../plugins/linkuistics/skills/decomposition-design/references/catalogue/entry-one-owner-for-cleanup.md), 1 | Logic lifetime or repeated cleanup, one bounded scope/value, actual supported delivery, all escaping crossings, same release order/failure and authorised interface; caller route additionally preserves required release timing. Owner releases once; callers retain work/escape duties. Checks compare normal/step-failure/release-failure paths; migration keeps old release API, recovery changes interfaces after exposure and does not cure old leaks. CS-20 supplies resource-handle consistency only. Per-statement connection pooling still fails the transaction-scope near miss; one-use log file still fails quality. |
| [make-ownership-exclusive](../../plugins/linkuistics/skills/decomposition-design/references/catalogue/entry-make-ownership-exclusive.md), 1 | Named state invariant/shared-reference interference, accidental sharing, every holder/path, preserved copy/request/transfer outcomes, no copies requiring equality and feasible cost/authority; joint checking also needs tree shape and unchecked-code duties. Removes non-owner writes, checks interleavings/second writers, retains published access until authorised transfer and shared/unsafe proof obligations. CS-20's cleanup owner supplies no mutator exclusivity, type framing or full route; no contribution. Shared whiteboard remains the genuine-writers near miss; shared expression graph remains the tree-shape contrast. |

Existing CM/CF/smells/coordination/evolution contributions retain their actual
dispositions. Neither a familiar name nor repeated evidence settles their
preconditions. Prior OPL repository, GRASP and role-stereotype leads remain
unmined here; no independent support or application is imported.

## Every referring source row and handoff

Final source-inventory accounting remains k543's. These enumerate every §4
table, expanding slash/positional shorthand and retaining each candidate's
actual disposition rather than admitting a bundled source.

| Register row | Actual credit and handoff |
|---|---|
| §4.1 Repositories, p. 17 → CS-19 | Fresh complete domain-retrieval comparison only. CS-19 credits PoEAA query concentration, not a second domain/ports guarantee. |
| §4.1 Intention-Revealing Interfaces, p. 20 → CS-18 | Contract-stating consistency only, no complete pre/postcondition or lifetime fact. |
| §4.1 Side-Effect-Free Functions, p. 21 → CS-18 | Pure-observation consistency only; required atomic answer/change remains a retained limit, not a proved absence. |
| §4.1 Assertions, p. 22 → CS-18 | Explicit-guarantee consistency only; no exclusive evidence authority or enforcement/migration permission. |
| §4.1 Closure of Operations, p. 24 → CS-09/18 | Fresh same-type comparison; no intrinsic-fact guarantee. CS-09 retains k531's limited immutable-value contribution, not a closure admission. |
| §4.3 Azure Gateway Aggregation → CS-17 | Multi-backend branch unadopted; partial/cached answers, failure/resource choices and optional separate aggregation service retained. No domain regroup or one-supplier alias. |
| §4.3 PoEAA Service Layer; Data Mapper; Unit of Work; Identity Map; Repository; Remote Facade; Separated Interface; Plugin → CS-16/22/36/10/19/17/23/07 | Repository/Remote Facade public motivations freshly read with CS-19/17's limited credit. CS-16 retains k533's interaction consistency; CS-10 k531's rejection; CS-07 k530's limited Plugin evidence. CS-22/36/23 keep k535/k540/k535 ownership. Full chapters and bundled unread bodies are not newly credited. |
| §4.3 AG1 prompt/response optimiser → CS-18/42 | Register-mediated format lead only. No schema conformance, enduring value or deterministic contract/effect enforcement. CS-42 remains k542's later work. No fresh §4.3 read or evidence contribution. |
| §4.3 CPP I.4/I.5/I.13/I.23 → CS-18 | I.5 explicit-precondition consistency only. Typed names, array-bound pairing and argument abstraction are comparisons, not new invariants, routes or universal arity threshold. |
| §4.3 CPP I.11/R.1/R.3/CP.20 → CS-20 | Scope/resource-handle consistency only; annotation, borrowed views and ABI limits remain. No exclusive-state, foreign-lifetime or callback guarantee. |
| §4.3 SOAD Tables 10–12, pp. 66–67; Table 15, p. 81 → CS-17/32/36 | Register-mediated design alternatives/drivers only; no new coarse operation, measured granularity optimum or transaction guarantee. CS-32/36 retain k539/k540. Registry-free small-system alternative remains the source row's, not a general prohibition. Full issue model stays unmined. |

There is no owned candidate referral in §4.2's EIP table. The separate §4.3
CPP CP.22/CP.42 concurrency row refers to no candidate; CP.22 was read as the
CS-20 comparison above, CP.42 is not freshly read or merged. It supplies no
callback-invariant theorem. §3 noncandidate fields, §5 agent/disagreement
discussion and §6 silences retain k543's accounting ownership.

## Revision and locator mapping

| Earlier locator | Current locator | Unchanged-meaning rationale |
|---|---|---|
| `entry-coarsen-a-chatty-interface.md` at parent `ac5bcd1b29c7e7af3ac66c28ef52abd51abe3b13`, revision 1 | Same file at the commit recording `solutions-interface-and-retrieval-k534`, revision 1 | One Evidence row, provenance and editorial note; original bytes retained in order. No multi-backend delivery or preserved-outcome claim. |
| `entry-state-pre-and-postconditions.md` at the same parent, revision 1 | Same file at the k534 commit, revision 1 | Same three editorial additions. No enforcement, sequentiality, old-input or authority field changes. |
| `entry-separate-query-from-modifier.md` at the same parent, revision 1 | Same file at the k534 commit, revision 1 | Same three editorial additions. No atomic-pair exemption, lost-result permission or pure-query equivalence claim. |
| `entry-hide-a-changeable-decision.md` at the same parent, revision 2 | Same file at the k534 commit, revision 2 | Same three editorial additions. No new retrieval, purpose-specific port, custody, change-axis or preservation field. |
| `entry-one-owner-for-cleanup.md` at the same parent, revision 1 | Same file at the k534 commit, revision 1 | Same three editorial additions. No scope/timing, failure, escape, ABI or exclusive-mutation guarantee. |

The enclosing commit supplies the new locator without embedding its own hash.
Views regenerate after the final entry edit. Original admission/exposure remains.

## Validation

The first `task check` run was deliberately interrupted (exit 201) during the
conformance mutation suite, after formatting, shellcheck, clippy, plugin install
and main conformance passed. It is not a full pass. Inspection of the saved
primary HTML confirmed lowercase `ri-pre`/`rr-raii` named anchors, and the two
new CPP link fragments were corrected only after that process group was reaped.
All 4750 tracked subject paths/hashes matched across the interrupted run;
its manifest SHA-256 was
`7f8e4da31146e9f1eb7ff2886f4fa64377a5f9d307aa2cb775c8a26aebcdf042`.

The initial temporary source-row checker also exposed its own overbroad page
normalisation: it removed SOAD's page 81 from the source title. Restricting that
normalisation to §4.1's appended printed-page locators restored exact §4.3
identity. The complete controls were then rerun; no research row was changed.

Final validation follows the corrected links and last regeneration:

- `task check` exited 0, reporting all 12 principal checks passed. The isolated
  Cargo workspace section has 109 successful summaries: 1481 passed, zero
  failed and 10 ignored. All six walkthrough books passed final validation with
  zero deferred lines; the catalogue check accepted 2120 generated views.
- The measured subjects were all 4750 tracked paths plus the temporary
  source/accounting control and freeze scripts. Every path and SHA-256 matched
  before and after the full run. The manifest SHA-256 was
  `432501ed85d2bdd63474c94857f4981e01d26711488f1b4d15a864b7601a7183`.
  This freezes repository subjects and those two instruments, not installed
  tools, the operating system or remote sources.
- Removing the three Evidence/provenance/editorial insertions from each of the
  five entries restored every original parent byte. Original contracts,
  substantive revisions, admission and untested exposure are retained.
- The kept disposition instrument found each CS-01–20 exactly once and every
  CS-21–43 zero times, explicitly still live. Its whole-register exit 1 is the
  expected incomplete-accounting result, not a whole-register pass. Deleting
  and duplicating each completed candidate in separate copies produced only
  that candidate's zero/two result: 40 controls.
- Exact source-row enumeration retained all eleven referrals and their entire
  expanded candidate lists. Each separate deletion/duplicate copy identified
  only its source row: 22 controls. There is no owned EIP referral; noncandidate
  source fields retain the later accounting ownership above.
- `task catalogue:unlinked` reported 124 entries and 318 rows (124 baseline,
  194 others). Removing the value-entry authority-alternative link in a copy
  produced 319 rows, retaining every original tuple and multiplicity and adding
  only `carry-the-guarantee-in-the-value` / `alternative-to` /
  `Assign each condition to its authority`.
- `task catalogue:quotes -- docs/research/catalogue-solutions-a.md` reported
  zero added quotation strings and zero unmatched in six files. The research
  register's byte SHA-256 remained
  `5a6e38c2fd4c6b6dee8c880fde01fce8e8fa0d5c1a0627243f196d2014457628`.

Several native binaries paused before first test output. Read-only samples of
the lifecycle and leaf binaries showed `_dyld_start`; they later resumed and
passed under the default runner without source, environment, cache or security
changes. The cause was not established. The ten ignored results include native
harness/network/mux prerequisites and subprocess fixtures; they are not newly
passed live-harness or network tests.

Reporting and retirement follow that completed measurement window. One blank
README separator is removed so CS-17–20 continue the existing disposition
table. No entry, generated view or executable subject changes after the full
run. Structural checks establish no application, efficacy, deployed guarantee
or verification-cost saving.

After those reporting edits, `task catalogue:check`, the quotation check and
all candidate/source/unlinked controls passed again with the same results.
The README now has one uninterrupted CS-01–20 table. Comparison with the frozen
manifest found differences only in this report, that README and the task's
decision log; all entry, generated-view and executable hashes remained equal.

The graph CLI refused startup because an active pre-coordination or unverified
CBM generation prevented admission. Direct Markdown and primary-source reads
supplied the evidence; no graph generation/coverage or exhaustive symbol claim
is made.
