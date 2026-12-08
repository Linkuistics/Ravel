# spine-loop-conversion-k112

## Goal

Convert the loop part of `grove` by the writing rules, before any cleanup edit
of the skill. Make no other edit.

## Context

- The files that this leaf covers:
  - `SKILL.md`
  - `references/bootstrap.md`, `references/driver.md` and
    `references/execute.md`
- The original text is at the snapshot commit `d6f362ff`, under
  `looper/plugins/grove/skills/grove/`.
- Question 13 of `review-method-k29`: the conversion of a skill is its own
  change, before any other edit of that skill.
- The cleanup protocol in the corpus-review brief, steps 1 to 4.
- The shared instructions of the clarity reviewer, from
  `clarity-reviewer-k62`.

## Done when

- Each file that this leaf covers is converted whole, as its own change. The
  checker passes, or a marked departure accepts each finding.
- Quotations of a person and licence texts keep their words. Upstream prose
  converts, and its provenance comment says "adapted".
- Each reworded pinned statement has its new row in the folder's conformance
  manifest, in the same change. Its retired wording is in the folder's list
  of removed paraphrases.
- The leaf made no other edit. It removed no repetition, moved no text and
  changed no meaning.
- The folder's checks and the root `check` pass.

## Notes

- The conversion of `grove` ends with `spine-documents-conversion-k115`. The cleanup
  leaves of the skill start after that leaf.
- `spine-loop-k95` cleans up these files after the conversion. Its review
  compares the snapshot text with the cleaned-up text, so it covers this
  conversion. This leaf cuts no review.
- Meaning wins over a rule. Where a rule would weaken the behaviour of the
  skill, keep the wording and mark a departure.
- The skill is too large for one session, so several leaves convert it. The
  integration `review-plan-k109` gives the reason.

## Decisions (running log)

**The four files matched the snapshot.** On 2026-12-08 each file matched its
text at `d6f362ff`, under `looper/plugins/grove/skills/grove/`. Grove had
converted parts already. `driver.md` passed the checker, and `execute.md` held
two regions marked `pending`. The conversion removed both `pending` markers and
converted their text. `SKILL.md` had 16 hard findings, and `bootstrap.md` had 5.

**Each file landed as its own change**, with `jj commit` and the file as its
fileset. That kept this running log out of the conversion changes. The order
was `bootstrap.md`, `SKILL.md`, `driver.md` and `execute.md`. The checker and
the looper folder's conformance check passed after each one.

**No pinned statement changed.** Each pinned phrase of these four files stays
word for word. The conversion split the sentences around each phrase. So no
row of the manifest changed, and the list of removed paraphrases needs no new
row. The conformance check reports 143 single-source rows and 562 loaded-path
checks, and every assertion holds. Each register line of `SKILL.md` keeps its
file pointer, because the runner builds the loaded path from those pointers.

**No provenance comment applies.** None of the four files carries a
provenance comment, a quotation of a person or a licence text.

**Marked departures, by reason.**

<!-- tc: depart synonym-rotation because this item quotes the two words that the departure concerns -->
- `SKILL.md`, the register line for `references/driver.md`: synonym rotation.
  "Launch" names the driver's act on a session, and "start" names other acts.
- `execute.md`, the heading "Verifying a claim about the repo itself":
  synonym rotation. `looper/docs/candidate-lessons.md` cites the heading by
  its words, and the rest of the file now says "check".
- `execute.md`, the paragraph of `re-run-is-confirmed-item-by-item`: synonym
  rotation. Its pinned phrase says "confirm".
- `execute.md`, the paragraph of `check-the-rescued-clause`: synonym rotation.
  "Correct" is an adjective in the pinned phrase, not the verb "fix".

**"Read, don't run" keeps its contraction.** It is the name of constraint 2,
and `looper/docs/ARCHITECTURE.md` quotes that name. The checker cannot accept
a departure from `full-words`, so no marker states this. The reason is here.

**Word changes, by rule.**

- `synonym-rotation`: in `execute.md`, "verify", "verification" and "validate"
  became "check", except in the marked heading. `copy-edit` "repairs" became
  "fixes", because the review section says "fix". "Delete" became "remove" in
  the rescued-clause paragraph. In `SKILL.md`, "verify it" became "check it",
  and "check the tree against the root brief" became "compare the tree with
  the root brief".
