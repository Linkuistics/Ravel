# grove-requirements: intended semantics

This record states what the skill `grove-requirements` makes an agent do, what
it forbids the agent, and what it leaves the agent free to do. The agent is a
session of the `requirements` kind. A review compares each cleanup of the
skill with this record. A change that would make the record false is
substantive, and the owner decides it.

The skill has three files. `SKILL.md` is the kind's procedure, and it applies
to every `requirements` session. `grilling.md` holds the full interview, and
`reader-test.md` holds the procedure of a reader checkpoint. The session reads
each of the two other files only on its condition. This record covers all
three files.

The rules in this record are the rules of the original text, the snapshot
that the section "Sources" names. The record states them with the names of
the text after the cleanup of `requirements-skills-k83`. Where the cleanup
changed a name, the section "Names that the cleanup changed" gives the
original name. The open points below are open in the original text too. The
application `requirements-changes-k85` brings the record into line with the
proposals that the owner approves.

## Sources

- **The original text.** The snapshot commit `b0db3827` on `main` holds it,
  under `packs/requirements/plugins/requirements/skills/grove-requirements/`:
  `SKILL.md`, `grilling.md` and `reader-test.md`. That commit holds the trunk
  of the RequirementsSkills repository at commit `efaeeef9`, unchanged.
- **Grove.** The skill came from
  `plugins/grove/skills/grove-requirements/` in Grove commit
  `6cdab3a9883342e68fe51b3913d8c72ddb26e3bf`. The pack's `README.md` names
  that commit. `reader-test.md` holds rules that Grove moved there from its
  spine, the `grove` skill.
- **Upstream.** Two files adapt prose of mattpocock/skills at commit
  `d574778f94cf620fcc8ce741584093bc650a61d3`, under the MIT licence:
  - `SKILL.md` adapts the early exit for "no fog" of
    `skills/engineering/wayfinder/SKILL.md`, step 2 of "Chart the map". It is
    the section "Whether the work needs a task tree".
  - `grilling.md` adapts and fuses `skills/productivity/grilling/SKILL.md`
    and `skills/engineering/domain-modeling/SKILL.md`.

  `LICENSES/mattpocock-skills.LICENSE` in the skill's directory holds the
  licence text. Each file keeps its provenance comment, and each comment says
  "adapted".
- **Changes before this cleanup.** The move from `packs/` to `skills/`
  renamed the files, and it changed no byte. Then `requirements-skills-k83`
  converted each file by the writing rules, in its own commit.
- **Dependencies.** The skill loads the `grove` skill, Grove's spine in
  `skills/looper`. It cites four files of that skill: `SPEC-FORMAT.md`,
  `CONTEXT-FORMAT.md`, `ADR-FORMAT.md` and, through the document contract,
  `DOCUMENT-CONTRACT-FORMAT.md`. `reader-test.md` cites the rules of a
  correction run, which the `editorial-family` skill of the writing folder
  states.

## Names that the cleanup changed

The cleanup added explanations of Grove's terms. It also changed the names
below. The integration `requirements-skills-k140` checked each pair against
the snapshot, and each pair names the same thing. The last row also changes
the owner that the text names for the rule. The paragraph after the table
explains it.

| Original name | Name after the cleanup | Where |
|---|---|---|
| "Whether the journey needs a map" | "Whether the work needs a task tree" | Heading of `SKILL.md` |
| "The threshold for a full grilling" | "When to run a full grilling" | Heading of `SKILL.md` |
| "The fresh grove's bootstrap leaf" | "The bootstrap leaf of a fresh grove" | Heading of `SKILL.md` |
| "a brief chain and a relaunch cycle" | "a chain of briefs or a fresh session for each leaf" | `SKILL.md`, the early exit for "no fog" |
| "the increment covers code that will be tested" | "the work that this session specifies covers code that tests will exercise" | `SKILL.md`, the seam check |
| "cut" and "minted", for the creation of a leaf | "created" | `SKILL.md` and `reader-test.md` |
| "a full interview" | "a full grilling" | `grilling.md`, the opening |
| "grow the tree" | "add leaves to the task tree" | `grilling.md`, the interview |
| "the user" | "the human" | `grilling.md`, the scenarios |
| "Confirm that figures load" | "Check that figures load" | `reader-test.md`, before the read |
| "the bounded correction rule", stated by "the document's editorial stages" | "the rules of a correction run", stated by the `editorial-family` skill | `reader-test.md`, after the read |

No skill states a rule by the name "bounded correction rule" now. The
`editorial-family` skill states the rules of a correction run, which the
editorial stages load. The review `requirements-skills-k139` found that the
new name grants no new correction allowance.

