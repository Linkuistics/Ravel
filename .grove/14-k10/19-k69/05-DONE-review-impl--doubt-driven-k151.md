# doubt-driven-k151

**Reviews:** doubt-driven-k90

## Goal

Challenge the cleanup of `doubt-driven-development`. The skill makes an agent
give each non-trivial decision to a fresh-context reviewer that tries to
disprove it, and it bounds that loop. Inside a Grove leaf it yields to
Grove's review routing. The regression screen runs this skill. A lost rule
here changes how later sessions test their own decisions, and how they route
a review inside Grove.

## Context

- **The original text.** The snapshot commit `9d1911bf`, under
  `packs/engineering/plugins/engineering/craft/doubt-driven-development/`.
  Compare `SKILL.md`, `references/harness-spawns.md` and
  `references/measured-workstream.md`. `looper-skills-k58` changed the
  section "Composition with Grove" after the snapshot, in commit `f8ca3a1d`.
  Its running log, `.grove/13-k55/04-DONE-impl--looper-skills-k58.md`, gives
  the reason.
- **The cleaned-up text.** The same files under
  `skills/engineering/plugins/engineering/craft/doubt-driven-development/`.
  Three commits of `doubt-driven-k90` convert one file each, and the leaf's
  last commit holds the other edits. Compare each conversion commit with the
  text before it too.
- **The contract.** The record of intended semantics,
  `skills/engineering/docs/semantics/doubt-driven-development.md`.
- **The proposals.** `skills/engineering/docs/semantics/proposals.md`, the
  section "doubt-driven-development".
- **The doubt check.** `skills/engineering/scripts/doubt-composition.sh` and
  its controls in `doubt-composition.test.sh`. The check pins phrases of
  `SKILL.md` and reads the matching phrases of Grove's core.
- **Grove's core that the skill cites.** The `grove` skill in
  `skills/looper/plugins/looper/skills/grove/`: `SKILL.md`,
  `references/execute.md`, `references/decompose.md`, `references/retire.md`
  and `references/integrate-review.md`.
- **The provenance.** `skills/engineering/plugins/engineering/PROVENANCE.md`,
  the licence file in the skill's `LICENSES/`, and the pack's `README.md`.
- **The regression screen.** `skills/scripts/regression-screen/`, whose two
  tasks run `doubt-driven-development`.
- **The method.** The running log of `doubt-driven-k90`, and the cleanup
  protocol in `_corpus-review.md`. Question 9 of `review-method-k29` defines
  a substantive change. Lesson L132 of
  `launcher/docs/documentation-lessons.md` holds the owner's rule on explicit
  words.
- **The shared instructions of the clarity reviewer.**
  `skills/writing/docs/clarity-reviewer.md`.

## Done when

- The review reports its findings, and it changes no file.
- The report judges the three axes: clear for a person, effective for the
  model and good for the purpose of the skill.
- Each finding names its file and passage, and the axis that it concerns.
- The report labels axis 1 as judged by a model that reads for a person, by
  lesson L41.

## Notes

The review answers these doubts.

1. **A changed rule in the conversion.** Many sentences were split, and some
   lists were rebuilt. Look for a rule whose scope, force or condition moved.
   Look hardest at these passages:
   - the description in the front matter and "When NOT to use",
   - the reasons to decline a reviewer and the four cross-model properties,
   - the stop conditions and the classification of findings,
   - the red flag on validation.
2. **The renamed concepts.** The cleanup replaced "charter", "reconciler",
   "different instrument", "Diverse-lens", "Doubt theater" and other words.
   Check that each new word names the same thing everywhere, and that no rule
   now reads in two ways. Check that "task statement" and the CONTRACT that
   the reviewer receives stay apart.
3. **The new opening.** `SKILL.md` now opens with a summary of the loop.
   Check it against the stop conditions and the rules of the body.
4. **The explanation of Grove.** "Composition with Grove" now explains Grove,
   a leaf, a mandate and a `review-*` leaf. Check each statement against
   Grove's core.
5. **The handoff passage.** Check that the order of retirement and commit,
   the predicate of ownership and the routing still match Grove's core.
6. **The measurement file.** It now explains the allowance of one in-session
   reviewer that Grove once gave a producer. Check that statement, and check
   every figure against the original.
7. **The file of spawn commands.** Check the new statements of a harness,
   Codex and pi, and the change from the name "Task".
