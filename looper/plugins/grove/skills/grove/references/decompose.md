## Choose the scope, then the shape

**Externalize work that belongs to the agreed outcome and needs another
session.** Before growing the tree, name the acceptance step the work will
complete or directly unblock, the present obstacle, and the finite handoff that
lets the dependent task proceed. Preparation, readers, maps and research earn
their place by that connection; a useful deliverable can be working behavior,
a document or a decision. More task files, cleaner wording and more reviews are
not evidence of progress by themselves.

Continue inline while work serves this leaf's stated goal and fits one focused,
low-context session. Work that needs another session becomes a precise leaf once
it passes that scope test. When the current item proves bigger, split it, finish
the first useful slice and leave its actual remainder live. Necessary preparation
and independently verifiable slices remain valid; explain their contribution to
acceptance. Decomposition stays lazy (constraint 4): grow the tree just-in-time,
at the genuine seam, never speculatively. Use `grove-llm leaf-add`, or
`leaf-insert` when work must sequence ahead of live leaves. Both require
`--kind` and neither guesses one.

Future improvements do not enlarge the grove merely because they are possible.
Record them for a later grove or the project's backlog, without creating a new
obligation here. Existing acceptance remains binding: changing a grove's scope
requires explicit human confirmation. Until it arrives, retain the original
acceptance and live remainder; never quietly drop an obligation or call
unproved work done. `grove-planning` owns how the bounded outcome and
proportionate acceptance are chosen.

**Repeated handoffs with unchanged acceptance require an acceptance attempt.**
Compare the work and evidence across handoffs, not their names, counts or depth.
If successive slices, prerequisites, readbacks or reviews keep handing off the
same acceptance work without advancing its evidence, stop delegating that
remainder. Keep the current task live and attempt its acceptance now within the
kind's remit: producers and integrations do necessary bounded repairs inline;
`review-*` sessions remain inspection-only and report findings. If an actual
prerequisite prevents the attempt, record the
concrete blocker, the evidence for it and the work needed to remove it; leave the
task live. A further split is justified only by that demonstrated unblock, with
its finite handoff, not by another restatement of the aggregate charter. If no
finite unblock can proceed without human input or an external action, use the
human-input handoff in `references/execute.md`: ask for the needed action or
decision, complete independent work, then yield the agent turn with the leaf
and interactive session open. Do not send the continuation signal while
awaiting required input; it would reselect the unchanged live task. If the
session must stop before the attempt or repair completes, record that state
honestly with the task live. This responds to stalled acceptance, not a numeric
limit on legitimate slices.

### Flat siblings are the default; a node must earn its context

Before growing the tree, choose between three placements:

1. **Inline work in the current leaf** when it serves that leaf's goal and fits
   one focused session. A checklist inside a task does not need child tasks.
   Prefer bounded subagents where the execution policy permits them; helper
   work does not itself require another leaf.
2. **Sibling leaves under the existing node** when the work needs separate
   sessions but shares that node's purpose and context. Sequence dependencies
   with sibling positions. Implementation steps, follow-up repairs and remaining
   acceptance work do not acquire a new scope merely by taking another session.
3. **A child node** only when several leaves share a distinct subgoal, a joint
   completion condition and new context that their other siblings do not need.
   State those three things in its brief before using `leaf-decompose`. Being too
   large for one session establishes a need for more leaves; it does not by
   itself establish a need for more depth.

For a flat split, keep the current leaf as the first slice and add or insert the
remaining siblings with their explicit kinds. Update their goals and done
criteria together: every original requirement must still have an owner, and any
aggregate acceptance condition belongs in the existing parent brief. Retire the
first slice only against its stated, narrowed criteria; the remaining work stays
live. If the existing parent cannot express that shared scope coherently, a new
node may be justified instead. Never mark unfinished aggregate work complete to
achieve a flatter shape.

Record a sentence explaining the chosen placement in the planning artifact or
task. Compare the new brief chain with the existing one: a new brief should add
useful context, not copy inherited requirements or demand that every session
reread completed work. Keep historical evidence at its durable source and point
to the material the next task actually needs. Preserve binding requirements when
moving them; shortening a brief is not permission to weaken its contract.

For example, a receipt implementation followed by a refusal fix and final
acceptance normally forms three siblings. Turning each remaining acceptance
step into another child node creates a continuation chain without adding scope.
A separate subsystem whose implementation, migration and acceptance share a
new contract can earn a node. A declared pass series follows the series rules
below; an unbounded chain of remaining-work nodes is not a series.

