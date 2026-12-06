# engineering-review-k69 — brief

## Goal

Review the 15 skills of the engineering folder, have the owner decide their
proposals, and apply the approved changes.

## Done when

- Each of the 15 skills has a record of intended semantics.
- The review chain of each cleanup leaf is settled.
- The owner decided every proposal of the folder in one sitting.
- The application applied the approved changes, before `screen-run`.
- The six coding styles follow the owner's rule on the latest stable release
  and the current best practices of each language, before `screen-run`.
- `using-codebase-memory` matches the installed release of its program.

## Decomposition

1. `coding-styles` cleans up the six coding styles and the six kind skills of
   `impl` and `prototype`.
2. `doubt-driven` cleans up `doubt-driven-development`.
3. `project-tools` cleans up `simplify-project` and `using-codebase-memory`.
4. `engineering-decisions` is the sitting.
5. `engineering-changes` is the application.
6. `current-coding-styles` brings the six styles up to the latest stable
   release and the current best practices of each language. The owner set
   that rule in the sitting.
7. `codebase-memory-release` checks `using-codebase-memory` against the
   installed release of its program.

Each cleanup leaf inserts its review before the sitting. The application and
the two later tasks each cut their own review.

## Pointers

- The snapshot commit is `9d1911bf`. The original paths are under
  `packs/engineering/` at that commit.
- The conformance manifest is in `plugins/engineering/conformance/` in this
  folder.
- The running log of `engineering-decisions-k92` holds the owner's rule on the
  coding styles and every approved text.

## Notes

- `coding-style-python` and `doubt-driven-development` are screened. Their
  reviews and integrations land before `screen-run`.
- The kind skills `grove-review-impl` and `grove-integrate-review-impl` run
  every cleanup review. A session uses the installed copy, so a cleanup here
  does not change the reviews that are running.
