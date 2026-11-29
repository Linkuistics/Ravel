# decomposition-design-k59

## Goal

Move `decomposition-design` and all its material from `looper/` into the
design pack, and restore `visual-design-discussion` beside `grove-design`.
This is the first task of Linkuistics/Ravel#9, which `grove-move-k54` took
into this grove.

## Context

- The running log of `grove-move-k54`: questions 5 and 7, and the finding that
  the workstream's line lost one skill.
- Linkuistics/Ravel#9, "Work that remains", item 1.

## Done when

- The skill is in `skills/design/plugins/design/craft/decomposition-design/`.
- The catalogue crate is in `skills/design/crates/`, and the
  `catalogue-*.sh` scripts are in `skills/design/scripts/`. The crate's
  default catalogue directory and its doc example name the new path.
- The method's research, specs, evidence records and decision record are in
  `skills/design/docs/`.
- `visual-design-discussion` is in the design pack beside `grove-design`. It
  comes from its last version on the workstream's line, before `44087d7fe84`.
  Its sibling path to the visual guide resolves.
- The decision record `outside-grove-the-visual-guide-is-read-in-place`, the
  glossary entry and the citation in `decomposition-design` describe that
  skill where it now lives.
- `looper/` holds nothing of the method. Grove's workspace, check, glossary
  and architecture document no longer name the moved files. The spine's routes
  to `decomposition-design` stay, because they cite the skill by name.
- The design pack's check runs the catalogue's tests and checks, and the root
  `check` passes.

## Notes

- Issue 9 forbids anyone to show the owner trial results before the blind
  review ends. Read only skill files from the workstream's line, never its
  trial evidence.
- The skill never tells an agent to run the catalogue program. The crate and
  the scripts are authoring tools, and nothing installed reads them.
- Each script sets `REPO_ROOT` to the parent of its own folder. Under
  `skills/design/scripts/`, the same relative paths find the moved documents.
- The design pack needs Rust from mise for the crate. Its lockfile stays its
  own until the unification of Linkuistics/Ravel#10.
- The skill is untrialled. `pack-shipping-k12` decides whether it ships before
  issue 9 reports.
