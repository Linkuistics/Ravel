# research-changes-k88

## Goal

Apply the changes that the owner approved in the research sitting. Follow the
cleanup protocol in the corpus-review brief.

## Context

- The running log of `research-decisions-k87`, the research sitting. It
  holds the full text of each approved change.
- `skills/research/docs/semantics/proposals.md` and the records beside it.

## Done when

- Each approved change is applied, in the owner's text where the owner
  changed it.
- No rejected proposal is applied.
- Each record of intended semantics describes the new text.
- Each reworded pinned statement has its new row in the conformance manifest,
  and its retired wording is in the list of removed paraphrases.
- The conformance manifest gains two rows. One is for the rule that each
  researcher builds its survey from its own search, with the load
  `static({research-a,research-b})`. The other is for the record of the
  sources of each agreed claim, with the load `static({combine-research})`.
- The folder's checks and the root `check` pass.
- As the last act of the work, a `review-impl` with the slug
  `research-changes` is cut with `leaf-add` in this node. Four approved texts
  differ from the cleanup's proposals, and no review has read them. They are
  the sentence on one survey file and the note for each case where the search
  found no primary source. The others are the record of sources and the three
  repaired descriptions.
