# corpus-review-k10 — brief

## Goal

Review every skill of the corpus for readability, so that the skillset is
consistent. The corpus is the 29 skills of the four merged packs and the skills
of DesignSkills. Grove's core joins it if the Grove move adds it. Record the
intended semantics of each skill, simplify its language and remove redundant
machinery. The owner decides each substantive change of policy.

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
2. `grove-move`, a requirements leaf at the grove root, runs before this node's
   next leaf. It settles whether Grove's core joins the corpus, and it moves
   the DesignSkills merge ahead of the planning.
3. `review-plan`: a planning session cuts the review leaves from the method.

The method decides the shape of the review: the comparisons, the kinds and the
order of the packs. The writing pack comes first. The review leaves wait for
the method and for the Grove move, and this node holds that context for them.

## Pointers

- Issue 6, step 7 and its acceptance criterion on representative skills.
- The running log of `review-method-k29` holds the method.
- The clarity reviewer draws on `launcher/docs/documentation-lessons.md`,
  Linkuistics/Ravel#8, Grove's teaching and exchange rules and the writing
  rules.
- Linkuistics/Ravel#7 holds the language review of Grove's core, unless the
  Grove move adds it here. DesignSkills joins this review.
- PersonalSkills keeps its own repository, and this node does not review it.
