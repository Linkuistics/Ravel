# coding-styles-k89

## Goal

Clean up the six coding styles and the six kind skills of `impl` and
`prototype`. Follow the cleanup protocol in the corpus-review brief.

## Context

- The files that this leaf covers:
  - `craft/coding-style-bash/`, `craft/coding-style-elixir/`,
    `craft/coding-style-python/`
  - `craft/coding-style-rust/`, `craft/coding-style-swift/`,
    `craft/coding-style-typescript/`
  - `skills/grove-impl/`, `skills/grove-review-impl/`,
    `skills/grove-integrate-review-impl/`
  - `skills/grove-prototype/`, `skills/grove-review-prototype/`,
    `skills/grove-integrate-review-prototype/`
- The original text is at the snapshot commit `9d1911bf`, under
  `packs/engineering/plugins/engineering/`.
- The shared instructions of the clarity reviewer, from
  `clarity-reviewer-k62`.

## Comparisons

- The review compares the original text at `9d1911bf` with the cleaned-up
  text, against the record of intended semantics.
- The regression screen compares the original, simplified and no-guidance
  variants of `coding-style-python` on its two tasks: Claude Code, three
  sessions for each variant.

## Done when

- Each file that this leaf covers is converted whole, as its own change,
  before any other edit. The checker passes, or a marked departure accepts
  each finding.
- The record of intended semantics covers each skill or part that this leaf
  covers.
- The edits that are not substantive are made, and each substantive change is
  a proposal in the folder's `proposals.md`.
- The folder's checks and the root `check` pass.
- As the last act of the work, the review is cut with `leaf-insert` on the
  next sibling entry.

## Notes

- The six styles share one shape. Keep that shape the same in all six.

## Decisions (running log)

**The text before this leaf is the snapshot text.** The 12 files of this
leaf were byte for byte the files at `9d1911bf`, with only the move from
`packs/` to `skills/`.

**Each file converted as its own commit.** On 6 December 2026 this leaf
converted the 12 files in this order: the Bash, Elixir, Python, Rust, Swift
and TypeScript styles, then `grove-impl`, `grove-prototype`,
`grove-review-impl`, `grove-review-prototype`, `grove-integrate-review-impl`
and `grove-integrate-review-prototype`. Each commit holds one file. The
checker passed on each file after its commit. The checker is the copy in
`skills/writing/`, run through mise.

**Two marks stay.** A marked departure keeps the tool name Dialyzer in the
Elixir style. The checker's advisory finding on "snake_case" stays, because
an Elixir engineer knows the word.

**The pinned phrases stay word for word.** The manifest pins two phrases of
`grove-impl`: "Cite at the decision site" and "cite the source *and* have a
fresh context try to break it". Both stay, so no row changes and the folder
needs no list of removed paraphrases. The conformance check passed after the
conversion. A control broke the second phrase in the working copy, and the
check then failed on the row `hard-to-reverse-pairs-with-doubt`. The
restored file passed again.

**The four family kinds follow their converted requirements siblings.** The
review and integration kinds of `impl` and `prototype` have the same text as
the kinds of `review-requirements` and `integrate-review-requirements`, apart
from the names. Their conversion uses the wording of those siblings.

**Two version claims checked against official sources.** A web fetch read
the Rust blog for 1.85.0 and Python's notes for 3.12 and 3.14. Rust 1.85.0
stabilised the 2024 edition on 20 February 2025. Python 3.14 evaluates
annotations lazily by default, and the notes of 3.12 show no change to
`from __future__ import annotations`. So the Rust edition 2021 and the Python
boundary "<3.12" are proposals, because each changes a default.

**`grove-impl` points to a section that Grove's core no longer has.** Its
last paragraph names "the leaf-wide review allowance in
`references/execute.md`". That file in `skills/looper` now has "Review
ownership inside a picked leaf". It sends an adversarial review to a
separate `review-<producer>` leaf, and it forbids an in-session adversarial
reviewer. The fix changes what the agent does, so it is a proposal.

**The cleanup edits keep every rule.** They come after the 12 conversion
commits, in the leaf's own commit.

- Each style gains one opening paragraph that says what the skill gives and
  when the agent applies it. The six styles keep one shape.
- Each style loses the key `paths`. Question 9 of `review-method-k29` removes
  it without a decision, because Ravel reads no such key.
- "Gate in CI" now says that a finding fails the CI run. A first draft said
  that it blocks a merge. That draft added a fact, so the cleanup dropped it.
- The Rust section "Function Parameters" is no longer a subsection of
  "Formatting (rustfmt)", because rustfmt sets none of its rules.
- Each kind skill opens with what its session does. The load instruction is
  still the first instruction. Each explains a grove, a leaf and a kind, and
  calls the `grove` skill "the common skill", as the research skills do.
- "(AFK)" and "(HITL)" became "normally runs without a human" and "normally
  runs with a human". `grove-impl` restates that any session may stop and
  ask a person, as the research skills do.
- In `grove-impl`, "constraint 2", "walk-away-able" and "the doubt pass"
  became plain statements. Context7 gains a short statement of what it is.

**Twelve records of intended semantics.** One record for each skill, in
`skills/engineering/docs/semantics/`. Each states the rules of the snapshot
text, and lists the edits or names that the cleanup changed. Each names the
snapshot path, the EngineeringSkills commit `55aff4ac` and the Grove commit
`d65914d5`. Only `grove-impl` adapts upstream prose. Its provenance comment
already said "adapted", and the cleanup kept it and the licence unchanged.

**Five proposals.** `skills/engineering/docs/semantics/proposals.md` holds
them, and the two later cleanup leaves of this node add theirs:

1. A plain description for each of the six kind skills.
2. Each style's description says that the repository's own configuration
   wins.
3. The 2024 edition as the Rust default.
4. The Python boundary for `from __future__ import annotations` moves from
   3.12 to 3.14.
5. `grove-impl` sends a hard-to-reverse decision to a separate `review-impl`
   leaf, as Grove's common skill now directs. The recommendation is option
   A. The README sentence on the allowance changes with it.

Each proposed text passed the checker as prose, one paragraph at a time.

**The README lists the new documents.** `skills/engineering/README.md` gains
a section "Documents", as the requirements and research READMEs have. Its
paragraph "Layout" names `docs/` among the files that the pack does not
deliver. The README passed the checker before the edit, so it needed no
conversion.

**The root check passed.** One run of the root `check` passed every step,
after the last edit of the skills, the records, the proposals and the README.
The run included the folder's checks, `check:pack-form` and
`check:regression-screen`. A digest of every file under `skills/engineering/`
was the same before and after the run.

**The review is cut.** `leaf-insert` placed `coding-styles-k149`, kind
`review-impl`, on the next sibling entry, `doubt-driven-k90`, before
the sitting. Its body gives the original, the cleaned-up text, the 12
records, the proposals and nine doubts, and no conclusion of this leaf. The
session environment holds no `GROVE_PROVIDER_EVIDENCE`, and this session is
not a legacy dispatch, so the review has no `**Creator:**` line.
