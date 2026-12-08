# spine-growth-k96

## Goal

Clean up the growth part of the skill `grove`. Follow the cleanup protocol in
the corpus-review brief.

## Context

- The files that this leaf covers:
  - `references/decompose.md`, `references/retire.md` and
    `references/commit.md`
- The original text is at the snapshot commit `d6f362ff`, under
  `looper/plugins/grove/skills/grove/`.
- The shared instructions of the clarity reviewer, from
  `clarity-reviewer-k62`.

## Comparisons

- The review compares the original text at `d6f362ff` with the cleaned-up
  text, against the record of intended semantics.
- No skill of this leaf is screened. Its review judges the text alone.

## Done when

- The conversion leaves `spine-loop-conversion-k112` to `spine-documents-conversion-k115`
  converted `grove` whole. This leaf starts from that text, and it
  converts no file. After its edits, the checker passes, or a marked
  departure accepts each finding.
- The record of intended semantics covers each skill or part that this leaf
  covers.
- The edits that are not substantive are made, and each substantive change is
  a proposal in the folder's `proposals.md`.
- The folder's checks and the root `check` pass.
- As the last act of the work, the review is cut with `leaf-insert` on the
  next sibling entry.

## Notes

- The review of the loop part, commit `7b93c0ff`, gives observations for this
  cleanup under "spine-growth-k96". They cover the first pass of a series, a
  prune after a filed issue, the repair of invalid provider evidence, and the
  scope of "Retire writes everything". Assess each one in this cleanup.
  `spine-loop-k167` did not repair them.

## Decisions (running log)

**The three files held the converted text.** On 2026-12-09 each file held the
text of `spine-growth-conversion-k113`, and the checker reported no hard
finding in them. This leaf converts no file.

**The four observations of `7b93c0ff` are assessed.**

- **The first pass of a series.** The pass-series spec settles it. Pass 1 is
  "an ordinary node", and its node file is "the leaf body pass 1 was cut
  with". A pass becomes a node only by decomposition. So the session that
  picks pass 1 decomposes it, as for every later pass. The cleanup says so,
  and the change is not substantive.
- **A prune after a filed issue.** The pruning section says that an agent
  never prunes on its own, and that a prune needs explicit human
  confirmation. The triage line does not say that it is an exception. The
  cleanup reads it under the general rule, and the text now asks for the
  confirmation. The record lists the reading, so the review can challenge it.
- **Invalid provider evidence.** No source names who repairs the receipt or
  what state the retirement rename is left in. The skill and
  `docs/grove-provider-evidence.md` only say "stops for repair before the
  retirement commit". Any answer adds a rule, so a proposal carries it and
  the text stays.
- **"Retire writes everything".** The sentence means that every item of the
  commit exists once the retirement procedure ends. The command `leaf-retire`
  writes one filename. The cleanup names the procedure and the command apart,
  and the change is not substantive.

**The edits that are not substantive.** Each keeps every rule, and the record
describes the old text and the new text in the same words.

- Each of the three files now opens with what it covers. Each explains the
  Grove names that it uses where a person meets them first, because a person
  can open any file directly.
- Coined names and idioms gave way to explicit words, by lesson L132. Among
  them are "AFK", "grilling", "a rabbit hole", "the perfect becoming the
  enemy of the good", "species", "sentinel", "hop" and "harvesting". The
  record's table "Names that changed" lists each pair.
- "Grove holds no list of kinds" got the same correction that
  `spine-loop-k167` made in `SKILL.md`. The table of `TASK-FORMAT.md`
  describes the kinds, and it does not decide which exist.
- `commit.md` said "the cascade above", but the cascade is in `retire.md`.
  The pinned phrase stays, and a sentence beside it names the file.
- "(pruning)" at the end of a sentence in `retire.md` had no referent. It is
  now "the commit message of the prune".

**Three names stay.** "fog-or-ticket test" stays, because `BRIEF-FORMAT.md`
cites it by name. The file now explains fog and a ticket. "cross-leaf
grammar" and "vertical slice" stay, because tests and rows pin them. Each has
a plain explanation beside it.

**No pinned phrase is lost.** A scan took every quoted literal from the
repository's code, scripts and data, and it compared case and whitespace
loosely. The first run reported two lost phrases. `composition_guidance.rs`
pins "cross-leaf grammar", and `commit_guidance.rs` pins "together with
anything the cascade above promoted or added". Both went back word for word.

The scan then reported none. A control removed two pinned phrases from a copy,
and the scan reported both.

**One proposal.** `proposals.md` gains the section "The growth part of
`grove`". Its one proposal gives the stop for invalid provider evidence an
actor and a state. The check moves ahead of the rename, so the leaf stays
live when the check fails.

**The record.** `skills/looper/docs/semantics/grove.md` now holds the part
"The growth of the tree". It states the obligations, prohibitions and
freedoms of the three files, the four settled readings, the upstream of
`decompose.md` and the boundary of the rule move. The map moves no row whose
owner is one of these files. It gives `decompose.md` Grove's half of two rows
of the documents skill. `retire.md` points to the decision records and the
glossary, and the application decides how those pointers direct a load.

**The prose checker reports no hard finding** in the five changed files of the
skill folder. One departure marks a quotation in `proposals.md`.

**The checks before the root check.** The looper folder's `task check`
passed: the ShellCheck lint, the conformance run and its 163 controls. The
Rust tests `composition_guidance` and `commit_guidance` passed.

**The root check passed on its second run.** The first run failed one
launcher test, `a_native_call_that_does_not_yield_stops_at_the_deadline`. Its
control must return within a deadline, and it ran beside 15 other tests. The
test reads no skill file, and it passed alone. The failure stopped 557 tests
of that suite.

So the whole root `check` ran again, and it exited 0. The digest
of each changed file before the first run matched the file after the second.
This entry is the only later edit.

**The review is cut.** `leaf-insert` placed `spine-growth-k168`, kind
`review-impl`, on the next sibling entry, ahead of `spine-formats-k97` and the
sitting. Its body gives the original, the cleaned-up text, the record, the
proposal and eight doubts, and no conclusion of this leaf. This session
carries no provider evidence, so the review gets no `**Creator:**` line.
