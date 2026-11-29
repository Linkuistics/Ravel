# Aggregate custody, values and transaction identity: bounded dispositions

## Scope and standing

`solutions-invariant-and-identity-k531` disposes of CS-08–10 in
`docs/research/catalogue-solutions-a.md`. The README solutions block owns the
final candidate rows; the research register remains unchanged. CS-08 merges
editorial source-context evidence into
[one-consistency-unit-per-invariant](../../plugins/linkuistics/skills/decomposition-design/references/catalogue/entry-one-consistency-unit-per-invariant.md).
CS-09 merges general-form immutable-value evidence into
[stop-exposing-a-mutable-representation](../../plugins/linkuistics/skills/decomposition-design/references/catalogue/entry-stop-exposing-a-mutable-representation.md).
Both retain substantive revision 1. CS-10 is rejected as an incomplete
standalone nomination; no complete new move is admitted. Rejection records
missing selectable contracts, not that these patterns cannot be useful.

Reviser: k531 under the owner's commissioned admission scope. The entries
retain their seed authors/admitters (k148 and k149 respectively), self-admitted
standing, active lifecycle and untested exposure. Header, selection/application
contracts, obligations, checks, relations, agent premises and examples remain
unchanged. Only Evidence rows, provenance and editorial revision notes change.
No new move earns a scheduled review leaf, no in-session reviewer is
materialised, and no architectural decision or ADR changes. Reference evidence
maintenance adds no behaviour-shaping skill rule or application result.

## Source access and rights

Primary reading on 7 October 2026 follows register §1–2. Additions are fresh
summaries, with no quotation, code, diagram or adapted passage.

