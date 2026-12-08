# spine-formats-conversion-k114

## Goal

Convert the format part of `grove` by the writing rules, before any cleanup edit
of the skill. Make no other edit.

## Context

- The files that this leaf covers:
  - `TASK-FORMAT.md`, `BRIEF-FORMAT.md` and `CONTEXT-FORMAT.md`
  - `ADR-FORMAT.md` and `SPEC-FORMAT.md`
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
- `spine-formats-k97` cleans up these files after the conversion. Its review
  compares the snapshot text with the cleaned-up text, so it covers this
  conversion. This leaf cuts no review.
- Meaning wins over a rule. Where a rule would weaken the behaviour of the
  skill, keep the wording and mark a departure.
- The skill is too large for one session, so several leaves convert it. The
  integration `review-plan-k109` gives the reason.

## Decisions (running log)

**The five files matched the snapshot.** On 2026-12-09 each file matched its
text at `d6f362ff`, under `looper/plugins/grove/skills/grove/`. The checker
reported 28 hard findings in `TASK-FORMAT.md`, 22 in `BRIEF-FORMAT.md`, 17 in
`SPEC-FORMAT.md`, 11 in `ADR-FORMAT.md` and 3 in `CONTEXT-FORMAT.md`. Each file
has fewer than 3,000 prose words, so each converted whole.

**Each file landed as its own change**, with `jj commit` and the file as its
fileset. The order was `CONTEXT-FORMAT.md`, `ADR-FORMAT.md`, `SPEC-FORMAT.md`,
`BRIEF-FORMAT.md` and `TASK-FORMAT.md`. Both copies of the checker passed after
each one: the repository's copy and the copy that this session's gate runs.
The two copies differ, so the session ran both.

**No pinned statement changed.** Each pinned phrase of the five files keeps
its words. The conversion split the sentences around each phrase. So no row
of the manifest changed, and the list of removed paraphrases needs no new row.
The looper folder's conformance check reports 143 single-source rows and 562
loaded-path checks, and every assertion holds. The 163 controls pass.

Two pinned phrases now start or continue a sentence with a different case.
"What binds without it is stated here" in `ADR-FORMAT.md` starts its own
sentence. "Five fields, all parsed" in `TASK-FORMAT.md` now follows "The name
has". `plugin_fallback.rs` and the conformance runner both fold case and strip
the marks `*`, `_` and spaces before they match, and both passed.

<!-- tc: depart semicolon because this paragraph quotes the pinned sentence whole -->
**One marked departure.** In `BRIEF-FORMAT.md`, the bold sentence "The node
file is mandatory; its body is freeform" keeps its semicolon. The manifest
pins it as the wording of `every-node-carries-a-brief`. A control in
`skills/scripts/conformance.test.sh` drops its line by that phrase, so the
phrase also stays on one physical line.

**One provenance comment changed.** The comment of `CONTEXT-FORMAT.md` said
"bundled in grove from", and it now says "adapted in grove from". The rest of
that comment is unchanged. The comments in `BRIEF-FORMAT.md` and
`SPEC-FORMAT.md` already said "adapted". No file quotes a person or holds a
licence text. The example questions in `CONTEXT-FORMAT.md` are invented
examples, so they converted too.

**Code blocks are unchanged.** The templates of the five files are code, which
the writing rules leave alone. They keep the American forms "organization",
"Fulfillment" and "behavior". Tests also pin parts of them, such as
`# Context Map` and the `**Creator:**` example lines.

**The kind table of `TASK-FORMAT.md` is unchanged, byte for byte.**
`looper/testing/support.rs` parses it, and `session_kind_guidance.rs` checks
its rows against the shipped kinds. The table of name fields above it
converted, because no test parses it.

**Pins outside the manifest.** A scan took every quoted literal from the
code, script and data files of the repository, `.grove/` excepted. It listed
each literal that a file held before its conversion, and then each one that the
converted file lost. These pins bind the five files, and each stays word for
word:

- `crates/grove-llm/tests/composition_guidance.rs` pins five phrases of
  `TASK-FORMAT.md` by exact case, with their bold marks. It pins "There is one
  node species, and it always has one" in `BRIEF-FORMAT.md`. It also forbids
  some retired phrases, such as "parsed by nothing".
- `crates/grove-llm/tests/session_kind_guidance.rs` requires each shipped kind
  name in `TASK-FORMAT.md`. It forbids a count of the whole kind set with a
  cardinal from "fifteen" to "twenty-five".
