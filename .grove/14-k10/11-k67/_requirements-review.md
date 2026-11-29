# requirements-review-k67 — brief

## Goal

Review the three skills of the requirements folder, have the owner decide
their proposals, and apply the approved changes.

## Done when

- `grove-requirements`, `grove-review-requirements` and
  `grove-integrate-review-requirements` each have a record of intended
  semantics.
- The review chain of the cleanup leaf is settled.
- The owner decided every proposal of the folder in one sitting, including the
  rehearsal before a question from Linkuistics/Ravel#8.
- The application applied the approved changes.

## Decomposition

1. `requirements-skills` cleans up the three skills.
2. `requirements-decisions` is the sitting.
3. `requirements-changes` is the application.

## Pointers

- The snapshot commit is `b0db3827`. The original paths are under
  `packs/requirements/` at that commit.
- The conformance manifest is in `plugins/requirements/conformance/` in this
  folder.

## Notes

- `grove-requirements` bundles an interview procedure from mattpocock/skills.
  It converts like the rest, and its provenance comment changes to "adapted".
