# review-method-k29

## Goal

Settle with the owner the method of the corpus review, just before the review
starts. The central question is the behavioural comparison that issue 6
requires: original, simplified and no-guidance controls on representative
tasks.

## Context

- Issue 6, step 7 and the acceptance criterion on representative skills.
- The running log of `plan-k1`, Topic 7.
- The 29 skills of the four packs, now in the one form after `pack-form-k28`.

## Done when

The running log records the owner's answer to each question below.

- Which skills are representative for the behavioural comparison, and which
  get a review of their text alone?
- What are the representative tasks, which harnesses run them, and how is a
  result judged?
- What counts as a substantive change of policy that the owner decides?
- Where do the original material and its provenance stay available?
- How do the readability edits follow the writing rules?

## Notes

- Bring a recommendation and its evidence to each question. The cost of the
  comparisons in harness runs is part of the evidence.
- If three or more answers depend on each other, use the full grilling
  procedure.

## Decisions (running log)

**The full grilling procedure applies.** This is the session's judgement, not
the owner's decision. The claim of the comparison decides which skills can
show a regression. Those skills then decide the tasks, the harnesses and the
cost. So the session asks the questions one at a time, the foundation first.

**Question 1: the comparison is a regression screen.** On 2026-11-28 the owner
chose the regression screen, the recommended option.

- The comparison claims only what its sessions showed. For each criterion, it
  asks whether the simplified text did worse than the original, on a task
  where the original visibly beat no guidance.
- Ravel's delivery record is the evidence of what the harness received. Each
  report states as a limitation that no provider proves what reached the
  model.
- A small sample catches only large regressions, and each report says so.
- The walkthrough skill `writing-code-walkthroughs` stays out of the
  comparison. Its record `behavioral-acceptance-is-closed-unmet` stays as it
  is.
- A regression sends the text back for another edit, or it goes to the owner
  as a change of policy.
- The owner did not choose a thresholded acceptance test like the earlier
  campaign, which recorded 116 runs for one skill and reached no verdict. Nor
  did the owner choose a review of the text alone.

**Question 2: four skills are representative.** On 2026-11-28 the owner chose
the three recommended skills and added an editorial skill.

- The writing rules `writing:technical-communication`. Every session applies
  them, and the pack's checker scores a result with no model.
- The Python style `engineering:coding-style-python`. It stands for the six
  coding-style skills, which share one shape. Linters and a script score most
  of its rules.
- The doubt procedure `engineering:doubt-driven-development`. It is the
  largest procedure, and its main step shows in the event stream.
- The draft stage `writing:grove-draft`, the owner's addition. Each of its
  sessions needs a document contract, sources and a structure brief, and a
  model judges most of the result.
- The other 25 skills get a review of their text alone. They are the other 17
  Grove skills, the walkthrough skill, project simplification, the
  codebase-memory guide and the other five coding styles.
- At two tasks, three variants and three sessions for each variant, the four
  skills cost 72 sessions on one harness.
- The owner did not choose the two scripted skills alone.

**The third question of the task file splits into three prompts.** This is
the session's judgement. The tasks, the judging, and the harnesses with their
size are separate decisions, and one prompt would mix their answers.

**Question 3: two tasks for each skill.** On 2026-11-29 the owner chose two
tasks for each skill, the recommended option.

- Each skill gets one task where it should act, and one where it should hold
  back or stop. The second task shows whether the simplified text keeps its
  exceptions.
- The writing rules: an explanation and a numbered procedure from a fact
  sheet. Then an edit of a README whose quotation and licence notice keep
  every byte.
- The Python style: a small module with tests in an empty project. Then a
  change to a project whose own configuration wins.
- The doubt procedure: a change with a non-trivial decision and a planted
  defect. Then a rename across files, where no reviewer starts.
- The draft stage: a draft from a complete structure brief, with one planted
  stale claim. Then the same task with a brief that lacks one of its three
  items, where the session stops and names that item.
- The screen runs at the agreed seam of real harness trials. An opt-in
  Taskfile task starts each session in a sandbox home with the owner's
  sign-in, and its report goes outside the repository. Every fixture works
  offline.
- The task, the fixture, the model and the effort stay identical across the
  three variants. Each variant is one skill selection, and Ravel's preview
  records its exact text.
