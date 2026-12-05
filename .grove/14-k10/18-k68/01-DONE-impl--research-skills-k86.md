# research-skills-k86

## Goal

Clean up the four skills of the research folder. Follow the cleanup protocol
in the corpus-review brief.

## Context

- The files that this leaf covers:
  - `skills/research-family/`
  - `skills/grove-research-a/`, `skills/grove-research-b/` and
    `skills/grove-combine-research/`
- The original text is at the snapshot commit `2136d0de`, under
  `packs/research/plugins/research/`.
- The shared instructions of the clarity reviewer, from
  `clarity-reviewer-k62`.

## Comparisons

- The review compares the original text at `2136d0de` with the cleaned-up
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
- The folder's checks and the root `check` pass.
- As the last act of the work, the review is cut with `leaf-insert` on the
  next sibling entry.

## Decisions (running log)

**Each file converted as its own commit.** On 6 December 2026 this leaf
converted the four files in this order: `research-family`,
`grove-research-a`, `grove-research-b` and `grove-combine-research`. The text
before this leaf was the snapshot text, byte for byte, with only the move to
`skills/`. Each commit holds one file. After each commit, the checker passed,
and the folder's conformance check passed alone and with Grove's core.

**The checker is the one in this repository.** This leaf runs the copy of
`ste-lint.py` in `skills/writing/`, through mise, as the folder's checks do.

**No row of the manifest changes.** The manifest owns eight rules of the
folder, and no row pins a phrase. So the folder needs no list of removed
paraphrases.

**The descriptions stay as they are.** Each description passes the checker.
Question 9 of `review-method-k29` counts a changed description as
substantive. So proposal 1 gives a plain description for each skill.

**The cleanup edits keep every rule.** Some edits explain a word or a name
that a person outside Grove cannot decode. Others replace a coined word with a
more explicit word, or add a heading or an opening.

- Each skill now opens with what its session does. The load instruction
  follows that one sentence, and it is still the first instruction.
- Each skill says what a grove, a leaf and a kind are. The two halves and the
  combiner call the `grove` skill "the common skill", as the requirements
  skills do.
- `research-family` gains a heading and an opening. It explains a pair and
  the placeholder `<slug>`. Its record lists each word that changed.
  Examples are "AFK", "grilling", "corpus", "brief", "clobber" and "the
  adversarial move".
- `grove-combine-research` gains two headings. The sentence "What follows
  belongs to `combine-research`" now comes after the explanation of the
  `grove` skill, and still before the kind's own rules.
- "Neither researcher is adversarial" became "Neither researcher looks for
  the other's errors". "A red flag" became "a warning sign". Both name the
  same rule.

**Two first drafts overstated the original, and the cleanup corrected
them.** One draft said that a pair brings a second model's knowledge. That
holds only when the owner's configuration starts different models, so the
text keeps the original claim. Another draft made the clause on a single
survey non-restrictive. It is restrictive again, as in the original.

**Four records of intended semantics.** One record for each skill, in
`skills/research/docs/semantics/`. Each record states the rules of the
snapshot text, as the integration `requirements-skills-k140` asked for the
requirements records. Each record lists the names that the cleanup changed.
Each names the snapshot path, the ResearchSkills commit and the Grove commit.
No skill adapts upstream prose.

**Five proposals.** `proposals.md` holds them:

1. A plain description for each of the four skills.
2. Say how the rule against new leaves meets a leaf that is too big. The
   recommendation is option A: no leaves for new work, and the common skill's
   decomposition still applies.
3. Each researcher builds its survey from its own search, and leaves the
   other survey's file unread. This also covers a `-b` survey added later.
4. A note of silence names the places that the search looked in and its
   terms.
5. The combiner records each disagreement and the independence of each
   agreement in the combined document.

Proposals 4 and 5 put existing practice into the text. The surveys and
combined documents in `launcher/docs/research/` and `looper/docs/research/`
already do both. Each proposed text passed the checker as prose, one fenced
block at a time.

**One open point has no proposal.** The path `docs/research/` does not say
what it is relative to. The paths of Grove's common skill have the same gap,
so the review of Grove's core owns it.

**The README lists the new documents.** `skills/research/README.md` gains a
section "Documents", as the requirements README has. Its paragraph "Layout"
names `docs/` among the files that the pack does not deliver. The README
passed the checker before the edit, so it needed no conversion.

**The root check passed.** One run of the root `check` passed every step,
after the last edit of the skills, the records and the README. The run
included the folder's conformance check, `check:pack-form` and
`check:regression-screen`. A digest of every file under `skills/research/`
was the same before and after the run.

**The review is cut.** `leaf-insert` placed `research-skills-k146`, kind
`review-impl`, on the next sibling entry, before the sitting
`research-decisions-k87`. Its body gives the original, the cleaned-up text,
the four records, the proposals and seven doubts, and no conclusion of this
leaf. The session environment holds no `GROVE_PROVIDER_EVIDENCE`, and this
session is not a legacy dispatch, so the review gets no `**Creator:**` line.
