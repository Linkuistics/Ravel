# design-kinds-k206

## Goal

Integrate the review of the cleanup of the three design kinds and
`visual-design-discussion`, before the design folder's sitting.

## Context

- The producer is `design-kinds-k105`.
- The review is `design-kinds-k205`. Read its findings from its commit,
  including the independent clarity reads and their limits.
- The artifact consists of the four skills, their visual guide, the four
  records in `skills/design/docs/semantics/`, and their sections of
  `proposals.md`.
- The review task names the originals, the conversions and the dependencies.
  The corpus-review brief states the cleanup protocol and its three axes.

## Done when

- Each finding is verified against the source and classified by the common
  integration procedure. Rejected findings and accepted trade-offs remain
  visible in the integration's record.
- Accepted corrections are applied within the cleanup's scope. A change of
  policy remains a proposal for the owner at the already-planned sitting.
- The records state what the skills say. The sitting's proposals describe
  the original and proposed behaviour accurately.
- Appropriate post-edit checks pass, with their evidence recorded. Optional
  clarity marks alone do not widen the completion obligations.

## Notes

This flat sibling immediately follows the review because it consumes
findings anchored to the producer's commit and source positions. It directly
unblocks the root's corpus-review acceptance: accurate semantics and an
informed owner decision on substantive changes. This is the cleanup's first
integration, not a new review round.

## Decisions (running log)

**The findings come from the review's commit.** The commit `0890cfbf` of
`design-kinds-k205` holds two findings, F1 and F2, and 17 passages that the
four fresh readers marked, C1 to C17. This leaf checked each one against the
skill files at `f66f6f66`, the four records and `proposals.md`. Question 9 of
`review-method-k29` decides which corrections need the owner.

**F1 is a real issue in the record.** The record of `grove-design` forbade a
change to the viewer. The guide's section on the browser lets the agent reuse
an existing viewer or copy the bundled one. Its section on delegation names viewer files that a delegate can own.
No text of the skill, before or after the cleanup, forbids a change to the
copy.

The record now describes the recipe and states that the skill forbids
no change. The skill text does not change, so this correction is not
substantive.

**F2 is a real issue in the proposal.** The proposal on a session with no
human present misstated its option C. That option said that the record then
states that the agent serves the document in every case. But the original
text ties the presentation to the opening of the design discussion. The
proposal's own reason says that the skill leaves the case open. Option C now
keeps the question open, as the record's open point already does.

A new option D states hosting in every case as a new policy. The
recommendation stays option A. The owner decides at the sitting.

**C10 is a new ambiguity, and this leaf repaired it.** The cleanup added the
sentence "`references/review.md` names what it reads" to `grove-review-design`.
At that point a reader can take the path as a file of the kind's own
directory. The sentence now names the `grove` skill as the owner of the file.
The pointer and the procedure do not change, so the repair is not
substantive. The record of `grove-review-design` already places the file in
the `grove` skill.

**C1, C8 and C11 belong to existing proposals.** Each marks a description
that a proposal for the sitting already replaces.

**The other reader marks stay as they are.** C2 and C12 mark the
missing-skill rule, which Grove's prompt for the session owns. C13 and C14 mark the
deliberate pointers to the common skill's procedures. C3, C4, C15, C16 and
C17 mark Grove's own words, which the skills now explain, or the order of an
explanation. C9 marks the heading `review-design`, and the body makes its
scope clear.

In each of these, the fresh reader still explained the skill correctly. None blocks the acceptance of the cleanup, so none is an
obligation of this leaf.

**Three marks are useful later improvements.** C5: the D2 example in the guide
has no "Start here" label and no `start` style, although the guide's rule
asks for both. C6: the viewer can report that an SVG entry's source is
available after the request for that source failed. C7: the viewer's error
for a group identifier does not give the permitted characters. Each is
inherited from the original, and the rule that prevents the misreading
stands in the guide or the code. A later grove or the backlog can take them
up.

**The checks pass after the repairs.** The checker reports no hard finding on
the record of `grove-design`, `proposals.md`, `grove-review-design`'s
`SKILL.md` and this log. The design folder's own `check` passed with exit 0.
After the last edit of a checked file, the root `check` passed with exit 0.
It includes the design folder's conformance check and `check:pack-form`.

A digest of every file under `skills/design/`, `target/` excepted, was the same
before and after the run. The regression screen does not cover
`grove-review-design`, so no screen run is due.

No review names this leaf, and the environment holds no
`GROVE_PROVIDER_EVIDENCE`, so no `**Creator:**` line is written. Live
siblings remain, so no node closes.