The integration `requirements-skills-k140` changed one more phrase. The
opening of `grilling.md` said "Above it", which can leave out exactly three
questions. It now says "When the leaf meets the threshold", which includes
three, as the rule of `SKILL.md` does.

## Purpose and when the skill applies

The skill makes a `requirements` session establish *what* should be built, in
the human's own words. That aim is unconditional. The session runs with a
human in the loop, because a person answers its questions.

A session applies the skill when a Grove mandate names it, or when it runs a
`requirements` session in a Grove working tree. The session loads the `grove`
skill first. It uses the bare name `grove`, or the namespace under which the
skill is actually installed, and it assumes no namespace. When it cannot find
or read the `grove` skill, it follows the launch prompt's rule for a missing
kind skill.

The description in the front matter says that the kind establishes what
should be built, in the human's own words. It says that the kind decides
whether the open questions meet the threshold for a full grilling.

## What the skill makes the agent do

### Decide whether the work needs a task tree

- The session looks for fog: work whose shape it cannot see past the next
  session or two.
- When it finds no real fog, it says so and does the work directly. No real
  fog means that the path to done is already clear and that the whole work
  fits one sitting. The session then does not wrap the work in a tree, a chain
  of briefs and a fresh session for each leaf.
- The bare `grove` command scaffolds a tree and a first leaf in any working
  tree without one. That fact is not a reason to keep the tree. Fog from
  session to session is the reason.

### Decide whether to run the full grilling

- A grilling is the full interview of `grilling.md`, one question at a time.
  It runs only when three or more of the leaf's open questions have
  interdependent answers.
- Below that threshold, the session records the decisions and proceeds.
- A question whose answer is already decided is not a grilling question. When
  the session already knows the answer and only wants it executed, it records
  the answer and continues.
- When all the brief's questions are already decided, the session says so.
  The work behind them is an `impl` leaf.

### Ask one question at a time

- When the threshold is met, `grilling.md` is the procedure.
- The session never puts two questions in one prompt, even closely related
  ones, because the answers conflate.
- Where two questions truly depend on each other, the session asks the
  foundational one first and waits for the answer. It then carries that
  answer into the derived question.

### Run the interview (`grilling.md`)

These rules bind only when the threshold is met.

- The session interviews the human about every aspect of the plan, until they
  reach a shared understanding. "Relentlessly" in the text sets the
  persistence.
- It walks each branch of the design tree, and it resolves the dependencies
  between decisions one by one.
- It gives its recommended answer with each question.
- It asks one question at a time, and it waits for the human's feedback on
  each before it continues.
- It looks up a fact in the codebase instead of asking. It puts each decision
  to the human and waits for the answer.
- It commits decisions and grows the task tree only after the human says that
  they share an understanding. The text says "confirms".
- When the discussion turns to domain relationships, it stress-tests them
  with specific scenarios. It invents scenarios that probe edge cases, and it
  makes the human state the boundaries between concepts precisely.
- What the interview writes follows the file that owns each artifact.
  `CONTEXT-FORMAT.md` owns terms and the glossary. `ADR-FORMAT.md` owns a
  decision record and its place. `SPEC-FORMAT.md` says where the agreement on
  seams is recorded.

### Agree the test seams with the human

- When the work covers code that tests will exercise, the session sketches
  the seams through which the tests will go.
- It puts them to the human before the design is committed, for example:
  "these are the seams — do they match what you expected?"
- The text calls this check a grilling move. The session makes it because a
  human is in the loop.
- `SPEC-FORMAT.md` says where the session records the agreement.

### Run a reader checkpoint (`reader-test.md`)

A document contract declares a reader checkpoint. The session that created the
document's leaf placed the checkpoint's `requirements` leaf after the
document's `proof`. Only in such a leaf does the session read `reader-test.md`,
and then it is the procedure.

- The checkpoint runs outside the editorial stages. The intended reader, or a
  labelled stand-in, reads the document. The session runs the read and
  records what it shows.
- Before the read, the session states the audience, the reader tasks (find,
  understand, use), the entry surfaces and the viewing environment. It takes
  each value from the contract's part for reader checkpoints. It checks that
  figures load in that environment, and it gives the reader the steps that
  make them load.
- An early failure of comprehension stops the read. The session records the
  reader's words and how far the reader got.
- The session observes find, understand and use through tasks, a paraphrase
  of key terms or plus–minus marking. Liking is not the outcome. The counts of
  a guideline are not thresholds.
- The record holds the exact locations and entry surfaces that the reader
  reports. Coverage that the reader did not report stays unknown. A quoted
  passage does not establish a route.
- The record keeps four classes of evidence apart: results of a model proxy,
  mechanical checks, human acceptance and task performance. The session labels
  the proxy. It counts probes that share one model context as one reader.
