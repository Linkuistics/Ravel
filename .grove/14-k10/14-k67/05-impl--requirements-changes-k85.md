# requirements-changes-k85

## Goal

Apply the changes that the owner approved in the requirements sitting. Follow the
cleanup protocol in the corpus-review brief.

## Context

- The running log of the requirements sitting.
- `skills/requirements/docs/semantics/proposals.md` and the records beside it.
- The owner's rule on explicit words, in the same running log, and lesson
  L132 of `launcher/docs/documentation-lessons.md`. When a term is unclear, a
  text uses a more explicit word, and it does not add a definition.

## Done when

- Each approved change is applied, in the owner's text where the owner
  changed it.
- No rejected proposal is applied.
- The approved texts use explicit words in place of coined terms, as the
  running log records. "The common skill" replaces "spine".
- The three requirements skills, their records and the folder's README use
  explicit words in place of the coined terms that the folder owns. Examples
  are "grilling", "fog" and "HITL". A file name or a rule ID that carries
  such a term may change too, and each reference changes with it.
- Names that Grove's core uses in its commands, such as "leaf", "node" and
  "kind", stay until the cleanup of Grove's core.
- The threshold's text says that a chain counts as one group, in the sentence
  that the running log gives.
- The row of the seam rule in `rules.tsv` has a name that matches the heading
  of its section.
- Each record of intended semantics describes the new text.
- Each reworded pinned statement has its new row in the conformance manifest,
  and its retired wording is in the list of removed paraphrases.
- The folder's checks and the root `check` pass.
- As the last act of the work, a `review-impl` with the slug
  `requirements-changes` is cut with `leaf-add` in this node. The owner has
  not seen the explicit words, so they need that review.
