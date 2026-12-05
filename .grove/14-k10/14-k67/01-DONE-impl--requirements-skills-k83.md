# requirements-skills-k83

## Goal

Clean up the three skills of the requirements folder. Follow the cleanup
protocol in the corpus-review brief.

## Context

- The files that this leaf covers:
  - `skills/grove-requirements/`, with its references
  - `skills/grove-review-requirements/` and
    `skills/grove-integrate-review-requirements/`
- The original text is at the snapshot commit `b0db3827`, under
  `packs/requirements/plugins/requirements/`.
- The shared instructions of the clarity reviewer, from
  `clarity-reviewer-k62`.

## Comparisons

- The review compares the original text at `b0db3827` with the cleaned-up
  text, against the record of intended semantics.
- No skill of this leaf is screened. Its review judges the text alone.

## Done when

- Each file that this leaf covers is converted whole, as its own change,
  before any other edit. The checker passes, or a marked departure accepts
  each finding.
- The record of intended semantics covers each skill or part that this leaf
  covers.
- The edits that are not substantive are made, and each substantive change is
  a proposal in the folder's `proposals.md`.
- The proposals carry the rehearsal before a question from
  Linkuistics/Ravel#8. A fresh subagent states the decision and each option's
  consequences before the human sees the question.
- The folder's checks and the root `check` pass.
- As the last act of the work, the review is cut with `leaf-insert` on the
  next sibling entry.

## Notes

- The interview procedure from mattpocock/skills converts too, and its
  provenance comment changes to "adapted".

## Decisions (running log)

**Each file converted as its own commit.** On 5 December 2026 this leaf
converted the five files in this order: `grove-review-requirements`,
`grove-integrate-review-requirements`, the `SKILL.md` of `grove-requirements`,
its `grilling.md` and its `reader-test.md`. The text before this leaf was the
snapshot text, with only the move to `skills/`. Each commit holds one file.
After each commit, the checker passed, and the pack's conformance check passed
alone and with Grove's core.

**The checker is the one in this repository.** The session's skill snapshot
holds an older copy of `ste-lint.py`. The repository's copy in
`skills/writing/` adds the advisory rule `coded-reference`, and the folder's
checks use it. So this leaf runs that copy, through mise.

**Every pinned phrase stays word for word.** The manifest pins a phrase for
seven rules of `reader-test.md` and one rule of `grilling.md`, and no phrase of
`SKILL.md`. The conversion rewrote the sentences around each pinned phrase,
and it changed no row. So the folder needs no list of removed paraphrases.

**The markers of `reader-test.md` go.** Each of its seven departure markers
gave a reason that is no longer true: the manifest pins a short phrase, not
the whole statement. Four markers accepted no finding with the current
checker. The other three accepted two semicolons and the pair "check" and
"confirm". The conversion split the two sentences at the semicolon and wrote
"Check that figures load there". Each split keeps the pinned phrase whole.

**The description of `grove-requirements` splits into sentences.** Question 9
of `review-method-k29` counts a changed description as substantive. The
checker read the description's first sentence as 26 words. The conversion
split it into three sentences, with the same words and the same meaning. The
descriptions of the two review skills pass, so they stay as they are.

**The interview converts into Grove's voice.** The owner's direction of
question 13 in `writing-decisions-k78` makes upstream prose our own text. The
block `<what-to-do>` of `grilling.md` spoke as the human, in the first person:
"Interview me relentlessly".

The conversion speaks to the agent about the
human, and it keeps each instruction. It removed the wrappers
`<what-to-do>`, which a renderer hides, and it changed "the user" to "the
human", the skill's one name for that person. The provenance comment now says
"adapted", and the other comments say the same history in fewer words. The
review can challenge this reading.

**`grilling.md` stays a file of its own.** The owner's direction allows a
merge of upstream content into our skills. A merge of `grilling.md` into
`SKILL.md` would change when the agent reads the procedure, because the
manifest loads the file only when the threshold is met. Question 9 counts
the removal of a reference file as substantive. This is the session's
judgement, and the cleanup does not propose the merge.

