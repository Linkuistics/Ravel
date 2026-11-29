# grove-move-k54

## Goal

Settle with the owner how the work of the Grove workstream, Grove's core and
DesignSkills move into the Ravel repository. This happens before the planning
leaf `review-plan-k30` cuts the corpus review.

## Context

- The running log of `review-method-k29`, from question 10 onwards. It holds
  the owner's words on the Grove workstream, Grove's core and DesignSkills.
- The continuation issue in Linkuistics/Ravel that the closing Grove workstream
  writes, and that workstream's final commit.
- Linkuistics/grove#28, which plans the merge of Grove into one repository.
- The leaf `design-skills-merge-k11`. It still waits for Grove's leaf
  `relocate-decomposition-design-k1028`.
- The decision record `the-product-components-are-peers`, which places each
  component of the product.

## Done when

The running log records the owner's answer to each question below.

- What moves into Ravel: Grove's code, its core skills, its open work and
  DesignSkills. Where does each part live in the product's layout?
- When each part moves. The owner expects Grove and DesignSkills in this
  repository before the corpus review starts.
- Whether Grove's core joins the corpus of the review. DesignSkills joins it,
  by the owner's decision of 2026-11-29.
- How the leaf `design-skills-merge-k11` changes, and where it sits in the
  tree.
- How Grove's history, releases, formula and installed users move, with
  migration notes.

## Notes

- On 2026-11-29 the owner wrote:

  <!-- tc: off because the owner's words are quoted verbatim -->
  > In any case, I'd like to move those rules out of grove core skills, and
  > I'd like to move the work in that workstream into Ravel.
  <!-- tc: on -->

- If the Grove workstream has not finished, or its continuation issue does not
  exist yet, ask the owner before you plan the move.
- The corpus review moves four rules out of Grove's core: the charter rule,
  the figure rule, the exchange rules and the restatement rule. That work
  belongs to the review, not to this leaf.
- Bring a recommendation and its evidence to each question. If three or more
  answers depend on each other, use the full grilling procedure.

## Decisions (running log)

**The move can be planned.** This is the session's finding, not the owner's
decision. The notes above name two conditions, and both hold.

- The Grove workstream finished on 2026-11-29. Its last commit, `7942148a`,
  abandoned its four open leaves, among them
  `relocate-decomposition-design-k1028`. That commit stays local, at the
  bookmark `improve-initial-design-decomposition-skill`.
- Its continuation issue exists: Linkuistics/Ravel#9.
- The commit `13cb9094` then put a compressed copy of the workstream's work on
  Grove's `main`, without the trial evidence. GitHub holds that commit.
- A release commit for Grove v22.15.0 followed on `main` at 15:40. This
  session read Grove and DesignSkills and changed nothing in either.
- Issue 9 forbids anyone to show the owner trial results before the blind
  review ends. This session read no trial evidence.

**The full grilling procedure applies.** This is the session's judgement, not
the owner's decision. What moves decides when it moves. Both decide whether
Grove's core joins the corpus, how the DesignSkills leaf changes and how the
releases change. So the session asks one question at a time, the foundation
first.

**What the owner's words already settle.** This is the session's reading, and
the owner's final agreement in this session covers it.

- All of Grove's `main` moves into Ravel: its programs, core skills, documents
  and tools. In `review-method-k29` the owner wrote that DesignSkills "*and*
  grove" arrive before the review. Linkuistics/grove#28 also asks for one
  repository.
- DesignSkills arrives in `packs/design/` on the terms of `merge-terms-k15`.
- Both arrive before the planning leaf `review-plan-k30` cuts the review.
- DesignSkills joins the corpus of the review.

**Grove's local checkout stays.** This is the session's finding, and it
changes one term of `merge-terms-k15` for Grove. The workstream's checkout is
a secondary jj workspace. Its `.jj/repo` names `../../grove/.jj/repo`, so its
history lives in the store of the main Grove checkout. That store, 3.2 GB,
holds the only copy of the workstream's history and trial evidence. Issue 9
keeps that checkout after the archive of the Grove repository.

**Question 1: Grove's directory is `looper/`.** The session asked where Grove's
core skills live, inside Grove's directory or among the packs. On 2026-11-29
the owner chose no option and wrote:

