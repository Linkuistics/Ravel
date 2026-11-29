# corpus-review-k10 — brief

## Goal

Review every skill of the corpus for readability, so that the skillset is
consistent. The corpus is every skill under `skills/` except
`decomposition-design`. That is the four merged packs, DesignSkills and
Grove's six core skills. Record the intended semantics of each skill, simplify
its language and remove redundant machinery. The owner decides each
substantive change of policy.

## Done when

- Each skill of the corpus has a record of its intended semantics, in its
  pack's documentation.
- Each cleanup leaf had an adversarial review, with the clarity reviewer inside
  it. The evaluation covers three axes: clear for a person, effective for the
  LLM and good for the skill's purpose.
- The regression screen ran on the four agreed skills. Its summary report,
  with its limitations and regressions, is in the repository.
- The owner decided the proposals of each pack in a sitting.
- The review took on all of Linkuistics/Ravel#8, including the change of the
  skill form that its two hook checks need.
- A purpose-built kind carries the clarity reviewer, after the review.
- The original material and its provenance stay available.
- The review recorded its findings on TestAnyware, superpowers and Quint for a
  later stage, and it changed none of them.

## Decomposition

The review comes after the merge and after `pack-form`. It then edits one
repository, and it reads the skills in their final form. That form shows which
harness mechanics Ravel now owns, so the review can remove them from the text.

1. `review-method`: the owner settled the method. Its running log holds every
   decision in the owner's words.
2. `grove-move`, a requirements leaf at the grove root, settled the corpus.
   Grove's six core skills join it, and `decomposition-design` stays out. The
   second merge stage then brings Grove and DesignSkills in, before the
   planning.
3. `review-plan`: a planning session cuts the review leaves from the method.

The method decides the shape of the review: the comparisons, the kinds and the
order of the packs. The writing pack comes first. The review leaves wait for
the method and for the second merge stage, and this node holds that context
for them. The review has six sittings, one for each skill folder: `looper`,
`requirements`, `engineering`, `research`, `writing` and `design`.

## Pointers

- Issue 6, step 7 and its acceptance criterion on representative skills.
- The running log of `review-method-k29` holds the method.
- The clarity reviewer draws on `launcher/docs/documentation-lessons.md`,
  Linkuistics/Ravel#8, Grove's teaching and exchange rules and the writing
  rules.
- This review covers the language review of Linkuistics/Ravel#7, for Grove's
  core and for DesignSkills. Issue 7 can close when the review finishes.
- `decomposition-design` stays out of the review. Linkuistics/Ravel#9 applies
  the review's rules when it revises the skill.
- PersonalSkills keeps its own repository, and this node does not review it.