8. **The record.** Look for a rule that the record misstates, omits or adds.
   The record states the aligned rule of `looper-skills-k58` for Grove, not
   the snapshot's. Judge whether it states both correctly.
9. **The source keys.** The cleanup replaced `gstack-G2`, `superpowers-G4`
   and `wshobson-G2` with project names. Judge the claim that remains, and
   the record's open point on it.
10. **The proposals.** Judge each one, its evidence and its recommendation.
    Look for a change in the cleaned-up text that should be a proposal and is
    not.
11. **Provenance and licence.** Check the note that says "adapted", the
    section of `PROVENANCE.md` and the licence file.

## Decisions (running log)

**The review remains inspection-only.** On 6 December 2026 this session read
the three conversion commits, the cleanup commit and their predecessors. It
compared the skill with snapshot `9d1911bf`, and treated the owner-approved
Grove alignment of `looper-skills-k58` as part of the contract. It ran no test,
build, lint, format or writing-checker command. The report below is the review
artifact; no skill, source, test, semantics record or proposal was changed.

**The clarity read is separate from the source comparison.** A fresh subagent
received the cleaned-up skill and the shared clarity instructions, without
the original, the semantics record, the proposals or the producer's findings.
It explained the skill and marked eighteen passages. The review checked those
observations against the contract. The table below preserves their outcomes,
including the observations that do not warrant another completion obligation.

**The report separates regressions from inherited conflicts.** The new opening
and the new restrictive heading need reconciliation with the detailed rules.
Several conflicts already occur in the snapshot. They are not evidence that
the conversion lost those rules, but they still affect the agreed clarity and
effectiveness review. A choice between conflicting original rules belongs in
the proposals for the owner's sitting, rather than a silent cleanup fix.

## Review report

Clarity for a person, the first axis of this review, was judged by a model
that reads for a person. It is a stand-in's verdict, not a person's.

### Scope and judgement on the three axes

The reviewed implementation comprises commits `653fe814`, `4685a615`,
`0cb42363` and `8d3d5bb9`. Paths and line numbers below refer to `8d3d5bb9`.
The abbreviation **skill directory** means
`skills/engineering/plugins/engineering/craft/doubt-driven-development/`.
The abbreviation **record** means
`skills/engineering/docs/semantics/doubt-driven-development.md`.
The abbreviation **proposals** means
`skills/engineering/docs/semantics/proposals.md`.

**Clear for a person:** the new lists and explicit names help, but competing
instructions still require the reader to choose a meaning. The fresh reader
first paused where a clear instruction can also meet a non-triviality trigger.
Its later explanation recovered the overall process, but could not reconcile
all of its exceptions and checkpoints. Passing sentence checks would not
resolve these interactions.

**Effective for the model:** the detailed three-cycle bound, four finding
categories, four cross-model safeguards and Grove ownership predicate remain
explicit. The new summary and heading can nevertheless produce different
actions. Conflicting review-input and follow-up instructions also remain.

**Good for its purpose:** the discipline still challenges consequential
decisions before further work depends on them. The new record, proposed
portable instructions and explanation of the evidence need the corrections
below before they can reliably guide later sessions and the owner's sitting.
No behavioural regression-screen result is claimed by this inspection.

### The fresh reader's explanation

The skill makes the main agent challenge consequential decisions before other
work depends on them. It normally states the decision, separates the work and
its requirements from the reasoning, asks a fresh reviewer to find faults,
checks and classifies every finding, and repeats within a three-cycle limit.
A failing test can satisfy the challenge for behavioural claims. A reviewer
can be declined for a recorded reason when another check or a later review
serves the need better.

Inside a session actually adopted from a Grove mandate, independent challenges
become separate review tasks. Routine checks stay in the current session.
The producer finishes at a reviewable boundary, retires its task, commits the
work and scheduled review together, and ends as its prompt directs.

The reviewer receives the artifact and its contract, without the author's
conclusion or reasoning. Findings remain evidence that the next worker can
reject; they must not become that worker's obligations. Different concerns
can receive separate reviewers. Another model is optional, with permission,
safe input transport and read-only execution requirements. The process
produces findings, classifications, changes and visible accepted trade-offs.
It escalates at three cycles and when repeated substantive findings produce
no actionable classifications. The reader could not reconcile every allowed
decline with the final mandatory-review checklist, or determine whether the
offer of another model was itself mandatory.

### Findings requiring triage

Each finding below meets the acceptance or material-risk threshold. These are
findings for integration to verify and classify, not obligations to implement
a particular rewrite. No finding requires another adversarial review of the
same unchanged text.

