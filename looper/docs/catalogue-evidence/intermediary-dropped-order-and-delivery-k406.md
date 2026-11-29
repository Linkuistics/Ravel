# Intermediary published-order and delivery branches — k406

Revision 1 needs a material repair. Stating the intermediary's new ordering,
delivery and failure contract does not establish that it matches the baseline.
The preservation condition checks observable effects for every caller, but
does not explicitly check a published relation among different senders. Its
completion-only requirement field also exempts synchronous forms regardless
of their other changes. A silently lost signal cannot satisfy preservation
where the baseline owes delivery or reporting its failure; revision 1 denies
that unqualified loss, but provides no requirement record for an authorised
revision of that outcome. Revision 2 makes the exception and accounting
explicit for each actual published drop.

| Case | Revision-2 disposition |
|---|---|
| All baseline published outcomes retained by qualified mechanisms | Preserve them, with per-caller and joint checks; no requirement revision |
| Completion/visibility on return becomes later completion | Record the exact changed promise and qualified later outcome, with prior contract-owner decision |
| A synchronous medium drops a published order across senders | Same branch-scoped requirement duty; keeping synchronous completion supplies no exemption |
| A transient form loses a message when no receiver waits, replacing promised delivery or failure reporting | Same duty; a silent loss is not an owed failure report |
| A different published outcome is dropped | Same duty: the named cases are explicitly non-exhaustive |
| Every known consumer is inside the change, or none is known | Publication still triggers the record and owner decision |
| A changed property was never published, with evidence | Record that finding; no published-promise drop is established. The preservation condition for other owed outcomes remains |
| Promise, scope, retained mechanism or authority is unknown | Return discovery; do not treat the branch as applicable |
| A persistent buffer or synchronous form retains a promise | Qualify that actual mechanism against the complete promise; the form's name proves nothing |
| Direct and intermediary paths coexist | Qualify individual and joint outcomes at each stage, with authority before any published drop |
| Reversal after a message was lost or an order observed | Qualify future restoration and pending work; switching paths cannot undo exposed effects. Retain a supported stopping state and escalate repair if necessary |

CC-26 and CC-64's Obligations lines prompt inspection of cross-sender order
and transient delivery. Their absence from register §4.6 does not settle
the guide's Conditional fields test. Announcers' ignorance of an order is
not proof that any particular baseline published one. Likewise the workflow
trigger models establish neither an application's delivery/failure guarantee
nor authority to change it. The source grades, access and non-adopted proposals
remain qualified. No quotation, primary-source read or application is added.

The full admission retains the sole implicit-composition/yes route at question
revision 2, its state/identity/timing predicate, pure tax-rate near miss and
distinct chess-engine quality contrast. Regroup, orchestration, outbox, inverse
and no-change conditions remain distinct. The invented print-shop illustration
now checks publication and retention beyond completion alone. Current and
historical admissions, CC-26/CC-64 dispositions and old/new locator mapping
are in the README. Active, self-admitted and untested is editorial standing,
not independent support or preservation/efficacy evidence. A separate mandated
review-impl follows; no in-session reviewer is used.

## Verification and limits

`task catalogue:generate` produced 2113 views; `task catalogue:check` and
`task catalogue:unlinked` passed. Unlinked enumeration reported 124 entries
and 318 rows. Removing the intermediary's regroup link in a copy produced
319, with exactly that added row and none lost. Removing `requirement` from
the copied header while retaining its marker was rejected. CC-26 and CC-64
each have one disposition row; deletion/duplication controls gave zero/two.
The final reader helper inspected 156 files beside the entry for four patterns,
with 83 reported hits and passing built-in positive/changed-id checks. Direct
references concern interaction state, timing or independently qualified targets;
the observed references do not supply an exemption from the revised field.
This phrase search is not exhaustive dependency analysis. Double-quoted strings
retain identical per-string counts against the parent entry; none was added.

The first `bash scripts/check.sh` passed 11 of 12 principal groups and all six
books, but failed keyed-launch's
`leader_exit_stops_a_group_helper_before_runner_returns`. The supervisor's
post-reap group-existence probe returned macOS EPERM and refused publication.
The exact targeted test passed in isolation with no source edit or rebuild.
The second full principal run passed all 12 groups, including that test, the
locked workspace tests and all six final books. Both full logs and the targeted
retry are retained. These observations establish no general cause, repair or
process-reliability guarantee; the failed attempt is not counted as passing.

Each full run has its own matching before/after SHA-256 map, compared item by
item over 4645 tracked repository files and three declared static scratch
subjects (the manifest, snapshot script and control script). Tracked path lists
also matched. These cover source, fixtures, manifests, reusable scripts, authored
documents and generated views. The task log's first-failure entry was written
between those windows and appears in the second run's inputs. The windows end
before this reporting, archive creation, brief promotion and tree bookkeeping.
Deliberately mutated copies are retained as stimuli with their recipe/outputs;
build/VCS metadata, runtime outputs and external dependency/OS state are outside
the static maps. This is not a complete execution-environment snapshot.

The [validation archive](https://github.com/Linkuistics/grove/blob/a0e7825e50e7a72ddf380e215f5cacc7a0b2a6b1/docs/catalogue-evidence/intermediary-dropped-order-and-delivery-k406-validation.tar.gz)
retains selected pre-reporting inputs, the parent entry and diffs, mutation
recipe/stimuli/results, reader output, both full attempts, targeted retry and
subject/hash maps. It is scoped evidence, not a portable runner or whole-source
snapshot. No application preservation, proof savings or selection efficacy
follows from these structural checks. Independent semantic review is the
separate mandated `review-impl`.

## Subsequent review disposition

K494's review and [k501's integration](intermediary-dropped-order-and-delivery-k501.md)
reject this record's reader-sweep inference that observed references supplied
no narrower scope: the remote-call entry retained completion-only wording.
That entry is materially repaired and readmitted at revision 4; the intermediary
is repaired/readmitted at revision 3. The phrase-search observations and k406's
revision-2 measurements remain historical and unchanged, not current admission
or an exhaustive dependency analysis.
