# provider-evidence-removal-k195

**Reviews:** provider-evidence-removal-k177

## Goal

Try to break the removal of Grove's provider evidence. Report findings, and do
not fix them.

## Context

- **The artifact.** The commit of `provider-evidence-removal-k177`. Find it by
  that handle in the commit messages, and read its whole diff against the
  current tree.
- **The contract.** The owner's decision is question 13 in the running log of
  `looper-decisions-k100`. These are the owner's words:

  <!-- tc: off because the owner's words are quoted verbatim -->
  > The rule and mechanism requiring a different model should be removed - it
  > is up to the user to configure ravel to ensure that the model is
  > different.
  <!-- tc: on -->

  The `Done when` list of the
  producer's task file states the acceptance. The `Notes` of that file state
  what must not change: historical records keep their text, and the installed
  Grove v22.15.0 keeps the mechanism.
- **The scope.** The change touches the skills `grove` and `configure-grove`,
  with the conformance manifest and its list of removed paraphrases. It
  touches Grove's policy assets under `looper/assets/ravel-policy/`. In the
  looper it touches the tests, the scripts, the formula template and the
  Taskfile. It also touches the decision records, the glossary, the specs,
  the guides, the design views and the walkthroughs. Last, it touches the
  records of intended semantics and the body of `release-k14`.

## The specific doubt

- **Behaviour that leaned on the removed text.** The Creator line was one of
  two reasons for the rule to cut a review before retiring. Check that the
  rule that stays still makes sense alone. Check also that each step of
  `references/retire.md`, `references/commit.md` and `references/decompose.md`
  keeps the reasons and the order that it needs.
- **The reach of the owner's words.** The owner removed a rule that required a
  different model. Judge whether `configure-grove` now says too much or too
  little about provider separation. Judge also whether a user still learns how
  to get a different model for a review.
- **Missed surfaces.** Find each skill, asset, script, test or current
  document that still names a receipt or a Creator line. Report each one that
  tells a session to record the line, or that needs it. Enumerate the
  candidates, and do not rely on one pattern. Tell current text apart from
  historical records.
- **The untested lane.** The Ravel 1.x policies in the release scripts, the
  smoke scripts and the formula test now select through `ravel/examples/static`.
  No Ravel 1.1 build ran them. Read them against that SDK's contract.
- **The environment variables.** `GROVE_PROVIDER_EVIDENCE` left the scrub
  lists, and `HARNESS_DISPATCH_RUN_ID` stayed. Check that each remaining
  mention serves a check that still exists.
- **The decision records.** One record is removed and another states the new
  decision. Check that the set is minimal, and that no citation dangles.

## Done when

- The findings are recorded with their evidence, each against a file and a
  line of the reviewed commit.

## Notes

- Read for the three axes of the corpus review too. They are clear for a
  person, effective for the model and good for the skill's purpose.

## Decisions (running log)

- The review found a live installation instruction that offers a deleted
  policy example. This meets the material-risk threshold: following the
  instruction can produce a configuration that refuses to load. The paired
  integration will triage the finding and own any repair and verification.
- Created `provider-evidence-removal-k196` immediately before
  `screen-rerun-k190`. It is a sibling under the existing looper-review node:
  the handoff directly serves the root's requirement that documentation and
  packaging match the delivered contract, and it needs no new subgoal or
  context boundary. The node remains live with integration and the screen
  rerun still to do.

## Review findings

Reviewed commit: `98749391`, whose message names
`provider-evidence-removal-k177`. The current tree had that commit as its
parent, with an empty working change when the review began. Coordinates below
refer to that commit. This review changed no production or test files.

### P2 — The configuration skill still offers a deleted review example

**Evidence:**
`skills/looper/plugins/looper/skills/configure-grove/references/policy.md:89–92`
still presents `examples/grove-review.rhai` alongside the static example as
a readable asset to copy or import. This commit deletes
`looper/assets/ravel-policy/examples/grove-review.rhai` in full
(old lines 1–82), including the example's import instructions. Its packaging
changes also remove that asset from the release manifest and the formula's
required files.

**Failing condition:** A person or configuration agent following the live
installation guidance can choose the deleted example and write an import of
it. The resulting configuration cannot load from the new shipped asset tree,
so the next launch refuses. This contradicts the removal's current policy
guidance and its migration remedy. The reference is plain prose, so checking
Markdown link targets does not establish that this path exists.

The integration should reconcile this installation passage with the remaining
assets. The reference to the removed example is the actionable finding; the
surrounding explanation of static imports still serves the retained example.

## Other inspected concerns

These observations explain the disposition of the doubts in this review's
contract. They do not assert that executable acceptance passed.

- **Retirement order.** In
  `skills/looper/plugins/looper/skills/grove/references/retire.md:37–42`,
  cutting a review before retirement still prevents reopening a closed node.
  The procedure distinguishes the filename-only command from the whole close
  procedure at lines 26–35. The four close steps at lines 135–153 retain the
  check, gap handling, promotion and commit report. The removed evidence step
  is not needed to explain that order. The corresponding commit and
  decomposition passages agree.
