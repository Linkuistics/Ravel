# model-led-references-k202

**Integrates:** model-led-references-k201

## Goal

Triage the review of the second half of `model-led-development`, and apply
the changes that meet the agreed acceptance and material-risk threshold.
The review's findings live in its commit, named by `model-led-references-k201`.

## Context

- The reviewed producer is `model-led-references-k103`, at commit `1c7e6106`.
- The artifact is `references/routing-table.md` and
  `references/instruments.md` under
  `skills/design/plugins/design/craft/model-led-development/`. Read the
  whole skill, because its two halves share one semantic record.
- The contract is `skills/design/docs/semantics/model-led-development.md`.
  The folder's `proposals.md` holds the choices reserved for the sitting.
- The review commit records source evidence and the fresh clarity reader's
  explanation, marks and limits. Read those findings there; this body does
  not turn them into acceptance obligations.

## Done when

- Each finding is independently checked and classified as an unclear
  contract, a real issue, a visible trade-off or noise.
- The necessary bounded changes are applied, and the semantic record agrees
  with the delivered skill. Substantive changes stay proposals for the owner.
- Verification appropriate to the accepted changes passes, through the
  project's existing tasks. Recorded producer checks are kept apart from
  this session's fresh evidence.
- The disposition of each finding and each material reader observation is
  recorded, without turning optional improvements into required work.

## Notes

This flat sibling is the first integration for this cleanup. It sits
immediately after the review, before `design-crafts-k104`, so intervening work
cannot move the reviewed passages. It directly serves the root brief's
required adversarial review and assessment of clarity. The first half's
existing proposals remain for the sitting; the review's broader reader marks
are evidence to triage, not a charter to reopen every earlier cleanup.

## Decisions (running log)

**The findings come from the review's commit.** The commit `86195646` of
`model-led-references-k201` holds three findings, F1 to F3, and 25 passages
that the fresh reader marked, C1 to C25. This leaf checked each finding
against `looper/docs/formalism-findings.md`, the library's source under
`looper/crates/ordinal-fs-tree/` and the snapshot `0a294100`.

**F1 is a real issue, inherited from entry 016.** The tests in
`tests/rewriting_on_disk.rs` assert equal content and an equal inode. They
observe no read and no write. A write to an open file keeps its inode. So an
unchanged inode does not show that nothing read the file or wrote it again.
It shows that the path still holds the same file, and not a copy.

The row now says what each comparison shows and what neither shows. The
record's move and its note on the inode now agree.

**F2 is a real issue.** Entry 023 names `plan.rs::refusal` as the decisive
read. That function folds the plan through the snapshot before any step runs.
`fs/apply.rs` executes only a plan that this check accepted. Three places now
point to the library's check of the plan: the routing row, the third row of
the table in `instruments.md`, and the record.

**F3 is a real issue, inherited from the snapshot.** Entry 019 says that each
reachable refusal got a witness test, and each unreachable one got none. None
of the unreachable ones turned out to be reachable. The row now names both
groups, and the negative result names the seven.

**One reader mark gets a word-level repair.** C19: in the passage on error
messages, "control" meant the contrasting variant, not a check to run. In
this skill "control" names a check that must fail, so the passage now says
"the contrasting case". The original had the same word.

**The other reader marks stay as they are.** C24 and C25 are F1 and F3. The
two existing proposals cover C1 and C2. C3 to C5, C7, C8, C10, C12 to C14,
C16 and C20 to C22 concern the first half, which `model-led-core-k200`
already integrated.

C6 and C11 are inherited wordings of untested or campaign-specific
instruments. C9 is an inherited diagnostic wording. A change would change a
diagnostic rule, which is a policy question for a later sitting. C15 and C17
are inherited, and `SKILL.md` and the routing row on the isolating run state
the stronger requirement.

C18 is the intended pointer to `checking-a-repository-wide-claim`. C23 is
noise: the row's evidence already gives the forcing reason. None of these
marks blocks the acceptance of the cleanup.

**One observation lies outside this artifact.** The test comments in
`tests/rewriting_on_disk.rs` repeat the inference of F1. The library belongs
to the looper, and Linkuistics/Ravel#9 continues its workstream. This leaf
does not change that code.

**The checks pass after the repairs.** The checker reports no hard finding on
`routing-table.md`, `instruments.md`, the record and this log. After the last
edit, the design folder's conformance held alone and in the aggregate. The
root `check` then passed with exit 0. The producer's recorded checks are
separate evidence.

No review names this leaf, and the environment holds no
`GROVE_PROVIDER_EVIDENCE`, so no `**Creator:**` line is written. Live
siblings remain, so no node closes.