**Grove holds no list of kinds.** A kind is any well-formed token — lowercase
ASCII letters, digits and single dashes — and it names the `grove-<kind>` skill a
session of that kind loads, so the set is exactly the set of skills installed.
A token no skill exists for is written and, where the owner's policy routes
it, launched and reported by the session that could not load it. What that buys is the whole of `TASK-FORMAT.md`'s set
being the methodology's rather than the binary's; what it costs is that a typo'd
kind is caught when its leaf launches rather than at the verb.

Every grow verb is a working-tree change only; the enclosing task's commit folds
it in. What each verb *does* — what it moves, retitles, creates, gates and
prints — is the CLI's to state, so read `--help` rather than a transcription that
ages against the binary. What a cut leaf's name and body must look like, and what
a new node's charter must carry, are `TASK-FORMAT.md`'s and `BRIEF-FORMAT.md`'s.

## What a good child leaf looks like

A good child leaf is a **vertical slice**: it cuts a narrow but complete path
through everything its goal touches, rather than a horizontal layer that sits
dead until its siblings land. The test is independence — can this leaf's work be
demoed or verified on its own, without waiting on a sibling? A leaf that fails
that test needs its lines redrawn even if it still fits one session. This is a
second axis alongside *fits this session*, not a replacement for it.

<!-- adapted (paraphrased into grove's voice, not bundled verbatim) from
     mattpocock/skills@d574778f94cf620fcc8ce741584093bc650a61d3
     (skills/engineering/to-tickets/SKILL.md, the wide-refactor
     expand-contract exception) — MIT licensed; see
     LICENSES/mattpocock-skills.LICENSE. -->

**Wide refactors are the exception.** A mechanical change whose blast radius fans
across the whole codebase — rename a shared column, retype a symbol every caller
touches — breaks too many call sites at once for any vertical slice to land
green. Sequence it **expand → migrate → contract** instead, one leaf per stage,
added in order: a leaf that adds the new form beside the old so nothing breaks;
then a leaf per migration batch, sized by blast radius, each keeping CI green
because the old form still exists alongside the new; finally a leaf that deletes
the old form once no caller remains.

<!-- adapted (paraphrased into grove's voice, not bundled verbatim) from
     mattpocock/skills@d574778f94cf620fcc8ce741584093bc650a61d3
     (skills/engineering/wayfinder/SKILL.md, "Fog of war" / "Not yet
     specified") — MIT licensed; see LICENSES/mattpocock-skills.LICENSE. -->

## Work you can see coming but cannot yet shape

First apply the scope test above; precision alone does not make a future
improvement an obligation here. For work within scope, which of the two a dim
thought earns is the **fog-or-ticket test**: can you state
the question precisely *right now* — not whether you can answer it. A question
you can already phrase precisely earns a leaf immediately, even if it is blocked
and unanswerable today. One still too dim to phrase stays an **On the horizon**
note in the nearest brief (`BRIEF-FORMAT.md`) until a later session sharpens it
enough to graduate. There is no third option: laziness means a leaf either exists
or it does not, so a speculative leaf is the wrong shape for fog and the dim view
is otherwise simply lost.

## Checking the tree against its purpose

Two failures grow one sound-looking leaf at a time, so no single session sees
them: a **rabbit hole**, where the tree deepens on a sub-goal the root never
asked for, and **the perfect becoming the enemy of the good**, where gates and
repair cycles hold back a first usable version.

**When.** Not every session — only one that grows or closes structure: a
decomposition, the first step of a review chain, a node's close, a series'
next pass.

**What it compares.** The live tree under the node you are growing or closing,
and the output this leaf is about to plan, against the **root** brief's `Goal`
and `Done when`. Not against the parent brief alone: the parent may be the
drift.

**The signals.**

- *A rabbit hole:* depth or leaf count grows under a sub-goal that no brief
  between it and the root names as necessary; or a chain produces only more
  chain — leaves whose deliverable is the next leaf's charter rather than
  anything the root goal consumes.
- *The perfect over the good:* repeated review-and-repair cycles on work no
  consumer has used yet; or a gate ahead of the first usable version that the
  root brief does not require.

**Who acts.** A signal is not a verdict, and the session prunes, freezes and
reorders nothing on it (constraint 5; pruning is the human's,
`references/retire.md`). Finish and commit your own leaf, then hand the human a
framed trade-off as `references/execute.md` directs — continue, narrow, or
freeze scope and proceed — with the leaves, depths or cycles that tripped it
and the root-brief text they fail to trace to. AFK, that is a stop without the
completion signal. Only a signal you can point at in the tree earns the stop; a
hunch does not. The check is a read and writes nothing when nothing trips — one
that grows leaves or reviews of its own has become what it looks for.

## Commissioning prior-art research

A leaf whose design depends on lessons prior tools learned the hard way — and
that the current codebase cannot show — is under-served by grilling alone, which
would rediscover those failure modes from scratch. That is a **research leaf of
its own, cut ahead of the leaf that needs it**, when it passes the acceptance
connection above. Keep bounded lookups inline. The
signs: the leaf sits in an architectural neighbourhood with well-known prior art;
several downstream `requirements` / `design` leaves share one evidence base; or
the grilling surfaces *"has anyone tried this before, and what happened to
them?"* — that question is itself the signal. Place it *after* the design
questions are visible and *before* the leaves that need the answers.

**The research leaf's brief names the downstream questions**, leaf by leaf, so
the researcher does not have to guess what is load-bearing: name the audience by
subject rather than by position, list the concrete questions each downstream leaf
needs answered, and ask for the output to be structured around them. **Bias the
search** while you are there — *"what's already been tried"* produces broad,
shallow surveys, while *"what went wrong after years of real use"* produces
post-mortems, and naming the obvious candidate as the fallback to beat keeps the
survey off it.

## Choosing a composition shape

When more than one leaf serves *one* artifact — or one subject has to be worked
more than once — three shapes are the habitual answer, and each settles first
whether it gets a node directory. Two of them do not. A review chain and a
vendor pair are **flat siblings**: their shared artifact does not need a new
context boundary. A pass series **is** a node because its declared sequence,
exit condition and cap supply context shared by its passes. Apply the placement
test above to other compositions rather than deriving depth from session count.

**A review chain — `X` → `review-X` → `integrate-review-X` — is earned by a
load-bearing artifact**: a landed spec, a decomposition others will build on for
months, a subsystem. That is an orchestration boundary, and **artifact size and
vendor preference are not the test**. Classify ordinary verification and
independent adversarial review by `references/execute.md` before cutting one.
Another review round needs a concrete change or new evidence requiring
independent challenge; unchanged concerns and speculative polish do not earn a
round. This does not skip a declared series step or override its cap.

**A vendor pair — `research-a` → `research-b` → `combine-research` — is earned by
a question load-bearing enough to pay for two corpora.** One survey is one
vendor's corpus and one vendor's blind spots; one survey is also the default, and
two is a cost you argue yourself into.

**A pass series — a node whose children are its *passes* — is earned by work
that is to be done again over one subject, on a step sequence, a checkable exit
condition, a cap and a stated consequence at the cap**, all four written down
before the first pass runs. They live in the series node's brief and are
what make it a series rather than a node whose children happen to repeat;
`BRIEF-FORMAT.md` states what each may say. **Nothing in any name marks a
series, a pass or a step** — every entry is the one node species and the one leaf
species — so `pick`'s pre-order walk visits passes in pass order without being
taught anything, and `find .grove` shows, to a reader who has the sequence from
the brief, how many passes ran and which step each reached. The sequence, the
exit and the cap are what no arrangement of names can carry, which is why they
are declarations and not a shape.

## The chain and the pair are built in opposite ways

**A chain is lazy**, and each step is an ordinary `leaf-add` cut as the **last
act** of the session before it:

    grove-llm leaf-add <parent> <stem> --kind review-<producer>
    grove-llm leaf-add <parent> <stem> --kind integrate-review-<producer>

A producer cuts the first only once its artifact exists and it judges an
adversarial read necessary; a review cuts the second **only if it has findings
worth acting on**, using `references/integrate-review.md`'s acceptance and
material-risk threshold. A review that finds nothing creates nothing and simply
retires; optional improvements alone create no integration obligation either.
That empty session is what the laziness exists to remove, and deciding
against review is a normal outcome at either step.

**A pair is eager**: it lands in one call or not at all. There is no pair verb —
the ordinary add takes an **ordered list of kinds** and appends them as one unit,
at consecutive positions with consecutive keys:

    grove-llm leaf-add <parent> <stem> --kind research-a --kind research-b --kind combine-research

Cutting `research-b` lazily at the end of `research-a`'s session would let `b`
inherit `a`'s framing and corpus, destroying the independence the pair is run
for. Cutting the three as three separate `leaf-add` calls is the same failure
wearing a different hat: three calls are three chances to stop half way, and a
live prefix of a pair is indistinguishable from a deliberately hand-cut partial
one. One call, one unit, or nothing.

**The creating session writes the new leaf's body, and that is the payoff.**
Because the leaf is cut by the session that knows *why* it is needed, it can
carry the specific case its producer could not cover — strictly more than a
generic goal sentence a constructor could render from a stem and a kind. The
template you get is bare on purpose: a handle and empty sections, nothing to edit
around.

**An integration's body carries the review's handle, never its findings.** A
review that transcribes its finding list into the body it is cutting makes that
list the integration's charter, and `Done when` the same list restated as
obligations — so the integrating session has no structural place to reject a
finding, because rejecting one is rejecting its own charter. Write the handle and
let the integration read the findings from the review's own commit; that is the
handoff a `review-*` step already makes from its producer's handle, and it is the
one asymmetry that separates a triage from a work list. Note what this does
**not** fix: the finding list is still the reviewer's, so an integration still
cannot see a finding nobody wrote down. The rule moves the hazard to where a
session can act on it rather than removing it.

**Name a chain step's kind off the producer that actually ran** —
`review-<producer>`, then `integrate-review-<producer>`. Nothing derives it, so
this is the one place to be careful: `--kind review-impl` beside a `design`
producer is a perfectly valid invocation that buys a reviewer reading for
correctness, security and tests where it should be asking whether the ADRs are a
minimum coherent set, and nothing downstream detects the mismatch.

**Give every step of a composed shape the producer's bare stem as its whole
slug** — no `-review` or `-a` suffix, and no leading kind word. The kind field
beside it already says which step you are looking at, and the slug's job is to
name the artifact. One consequence to expect: a bare stem stops naming one leaf,
so name a specific step by its `<slug>-k<key>` handle or its key — in a reference
you write, and as a `leaf-insert` target. What each verb does with an ambiguous
stem is the CLI's to state; read `--help`.

**Diversity is the policy's, not the tree's.** Whether a `review-*` or
`research-b` session reaches a different harness or model from its producer's is
a property of what the owner's Ravel policy returns for the two
kinds. Grove passes the kind and never sees the command that comes back, so
its task-tree driver records nothing about how the producer ran, compares nothing, and warns about
nothing. Caller-owned policy wrappers can record selected provider evidence;
comparison belongs to the owner policy. The session
that finishes the producer names its provider evidence on the review
(`references/retire.md`),
and a policy that enforces a provider rule compares providers from that line. If
the axis matters, inspect the owner's routes and caller-owned execution
provenance before paying for the second leaf. Ravel has no inspect or run lookup
verb; legacy dispatch run references require explicit caller handling.

## A series is built one pass at a time

**The series node and its first pass arrive together, by ordinary
decomposition.** A leaf whose subject has to be worked again is a leaf bigger
than one session, so it decomposes:

    grove-llm leaf-decompose <leaf-path> <stem>

That one call turns the leaf into the series node, moves the leaf's body in as
the series brief — which is where the declarations go, so write them into
that body before you decompose, or into the brief straight after — and grows the
node's first child. That child is **pass 1**. It inherits the decomposed leaf's
kind unless `--kind` overrides it, so hand it the kind the declared sequence
starts with.

**Every later pass is cut by the last step of the pass before it**, as an
ordinary leaf under the series node:

    grove-llm leaf-add <series-node> <stem> --kind <the sequence's first kind>

The session that picks it decomposes it in turn, by the call above, and the body
it inherits as its brief is the one the previous pass wrote — the only
session that knew what this pass has to carry forward. Read the series node's
live entries first: where a live later sibling already holds the next pass, cut
nothing. No verb is added for any of this; the node-making verb is the one grove
already has.

**A pass whose declared sequence is a single kind stays a leaf and gets no
directory**, because it never outgrows its one session — the node rule holding
rather than an exception to it. Such a series is a run of sibling leaves under
the series node and is still a series, since what makes it one is the
declarations and not the directory depth. Two consequences. Wherever a rule
below says *the pass node*, read *the series node* for such a series. And
sibling leaves sharing a stem is also what a chain and a pair look like, so a
series with no pass directories is identifiable only from its brief — a cost
that falls on the reader rather than on you.

**A pass's steps are cut lazily, one at a time — but never conditionally.** Each
step's last act cuts the next, unless a live later sibling beneath the pass
already holds it. Laziness here is only about *when* the next body is written,
for the reason this file gives above; the *whether* is not the cutting session's
to judge, because the sequence was declared before pass 1 and a step skipped on
judgement is that declaration quietly withdrawn.

**A series' passes and steps take the series' bare stem**, by the rule already
stated for a composed shape's steps and for the same reason: the kind says which
step this is, the position says which pass, and both are already parsed. A
`pass-2` slug sitting at position `03` after any insert is a second copy of a
parsed field, free to disagree with it.

**Sending work back inside a pass is not a new pass.** A step that meets a defect
an earlier step of *this* pass owns cuts a **correction run**: new leaves for the
steps that have to run again, `leaf-add`ed under the pass node in step order,
because `pick` cannot re-enter a retired leaf and no leaf state means *reopened*.
A pass is a repetition **the series declared in advance**; a correction run is a
repetition **the finding session decided**. That is the test that tells them
apart, and the session applying it holds both halves already: whether the
repetition was written down before pass 1, and whether this session is the one
that found the defect. The pair partitions the repetitions *this shape*
represents and not every repetition a grove sees — a leaf that simply stays
**live** across several sessions is neither, because nothing was completed and no
new entry appears at all.

**The exit condition is evaluated by a pass's last step, and exit is the absence
of a cut.** That step checks the condition; where it holds it cuts no next pass,
the series is left with no live leaf, and its node closes like any other. Nothing
is marked — *another pass is needed* is expressed by the next pass existing,
which is why no fourth leaf outcome is wanted here.

**Reaching the cap escalates rather than exits, and the escalation is a write.**
A session that would cut pass `cap + 1` cuts nothing, records what happened in
the series brief — `BRIEF-FORMAT.md` states what that entry carries — and
says so. It still finishes its own step in the ordinary way, retiring and
committing like any other leaf: what stops is the series, not this session. A
satisfied exit takes precedence, so a condition that holds at the last allowed
pass is an exit and there is nothing to escalate.

## Which hop a gap costs

Steps are appended at the parent's next free position, so a step cut after some
unrelated leaf already exists lands *after* that leaf, and a later `leaf-insert`
can split a chain that was contiguous. Grove refuses none of it — it validates no
cross-leaf grammar, `pick` is a walk and not a scheduler, and contiguity was
never an enforced unit. What decides whether a gap costs anything is **what the
next step consumes**:

- **A `review-*` step re-derives, so `leaf-add` is right wherever it lands.** Its
  handoff is the producer's **stable handle**: the review's own body names it
  under `**Reviews:**`, every task commit message names the work item by that
  handle, so the reviewer finds the producer's commit from the handle and reads
  that diff against the current source. Nothing it consumes had been written down
  for intervening work to stale. That is narrower than *free* — work that rewrote
  the reviewed artifact, its requirements, or its recorded evidence leaves the
  reviewer reconciling a historical diff with a tree that has moved — but the
  reconciliation is visible, and the reviewer performs it deliberately.
- **An `integrate-review-*` step consumes, so a gap corrupts.** A review's
  findings are anchored to a commit and to `path:line` coordinates, and the
  integrating session opens the working tree as it *then* stands. Any intervening
  edit to a cited file moves those lines, and the drift is **silent**: nothing
  errors, the finding simply points somewhere slightly wrong, and the integrating
  session has to re-derive what the reviewer meant from a codebase the reviewer
  never saw.

So an integration is cut **where `pick` reaches it next**, and the condition is
mechanical and **directory-local**. Read the review's *own parent* directory at
the entries after the review's position, and find **the first sibling entry after
the review whose subtree still holds live work** — leaf file or node directory,
whichever comes first. That entry is the target:

    grove-llm leaf-insert <target> <stem> --kind integrate-review-<producer>

Three things that condition gets right where "the first live leaf after it" does
not:

- **Terminal entries never block.** A later `DONE` or `ABANDONED` leaf, and **a
  node whose subtree is wholly terminal**, are stepped straight over; so is the
  driver's `finish` sentinel, which is skipped while any ordinary work is live.
- **A later sibling *node* blocks as one entry, and the node is the target.**
  `pick` descends a node in place, so a live leaf anywhere beneath a later
  sibling node runs before anything appended after that node. Insert at the
  **sibling directory**, never the live leaf inside it — targeting the descendant
  inserts at the wrong level, dropping the integration inside a node whose brief
  does not charter it.
- **Nothing outside the directory can intervene.** Pre-order finishes the
  review's own directory — including an integration just appended to its end —
  before it visits any later sibling of an *ancestor*. So live work in an outer
  sibling node is irrelevant, and when no sibling entry blocks, plain `leaf-add`
  is exactly right.

## Why there is no exception to check

Adjacency is unconditional guidance, not because departing is forbidden — grove
enforces none of this — but because the check an exception would need cannot be
performed: at the moment a review cuts its integration the intervening leaf has
not run, and grove makes no leaf's eventual file set part of its contract, so a
goal or pointer list is not proof of what it will touch. A session that departs
anyway owns the drift.