<!-- tc: off because the owner's words are quoted verbatim -->
> I think we should call that dir `looper` rather than grove. Eventually we
> will have a single executable: `ravel` with `launch` and `loop` subcommands
> (amongst others). The `.grove` dir will become `.ravel`..
<!-- tc: on -->

The session reads the answer as follows, and the owner's final agreement in
this session covers the reading.

- Grove's programs, documents, tasks and tools arrive in `looper/`, a peer of
  `launcher/`. The owner's word names the component, as "launcher" did in
  `merge-terms-k15`.
- The single `ravel` program with `launch` and `loop` subcommands is a later
  intent, not a requirement of this grove. So is the rename of `.grove` to
  `.ravel`. Until then, the programs keep the names `grove` and `grove-llm`.
  The skills keep their names too, because the prompt of each session names
  them.
- The question of where the core skills live stays open. The session asks it
  again with the new directory.
- Of the 53 Grove files that name `plugins/grove`, none finds that path from
  the repository root. So they keep working when Grove's whole tree moves.
  Grove's release precondition does assume that Grove owns the root of its
  workspace, so the release question must cover it.

**Question 1, continued: the core skills stay inside `looper/`.** The session
asked the question again with the new directory. On 2026-11-29 the owner chose
the recommended option.

- Grove's six core skills keep their place in Grove's tree, at
  `looper/plugins/grove/`.
- The 53 Grove files that name that path move with the tree and keep working.
- Skills live in two places, `packs/` and `looper/plugins/grove/`. The corpus
  review and the check of the one skill form cover both.
- The owner did not choose a folder among the packs, `packs/grove-core/`.
- The decision meets the bar for a decision record. A later move breaks each
  link into the moved files. Skills in two places surprise a reader without
  context. The rejected alternative is the folder among the packs. The leaf
  that brings Grove amends `the-product-components-are-peers`.

**Question 1, revised: every skill lives under one directory.** The session
asked the owner to restate the layout. It gave three reasons why the decision
meets the bar for a record. One reason was that skills in two places surprise
a reader who expects every skill under `packs/`. On 2026-11-29 the owner
answered:

<!-- tc: off because the owner's words are quoted verbatim -->
> Actually, your comment about surprising the reader who expects every skill
> under packs/ makes be think all skills should be under packs/. And in fact,
> shouldn't packs we called skills?
<!-- tc: on -->

"Makes be think" means "makes me think", and "packs we called" means "packs
be called".

- Grove's six core skills leave Grove's tree and join the other skills in one
  directory. This replaces the earlier answer, inside `looper/`.
- The owner accepts the cost that the option stated. The move rewrites the
  path in 53 Grove files, and Grove's checks then depend on the skills
  directory. The session checked for a further cost and found none. The
  `grove` and `grove-llm` programs never read the core skills while they run.
- The name of that directory is a question of its own. The session asks it
  next, and the restatement of the whole layout follows it.

**The owner asks whether to unify the programs now.** Before the session asked
about the name, on 2026-11-29 the owner wrote two messages:

<!-- tc: off because the owner's words are quoted verbatim -->
> Do you think we should do the unification to a single ravel executable now?

> And maybe we should have a single crates/ dir, treating all of our code in a
> unified fashion as libraries, with a single main that uses those libraries.
> This would not be a grove release.
> We would also change `grove-llm` to `ravel tree ...`
<!-- tc: on -->

The session reads the target as follows. The owner's final agreement in this
session covers the reading.

- One `ravel` program comes from one `crates/` directory. All the product's
  Rust code is libraries there, and one main uses them.
- Its subcommands include `launch`, `loop` and `tree`. `ravel tree` replaces
  `grove-llm`, and task trees move from `.grove` to `.ravel`.
- The unified program ships as a Ravel release, and Grove gets no release for
  it.
- "All of our code" means the Rust code of the launcher and of Grove.
  UniversalGrammar is Python, and the Visualiser is a separate workbench. The
  session reads both as outside the single program.

The session puts the timing to the owner as a question of its own, before the
name of the skills directory.

**The unification is a later workstream.** On 2026-11-29 the owner chose the
recommended option.

- This grove brings Grove into `looper/` with today's names: `grove`,
  `grove-llm` and `.grove`. It ships Lua and the skills as planned.
- A new workstream builds the single `ravel` program and removes Rhai. Both
  ship in one major release, with one set of migration notes. The removal of
  Rhai therefore needs no Grove release.