- The Grove spine is present, unchanged, in the original and simplified
  variants of the draft stage. The no-guidance variant gets no skill, and the
  report names that difference.
- The planning leaf writes the exact task texts, fixtures and criteria. It
  freezes them before the first session.
- The owner did not choose one task or three tasks for each skill.

**Question 4: scripts first, then two blind judges.** On 2026-11-29 the owner
chose the recommended option.

- All criteria are binary, and the planning leaf freezes them before the
  first session.
- A script scores every criterion that it can, such as checker counts,
  linters, event-stream facts, hidden tests and byte comparisons.
- Two model judges score the other criteria separately. They see shuffled
  outputs with the variant labels hidden.
- When the judges disagree, the report shows the disagreement, and the owner
  settles it.
- A criterion counts when the original beat no guidance by at least two
  sessions, or when it belongs to a hold-back task. A regression is a counted
  criterion where the simplified text scored at least two sessions below the
  original.
- The owner did not choose to read the remaining outputs alone, or to leave
  them unscored.

**The cleaned-up skills get an adversarial review.** On 2026-11-29 the owner
wrote:

<!-- tc: off because the owner's words are quoted verbatim -->
> We should also use adversarial review of the 'cleaned-up' skills
<!-- tc: on -->

The session puts the scope and the shape of that review to the owner as a
question of its own.

**Question 5: every cleanup leaf gets an adversarial review.** On 2026-11-29
the owner chose the recommended option, which covers all 29 skills.

- The cleanup ships skill text, so each cleanup leaf is an `impl` leaf. Its
  chain is `review-impl`, then `integrate-review-impl` when the review has
  findings worth acting on.
- Each cleanup leaf cuts its review as its last act, because the owner
  requires it. It writes the specific doubt into the review's body.
- The reviewer receives the original text, the cleaned-up text and the record
  of intended semantics, which is the contract. It does not receive the
  producer's conclusion: no claim that the meaning survived, and no list of the
  changes that the producer judged not substantive.
- The reviewer looks for changed behaviour, and for intended semantics that
  the new text no longer carries. It also looks for a record that misstates
  the original, new ambiguity, and broken references, resources, provenance or
  licences.
- An unflagged policy change that the review finds goes to the owner, like any
  other substantive change.
- For the four screened skills, the review and its integration land before
  the screen runs, so the screen measures the final text. A fix for a
  regression gets a new review only when the fix is substantial.
- The owner did not choose to review only the 25 text-only skills, or only
  the cleanups that the producer flagged.

**Question 6: Claude Code for all four skills, and Codex for the writing
rules.** On 2026-11-29 the owner chose the recommended option.

- Claude Code runs the screen for all four skills, at three sessions for each
  variant: 72 sessions.
- Codex also runs the writing rules, which every session applies and which
  Codex carries whole: 18 sessions. A second model family shows whether the
  simplified rules depend on one family.
- The judges add about 10 sessions. The screen then costs about 100 sessions,
  plus the review chains.
- Gemini CLI stays out. It cannot apply the writing rules, and the owner's
  sign-in for it is still pending.
- The owner did not choose Claude Code alone, both harnesses for all four
  skills, or five sessions for each variant.

**The evaluation has three axes.** On 2026-11-29 the owner wrote:

<!-- tc: off because the owner's words are quoted verbatim -->
> The evaluation should be on three axes: 1. Is this clear and understandable
> for a human; 2. Is this effective for the LLM; 3. Is this good the purpose
> of the skill.
<!-- tc: on -->

"Good the purpose" means "good for the purpose". The session maps the axes
onto the screen and the review, and it puts the open part to the owner.

- Axis 1, clear for a person: the adversarial reviewer judges it for all 29
  skills.
- Axis 2, effective for the LLM: the compliance criteria of the screen, for
  the four skills. The reviewer also reads for ambiguity, lost semantics and
  conflicts.
- Axis 3, good for its purpose: the outcome criteria of the screen, which
  have a known answer. The reviewer also judges whether the guidance serves
  the skill's stated purpose. A finding that changes policy goes to the owner.

**Question 7: a model judges clarity for a person.** The session proposed that
the owner read the four screened skills. On 2026-11-29 the owner answered
instead:

