# Requirement-branch publication scoping: classification of every entry

Record of `requirement-branch-publication-scoping-k223`. It classifies each of
the decomposition catalogue's 124 admitted entries against the guide's
Conditional fields rule, and assigns each entry that needs revision to a batch
leaf. No entry changes in the session that wrote it; each batch leaf revises its
entries, repeats their admission, and updates this table's disposition cell.

## The rule being applied

The guide (`plugins/linkuistics/skills/decomposition-design/references/catalogue/guide.md`,
Conditional fields) says kind does not decide whether a promise changes: an
entry whose application can stop a provider delivering a published outcome
records that outcome as dropped, not moved or preserved, even when every known
consumer's need survives. Publication and the consumer inventory are different
facts. A scoping that leaves the requirement record empty because every caller
is inside the change, no consumer is known, or no one relies on the element is
sound only when the element was never published. Review
`test-seams-inputs-and-delegation-k221` (F1) found the defect in
`replace-inheritance-with-delegation`; `test-seams-inputs-and-delegation-k222`
repaired that entry.

## Method

Enumerate, then classify, rather than sweep a phrase. The surfaces read, for all
124 entries, were:

1. The entry's `conditional` header and, where present, its **Requirement
   change (conditional field)** paragraph (69 entries), each read in full.
2. Every typed precondition row of type Authority (55 entries without a
   requirement field, read in full; the others compared with their requirement
   paragraph).
3. For the 55 entries without a requirement field, the **Transition**
   paragraph, because a stopping state that retires a published form once
   consumers "have moved" or "confirmed" drops a published element on an
   inventory basis (the `dual-write-backfill-and-switch` family states the
   rule itself: removing the published form is a drop even after every
   consumer moved).
4. The sentence "Only an incidental choice or an authorised revision lets this
   branch proceed" and its variants in the Classification line (56 entries, by
   whole-text search over whitespace-normalised entries; the entries that
   already repair it, by `fault-transformer-requirement-branch-k500` and
   `intermediary-dropped-order-and-delivery-k501`, state "even if labelled
   incidental").

Each read asks one question: can this entry, as written, let a provider stop
delivering a published element with no requirement record and no contract
owner's decision, because no consumer outside the change is known, every
consumer is inside it, or the element is called incidental?

## Three defect classes

- **Inventory-keyed trigger (25 entries with a requirement field).** The
  field's trigger or its exemption names consumers: "where every caller is
  inside the change", "no outside consumer uses them", "published to consumers
  outside the change", or a tolerance test ("every published read tolerates
  that"). Repair: key the trigger on publication, say that it holds even when
  every known consumer is inside the change or none is known, and let the
  exemption stand only for an element never published or one that stays
  offered. Keep any disjunct that is already sound ("the operation stays",
  "never published", "told not to use the value afterwards"). The entry's
  Application, Transition, Result obligation rows, falsifiers and Evidence must
  agree with the repaired field; `replace-inheritance-with-delegation`
  revision 2 is the pattern.
