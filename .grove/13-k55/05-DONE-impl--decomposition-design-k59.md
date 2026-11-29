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

## Decisions (running log)

**The method is exactly the added set of Grove's `13cb9094`.** That commit put
the method on Grove's `main`, and the next commit, `a0e7825e`, changed only
release metadata. The commit added 2,410 files. `looper/` holds 2,381 of them,
and the 29 missing files are the archives that `looper-snapshot-k57` left out.
No other file sits in the method's folders. So this leaf moves that set.

**The commit's 15 edits to Grove's own files fall into two groups.** The routes
in the spine and `grove-planning`, their two citations in `plugin_fallback.rs`
and the conformance row `scope-and-proportion-check` stay, by this task's
terms. The workspace member, the `catalogue:*` tasks, the check lines, the
index rows in the context map and the glossary entries leave `looper/`. The
changelog entry is released history for v22.15.0, so it stays.

**The skill is restored from `2482666b456`.** `visual-design-discussion` was
one file, `SKILL.md`. Only that commit wrote it on the workstream's line, so
its last version before `44087d7fe84` is that commit's text, blob `fbe9e9cd`.

**The line lost a second edit: the guide's opening.** The workstream's line
was rebased onto a `main` that had already moved `grove-design` to
DesignSkills. The pre-rebase copies of `visual-guide-entry-k195`, `f9ac98cf500`
and `dcca4b0943f`, hold the guide in a jj conflict: one side edited it, and
the other side deleted it. Their workstream side rewrote one paragraph, the
guide's opening. It named the inputs in Grove and outside Grove. The rebased
line kept no copy of the guide, so the edit went.

The restored skill tells its reader that the opening names
the inputs outside Grove. So this leaf restores that paragraph in the design
pack's guide, as issue 9 asks that no edit of the line be lost.

**The method's skill files keep their wording.** They are not in controlled
English. By the owner's decision in `grove-move-k54`, issue 9 applies the
review's rules when it revises the skill. So this leaf changes only the
sentences that the move makes false, and converts nothing in the skill.

**The design pack has its own Cargo workspace.** `skills/design/Cargo.toml`
holds the catalogue crate, with the Looper's lint gate. Its `Cargo.lock` is the
Looper's lockfile, pruned by Cargo, so each version is the version that the
crate's tests ran on. The Looper's lockfile lost exactly the nine packages
that `13cb9094` added. `skills/design/mise.toml` pins Rust 1.100.0, the
Looper's pin, and mise also reads the shared `skills/mise.toml`.

**A default path is relative to the design pack's folder.** Cargo and the
tasks run there. The crate's default catalogue directory and its doc example
name `plugins/design/craft/decomposition-design/references/catalogue`. The
tests reach the catalogue through `../..` from the crate, which needed no
change.

**The design pack's check runs the catalogue.** `check:catalogue` runs
rustfmt, clippy, the crate's 29 tests, the catalogue's own check and
shellcheck over the seven scripts. The Looper's check ran the same tools over
the crate. The eight `catalogue:*` authoring tasks moved unchanged, except
that the two Cargo tasks gained `--locked`. Each read-only task ran from the
new place. A control against the old skill path failed as it must.

**The vocabulary has its own glossary in the design pack.** The method commit
put 58 terms into the Looper's `plugins/CONTEXT.md` and widened its scope
paragraph to admit them. The section moved whole to `skills/design/CONTEXT.md`,
with its spec links rebased, inside a pending region. The scope paragraph took
its form before the method. The spec's link to the section now names the new
glossary.

**Links into Grove name the Looper's copies.** Eleven links in the moved
documents pointed to Grove's own documents, or to other skills' old Grove
paths. Each now names the file where it lives in this repository. The links
to other skills were dead in Grove already. Grove's link test passed over
them, because it reads no unused reference definition. All 9,242 relative
links in the design pack resolve.

**The line lost two more edits, and they bear on the record.** The commit
`2482666b456` names two further edits. The runner was to classify
`../<skill>/<path>.md` as a sibling path that must resolve. The house rule's
owner, `authoring-conventions`, was to state the exception. Only the runner's
controls survived the rebase, and they went with the skill.

Today's runner
classifies every path that starts with `.` as a grammar fragment, so it never
checks a sibling path. No installed copy of `authoring-conventions` states the
exception, and that skill lives in PersonalSkills, outside this grove.

**The record states what binds now.** The skill is in the design pack, so the
exception is bounded by one skill source, not one plugin. Ravel's skill
discovery spec guarantees that a `../` reference inside a source works, and
that guarantee replaces Grove's three install routes. The argument from the
spine's co-presence went, because the design pack loads the spine by name
from another source. The runner's sibling check stays as a rule, with the
statement that the runner does not meet it yet. The gap in
`authoring-conventions` is stated too.

**The runner's sibling check gets its own leaf.** This is the session's
judgement. The check belongs to the agreed outcome, because issue 9 asks that
no edit of the line be lost. It does not fit this session. The runner is the
shared tool of every pack's check, and a new path class can change what each
check reports. So `sibling-path-check` sits before the landing, and it ports
the line's three controls.

**The skill describes the restored skill where it lives.** `SKILL.md` and
`references/views.md` name `design:visual-design-discussion`, the design
pack's skill. Ravel gives every skill its source's namespace on every harness,
so the note "on Claude Code" went. Two specs say "the design pack's" where
they said "the `grove` plugin's". The diagram metadata keeps its history.

**One sentence states how the skill's citations read.** The skill's citations
of `docs/...` now name files of the design pack. A citation of another path
names it as it was in Grove at `a0e7825e`, and Grove's own documents are now
under `looper/`. The catalogue entries keep their text, because an edit of an
entry changes the input digest that names every card. The worked examples say
"in the design pack" where they said "in the Grove repository".

**Edited method files carry a pending marker.** Each skill file and spec that
this leaf edited opens with a `pending` marker that names issue 9, by the
owner's decision in `grove-move-k54`. The design pack's guide carries pending
regions that name the corpus review. Each sentence that this leaf wrote is
outside those regions or passes the checker. The decision record was
converted in its own commit, before this task's commit.

**The design pack's documents describe the new material.** The pack's README
lists the restored skill, the new craft skill, the material, the catalogue
check and the provenance. The root context map lists the design pack's
glossary. The layout record names the catalogue crate as its example of a
tool of one skill. It names the pack's `mise.toml` as its example of a further
pin.

**The tree check finds no signal.** The new leaf `sibling-path-check` traces
to the second merge stage of the root brief, which takes issue 9's first task.
It is one leaf, and it hands nothing on to another leaf.

**No adversarial review of this leaf.** This is the session's judgement. The
move is mechanical, and checks prove it. Each of the 2,381 files is at its
mapped path, every relative link resolves, and the catalogue check reads 2,120
views.

The restorations come from named commits. The record's rework states
what binds now and names each gap. The corpus review leaves the method out by
the owner's decision, and issue 9 owns its revision.

**The root check passes.** `mise exec -- task check` at the root exited 0. The
launcher passed 507 tests without Rhai and 911 workspace tests. The Looper
passed all 18 of its principal checks, one fewer than before, because the
catalogue check moved. Its nextest run passed 1,367 tests, without the
crate's 29. The design pack passed conformance alone and in the aggregate,
and its catalogue check read 2,120 views. `check:pack-form` passed for 44
skills of six packs, with its controls. During the run, only this task file
changed, and no check reads it.