**F1 — The new summary describes a narrower standalone loop as universal.**
Axes 1 and 2. Skill directory `SKILL.md:10-15`, especially "gives the decision
to a fresh-context reviewer" and "repeats the cycle until the findings are
trivial". The detailed rules permit a test or another recorded decline,
replace the loop inside a Grove mandate, and also stop on already-considered
findings or the user's override. The opening names none of those limits.
A reader following this summary can spawn inside Grove, ignore a legitimate
decline, or repeat after the detailed stop condition has been met. This
paragraph was added by the cleanup; it is not a preserved snapshot defect.
The summary needs to describe the existing conditional procedure consistently.
The detailed stops are at lines 350-365; the alternatives are at lines 89-100,
123-161 and 423-427. The checklist's shortened stop list also omits the
already-considered case, though that omission is inherited.

**F2 — The new heading adds an absolute eligibility condition.** Axes 1 and 2.
Skill directory `SKILL.md:80-87`: "Use a reviewer only when it can see
something new". The snapshot heading said "Spend a reviewer when it is a
different instrument"; the paragraph asks which kind of check the reviewer
would return. The record at lines 73-75 likewise records a question to ask,
not an absolute ban on a fresh read of the same material. The added "only"
can now bar the ordinary fresh-context review required at lines 430-433 even
when none of the four legitimate decline reasons applies. The fresh reader
could not determine which rule wins. Restore the recorded force, or put the
new prohibition before the owner as a substantive proposal; the existing four
proposals do not expose this choice.

**F3 — The handoff explanation gives opposite consequences to the same case.**
Axes 1 and 2. Skill directory `SKILL.md:304-313` says a reader "graded against
a finding list that it did not write can reject a finding". Lines 393-396
say a task, ticket or session "graded against findings that it did not write
has nowhere to stand to reject one". The useful distinction is between reading
findings as evidence and having to satisfy them as acceptance obligations.
The quoted statements fail to retain it. The fresh reader flagged this
contradiction independently. Both statements are inherited from `9d1911bf`;
the new name "task statement" did not introduce the conflict, but did not
resolve it. Integration should distinguish a clarification of the recorded
pointer-only rule from any substantive choice needing the owner's sitting.

**F4 — Assertion review both requires and forbids the claim.** Axes 1 and 2.
Skill directory `SKILL.md:232` instructs "Assertion: the claim, plus the
evidence that supposedly supports it". Lines 258-260 forbid passing the
CLAIM; the red flags and verification checklist repeat that prohibition.
For the skill's expressly supported assertion case, the person cannot tell
whether to give the assertion as the artifact or remove it as a biased
conclusion. This conflict is inherited, and the new record repeats both
instructions at lines 93-98 and 170. The distinction between the assertion
under examination and the author's conclusion about its validity needs to
be stated across these surfaces. If that selects between original rules,
record it as a proposal rather than quietly change the contract.

**F5 — The runnable spawn examples bypass the body's explicit safeguards.**
Axes 1, 2 and 3. Skill directory `references/harness-spawns.md:15-25` puts
`<adversarial review prompt>` in a shell-quoted argument for both pi and
Codex. The body at `SKILL.md:274-277` requires stdin or a temporary file and
a read-only sandbox. The reference neither marks these as incomplete fragments
nor tells the reader which safeguards to add before running them. Its pi
instruction explicitly advertises command execution. Copying the displayed
recipe with an artifact containing shell substitutions can execute that text
in the launching shell, before the reviewer starts. Both examples are
inherited, but this remains necessary safety evidence. The existing optional-
cross-model proposal repairs only the preference paragraph. Its option B
would retain the unsafe recipes. The owner's decision needs to include the
safe transport, sandbox setup or refusal when it cannot be supplied, and the
status of these command fragments. No command was executed for this review.

