# Leaf-level algorithm and contract placement

`coordination-leaf-complexity-k385` disposes of CC-46 from
`docs/research/catalogue-coordination-a.md` §3.7. The maintenance observation
merges editorially into `state-pre-and-postconditions`, revision 1. Its original
`seed-protocol-contracts-k138` admission/admitter remain current, active,
self-admitted and untested. The proposed restructuring and assurance restriction
are recorded, not adopted. No new entry, alias, tag, relation or contraindication
is introduced.

## Source and proposal accounting

The register's sole source is DOR15: Frank Dordowsky's 2015 F-IDE paper,
[An experimental study using ACSL and Frama-C](https://arxiv.org/pdf/1508.03894).
The register reports full access and summarise-only reuse under arXiv's
non-exclusive distribution licence. The added quotation is a short substring
of CC-46's checked Before quotation, not survey prose attributed to the author.

This session re-read the official PDF's §5 (printed pp.32–33), §6.4 (p.36)
and concluding study limits (§8–9, pp.39–40). It confirmed the repeated
caller/callee specification, proposed leaf placement and upper-level review,
ghost-state exposure and unresolved proof obligations. This is a correlated
source check, not an independent evaluation. The rest of the paper, current
ACSL/Frama-C behaviour and certification rules are not assessed. The register
and its earlier surveys are left unchanged; §8.1's ACSL/Frama-C correction is
retained rather than reviving the earlier SPARK attribution.

| Candidate field | Disposition and limits |
|---|---|
| Before; maintenance cost | The reported caller/callee repetition is consistent with the entry's existing Costs statement that maintaining contracts costs effort. One small case supports no magnitude, general frequency or measured saving |
| Mechanics; Contributes to | Concentrating algorithms and formal specifications in leaves while reviewing simple upper functions changes code placement and assurance coverage. It is not the existing enabling move that states a usable operation contract. It remains an unexecuted proposal, outside admission; no universal rule to remove upper-level contracts follows |
| Proposed contraindication | Not adopted. The entry's whole route asks for an absent sequential contract, establishes actual behaviour and preserves accepted inputs/promised results. It does not demand formal proof of every operation: Application/Result permit assertions, review or tests. Maintenance effort alone does not falsify that predicate; a new refusal/alternative would change it |
| Obligations | The register proposes moving formal proof to leaves and upper conformance to review, and removing repeated specifications. These are proposed dispositions, not observed removals. Call-precondition discharge, result correctness, state/effect interaction, progress and resources still need coverage; a simple call sequence discharges none by its shape alone. Any future change to a published assurance promise needs prior owner authority, irrespective of consumer inventory |
| Costs and limits; ghost state | Source-reported internal-state exposure and unfinished proof are recorded, not converted into a universal precondition, source efficacy claim or prohibition on abstract contracts. A ghost representation alone does not prove the information-hiding entry's complete duplicated-decision predicate |
| Alternatives | Flattening the call hierarchy and sharing specification predicates are reported options, not interchangeable admitted deliveries of the contract-stating move. Changing specification text alone is an instrument; it does not establish software ownership or remove composition duties |
| Kinds | The proposed `joint-verification` and `shared-decision` tags are not added to the entry's existing `caller-obligation` route. Contract repetition alone establishes neither interference between state owners nor a duplicated changeable implementation decision with abstract client operations |
| Empty; Evidence | The register's R grade describes one small industrial case. Leaf-only restructuring is a proposal, not a tested remedy; inability to finish the original proofs is not evidence of its effectiveness. No known use of this exact entry, application or proof-cost benefit is added |

Register §5.3 maps DOR15's three items only to CC-46, with no instrument or
screened item. §4's destination/restriction/cost/drop tables have no CC-46 row;
their absence supplies no assurance-preservation conclusion. The candidate's
own proposed proof-to-review change is accounted above. §8.1 treats CC-46 as
thin and supplies the source correction. No additional source is credited.

## Whole-predicate comparisons

`task catalogue:search` searched every route's Choose-when and every signal for
contract, specification, algorithm, call sequence, call hierarchy, leaf,
precondition and postcondition. Extraction and empty-term controls passed.
The resulting broad matches are maintained-source discovery, not an application
shortlist or proof that no possible future route exists. The relevant neighbours
were read against their complete Choose-when clauses and conditions:

| Entry | Required discriminator and CC-46's scope |
|---|---|
| `state-pre-and-postconditions` | Requires an absent usable sequential contract, actual behaviour established and no narrowing of relied-on inputs/results. CC-46's difficulty begins with existing formal specifications; its restructure does not by itself establish the missing-contract predicate. The maintenance observation alone is consistent evidence, not identity of moves |
| `split-a-joint-check-along-small-tight-interfaces` | Requires costly joint interleavings, small visible interactions and tight safety assumptions with actual neighbour discharge and total costs. CC-46 establishes none of that from specification repetition. Its simple-call proposal is no assume-guarantee split |
| `verify-in-thin-layers-one-state-view-each` | Requires shared state/invariant disturbance across modules, below-only layered use, one abstract state/specification per layer and affordable upkeep. Leaving upper layers without formal specifications is not that mechanism; a call hierarchy alone supplies none of its other clauses |
| `keep-state-and-iteration-in-a-verified-library` | Requires mutable-state shape/aliases/iteration dominating a logic check, confinement behind proved data-structure contracts and stateless, bounded logic in an adequate vocabulary. Moving arbitrary algorithms into leaves neither confines that state nor supplies that library. Some later design could qualify independently |
| `hide-a-changeable-decision` | Requires a named decision encoded in several units, relevant anticipated/observed change, client operations independent of that decision and one invariant-guarding owner. Repeating a required semantic contract does not necessarily duplicate a hidden implementation decision. Ghost-state exposure may motivate another enquiry, but supplies no complete merge predicate |
| `orchestrate-the-flow` | Requires a required multi-step flow with unowned mutable progress and unstated order/branch/failure handling spread across event handlers, plus a qualified coordinator. A simple sequential caller and leaf algorithms are not that before-state; no flow/progress owner is inferred |
| `inline-a-function-into-its-only-caller` | Requires exactly one call site and no dependence on the function's separate contract/test/decision, with behaviour and readable sequence preserved. CC-46 supplies no single-caller inventory and explicitly proposes contracted leaves. Flattening is not an automatic qualification for inlining |
| `slice-into-levels`; `give-peers-a-higher-level-owner` | Respectively require a mutual-use cycle with a usable lower slice and valid uses edges, or a cycle entirely through peer-instance ownership/link consistency with no remaining peer use and a qualified new owner. Depth or caller/callee specification repetition establishes neither cycle |

These are bounded comparisons, not blanket exclusions: an actual design may
also satisfy a neighbour's full predicate. A new placement move would need its
own selection/contract, observable preservation, assurance coverage, transition,
regroup and cost checks. The source offers no completed design of that move;
this slice retains its proposal and its missing admission fields instead of
inventing them to meet a breadth quota. Reopen on a concrete qualifying design
and complete move contract, without claiming the source already validates it.

## Editorial scope and validation

Only Evidence, Mining provenance and Revision record change in the entry.
Header/status, Selection, Application, Result, Check and recovery, Relations,
admission/admitter, Agent premise and Examples remain byte-for-byte identical
to the parent artifact. The locator mapping and CC-46 disposition live in the
README. The source read does not move any older Hoare/Meyer/Schwentner support
to a new primary or alter its limits.

One aimed fresh-context reader checked the source passages, the complete
neighbouring predicates and the entry diff against the mining/revision rules.
It returned no material findings. This supplies no independent admission.
Nothing introduces a new pattern or materially changes an admitted contract,
so the proportion rule cuts no tree-level review.

`task catalogue:generate` generated 2082 views, and `task catalogue:check`
checked them, at input digest `4e6e0cd31defda72`. `task catalogue:unlinked`
reports 312 rows over 122 entries (122 baseline, 190 others), unchanged because
no relation changed. Removing one link from a copied entry gives 313, with only
the deliberately unlinked row added. There are no new real rows to classify.

`task catalogue:quotes` maps the one added quotation to CC-46. Its fixture
reproduces that mapping; changing the final word produces UNMATCHED. Attribution
was read against DOR15 §6.4, rather than inferred from substring matching.
`task catalogue:readers` finds the entry's authored readers with its id and
mutated-id controls. The explicit design-section comparison found no changed
header/status, Selection, Application, Result, Check/recovery, Relations,
admission, Agent premise or Examples.

The disposition instrument enumerates 95 units, with CC-46 named once and
52 later-leaf gaps. Its exit 1 is expected for that unfinished node, not a
completion claim about it. The 42 extra table rows are unchanged historical
accounting, not units. Deleted/duplicated copies make only CC-46 zero/two;
all per-unit records reproduce. The §5.3 warning is its accounting table's
known non-unit shape, read manually above. The §4 scan finds the known CC-41
positive control and catches a planted CC-46; the absence claim is bounded
to that register section.

`bash scripts/check.sh` passed all 12 principal checks, including locked
workspace tests and six final book validations with zero failing books. All
4601 tracked file subjects and 128 static scratch inputs matched SHA-256
item by item, and the tracked path list matched. The window starts after the
last entry edit/generation and ends before this reporting, archive creation,
brief promotion and retirement. It includes repository sources, scripts,
manifests, fixtures and generated views. Logs, VCS/build metadata, fetched
dependencies, environment and dynamic test fixtures are outside the frozen
subject set; this is not a hermetic build.

The [validation archive](https://github.com/Linkuistics/grove/blob/a0e7825e50e7a72ddf380e215f5cacc7a0b2a6b1/docs/catalogue-evidence/coordination-leaf-complexity-k385-validation.tar.gz)
retains outputs, static controls, measured entry/accounting, per-item digests
and scoped command provenance. It supplies no portable runner, full repository
snapshot, primary PDF or independent source retrieval. Generated views and
unlinked relations check navigation and structure, not source efficacy, proof
completion or actual software preservation. The node remains open for its live
siblings and undisposed units; no parent-chain close is claimed.
