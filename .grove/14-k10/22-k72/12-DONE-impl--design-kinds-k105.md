# design-kinds-k105

## Goal

Clean up the three design kinds and `visual-design-discussion`. Follow the
cleanup protocol in the corpus-review brief.

## Context

- The files that this leaf covers:
  - `skills/grove-design/`, with its references and its visual guide
  - `skills/grove-review-design/` and `skills/grove-integrate-review-design/`
  - `skills/visual-design-discussion/`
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
- When `core-rules-move` put rules into one of these skills, the record and
  the proposals cover them, with issue 8's suggestions for them.
- The folder's checks and the root `check` pass.
- As the last act of the work, the review is cut with `leaf-insert` on the
  next sibling entry.

## Notes

- The original of `visual-design-discussion` is at `50056e43`, not at the
  DesignSkills snapshot.
- `core-rules-move` puts no rule into these skills. `looper-changes` adds the
  loads of `grove-design` of the new general skills of the communication and
  process folders. The record of `grove-design` describes those loads.

## Decisions (running log)

**The files differ from the snapshot only by the rule move.** On 2026-12-10,
`grove-review-design` and `grove-integrate-review-design` matched their text
at `0a294100`. `grove-design/SKILL.md` and its guide differ by the commits
`50056e43` and `349f5bf8`. The first restored the guide's opening for readers
outside Grove. The second added the load of `drawing-figures` and renamed two
pointers. `visual-design-discussion/SKILL.md` matched its text at `50056e43`.

**Four files converted whole, each as its own change.** The order was
`grove-design/SKILL.md`, its guide, `grove-review-design/SKILL.md` and
`grove-integrate-review-design/SKILL.md`. Before the conversion, the checker
found 40 hard findings in them, 31 of them in the guide's pending regions.
Both copies of the checker pass on each converted file. One copy is in the
repository, and the other is the copy that this session's gate runs.

**`visual-design-discussion/SKILL.md` needed no conversion.** Both checkers
found no hard finding in it. By step 1 of the skill's procedure for an
existing document, a clean document takes the edit directly.

**The viewer page is code, so it was not converted.** The checker reads no
HTML. Its messages are short English sentences that the cleanup leaves alone.

**The pinned phrases keep their words.** The design folder's manifest pins
three phrases of `grove-design/SKILL.md` and three of its guide. The runner
folds case, removes emphasis and code marks, and collapses white space before
it matches. So a line break inside a phrase is safe, and no row changes. The
design folder has no list of removed paraphrases, and it needs none.

**One word for each act in the guide.** "Check" now names the act that
"verify" also named, and "start" the act that "begin" also named. The
conversion kept each code block, code span, link and number. A script
compared both versions, and the one new number is step 5. The step that put
the sources in place and created the manifest became two steps.

**The tool facts became a list.** The bold paragraph of dated facts had a
departure for its length and a semicolon. The pinned first sentence stays
bold, the facts follow as a list, and the departure went.

**The kind skills follow the cleaned kinds of the other folders.** This is
the session's judgement. The requirements and engineering folders had
cleaned their kind skills, and the skillset should read as one. So each kind
skill of this leaf gains an opening that states its purpose. It explains a
kind, a leaf and the common skill in the same words. "The spine" became "the
common skill", the owner's word, as in the application
`requirements-changes-k85`.

**`grove-design` explains its deliverables and its terms.** The opening says
what a `design` session does. "(AFK)" became "normally runs with no human
present", as in the cleaned `grove-planning`. A spec, a decision record and a
test seam each have a plain statement. "Cutting implementation leaves" now
says what the leaves do, and the `planning` kind is introduced. The force of
"should" stays.

**The fallback sentence of `codebase-design` names what binds.** The pinned
sentence "Grove's artifact requirements remain binding when the skill is
absent" stays. A new sentence says that these are the rules for a spec and a
decision record, which the common skill sends the session to. The common
skill in `skills/looper` sends a session to `writing-specs` and to
`recording-decisions` under those conditions.