- `literal-sense` and `no-slang`: "earns its place" (constraint 4), "carry
  forward", "earn a Grove task", "buys", "rots against", "passed for done",
  "rule out", "throw away", "route around", "lands on the next session",
  "relaunch crank", "stand in", "chicken-and-egg", "folds in", "scrubs" and
  "move on" became literal words.
- `full-words`: "iff" became "if and only if", and "Non-negotiable, and cited
  by number" became a whole sentence.
- `condition-first`: sentences in `SKILL.md` and `execute.md` now open with
  their condition.
- `vertical-list`: the 79-word sentence on a misleading clean grep became a
  list of its four failure modes.

**One reading settled by the conversion, and one left open.** The cleanup
review should check both against the snapshot.

- Constraint 4 said "only when it earns its place — just-in-time, not few".
  It now says "only when the artifact is worth its cost", and the aim is to
  create it just in time, not to keep artifacts few.
  `BRIEF-FORMAT.md`, `SPEC-FORMAT.md` and
  `decision-records` still say "earns its place". The conversions of
  those files decide their own wording.
- `execute.md` says "substantial redesign needs a producer step and a new
  adversarial review only when independent challenge is warranted again".
  "Only when" can limit the new review alone, or both parts. A test pins the
  sentence, so the conversion kept it whole, and `spine-loop-k95` decides
  the reading.

**Defects that the cleanup owns.** The conversion left these, because each
fix changes a fact or adds teaching. `spine-loop-k95` decides them.

- `driver.md` still says "grilling". The brief of `looper-review-k71` gives
  that word to the cleanup.
- `execute.md` uses "predicate", "lane", "the combiner" and "doubt keeps its
  standalone bounded cycles" with no local explanation.

**The looper's Rust tests pin skill text too.** The first run of the root
`check` failed in three tests of `looper/crates`. They assert phrases of
`SKILL.md` and `execute.md` by exact, case-sensitive substring, and the
conversion had changed four of them. The conversion restored each phrase word
for word, and each fix went into its file's conversion change with `jj squash`.

- "When the work is done, retire the leaf" and "When the leaf is retired,
  commit it" in `SKILL.md`, from `crates/grove/tests/commit_guidance.rs`.
- Three phrases in `execute.md`, from
  `crates/grove-llm/tests/composition_guidance.rs`. The third keeps its
  original lack of a comma:
  - "outside that predicate, doubt keeps its standalone bounded cycles
    unchanged"
  - "substantial redesign needs a producer step"
  - "Research pairs retain their independent corpora and the combiner
    supplies the adversarial move"

A second run failed in `check:doubt` of the engineering pack.
`skills/engineering/scripts/doubt-composition.sh` pins two more sentences of
`execute.md`. The conversion restored both word for word. The second keeps
its semicolon under a marked departure.

<!-- tc: depart long-sentence because these items quote pinned sentences whole -->
- "substantial redesign needs a producer step and a new adversarial review
  only when independent challenge is warranted again"
<!-- tc: depart semicolon because this item quotes a pinned sentence whole -->
- "The pair is `research-a` and `research-b`; the combiner is
  `combine-research`"

A test stops at its first failed assertion, so the failures did not list every
pin. A scan then took every quoted string literal from the code, script and
data files of the repository, `.grove/` excepted. It listed each literal that
the snapshot of the four files held and the converted files did not. The first
scan read double quotes alone, and so it missed the shell script's
single-quoted phrases.

The widened scan was seen to fail. Against the committed `execute.md`, before
the second fix, it reported both phrases of the shell script. After the fix, it
reported only `<!-- tc: on -->`, a literal of the checker's own code, not a
pin. The later conversion leaves of `grove` need the same scan, because
`rules.tsv` is not the only pin on this text.

**The checks pass.** The looper folder's checks passed after the last
conversion. The ShellCheck lint, the conformance run and the 163 controls all
passed. The third run of the root `check` exited 0, after the fixes above. It
ran every component, from the launcher to the Visualiser. The looper reported
all 18 principal checks passed, and the doubt composition reported 7
assertions and 16 controls passed.

**This leaf cuts no review, and it names no provider evidence.** No live
review names this leaf, and this session carries no provider evidence.
