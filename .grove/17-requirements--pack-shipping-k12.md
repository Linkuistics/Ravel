# pack-shipping-k12

## Goal

Settle with the owner how Ravel ships Grove's programs and every skill, and
which releases this work causes. Grove v22.15.0 is the last Grove release.

## Context

- Root brief, "Owner decisions still open".
- The decision record `a-caller-transition-publishes-a-versioned-formula-first`.
- The running log of `merge-terms-k15`, on the authoritative copy of each pack.
- The running log of `skill-contract-k22`, on whether Grove needs a change.
- The running log of `grove-move-k54`, question 6, with five items for this
  leaf.
- The migration in `antigravity-switch-k165` applies to the release of
  the new adapters. The launcher pins tools for tests. A user supplies
  the programs and accounts for the routes they choose.

## Done when

The running log records the owner's answer to each question below.

- Does Ravel's formula ship Grove's programs and every skill in this grove's
  release, or later?
- What happens to the `grove` formula and to its installed users?
- Which Ravel version is the release, and what do its migration notes cover for
  installed users?
- When do the installed aliases in `share/ravel/skills` point at the skill
  folders of this repository?
- Does the untrialled `decomposition-design` ship with the design pack before
  Linkuistics/Ravel#9 reports?

## Notes

- Bring a recommendation and its evidence to each question.
- The owner has at least one external user, so each release ships migration
  notes.
- The owner's direction is one Ravel package that ships every component. No
  pack needs a release of its own (`merge-terms-k15`).
- Today Ravel's formula ships only the launcher. Grove's formula ships `grove`,
  `grove-llm`, Grove's Ravel policy files, the core skills and the five domain
  packs, at frozen pack commits.
- The source ID `grove-core` becomes `looper`. The migration notes cover a
  configuration that names `grove-core`.
- Include replacement of Gemini CLI in the migration scope. Keep evidence
  of real harness behaviour with the trials that follow this decision.
- Only one installed source may hold the core skills at a time. Otherwise a
  bare name such as `grove` matches two skills.
- Grove's release tasks assume that Grove owns the root of its workspace. That
  no longer holds in `looper/`.
- The unification and the removal of Rhai come later, in one major release,
  in Linkuistics/Ravel#10.