**The guide introduces its tools and its terms.** The guide now says who
reads it, in Grove and outside Grove. A short list introduces Structurizr,
LikeC4, PlantUML, D2, TALA, ELK, Dagre and Mermaid. The C4 model, a renderer,
the capability snapshot, the current-discussion panel, the native-size option
and the origin each gain a plain statement. "The spine's question-framing and
decision-recording procedures" now names the common skill's two procedures.
The pointer to `figure-format.md` names the skill that holds it.

**The guide states what the viewer requires of a manifest.** This is the
session's judgement, and the review can challenge it. The viewer already
refuses a manifest without a nonblank title, an intro string and a diagram.
It also refuses a diagram or a topic without its required fields. The guide
did not say so.

The new paragraph describes the viewer, and the agent's duty
does not change. So the change is not substantive.

**One timing rule was removed before it landed.** A draft of the section on
meaning said "Before you present a diagram, check". The original states no
time for that check, so the sentence now says only "Check that each diagram
means what the design means".

**`visual-design-discussion` states its purpose first.** Its first paragraph
said what the skill is not. The new opening says what it brings, and the
statement that it is not a kind follows. "Report" now says "in your reply",
the only place where a report can go in that case. The sibling path stays
word for word, because `skills/scripts/conformance.test.sh` asserts it.

**Seven headings changed, and no link uses their anchors.** A search of the
repository for each old anchor, `.grove/` included, found no link. The same
search found the guide's own anchor `#diagram-choices`, so it can find an
anchor.

**Four records.** `skills/design/docs/semantics/` gains `grove-design.md`,
`grove-review-design.md`, `grove-integrate-review-design.md` and
`visual-design-discussion.md`. The record of `grove-design` covers the guide
and the viewer. It has a section on the loads, as the task's note asks. The
loads are `drawing-figures` directly, and five general skills through the
common skill.

**Four proposals.** `proposals.md` gains three sections:

1. A plain description for `grove-design`.
2. A rule for the visual document in a session with no human present. The
   recommendation is option A: write the document, start no server, and name
   its path.
3. A plain description for `grove-review-design`.
4. A plain description for `grove-integrate-review-design`.

Each proposed description follows the approved text of its engineering
counterpart. Each proposed text passed the checker alone. The section of
`visual-design-discussion` says that it has no proposal.

**The rule move put no rule into these skills.** The task's note says so, and
the records state it. So no suggestion of issue 8 applies to them.

**No pinned statement changed.** A script compared each pinned phrase of the
ten manifests outside `target/` with the old and new text of the five files.
It found the five phrases of this folder in both versions, and no phrase of
another folder. The design folder's conformance check passed, alone and in
the aggregate, after the cleanup.

**A script compared the cleanup with the conversion.** No code block, code
span, link or number was lost. The new code spans name the kinds, the
skills and the manifest fields that the new explanations use.

**The root check passed on its second run.** This is the session's
measurement. Both runs started after the last edit of the skills, the records
and the proposals. A digest of every file under `skills/design/`, `target/`
excepted, was the same before and after both runs.

The first run exited 201. One launcher test failed:
`a_native_call_that_does_not_yield_stops_at_the_deadline` in
`rhai_limits.rs`. Its control must return within 1 second, and it did not
while 15 other tests ran beside it. Run alone, the test passed three times
out of three. This leaf changed no file of the launcher. The second run of
the root `check` exited 0, with the design folder's conformance check alone
and in the aggregate, and `check:pack-form`.

**The review is cut.** `leaf-insert` placed `design-kinds-k205`, kind
`review-impl`, on the next sibling entry, `design-decisions-k106`, before the
sitting. Its body gives the original, the conversions, the cleaned-up text,
the four records, the proposals and twelve doubts, and no conclusion of this
leaf. It asks for one clarity reviewer for each of the four skills. The
session environment holds no `GROVE_PROVIDER_EVIDENCE`, and this session is
not a legacy dispatch, so the review has no `**Creator:**` line. Live
siblings remain, so no node closes.
