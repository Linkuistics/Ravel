# Solutions catalogue: closing accounting, screens and limits

## Dispositions and standing

`solutions-unmapped-and-screened-k543` closes `catalogue-solutions-k42` under
`catalogue-breadth-k20`. It owns the final accounting that its fifteen sibling
slices left open in `docs/research/catalogue-solutions-a.md`: every row of §4.1,
§4.2 and §4.3; the twelve kind sections of §3, including the two with no
candidate; the reading rules and limits of §§1, 2, 3, 5 and 6; the thirteen §2
source groups; and the leads that earlier clusters handed to
`catalogue-solutions`. The README's
[solutions block](README.md#catalogue-solutions-register-catalogue-solutions-k42)
owns each final disposition, one row per unit. The research register is
unchanged.

All 43 candidates already had their final dispositions from k528–k542: each
merged editorially into an existing entry as scoped consistency evidence, or
was rejected as an incomplete standalone nomination. None admitted a new entry.
This slice does not reopen those decisions. A source row inherits the actual
disposition of every candidate it names and records only the credit its own
source supplied. A bundled row, a repeated article or a second summary of one
source is correlated, never independent support, and presence in a row admits
none of a candidate's unadopted contracts.

Each row falls into one class. `credited` rows are the sources whose own text
supplied the scoped consistency evidence now merged into an entry. `referral`
rows name a candidate and supply none of their own credit. The remaining
classes record what the row is: an `alternative`, a `field lead`, a modelling
or runtime `instrument`, a design-judgement `loop`, a team `practice`, an
`unmapped driver` (size, throughput, isolation or similar quality drivers with
no entanglement) or an `unread` body.

No catalogue entry, selection field, alias, route, substantive revision,
admission or trial exposure changes, and no entry gains a locator mapping. No
new move contract or uncertain architectural decision is authored, so no
producer review chain or ADR is warranted. Every entry stays untested, and
this accounting supplies neither preservation nor effectiveness evidence.

One instrument changed. `scripts/catalogue-dispositions.sh` gained three
opt-in flags, `--source-tables`, `--kinds` and `--prose`, because the solutions
register's screened rows are tables under `### 4.N` headings and its limits are
prose, shapes the script did not read. Without a flag the script's output for
all six registers is byte-identical to its output at the parent commit.

## Evidence extent and access

This is a register-mediated closing pass on 7 October 2026, with saved primary
text reread for the rows no earlier slice had read. The saved fetches are the
research pass's `/tmp/grove-k41-fetches/<id>.txt`, where `<id>` is the first 16
hexadecimal digits of the SHA-256 of the page URL, and `/tmp/grove-k41-ddd-pages.txt`
for the Reference's pages. They are disposable reading aids; the durable
evidence is each source's URL and printed page or section locator in the
register. No browser, spoofed user agent, personal identifier, login or
bot-wall workaround was used, and no source was fetched again.

| Source | Extent reread in this slice |
|---|---|
| Evans, [DDD Reference](https://www.domainlanguage.com/wp-content/uploads/2016/05/DDD_Reference_2015-03.pdf) (CC BY 4.0) | Printed pp. 2–8, 26, 29, 40, 42, 43 and 49: Bounded Context, Ubiquitous Language, Continuous Integration, Model-Driven Design, Hands-on Modelers, Refactoring Toward Deeper Insight, Drawing on Established Formalisms, Context Map, Core Domain, Domain Vision Statement, Highlighted Core and System Metaphor. The other rows rest on the owners' records cited in them. |
| Hohpe and Woolf, EIP public pages | Problem, solution and body to the book referral for: File Transfer `77be0a6f48988e9b`; Shared Database `cf2b12aed9954f0f`; Remote Procedure Invocation `9427690de4b39413`; Messaging `15f31a15731437f5`; Message Channel `5448095f6f55b91d`; Point-to-Point Channel `756d2672d9ca012f`; Publish-Subscribe Channel `440bac0bbeae5e94`; Message Filter `e5da43aa722c38ef`; Content Filter `9be561e6243b528b`; Claim Check `e66d7007e12525d5`; Polling Consumer `ee4e86d4876f49fc`; Event-Driven Consumer `562e6414de8c1135`; Competing Consumers `ade305d8088de237`; Selective Consumer `ce959af8572322d9`; Control Bus `06ecba938da76c35`; Detour `6d9c1ae7af9f16e0`; Wire Tap `c29e0aeb8b0fe3fc`; Message History `308da02f3f5acbb9`; Message Store `30e6caeff3247d2a`; Test Message `06532257f7e2a939`; Channel Purger `266545b90afe5dca`. Several pages end at "read the entire pattern in the book"; the book is unread. |
| Microsoft, Azure patterns | Opening summary, context and problem of [Claim Check](https://learn.microsoft.com/en-us/azure/architecture/patterns/claim-check) `6c07750b0cb1cdc9`, [Deployment Stamp](https://learn.microsoft.com/en-us/azure/architecture/patterns/deployment-stamp) `56cd3fbd20eb0f0c` and [Valet Key](https://learn.microsoft.com/en-us/azure/architecture/patterns/valet-key) `97807ff075327965`; for Claim Check also the considerations (payload and token consistency, payload lifecycle ownership) and the compression and natural-splitting alternatives. The other passages stand on the register's reading. |
| Fowler, PoEAA | [Transaction Script](https://martinfowler.com/eaaCatalog/transactionScript.html) `89c9d3e6697365dd` and [Domain Model](https://martinfowler.com/eaaCatalog/domainModel.html) `e29b9ce9f733734f`, both full public summaries. |
| Gamma, Helm and Johnson interview; Shalloway and Trott | The opening exchanges of the [2009 interview](https://www.informit.com/articles/article.aspx?p=1404056) `870cd767d4db744f` (design for change early or later, patterns as refactoring targets, languages that need fewer patterns) and the first public page of the [Bridge chapter](https://www.informit.com/articles/article.aspx?p=1398603) `8fae13ad58e385d9`. |
| Liu, Lo et al., [AG1 v4](https://arxiv.org/html/2405.10467v4) | Summary sentences for the goal creators, retrieval augmented generation, querying and planning, prompt/response optimiser, registry, adapter and evaluator in `4fb6db296a85ef4c`. The §4.3, §4.12–4.16 passages stay with their owners (k538, k542). |
| Stroustrup and Sutter, [C++ Core Guidelines](https://isocpp.github.io/CppCoreGuidelines/CppCoreGuidelines) | I.2, the R.6 cross-reference, CP.22 and CP.42 sections in `8117f6cdcbd0c4fa`, including their examples and enforcement notes. The introduction's MIT-style grant is in the register's §2. |
| POSA slides, ML study, PoEAA index, SOAD §§6.3.2 and 7.2 | Not reread. These rows rest on the register's reading and on their owners' records, as each row's Records links show. |

Fresh summaries only: no quotation, code, figure or adapted passage is
reproduced. The register contains no checked quotations. Public access to
copyrighted pages or an open manuscript establishes no general adaptation
grant: only the DDD Reference, ddd-crew, the EIP core pattern statements and
the C++ Core Guidelines carry grants, and each applies under its own terms
(CC BY 4.0, CC BY-SA 4.0, CC BY 4.0 by the author's permission, and an
MIT-style licence). The codebase-memory server failed to connect in this
session, so no graph, coverage or exhaustive-symbol claim is made; Markdown
discovery and exact reads supplied every comparison.

## Whole-predicate comparisons for the noncandidate fields

Each comparison reads the entry's complete current route and conditions, not
its name. An unsupported premise is not a universal exclusion: a concrete
system could supply it through separate evidence. None of these comparisons
changes an entry, and none upgrades an evidence grade.

| Rows | Current entry and revision | Complete predicate compared | Conclusion |
|---|---|---|---|
| POSA Active Object, Half-Sync/Half-Async, Monitor Object | [single-writer](../../plugins/linkuistics/skills/decomposition-design/references/catalogue/entry-single-writer.md), 1 | A named invariant over data several contexts mutate, every mutation expressible as a request that one context applies, and a request rate that one context carries within the latency bound. | Active Object separates invocation from execution through a queue but names no invariant, request-form check or throughput bound. Monitor Object keeps several threads inside one object, the opposite arrangement. A field lead only. |
| The same rows | [take-concurrency-out-of-the-verified-scope](../../plugins/linkuistics/skills/decomposition-design/references/catalogue/entry-take-concurrency-out-of-the-verified-scope.md), 1 | A property whose check cost lies in interleavings, run-to-completion entries, a latency bound, and named and authorised dropped guarantees. | The slides give queue and lock mechanics, with no property, run-to-completion argument or authorised drop. No route. |
| The same rows and AG2's external state | [keep-state-and-iteration-in-a-verified-library](../../plugins/linkuistics/skills/decomposition-design/references/catalogue/entry-keep-state-and-iteration-in-a-verified-library.md), 2 | State and iteration confinable behind a stated interface whose contracts are proved once, with the logic keeping neither. | AG2 names external state but supplies neither a verified library nor that library's contract. No credit. |
| CPP CP.22 and CP.42 | [no-call-backs-while-invariants-are-broken](../../plugins/linkuistics/skills/decomposition-design/references/catalogue/entry-no-call-backs-while-invariants-are-broken.md), 1 | A named invariant, an outcall made while it is broken, a possible call back, and a needed interaction that can be met with the invariant restored first, the notification deferred or the re-entrant call refused. | CP.22's reason is deadlock; its note that the invariant must hold before the call is incidental to a recursive-mutex example. CP.42's lost wake-up is a condition-variable rule. Neither names the entry's premises. No merge, and CP.22 stays the comparison k534 already made. |
| CPP I.2, with R.6 as its cross-reference | [make-inputs-explicit](../../plugins/linkuistics/skills/decomposition-design/references/catalogue/entry-make-inputs-explicit.md), 3 | A boundary obstructed by values received through temporaries, shared fields or global variables, each recomputable or passable at the call, with write and read order preserved. | I.2 says non-const globals hide dependencies and offers passing a const reference. That is consistent in general form with the global-input statements the entry already carries from other sources. It adds no field, signal, precondition or contraindication and says nothing about write order, so it is recorded and not merged. The register's two "warnings" are one: R.6 only refers to I.2. |
| Azure Claim Check; EIP Claim Check | [link-to-related-data-instead-of-embedding-it](../../plugins/linkuistics/skills/decomposition-design/references/catalogue/entry-link-to-related-data-instead-of-embedding-it.md), 2 | Embedded data owned by another party whose representation callers must know, an identity of its own, owner fetch within bounds, and a cost of embedding. | Claim Check's driver is payload size, with no representation-change dependence between parties. The store, publication and deletion duties it adds are real, and the Azure page states that payload write and token publication are not one atomic transaction. Unmapped driver; no move. |
| Azure Valet Key; EIP Message Filter | [assign-obligation-to-its-authority](../../plugins/linkuistics/skills/decomposition-design/references/catalogue/entry-assign-obligation-to-its-authority.md), 1; [let-the-provider-refuse-work](../../plugins/linkuistics/skills/decomposition-design/references/catalogue/entry-let-the-provider-refuse-work.md), 2 | A condition checked by several callers or owed by a party that cannot observe it, exactly one controlling participant, and a restated contract; and an absent admission rule, pre-effect refusal and caller-distinguishable outcomes. | Valet Key hands a client a restricted capability so the application stops being the gatekeeper; its driver is resource load and no repeated condition is shown. Message Filter discards work that fails a criterion with no refusal outcome the sender can tell from acceptance. Field leads; discarding needs an authorised promise. |
| Transition obstacle (CS-21 and CS-42 secondary routes) | [contain-compatibility-at-a-boundary](../../plugins/linkuistics/skills/decomposition-design/references/catalogue/entry-contain-compatibility-at-a-boundary.md), 1; [expand-migrate-contract](../../plugins/linkuistics/skills/decomposition-design/references/catalogue/entry-expand-migrate-contract.md), 1; [state-the-compatibility-promise](../../plugins/linkuistics/skills/decomposition-design/references/catalogue/entry-state-the-compatibility-promise.md), 8 | Containment needs a changed form, consumers who cannot move, accepted support, one boundary and computable differences; expand/contract needs distinguishable forms and a named contract-step owner; the promise needs outside consumers, a named harm and a checkable per-element statement. | Naming an Adapter, a format indicator or a stamp supplies none of those premises. CS-21's translation source does not prove a finite migration, and CS-42's version field supports a transition only once consumer and retention promises are stated, which is the promise entry's own condition. The evolution register keeps cutover, expand/contract, old oracles and deployment exposure. |

The EIP system-management rows (Control Bus, Detour, Wire Tap, Message History,
Message Store, Test Message, Channel Purger) are runtime instruments, not
checks on a decomposition: none changes a party, state, interface or promise.
DDD's Core Domain, Refactoring Toward Deeper Insight and Evolving Order, and
AG1's goal, planning and reflection patterns, are design-judgement loops that
the campaign's iteration owns. Size, throughput, isolation and retrieval drivers
(Content Filter, Claim Check, Competing Consumers, Deployment Stamp, retrieval
augmented generation) have no entanglement and so no route. Hands-on Modelers
is a team practice. Each is a screen by this maintainer's reading of the missing
premise, not an impossibility in a separately qualified design.

## Limits and unread leads

The register's silences stay bounded to its read surfaces. No source was found
for a demonstrated decrease in formal-verification cost from these moves, a
reliable module size for agents or the effectiveness of this routing procedure.
That is not a claim that none exists. The agent lens and the near-free-rewrite
check remain hypotheses for trial design, which keeps its three separate costs
(constructing a replacement, establishing equivalence, transitioning external
state and consumers). Cheap code or an oracle transfers no authority over
external effects, outstanding messages, persisted records or consumer promises.

The unread bodies (the DDD 2004 book, the EIP book, GoF's other 20 patterns and
selection matrix, the POSA books, other Azure, CCP and PoEAA pages, AG2's audit
and incidents, ML's cited bodies, the remaining guidelines, SOAD's issue model
and AWS) and the earlier-cluster handoffs are individual rows in the README,
each with the reason it stays unread. None becomes support through this close,
and a row reopens only for a named missing mechanism, never to raise a
catalogue's count. The research register's own structural validation was
reperformed for what this slice enumerates; its 69 link definitions are unique
and each is used, and none was fetched again.

The register's nominations contain one correction for its maintainer, recorded
and not applied: the CPP I.2/R.6 row names two warnings, but R.6 only refers to
I.2. Earlier registers' remaining inconsistencies stay recorded in their own
blocks.

Existing leaves keep their own scope. `requirement-branch-publication-scoping-k223`,
`merge-inverse-whole-predicate-k242` and `catalogue-historical-admission-link-k443`
retain their per-entry sweeps; this slice found no new defect in an admitted
entry and adds no sweep.

## Validation

- `task catalogue:generate` regenerated all 2120 views and `task catalogue:check`
  checked them; no authored catalogue input changed in this slice, so no view
  changed. `task check` exits 0: all 12 principal groups pass, Rust reports
  1481 passed, zero failed and ten ignored default declarations, and all six
  books pass in final mode. `scripts/check.sh` lints the changed script with
  shellcheck. No checker, fixture, cache, security, production code or entry
  was changed; the research register is byte-identical to its parent.
- `scripts/catalogue-dispositions.sh --source-tables 4 --kinds 3 --prose
  1,2,3,5,6 docs/research/catalogue-solutions-a.md 'Catalogue-solutions
  register'` enumerates 229 units, each named exactly once: 43 candidate
  headings, 152 §4 rows (45, 65 and 42), 12 kind headings and 22 prose items.
  Deleting any unit's row in a copy fails the run and names exactly that unit
  at zero with every other unit unchanged; duplicating it names it at two.
  All 229 deletions and all 229 duplications behaved so. Without a flag the
  script's output is byte-identical to its output at the parent for the moves,
  forces, smells, coordination and evolution registers. The solutions
  register's default run keeps its 43 candidate lines identical and differs
  only in the additional extra rows this slice wrote.
- The 13 source-group rows equal the first cells of register §2's table, and
  the 34 handoff rows equal the leads in the `catalogue-solutions` bullet of
  the forces, smells and coordination registers' §8.2 (and the README's
  Saga/CQRS and Decorator rows), each once; the five earlier README rows
  marked as handed to `catalogue-solutions-k41` are all mapped. Each of those
  47 rows was deleted and duplicated in a copy and the changed counts
  detected (94 controls).
- Every one of the 152 source rows lists exactly the candidates its register
  row names, with each candidate's actual merged or rejected outcome from the
  first table. Dropping one inherited candidate, and flipping one outcome, in
  each of the 107 rows that name a candidate was detected on exactly that row
  (214 controls). The 43 candidate rows are byte-identical to the parent
  except CS-01's one pointer sentence, and the README outside the solutions
  block is byte-identical.
- The structural checks were also seen to fail on wrong subjects: a README
  without one handoff row, without one source-group row, with Aggregator's
  inherited outcome flipped, and without the Wire Tap row each failed the
  matching check and no other check, apart from the dependent checks of the
  missing unit row.
- `task catalogue:unlinked` reproduces all 318 rows over 124 entries (124
  baseline, 194 others). Unlinking one Relations target in a copy (the
  `accept-now-and-complete-later` composition with `put-distribution-in-the-interface`)
  keeps every original row and adds exactly that row. Local links in the
  solutions block and this record resolve.
- The 767 item-level controls (458 unit, 26 source-group, 68 handoff, 214
  inheritance and one unlinked mutation) agree between the trial and the
  measured run; totals alone were not relied on.

The frozen measurement covers the 4759 tracked paths returned by `jj file
list` (symlinks hashed through their targets) plus the control script, the
freeze script and the pre-edit README copy. Every path and SHA-256 matched
before and after the measured run, which started at 02:15:17Z and finished at
02:29:13Z on 7 October 2026. The sorted manifest's SHA-256 is
`4a0e138611e79a0e8fa32aa0c5c03943402d987000dfbfcdc4308a46fada1368`, the check
log's `97d986f930766d3876cd2a0b52e0223f4109e2fcd8a50ab9aafecbef37c56668` and
the control log's `df3595f4c87525234be9835181c9ba6773c09c8b17062cfb7aaae86a1a2e6cec`.
Each output had one writer, and no measured subject was edited while the run
was in progress. This section, the task log and the parent handoffs were
written after the run, and retirement follows. The scripts, logs and mutated
copies are session-local aids; the reusable enumeration is the repository
script and task.

These are structural and accounting checks. They establish no source
replication, deployed preservation, selection efficacy or formal-verification
saving, and register completeness is accounting, not effectiveness.

K42's Done when is met: every candidate is merged or rejected with its reason;
no admission was made, so the admission rule and the selection fields are
unaffected; decision pages are unchanged and within the schema's limit; the
views regenerate and check cleanly, and the full check passes. K543's
retirement closes `catalogue-solutions-k42`. The breadth node stays open for
the leaves it already holds. This close authorises no requirement change, tool
removal, deployment or release.