- `crates/grove/tests/plugin_fallback.rs` pins the binding sentences of the
  citations in `ADR-FORMAT.md` and `SPEC-FORMAT.md`. It also pins "write one
  only when all three hold" and "prefer existing seams to new ones".

The scan reported only the two case changes above, and no other loss. Its
control was seen to fail: against a scratch copy of `CONTEXT-FORMAT.md` with
"Never batch" changed to "Never group", it reported that pin.

**Readings that the conversion settled.** The cleanup review should check each
one against the snapshot.

- `ADR-FORMAT.md` said that "a reader of either artifact can then trace the
  chain". The conversion reads "then" as "with the bridge".
- `BRIEF-FORMAT.md` said "(`leaf-decompose` inherits the parent's kind)" inside
  a sentence about who writes a brief. It is now a sentence of its own, "In
  that case, `leaf-decompose` inherits the parent's kind".
- `SPEC-FORMAT.md` ended the snippet exception with "Not a working demo." It
  now says "The snippet is not a working demo."
- `SPEC-FORMAT.md` said "the fewer seams across the codebase the better". It
  now says "Use as few seams across the codebase as you can", as the third of
  the three rules. Its list now has the lead-in "Three rules govern the seams".
- `TASK-FORMAT.md` opened with one sentence for the three kinds of conduct. It
  now names them as "Three questions are conduct, not grammar".
- "Earns its place" became "is worth its cost", as the loop leaf wrote for
  constraint 4. "Earns a record" became "justifies a record", and "does not
  earn another level" became "does not justify another level".
- `BRIEF-FORMAT.md` said "a review chain's steps are flat siblings each
  session cuts as its last act". The conversion kept that reading. Each
  session cuts its step as the last act of that session.

**Word changes, by rule.**

- `synonym-rotation`: in `TASK-FORMAT.md`, "the deleted step suffix" became
  "the removed step suffix", because the file says "removed" for a line. In
  `ADR-FORMAT.md`, "drop each pointer" became "delete each pointer", as for a
  record. "Validates" became "checks" in `BRIEF-FORMAT.md`.
- `phrasal-verb`: "signs off on" became "approves", and "call it out" became
  "record it".
- `literal-sense` and `no-slang`: "exiles", "has bought a second search path
  for nothing", "acceptable collateral", "die with `.grove/`", "the area you
  are touching" and "pick" became literal words.
- `full-words`: "iff" became "if and only if". The forms "don't", "You're",
  "e.g." and "max" became whole words.
- `vertical-list` and `dangling-conjunction`: seven runs are now lists. In
  `ADR-FORMAT.md` they are the three conditions of the ADR test and the four
  parts of a minimal record. In `SPEC-FORMAT.md` they are the four edits of
  the spec set and the three seam rules. In
  `TASK-FORMAT.md` they are the three conventions, the parts of the kind set
  and the two tokens that Grove spells.

**Defects that the cleanup owns.** The conversion left these, because each
change adds teaching or changes a fact. `spine-formats-k97` decides them.

- `SPEC-FORMAT.md` still says "grill" and "grilling", and the provenance
  comment of `CONTEXT-FORMAT.md` names `grilling.md`. The brief of
  `looper-review-k71` gives that word to the cleanup.
- `BRIEF-FORMAT.md` points twice to "SKILL.md, "Retire"". The spine's
  `SKILL.md` has no section of that name.
- `TASK-FORMAT.md` cites "task-tree-scheme §5", which names no file.
- Several terms have no local explanation: "forcing function" in
  `CONTEXT-FORMAT.md`, "species", "the Retire cascade" and
  "flat-lazy-review" in `BRIEF-FORMAT.md`, and "HITL/AFK", "installed-v22"
  and "the grow verbs" in `TASK-FORMAT.md`.
- Design history that no agent acts on stays. In `BRIEF-FORMAT.md` it is
  "Nothing composes leaves into a node any more". In `TASK-FORMAT.md` it is
  "no longer uniform", "the removed step suffix" and "a table with two columns
  plus the producer invited the other reading".

**The checks pass.** After each conversion, the Rust tests that read the file
passed. The looper folder's checks passed after the last one: the ShellCheck
lint, the conformance run and the 163 controls.

The root `check` then exited 0 on the last conversion, in one run. It ran every component, from the launcher
to the Visualiser. The launcher ran 518 tests, and all passed. The looper
reported all 18 principal checks passed, and the doubt check of the
engineering pack passed.

**This leaf cuts no review, and it names no provider evidence.** No live
review names this leaf, and this session carries no provider evidence. The
node `looper-review-k71` still holds live leaves, so no node closes.
