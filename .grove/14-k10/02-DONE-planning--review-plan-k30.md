# review-plan-k30

## Goal

Cut the leaves of the corpus review under this node, from the method that
`review-method-k29` settled.

## Context

- The running log of `review-method-k29`.
- The node brief `corpus-review-k10` states the joint completion condition.
- The running log of `grove-move-k54` settled the corpus: every skill under
  `skills/` except `decomposition-design`. The second merge stage lands before
  this leaf.

## Done when

- The node holds leaves, in order, that review every skill of the corpus and
  run the agreed screen. The writing pack comes first.
- A leaf writes the shared instructions of the clarity reviewer before the
  first cleanup, and an adversarial review challenges them.
- One requirements leaf for each skill folder decides its proposals with the
  owner. There are six: `looper`, `requirements`, `engineering`, `research`,
  `writing` and `design`.
- Leaves change the skill form for the two hook checks of issue 8, through a
  design, its review and the owner's agreement.
- A last leaf extracts the clarity reviewer into a purpose-built kind.
- A leaf records the findings on TestAnyware, superpowers and Quint for a later
  stage, without edits.
- Each leaf names the skills and the comparisons that it covers.

## Decisions (running log)

**The working increments are the six skill folders.** This is the session's
judgement. The cleanup, the sitting and the application of one folder leave
every skill working. So each folder is one working increment. The root brief
keeps every increment in this grove, so each folder becomes a node, not a
grove.

Each node has a subgoal: the folder's skills are reviewed, decided and
applied. Its leaves share one completion condition: the owner decided the
folder's proposals in one sitting, and a leaf applied the approved changes.
They also share context that other leaves do not need. That context is the
folder's snapshot commit, its conformance manifest, its licences and its
record directory.

**The folders run in this order: writing, requirements, research,
engineering, looper, design.** Writing comes first by the owner's decision in
`review-method-k29`. Requirements, research and engineering follow in the
order that the method recommended, and the owner did not change it. The
looper folder comes before the design folder for one reason. Its design leaf
moves four rules out of Grove's core skills. When the receiving skill is in
the design folder, the design folder's cleanup and sitting then cover the
rules in their new place.

**The hook checks follow the writing folder.** The writing sitting decides
the hook proposals of Linkuistics/Ravel#8. A node then designs the change of
the skill form, implements it and builds the two checks. It comes before the
requirements sitting, so the later sittings have the check of the question
dialog.

**The screen runs after the engineering folder.** The four screened skills
are in the writing and engineering folders. The looper and design reviews do
not change them. At that point the Grove spine is still unchanged, as the
draft stage's variants require.

**A leaf writes the screen's tasks, fixtures and criteria.** The method says
that the planning leaf writes them and freezes them before the first session.
This session gives that work to the leaf `screen-fixtures`. Eight tasks with
fixtures and binary criteria are a session's work of their own.

That leaf freezes them before the first cleanup of a screened skill, which is
earlier than the method requires. So no criterion can follow the simplified
text. The owner can reverse this placement.

**A cleanup leaf covers about 6,000 words of markdown at most.** A large skill
splits by file. `technical-communication` splits into two leaves, Grove's
spine into four, and `model-led-development` into two. Small skills of one
family share a leaf. That gives 17 cleanup leaves. A leaf that covers part of
a skill writes that part of the skill's record.

**Each cleanup leaf inserts its review before the sitting.** `leaf-add` would
append the review after the sitting and the application. So the cleanup leaf
cuts its review with `leaf-insert` on the next sibling entry. The integration
follows the usual rule of the first live sibling entry.

**The corpus-review brief holds the shared protocol.** Every cleanup, review,
sitting and application leaf reads that brief. Each leaf then names only its
skills, its snapshot commit and its comparisons.

**Records and proposals live in each folder's documentation.** A record of
intended semantics is `skills/<folder>/docs/semantics/<skill>.md`. The
folder's proposals are `skills/<folder>/docs/semantics/proposals.md`. The
method puts the records beside the pack's specs. The writing and design
folders already have `docs/`, and the other four gain it.

**Each sitting receives the proposals of Linkuistics/Ravel#8 for its
folder.** The writing sitting receives the suggestions for the writing rules
and all four hook suggestions. The requirements sitting receives the
rehearsal before a question. The design leaf of the rule move assigns the
four suggestions for Grove's core to the sitting of the receiving folder.

**The findings on TestAnyware, superpowers and Quint are a solo survey.** A
`research-a` leaf reads those skills against the settled rules and writes its
findings. It edits none of them.

**The tree passes the check against the root brief.** This is the session's
finding. Each node and leaf traces to a condition of the root brief: the
corpus review, issue 8, the clarity reviewer or the tests. No chain produces
only more chain.

**This plan gets an adversarial review.** This is the session's judgement.
About 40 leaves build on this cut for many sessions. The plan also makes
judgements that the owner did not make. They are the order after the writing
folder, the leaf sizes, the placement of the reviews and the owner of the
screen's fixtures. So a `review-planning` leaf follows this one.