| Surface | Read extent and credit |
|---|---|
| Eric Evans, [DDD Reference](https://www.domainlanguage.com/wp-content/uploads/2016/05/DDD_Reference_2015-03.pdf), 2015 | Public PDF opened; complete selected summaries read from saved primary `/tmp/grove-k528-ddd.pdf`/`.txt`: printed pp. 11–12, 16, 23–24 and cover licence. Printed labels were matched to PDF indices 17, 18, 22, 29 and 30, rather than assuming the printed page equals the viewer index. CC BY 4.0. A: teaching arguments, not measurements. P. 16 supplies source context for an already credited passage; p. 12 supplies general-form value evidence. Other summaries are comparisons/unadopted referrals. Full 2004 book remains unread. |
| Martin Fowler, [Identity Map](https://martinfowler.com/eaaCatalog/identityMap.html), 5 March 2003 | Current public intent and complete motivation read through the chapter-continuation link. A: illustrative correctness/performance motivation, not a measured application. No adaptation grant established; summarise-only. Diagram, linked chapter and full PoEAA book remain unmined. |

No browser, spoofed user agent, personal identifier or wall workaround was
used. Temporary fetches are reading aids; durable URLs and locators above
remain usable without them. No framework/API decision or current ORM support
claim is made. Existing survey/register evidence keeps its stated access:
this read does not promote Vernon's, Fowler's other pages or a production
report's access or independence.

## Candidate decisions and unsupported fields

**CS-08.** Aggregate-wide rules and synchronous within-boundary enforcement
are consistent with the existing consistency-unit mechanism. Evans's p. 16
is already credited through coordination CC-01; the direct read supplies
the full context and exact locator, not independent corroboration. The source
allows temporary references to internal members within one operation and
enforcement by a designated framework. Those clauses do not establish that
every threatening operation is inside the owner or that every escaped write
path is closed. Neither is adopted as a new delivery. The full aggregate
contract is not merged into mutable exposure or admitted as another move.

Evans also prescribes asynchronous cross-boundary updates and one-server
placement. The current consistency entry leaves each spanning operation's
policy explicit and permits coordination. Retain that difference; source
topology does not replace the entry's policy. Aggregate membership or a
connected object graph does not establish a true invariant, permanent owner,
complete state/mutator inventory, affordable write rate or authority to regroup.
Concurrent preservation, migration with old writers, storage conversion,
failure/recovery and an executable oracle remain unqualified. The register's
enumerate-aliases proposal is an inferred check, not a result.

**CS-09.** Value Objects' attribute/logic focus and immutability are consistent
with the exposure entry's existing immutable-values delivery only. The source
supplies neither its decided owner and threatened rule nor a complete inventory
of writable boundary references, replacement operations, client observations,
allocation bounds or accepted authority. The existing `value object` alias
from CM-24 stays; another source gives no second alias or new admission.

Entities distinguishes identity/lifecycle continuity from equal attributes;
changing such an object to value semantics can remove a required observation.
No identity-removal condition or check is added. Standalone Classes recommends
self-contained concepts without a specific harmful edge or transition.
Closure of Operations concerns same-type arguments/results and allows entity
results too; neither same-type return nor immutability establishes a named
construction fact. No merge into exclusive ownership or guarantee-in-value
is made. Nested mutability, foreign/runtime references, equality semantics,
identity-sensitive clients, costs, conversion intermediates and published
write capabilities remain unqualified. Existing k223 publication-authority
work retains its ownership; this evidence does not repair or approve those
entries' consumer-based exemptions.

**CS-10.** Identity Map reuses previously loaded objects within one business
transaction. Avoiding duplicate loads and divergent in-memory updates does not
give every mutation to one owner, or define a serialising execution context.
Several clients can receive the same cached object; key reuse alone establishes
no protected mutation contract. The motivation's possible remote-call saving
is an argument, not a result or independent efficacy evidence.

The public summary does not qualify all loaders, key equivalence, creation and
insertion races, eviction/reload, deletion, transaction termination, stale
references, cross-session freshness or concurrent database changes. It supplies
no migration/intermediate-state protocol, preservation oracle, owner authority,
recovery, resource bound or full obligation ledger. Repeated-load and lifecycle
checks in the register are proposed inference. A transaction-local map is not
distributed identity agreement, an exclusive mutation owner or an identity-only
peer reference. No evidence row, alias, route or new entry is credited. Reopen
only with a qualified scope/load-path/lifetime contract and completed selection,
preservation, authority and check fields; a familiar ORM name supplies none.

All three inherit register §1's missing routing implication, instantiated
authority/obligation ledger, regroup/delivery comparison and actual trial.
Secondary kinds need independently supported complete predicates. No
`joint-verification`, `caller-obligation`, `dependency-tangle` or transition
route is added. Claims about cheaper agent editing or fewer hidden aliases
remain trial hypotheses; no source measures this method's selection, transfer
or verification cost.

## Whole-predicate comparisons

These are bounded comparisons with current contracts, not exhaustive absence
claims. Unknown premises do not prove that no qualified application could meet
an entry. Route/signal extraction searches aggregate, invariant, alias,
immutability, identity, transaction, duplicated-object, shared-mutable and
construction terms with the existing positive/extraction and empty-term
controls. The named comparisons below were read as whole contracts rather
than accepted from their titles or a single returned clause.

| Entry and revision | Complete-contract comparison |
|---|---|
| `one-consistency-unit-per-invariant`, 1 | Requires a true end-of-operation invariant across current/proposed owners, all constrained state and threatening operations under one permanent owner, sufficient write/size bounds, identity-based outside access, preserved operations and accepted grouping. CS-08 supplies only general grouping/enforcement evidence, not that conjunction; its temporary references/framework clause is not adopted. CS-09's identity absence and CS-10's one cached instance establish neither all state nor all mutators under that owner. The backlog-chart near miss still fails true-invariant scope. |
| `stop-exposing-a-mutable-representation`, 1 | Requires a decided owner and threatened rule, returned/stored writable references, complete path inventory, each write replaceable or unnecessary, no observation of shared changes required, affordable copies/allocation and authorised published-path closure. CS-09 supplies only immutable-value evidence. CS-08 permits a temporary internal reference, so root selection alone proves no closed path. CS-10 deliberately reuses objects without specifying protected writes. No new route or guarantee; spreadsheet/geometry contrasts still discriminate preservation and owner/rule failures. |
| `make-ownership-exclusive`, 1 | Requires accidental mutable sharing, an invariant/property, every holder/path known, each non-owner served by independent copies/requests/transfer, copies not needing equality, preserved views and affordable costs; joint verification additionally requires tree-shaped state and an argument for unchecked code. CS-09's immutable values do not select a unique mutable owner or establish those premises. CS-10 gathers references to one object rather than removing second write paths. Required identity or shared observations must remain. No type/proof contribution. |
| `carry-the-guarantee-in-the-value`, 1 | Requires an intrinsic named fact, a check/field rule, downstream reliance/guards, restricted construction on every path, exact accepted-input/state preservation and authority for narrowed published inputs. Value immutability and closure under one type establish no such fact or constructor discipline. Aggregate invariants may depend on mutable state; transaction identity depends on external cache/lifetime state. The remote-seat near miss remains. No guarantee contribution. |
| `hold-an-identity-and-resolve-it-explicitly`, 1 | Requires navigation changing/loading peer state, no spanning invariant or atomic published pair, resolution by an outside coordinator, no hidden lookup bypass, affordable orchestration and preserved outcomes. CS-10 returns the already loaded object; it neither removes navigation nor moves resolution outside the invariant owner. Entities' conceptual identity supplies no transformation. CS-08's root reference does not establish identity-only reference or this no-spanning-rule condition. No merge. |
| `single-writer`, 1 | Requires genuine concurrent mutators and a named invariant, complete request-form mutations, one execution context carrying the workload, qualified reader freshness and preserved writer outcomes with any read downgrade authorised. One aggregate root, one immutable value or one Identity Map specifies none of that full execution contract. In particular one cached instance can have many writers. No writer alias or request protocol is added. |
| `derive-redundant-state`, 1 | Requires a stored answer equal to a stated function of current/snapshot inputs, independent answer writers, pure derivation, every reader/writer, qualified read freshness/cost and preserved/authorised override outcomes. Returning a cached mutable object retains state and updates rather than deriving a redundant answer. Attributes and aggregate membership provide no function or override classification. No cache/freshness contribution. |

Earlier CM-24, smells CS-20/21 and coordination CC-01/02/08/66 retain their
actual dispositions. Their names do not establish another admission. Source
temporary aliases are not a counterexample to the catalogue's qualified
exclusive-owner contract, and not evidence that it is already satisfied.

## Every referring source row and handoff

These referrals are not additional candidate admissions. Final source
accounting remains k543's; multiply referring rows inherit each actual
disposition and preserve remaining owners.

| Register row | Actual credit and handoff |
|---|---|
| §4.1 Entities, p. 11 → CS-08/09 | Identity/lifecycle distinctions retained as comparisons, not an additional condition, alias or independent entanglement. Attribute equality does not authorise losing entity identity. |
| §4.1 Value Objects, p. 12 → CS-09 | Editorial general-form immutable-delivery evidence only; complete move and exclusive-ownership/constructor fields are not admitted. |
| §4.1 Aggregates, p. 16 → CS-08 | Editorial context for the already credited Evans source; temporary member references, framework enforcement, asynchronous crossing and placement choices are recorded without adoption. No mutable-exposure merge or independent corroboration. |
| §4.1 Standalone Classes, p. 23 → CS-09 | Self-contained-class/dependency advice recorded without adoption; no specific harmful edge, required behaviour or transformation contract. |
| §4.1 Closure of Operations, p. 24 → CS-09/18 | Same-type result field recorded without adoption, not a restricted-construction or invariant proof. CS-18 remains k534's independent later disposition; no interface guarantee is pre-admitted. |
| §4.3 PoEAA Service Layer; Data Mapper; Unit of Work; Identity Map; Repository; Remote Facade; Separated Interface; Plugin → CS-10 | Only Identity Map's public motivation is freshly read here; CS-10 is rejected as incomplete, with no field credit. Plugin retains k530's limited editorial contribution; CS-16/22/36/19/17/23 retain later owners. Full chapters and other bodies are not newly mined via the bundled row. |

No §4.2 EIP row refers to these candidates. The §4.3 row lists pattern names
and corresponds positionally to candidate numbers; literal `CS-10` matching
alone would miss it. The §4.1 slash shorthand also requires expansion.
Register §5's human/agent economics is hypothesis; §6's prior pattern/runtime
leads and access gaps are not newly mined here. Source presence supplies no
second admission or independent effectiveness result.

## Revision and locator mapping

| Earlier locator | Current locator | Unchanged-meaning rationale |
|---|---|---|
| `entry-one-consistency-unit-per-invariant.md` at parent `0d7a4ab9aa1badfed2f6697f3554f4daae73b171`, substantive revision 1 | Same file at the commit recording `solutions-invariant-and-identity-k531`, substantive revision 1 | One bounded Evidence row, direct-read provenance and editorial note. Entire pre-Evidence contract, header, original evidence, admission/lifecycle, agent premise and examples retained; source choices are not new obligations or weakened owner discipline. |
| `entry-stop-exposing-a-mutable-representation.md` at the same parent, substantive revision 1 | Same file at the commit recording `solutions-invariant-and-identity-k531`, substantive revision 1 | One general-form immutable-value Evidence row, provenance and editorial note. Entire pre-Evidence contract, header, original evidence, admission/lifecycle, agent premise and examples retained; no selection field, constructor guarantee or new alias. |

Views regenerate after the last entry edit. No grade, substantive revision,
admission or trial exposure changes. The current commit supplies the durable
new locator without a self-referential commit hash.

## Validation

- `task catalogue:generate`, then `task catalogue:check`: exit 0, 2120 views
  generated/checked after the last entry edit. Initial regeneration rejected
  repository-document links inside portable entries: the validator resolves
  catalogue-local resources. Replacing those links with the established plain
  repository-path citations fixed the input before this successful run.
- `task check`: exit 0, all twelve principal groups passed. The 109 Rust
  summaries report 1481 passed, zero failed and ten ignored tests. All six
  walkthrough books passed in final mode; the catalogue group checked 2120
  views again. Ignored native-harness/network cases and subprocess fixtures
  are distinguished from the direct pass count.
- `task catalogue:unlinked`: 124 entries, 318 rows (124 baseline, 194 others).
  Removing the exposure entry's Make ownership exclusive relation link in a
  copy produces 319 rows. Counter comparison preserves every original row
  with multiplicity and adds only that entry/`requires`/target tuple. The first
  control expected `alternative-to` and failed on the actual `requires` type;
  the expected tuple was corrected from the authored row before the successful
  run. The copy is supplied directly to `scripts/catalogue-unlinked.sh`;
  the Taskfile wrapper does not forward a directory argument.
- CS-01–10 uniquely match the completed prefix of enumerated candidate
  headings; each final row's deletion and duplication fails (20 controls).
  This establishes incremental accounting, not completion of CS-11–43.
- Every owned §4 referral matches uniquely; deletion and duplication of each
  fail (12 controls). Enumeration expands CS-08/09 and CS-09/18 shorthand
  and explicitly maps the bundled PoEAA row. The complete §4.2 table was read;
  it refers none of these candidates.
- Removing only the three declared editorial additions from each revised
  entry restores its entire original bytes. This checks original evidence as
  well as header, full contract, admission/lifecycle, agent premise and
  examples. The research register is byte-identical; SHA-256
  `5a6e38c2fd4c6b6dee8c880fde01fce8e8fa0d5c1a0627243f196d2014457628`.

The frozen principal run hashes all 4747 paths returned by `jj file list`,
following tracked symlinks to their targets. Subjects include entries, guide,
generated views, source/evidence registers, schema, Taskfile, task/briefs,
manifests, Rust sources, fixtures and check scripts. Every per-path SHA-256
and the complete path set match before and after the run. The sorted JSON
manifest's SHA-256 is
`4753084c946dd36fb56908600ed960ac398bce3bf73c5e4b5de0189c5df51a2d`.
One process wrote the principal log; no measured subject was edited during
that run. External dependencies/tool state, build/VCS metadata and dynamic
test output are outside the subjects. This validation section and task/node
reporting were written afterward; retirement follows that reporting window.
Session-local `/tmp/grove-k531-*` logs, manifests and copy controls are not
required durable artifacts.

The graph CLI refused startup because an active pre-coordination or unverified
CBM generation prevented admission. Direct Markdown and primary-source reads
supplied the evidence; no graph generation/coverage or exhaustive symbol claim
is made. Accounting and repository checks establish neither deployed
preservation, selection efficacy nor verification-cost savings.