- The cost: Grove's code moves twice, into `looper/` now and into `crates/`
  later. The 13 skill files that name `grove-llm` or `.grove/` need a
  mechanical rename after the review.
- The session proposes a Ravel issue that records the target in the owner's
  words, so that the new workstream starts from it. The owner's final
  agreement settles that proposal.
- The owner did not choose to unify the programs in this grove.

**Question 2: the core skills' folder is `looper`.** The session asked
whether the skills directory is called `skills`. On 2026-11-29 the owner chose
no option and wrote:

<!-- tc: off because the owner's words are quoted verbatim -->
> grove-core => looper
<!-- tc: on -->

The session reads the answer as follows, and the owner's final agreement in
this session covers the reading.

- Grove's core skills go to a folder named `looper` in the skills directory,
  not `grove-core`.
- Each folder takes its source ID as its name. So the source ID of Grove's
  core changes from `grove-core` to `looper`. The skill namespace is that
  source ID, so `grove-core:grove` becomes `looper:grove`.
- In this repository, only test fixtures and one evidence record name
  `grove-core`. A user's configuration can name it too, for example in its
  list of mandatory files. The release that ships the rename covers that in
  its migration notes.
- Two installed sources must not hold the core skills at once, one as
  `grove-core` and one as `looper`. A bare name such as `grove` would then
  match two skills. The release question must cover that transition.
- The question of the directory's name stays open. The session asks it again
  with the new folder.

**Question 2, continued: the directory is `skills/`.** The session asked the
question again with the new folder. On 2026-11-29 the owner chose the
recommended option.

- `packs/` becomes `skills/`, in the same stage as the Grove and DesignSkills
  move. Each folder in it takes its source ID as its name: `looper`,
  `requirements`, `engineering`, `research`, `writing` and `design`.
- The stage fixes every link once. Each of the four archived pack
  repositories needs a new README pointer to `skills/<name>`. The owner must
  unarchive, edit and archive each one again. Seven files here and this
  grove's task files change too.
- No code depends on the old name. The launcher's matches are test fixtures
  with invented paths.
- The owner did not choose to keep `packs/`.
- The layout now has one directory for all skills, beside the component
  directories. The leaf that brings Grove reworks
  `the-product-components-are-peers` in place.

**The owner restates the layout.** The layout meets the bar for a decision
record, so the session asked the owner to restate it. On 2026-11-29 the owner
wrote:

<!-- tc: off because the owner's words are quoted verbatim -->
> The layout is intermediate - the launcher and looper are top level,
> containing their own crate structure. Skills is every skill, including for
> looper (and launcher, indirectly). UniversalGrammer* stay as they are. We
> will later unify all rust crates as libraries with a single launcher.
<!-- tc: on -->

The restatement matches the decision. It adds that the layout is an
intermediate stage on the way to one crate structure. The session reads two
phrases as follows, and the owner's final agreement covers the reading.

- "And launcher, indirectly": `skills/` holds every skill, whichever
  component it serves.
- "A single launcher": the single `ravel` program, with one main that uses
  the libraries.
- "All rust crates" can include the Visualiser's crates. The later workstream
  settles that, and its issue records the question.

**Question 3: Grove arrives as a snapshot, without the evidence archives.** On
2026-11-29 the owner chose the recommended option and added:

<!-- tc: off because the owner's words are quoted verbatim -->
> We don't need history of grove when we import.
<!-- tc: on -->

- One commit holds the files of Grove's `main`, except the 29 archives of
  catalogue evidence. Its message names the source repository and commit.
- The 55 evidence records and 3 digests come along. The evidence README gains
  a pointer to each archive in Grove's history.
- The snapshot takes Grove's published `main` only, never the workstream's
  local line. Today that `main` is `a0e7825e`, the release commit of
  v22.15.0.
- Grove's history, its 85 tags and its releases stay in the archived Grove
  repository. No Grove tag enters Ravel, so the three shared tag names cannot
  collide.
- Ravel grows by about 3,192 files and 37 MB.
- The owner did not choose a snapshot with the archives, or the full history.

**Question 4: Grove's six core skills join the corpus, without
`decomposition-design`.** On 2026-11-29 the owner chose the recommended option.

- The six core skills in `skills/looper/` join the review, with a sitting of
  their own. The review then covers the skills of six folders: `looper`,
  `requirements`, `engineering`, `research`, `writing` and `design`.
