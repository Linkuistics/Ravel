# spine-growth-conversion-k113

## Goal

Convert the growth part of `grove` by the writing rules, before any cleanup edit
of the skill. Make no other edit.

## Context

- The files that this leaf covers:
  - `references/decompose.md`, `references/retire.md` and
    `references/commit.md`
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
- `spine-growth-k96` cleans up these files after the conversion. Its review
  compares the snapshot text with the cleaned-up text, so it covers this
  conversion. This leaf cuts no review.
- Meaning wins over a rule. Where a rule would weaken the behaviour of the
  skill, keep the wording and mark a departure.
- The skill is too large for one session, so several leaves convert it. The
  integration `review-plan-k109` gives the reason.

## Decisions (running log)

**The three files matched the snapshot.** On 2026-12-08 each file matched its
text at `d6f362ff`, under `looper/plugins/grove/skills/grove/references/`. The
checker reported 110 hard findings in `decompose.md`, 40 in `retire.md` and 10
in `commit.md`. `decompose.md` has more than 3,000 prose words, so the writing
skill would convert it in parts. This leaf's "Done when" asks for each file
whole, so the session converted it whole.

**Each file landed as its own change**, with `jj commit` and the file as its
fileset. The order was `commit.md`, `retire.md` and `decompose.md`. Both copies
of the checker passed after each one: the repository's copy and the copy that
this session's gate runs.

**No pinned statement changed.** Each pinned phrase of the three files stays
word for word. The conversion split the sentences around each phrase. So no
row of the manifest changed, and the list of removed paraphrases needs no new
row. The looper folder's conformance check reports 143 single-source rows and
562 loaded-path checks, and every assertion holds.

<!-- tc: depart semicolon because this paragraph quotes the pinned heading whole -->
**One marked departure.** In `decompose.md`, the heading "Flat siblings are the
default; a node must earn its context" keeps its semicolon. The manifest pins
it as the wording of `task-placement-before-depth`.

**No provenance comment changed.** The two comments in `decompose.md` already
say "adapted", and the conversion kept both. None of the three files quotes a
person or holds a licence text.

**Pins outside the manifest.** The previous leaf found that code and scripts pin
skill text too. These pins bind the three files, and each stays word for word:

- `crates/grove/tests/commit_guidance.rs` matches its phrases case-sensitively.
  The first draft put a capital at the start of "in jj the working copy *is* a
  commit" and "the `using-jujutsu` skill". The test failed, and the conversion
  restored the lower-case forms.
- `crates/grove/tests/plugin_fallback.rs` pins the binding sentence of the
  `using-jujutsu` citation and two more sentences of `commit.md`. It also pins
  "ADR-FORMAT.md carries how a set is reworked" in `retire.md`, and "path:line"
  in `decompose.md`.
- `crates/grove/tests/retire_guidance.rs` and
  `crates/grove-llm/tests/composition_guidance.rs` pin phrases of `retire.md`
  and `decompose.md`, some with their bold marks.
- `skills/scripts/conformance.test.sh` drops the whole line that holds
  "names its provider evidence on that producer", and the line that holds
  "producer you finished, so take". Each phrase stays on one physical line of
  `retire.md`. Otherwise the control would drop nothing.
- `skills/engineering/scripts/doubt-composition.sh` pins three phrases of
  `decompose.md`.

**The scan for lost pins, and its repair.** The scan takes every quoted literal
from the code, script and data files of the repository, `.grove/` excepted. It
lists each literal that the snapshot text held and the converted text does not.
The first version paired quote marks across lines, so an odd quote in a comment
shifted every later pair.

Its control against a copy of `commit.md` without
"Nothing needs staging first" reported nothing. The repaired version strips
comments and pairs quotes within one line. The same control then reported the
pin in `commit_guidance.rs`. A second control, against a copy of `decompose.md`
with "cross-leaf grammar" broken, reported the pin in `composition_guidance.rs`.

Against the three committed files, the scan reported only literals that pin
nothing here. Two came from a vendored Python environment, and one from the
launcher's code. "Prefer bounded subagents" is a pin of `execute.md`, not of
`decompose.md`. The scan cannot see a string literal that spans lines without a
continuation mark, so the tests stay the final check.

**Readings that the conversion settled.** The cleanup review should check each
one against the snapshot.

- `retire.md` said "nonblank single-line provider, policyVersion and kind". The
  adjectives could bind the provider alone, or all three fields. Grove's
  `looper/docs/grove-provider-evidence.md` says that every required field is
  nonblank, so the list now binds all three.
- `decompose.md` said that every entry "is the one node species and the one
  leaf species". The conversion reads "or", because one entry cannot be both.
- `decompose.md` said "Steps are appended at the parent's next free position".
  It now names `leaf-add` as the verb that appends them.
- `decompose.md` said "an integration is cut where `pick` reaches it next". It
  is now a command, followed by the two steps of the condition.
- "Earn" in `decompose.md` became "justify", except in the pinned heading and in
  "is earned by a question load-bearing enough", which is pinned too. The
  previous leaf wrote "is worth its cost" for constraint 4. The cleanup can
  choose one wording for both.

**Word changes, by rule.**

- `synonym-rotation`: in `retire.md`, "delete" became "remove", "corrected"
  became "repaired", "erases" became "abandons", and "begins" became "is a
  prefix of". In `decompose.md`, "verified" became "checkable" or "check",
  "validates" became "checks", "fix" became "repair" or "solve", and "starts
  with" became "the first kind of".
- `literal-sense` and `no-slang`: ten phrases became literal words. They are
  "blast radius", "learned the hard way", "argue yourself into", "graduate",
  "dies", "expensive to unpick", "wearing a different hat", "sequence ahead",
  "buys" and "folds it in".
- `spelling`: "Externalize" became "Externalise", and "behavior" became
  "behaviour".
- `vertical-list`: five runs of prose are now lists. In `retire.md` they are
  the receipt conditions, the three wrong choices of a doubted leaf and the
  actions of a node close's last step. In `decompose.md` they are the stalled handoff
  and the expand, migrate and contract stages.

**Defects that the cleanup owns.** The conversion left these, because each change
adds teaching or changes a fact. `spine-growth-k96` decides them.

- `decompose.md` still says "grilling". The brief of `looper-review-k71` gives
  that word to the cleanup.
- Several terms have no local explanation: "AFK", "cascade" and "the combiner"
  in these files, "lane" in `commit.md`, and "task-tree-scheme §5", which
  names no file.
- `retire.md` ends a sentence with "(pruning)", and the reader cannot tell what
  the word adds. Its "its caller implementation" can refer to the receipt or
  to the body grammar.
- `decompose.md` says "which of the two a dim thought gets". The two are a leaf
  and a horizon note, but the text names them only later.

**The checks pass.** After each conversion, the Rust tests that pin the file
passed, and the looper folder's checks passed. Those checks are the ShellCheck
lint, the conformance run and the 163 controls. The engineering pack's doubt
check also passed.

The root `check` then exited 0 on the last conversion. It ran
every component, from the launcher to the Visualiser. The launcher ran 518 tests,
and all passed. The doubt composition reported 7 assertions and 16 controls
passed.

**This leaf cuts no review, and it names no provider evidence.** No live review
names this leaf, and this session carries no provider evidence.
