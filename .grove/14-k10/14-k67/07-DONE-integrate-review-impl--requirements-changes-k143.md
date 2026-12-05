# requirements-changes-k143

**Integrates:** requirements-changes-k142


## Goal

Triage the findings of the review of the requirements application. Apply the
findings that meet the agreed acceptance and material-risk threshold.



## Context

- The findings in the commit of `requirements-changes-k142`.
- The application `requirements-changes-k85`, and the owner's decisions in
  `requirements-decisions-k84`.
- The requirements skills, their intended semantics and their conformance
  manifest in `skills/requirements/`.

## Done when

- Each finding has a source-based disposition under the integration procedure.
- Accepted corrections and the records that they affect are consistent.
- The required checks pass after any correction.

## Notes

Keep the owner's approved decisions as the acceptance bar. This task's body
identifies the review. The findings stay in the review's commit.

## Decisions (running log)

**F1 is a real issue, and this task repairs it.** The rule
`record-locations-leave-unknowns` in `reader-test.md` said "a quoted passage
does not establish a route". The fresh reader of the review could not tell
which meaning of "route" applied. The application's acceptance requires
explicit words in place of unclear terms in the three skills. So the finding
blocks that acceptance.

**The source settles the meaning.** Row X-29 of
`looper/docs/research/documentation-evidence.md` gives the rule's origin: "a
quoted passage does not establish a complete route". In the same file, the
checkpoint evidence reports "reading extent and route" apart, and it names
the quoted passage as the only reported surface. The "Entry routes" part of
Grove's document contract names "the learning route through the document".
So the route is the path that the reader took through the document. It is
not the reader's entry, and it is not the route of a correction.

**The new words.** The rule now says "A passage that the reader quotes does
not show the path that they took through the document". It is a separate
sentence, so the rule needs no departure from the sentence limit. The
restriction keeps its force: a quotation still shows nothing about the path.

**The records.**

- The manifest row pins the new sentence.
- The folder gains `conformance/removed-paraphrases.tsv`, with the retired
  wording, in the form of the writing folder's list.
- The record of intended semantics states the new rule and its basis in row
  X-29. Its table of changed names gains the pair, and a paragraph after the
  table explains the change.
- `looper/docs/specs/documentation-guidance.md` keeps the old statement. That
  spec is Grove's design record, and its table already differs from the
  current text in other rows. The application treated such records the same
  way.

**The marked passages are not repair obligations.** The review keeps them as
limitations of inherited text or of isolated reads. None blocks the
acceptance of the application, and none shows a changed behaviour. The
cleanup of Grove's core owns "mandate" and the loading openings.

**The checks.** The folder's `task check` passes alone and with Grove's core.
A scratch copy that restored the retired wording failed the check on
`record-locations-leave-unknowns`, so the list of removed paraphrases takes
effect. The writing checker finds no hard finding in the two edited prose
files. The root `check` passed after the last edit of a skill file.

**The node closes.** This leaf is the last live leaf of
`requirements-review-k67`. Each condition of its brief holds: three records,
a settled review chain, one sitting and an integrated application. Nothing in
the brief needs promotion, because the records hold its pointers. No live
review names this leaf or the node, and no provider evidence is set, so no
Creator line is written.