- The session does not infer which stage caused a verdict. Agreement between
  independent readers is the signal of validity. The agreement is on a
  specific criticism of the document, and it shows that the criticism is
  valid. It does not show that the document works for its intended reader.
  Row PR-12 of `looper/docs/research/documentation-evidence.md` records this
  basis. Rows PR-15 and PR-28 keep a model proxy apart from human
  comprehension and acceptance.
- After the read, the session routes each correction to the owner of its
  class, with the reader's words attached. The rules of a correction run
  govern the route. The session schedules the next read before dependent
  document work, at the repaired entry.
- Acceptance with a bounded correction can coexist with later ambitions. The
  session records those ambitions as later work, not as instructions to
  rewrite now.

### Run the bootstrap leaf of a fresh grove

- The first leaf of a new grove is a `requirements` leaf. The driver created
  it before any agent existed, and its only input is the human's own words.
- The bootstrap session of a small workstream may resolve requirements,
  design and planning in that one leaf, and it may create the later leaves
  itself.
- The bootstrap session of a larger workstream records what it settled. It
  adds a `planning` leaf, which a fresh session decomposes.
- The skill cites Grove's rule `fresh-grove-start-contract` for a fresh
  grove.

## What the skill forbids

- Two questions in one prompt.
- A grilling over questions whose answers are already decided.
- A full grilling below the threshold.
- In the interview: a question about a fact that the codebase can answer.
- In the interview: a decision that the session makes in the human's place.
- In the interview: committed decisions or a grown tree before the human says
  that they share an understanding.
- A read of `reader-test.md` in a leaf without a reader checkpoint.
- In a reader checkpoint: a repair of the document in the checkpoint's leaf.
- In a reader checkpoint: an inference about which stage caused a verdict.
- In a reader checkpoint: a guideline's counts used as thresholds.

## What the skill leaves the agent free to do

- To judge whether the session finds real fog.
- To judge which open questions have interdependent answers.
- To choose the scenarios that probe a domain relationship.
- In a small fresh workstream, to resolve requirements, design and planning in
  one leaf, or to add a `planning` leaf.
- In a reader checkpoint, to observe through tasks, paraphrase or plus–minus
  marking.

## Reasons that the skill gives

- An interrogation over settled ground costs the human's attention and
  returns nothing.
- Two questions in one prompt conflate the answers. A derived question is
  only meaningful after the foundation is settled.
- The seam check belongs in this session, because a human is in the loop.
- In the interview, several questions at once bewilder the human.
- `grilling.md` fuses two upstream skills. Grove has no invocation from one
  skill to another, so a split would be cosmetic. The provenance comment of
  the file gives this reason.

## Open points

- **The scope of the early exit for "no fog".** The section reads as a rule
  for every `requirements` session. Its bare `grove` sentence suggests the
  first leaf of a fresh grove. In a leaf deep in a live tree, "do the work
  directly" can read as an instruction to implement inside a requirements
  session. The skill does not say how the session ends after the exit. A
  proposal scopes the section.
- **The decisions below the threshold.** "Record the decisions and proceed"
  does not say who decides. The aim of the kind, the human's own words,
  suggests that the session still asks the human. A proposal states it.
- **The seam check and the threshold.** The text calls the seam check a
  grilling move. The manifest's rule ID is `agree-the-seams-during-grilling`,
  but the rule loads in every `requirements` session. The text does not say
  whether the check runs below the threshold. A proposal states it.
- **"Commit decisions" in the interview.** The interview holds back committed
  decisions until a shared understanding. Grove's spine records each settled
  decision in the task file's running log at the moment it settles. The text
  does not say whether the running log is a commit of a decision. A proposal
  states it.
- **The rehearsal before a question.** Linkuistics/Ravel#8 suggests that a
  fresh subagent states each question's decision and consequences before the
  human sees it. The skill has no such step. The owner assigned the
  suggestion to the sitting of this folder, and a proposal states it.
- **The threshold's count.** "Three or more of this leaf's open questions
  have interdependent answers" fits two readings. One is three questions that
  each depend on some other question. The other is one group of three or more
  questions that depend on one another. Four questions in two separate pairs
  meet the threshold under the first reading only. The cleanup kept the
  wording, and a proposal puts the two readings to the owner. Both files
  include exactly three: `SKILL.md` says "three or more", and `grilling.md`
  says "When the leaf meets the threshold".

## Pinned wording

The folder's conformance manifest, `plugins/requirements/conformance/rules.tsv`,
pins a phrase of one rule of `grilling.md` and of seven rules of
`reader-test.md`. It pins no phrase of `SKILL.md`. The cleanup kept each
phrase word for word, and it changed no row.
