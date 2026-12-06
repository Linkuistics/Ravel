# coding-styles-k149

**Reviews:** coding-styles-k89

## Goal

Challenge the cleanup of the six coding styles and the six kind skills of
`impl` and `prototype`. The coding styles set the default style of every
session that writes Bash, Elixir, Python, Rust, Swift or TypeScript. Each
style yields to the repository's own configuration. `grove-impl` and
`grove-prototype` give the rules of two Grove kinds. The four review and
integration kinds point to the family procedures in Grove's common skill. A
lost rule here changes the code that later sessions write, and how Grove
reviews it.

## Context

- **The original text.** The snapshot commit `9d1911bf`, under
  `packs/engineering/plugins/engineering/`. Compare these files:
  - `craft/coding-style-bash/SKILL.md`, `craft/coding-style-elixir/SKILL.md`
    and `craft/coding-style-python/SKILL.md`
  - `craft/coding-style-rust/SKILL.md`, `craft/coding-style-swift/SKILL.md`
    and `craft/coding-style-typescript/SKILL.md`
  - `skills/grove-impl/SKILL.md` and `skills/grove-prototype/SKILL.md`
  - `skills/grove-review-impl/SKILL.md` and
    `skills/grove-review-prototype/SKILL.md`
  - `skills/grove-integrate-review-impl/SKILL.md` and
    `skills/grove-integrate-review-prototype/SKILL.md`
- **The cleaned-up text.** The same files under
  `skills/engineering/plugins/engineering/`. Twelve commits of
  `coding-styles-k89` convert one file each, and the leaf's last commit holds
  the other edits. Compare each conversion commit with the snapshot too.
- **The contract.** The 12 records of intended semantics in
  `skills/engineering/docs/semantics/`, one for each skill, named after it.
- **The proposals.** `skills/engineering/docs/semantics/proposals.md`, the
  sections "The six kind skills", "The six coding styles" and "grove-impl".
- **The rules of the folder.**
  `skills/engineering/plugins/engineering/conformance/rules.tsv`.
- **The common skill that the kind skills cite.** Grove's `grove` skill in
  `skills/looper/plugins/looper/skills/grove/`: `SKILL.md`,
  `references/execute.md`, `references/review.md` and
  `references/integrate-review.md`.
- **The siblings in other folders.** The cleaned-up review and integration
  kinds of `skills/requirements/` and the research kinds of
  `skills/research/`, with their records and the running logs of their
  sittings.
- **The regression screen.** `skills/scripts/regression-screen/`, whose tasks
  `py-module` and `py-config` run `coding-style-python`.
- **The method.** The running log of `coding-styles-k89`, and the cleanup
  protocol in `_corpus-review.md`. Question 9 of `review-method-k29` defines
  a substantive change, and it removes the key `paths`. Lesson L132 of
  `launcher/docs/documentation-lessons.md` holds the owner's rule on
  explicit words.
- **The shared instructions of the clarity reviewer.**
  `skills/writing/docs/clarity-reviewer.md`.

## Done when

- The review reports its findings, and it changes no file.
- The report judges the three axes: clear for a person, effective for the
  model and good for the purpose of each skill.
- Each finding names its file and passage, and the axis that it concerns.
- The report labels axis 1 as judged by a model that reads for a person, by
  lesson L41.

## Notes

The review answers these doubts.

1. **A changed rule in a style.** Most items of the styles were fragments
   with a semicolon, and the conversion made sentences of them. Compare each
   item with the original. Look for a rule whose scope, force or condition
   moved. Look hardest at these items:
   - the Python items on `pyproject.toml`, on mypy and on poetry,
   - the Elixir item on transitive dependencies,
   - the TypeScript items on errors in each layer and on the package manager,
   - the Bash and Elixir items that said "gate in CI",
   - the Rust section "Function Parameters", which moved out of "Formatting
     (rustfmt)".
2. **The rule that holds back.** Each style says that the repository's own
   configuration wins. The regression screen tests that rule with
   `py-config`. Judge whether the new opening paragraph, or any other edit,
   weakens it.
3. **The explicit words in the kind skills.** The cleanup replaced coined
   words. Examples are "the shared spine", "AFK", "HITL", "constraint 2",
   "walk-away-able" and "the doubt pass". Judge whether each new word names
   the same thing, with the same force. Judge also each word that stayed,
   such as "leaf", "kind", "handle" and "fresh context".
4. **The new explanations.** Check each explanation that the cleanup added
   against Grove's common skill or the skill that owns the term. The terms
   are a grove, a leaf, a kind, a handle, a fresh context, the common skill
   and Context7. Check also the statement that any session may stop and ask a
   person.
5. **The openings.** Each kind skill now opens with one or two sentences on
   what its session does, before the load instruction. Judge whether that
   order changes when or whether a session loads the `grove` skill.
6. **The removed key.** The cleanup removed the key `paths` from each style.
   Check in `launcher/docs/specs/skill-discovery.md` that Ravel reads no such
   key. Check also that no check or test reads it.
7. **The records.** Check that each record states the original. Look for a
   rule that a record leaves out or misstates. Look also for a statement that
   is true of the cleaned-up text but not of the original. Check each row of
   the tables "Names that changed", and each list "Edits of the cleanup".
8. **The proposals.** Challenge each one.
   - The proposal on `grove-impl` reads the section "Review ownership inside
     a picked leaf" of `references/execute.md`. Check that reading, and check
     that the section "leaf-wide review allowance" is gone.
   - The two version proposals cite official sources. Check each quoted
     sentence and its date. The fetch read the deprecation passage of the
     Python 3.14 notes only as a summary.
   - The two proposals on descriptions follow the descriptions that the
     research sitting approved. Check each proposed text against the body of
     its skill.
9. **An unflagged change.** A substantive change that the cleanup made
   without a proposal joins the proposals, for the owner.

For axis 1, give a fresh subagent only two things, as the cleanup protocol in
`_corpus-review.md` states. They are one cleaned-up skill directory and the
shared instructions of the clarity reviewer. Give each skill its own
subagent. Compare each explanation with its record.

`coding-style-python` is screened. Its simplified variant takes the text of
`HEAD`, so `screen-run` reads this cleanup after the application. The review
judges the text alone.

The integration, if the review cuts one, owns each correction.