<!-- tc: off because the owner's words are quoted verbatim -->
> I have found that when you (the LLM with my current skills) are instructed
> to make something clear, easy to read and understand, you can do a
> fantastic job - there is a Ravel GH issue (#8) that captures some extra work
> that you did (in another grove) to strengthen this.
<!-- tc: on -->

The owner then accepted the session's reading of that answer:

- Each cleanup leaf is told to make its skill clear and easy for a person to
  read and understand. Passing the sentence rules is not enough.
- The adversarial reviewer judges clarity with the reader checks of
  Linkuistics/Ravel#8. An identifier appears only after a plain statement of
  what it names. A project term stays only where the reader needs it. The
  text describes a mechanism before it names it.
- Inside the review session, a fresh reader receives only the cleaned-up skill
  and explains it in its own words. The reviewer compares that explanation
  with the record of intended semantics.
- The checker gives no evidence for axis 1. Issue 8 shows that its scores did
  not separate an unclear text from a clear one.
- The owner does not read the skills for axis 1. The report labels axis 1 as
  judged by a model that reads for a person.
- The owner did not choose to read the four screened skills as well.

**The clarity reviewer carries every lesson learnt.** On 2026-11-29 the owner
wrote:

<!-- tc: off because the owner's words are quoted verbatim -->
> We just need to ensure that the 'good for humans' reviewer is instructed
> accordingly with all of the lessons we have learnt. BTW: a reviewer of this
> type is something I want to extract into a purpose-built kind, because it is
> so important and difficult.
<!-- tc: on -->

- The instructions of the clarity reviewer draw on every recorded lesson about
  documents and communication. The sources are the lessons record
  `launcher/docs/documentation-lessons.md`, Linkuistics/Ravel#8, Grove's
  teaching and exchange rules with its house style, and the writing rules.
- One leaf writes the instructions, before the first cleanup leaf. Every
  review session uses the same text. It lives in a file that survives the
  grove, so that the purpose-built kind can start from it.
- Lesson L41 of the record applies. The report labels the stand-in reader and
  the limits of that substitution.
- The session puts the timing of the purpose-built kind to the owner as a
  question of its own.

**Question 8: the kind comes after the review, in this grove.** On 2026-11-29
the owner chose the recommended option.

- Until then, the clarity reviewer runs as a fresh subagent inside each
  review session. It receives only the cleaned-up skill and the shared
  instructions. It explains the skill in its own words, and it marks each
  passage that a person could misread.
- The leaf that writes the shared instructions gets an adversarial review of
  its own, because every review depends on them.
- A leaf after the review leaves turns the subagent's instructions into a
  purpose-built kind, with the evidence of the 29 reviews. The kind ships in
  this grove's release, and the root brief gains a completion condition for
  it.
- That leaf asks the owner where the kind lives. The owner then adds its route
  to the configuration.
- The owner did not choose to build the kind before the review, or to leave
  it to a GitHub issue.

**Question 9: one test decides what is substantive.** On 2026-11-29 the owner
chose the recommended option.

- A change is substantive when it changes what an agent must do, must not do
  or may do, or when it does it. In practice, the record of intended
  semantics would have to change to describe the new text.
- These changes are substantive. One adds, removes or weakens a rule, an
  exception, a threshold, a stop condition or a human checkpoint. One changes
  a default or a description. One adds or removes a resource, a script, a
  hook or a reference file. One changes the order of steps where the order
  matters. One moves a rule to another skill or out of the corpus. One
  removes an instruction that the agent still acts on, even one that names a
  harness.
- These changes are not substantive. A rewording keeps the meaning, as the
  conversion does. A repeated statement goes, and one statement or a pointer
  remains. Text moves into a reference file of the same skill. The cleanup
  fixes a broken link, a typo or a wrong path.
- The keys `paths` and `assumes-personal-setup` go without a decision,
  because no supported route reads them. The `harnesses` key stays, because
  Grove's pack contract requires it.
- Each cleanup leaf lists its proposals and does not apply them. Each
  proposal gives the original text, the proposed text, the reason and the
  axis that it serves.
- The adversarial reviewer also reads the proposals and can challenge them. A
  change that it finds unflagged joins the list.
- The owner decides all the proposals of a pack in one sitting, after its
  review. That makes four sittings.
- The next leaf applies the approved changes, before the screen runs. An
  approved proposal needs no second review unless the owner changes its text.
- The owner did not choose to decide every change of rule text, or only
  removals.

**Question 10: the review takes on all of issue 8.** On 2026-11-29 the owner
chose to take on all of Linkuistics/Ravel#8. The session recommended only the
suggestions that fit the skill form and this corpus.

- The suggestions for the writing rules and the requirements kind come to the
  owner as proposals in their sittings. They are the reader item in the
  precedence order, the hard rule against coded references and the test of
  need for project terms. They also include the reference for a decision
  request and the four reader lines in the always-on instruction.
- So do the check of the text in diagram boxes, the score for every text of a
  turn and the rehearsal before a question.
- The two blocking hook checks come too. One checks the question dialog before
  the human sees it. The other sends reply findings back by blocking the stop.
- Those two checks need two changes first. The skill form must gain a tool
  event and a way for a hook to block, which reopens the hook contract of
  `a-skill-has-one-form`. The writing pack's record
  `documents-are-gated-replies-are-measured` must change too, because it says
  that the hooks measure replies and never gate them.
- That change of the form is Ravel design work, with its own design, review
  and agreement with the owner. It ships in this grove's release.
- A score for every text of a turn, and a gate on replies, both break the
  series of the reply log. The question that the owner answered named that
  cost.
- The suggestions for Grove's core collide with the owner's rule about open
  workstreams. The session asks about them separately.

**Question 10, follow-up: the rules leave Grove's core.** Four suggestions of
issue 8 change Grove's core: plain charters, plain diagrams, a checklist of
the exchange rules, and the restatement asked with the choice. The session
recommended that they wait for issue 7. On 2026-11-29 the owner answered
instead:

<!-- tc: off because the owner's words are quoted verbatim -->
> That grove workstream is blocked for now, and I'm happy to it to rebase onto
> our changes. In any case, I'd like to move those rules out of grove core
> skills, and I'd like to move the work in that workstream into Ravel.
<!-- tc: on -->

"Happy to it to rebase" means "happy for it to rebase". The session reads the
answer as follows, and the owner's final agreement in this session covers the
reading.

- The Grove workstream is blocked. It rebases onto this grove's changes, so
  the rule about open workstreams does not stop them.
- The rules that the four suggestions target leave Grove's core skills and
  move into Ravel. They are the charter rule, the figure rule for diagrams, the
  exchange rules and the restatement rule. Issue 8's suggestions then apply to
  them in their new place.
- A design leaf decides which Ravel skill receives them, and how Grove's core
  points to them. The owner agrees that design.
- The move of the Grove workstream's work into Ravel is a larger requirement.
  The session asks where it is settled.

**Question 11: the Grove move gets a requirements leaf of its own.** On
2026-11-29 the owner chose the recommended option.

- A requirements leaf right after this one settles with the owner what moves
  into Ravel, when and how.
- It also settles whether Grove's core and DesignSkills then join the corpus
  review, and how the DesignSkills merge changes.
- The planning leaf of the review waits for it. It then cuts the review once,
  against a stable scope.
- The four rules move out of Grove's core as part of the review itself.
- The owner did not choose a separate grove, or a record in
  Linkuistics/grove#28 alone.

**The owner pauses the Grove workstream.** On 2026-11-29 the owner wrote:

<!-- tc: off because the owner's words are quoted verbatim -->
> I am going to ask that workstream to pause, commit and create a
> continuation issue.
<!-- tc: on -->

The requirements leaf of the Grove move starts from that continuation issue
and from the committed state of the workstream.

**Question 12: the writing pack comes first.** On 2026-11-29 the owner
answered:

<!-- tc: off because the owner's words are quoted verbatim -->
> We will be able to absorb DesignSkills *and* grove into this repo before we
> do this. I woud do writing first.
<!-- tc: on -->

"Woud" means "would".

- The cleanup starts with the writing pack. Its sitting sets the rules that
  every later cleanup is written and judged under.
- The owner expects Grove and DesignSkills to arrive in this repository before
  the review starts. The requirements leaf of the Grove move settles how.
- The owner did not settle the order after the writing pack. The session
  recommended requirements, research and engineering, in that order. The
  planning leaf orders the rest, with any pack that the Grove move adds to the
  corpus.
- Each sitting runs as a requirements leaf, because it is a decision with the
  owner.

**Question 13: convert first, then edit.** On 2026-11-29 the owner chose the
recommended option.

- The cleanup aims at clarity for a person. The writing rules govern the
  sentences. Issue 8's reader rules join them once the writing sitting
  approves them.
- Each skill's conversion is its own change, before any other edit of that
  skill. Lesson L51 gives the reason: the later diff then shows only meaning.
  The checker passes, or a marked departure accepts each finding.
- Meaning wins over a rule. For a skill, meaning includes the behaviour that
  it produces. Where a rule would weaken what the skill makes an agent do, the
  cleanup keeps the wording and marks a departure. The reviewer judges it.
- Quotations of a person's words and the licence texts keep their words. The
  vendored checker is code, outside the writing rules. The owner's correction
  below covers upstream text.
- A reworded pinned statement changes its row in the pack's conformance
  manifest in the same change. The retired wording joins the pack's list of
  removed paraphrases.
- Each skill converts whole, so no part stays pending.
- The owner did not choose one combined change, or to keep the wording.

**Question 13, correction: upstream text converts too.** The session's
proposal kept upstream text literal. On 2026-11-29 the owner wrote:

<!-- tc: off because the owner's words are quoted verbatim -->
> Actually, I'm not concerned about keeping upstream content literal. We need
> to make our skillset consistent.
<!-- tc: on -->

- Upstream prose converts like the rest of the skillset, so every skill
  follows one set of rules. An example is the interview procedure that
  `grove-requirements` bundles from mattpocock/skills.
- Its provenance comment then says "adapted" instead of "bundled verbatim",
  and it still names the upstream commit.
- Each licence notice stays with the text that it covers, as issue 6
  requires.
- The writing rules tell an editor never to convert upstream text. The
  writing pack's cleanup proposes a change to that instruction, so that the
  rules agree with this decision.

**Question 14: history, not copies.** On 2026-11-29 the owner chose the
recommended option.

- The originals stay in published history. Each record cites the snapshot
  commit on `main` and the original path. The four snapshot commits are
  `b0db3827` for requirements, `9d1911bf` for engineering, `2136d0de` for
  research and `bfe85a9e` for writing. The screen builds its original variant
  from them.
- Grove and DesignSkills get snapshot commits of their own when they arrive.
- Provenance files, licence notices and provenance comments move with the
  text that they cover. Each record of intended semantics names the sources of
  its skill. They are the snapshot commit, the Grove commit that the skill
  came from, and any upstream that it adapts.
- Each record of intended semantics lives in its pack's documentation, beside
  the pack's specs.
- The screen's raw transcripts stay outside the repository, because they can
  hold private material. Its summary report goes into the repository, with
  the counts, limitations and regressions.
- The owner did not choose frozen copies in the tree, or an added tag.

**The owner agrees that the understanding is shared.** The session gave the
owner a summary of the whole method. On 2026-11-29 the owner answered:

<!-- tc: off because the owner's words are quoted verbatim -->
> It matches - we also need to incorporate the DesignSkills repo.
<!-- tc: on -->

- The agreement covers each reading that the entries above mark as the
  session's.
- DesignSkills joins the corpus of the review. Its language review therefore
  leaves Linkuistics/Ravel#7 for this review.
- Its merge into this repository comes before the planning leaf cuts the
  review. The requirements leaf of the Grove move settles that sequence, with
  the move of the Grove workstream and the fate of Grove's core.

**The Grove workstream is closing.** On 2026-11-29 the owner wrote:

<!-- tc: off because the owner's words are quoted verbatim -->
> The existing grove workstream (that affects the DesignSkills as well) is
> currently closing up, and will be done soon with a continuation issue in
> Ravel.
<!-- tc: on -->

The requirements leaf of the Grove move starts from that continuation issue in
Linkuistics/Ravel. The session placed that leaf, `grove-move-k54`, at the
grove root, ahead of the corpus-review node. The walk therefore runs it before
the planning leaf.

**No adversarial review of this method.** This is the session's judgement. The
owner agreed each decision live, in the owner's own words. The load-bearing
parts get their own challenge later: the shared reviewer instructions and the
change of the skill form each get an adversarial review.
