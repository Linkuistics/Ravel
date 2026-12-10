# design-crafts-k104

## Goal

Clean up `cli-tool-design`, `codebase-design` and `decision-records`. Follow
the cleanup protocol in the corpus-review brief.

## Context

- The files that this leaf covers:
  - `craft/cli-tool-design/`
  - `craft/codebase-design/`
  - `craft/decision-records/`
- The original text is at the snapshot commit `0a294100`, under
  `skills/design/plugins/design/`.
- The shared instructions of the clarity reviewer, from
  `clarity-reviewer-k62`.

## Comparisons

- The review compares the original text at `0a294100` with the cleaned-up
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

## Notes

- By the design of `core-rules-move`, `decision-records` moves to the process
  folder at this folder's sitting. It merges there with Grove's format of
  decision records. Write that move as a proposal.
  `docs/adr/skills-are-layered-by-subject.md` states the design.

## Decisions (running log)

**The files matched the snapshot.** On 2026-12-10 the five prose files of
the three skills matched their text at `0a294100`. No commit since then had
changed them. Before the conversion, the checker found 88 hard findings in
them. The licence file of `decision-records` is a licence text, so it was not
converted.

**Each file converted whole, as its own change.** The order was
`cli-tool-design/SKILL.md`, its audit reference, `codebase-design/SKILL.md`,
its examples reference and `decision-records/SKILL.md`. Each change holds one
file. Both copies of the checker pass on each file. One copy is in the
repository, and the other is the copy that this session's gate runs.

**The descriptions keep their words.** Question 9 of `review-method-k29`
counts a changed description as substantive. The checker reads the front
matter, and two descriptions had a long sentence. The conversion split each
into sentences and changed no word, as `model-led-core-conversion-k116` did.
The cleanup proposes a plain description for each skill.

**Two departures, both for `synonym-rotation`.** Each marker states its
reason. In `codebase-design/SKILL.md`, "contract or integration checks" names
a kind of test, and "verify" names the act. In the examples reference,
"validate" names a phase of the inspected code.

**Other word choices.** Where a word of one group had the same sense, the
conversion used one word. In both files of `codebase-design`, "verify" now
names the act that "check" and "confirm" also named. "Removing" now matches
"remove", and "earns its keep" became "pays for itself", as in
`model-led-development`. "Tradeoffs" became "trade-offs", and no link used
the two old anchors. The heading "Non-interactive when stdout isn't a TTY"
spells out "is not".

**No other edit.** The conversion kept every link, code span, code block and
citation key. Each quoted example decision keeps its words on one line, so
that the checker masks it. Two runs of parallel items became lists: the four
moves of a rework in `decision-records`, and the kinds of decision that clear
the test. The subjects of `tool llm-instructions` and the tasks of the audit
reference became lists too.

**No pinned statement.** A script compared each pinned phrase of the seven
conformance manifests outside `.grove/` and `target/` with the five files. It
found none, in the original text or in the converted text. Its first version
also found nothing in `grove-design`, which holds pinned phrases. A phrase
can wrap across lines, so the script now ignores line breaks. It then found
five phrases in `grove-design` and still none in this leaf's files.

No link outside the skills uses an anchor inside them.

**Each skill gains an opening.** Each opening says when the skill applies and
what it covers. None of the three had one. `cli-tool-design` also separates
its two roles. "You" designs the tool, and "an agent" is the program, driven
by a language model, that later runs it. The old title, "CLI Design
Guidelines for LLM Agents", read as guidelines for the agent that designs.

**Explicit words replace the coined ones.** By lesson L132, the cleanup
replaced these words, and the records list each pair:

- In `cli-tool-design`: "LLM-friendliness", "CLI surface", "recurse",
  "partial-failure semantics", "mutating command", "prefix-typed",
  "round-trippable" and "your fault".
- In `decision-records`: "tombstone", "gate with a key", "status framing"
  and "VCS".
- In `codebase-design`: "Deepening a cluster" in a heading. The term stays in
  the section, with a plain statement first.

**The field's terms of `codebase-design` stay.** "Deep module", "seam",
"enabling point", "entanglement" and the rest come from the three authors.
The glossary explains each, and the examples reference now explains the four
that it uses. "Leverage" and "locality" are the skill's own words, and the
glossary explains them. No explicit word does their job.

**Two statements are made explicit, not proposed.** The schema rule of
`cli-tool-design` now says "patch and minor versions". The original put
breaking changes in major versions, and the audit's list of anti-patterns
already named minor versions. "Say which of the three excused it" now says
where: in the design or the audit. Neither changes what the agent does.

**The authors and Linkuistics are introduced.** `codebase-design` named
Ousterhout, Hickey, Feathers and "Linkuistics synthesis" without a word on
who they are. The provenance record gives their full names and their
subjects. Each key such as `O2` is now explained before the glossary uses it.

**Grove is introduced where the skill names it.** `codebase-design` names a
Grove session. One sentence now says what Grove is.

**Four proposals.** `proposals.md` gains three sections:

1. A plain description for `cli-tool-design`.
2. An audit line on identifiers that agrees with item 10 of
   `cli-tool-design`. The line now requires a prefix on every identifier.
3. A plain description for `codebase-design`.
4. The merge of `decision-records` into `recording-decisions`, as the task's
   note asks. It lists six parts of the move. The two texts disagree on
   whether every record names its rejected alternative. The recommendation
   is the format's rule, option A.

Each proposed description passed the checker as prose.

**Three records.** `skills/design/docs/semantics/` gains `cli-tool-design.md`,
`codebase-design.md` and `decision-records.md`. Each states the rules, the
prohibitions, the freedoms, the reasons, the renamed words and the open
points of its skill.

**A script compared the two versions.** It counts each code span, link and
number of the original files and of the cleaned-up files. Nothing of the
original is lost, and each code block is unchanged. The new items are
`--help` in the loop, and code font for the command names and the `code`
field in the audit. `O2` in the new explanation and the example slug complete
the list.

A damaged copy showed that the script reports a lost link and a lost `O2`. Its first version
compared sets, so it missed the second.

**The root check passed.** After the last edit of the skills, the records and
the proposals, the root `check` passed with exit 0. That includes the design
folder's conformance check, alone and in the aggregate, and
`check:pack-form`. A digest of every file under `skills/design/`, `target/`
excepted, was the same before and after the run.

**The review is cut.** `leaf-insert` placed `design-crafts-k203`, kind
`review-impl`, on the next sibling entry, `design-kinds-k105`, before the
sitting. Its body gives the original, the cleaned-up text, the three records,
the proposals and ten doubts, and no conclusion of this leaf. It asks for one
clarity reviewer for each skill. The session environment holds no
`GROVE_PROVIDER_EVIDENCE`, and this session is not a legacy dispatch, so the
review has no `**Creator:**` line. Live siblings remain, so no node closes.