- The review now holds the language review of Grove's core and of
  DesignSkills. So Linkuistics/Ravel#7 can close when the review finishes.
- `decomposition-design` stays out of the review. Issue 9 applies the
  review's rules when it revises the skill.
- The cost: the corpus grows by 54% in words, from 55,988 to 86,295. The
  review gains a sixth sitting.
- The owner did not choose to add `decomposition-design`, or to leave Grove's
  core out.

**The workstream's line lost one skill.** This is the session's finding. It
replaces an earlier version of this entry, which said that no edit was lost.
Issue 9 asks that no edit of the workstream's line be lost.

- In net, the line changed six files outside its own skill, all in Grove's
  core. A three-way merge from the branch point adds nothing to `main` for
  any of them. The control merged the same edits into the branch point, and
  there they added lines.
- A net comparison cannot see a file that the line added and later removed.
  The line added the skill `visual-design-discussion` on 2026-09-30. A commit
  that rebased the line onto `main` removed it on 2026-11-17, after
  `grove-design` had moved to DesignSkills.
- Grove's `main` still describes that skill as present: in its glossary, in
  the decision record `outside-grove-the-visual-guide-is-read-in-place` and
  in a citation in `decomposition-design`. The citation names a fallback, the
  textual contract in `references/views.md`.
- The skill reads the visual guide of `grove-design` through the sibling path
  `../grove-design/references/visual-design-discussion.md`. In the design
  pack, beside `grove-design`, that path resolves again.
- `decomposition-design` never tells an agent to run the catalogue program.
  It only cites a spec document. The catalogue crate names the skill's path
  once, as its default catalogue directory.

**Question 5: this grove moves `decomposition-design` into the design pack.**
On 2026-11-29 the owner chose the recommended option.

- A leaf of the move stage puts the skill in the design pack's craft folder,
  `skills/design/plugins/design/craft/decomposition-design/`. It updates the
  crate's default catalogue directory and its doc example. The design pack's
  checks must pass with the skill inside it.
- The catalogue crate and the `scripts/catalogue-*.sh` scripts stay with
  Grove's code in `looper/`. Crates live in a component until the later
  unification moves them to `crates/`.
- This takes the first task of issue 9 into this grove. Issue 9's grove then
  starts with the owner's blind review.
- The skill reaches users when the design pack next ships, unless that
  release holds it back. The release question covers that.
- The owner did not choose to leave the move to issue 9's grove.

**Question 6: Grove's repository freezes at the snapshot, and the landing
archives it.** On 2026-11-29 the owner chose the recommended option.

- Grove's repository takes no commit after the snapshot. v22.15.0 stays the
  last Grove release, and the tap offers it today.
- At the landing, Grove's repository gets a README pointer to `looper/`. Its
  16 open issues move to Linkuistics/Ravel, and then it is archived. The
  owner approves each of these outward steps.
- Every later change for users ships through a Ravel release.
  `pack-shipping-k12` settles how Ravel ships Grove's programs and core
  skills, together with the packs, with the migration notes. Its brief gains
  five items from this session.
  - The source ID `grove-core` becomes `looper`, which changes skill
    identifiers and the installed alias.
  - Only one installed source may hold the core skills at a time.
  - Someone decides whether `decomposition-design` ships before issue 9
    reports.
  - Grove's release task assumes that Grove owns the root of its workspace.
  - The unification and the removal of Rhai come later, in one major release.
- A Grove fix before that release needs a brief unarchive, and the fix also
  goes into `looper/`.
- The owner did not choose to keep the repository open until Ravel's release.

**The owner rejects design pack material in `looper/`.** The session's summary
kept the catalogue crate and scripts in `looper/`. On 2026-11-29 the owner
wrote three messages:

<!-- tc: off because the owner's words are quoted verbatim -->
> I'm not sure design pack components being in looper/ - that smells bad.

> I think the skills will end up referencing other custom tooling for those
> skills, so we should deal with that issue now.

> Note also that I eventually want the skill coordination to be based on
> grammars ala UniversalGrammar, so that is a future step.
<!-- tc: on -->

The session reads the answer as follows, and the owner's final agreement in
this session covers the reading.

- This reopens the part of question 5 that kept the catalogue crate and
  scripts in `looper/`.
