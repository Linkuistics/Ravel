## Choose the scope, then the shape

This file tells a session when to grow the task tree, where to place new work,
and which shapes serve reviewed or repeated work. Grove keeps a workstream as a
tree of task files under `.grove/`. A leaf is one task file, and one session
does its work. A node is a directory of leaves that share a goal. Its brief,
the file `_<slug>.md`, holds the context that they share. The root brief,
`_BRIEF.md`, states the goal of the whole grove.

The kind of a leaf names the skill that its session follows, such as `impl` or
`review-impl`. A producer is the leaf or node whose artifact a review leaf
reviews. A producer leaf has a kind that makes an artifact, such as `impl` or
`design`. The acceptance of a leaf or a node is its `Done when` list.

The driver, the `grove` program, picks the leaf of each session. Its pick is the
first live leaf of a depth-first walk of the tree in position order. The walk
passes over the driver's `finish` leaf while any other work is live.
`grove-llm pick` shows the pick.

**Give work its own leaf when it belongs to the agreed outcome and needs another
session.** Before you grow the tree, name the acceptance step the work will
complete or directly unblock. Also name the present obstacle, and the finite
handoff that lets the dependent task proceed. Preparation, readers, maps and
research justify themselves by that connection. A useful deliverable can be
working behaviour, a document or a decision. More task files, cleaner wording
and more reviews are not evidence of progress by themselves.

While work serves the stated goal of this leaf and fits one focused, low-context
session, continue inline. Work that needs another session becomes a precise leaf
once it passes that scope test. When the current item proves bigger, split it.
Finish the first useful slice, and leave its actual remainder live. Necessary
preparation and independently checkable slices remain valid. Explain their
contribution to acceptance.

Decomposition stays lazy, by constraint 4 of the common skill: grow the tree just in time, at the
genuine seam, and never speculatively. Use `grove-llm leaf-add`. When work must
come ahead of live leaves, use `leaf-insert`. Both verbs require `--kind`, and
neither guesses one.

Future improvements do not enlarge the grove merely because they are possible.
Record them for a later grove or for the project's backlog, and create no new
obligation here. Existing acceptance remains binding, and only explicit human
confirmation can change the scope of a grove. Until that confirmation arrives,
retain the original acceptance and the live remainder. Never quietly drop an
obligation, and never call unproved work done. `grove-planning` owns how the
bounded outcome and the proportionate acceptance are chosen.

**Repeated handoffs with unchanged acceptance require an acceptance attempt.**
Compare the work and the evidence across handoffs, not their names, counts or
depth. Successive slices, prerequisites, readbacks or reviews can keep handing
off the same acceptance work while its evidence does not advance. If that
happens, stop delegating that remainder. Keep the current task live, and attempt
its acceptance now, within the remit of the kind:

- Producers and integrations do the necessary bounded repairs inline.
- `review-*` sessions remain inspection-only, and they report findings.

If an actual prerequisite prevents the attempt, record these facts, and leave
the task live:

- the concrete blocker
- the evidence for it
- the work needed to remove it

Only that demonstrated unblock, with its finite handoff, justifies a further
split. Another restatement of the aggregate charter does not justify one.

If no finite unblock can proceed without human input or an external action, use
the human-input handoff in `references/execute.md`:

1. Ask for the needed action or decision.
2. Complete independent work.
3. Yield the agent turn, with the leaf and the interactive session open.

While you await required input, do not run the `grove-continue` ending command
of the launch prompt. It would reselect the unchanged live task. If the session must stop before the attempt or
the repair completes, record that state honestly, with the task live. This rule
responds to stalled acceptance. It is not a numeric limit on legitimate slices.

<!-- tc: depart semicolon because the conformance manifest pins this heading as the wording of task-placement-before-depth -->
### Flat siblings are the default; a node must earn its context

Before you grow the tree, choose one of three placements:

