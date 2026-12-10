# design-kinds-k205

**Reviews:** design-kinds-k105

## Goal

Challenge the cleanup of the three design kinds and of
`visual-design-discussion`. `grove-design` is the skill of a Grove `design`
session. Its guide tells an agent how to lead a design discussion with
diagrams. `grove-review-design` and `grove-integrate-review-design` point a
session to the shared procedures of review and integration.
`visual-design-discussion` brings the guide to work outside Grove.

A lost rule here changes what a design session delivers, or how it presents
its diagrams to a person. It can also change how work outside Grove reaches
the guide.

## Context

- **The original text.** The snapshot commit `0a294100`, under
  `skills/design/plugins/design/skills/`, for `grove-design/SKILL.md`,
  `grove-design/references/visual-design-discussion.md`,
  `grove-review-design/SKILL.md` and `grove-integrate-review-design/SKILL.md`.
  Commits `50056e43` and `349f5bf8` changed the first two files before this
  cleanup. The original of `visual-design-discussion/SKILL.md` is at commit
  `50056e43`. The text just before the cleanup is at commit `f307b418`.
- **The conversions.** Four commits of `design-kinds-k105` converted four
  files first, one file each. Compare each conversion commit with the text
  before it too. `visual-design-discussion/SKILL.md` had no conversion
  commit.
- **The cleaned-up text.** The same five files at the task commit of
  `design-kinds-k105`. `grove-design/assets/diagram-viewer.html` did not
  change.
- **The contract.** The records of intended semantics in
  `skills/design/docs/semantics/`: `grove-design.md`,
  `grove-review-design.md`, `grove-integrate-review-design.md` and
  `visual-design-discussion.md`.
- **The proposals.** `skills/design/docs/semantics/proposals.md`, the
  sections "grove-design", "grove-review-design",
  "grove-integrate-review-design" and "visual-design-discussion".
- **The skills that these skills load or name.** Grove's common skill in
  `skills/looper/plugins/looper/skills/grove/`, with `references/review.md`
  and `references/integrate-review.md`. The general skills
  `drawing-figures` and `writing-documents` in
  `skills/communication/plugins/communication/craft/`. The cleaned kinds
  `grove-review-impl` and `grove-integrate-review-impl` of the engineering
  folder, whose wording the family kinds follow.
- **The provenance and the checks.** The design folder's `README.md`, its
  conformance manifest `plugins/design/conformance/rules.tsv`, the decision
  record `docs/adr/outside-grove-the-visual-guide-is-read-in-place.md` and
  the sibling-path test in `skills/scripts/conformance.test.sh`.
- **The method.** The running log of `design-kinds-k105`, and the cleanup
  protocol in `_corpus-review.md`. Question 9 of `review-method-k29` defines
  a substantive change. Lesson L132 of `launcher/docs/documentation-lessons.md`
  holds the owner's rule on explicit words.
- **The shared instructions of the clarity reviewer.**
  `skills/communication/docs/clarity-reviewer.md`. Give that file and one
  cleaned-up skill directory to a fresh subagent, and nothing else. Run one
  subagent for each of the four skills.

## Done when

- The review reports its findings, and it changes no file.
- The report judges the three axes for each skill: clear for a person,
  effective for the model and good for the purpose of the skill.
- Each finding names its file and passage, and the axis that it concerns.
- The report labels axis 1 as judged by a model that reads for a person, by
  lesson L41.

## Notes

The review answers these doubts.

1. **The job of planning.** The original said what a `design` session does
   when it finds itself cutting implementation leaves. Check the new wording
   against that sentence of the original. Check its force too.
2. **What binds without `codebase-design`.** A new sentence says which
   artifact requirements stay binding, and where the common skill sends the
   session for them. Check it against the common skill. Decide whether it
   narrows or widens the pinned sentence before it.
3. **The introductions of the tools.** The guide now introduces the C4 model,
   Structurizr, LikeC4, PlantUML, D2, TALA, ELK, Dagre and Mermaid. Check
   each statement against the guide's primary references and the toolchain
   reference of `writing-documents`. Decide whether any adds a fact.
4. **The viewer's requirements.** A new paragraph states what the viewer
   requires of a manifest. Check it against `assets/diagram-viewer.html`, and
   decide whether it changes what the agent must do.
5. **The dated facts.** The bold paragraph of dated tool facts became a
   pinned sentence and a list. Check the list against the original paragraph
   and against the toolchain reference.
6. **One word for one act.** In the guide, "check" now names the act that
   "verify" also named, and "start" the act that "begin" also named. "Delta"
   became "change", and "the agent's contract" became the instructions that
   the agent received. Check that no change of word changed a meaning.
7. **The browser steps.** One step of the bundled viewer became two. Two
   sentences of the last step left the numbered list. Check the order and the
   force of each step.
8. **The family kinds.** Each family kind gained an opening, in the words of
   the engineering folder. Decide whether "tries to break it" and the other
   restatements agree with the family procedure in the common skill.
9. **The route outside Grove.** `visual-design-discussion` now states its
   purpose first, and its report goes "in your reply". Check both against the
   original and against the decision record of the route.
10. **The proposals.** Three propose plain descriptions, and one proposes a
    rule for a design session with no human present. Look for a proposal that
    misstates the original, and for a substantive change that no proposal
    lists.
11. **The records.** Each record must state what its skill says, and no more.
    The record of `grove-design` describes the loads of the general skills.
    Check that section against the common skill and `drawing-figures`.
12. **What the clarity reviewer finds.** Report where a person still stops,
    guesses or rereads in each of the four skills.