- The layout needs a rule now for where the custom tooling of a skill lives,
  because more skills will reference such tooling.
- Skill coordination through grammars, in the manner of UniversalGrammar, is a
  later step, outside this grove.
- The method's material on Grove's `main` is wider than the crate and the
  scripts. It also holds 20 research files, 34 spec files, the evidence
  records and one decision record. The compressed commit also edited 15 of
  Grove's own files to connect the method to Grove.

**Question 7: the tooling of a skill lives in its pack's folder.** On
2026-11-29 the owner chose the recommended option.

- Each folder under `skills/` holds the tooling of its skills beside them, in
  `crates/`, `scripts/` and `docs/`.
- The method's material moves from `looper/` into `skills/design/`: the
  catalogue crate, its scripts, the research, the specs, the evidence records
  and the decision record. `looper/` then holds only Grove.
- The scripts need only the skill's new path, because each script finds its
  files relative to its own folder.
- A tool that an agent runs during a session ships inside its skill, as the
  writing checker does. How a compiled tool reaches a session belongs to
  `pack-shipping-k12` and the later unification.
- The cost: a pack with a crate needs Rust from mise, and it keeps its own
  lockfile until the unification.
- The owner did not choose a shared `tools/` directory, or `looper/` until the
  unification.

**Question 7, refined: a shared tool lives outside each skill that uses it.**
On 2026-11-29 the owner wrote:

<!-- tc: off because the owner's words are quoted verbatim -->
> However there may be tools that are shared between skills, and they
> shouldn't be in one of the skills.
<!-- tc: on -->

- A tool that several skills use never lives inside one of them.
- Two shared tools exist today. The script of the pack-form check lives in
  `packs/scripts/`, beside the pack folders. Grove's conformance check lives
  in Grove's core plugin, and the check of every pack runs it.
- The session puts the place of a shared tool to the owner as a question of
  its own.

**Question 7, continued: a tool lives at the lowest common level.** On
2026-11-29 the owner chose the recommended option.

- A tool lives at the lowest level that holds every skill that uses it, and
  never inside one of those skills.
- A tool of one skill stays with that skill, or in its pack's folder.
- A tool shared by the skills of one pack lives in that pack's folder.
- A tool shared across packs lives in the skills directory's own `crates/` and
  `scripts/`. The pack-form script is already at that level, in
  `packs/scripts/`. Grove's conformance check moves there too. The session
  reads that each pack keeps its own conformance manifest.
- The rule places a tool's source, not its delivery. How a session reaches a
  shared tool that it runs is a later question for the skill form and
  `pack-shipping-k12`.
- The owner did not choose a top-level `tools/` directory, or a decision at
  the first new case.

**The owner agrees that the understanding is shared.** The session gave the
owner a summary of the whole move, with the changes since its first summary.
On 2026-11-29 the owner answered: "It matches".

- The agreement covers each reading that the entries above mark as the
  session's.
- It covers the restoration of `visual-design-discussion` in the design pack,
  beside `grove-design`, from the line's last version before `44087d7fe84`.
- It covers a second merge stage of six steps, in a node of its own, before
  the corpus-review node. Each step leaves the root `check` passing.
- The test seams stay as the root brief states them. The stage adds no new
  seam. Each step's acceptance is the root `check`, which runs each
  component's own check in its own directory.
- Grammar-based coordination of skills goes on the horizon of the root brief.
- The session drafts a Ravel issue for the unification, and the owner sees
  its text before the session creates it.

**The unification has its issue.** The owner read the drafted text and
approved it on 2026-11-29. The session then created Linkuistics/Ravel#10,
"Unify the launcher and Grove into one ravel program". It records the target
in the owner's words, with three open questions.

**The placement of the new work.** The session placed the second merge stage
in a node, `second-merge-stage-k55`, between this leaf and the corpus-review
node. Its six leaves share a subgoal, a joint completion condition and context
that no other leaf needs. That context is the terms above, the two source
repositories and their retirement. `design-skills-merge-k11` moved into the node as step 2 by a
hand rename, which keeps its key. The root brief, the corpus-review brief,
`review-plan-k30` and `pack-shipping-k12` took the decisions.

**No adversarial review of these decisions.** This is the session's judgement.
The owner agreed each decision live, in the owner's own words. The leaves of
the second merge stage test them against the repositories and the root
`check`.
