# spine-loop-k95

## Goal

Clean up the loop part of the skill `grove`. Follow the cleanup protocol in
the corpus-review brief.

## Context

- The files that this leaf covers:
  - `SKILL.md`
  - `references/bootstrap.md`, `references/driver.md` and
    `references/execute.md`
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

- `references/execute.md` holds the exchange and teaching rules. The design
  of `core-rules-move` moves three of its parts to the communication folder.
  They are the general part of *Handing a question back to a human*, the
  exchange section and *Teaching the reader*. The handoff that keeps a
  blocked leaf live stays. Mark that boundary in the record.
  `docs/adr/skills-are-layered-by-subject.md` states the design.
- *Human-facing communication* in `SKILL.md` moves too, to the skill for
  talking with a person. The register lines that name a moved file stay as
  conditions, and each directs a load. Mark both in the record.
- The rules of `references/execute.md` on reusable tasks, claims about the
  repository, measurements and the general part of delegated work stay. The
  sitting asks the owner whether a further layer receives them.
- The section "The rule move, row by row" of the node brief maps each moved
  row and each unpinned passage. Use its boundary in the record.
- Start the record of `grove` with a section for each of the four parts.

## Decisions (running log)

**The four files held the converted text.** On 2026-12-09 each file
held the text of `spine-loop-conversion-k112`, and the checker passed on each.
This leaf converted no file.

**The edits that are not substantive.** Each keeps every rule, and the record
describes the old text and the new text in the same words.

- `SKILL.md` now opens with what Grove and the skill are. It explains a grove,
  a leaf, a node, a kind, a live and a retired leaf, the driver, the mandate
  and its handle. It calls itself "the common skill", the owner's word, as the
  kind skills already do. Its title and the heading of the constraints lost
  the word "spine". Three constraints gained a plain sentence. The bootstrap
  and the register gained one sentence each that say how to read them. A few
  register lines and the section "Artifacts" now explain their Grove names.
- `bootstrap.md` explains the handle, a terminal leaf, the brief chain and
  the operator. "An exit signal" became "either ending command". The full
  phrase also names the prompt that holds both commands.
- `driver.md` gained an opening sentence. It explains the walk, the policy,
  the reap, the unlinked result file and the session epoch, from the looper's
  glossary. "Grilling" became "the full interview of a requirements session",
  the requirements skills' words.
- `execute.md` explains a Taskfile, the supervisor, the predicate, "doubt",
  the producer and the integration session. It also explains the research
  pair and the combiner, clean and dirty results, a digest and a charter. The exchange rule now says
  "the first rule of this list" in place of a rule identifier.

**"Only when" limits the new review alone.** The conversion left the reading
open. `integrate-review.md` and `doubt-driven-development` both say that a
substantial redesign needs a producer step, and a new review only when
warranted. A sentence after the pinned sentence now says so, and the pinned
sentence keeps its words. Because the skill's own text settles the reading,
the change is not substantive.

**"Without sending an exit signal" excludes both ending commands.** The
original names no command. The force-stop command is an ending command too,
so the literal reading excludes it. The record and the review note it.

**The description stays, and a proposal replaces it.** Question 9 of
`review-method-k29` makes a changed description substantive. The proposal
also fixes its count. The skill holds seven format documents, not six.

**Four proposals.** `skills/looper/docs/semantics/proposals.md` holds them.

- The description of the skill.
- How a session ends when its handle is stale.
- The condition for the machine environment, without the owner's name.
- The second constraint beside the bootstrap's commands.
 The defects that the conversion left are
decided: "grilling" and the four unexplained names got plain words, which is
not substantive.

**No pinned phrase changed.** A scan took every quoted literal from the
repository's code, scripts and data, the virtual environments excepted. It
listed each literal that the four files held before this leaf and not after.
The first scan compared case-sensitively and missed the citation test's
lower-case pin, "without the skill, this section binds as it stands".

The test `plugin_fallback` caught it, and the sentence went back. The widened scan
ignores case and whitespace, and it reports no lost phrase of two or more
words. A control removed two pinned phrases from a copy, and the scan reported
both.

**The record and the README.** The record is
`skills/looper/docs/semantics/grove.md`, with a section for each of the four
parts. This leaf wrote the loop part, and the three later cleanups write the
others. The folder's README gained a section "Documents" with the record and
the proposals. The record marks the boundary of the rule move, as the node
brief maps it.

**The review is cut.** `leaf-insert` placed `spine-loop-k166`, kind
`review-impl`, on the next sibling entry. It runs before `spine-growth-k96`
and before the sitting. Its body gives the original, the cleaned-up text, the
record, the proposals and seven doubts, and no conclusion of this leaf. This
session carries no provider evidence, so the review gets no `**Creator:**`
line.

**The checks pass.** The looper folder's `task check` passed: the ShellCheck
lint, the conformance run with 143 single-source rows and 562 loaded-path
checks, and the 163 controls. The engineering pack's `check:doubt` passed,
with its 16 controls. The Rust tests that pin skill text passed after the fix
above. One run of the root `check` then exited 0. A digest of the seven
changed files before the run matched the files after it.
