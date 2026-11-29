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