**F6 — The proposed portable replacement assumes a tool Pi does not ship.**
Axes 2 and 3. Proposals, "Replace the owner's own spawn commands with a
general instruction", lines 373-379: it names Claude Code, Codex and pi,
then says "On every harness" use the built-in subagent tool. Pi's own
[README](https://raw.githubusercontent.com/badlogic/pi-mono/main/packages/coding-agent/README.md),
read on 6 December 2026, explicitly says it omits subagents and that a user
can install a package for them. Thus option A is not a portable replacement
for the pi route. It needs a condition for an available fresh-subagent tool
and a viable route or explicit limitation when no such tool is installed.
The new proposal has not been applied; repair the decision material before
the sitting rather than presenting this as a current runtime defect.

**F7 — The semantics record misstates the measurement and its population.**
Axes 1 and 3. Record, "Reasons that the skill gives", lines 213-215: "all 45
tree-level findings survived where the reviewer wrote that task statement,
and 4 of 24 in-session findings did not." The skill explicitly warns not to
read 4/24 as a rejection rate. The reference table classifies those four as
one accepted trade-off and three noise findings; three further findings had
unclear contracts. The reference also says reviewer-written task bodies
occurred in five of nine chains, while 45 is the total across all nine.
The record converts a comparison of disposition categories into a survival
claim and attributes the total to a subset. The body's inherited "Where the
reviewer wrote ... all 45" has the same population problem. Keep the actual
categories and denominator scopes visible in both the record and the rule's
supporting explanation. The numerical table and all its figures survived
the conversion; this is an interpretation defect, not a changed count.

**F8 — The source claim and the source audit disagree without a resolution.**
Axis 3. Skill directory `SKILL.md:34-36` says all three named projects
independently reached the do-not-bias rule. Record, "Open points", lines
309-316, says the wshobson source key instead named preset reviewer teams,
not that rule. `plugins/engineering/PROVENANCE.md` also continues to claim
cross-checking against all three. Removing the opaque keys made the sentence
readable but retained the unsupported equivalence that the cleanup's own
audit identifies. The generic project name does not supply missing evidence.
Integration should verify the attribution or expose the correction as a
proposal if it changes the recorded discipline. This review establishes the
internal inconsistency, not what every version of those external projects
contains; it did not independently recover the removed survey.

**F9 — A changed contract requires a cycle that the red flag can forbid.**
Axes 1 and 2. Skill directory `SKILL.md:336-338` says to fix an unclear
contract and classify the finding again in the next cycle. Lines 385-386
call spawning again on an unchanged artifact stalling and say findings stay
the same. The contract can change while the artifact legitimately does not.
The text does not tell the person whether that changed input permits the
required cycle. This conflict is inherited and repeated in the record's
required and forbidden actions. Clarify the scope consistently; selecting a
different repeat policy belongs to the owner's proposals.

### Disposition of the complete clarity read

All entries in this table concern axis 1. The finding references above also
state any material effects on axes 2 and 3. This preserves the reader's marked
passages without treating every preference or inherited open point as a new
completion obligation.

| Reader's marked passage | Class and possible reading | Review disposition |
| --- | --- | --- |
| `SKILL.md`, "When to use" and "When NOT to use": a clear instruction can change branching logic | Misreading: either review or exemption wins | Inherited. The record preserves the overlap; any new precedence requires an owner proposal. It was the reader's first pause. Keep as an owner decision candidate, not evidence of a conversion regression. |
| `SKILL.md`, heading "Use a reviewer only when it can see something new" and "Verification" | Gap: decline the same-material read or perform the mandatory review | F2. |
| `SKILL.md`, "A fresh read cannot settle the doubt ... The control" | Gap: what control, and what happens instead? | Inherited explanation gap. A concrete case would help, but no particular new fallback is authorised by this report. Optional explanation unless integration derives a failing required action. |
| `SKILL.md`, forbidden spawn versus degraded self-questioning | Misreading: degraded self-review discharges the required fresh read | Inherited unresolved interaction. The existing nested-dispatch proposal addresses availability but should keep the fallback's status explicit if that policy is changed. |
| `SKILL.md`, Grove `leaf-add` placeholders | Gap: which parent, stem and producer? | Grove is an explicit dependency. Its decompose procedure supplies the rule; the command is inherited. No extra rule or new standalone Grove tutorial is required here. |
| `SKILL.md`, Grove's ownership of RECONCILE's task-statement rule | Slow: the reader must read ahead to know the concrete rule | The pointer is deliberate canonical ownership. A short plain statement could help, but duplicating Grove's procedure is not a completion obligation. |
| `SKILL.md`, assertion input versus never passing CLAIM | Misreading: include or remove the assertion | F4. |
| `SKILL.md`, "Cross-model (optional...)", "If you offer it" and "Offer it" | Misreading: offering itself is optional or mandatory | Inherited. The record preserves rather than resolves this ambiguity. The existing cross-model proposal should make any intended change explicit; no new mandatory offer is inferred by this review. |
| `SKILL.md`, RECONCILE and the red flag on findings as obligations | Misreading: being graded against findings permits or forbids rejection | F3. |
| `SKILL.md`, 100% survival; measured reference, "Why the asymmetry is structural" | Misreading: the observation proves structural failure | The nearby instruction calls it a signal, and the reference explicitly keeps the alternative explanation open. Preserve that limit. F7 covers the separate incorrect population and categories. |
| `SKILL.md`, contract repair and unchanged-artifact red flag | Misreading: a contract-only correction permits or forbids another review | F9. |
| `SKILL.md`, stopping on findings "already considered" versus opening and checklist | Misreading: an unresolved substantive issue alone permits stopping | The detailed stop is inherited and the record states it. F1 covers the new inconsistent summary; narrowing the original stop itself requires an owner proposal. |
| `SKILL.md`, severity scale appears under red flags after the process | Slow: the agent discovers preparation after dispatch | Inherited placement. It states the timing explicitly. Moving the same requirement to preparation could improve clarity without adding a new policy, but is optional here. |
| Spawn reference, pi and Codex commands | Misreading: run the fragments as complete safe commands | F5. |
| Spawn reference, "Cross-model review is preferred" | Misreading: use another model by default, even non-interactively | Already exposed in the optional-cross-model proposal. Its overlap with replacement option A should be resolved as one consistent owner decision. |
| Spawn reference, "only sanctioned consumer of the OpenAI subscription" | Gap: whose subscription rule? | Already exposed by the proposal to remove the owner's private setup. This review makes no general subscription-policy claim. |
| Measured reference, "Two channels, two instruments", "relay", "decay" headings | Slow: their subjects emerge only after reading the section | Optional heading improvement, not a material change in the counting method or a new work item. |
| Measured reference, "not one got a second opinion back" | Misreading: no reviewer replied | Inherited special usage, carried into the cleanup. It means each review supplied a different check. An explicit phrase would improve a directly opened reference; optional wording correction. |

### Proposal assessment and remaining limits

The plain-description proposal expresses the existing trigger cases in plainer
words and correctly leaves the owner's description decision pending. The
optional-cross-model proposal addresses the reference's preference conflict;
it does not by itself repair its runnable examples, as F5 explains. The
replacement proposal correctly identifies the machine-specific setup, but its
recommended option A has F6's availability defect. Its interaction with option
B must also retain the safety properties. The nested-dispatch proposal has
support from the current official
[Claude Code documentation](https://code.claude.com/docs/en/sub-agents#let-subagents-spawn-their-own-subagents),
read on 6 December 2026: nesting is allowed within a configurable depth, and
tools can restrict it. That supports making capability conditional, not a
promise that every subagent may spawn. The proposal already notes that the
main-session heading would need matching scope.

The reference files before cleanup match the snapshot byte for byte. The
licence file still matches it byte for byte after cleanup. The adaptation note,
licence and provenance pointer remain present. The new historical explanation
of Grove's old reviewer allowance agrees with the snapshot's producer budget;
the current ownership predicate and retirement-before-commit order agree with
Grove's current procedure. The process prompt and the detailed validation
signal retain their original restrictions. These are inspection observations,
not a claim that every skill behaviour has been proved equivalent.

The doubt check pins matching phrases and order in part of the handoff. Its
controls mutate those phrases. It cannot establish the clarity or consistency
of the new opening, eligibility heading, record, proposals or command recipes.
The two screen tasks cover an idempotence change with a planted defect and a
mechanical rename. They do not themselves exercise the three-cycle ceiling,
cross-model authorisation and transport, contract-only re-review or Grove
handoff. The producer's recorded root-check pass remains recorded evidence;
this review did not rerun it or infer a screen outcome from it.

The fresh reader read `SKILL.md`, both reference files and the licence. Both
references are reached from the main file. No passage directs the reader to
the licence; the file was nevertheless readable. It left the external
provenance, Grove procedures, complementary skills, source projects,
measurement records and owner's profile files unopened. The main review read
the named local contract and Grove passages separately. It did not read sealed
trial results, run records or the burden record. It did not inspect the owner's
private profiles or run a real harness trial.

Graph coverage was checked at Tier 2 for the evidence files. Generation
`2026-12-05T06:06:03Z` had no recorded parse gaps for these paths, but several
documents were changed or absent from that generation's tracking metadata.
The conclusions above therefore rely on current source reads and historical
jj comparisons, not graph completeness. No structural code query was needed
for this prose-and-command-example review.
