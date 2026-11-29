# second-merge-landing-k60

## Goal

Land the second merge stage on `main`. Then retire Grove and DesignSkills as
source repositories, and point the four archived packs at their new places.

## Context

- The running log of `grove-move-k54`: question 6.
- The body of `merge-landing-k35`, which landed the first stage.

## Warnings

- Warning: Each step below publishes to a public repository or changes one,
  and some steps cannot be undone. Ask the owner to approve each step before
  you take it.
- Warning: Do not delete or move the local Grove checkout. Its store holds the
  only copy of the closed workstream's history and trial evidence.

## Done when

- `main` holds the stage, and the root `check` passes on it.
- Grove's README points to `looper/` and `skills/looper/` in Ravel.
- DesignSkills' README points to `skills/design/` in Ravel.
- The READMEs of RequirementsSkills, EngineeringSkills, ResearchSkills and
  WritingSkills point to `skills/<name>/`. Each of those repositories was
  unarchived for the edit and archived again.
- Grove's open issues are in Linkuistics/Ravel. Grove had 16 open issues on
  2026-11-29.
- Grove and DesignSkills are archived on GitHub.
- Linkuistics/Ravel#9 has a comment that names its first task as done and
  says where the skill now lives.

## Notes

- The landing also publishes this grove's earlier work on `main`, as source.
  No workflow runs on a push to `main`, and the book deploys from its own
  branch. So nothing reaches users before the release.
- Move the issues before the archive, because the issues of an archived
  repository are read-only.
- Linkuistics/grove#28 moves with the other issues. It stays open for
  Ravel-Strategies.

## Decisions (running log)

**The push publishes no build.** The tree holds no `.github/workflows/`
directory, so a push to `main` starts no workflow. `main` on GitHub is
`19d3efc3`, and it is an ancestor of the stage, so the push is a
fast-forward.

**Each README commit goes through GitHub's contents API.** The API puts the
commit directly on the repository's current `main`, so no clone is needed.
The local Grove checkout stays untouched. Grove's `main` is `a0e7825e`, the
commit that the snapshot copied. DesignSkills' `main` is `561f3da8`, the
commit that its snapshot copied.

**A pack README changes only in its notice.** Each of the four READMEs names
`packs/<name>/` once, in the link text and the link of its notice. The rest of
each README describes the repository before the move, and the notice says so.

**The local DesignSkills checkout is already gone.** `design-skills-merge-k11`
deleted it, and no directory of that name is under
`~/Development/AgenticOrchestration/`.

**The owner approved each outward step.** On 2026-11-29 the owner approved
each step separately, in one exchange. The steps were the push of `main` after
a passing root check, and the three README changes. They were also the move of
the 16 issues, the comment on issue 9 and the two archives. The drafts were the files that the session
showed in the exchange.

**The first root check failed on a timing bound.** In the first run,
`a_native_call_that_does_not_yield_stops_at_the_deadline` in
`launcher/crates/ravel/tests/rhai_limits.rs` failed. Its control run must
finish within 1 second, and under the load of the full parallel run it did
not. The test passed three times alone, in about 3.4 seconds each. The
session's wrapper reported success, because its last command was an `echo`.
The log showed the failure, so the session did not push.

**The second root check passed before the push.** `mise exec -- task check`
ran in this workspace on `9e322aa3`, with exit status 0. Each of the nine
component checks ran. The working-copy commit was the same before and after
the run, and it differed from `9e322aa3` only in this task file.

**`main` on GitHub is `9e322aa3`.** `main` moved forward from `19d3efc3`, and
`git ls-remote` reported the new commit. GitHub served each path that a
pointer or the comment names. The old path `packs` answered 404.

**The six README changes are on GitHub.** Grove's commit `a0cadfd2` sits on
`a0e7825e`, and DesignSkills' commit `4b44d559` sits on `561f3da8`. Each pack
commit sits on the pack's earlier pointer commit. Each of the four packs was
unarchived for its commit and archived again, and `gh repo view` reports each
one as archived. Each README on GitHub equals its draft byte for byte.

**Grove's 16 open issues are in Ravel, as #11 to #26.** Each one is open
there with its title. Grove's list and its REST API report no open issue.
grove#28 is Ravel#24. Each old address answers with a redirect to the new
issue, and a closed issue that stayed answers directly.

**Old Grove issue links stay as written.** Looper's research records, its
changelog, a launcher spec and finished task files name old Grove issues. The
redirects keep each link working, and those texts are records. Only the root
brief changes, because each later session reads it.

**Grove and DesignSkills are archived.** `gh repo view` reports both as
archived and public. The local Grove checkout and its secondary workspace are
untouched.

**Issue 9 has its comment.** The comment names the first task as done and
names the new paths under `skills/design/`. It reports no trial outcome.

**No adversarial review of this leaf.** This is the session's judgement, not
the owner's decision. The leaf changed six README notices and the root brief.
The session observed the result of each other step directly. It read the
remote ref, the README bytes, the issue states, the archive flags and two
check runs.

**The node `second-merge-stage-k55` closes.** Each condition of its brief
holds. Its earlier leaves delivered the layout, the snapshots, the moved
skills and the passing check. This leaf landed the stage and retired the
sources. The local DesignSkills checkout is gone, and the local Grove
checkout stays. The close promotes three notes to the root brief: the tool
placement rule, the Grove freeze and the blind review of issue 9.
