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

## Decisions (running log)

**No conversion change.** This is the session's measurement. Before any
edit, the checker found no hard finding in the four skills, the four records,
`proposals.md` and the folder's README. So each edit lands in one change.

**The names of the two new rows.** This is the session's judgement. The rule
for one search per researcher is `each-researcher-builds-from-its-own-search`.
The rule for the record of sources is
`combine-records-the-sources-of-each-agreement`. Each row has the class `B`
and pins no phrase, as the other rows of the folder do.

**No pinned statement changes.** This is the session's measurement. No row
of the folder's manifest pins a phrase. So no reworded statement needs a new
row, and the list of removed paraphrases gains nothing.

**The README follows the approved descriptions.** This is the session's
judgement. The table of kinds in the folder's README repeats the old
descriptions, with "citation-disciplined", "brief" and "Unites". It now says
what the approved descriptions say. The row for `proposals.md` now says that
the owner decided the proposals, as the requirements application did.

**The checks pass.** This is the session's measurement. The folder's check
passes alone and in the aggregate with Grove's core. The aggregate count of
loaded-path checks rose from 981 to 984. That is one new binding for each
research kind and one for the combining kind.

The root `check` exited 0 after every edit was finished. The checker finds no hard finding in the
changed prose files.

**The tree check trips no signal.** This is the session's judgement. The
session grows structure, because it cuts the first step of a review chain.
The corpus-review brief requires a second review of an approved text that
the owner changed. The root brief's condition "Corpus review" asks for
every cleanup to get an adversarial review. So the new review traces to the
root brief, and it is not a chain that produces only more chain.

**The review leaf.** This is the session's judgement. The review
`research-changes` names this leaf under `**Reviews:**`. It has no
`**Creator:**` line, because this launch sets no provider evidence. Its
first four doubts are the four texts that no review has read.