- **Retirement keyed to the inventory, with no requirement field (11
  entries).** The Transition's last stopping state, or an Authority row,
  retires a published facade, forwarder, alias, wrapper or direct call once
  consumers "have moved", "confirmed" or "no longer use" it. The entry's
  conditional header declares no `requirement`. Repair: declare the field
  scoped to that branch (the guide's table: "any route or branch of another
  kind that drops a published promise, scoped to that branch"), with the
  paragraph and marker the check requires, and state in the Transition that the
  end condition says when the owner may retire the form, never whether a
  requirement record is owed.
- **The incidental-label disjunction (56 entries; 31 of them need only this).**
  "Only an incidental choice or an authorised revision lets this branch
  proceed" lets a published promise labelled incidental proceed without its
  contract owner's decision (k500 F1; k501 for the intermediary). Repair: any
  still-published promise needs its contract owner's decision whatever its
  label; only an evidenced never-published incidental choice, or an authorised
  revision, lets the branch proceed; an owed never-published outcome still needs
  its accounting and its owner's approval for a drop.

All three are material claim changes under the guide's Maintenance rule: they
change when a branch may proceed or what a record must cover. Each revised entry
advances `substantive-revision`, returns to `candidate` and repeats full
admission (a table row, an admission record and a locator-mapping row in
`docs/catalogue-evidence/README.md`, regenerated views). A batch leaf may judge
one entry's change editorial, with a locator-mapping row only, if on reading it
changes no claim; it records that judgement here.

## Batches

| Batch leaf | Entries |
|---|---:|
| `facade-retirement-a` | 6 |
| `facade-retirement-b` | 5 |
| `compat-forms` | 7 |
| `interface-elements-a` | 4 |
| `interface-elements-b` | 4 |
| `access-and-calls` | 6 |
| `consistency-reads` | 4 |
| `incidental-label-a` | 10 |
| `incidental-label-b` | 10 |
| `incidental-label-c` | 11 |

Ten leaves under `requirement-branch-publication-scoping-k223`; the node's
brief carries the repair rules and the checks each leaf runs.

## Controls

`task catalogue:scoping` checks that the table below names each of the 124
entry files exactly once and that every disposition is admitted. It was shown
failing on a copy of this record with one row deleted, one row duplicated, one
id renamed and one disposition changed (see the leaf's Decisions).

## Limits

The 57 entries classified sound rest on this semantic read of the three
surfaces above, not on a text sweep, and carry no claim beyond them: an entry
whose requirement trigger is keyed to publication can still fail on another
field this record did not read (for instance an Application step or a
falsifier), which a batch leaf touching it, or a review, would find. Sound means
the entry's scoping does not let a published element drop on the inventory or
the label alone. All entries stay `untested`. This record establishes nothing
about deployed preservation, selection efficacy or proof-cost savings.

## Classification

| Entry | Rev. at sweep | Requirement field | Disposition | Batch | Reason |
|---|---:|---|---|---|---|
| `accept-now-and-complete-later` | 2 | yes | revised, material, revision 3 | incidental-label-a | Requirement field sound; the Classification sentence "Only an incidental choice or an authorised revision lets this branch proceed" lets an incidental label stand in for a still-published promise's owner decision (k500 F1, k501). Revision 3 also re-keyed the synchronous-path contraindication and the Transition's retirement end condition on publication (k552). |
| `accumulate-then-coordinate-once` | 2 | yes | revised, material, revision 3 | consistency-reads | "Where every published interim read tolerates that" reads as a consumer-tolerance test; the trigger is what the published read promised. Also carries the shared incidental-choice disjunction. |
| `allocate-compatible-subcontracts` | 2 | no | sound as written | - | No published element is dropped, or the transition and authority rows exclude retiring one. |
| `assign-obligation-to-its-authority` | 1 | no | revised, material, revision 2 | facade-retirement-a | No requirement field. A caller-ward move publishes a new precondition, and the contract owner retires the old behaviour "once the consumer inventory shows that it is unused". |
| `bind-exception-handlers-to-nested-scopes` | 2 | yes | sound as written | - | Requirement trigger keyed to publication or to a stated published promise, not to the consumer inventory. |
| `bound-the-violation-and-compensate` | 1 | yes | revised, material, revision 2 | incidental-label-a | Requirement field sound; the Classification sentence "Only an incidental choice or an authorised revision lets this branch proceed" lets an incidental label stand in for a still-published promise's owner decision (k500 F1, k501). Revision 2 also stated that an empty consumer inventory authorises no drop and corrected the `requires` relation row (k552). |
| `branch-by-abstraction` | 1 | no | sound as written | - | No published element is dropped, or the transition and authority rows exclude retiring one. |
| `break-a-dependency-to-create-a-test-seam` | 2 | yes | revised, material, revision 4 | incidental-label-a | Requirement field sound; the Classification sentence "Only an incidental choice or an authorised revision lets this branch proceed" lets an incidental label stand in for a still-published promise's owner decision (k500 F1, k501). Revision 4 also made the requirement branch cover withdrawing an enabling point published outside the change, which the recovery and inverse row had keyed on use (k570, review k569 F2). |
| `build-on-the-simpler-mechanism` | 1 | no | sound as written | - | No published element is dropped, or the transition and authority rows exclude retiring one. |
| `carry-context-in-the-message-payload` | 2 | yes | revised, material, revision 3 | incidental-label-a | Requirement field sound; the Classification sentence "Only an incidental choice or an authorised revision lets this branch proceed" lets an incidental label stand in for a still-published promise's owner decision (k500 F1, k501). |
| `carry-the-guarantee-in-the-value` | 1 | yes | revised, material, revision 3 | interface-elements-a | "Where every caller is inside the change" exempts a published operation whose defined outcome for the excluded input is dropped. Also carries the shared incidental-choice disjunction. |
| `check-the-joint-at-component-observations` | 1 | no | sound as written | - | No published element is dropped, or the transition and authority rows exclude retiring one. |
| `choose-linearizable-objects` | 1 | yes | revised, material, revision 2 | incidental-label-a | Requirement field sound; the Classification sentence "Only an incidental choice or an authorised revision lets this branch proceed" lets an incidental label stand in for a still-published promise's owner decision (k500 F1, k501). Revision 2 also re-keyed the Transition's replica-answers-alone sentence on the published contract and added the matching falsifier (k552). |
| `coarsen-a-chatty-interface` | 1 | yes | revised, material, revision 3 | interface-elements-a | "Where every caller is inside the change" exempts retiring published fine-grained operations; observable intermediate states are keyed to outside consumers. Also carries the shared incidental-choice disjunction. |
| `collapse-layers-in-the-implementation` | 1 | no | sound as written | - | No published element is dropped, or the transition and authority rows exclude retiring one. |
| `confine-agreement-to-a-small-consistent-core` | 2 | no | sound as written | - | No published element is dropped, or the transition and authority rows exclude retiring one. |
| `confine-crash-safety-and-concurrency-to-one-layer` | 1 | no | sound as written | - | No published element is dropped, or the transition and authority rows exclude retiring one. |
| `connect-concepts-by-synchronisations` | 2 | no | revised, material, revision 4 | facade-retirement-a | No requirement field. A direct call to a part is removed "only when no caller outside the change still uses it". |
| `consolidate-deployment-keep-the-logical-boundary` | 1 | no | revised, material, revision 2 | facade-retirement-a | No requirement field. Each published endpoint alias is retired once its consumer's owner has moved or confirmed. |
| `contain-compatibility-at-a-boundary` | 1 | yes | revised, material, revision 2 | compat-forms | Trigger is "retired for consumers outside the change": a published carried form retired with no known outside consumer is not recorded. Also carries the shared incidental-choice disjunction. |
| `converge-an-interface-from-both-sides` | 1 | no | sound as written | - | No published element is dropped, or the transition and authority rows exclude retiring one. |
| `coordinate-only-the-non-confluent-pairs` | 5 | yes | revised, material, revision 6 | incidental-label-a | Requirement field not sound as first read: the local-read exemption ("Where every published read tolerates a unit's local state ...") and the Preservation precondition "Each consumer's reads tolerate a unit's local state between merges" start from consumers' tolerance, so a read that promised one agreed state could leave the record empty once every known reader accepted a stale value (referral from review k567 F4; re-keyed on what the published read's contract permits at revision 6). The Classification sentence "Only an incidental choice or an authorised revision lets this branch proceed" also lets an incidental label stand in for a still-published promise's owner decision (k500 F1, k501). |
| `declare-a-cancellation-region` | 2 | yes | sound as written | - | Requirement trigger keyed to publication or to a stated published promise, not to the consumer inventory. |
| `decompose-a-compound-operation` | 1 | yes | revised, material, revision 3 | incidental-label-a | Requirement field sound; the Classification sentence "Only an incidental choice or an authorised revision lets this branch proceed" lets an incidental label stand in for a still-published promise's owner decision (k500 F1, k501). Revision 2 also removed the Transition's "until the last caller of the effect you remove has moved" end condition and made the retirement branch hold whether or not a known caller remains (k552). Revision 3 also made the requirement branch cover withdrawing a published narrower operation, which the recovery had removed with "Nothing is lost" (k570, review k569 F1). |
| `define-errors-out-of-existence` | 2 | yes | revised, material, revision 4 | interface-elements-a | "Where every catcher is inside the change" exempts a published error outcome; the entry's own Result row already treats a published error as dropped on the owner's authority. Also carries the shared incidental-choice disjunction. |
| `delegate-an-obligation-to-a-trusted-component` | 1 | yes | sound as written | - | Requirement trigger keyed to publication or to a stated published promise, not to the consumer inventory. |
| `deprecate-with-enforcement` | 1 | yes | revised, material, revision 3 | compat-forms | "Published to consumers outside the change" makes publication depend on the consumer inventory. Also carries the shared incidental-choice disjunction. |
| `derive-redundant-state` | 1 | yes | revised, material, revision 3 | incidental-label-a | Requirement field sound; the Classification sentence "Only an incidental choice or an authorised revision lets this branch proceed" lets an incidental label stand in for a still-published promise's owner decision (k500 F1, k501). Revision 2 also re-keyed the opening claim, the override branch and the Transition on whether a published operation lets consumers write the answer (k552). Revision 3 also keyed the branch on a published write, not on a write able to set another value than the function (k570, review k569 F3). |
| `dual-write-backfill-and-switch` | 1 | yes | revised, material, revision 2 | compat-forms | Trigger and exemption key on consumers outside the change using the old store; a published old-store form retired with none known is unrecorded. The Transition's retirement-on-inventory needs the same read. Also carries the shared incidental-choice disjunction. |
| `duplicate-a-small-piece-to-cut-a-dependency` | 2 | no | sound as written | - | No published element is dropped, or the transition and authority rows exclude retiring one. |
| `expand-migrate-contract` | 1 | yes | revised, material, revision 3 | compat-forms | "Where every caller is inside the codebase" exempts a published old form. Also carries the shared incidental-choice disjunction. |
| `fence-a-replaceable-role-with-epochs-and-leases` | 2 | yes | sound as written | - | Requirement trigger keyed to publication or to a stated published promise, not to the consumer inventory. |
| `generalise-an-interface-shaped-by-one-caller` | 7 | yes | revised, material, revision 8 | incidental-label-a | Requirement field sound; the Classification sentence "Only an incidental choice or an authorised revision lets this branch proceed" lets an incidental label stand in for a still-published promise's owner decision (k500 F1, k501). Revision 8 also replaced the Transition's "withdrawn once no consumer needs it" stopping state with the owner's decision (k552). |
| `give-each-client-group-its-own-interface` | 6 | no | sound as written | - | No published element is dropped, or the transition and authority rows exclude retiring one. |
| `give-each-thread-a-rely-and-a-guarantee` | 1 | no | sound as written | - | No published element is dropped, or the transition and authority rows exclude retiring one. |
| `give-each-workload-its-own-share-of-a-resource` | 4 | yes | revised, material, revision 5 | incidental-label-a | Requirement field sound; the Classification sentence "Only an incidental choice or an authorised revision lets this branch proceed" lets an incidental label stand in for a still-published promise's owner decision (k500 F1, k501). |
| `give-peers-a-higher-level-owner` | 1 | yes | revised, material, revision 2 | interface-elements-a | Origin of the pattern: "every caller is inside the change" exempts a published peer operation. Also carries the shared incidental-choice disjunction. |
| `group-services-behind-a-domain-gateway` | 1 | yes | revised, material, revision 3 | access-and-calls | "No outside consumer uses them" exempts a published direct endpoint. Also carries the shared incidental-choice disjunction. |
| `hide-a-changeable-decision` | 2 | no | revised, material, revision 3 | facade-retirement-a | No requirement field. The old published form goes "once each consumer's owner has confirmed the move". |
| `hide-a-delegate-behind-its-server` | 4 | yes | revised, material, revision 5 | interface-elements-b | Accessor branch: "every consumer is inside the change" exempts a published accessor (the forwarder branch is already keyed to publication). Also carries the shared incidental-choice disjunction. |
| `hold-an-identity-and-resolve-it-explicitly` | 1 | no | sound as written | - | No published element is dropped, or the transition and authority rows exclude retiring one. |
| `inline-a-function-into-its-only-caller` | 1 | no | sound as written | - | No published element is dropped, or the transition and authority rows exclude retiring one. |
| `inline-a-wrong-abstraction-into-its-callers` | 1 | no | revised, material, revision 3 | facade-retirement-a | No requirement field. A published library function is "removed once no caller remains". |
| `insert-an-intermediary` | 3 | yes | sound as written | - | Requirement trigger keyed to publication or to a stated published promise, not to the consumer inventory. |
| `intercept-at-the-edge` | 1 | no | sound as written | - | No published element is dropped, or the transition and authority rows exclude retiring one. |
| `invert-a-dependency` | 1 | no | sound as written | - | No published element is dropped, or the transition and authority rows exclude retiring one. |
| `keep-a-read-only-replica-where-it-is-needed` | 8 | yes | sound as written | - | Requirement trigger keyed to publication or to a stated published promise, not to the consumer inventory. |
| `keep-parallel-composition-equivalent-to-a-serial-order` | 2 | no | sound as written | - | No published element is dropped, or the transition and authority rows exclude retiring one. |
| `keep-protocol-message-forms-disjoint` | 2 | yes | revised, material, revision 4 | compat-forms | "No external peer uses the old forms" exempts a promised accepted form. Also carries the shared incidental-choice disjunction. |
| `keep-state-and-iteration-in-a-verified-library` | 2 | no | sound as written | - | No published element is dropped, or the transition and authority rows exclude retiring one. |
| `keep-the-coordination` | 1 | yes | revised, material, revision 3 | incidental-label-b | Requirement field sound; the Classification sentence "Only an incidental choice or an authorised revision lets this branch proceed" lets an incidental label stand in for a still-published promise's owner decision (k500 F1, k501). Revision 2 also made an empty inventory authorise no drop of a published bound and moved the Transition's retirement of the old operations from the callers' having moved to the owner's decision (k553). Revision 3 added the retirement and recovery branches to the availability-only field (k572, review k571 F2). |
| `let-a-join-decide-from-local-information` | 2 | no | sound as written | - | No published element is dropped, or the transition and authority rows exclude retiring one. |
| `let-the-caller-name-the-response-content` | 2 | no | sound as written | - | No published element is dropped, or the transition and authority rows exclude retiring one. |
| `let-the-provider-refuse-work` | 2 | yes | sound as written | - | Requirement trigger keyed to publication or to a stated published promise, not to the consumer inventory. |
| `lift-a-mapping-into-the-composition` | 2 | yes | revised, material, revision 3 | incidental-label-b | Requirement field sound; the Classification sentence "Only an incidental choice or an authorised revision lets this branch proceed" lets an incidental label stand in for a still-published promise's owner decision (k500 F1, k501). Revision 3 also stated that every known consumer having moved does not retire the adapter (k553). |
| `lift-effects-before-extracting` | 1 | no | revised, material, revision 3 | facade-retirement-a | No requirement field. The wrapper (the previous published operation) is retired "once no consumer depends on it". |
| `link-to-related-data-instead-of-embedding-it` | 2 | yes | revised, material, revision 4 | interface-elements-b | "Every consumer is inside the change" exempts a published response element. Also carries the shared incidental-choice disjunction. |
| `make-each-call-finite` | 1 | yes | revised, material, revision 3 | access-and-calls | "Every caller is inside the change" exempts excluded published calls and dropped results. Also carries the shared incidental-choice disjunction. |
| `make-inputs-explicit` | 3 | no | sound as written | - | No published element is dropped, or the transition and authority rows exclude retiring one. |
| `make-ownership-exclusive` | 1 | yes | revised, material, revision 3 | access-and-calls | "Every caller is inside the change" exempts a published operation's access promise; the "already told not to use the value" disjunct is sound. Also carries the shared incidental-choice disjunction. |
| `make-updates-commute` | 1 | yes | revised, material, revision 2 | consistency-reads | As accumulate-then-coordinate-once: "every published read tolerates that lag" reads as consumer tolerance. Also carries the shared incidental-choice disjunction. |
| `map-prerequisites-by-attempt-and-revert` | 2 | no | sound as written | - | No published element is dropped, or the transition and authority rows exclude retiring one. |
| `merge-units-that-change-together` | 3 | no | revised, material, revision 5 | facade-retirement-b | No requirement field. The forwarder for a published merged unit is retired on the last consumer's confirmation. |
| `migrate-through-a-read-through-bridge` | 1 | yes | revised, material, revision 2 | compat-forms | As dual-write-backfill-and-switch. Also carries the shared incidental-choice disjunction. |
| `move-a-decision-into-its-scope-of-control` | 1 | no | sound as written | - | No published element is dropped, or the transition and authority rows exclude retiring one. |
| `move-responsibility-to-break-a-cycle` | 7 | no | revised, material, revision 8 | facade-retirement-b | No requirement field. The published old location is removed once the forwarder's owner confirms no consumer depends on it, or after consumers move. |
| `no-call-backs-while-invariants-are-broken` | 1 | yes | revised, material, revision 2 | access-and-calls | "Every consumer is inside the change" and "never stated and no consumer relies on it" exempt a published notification timing or re-entrant outcome. Also carries the shared incidental-choice disjunction. |
| `offer-a-weaker-opt-in-variant` | 2 | yes | revised, material, revision 3 | incidental-label-c | Requirement trigger keyed to publication or to a stated published promise, not to the consumer inventory. Review `publication-scoping-incidental-label-c-k573` found the recovery's withdrawal of the published weaker variant conditioned on consumers still using it and the field silent on it; revision 3 (`publication-scoping-incidental-label-c-k574`) keys it on publication. |
| `one-authoritative-log-with-derived-views` | 1 | yes | revised, material, revision 3 | incidental-label-b | Requirement field sound; the Classification sentence "Only an incidental choice or an authorised revision lets this branch proceed" lets an incidental label stand in for a still-published promise's owner decision (k500 F1, k501). Revision 2 also re-keyed the lag tests in the opening claim, the route, the precondition, the contraindication and the Transition on what each published read promised, and widened the field to a freshness the lag can exceed (k553). Revision 3 added the freshness-bound obligation row and named the promised bound in Classification (k572, review k571 F6). |
| `one-consistency-unit-per-invariant` | 1 | no | sound as written | - | No published element is dropped, or the transition and authority rows exclude retiring one. |
| `one-owner-for-cleanup` | 1 | no | revised, material, revision 3 | facade-retirement-b | No requirement field. Public acquire and release operations are retired "once no consumer depends on them". |
| `open-the-implementation` | 1 | no | sound as written | - | No published element is dropped, or the transition and authority rows exclude retiring one. |
| `orchestrate-the-flow` | 1 | no | sound as written | - | No published element is dropped, or the transition and authority rows exclude retiring one. |
| `partition-components-under-one-separation-mechanism` | 1 | no | sound as written | - | No published element is dropped, or the transition and authority rows exclude retiring one. |
| `place-a-function-at-the-end-points` | 1 | no | sound as written | - | No published element is dropped, or the transition and authority rows exclude retiring one. |
| `place-a-responsibility-with-the-data-it-uses` | 2 | yes | revised, material, revision 4 | incidental-label-b | Requirement field sound; the Classification sentence "Only an incidental choice or an authorised revision lets this branch proceed" lets an incidental label stand in for a still-published promise's owner decision (k500 F1, k501). Revision 3 also moved the Transition's retirement of the old location from the consumer inventory to the holder's owner's decision under the requirement record (k553). Revision 4 extended the field to a recovery that removes the owner's published operation or the datum's new location (k572, review k571 F3). |
| `port-faithfully-behind-a-frozen-interface` | 2 | no | sound as written | - | No published element is dropped, or the transition and authority rows exclude retiring one. |
| `prove-on-the-abstract-specification-and-refine-down` | 1 | no | sound as written | - | No published element is dropped, or the transition and authority rows exclude retiring one. |
| `publish-related-writes-with-atomic-visibility` | 16 | no | sound as written | - | No published element is dropped, or the transition and authority rows exclude retiring one. |
| `publish-shared-updates-at-phase-boundaries` | 2 | no | sound as written | - | No published element is dropped, or the transition and authority rows exclude retiring one. |
| `purposeful-ports` | 1 | no | sound as written | - | No published element is dropped, or the transition and authority rows exclude retiring one. |
| `put-distribution-in-the-interface` | 3 | yes | revised, material, revision 5 | interface-elements-b | "Published to consumers outside the change" and "every caller is inside the change" key publication to the inventory. Also carries the shared incidental-choice disjunction. |
| `put-new-work-in-the-new-form` | 1 | no | sound as written | - | No published element is dropped, or the transition and authority rows exclude retiring one. |
| `replace-inheritance-with-delegation` | 2 | yes | revised, material, revision 3 | incidental-label-b | Requirement field sound; the Classification sentence "Only an incidental choice or an authorised revision lets this branch proceed" lets an incidental label stand in for a still-published promise's owner decision (k500 F1, k501). |
| `replace-type-dispatch-with-variant-units` | 2 | yes | revised, material, revision 4 | incidental-label-b | Requirement field sound; the Classification sentence "Only an incidental choice or an authorised revision lets this branch proceed" lets an incidental label stand in for a still-published promise's owner decision (k500 F1, k501). Revision 3 also extended the requirement field and the recovery to a variant unit, operation or registry published outside the change (k553). Revision 4 keyed the recovery on publication, not on being outside the change (k572, review k571 F5). |
| `replicate-and-switch-with-a-reverse-stream` | 1 | yes | revised, material, revision 2 | compat-forms | As dual-write-backfill-and-switch. Also carries the shared incidental-choice disjunction. |
| `restate-a-requirement-in-observable-terms` | 1 | yes | sound as written | - | Requirement trigger keyed to publication or to a stated published promise, not to the consumer inventory. |
| `restrict-dependencies-to-declared-paths` | 2 | no | sound as written | - | No published element is dropped, or the transition and authority rows exclude retiring one. |
| `run-local-transactions-with-compensations` | 5 | yes | revised, material, revision 6 | incidental-label-b | Requirement field sound; the Classification sentence "Only an incidental choice or an authorised revision lets this branch proceed" lets an incidental label stand in for a still-published promise's owner decision (k500 F1, k501). Revision 6 also keyed the Transition's isolation path on publication, not on readers known to rely on it (k553). |
| `run-the-old-implementation-as-the-oracle` | 1 | no | sound as written | - | No published element is dropped, or the transition and authority rows exclude retiring one. |
| `separate-calculation-from-effects` | 3 | no | sound as written | - | No published element is dropped, or the transition and authority rows exclude retiring one. |
| `separate-exposure-from-deployment` | 1 | yes | revised, material, revision 3 | access-and-calls | "Published to consumers outside the change" and "internal" key publication to the inventory. Also carries the shared incidental-choice disjunction. |
| `separate-fault-tolerance-from-application-behaviour` | 3 | yes | sound as written | - | Requirement trigger keyed to publication or to a stated published promise, not to the consumer inventory. |
| `separate-policy-from-mechanism` | 1 | no | sound as written | - | No published element is dropped, or the transition and authority rows exclude retiring one. |
| `separate-production-from-acceptance` | 1 | no | sound as written | - | No published element is dropped, or the transition and authority rows exclude retiring one. |
| `separate-query-from-modifier` | 1 | yes | revised, material, revision 3 | interface-elements-b | "Published to consumers outside the change" and "every caller is inside the change" exempt a published answer. Also carries the shared incidental-choice disjunction. |
| `separate-reads-from-mutation-ownership` | 1 | yes | revised, material, revision 3 | incidental-label-b | Requirement field sound; the Classification sentence "Only an incidental choice or an authorised revision lets this branch proceed" lets an incidental label stand in for a still-published promise's owner decision (k500 F1, k501). Revision 2 also re-keyed the lag tests in the opening claim, the route, the precondition and the Transition on what each published read promised, and widened the field to a freshness the lag can exceed (k553). Revision 3 added the freshness-bound obligation row (k572, review k571 F6). |
| `shrink-a-unit-to-its-true-invariants` | 1 | yes | revised, material, revision 3 | consistency-reads | Forwarded by coordination-follow-up-owner-k375: "every consumer is inside the change, or none relies on the rule's timing" exempts a published demoted rule. Also carries the shared incidental-choice disjunction. |
| `single-writer` | 1 | yes | revised, material, revision 3 | incidental-label-b | Requirement field sound; the Classification sentence "Only an incidental choice or an authorised revision lets this branch proceed" lets an incidental label stand in for a still-published promise's owner decision (k500 F1, k501). Revision 2 also re-keyed the freshness tests in the opening claim, the reader precondition and the Transition on what each published read promised, and widened the field to a freshness the lag can exceed (k553). Revision 3 repaired the field's exemption, which still released a published freshness bound when no read promised the current value (k572, review k571 F1). |
| `slice-into-levels` | 1 | no | revised, material, revision 3 | facade-retirement-b | No requirement field. The facade is retired once its owner has confirmed no consumer depends on it. |
| `specify-each-procedure-by-its-footprint` | 1 | no | sound as written | - | No published element is dropped, or the transition and authority rows exclude retiring one. |
| `split-a-joint-check-along-small-tight-interfaces` | 1 | no | sound as written | - | No published element is dropped, or the transition and authority rows exclude retiring one. |
| `split-a-numeric-bound-into-shares` | 14 | yes | sound as written | - | Requirement trigger keyed to publication or to a stated published promise, not to the consumer inventory. |
| `split-an-entity-between-contexts-sharing-its-identity` | 2 | yes | revised, material, revision 4 | incidental-label-b | Requirement field sound; the Classification sentence "Only an incidental choice or an authorised revision lets this branch proceed" lets an incidental label stand in for a still-published promise's owner decision (k500 F1, k501). Revision 3 also moved the Transition's second stopping state from each consumer owner's confirmation to the published form's owner's decision, and extended the field and the recovery to a part's published form (k553). Revision 4 stopped a retained facade exempting a withdrawn part's published form and keyed the recovery on publication, not on being outside the change (k572, review k571 F4 and F5). |
| `split-an-operation-on-its-dispatch-flag` | 2 | yes | revised, material, revision 4 | incidental-label-c | Requirement field sound; the Classification sentence "Only an incidental choice or an authorised revision lets this branch proceed" lets an incidental label stand in for a still-published promise's owner decision (k500 F1, k501). Revision 3 also moved the Transition's withdrawal of the flagged operation from no consumer needing it to the owner's decision, and added the withdrawal of a published new operation on recovery to the field (k554). |
| `split-by-reason-for-change` | 1 | no | revised, material, revision 2 | facade-retirement-b | No requirement field. The facade goes once each consumer's owner has confirmed the move. |
| `split-into-generator-and-shadow-operations` | 1 | yes | revised, material, revision 3 | incidental-label-c | Requirement field sound; the Classification sentence "Only an incidental choice or an authorised revision lets this branch proceed" lets an incidental label stand in for a still-published promise's owner decision (k500 F1, k501). Revision 2 also re-keyed the route's last clause from callers' acceptance to the published promise and added the empty-inventory sentence to Affected consumers (k554). |
| `split-into-phases` | 3 | no | sound as written | - | No published element is dropped, or the transition and authority rows exclude retiring one. |
| `state-a-failure-rule-for-a-remote-call` | 4 | yes | revised, material, revision 5 | incidental-label-c | Requirement field sound; the Classification sentence "Only an incidental choice or an authorised revision lets this branch proceed" lets an incidental label stand in for a still-published promise's owner decision (k500 F1, k501). Revision 5 also made an empty or non-using inventory retract nothing, added a falsifier, and stated that withdrawing the published stated outcome on recovery needs the owner's decision (k554). |
| `state-a-partial-joins-late-branch-policy` | 2 | yes | sound as written | - | Requirement trigger keyed to publication or to a stated published promise, not to the consumer inventory. |
| `state-environment-assumptions` | 1 | no | sound as written | - | No published element is dropped, or the transition and authority rows exclude retiring one. |
| `state-feature-precedence` | 1 | yes | revised, material, revision 2 | consistency-reads | "Already unwanted" lets a published suppressed outcome drop without its owner's decision. Also carries the shared incidental-choice disjunction. |
| `state-pre-and-postconditions` | 1 | no | sound as written | - | No published element is dropped, or the transition and authority rows exclude retiring one. |
| `state-the-compatibility-promise` | 8 | yes | revised, material, revision 9 | incidental-label-c | Requirement field sound; the Classification sentence "Only an incidental choice or an authorised revision lets this branch proceed" lets an incidental label stand in for a still-published promise's owner decision (k500 F1, k501). |
| `stop-exposing-a-mutable-representation` | 1 | yes | revised, material, revision 2 | access-and-calls | "Every such writer is inside the change" exempts a published public field or returned reference. Also carries the shared incidental-choice disjunction. |
| `strengthen-a-cross-owner-invariant-into-local-ones` | 13 | yes | sound as written | - | Requirement trigger keyed to publication or to a stated published promise, not to the consumer inventory. |
| `take-concurrency-out-of-the-verified-scope` | 1 | yes | revised, material, revision 3 | incidental-label-c | Requirement field sound; the Classification sentence "Only an incidental choice or an authorised revision lets this branch proceed" lets an incidental label stand in for a still-published promise's owner decision (k500 F1, k501). Revision 2 also widened the field to any published property of the concurrent form, moved the Transition off a consumer's reliance, and added the recovery's withdrawal of a published serialisation (k554). |
| `tighten-a-synchronisation` | 2 | yes | revised, material, revision 3 | incidental-label-c | Requirement field sound; the Classification sentence "Only an incidental choice or an authorised revision lets this branch proceed" lets an incidental label stand in for a still-published promise's owner decision (k500 F1, k501). Revision 3 also aligned the recovery's sentence on weakening's stronger variant with that entry's revision 3 (k554). |
| `transactional-outbox` | 3 | yes | revised, material, revision 5 | incidental-label-c | Requirement field sound; the Classification sentence "Only an incidental choice or an authorised revision lets this branch proceed" lets an incidental label stand in for a still-published promise's owner decision (k500 F1, k501). Revision 4 also widened the field from at-most-once alone to a published order or delay the relay cannot keep and to the recovery's withdrawal of the agreement or message identity, replacing the precondition that consumers accept the relay's delay and order (k554). |
| `turn-a-race-into-a-domain-process` | 1 | yes | revised, material, revision 2 | incidental-label-c | Requirement field sound; the Classification sentence "Only an incidental choice or an authorised revision lets this branch proceed" lets an incidental label stand in for a still-published promise's owner decision (k500 F1, k501). Revision 2 also made an empty inventory authorise no drop and moved the Transition's derived promises from their consumers' moving to the record (k554). |
| `unify-variants-into-a-general-unit` | 4 | yes | revised, material, revision 6 | incidental-label-c | Requirement field sound; the Classification sentence "Only an incidental choice or an authorised revision lets this branch proceed" lets an incidental label stand in for a still-published promise's owner decision (k500 F1, k501). Revision 5 also moved the retirement of a named configuration from the consumers' having moved to the record, and added the recovery's withdrawal of what the general unit published (k554). |
| `use-a-convergent-replicated-data-type` | 3 | yes | revised, material, revision 4 | incidental-label-c | Requirement field sound; the Classification sentence "Only an incidental choice or an authorised revision lets this branch proceed" lets an incidental label stand in for a still-published promise's owner decision (k500 F1, k501). Revision 4 also moved the Transition's ordering path and agreed read off the consumers' having moved, added a published ordered update form as a fourth branch, and added the recovery's withdrawal of the type's operations, merge outcomes and offline updates (k554). |
| `verify-in-thin-layers-one-state-view-each` | 2 | no | sound as written | - | No published element is dropped, or the transition and authority rows exclude retiring one. |
| `weaken-an-over-specified-promise` | 2 | yes | revised, material, revision 4 | incidental-label-c | Requirement field sound; the Classification sentence "Only an incidental choice or an authorised revision lets this branch proceed" lets an incidental label stand in for a still-published promise's owner decision (k500 F1, k501). Revision 3 also moved the Transition's retirement of the stronger variant from no consumer relying on it to the owner's decision on a record of its own, and added the recovery's withdrawal of the weaker variant (k554). |
