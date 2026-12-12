## Reusable development tasks

Load the `maintaining-a-taskfile` skill at the first step of work of every
session, before any setup or development command. Its rules run a project's
repeatable work through the project's Taskfile.

The project's Taskfile belongs to the project and survives the grove. It is
distinct from the markdown task notes under `.grove/`.

## Visible delegated work

Before you delegate work, load the `supervising-delegated-work` skill. Its
rules keep each delegated task visible, and they keep control of the terminal
with the parent session.

For external one-shot work, use `grove run` with a kind that the owner's
policy routes. The command runs that work once, as a separate job. Its live
transcript and its persistent log are the baseline. In a supported active
multiplexer, `--ui auto` can add a view.

For a `grove run` child, Grove enforces the skill's rule on the terminal.
Grove runs the child as a detached job and removes the multiplexer variables
and the loop controls from its environment.

## Review ownership inside a picked leaf

This policy applies after the driver launched this session with a selected-leaf
mandate in its prompt and this session adopted that mandate by running Bootstrap.
That condition is the predicate of this section. A checkout's `.grove/`
directory and inherited control variables are not that
predicate, and outside that predicate, doubt keeps its standalone bounded
cycles unchanged. Here "doubt" is the skill `challenging-decisions-during-development`.
Outside the predicate, that skill runs its own review cycles in the session,
up to its own limit.

**Before you choose the route of a review, classify its purpose.** Checking a
named requirement, comparing an implementation with its contract, checking
sources, running tests and checking a fix are ordinary implementation work.
Keep those checks in-session.

Prefer bounded subagents for separable implementation work, routine reviews and
follow-up checks. This applies when the work can use the parent session's model
and framing. **Routine checks have no per-leaf reviewer quota.** A second check
or a fresh helper context does not by itself justify a Grove task. Keep each
check bounded by a concrete question. Stop when that question is answered.

**Work that requires a different model belongs in a separate Grove task**, with
the kind appropriate to its purpose. Then the owner's policy selects the model.
Do not switch a helper's model to bypass that routing. A model preference alone
does not justify extra work. When a same-model helper can answer the question,
use one.

**An adversarial review requires a separate `review-<producer>` leaf.** The
producer is the session that made the artifact, and the review kind names the
producer's kind, such as `review-impl`. Its
purpose is an independent attempt to break a load-bearing artifact, challenge
its assumptions or discover defects the producer has not named. Freshness from
the producer's framing is part of the deliverable.

Finish to a coherent, reviewable boundary. Then cut that sibling through
`references/decompose.md`. Write the specific doubt and the artifact's contract
into the sibling's body. Do not substitute an in-session adversarial reviewer.
Do not relabel that work as a routine check to bypass the route. The reason to
create the task is the need for independent challenge, never the number of
earlier checks.

Give the adversarial reviewer the artifact and its contract, **stripping the conclusion**.
The reviewer reports findings, not fixes. The integration session, the
`integrate-review-*` leaf after the review, re-reads the artifact. It classifies every finding as an unclear contract, valid and
actionable, a visible trade-off or noise. It uses the acceptance and
material-risk threshold of `references/integrate-review.md` for that.

That session can check fixes in-session, but substantial redesign needs a
producer step and a new adversarial review only when independent challenge is
warranted again. The producer step is always needed. The new review is needed
only when the redesign again needs an independent challenge.

A scheduled `review-*` leaf owns that adversarial read. Do not duplicate it with
another reviewer in the producer, review or integration session. Ordinary checks
remain available in each kind.

A research question can get two independent surveys, each from its own
corpus of sources. A third session, the combiner, merges the two surveys.

<!-- tc: depart semicolon because a test of the engineering pack pins the sentence on the pair verbatim -->
Research pairs retain their independent corpora and the combiner supplies the
adversarial move. Routine helpers do not replace either research session or the
combiner. The pair is `research-a` and `research-b`; the combiner is
`combine-research`.

**Once review is escalated to the tree, grove owns the route.** Grove launches
the command that the owner's policy selects for the `review-*` kind.

## Recording decisions as they settle

Append each settled decision to the task file's `## Decisions (running log)`
section **at the moment it settles** (`task-format.md` for the section's shape).
That survives interruption. If a long session drops, the log is still the source
of truth for what has and has not been settled. The log also produces an audit
trail without the phase file that constraint 1 forbids.

**Never reconstruct a session's decisions at the end of it.** By then, each
decision is already recorded where it landed. A session-summary file, or a
commit message that re-tells every decision, duplicates those records. It
drifts from them, and it is exactly the status artifact that constraint 1
rejects. The running log is not the decision record (ADR). The log is for the
conversation, and the ADR is for the durable record.

## Handing a question back to a human

Before you hand a question back, load the `asking-a-person-to-decide` skill.
Its rules bind each question that asks a person to decide. The question names
the trade-off, recommends an answer and gives the evidence.

**Required unanswered input keeps the leaf live and the interactive harness
session open.** Follow this handoff:

1. Ask the question with the recommendation and evidence that the skill
   requires. An asynchronous tool's acknowledgement that it accepted the
   question is not the human's answer.
2. Complete useful work that is independent of the answer. Keep dependent work
   pending until the human supplies the required input.
3. When only the answer remains, state the pending decision and **finish the
   agent turn**. That yields the interactive prompt to the human in the same
   session. Waiting needs no invented deadline, polling, heartbeat or repeated
   sleep. While only waiting, use neither `end-session grove-continue` nor
   `end-session grove-force-stop`. Both end the session that must receive the
   answer.
4. When the answer arrives, continue this session, record the settled decision
   and complete the dependent work. Then follow the normal retirement, commit
   and session-ending procedure.

If the human explicitly requests termination, honour that request through the
launch contract's stop procedure.