1. **Inline work in the current leaf**, when it serves the goal of that leaf and
   fits one focused session. A checklist inside a task does not need child
   tasks. Where the execution policy permits bounded subagents, prefer them.
   Helper work does not itself require another leaf.
2. **Sibling leaves under the existing node**, when the work needs separate
   sessions but shares that node's purpose and context. Use sibling
   positions to order dependencies. Implementation steps, follow-up repairs and
   remaining acceptance work do not acquire a new scope merely because they take
   another session.
3. **A child node**, only when several leaves share a distinct subgoal, a joint
   completion condition and new context. Their other siblings do not need that
   context. Before you use `leaf-decompose`, state those three things in the
   brief of the node. Work that is too large for one session needs more leaves.
   That size alone does not show a need for more depth.

For a flat split, keep the current leaf as the first slice. Add or insert the
remaining siblings, with their explicit kinds. Update their goals and done
criteria together. Every original requirement must still have an owner, and any
aggregate acceptance condition belongs in the existing parent brief.

Retire the first slice only against its stated, narrowed criteria, and the
remaining work stays live. If the existing parent cannot express that shared
scope coherently, a new node may be justified instead. Never mark unfinished
aggregate work complete to achieve a flatter shape.

In the planning artifact or the task, record a sentence that explains the chosen
placement. Compare the new brief chain with the existing one. A new brief should
add useful context, and not copy inherited requirements or demand that every
session reread completed work. Keep historical evidence at its durable source,
and point to the material that the next task actually needs. When you move
binding requirements, preserve them. A shorter brief is no permission to weaken
its contract.

For example, a receipt implementation, then a repair of a refusal and then
final acceptance normally form three siblings. If each remaining acceptance step
becomes another child node, the result is a continuation chain that adds no
scope. A separate subsystem whose implementation, migration and acceptance share
a new contract can justify a node. A declared pass series follows the series
rules below. An unbounded chain of remaining-work nodes is not a series.

**Grove holds no list of kinds.** Its code has none, and the table of kinds in
`task-format.md` describes the kinds of this methodology without deciding which
kinds exist. A kind is any well-formed token of lowercase
ASCII letters, digits and single dashes. It names the `grove-<kind>` skill that
a session of that kind loads. So the set of kinds is exactly the set of
installed skills.

A token that no skill exists for is still written. Where the owner's policy
routes it, it is also launched, and the session that could not load it reports
it. The gain is that the set of kinds in `task-format.md` belongs to the
methodology, not to the compiled program. The cost is that a mistyped kind is caught when
its leaf launches, not at the verb.

Every grow verb makes a change in the working tree only, and the commit of the
enclosing task includes it. The CLI states what each verb *does*: what it moves,
retitles, creates, gates and prints. So read `--help`, not a transcription that
goes out of date as the binary changes. `task-format.md` states what the name
and body of a cut leaf must look like. `brief-format.md` states what the brief
of a new node must carry.

## What a good child leaf looks like

A good child leaf is a **vertical slice**. It cuts a narrow but complete path
through everything that its goal touches. It is not a horizontal layer that stays
unused until its siblings arrive. The test is independence: can someone
demonstrate or check the work of this leaf on its own, without waiting for a
sibling? If a leaf fails that test, redraw its boundaries, even if it still fits
one session. This test is a second axis beside *fits this session*, not a
replacement for it.

