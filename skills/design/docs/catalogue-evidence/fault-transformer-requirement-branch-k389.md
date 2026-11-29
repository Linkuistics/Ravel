# Fault-transformer published-property branch — k389

The complete revision-1 predicate permits the dropped branch. Its transfer
precondition requires a theorem for a named class; it does not require coverage
of every published property. Its obligation table explicitly allows an
uncovered property to be dropped with a record. The general preservation
sentence cannot make that specific branch disappear. Revision 2 therefore
repeats admission with a branch-scoped `requirement` field.

**Editorial clarification at k500 (k493 F5):** revision 1's Application step 6
and Check and recovery also treated an uncovered application property as a
falsifier. That is the strongest contrary reading, but conflicts with the
Result row's explicit permission to drop one with a record. The named-class
transfer precondition and that specific disposition keep the branch reachable;
the generic falsifier does not resolve the inconsistency. Revision 2 corrected
both clauses. This clarification changes no historical measurement or verdict.

| Case | Revision-2 disposition |
|---|---|
| The theorem carries every published property | Keep the properties; no requirement change |
| Another property is outside the class, with a separate mechanism and argument that still deliver it | Retained, checked in its actual composition; no requirement change |
| An uncovered published property stops being delivered | Requirement record, specific revised outcome and contract-owner authority before exposure; dropped with no preservation or checking-saving credit |
| An uncovered property was never published | Record that evidence; no published-property requirement branch |
| A published property is dropped with no known consumers, or all known consumers inside the change | Same requirement and authority duty; publication triggers it |
| Only the proof scope narrows, while delivery stays | No dropped-property branch; the retained delivery argument remains owed |
| The route's named property is not transferred, or actual deployed faults lie outside the theorem's semantics | Preservation precondition fails; the requirement field cannot waive it |
| Publication, delivery or required authority remains unknown | Do not treat the move as applicable (scope corrected editorially at k500; the schema and original admission already require it) |

The new field uses the existing requirement-record pattern: current promise,
proposed revision, classification/dropped obligation, consumers, authorising
contract owner and alternatives retaining delivery. The old path remains
until authority and transition qualification exist; a record alone grants
neither authority nor restoration of a lost guarantee. The guide, schema and
entry own the contract; this table records this leaf's classification.

CC-41 and register §4.6 supply prompts to inspect liveness, Byzantine
tolerance and automatic failover; §4.2 supplies the general requirement-field
instruction, not those Verdi prompts (locator corrected at k500, k493 F6).
Their framework limitations prove no
particular application's published promise or loss. No new quotation or
fresh primary read is claimed. In particular, a requirement revision cannot
make unchecked Byzantine faults match a crash-only deployment model.

The full-entry admission retains the sole `joint-verification`/yes route at
question revision 1, its named-property transfer, typed regroup, no-change,
near miss and distinct reuse contrast. The revision qualifies all restatements
of covered versus separately delivered versus dropped properties. It is
active, self-admitted and untested. The README keeps the historical admission,
current admission/index, CC-41 disposition and old/new locator mapping. An
independent `review-impl` is cut separately; no in-session reviewer is used.

## Verification and limits

`task catalogue:generate` produced 2113 views. `task catalogue:check` passed
at input digest `5854a8cfddf280ca`. `task catalogue:unlinked` reported 124
entries and 318 unlinked rows. Removing one relation link in a copy produced
319 rows, with exactly the expected added row. Removing `requirement` from
the copied header while retaining its marker was rejected. CC-41 occurs once
in the disposition table; deletion/duplication controls produced zero/two.
The reader helper found the remote-call entry's compatible comparison, with
its positive and changed-id controls. The quotation helper's one unmatched
string was an HTML anchor attribute, not a source quotation. No quotation or
source attribution was added or strengthened.

The initial unlinked control assertion omitted literal backticks in the
reported relation type. The copy's count was correct; the final control used
the exact report cell and a fresh copy and passed. This was an assertion
repair, not a repository change or a measurement made under a running edit.

The final `task check` ran `bash scripts/check.sh` to completion: all 12
principal checks passed, including locked workspace tests and all six final
walkthrough books. Two earlier attempts remain in the archive. The first
failed `leader_exit_stops_a_group_helper_before_runner_returns` on macOS's
EPERM while querying whether a child group had stopped. The targeted Cargo
test, the exact failed binary, and that test inside the final full run passed
without a source change. The second attempt stalled before a Grove unit-test
executable reported tests; a sample recorded only `_dyld_start`. That owned
test process was stopped with SIGKILL, so this attempt is failed/aborted, not
passing. The same executable subsequently listed its tests, code-signature
verification passed, and it completed in the final full run. No source or
binary repair is claimed, and the observations establish no general diagnosis
or resolution of intermittent process behaviour.

All 4642 jj-tracked repository file subjects, including manifests, scripts,
fixtures, documentation, authored entries and generated views, had identical
path lists and SHA-256 values before/after the combined verification window,
compared item by item. The window ends before this reporting, archive creation,
brief promotion, review creation and retirement. Dynamic copied mutation
stimuli, outputs, build/VCS metadata and external tool/dependency/OS state are
outside that fixed set; this is not a complete execution-environment snapshot.

The [validation archive](https://github.com/Linkuistics/grove/blob/a0e7825e50e7a72ddf380e215f5cacc7a0b2a6b1/docs/catalogue-evidence/fault-transformer-requirement-branch-k389-validation.tar.gz)
retains selected pre-reporting inputs, the entry diff, mutation recipe and
outputs, all three principal-check attempts, targeted repeats, startup sample
and repository subject/hash maps. It is scoped evidence, not a portable runner
or a complete source snapshot. None of these checks establishes application
preservation, proof-cost savings or selection efficacy. Independent semantic
review remains the separately cut `review-impl` step.
