# design-changes-k209

**Integrates:** design-changes-k208

## Goal

Triage the findings of the review of the design sitting's application, and
apply the real ones. Read the findings from the commit of
`design-changes-k208`, rather than treating this task as a list of required
repairs. Follow the cleanup protocol of the corpus-review brief.

## Context

- The reviewed application is `design-changes-k107`, commit `d4f407ef`.
- The sitting `design-decisions-k106` records each decision in the owner's
  words. Its entry "The texts that the owner agreed" is authoritative.
- The review commit carries the findings, the rule-by-rule merge account,
  the three-axis judgements and the fresh clarity readers' results and limits.
- The current intended-semantics records are under
  `skills/design/docs/semantics/` and
  `skills/process/docs/semantics/recording-decisions.md`.

## Done when

- Each finding is verified against the source and classified under the
  integration procedure's acceptance and material-risk threshold.
- Real issues within the agreed application are repaired, and any trade-off
  accepted instead is recorded visibly.
- A repair that would change what an agent must do, must not do or may do
  goes to the owner for a decision. The owner's agreed text changes only with
  that authority.
- The affected records of intended semantics describe the resulting text.
- The appropriate folder checks and the root `check` pass after repairs.

## Notes

This task is a sibling in the existing design-review node because it settles
that node's application review. It adds no new scope or independent redesign.
Optional clarity improvements and inherited open points do not become new
completion obligations merely because the report records them.

## Decisions (running log)

**The findings come from the review's commit.** This is a fact. Commit
`43b089c2` of `design-changes-k208` holds three findings, F1 to F3. Each one
quotes the source correctly. This session read each passage at the working
copy and at `de6bce8c`.

**F1 is a real issue, and this session repaired it.** This is the session's
judgement. The decision rule on information hiding in
`codebase-design/references/design-examples.md` said "Hide storage layouts".
The owner's principle "Treat stored files as an interface" gives a layout spec
to files that people or other tools use directly. So the two rules conflicted
for the exact case that the principle serves.

- The repair limits the rule to storage that only the system's own code reads.
  It sends the other files to the principle.
- The repair needs no new decision of the owner. The question that the owner
  agreed on 12 December 2026 said that "files which only the system's own code
  reads stay private". The record of `codebase-design` already said so.
- The record of `codebase-design` now describes the repaired rule. Its open
  point on the two conditions of the description now gives the review's
  judgement, and the text stays as the owner agreed it.

**F3 is a real issue, and its repair needs the owner.** This is the session's
judgement. The description of the retired `decision-records` named citing and
reviewing records. The description of `recording-decisions` names neither.
Grove's `review-design` asks whether the records are "a minimum coherent set",
and nothing loads the skill for that review.

The summary that the owner agreed
said that the description would not change. So a new trigger needs the owner.

**F2 is a real loss of content, and its repair needs the owner.** This is the
session's judgement. Step 1 of the approved merge plan kept each shared rule in
the format's words. So two parts of the retired wording did not survive. The
first is "why it binds", the constraint that makes the decision costly to
reverse. The second is the preference for self-contained records.

Neither loss was put to the owner. A
repair adds what a record must hold, so it needs the owner.

**F2 and F3 go to the owner as two questions in one plain message.** This is
the session's judgement. Neither answer goes into a decision record, so the
message asks for no sentence of the owner's own. Each question gets a
rehearsal first, by the owner's rule of 5 December 2026 in
`requirements-decisions-k84`.

**Evidence: both rehearsals passed.** This is the session's measurement, not
a decision. Each fresh reader stated the decision and each consequence of each
option, with no miss and no change. Their notes led to repairs of wording. No
repair changed a decision or a recommended option, so no rehearsal read the
repairs.

- The introduction says which answer of the owner it cites, and it explains
  the record of intended behaviour and the format.
- Question 1 says that no other work waits on it, and it names the other way
  that a review could reach the rules.
- Question 2 uses one phrase, "why it binds", for the restored rule. It counts
  four edits, and it says that the owner can restore one rule alone. It gives
  a reason to keep the rule on records that stand alone.

**The owner's answer: add the two uses, and restore both rules.** On
12 December 2026 the owner wrote:

<!-- tc: off because the owner's words are quoted verbatim -->
> Add the two uses, and restore both. At some later stage we need to build a
> skill that can compress the documents in a project, because they have
> unbounded growth which isn't feasible for LLMs to consume. Maybe we need to
> store them in a vector database, or some kind of two-level indirection. We
> should create an issue to capture this requirement (and in fact memory
> mechanisms in general)
<!-- tc: on -->

- Question 1 takes "Add the two uses". The description of
  `recording-decisions` and its list of moments gain citing and reviewing.
- Question 2 takes "Restore both". The minimal record's second entry and the
  template name why the decision binds. The section on the minimum set
  prefers records that each make sense alone.
- The owner asks for an issue on Linkuistics/Ravel. It records the need for a
  skill that compresses the documents of a project, and for memory mechanisms
  in general. The issue is outside this leaf's scope, so it adds no task here.

**The application of the owner's answer.** This is a fact.

- `recording-decisions/SKILL.md` gained citing and reviewing, in its
  description and in its list of moments.
- `decision-record-format.md` took the agreed texts. The minimal record's
  second entry and the template name why the decision binds. The section on
  the minimum set prefers records that each make sense alone.
- The record `skills/process/docs/semantics/recording-decisions.md` describes
  the three restored parts. No manifest or test pins the changed text.
- The issue is Linkuistics/Ravel#35. It cites Linkuistics/Ravel#26, which
  covers the briefs of a task tree, as one case of the problem.

**Evidence: the design check passed, and the root check needs a commit.** This
is the session's measurement. The design folder's `task check` exited 0
after the repair of F1. The first root `check` exited 201. Its only failure
was in `check:regression-screen`: the harness refuses a working tree that
changes a skill that it carries. Those were this leaf's two uncommitted files
of `recording-decisions`.

- `recording-decisions` is a shared dependency of the screen, not one of its
  four screened skills. So the change owes no run of the screen, as
  `design-changes-k107` judged for the merge.
- The root `check` runs again on the sealed commit of this leaf.

**The design-review node closes.** This is the session's judgement. Each
condition of its "Done when" holds. The brief holds nothing still relevant
that the parent brief lacks. No review names this leaf or the node, and the
session has no provider evidence, so no Creator line changes. The check of
the tree against the root brief found no signal.

**Evidence: the root check passed on the sealed commit.** This is the
session's measurement. The root `task check` ran on commit `75fd8da8`, with a
clean working tree, and it exited 0. No line of its log reports a failure.