<!-- adapted (paraphrased into grove's voice, not bundled verbatim) from
     mattpocock/skills@d574778f94cf620fcc8ce741584093bc650a61d3
     (skills/engineering/to-tickets/SKILL.md, the wide-refactor
     expand-contract exception) — MIT licensed; see
     LICENSES/mattpocock-skills.LICENSE. -->

**Wide refactors are the exception.** Some mechanical changes reach across the
whole codebase. Examples are a rename of a shared column, and a new type for a
symbol that every caller touches. Such a change breaks too many call sites at once, so
no vertical slice can land while the project's automated checks (CI) pass. Sequence it **expand → migrate →
contract** instead, one leaf per stage, added in order:

1. A first leaf adds the new form beside the old one, so nothing breaks.
2. One leaf for each migration batch follows, sized by the reach of the change.
   Each batch keeps CI passing, because the old form still exists beside the new
   one.
3. A last leaf removes the old form once no caller remains.

<!-- adapted (paraphrased into grove's voice, not bundled verbatim) from
     mattpocock/skills@d574778f94cf620fcc8ce741584093bc650a61d3
     (skills/engineering/wayfinder/SKILL.md, "Fog of war" / "Not yet
     specified") — MIT licensed; see LICENSES/mattpocock-skills.LICENSE. -->

## Work you can see coming but cannot yet shape

First apply the scope test above. Precision alone does not make a future
improvement an obligation here. For work within scope, a dim view of future
work is fog, and a leaf is a ticket. The **fog-or-ticket
test** decides which of the two a dim thought gets.

The test asks whether you
can state the question precisely *right now*, not whether you can answer it. A
question that you can already phrase precisely gets a leaf at once, even if it
is blocked and unanswerable today. A question still too dim to phrase stays an
**On the horizon** note in the nearest brief (`brief-format.md`).

The note stays there until a later session sharpens the question enough to
become a leaf. There is no third option. Laziness means that a leaf either
exists or it does not. So a speculative leaf is the wrong shape for fog, and
without the note the dim view is simply lost.

## The tasks of a document

When you cut a leaf that writes a document, load the `writing-documents`
skill. Its `document-contract-format.md` states the contract that the
document declares, and the parts of that contract.

**The leaf body or the node brief of a document's task names the path of the
document's contract.** A part that a document set shares is a file of its
own. The contract of each document in the set names that file.

**A declared reader checkpoint is cut as a `requirements` leaf after the
document's `proof` by the session that cuts the document's leaf.** That
session cuts one `requirements` leaf for each declared checkpoint. It places
each of those leaves so that the read runs when the document's `proof` is
done. The checkpoint leaves do not change how the editorial stages arrive. The
family skill `editorial-family` creates `draft` first, and each stage cuts the
next stage as its last act.

The checkpoint runs outside the four editorial stages, and it creates no new
kind of session. A `requirements` session has a person present. The skill of
the `requirements` kind holds the checkpoint's procedure, and it reaches that
procedure only in such a leaf.

## A task that holds questions for a person

Sometimes a new leaf holds questions that its session will put to a person.
Before you write such a leaf, load the `asking-a-person-to-decide` skill. Its
rule for the questions that a text hands to a later session governs how the
leaf words them.

## Checking the tree against its purpose

Two failures grow one sound-looking leaf at a time, so no single session sees
them:

- **Work off the goal**: the tree deepens on a sub-goal that the root never
  asked for.
- **Polish before use**: gates and repair cycles hold back a first usable
  version.

**When.** The check runs in a session that grows or closes structure, and in no
other session. That means a decomposition, the first step of a review chain, the
close of a node or the next pass of a series.

**What it compares.** It compares two things with the `Goal` and `Done when` of
the **root** brief. They are the live tree under the node that you grow or
close, and the output that this leaf is about to plan. Do not compare them with
the parent brief alone, because the parent may be the drift.

**The signals.**

- *Work off the goal:* depth or leaf count grows under a sub-goal that no brief
  between it and the root names as necessary. Or a chain produces only more
  chain: leaves whose deliverable is the charter of the next leaf, not anything
  that the root goal consumes.
- *Polish before use:* review-and-repair cycles repeat on work that no
  consumer has used yet. Or a gate stands ahead of the first usable version,
  and the root brief does not require that gate.

**Who acts.** A signal is not a verdict. On a signal, the session prunes,
freezes and reorders nothing, by constraint 5: Grove guides, and it does not
gate. Pruning is the human's act
(`references/retire.md`).

Finish and commit your own leaf. Then hand the human a framed trade-off, as
`references/execute.md` directs. The options are to continue, to narrow, or to
freeze scope and proceed. Name the leaves, depths or cycles that tripped the
signal. Also give the text of the root brief that they fail to trace to.

A session that runs with no human present stops there, without the
`grove-continue` ending command. Only a signal
that you can point at in the tree justifies the stop, and a hunch does not. The
check is a read, and it writes nothing when nothing trips. A check that grows
leaves or reviews of its own has become what it looks for.

## Commissioning prior-art research

Some leaves have a design that depends on lessons that prior tools learned from
failure, and the current codebase cannot show those lessons. The full interview of a
requirements session alone serves such a leaf poorly, because it would rediscover those failure modes from
scratch. Such work needs a **research leaf of its own, cut ahead of the leaf
that needs it**, when it passes the acceptance connection above. Keep bounded
lookups inline.

These are the signs:

- The leaf sits in an architectural neighbourhood with well-known prior art.
- Several downstream `requirements` or `design` leaves share one evidence base.
- The interview raises *"has anyone tried this before, and what happened to
  them?"* That question is itself the signal.

Place the research leaf *after* the design questions are visible, and *before*
the leaves that need the answers.

**The research leaf's brief names the downstream questions**, leaf by leaf, so
the researcher does not have to guess what is load-bearing. In that brief, do
these things:

- Name the audience by subject, not by position.
- List the concrete questions that each downstream leaf needs answered.
- Ask for the output to be structured around those questions.

**Bias the search** while you write the brief. A prompt such as *"what's already
been tried"* produces broad, shallow surveys. A prompt such as *"what went wrong
after years of real use"* produces post-mortems. If you name the obvious
candidate as the fallback to beat, the survey stays off it.

## Choosing a composition shape

More than one leaf can serve *one* artifact, or one subject can need work more
than once. Then three shapes are the habitual answer, and each shape settles
first whether it gets a node directory. Two of them do not. A review chain and a
vendor pair are **flat siblings**, because their shared artifact does not need a
new context boundary. A pass series **is** a node, because its declared
sequence, exit condition and cap supply context that its passes share. For other
compositions, apply the placement test above, and do not derive depth from the
number of sessions.

The paragraphs below define each shape.

**A load-bearing artifact justifies a review chain, `X` → `review-X` →
`integrate-review-X`.** A load-bearing artifact is one that later work builds on.
Examples are a landed spec, a decomposition that others
will build on for months, and a subsystem. The chain gives the review its own
sessions, and **artifact size and vendor preference are not the test**.

Before you cut a
chain, classify ordinary verification and independent adversarial review by
`references/execute.md`. Another review round needs a concrete change or new
evidence requiring independent challenge. Unchanged concerns and speculative
polish do not justify a round.

This rule does not skip a declared series step, and it does not override the cap
of a series.

**A vendor pair, `research-a` → `research-b` → `combine-research`, is earned by
a question load-bearing enough to pay for two corpora.** A corpus is the body of
sources and training data that one vendor's model draws on. One survey is one
vendor's corpus and one vendor's blind spots. One survey is also the default,
and a second survey is a cost that you must justify.

**A pass series is a node whose children are its *passes*.** Work that must be
done again over one subject justifies it. The series stands on a step sequence,
a checkable exit condition, a cap and a stated consequence at the cap.

All four are written down before the first pass runs. They live in the brief of
the series node. They make it a series, not a node whose children happen to
repeat. `brief-format.md` states what each may say.

**Nothing in any name marks a series, a pass or a step.** Every entry is an ordinary
node or an ordinary leaf. So the pre-order walk of `pick` visits
passes in pass order, and nobody has to teach it anything. And `find .grove`
shows how many passes ran and which step each reached, to a reader who has the
sequence from the brief. No arrangement of names can carry the sequence, the
exit and the cap. That is why they are declarations and not a shape.

## The chain and the pair are built in opposite ways

**A chain is lazy.** Each step is an ordinary `leaf-add`, cut as the **last
act** of the session before it:

    grove-llm leaf-add <parent> <stem> --kind review-<producer>
    grove-llm leaf-add <parent> <stem> --kind integrate-review-<producer>

A producer cuts the first step only once its artifact exists and it judges an
adversarial read necessary. A review cuts the second **only if it has findings
worth acting on**. It uses the acceptance and material-risk threshold of
`references/integrate-review.md`. A review that finds nothing creates nothing
and simply retires, and optional improvements alone create no integration
obligation either. The laziness exists to remove that empty session. A decision
against review is a normal outcome at either step.

**A pair is eager**: it lands in one call or not at all. There is no pair verb.
The ordinary add takes an **ordered list of kinds**, and it appends them as one
unit, at consecutive positions with consecutive keys:

    grove-llm leaf-add <parent> <stem> --kind research-a --kind research-b --kind combine-research

Suppose that `research-a`'s session cut `research-b` lazily at its end. Then `b`
would inherit `a`'s framing and corpus. That would destroy the independence the
pair is run for. Three separate `leaf-add` calls for the three leaves are the
same failure in another form. Three calls are three chances to stop half way.
A live prefix of a pair looks the same as a partial pair that someone cut by
hand on purpose.

Make one call for one unit, or make none.

**The creating session writes the new leaf's body, and that is the payoff.** The
session that cuts the leaf knows *why* the leaf is needed. So the body can carry
the specific case that its producer could not cover. That is strictly more than
a generic goal sentence that a constructor could render from a stem and a kind.
The template you get is bare on purpose: a handle and empty sections, with
nothing to edit around.

**An integration's body carries the review's handle, never its findings.**
Suppose that a review transcribes its finding list into the body that it cuts.
Then that list becomes the integration's charter, and `Done when` becomes the
same list restated as obligations. So the integrating session has no structural
place to reject a finding, because a rejection of a finding rejects its own
charter. Write the handle, and let the integration read the findings from the
review's own commit. A `review-*` step already makes that handoff from its
producer's handle.

A triage judges each finding, and it may reject one. That handoff is the one
asymmetry that separates a triage from a work list. Note
what this rule does **not** solve. The finding list is still the reviewer's, so an
integration still cannot see a finding that nobody wrote down. The rule moves
the hazard to where a session can act on it, but it does not remove the hazard.

**Name a chain step's kind off the producer that actually ran**:
`review-<producer>`, then `integrate-review-<producer>`. Nothing derives the
kind, so this is the one place to be careful. For example, `--kind review-impl`
beside a `design` producer is an invocation that the verb accepts. It gets a
reviewer that reads for correctness, security and tests. That reviewer should
instead ask whether the ADRs, the decision records, are a minimum coherent set, and nothing downstream
detects the mismatch.

**Give every step of a composed shape the producer's bare stem as its whole
slug.** Add no `-review` or `-a` suffix, and no leading kind word. The kind
field beside it already says which step you are looking at, and the slug names
the artifact. Expect one consequence: a bare stem stops naming one leaf. So name
a specific step by its `<slug>-k<key>` handle or its key, in a reference that you
write and as a `leaf-insert` target. The CLI states what each verb does with an
ambiguous stem, so read `--help`.

**Diversity is the policy's, not the tree's.** A `review-*` or `research-b`
session may reach a different harness or model from its producer's. That
depends on what the owner's Ravel policy returns for the two kinds. Grove passes
the kind and never sees the command that comes back. So its task-tree driver
records nothing about how the producer ran, compares nothing, and warns about
nothing. Caller-owned policy wrappers can record selected provider evidence, and
comparison belongs to the owner policy.

The session that finishes the producer names its provider evidence on the review
(`references/retire.md`). A policy that enforces a provider rule compares
providers from that line. If the axis matters, inspect the owner's routes and
the caller-owned execution provenance before you pay for the second leaf. Ravel
has no inspect or run lookup verb. Legacy dispatch run references require
explicit handling by the caller.

## A series is built one pass at a time

**The series node and its first pass arrive together, by ordinary
decomposition.** A leaf whose subject has to be worked again is a leaf bigger
than one session, so it decomposes:

    grove-llm leaf-decompose <leaf-path> <stem>

That one call does three things:

- It turns the leaf into the series node.
- It moves the leaf's body in as the series brief.
- It grows the node's first child.

The series brief is where the declarations go. So write them into the leaf's
body before you decompose, or into the brief straight after. The first child is
**pass 1**. It inherits the decomposed leaf's kind unless `--kind` overrides it.
So hand it the first kind of the declared sequence.

Pass 1 is a leaf when it is cut. When the declared sequence has more than one kind, the
session that picks pass 1 decomposes it into the pass node, by the call above.
Every later pass decomposes in the same way, as the next paragraphs state. The
child that this decomposition grows is the first step of the pass. Each later
step goes beside it, under the pass node.

**Every later pass is cut by the last step of the pass before it**, as an
ordinary leaf under the series node:

    grove-llm leaf-add <series-node> <stem> --kind <the sequence's first kind>

The session that picks it decomposes it in turn, by the call above. The body
that it inherits as its brief is the one that the previous pass wrote. Only that
session knew what this pass must continue.

Read the live entries of the series node first. Where a live later sibling
already holds the next pass, cut nothing. No verb is added for any of this. The
node-making verb is the one that grove already has.

**A pass whose declared sequence is a single kind stays a leaf and gets no
directory**, because it never outgrows its one session. That is the node rule
holding, not an exception to it. Such a series is a run of sibling leaves under
the series node. It is still a series, because the declarations make it one,
not the directory depth. This has two consequences:

- Wherever a rule below says *the pass node*, read *the series node* for such a
  series.
- A chain and a pair also look like sibling leaves that share a stem. So only
  its brief identifies a series with no pass directories. That cost falls on the
  reader, not on you.

**A pass's steps are cut lazily, one at a time — but never conditionally.** The
last act of each step cuts the next step, unless a live later sibling beneath
the pass already holds it. Laziness here concerns only *when* the next body is
written, for the reason that this file gives above. The cutting session does
not judge *whether* to cut. The sequence was declared before pass 1, and a step
skipped on judgement withdraws that declaration quietly.

**A series' passes and steps take the series' bare stem.** The rule for the
steps of a composed shape already states this, and the reason is the same. The
kind says which step this is, and the position says which pass. Both are
already parsed. After any insert, a `pass-2` slug can sit at position `03`. Such
a slug is a second copy of a parsed field, and it is free to disagree with that
field.

**Sending work back inside a pass is not a new pass.** A step can meet a defect
that an earlier step of *this* pass owns. That step cuts a **correction run**:
new leaves for the steps that have to run again. It uses `leaf-add` to put them
under the pass node in step order. The reason is that `pick` cannot re-enter a
retired leaf, and no leaf state means *reopened*.

A pass is a repetition **the series declared in advance**, and a correction run
is a repetition **the finding session decided**. That is the test that tells
them apart. The session that applies the test already holds both halves. It
knows whether the repetition was written down before pass 1. It also knows
whether this session is the one that found the defect.

The pair partitions the repetitions that *this shape* represents, not every
repetition that a grove sees. A leaf that simply stays **live** across several
sessions is neither. Nothing was completed, and no new entry appears at all.

**The exit condition is evaluated by a pass's last step, and exit is the absence
of a cut.** That step checks the condition. Where the condition holds, the step
cuts no next pass. Then the series has no live leaf, and its node closes like
any other node. Nothing is marked. The existence of the next pass expresses
*another pass is needed*, so no fourth leaf outcome is wanted here.

**Reaching the cap escalates rather than exits, and the escalation is a write.**
A session that would cut pass `cap + 1` cuts nothing. It records what happened in
the series brief, and it says so. `brief-format.md` states what that entry
carries. The session still finishes its own step in the ordinary way, and it
retires and commits like any other leaf. The series stops, not this session.

A satisfied exit takes precedence. So a condition that holds at the last allowed
pass is an exit, and there is nothing to escalate.

## Where to place the next step of a review chain

`leaf-add` appends steps at the parent's next free position. So a step cut after
some unrelated leaf already exists goes *after* that leaf. A later `leaf-insert`
can also split a chain that was contiguous. Grove refuses none of it. It checks
no cross-leaf grammar, which would be a rule that relates one leaf to another.
`pick` is a walk and not a scheduler, and contiguity was never an enforced
unit.

**What the next step consumes** decides whether a gap
costs anything:

- **A `review-*` step re-derives, so `leaf-add` is right wherever it lands.** Its
  handoff is the producer's **stable handle**. The review's own body names that
  handle under `**Reviews:**`. Every task commit message names the work item by
  that handle. So the reviewer finds the producer's commit from the handle, and
  reads that diff against the current source. Nothing that the review consumes
  was written down early, so intervening work cannot make it stale. That is
  narrower than *free*. Some work can rewrite the reviewed artifact, its
  requirements or its recorded evidence. Then the reviewer must reconcile a
  historical diff with a tree that has moved. But the reconciliation is
  visible, and the reviewer does it deliberately.
- **An `integrate-review-*` step consumes, so a gap corrupts.** A review's
  findings are anchored to a commit and to `path:line` coordinates. The
  integrating session opens the working tree as it *then* stands. Any
  intervening edit to a cited file moves those lines, and the drift is
  **silent**. Nothing reports an error, and the finding simply points somewhere
  slightly wrong. Then the integrating session has to re-derive what the
  reviewer meant, from a codebase that the reviewer never saw.

So cut an integration **where `pick` reaches it next**. The condition is
mechanical and **directory-local**:

1. In the review's *own parent* directory, read the entries after the review's
   position.
2. Find **the first sibling entry after the review whose subtree still holds
   live work**. It can be a leaf file or a node directory, whichever comes
   first.

That entry is the target:

    grove-llm leaf-insert <target> <stem> --kind integrate-review-<producer>

That condition gets three things right, where "the first live leaf after it"
gets them wrong:

- **Terminal entries never block.** A later `DONE` or `ABANDONED` leaf, and **a
  node whose subtree is wholly terminal**, are stepped straight over. So is the
  driver's `finish` leaf, which `pick` skips while any ordinary work is live.
- **A later sibling *node* blocks as one entry, and the node is the target.**
  `pick` descends a node in place. So a live leaf anywhere beneath a later
  sibling node runs before anything appended after that node. Insert at the
  **sibling directory**, never the live leaf inside it. A descendant as the
  target inserts at the wrong level. It drops the integration inside a node
  whose brief does not charter it.
- **Nothing outside the directory can intervene.** The pre-order walk finishes
  the review's own directory before it visits any later sibling of an
  *ancestor*. That includes an integration just appended to the end of the
  directory. So live work in an outer sibling node is irrelevant. When no
  sibling entry blocks, plain `leaf-add` is exactly right.

## Why the placement rule has no exception

Adjacency is unconditional guidance. The reason is not that a departure is
forbidden, because grove enforces none of this. The reason is that nobody can
run the check that an exception would need. When a review cuts its integration,
the intervening leaf has not run. And grove makes no leaf's eventual file set
part of its contract. So a goal or a pointer list is no proof of what the leaf
will touch.

A session that departs anyway owns the drift.
