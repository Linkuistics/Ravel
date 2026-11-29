# second-merge-stage-k55 — brief

## Goal

Bring Grove and DesignSkills into the Ravel repository in the product's
intermediate layout, and retire their source repositories. The stage also
renames `packs/` to `skills/`, the home of every skill. It comes before the
corpus review, because it changes the corpus.

## Done when

- `skills/` holds every skill of the product, with one folder for each skill
  source, named by its source ID. `packs/` no longer exists.
- DesignSkills is in `skills/design/` as one snapshot of its trunk, in the one
  skill form.
- Grove's `main` is in `looper/` as one snapshot of `a0e7825e`, without the 29
  archives of catalogue evidence. The evidence README points to each archive
  in Grove's history.
- Grove's six core skills are in `skills/looper/`, with the source ID
  `looper`. Grove's conformance check and the pack-form script are in the
  skills directory's own `scripts/`.
- `decomposition-design` is in the design pack's craft folder. Its catalogue
  crate, scripts, research, specs, evidence records and decision record are in
  `skills/design/`. `visual-design-discussion` is back, beside `grove-design`.
  `looper/` holds nothing of the method.
- The root `check` runs the check of each component in its own directory, and
  every check passes.
- The record `the-product-components-are-peers` describes this layout, and the
  context map names the Looper.
- The stage is on `main`. Grove, DesignSkills and the four archived packs
  carry README pointers to their places in Ravel. Grove's open issues are in
  Linkuistics/Ravel. Grove and DesignSkills are archived on GitHub.
- The local DesignSkills checkout is gone. The local Grove checkout stays.

## Decomposition

The stage shares context that no other leaf needs: the terms that
`grove-move-k54` settled, the two source repositories and their retirement.
Each step leaves the root `check` passing.

1. `skills-directory`: `packs/` becomes `skills/`, and the layout record
   describes the new layout.
2. `design-skills-merge`: DesignSkills arrives in `skills/design/`.
3. `looper-snapshot`: Grove's snapshot arrives in `looper/`, and its checks
   pass there.
4. `looper-skills`: the core skills move to `skills/looper/`, and the shared
   tools move to the skills directory's own level.
5. `decomposition-design`: the method and its material move into
   `skills/design/`.
6. `sibling-path-check`: the conformance runner checks sibling paths again.
   The workstream's line lost that check with `visual-design-discussion`.
7. `second-merge-landing`: the stage lands on `main`, and the source
   repositories retire.

The rename comes first, so that each later step writes its final paths. The
landing comes last, because a pointer helps a reader only when Ravel's copy is
public.

## Pointers

- The running log of `grove-move-k54` holds each term, beside the owner's
  words.
- Linkuistics/Ravel#9 continues the closed Grove workstream. Its grove starts
  with the owner's blind review once this stage lands.
- Linkuistics/Ravel#10 holds the later unification, which moves all Rust code
  to `crates/`.
- Glossary term in play: **Looper**, in the launcher's glossary.

## Notes

- Issue 9 forbids anyone to show the owner trial results before the blind
  review ends. No leaf here reads `review/sealed/`, `runs/` or the burden
  record of the trial evidence.
- The local Grove checkout holds the only copy of the workstream's history and
  trial evidence, in the store that its secondary workspace uses. Never delete
  it.
- The snapshot takes Grove's published `main` only, never the local bookmark
  `improve-initial-design-decomposition-skill`.
- Grove's repository takes no commit after the snapshot. A Grove fix before
  Ravel ships Grove needs the owner's approval for a brief unarchive, and the
  fix also goes into `looper/`.
- A tool lives at the lowest level that holds every skill that uses it, and
  never inside one of those skills.
