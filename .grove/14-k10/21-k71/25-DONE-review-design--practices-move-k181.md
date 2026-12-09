# practices-move-k181

**Reviews:** practices-move-k176

## Goal

Read the design of `practices-move-k176` adversarially, and report findings.
The design moves Grove's general working rules to four new general skills in
the engineering folder. A wrong split, a lost load or a broken pin changes
what binds a session. It can also fail the conformance check after
`looper-changes-k101` applies the design.

## Context

The artifact is the commit that names `practices-move-k176`. Read these files
of that commit against their parent:

- `docs/adr/skills-are-layered-by-subject.md`, with its new layer, its new
  rows of the split table and its new considered options.
- `.grove/14-k10/21-k71/_looper-review.md`, the sections "Engineering: 10 rows
  and one new row" and "Engineering text that no row pins".
- The notes that the design added to `.grove/14-k10/22-k72/_design-review.md`
  and `.grove/14-k10/25-requirements--skill-renames-k178.md`.

The contract that the design must meet:

- The goal and the done criteria of `practices-move-k176`, of the node brief
  `_looper-review.md` and of the root brief `.grove/_BRIEF.md`.
- The running log of `practices-move-k176`. It holds the owner's choice, the
  names, the owner's restatement and the evidence of the bounded check.
- The running log of `looper-decisions-k100`, question 8 and the follow-ups on
  names. Question 10 holds the approved sentence on `machine-environment`.

The current text that the design splits:

- `skills/looper/plugins/looper/skills/grove/references/execute.md`, with the
  register of `SKILL.md` and the craft-skill list of `references/grove.md`.
- The manifests `skills/looper/plugins/looper/conformance/rules.tsv` and
  `skills/engineering/plugins/engineering/conformance/rules.tsv`.
- `looper/crates/grove/tests/plugin_fallback.rs` and
  `skills/scripts/conformance.sh`.

## Done when

- The review reports findings, each against the contract above, with its
  evidence and its weight against the acceptance threshold of the
  integration.
- It cuts an integration only when a finding is worth acting on.

## Notes

The producer has these specific doubts. Test each one, and look for defects
beyond them.

1. **Reach.** Eight rows take a moved trigger at the receiving skill. Does
   each kind that reaches a rule today still reach it through the new loads?
   Weigh the four rows that load at `references/execute.md` on a repo-wide
   claim, and `check-the-rescued-clause`, whose trigger is deleting prose.
2. **The layer test.** After the split, does each general part name no Grove
   task, kind, file or command? Weigh the example of `.grove/`, the example of
   `grove-old` and `grove-llm`, and the pointer "the section above". Weigh
   the general part of visible delegated work most. It holds the control of
   the terminal, the multiplexer connection and the completion authority. Is each
   a general practice, or Grove's or Ravel's machinery?
3. **Every session's load.** The common skill loads `maintaining-a-taskfile`
   in every session. The record also says that no moved rule becomes
   always-on. Do the two statements agree? Does the judgement on the
   regression screen still hold?
4. **The citation of `machine-environment`.** Both of its entries leave the
   registry of `plugin_fallback.rs`, and one new row pins its binding
   sentence. Does the rule of
   `looper/docs/adr/a-skill-states-what-binds-without-its-dependencies.md`
   still hold for the general skill? Does `plugin-prerequisite` stay true?
5. **The seams.** Are four skills the right count and height? The measurement
   rules pointed to "the section above" of the claim rules. Can a session use
   either skill without the other?
6. **The placement evidence.** The check of SWEBOK, ISO/IEC/IEEE 12207 and
   Essence read secondary sources and one preview. Does that evidence support
   the placement as the record states it? Does the record state each limit?
7. **The set of decision records.** Is the edited record still coherent with
   `docs/adr/project-data-has-one-naming-grammar.md`,
   `docs/adr/the-product-components-are-peers.md` and
   `looper/docs/adr/corpus-rules-have-one-owner.md`? The communication parts of
   the record wait for `looper-changes-k101`.
8. **The check.** The map counts 10 moving rows and one new row. The runner
   must read the engineering folder's general skills, and the run of core
   supplies three folders. Is each count and each change to the runner
   complete? `model-led-development` repeats one pinned phrase. Is the note
   in the design folder's brief enough to keep a run green?

## Decisions (running log)

**The review uses direct source evidence.** The graph CLI refused to start
because a pre-coordination or unverified generation is active. No graph result
or coverage claim supports this review. The review reads the producer commit,
its parent, the named contracts and the relevant source instead. It runs no
test, build, lint or format command.

**F1 (P2): A deletion needs a load of the claim skill.** This is a material
reach finding. The design moves `check-the-rescued-clause` to
`checking-a-repository-wide-claim`, with the trigger "deleting prose", but
the only proposed Grove load of that skill is before a repository-wide claim.
A session deleting a false clause without making such a claim no longer
reaches the rule. The current session reaches it through the unconditional
first-work read of `references/execute.md`. The integration must preserve the
deletion occasion in the load instructions, not only in the receiving row.
The locations in producer commit `83d7a4c8` are
`docs/adr/skills-are-layered-by-subject.md:120` and
`.grove/14-k10/21-k71/_looper-review.md:144`. The rule's current predicate is
`on(deleting prose) @ grove/references/execute.md`, in core's manifest.
For example, a copy-edit session can remove a false clause without making a
claim about the whole repository. The proposed skill description also names
only repository claims, so discovery outside Grove loses the deletion case
too. Add the deletion condition to both the directed load and the description.
This is required to preserve the current obligation, by the layering record's
paragraph at line 98, rather than an optional expansion of the skill.

