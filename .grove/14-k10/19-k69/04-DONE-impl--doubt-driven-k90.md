# doubt-driven-k90

## Goal

Clean up `doubt-driven-development`. Follow the cleanup protocol in the
corpus-review brief.

## Context

- The files that this leaf covers:
  - `craft/doubt-driven-development/`, with its references
- The original text is at the snapshot commit `9d1911bf`, under
  `packs/engineering/plugins/engineering/`.
- The shared instructions of the clarity reviewer, from
  `clarity-reviewer-k62`.

## Comparisons

- The review compares the original text at `9d1911bf` with the cleaned-up
  text, against the record of intended semantics.
- The regression screen compares the original, simplified and no-guidance
  variants of `doubt-driven-development` on its two tasks: Claude Code, three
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

- The procedure adapts an upstream skill. Its licence notice stays with the
  text that it covers.

## Decisions (running log)

**Two of the three files are the snapshot text.** On 6 December 2026, both
reference files were byte for byte the files at `9d1911bf`. `SKILL.md`
differs in its section "Composition with Grove" and in one item of its
checklist. `looper-skills-k58` made that change on 29 November 2026, with the
owner's agreement, to match Grove's current review routing. The record of
intended semantics states the rules of the snapshot and names this change.

**`SKILL.md` converts whole in this session.** The checker counts 2,785
prose words and 60 hard findings. Both are inside the limits for one session,
so no part needs a `pending` region.

**The doubt check pins the wording.** `check:doubt` holds about twenty exact
phrases of `SKILL.md`, its heading "Composition with Grove" included, and
its controls mutate some of them. The conversion keeps each pinned phrase
word for word, so the check needs no change.

**Each file converted as its own commit.** On 6 December 2026 this leaf
converted `SKILL.md`, then `references/harness-spawns.md`, then
`references/measured-workstream.md`. Each commit holds one file. The checker
passed on each file after its commit. The checker is the copy in
`skills/writing/`, run through mise. The doubt check and its 16 controls
passed after the conversion of `SKILL.md`.

**The description splits into sentences.** The checker reads the description
as prose, and no marker can stand in front matter. As in `editorial-skills-k77`
and `requirements-skills-k83`, the conversion split it into sentences with the
same meaning. The word "check" became "verify", so the description uses one
verb.

**Two marks stay in `SKILL.md`.** The checker reads "check" and "verify" as
one action. The doubt check pins "Routine checks", and "survived
verification" names a category of the measurement, so both words stay. The
checker also pairs the adjective "correct" with the verb "fix". Each pair has
one marked departure.

**The prompt for the reviewer stays word for word.** The skill tells the agent
to paste it verbatim, and it is in a code block. The checklist and the example
claim stay too.

**The table of `measured-workstream.md` gains a header word.** The checker
reads a table only when each separator cell has three dashes. The separators
`--:` became `---:`, and the empty header cell became "Count".

**The record states the aligned rule for Grove.** The owner chose the
alignment of "Composition with Grove" on 29 November 2026. So the record
states that rule as the intended one. Its section "Changes before this
cleanup" gives the snapshot's budget of one reviewer for each leaf.

**The source keys came from a removed survey.** `gstack-G2`,
`superpowers-G4` and `wshobson-G2` named findings of Grove's
`docs/research/skill-repo-prior-art.md`. Grove commit `3699e04a1ed` removed
that file on 1 August 2026, so no reader can decode the keys. The cleanup
replaced them with the three project names, and it kept the claim. In the
survey, the wshobson finding was about preset teams of reviewers, not about
the rule on bias. The record names that as an open point.

**The cleanup edits keep every rule.** They come after the three conversion
commits, in the leaf's own commit.

- `SKILL.md` gains an opening that says what the skill makes the agent do,
  and a statement of a fresh-context reviewer.
- "Composition with Grove" gains a statement of Grove, a leaf, a mandate and
  a `review-*` leaf.
- Metaphors and coined words became explicit words. The record's table
  "Names that changed" lists each pair. "Charter" became "task statement",
  because "the reconciler's contract" also used the name of the CONTRACT that
  the reviewer receives.
- The step names CLAIM to STOP, "aimed" and Grove's names stay.
- The key `assumes-personal-setup` goes, by question 9 of
  `review-method-k29`.
- `references/harness-spawns.md` states what a harness, Codex and pi are. It
  no longer names Claude Code's subagent tool "Task".
- `references/measured-workstream.md` explains the allowance of one
  in-session reviewer that Grove then gave each producer. It also explains a
  chain, a Quint invariant, the sign σ and the elastic unit.
- A first draft said "In one channel" where the original said "Where the
  reviewer wrote". That widened the claim, because the reviewer wrote only
  five of the nine task statements. The cleanup restored the scope.

**Four proposals.** `skills/engineering/docs/semantics/proposals.md` holds
them in the section "doubt-driven-development":

1. A plain description.
2. The file of spawn commands makes cross-model review optional, as the body
   does.
3. A general instruction replaces the owner's own spawn commands. The
   recommendation is option A.
4. The rule on nested dispatch applies only on a harness that forbids it. The
   source is the Claude Code note of the Superpowers skills. The cleanup did
   not read Claude Code's official documentation, and the proposal says so.

Each proposed text passed the checker as prose.

**The README changes twice.** Its table "Documents" lists the new record.
Its sentence on "Composition with Grove" said that the section yields to
"Grove's review allowance". It now says "Grove's review routing", because
`looper-skills-k58` replaced the allowance.

**`PROVENANCE.md` stays as it is.** It says that it keeps "the claim-level
source keys used inside `SKILL.md` files". The skill no longer uses such
keys. The sentence is outside this leaf's files, so the record does not
claim it, and the sitting can decide it.

**The root check passed on its second run.** The first run failed in the
launcher's tests, on `worker_reap_admission_recovered_poll_success`. That test
waited 1,000 ms for a Lua worker, and under the full parallel suite the worker
took 1.2 seconds. Alone, the test passed three times, in 0.56 to 0.78 seconds.
This leaf changed no launcher file.

The second run passed every step, with the
doubt check's 7 assertions and 16 controls, `check:pack-form` and the
regression screen. A digest of every file under `skills/engineering/` was the
same before and after each run. The test's narrow margin is a launcher matter,
outside this leaf.

**The review is cut.** `leaf-insert` placed `doubt-driven-k151`, kind
`review-impl`, on the next sibling entry, `project-tools-k91`, before the
sitting. Its body gives the original, the cleaned-up text, the record, the
proposals and eleven doubts, and no conclusion of this leaf. The session
environment holds no `GROVE_PROVIDER_EVIDENCE`, and this session is not a
legacy dispatch, so the review has no `**Creator:**` line.
