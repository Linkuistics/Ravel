# looper-skills-k58

## Goal

Move Grove's six core skills from `looper/plugins/grove/` to `skills/looper/`,
with the source ID `looper`. Move the tools that several skill folders share to
the skills directory's own level. Point each check at the skills in this
repository.

## Context

- The running log of `grove-move-k54`: questions 1, 2 and 7.
- Grove's conformance check, which the check of each pack runs today from a
  fetched Grove commit.

## Done when

- `skills/looper/` holds Grove's six core skills, in the layout of the other
  skill folders. Their source ID is `looper`.
- The 53 Grove files that named `plugins/grove` name the new paths, and Grove's
  checks pass.
- Grove's conformance check lives in the skills directory's own `scripts/`.
  Each skill folder keeps its own conformance manifest.
- Each skill folder's check runs the conformance check from this repository.
  No pack Taskfile names `GROVE_COMMIT` any more.
- Grove's pack record and its pack check read the skill folders in this
  repository, not the archived pack repositories.
- The pack-form check covers `skills/looper/`, and the root `check` passes.

## Notes

- The skills keep their bare names, such as `grove` and `grove-planning`,
  because each session's prompt names them. Only their namespace changes, from
  `grove-core` to `looper`.
- The installed skills do not change here. `pack-shipping-k12` settles when
  users receive the source `looper`. That release must never install the core
  skills under two source IDs at once.
- The launcher's tests use `grove-core` as a fixture name. They need no
  change.