**F2 (P2): The measurement skill must load before the run.** This is a material
timing finding. The proposed register line and description load
`taking-a-measurement` before reporting a result. Its rules require a digest
of every subject before and after the run, finished edits and one writer.
Loading after the run cannot supply the missing earlier digest or protect the
run. Today the first-work read of `references/execute.md` supplies these rules
before work starts. The integration must make the load precede preparation
and execution of the measurement, as well as comparison or reporting.
The locations in producer commit `83d7a4c8` are
`docs/adr/skills-are-layered-by-subject.md:121` and
`.grove/14-k10/21-k71/_looper-review.md:145`, with the description at line 190.
The current rule in
`skills/looper/plugins/looper/skills/grove/references/execute.md` says
"Digest every subject before and after". A suite run followed by the first
load at reporting is a concrete counterexample. The old manifest already says
"reporting a measured result", but its trigger is in the file every session
opens at the start of work. Moving the rules out of that file removes that
early read. The necessary correction is an earlier load condition in the
register, description and row, with a manual check of that order. Static path
closure alone proves no timing property.

**F3 (P2): The ownership record still directs the opposite placement.** This is
a material contract-coherence finding. `corpus-rules-have-one-owner` states
that the layer test names only communication and project records. It then
explicitly keeps general working practice, including repository-claim rules,
inside Grove. The revised layering record puts those rules in engineering.
The application task names reconciliation of that ownership record's format
domain, but not this conflicting layer test. The integration must reconcile
the engineering part of the ownership rule and the related dependency record,
or explicitly assign that reconciliation to the application.
The new placement is at
`docs/adr/skills-are-layered-by-subject.md:14` and line 74 in producer commit
`83d7a4c8`. The contrary instructions are at
`looper/docs/adr/corpus-rules-have-one-owner.md:17`, line 28 and line 59.
`looper/docs/adr/a-skill-states-what-binds-without-its-dependencies.md:48`
also enumerates only communication and process when explaining general loads.
A later author applying the ownership record would put the moved claim rules
back in Grove. Reconcile these passages with the engineering layer, retaining
the distinction between a required general-skill load and the optional
`machine-environment` citation. This meets the minimum-coherent-set obligation;
it does not reopen the owner's folder choice or the deferred communication
edits.

## Other inspection evidence

The reviewed artifact is `83d7a4c8`, against parent `fa823e9d`. No production
or test file changes in this review. These are design-inspection conclusions,
not a claim that the future runner passes. The graph could not start, so this
review makes no exhaustive graph or coverage claim.

| Doubt | Evidence and conclusion |
|---|---|
| Reach of the other claim rows | The four repository-claim rows share the existing before-claim condition of `verify-repo-claims-with-controls`. Moving their in-file conditions does not itself lose another occasion. F1 covers the different deletion occasion. |
| General and Grove parts | Replacing the dot-directory and Grove command examples preserves their point. Supervisory control of a terminal, multiplexer and completion authority applies outside Grove; the paragraph on what `grove run` enforces stays in Grove. The split supports the layer test. |
| Taskfile load and screen | A directed load in every Grove session differs from an always-on skill applied to every Ravel session. The current first-work read already binds Grove sessions to the Taskfile rule. The draft rerun supplies the loaded skills. The design does not require an additional always-on screen run. |
| Optional machine skill | Question 10 supplies the approved conditional citation. The new engineering manifest row pins its fallback, and both old registry entries leave core. That preserves a binding task/environment rule when the optional skill is absent; the new general skill itself remains required. |
| Four skills and their dependency | The owner chose four. Claim checking and measurement answer different questions; a named reference replacing "the section above" need not direct a load. A session can measure without making a repository claim. The two load defects are F1 and F2, not evidence for reversing the count. |
| Placement evidence | The recorded bounded check distinguishes working practices from project records. It does not derive the repository's folders or four-skill count from a standard. Those are the owner's decisions. The producer log discloses the secondary sources, unread topics and unread newer ISO edition. The review found no material contrary placement evidence. |
| Other decision records | The new skill names meet `project-data-has-one-naming-grammar`, and the engineering location fits `the-product-components-are-peers`. F3 covers the contrary ownership instructions. The communication parts still await the application by the stated contract. |
| Counts and checks | Core's named rows comprise one Taskfile row, six claim rows and three measurement rows. The fallback adds one row. The design assigns the craft entry points and the engineering folder to the runner. The duplicate pinned phrase in design is outside today's craft inventory; the note assigns its removal before a run reads both folders. The application must update inventory and path checking in the AWK engine as well as the shell wrapper, and supply the general dependencies in every aggregate that reads core. Those are implementation consequences of the existing runner contract. |

The bounded external spot-check read the
[SWEBOK V4.0a guide](https://ieeecs-media.computer.org/media/education/swebok/swebok-v4.pdf),
sections 4.1.1 and 18.7.4, which discuss construction tools and measurement
validity. These support the broad engineering placement, not the exact skill
boundaries. The [ISO publisher page](https://www.iso.org/standard/63712.html)
confirms the older edition and its 2026 replacement. A search result for
[Kemell and others, PROFES 2020](https://doi.org/10.1007/978-3-030-64148-1_25)
identified the cited work, but the full-text open failed; the review does not
claim a new full-text check of Essence. It does not replace the producer's
recorded bounded evidence with an exhaustive standards survey.

**One integration is warranted.** F1 and F2 lose existing obligations at the
moment they must apply. F3 leaves contrary instructions in the agreed design
records. Each meets the material-risk or agreed-acceptance threshold, and each
has a bounded correction before `looper-changes-k101` applies the move. A flat
integration sibling, next in this node, directly serves the root's corpus
review and the node's requirement to settle each review chain. No redesign of
the owner's four-skill choice or additional review series is justified by
this inspection.