- **Optional provider separation.** The conditional instruction at
  `skills/looper/plugins/looper/skills/configure-grove/SKILL.md:112–116`
  applies when the user wants a different provider. It does not forbid a
  different model from the same provider. The method at
  `references/model-selection.md:68–78,90–93` keeps that condition and the
  distinction between a planned pairing and a past producer. The current
  decision record explicitly accepts the absence of a historical comparison.
- **Ravel 1.x source contract.** Read the installed 1.1.0
  `libexec/ravel/examples/static.ts` and `libexec/ravel/sdk/index.ts`.
  `selectRoute` accepts a route table and a request; each route returns the
  command fields without status or reason, which the helper supplies. The
  replacements in `looper/scripts/grove-installed-smoke.sh:72–76`,
  `grove-installed-upgrade.sh:85–90`, `promotion-rehearsal.sh:429–434` and
  `templates/grove.rb.tmpl:218–223` follow that interface and retain schema 2.
  This is a source comparison, not an executed 1.1 trial.
- **Environment controls.** The remaining `HARNESS_DISPATCH_RUN_ID` entries
  in `looper/crates/grove-loop/src/ravel_job.rs:45`,
  `looper/testing/support.rs:406`, `looper/.cargo/config.toml:33` and the
  owner-switch scripts are removals of inherited legacy controls. Their
  isolation checks remain in the loop-driver, standalone, environment and
  installed-result tests. They no longer supply a Creator line.
- **Decision set and migration.**
  `looper/docs/adr/harness-selection-is-owned-by-policy.md:80–96` holds the
  current decision and its cost. Its considered option at lines 175–186
  records why evidence was removed. Keeping that in the existing policy
  record does not require a second current decision record. The release
  task at `.grove/21-impl--release-k14.md:41–54` identifies the removed
  imports, the static-route replacement, inert historical lines and the
  installed-v22 boundary.

### Candidate references and their disposition

The source search considered identifiers and path names from the deleted
assets, the body markers and both environment variables. It also searched the
broader words Creator, receipt and provenance, so those unrelated uses were
visible rather than assumed to belong to this mechanism.

| Candidate surface | Disposition |
| --- | --- |
| The live `configure-grove` installation passage | The actionable finding above |
| Retired glossary entry, `looper/CONTEXT.md:1101–1111` | Explicitly says the mechanism is retired and forbids treating old lines as routing data |
| The policy decision's considered option | Records a rejected mechanism, not a live instruction |
| Conformance removed-paraphrases list and its mutation fixture | Intentionally detect the return of the retired wording |
| `composition_guidance.rs` and related guidance tests | Reject Creator fields and evidence instructions in current methodology |
| Intended-semantics records and the old invalid-evidence proposal | Cleanup history; `skills/looper/docs/semantics/grove.md:615–618` explicitly records that the proposal lapsed |
| Released changelog entries, finished task files, prior audit inventories and design/evaluation records | Historical observations; not grounds for rewriting the original record |
| Owner-cutover and release-readiness receipts | Record installation or promotion state, not a producer's model provider |
| Launcher worker-creator terminology | Names the code that creates a worker, not a review producer |
| Research proposals about selection and creator provenance | Retained research history under the document's adopted-boundary qualification |

The installed Grove 22.15.0 sources were not edited. The review did not use
the sealed trial material excluded by the root brief.

## Clarity read and scope

Clarity for a person, the first axis of this review, was judged by a model
that reads for a person. It is a stand-in's verdict, not a person's.

Two fresh readers received the prescribed clarity instructions and one cleaned
skill each. They read all files of `grove` and `configure-grove`, respectively,
without their originals, semantics records or this review's conclusion.

The reader of the common skill explained task selection, bootstrap, task
growth, review placement, retirement and the commit boundary without requiring
provider evidence. That agrees with the revised semantics record. Its marked
passages concern existing vocabulary, bootstrap lookup, absolute constraints,
the scope of tree-purpose escalation, integration placement, durable-record
exceptions and filename/template details. Those passages predate this removal;
they do not identify a new acceptance failure caused by it.

The configuration reader explained user-directed provider separation and the
preservation and verification of policy edits, consistent with the revised
semantics record. Its path-reading concern exposed the deleted example above.
Other marks concern the existing explanation of arrangements, asset roots,
the verification task's cwd, the word "origins", the two prompt fields,
legacy sessions, deciding-agent selection and learned-selector statistics.
They predate this commit. In particular, the unchanged discussion of a
deciding agent conflicts with the unchanged Rhai restriction on launching
processes; this review does not turn that earlier issue into work required
for removing provider evidence. `configure-grove-rewrite-k180` already owns
the later rewrite of that skill.

For the second and third axes, the removal follows the owner's decision to
leave model choice to configuration. The live deleted-path instruction is a
practical defect for both a person and an agent. General clarity improvements
are not additional integration obligations for this removal.

## Verification limits

- Inspection only: no tests, builds, lint, formatting or example launches ran.
  The producer's commit contains no retained check output establishing its
  root-check acceptance. This review makes no claim that those checks passed.
- The graph CLI could not start. `list_projects` reported a
  "pre-coordination or unverified CBM generation" already active. Project,
  generation and index coverage could not be established, so this review used
  direct source and diff inspection and literal searches. It makes no claim
  of graph completeness.
- The 1.1 configuration replacements were compared with the installed SDK
  source, but were not executed. Repair and post-repair checks belong to the
  integration session.