**The cleanup edits keep every rule.** Each edit explains a word or a name
that a person outside Grove cannot decode, gives a heading a plain subject, or
fixes a reference.

- `SKILL.md` says what a grove, a leaf, a node and a kind are, and what HITL
  means. It explains fog, a grilling, interdependent answers, a pre-decided
  question, an `impl` leaf, a seam, a reader checkpoint, a document contract,
  `proof` and the driver. It names `fresh-grove-start-contract` as a rule of
  Grove's architecture document. The seam statement copies the gloss of
  Grove's `references/grove.md`.
- Two headings of `SKILL.md` state their subject plainly. They are "Whether
  the work needs a task tree" and "When to run a full grilling". The heading
  of the bootstrap section now puts its subject first. No file links to their
  anchors.
- "In a leaf without a reader checkpoint, do not read that file" became the
  positive form, by question 10 of `writing-decisions-k78`. So did the
  interview's "Do not commit decisions or grow the tree until".
- `grilling.md` says who runs it, what the design tree is, and that the
  `grove` skill holds the cited formats. Its last heading names the files. It
  calls the threshold "a full grilling", the name that `SKILL.md` uses.
- `reader-test.md` defines a reader checkpoint first. It explains the
  editorial stages, a stand-in, an entry surface, a paraphrase, plus–minus
  marking, a model proxy, a probe and the owner of a class.
- `reader-test.md` cited "the bounded correction rule". No skill states a rule
  by that name now. The `editorial-family` skill states the rules of a
  correction run, and the reader test now cites them by that name. The rest of
  the statement stays.
- The two review skills say what a kind, a family, the spine, a leaf and a
  handle are. Each restates its description's purpose in one sentence.

**Three records of intended semantics.** One record for each skill, in
`skills/requirements/docs/semantics/`. The record of `grove-requirements`
covers its three files. Each record names the snapshot path, the
RequirementsSkills commit, the Grove commit and any upstream.

Each record lists its open points, and each open point that needs the owner
has a proposal. One open point, the count of the threshold, has no proposal. The cleanup judged
the gain too small for the owner's time.

**Six proposals.** `proposals.md` holds them, all for `grove-requirements`:

1. Rehearse each question before the human sees it, from
   Linkuistics/Ravel#8. A fresh subagent states the decision and the
   consequences of each option before the human sees the question.
2. Put each question below the threshold to the human.
3. Say whether the seam check needs the full grilling.
4. Scope the early exit for "no fog" to a fresh grove.
5. Say what "commit decisions" means beside the running log.
6. A plain description for `grove-requirements`.

Each proposed text passed the checker as prose, one fenced block at a time.

**The README lists the new documents.** `skills/requirements/README.md` gains
a section "Documents", as the writing folder's README has. Its "Layout"
paragraph names `docs/` among the files that the pack does not deliver. The
README passed the checker before the edit, so it needed no conversion.

**The root check passed.** One run of the root `check` passed every step,
the launcher's tests, `check:pack-form` and `check:regression-screen`
included. No skill of this folder is screened, so the screen did not need a
commit first. After the run, one edit moved the paragraph that defines Grove's
terms above the spine paragraph of `SKILL.md`. It stood after "What
follows belongs to `requirements`", but those terms belong to the spine. The
writing checker and the folder's conformance check passed again after that
move.

**The review is cut.** `leaf-insert` placed `requirements-skills-k139`, kind
`review-impl`, on the next sibling entry, before the sitting
`requirements-decisions-k84`. Its body gives the original, the cleaned-up
text, the three records, the proposals and eight doubts, and no conclusion of
this leaf. The session environment holds no `GROVE_PROVIDER_EVIDENCE`, and the
launch is not a legacy dispatch, so the review gets no `**Creator:**` line.
