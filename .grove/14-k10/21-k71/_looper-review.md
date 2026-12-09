# looper-review-k71 — brief

## Goal

Review Grove's six core skills, and move four rules out of them as the owner
decided. Have the owner decide their proposals, and apply the approved
changes.

## Done when

- `grove`, `configure-grove`, `grove-finish`, `grove-planning`,
  `grove-review-planning` and `grove-integrate-review-planning` each have a
  record of intended semantics.
- The owner agreed the design of the rule move. It names the receiving skill
  for the charter rule, the figure rule, the exchange rules and the
  restatement rule. It also states how Grove's core points to them.
- The review chain of each cleanup leaf is settled.
- The owner decided every proposal of the folder in one sitting.
- The application applied the approved changes and the agreed move.
- Grove's provider evidence is gone, as the owner decided in the sitting.

## Decomposition

1. `core-rules-move` (`design`) designs the move of the four rules. It comes
   first, so that the cleanups know which text moves.
2. Four conversion leaves convert the skill `grove` whole, in four parts, by
   file. They are `spine-loop-conversion`, `spine-growth-conversion`,
   `spine-formats-conversion` and `spine-documents-conversion`.
3. `spine-loop`, `spine-growth`, `spine-formats` and `spine-documents` then
   clean up the skill in the same four parts.
4. `looper-kinds` cleans up `configure-grove`, `grove-finish` and the three
   planning kinds.
5. `looper-decisions` is the sitting.
6. `practices-move` (`design`) places the general working rules in the
   engineering folder, as the sitting decided. Its review chain follows it.
7. `looper-changes` is the application. Its review follows it.
8. `provider-evidence-removal` removes Grove's provider evidence, rule and
   mechanism, as the sitting decided.

Each cleanup leaf inserts its review before the sitting.

## Pointers

- The Grove snapshot commit is `d6f362ff`. The original paths are under
  `looper/plugins/grove/skills/` at that commit, and `f8ca3a1d` moved them
  here. Grove's `main` was `a0e7825e`, the release commit of v22.15.0.
- The conformance manifest is in `plugins/looper/conformance/` in this folder.
  Several rule statements of the spine are pinned verbatim there.
- The running log of `review-method-k29`, question 10 and its follow-up, holds
  the owner's words about the rule move.

## The rule move, row by row

`docs/adr/skills-are-layered-by-subject.md` states the design, and
`core-rules-move-k164` added this map. It covers every row of this folder's
manifest that moves, and the text that no row pins. The cleanups mark this
boundary in their records, and `looper-changes` applies it.

The new skills have provisional names, so the map names their roles. The
roles are **person** (talking with a person), **figures** and **documents** in
the communication folder. The roles **decision records**, **specs** and
**glossary** are in the process folder.

The Grove half is the row's load predicate after the move. "Unchanged" keeps
the predicate. There the common skill's register line directs a conditional
load of the receiving skill. "Moved trigger" puts the trigger at the receiving
skill's file, so the predicate binds each kind that loads that skill.

### Communication: 51 rows

| Rows | Role | Grove half | Split |
|---|---|---|---|
| The 15 `house-style-*` rows | documents | Moved trigger, at the documents skill's contract file. The rows are structural, so no path check runs | None. Grove's examples and the name "Grove's default prose contract" become neutral |
| `figure-answers-a-question-at-a-level`, `decompose-where-levels-add-value`, `figure-states-scope-omissions-entry`, `conventions-identifiable-notation-per-reader`, `one-visual-vocabulary`, `text-reaches-figure-information`, `place-by-question`, `derived-figure-agrees-with-its-source`, `rendered-figure-ships-with-its-source`, `checks-establish-different-properties` | figures | Unchanged | The scope sentence names no kind. `grove-art`, `grove-proof`, `grove-design` and `grove-requirements` load figures |
| `sketch-clauses` | figures | Unchanged | "A live requirements or design exchange" becomes a live exchange that settles requirements or a design |
| `contract-absent-parts-default`, `contract-outcome-is-find-understand-use`, `contract-prose-contract-fields`, `contract-structure-brief-fields`, `contract-structure-decided-by-the-human`, `format-declares-media-and-environments`, `format-per-set-with-the-human` | documents | Unchanged | The words for the stages become words for the editorial work |
| `prose-contract-builds-on-its-base` | documents | Unchanged | "Its running log" becomes the place where the work records its decisions |
| `contract-declared-by-path` | documents | Unchanged | The leaf body or node brief stays in `references/decompose.md` |
| `reader-checkpoints-scheduled-after-proof` | documents | Unchanged | The cut of a `requirements` leaf after `proof` stays in `references/decompose.md` |
| `escalation-names-the-tradeoff` | person | Unchanged | The required-input handoff stays in `references/execute.md` |
| `vocabulary-before-trade-off`, `problem-before-proposal`, `restate-agreement-point-decisions`, `exchange-prose-follows-the-house-style`, `exchange-reaches-the-teaching-rules` | person | Unchanged | The scope sentence names no kind. `grove-requirements` and `grove-design` load person |
| The nine rows of *Teaching the reader*, from `teach-the-model-before-notation` to `positive-subject-restrictions-recoverable` | documents | Unchanged | "`draft` alone" becomes drafting alone, and the same for copy-editing. The hand-back from `copy-edit` to `draft` goes to `editorial-family` |

`restate-agreement-point-decisions` has both subjects, so communication wins.
It points to the decision records and specs skills for an agreement point.
The two exchange rows on the house style and the teaching rules point to the
documents skill.

### Process: 18 rows

| Rows | Role | Grove half | Split |
|---|---|---|---|
| `adr-set-is-minimum-coherent`, `adr-when-to-write` | decision records | Unchanged | The reason that names brief chains, and each cited constraint, become general words |
| `adr-minimal-template`, `adr-placement-and-slug-identity`, `adr-split-is-conditional-on-repo-shape`, `research-to-adr-bridge` | decision records | Moved trigger | None |
| `spec-at-an-agreement-point` | specs | Unchanged | The design that no spec records goes into the node's brief, in `references/grove.md` |
| `spec-set-is-current-state` | specs | Unchanged | Each cited constraint becomes general words |
| `spec-grain-rule`, `spec-is-behavioural-not-procedural` | specs | Moved trigger | None |
| `spec-membership-test` | specs | Moved trigger | "An unrelated future grove" becomes an unrelated future task. `BRIEF-FORMAT.md` already says that a brief ends with `.grove/` |
| `spec-synthesises-never-re-interviews` | specs | Moved trigger | The running log of the `requirements` leaf upstream goes to `references/grove.md` |
| `test-seams-agreed-and-recorded` | specs | Moved trigger | The seams without a spec go into the node's brief, in `references/grove.md` |
| `glossary-is-the-forcing-function` | glossary | Unchanged | None |
| `challenge-and-sharpen-terms`, `context-map-when-multiple`, `glossary-is-only-a-glossary`, `terms-are-context-specific` | glossary | Moved trigger | None |

### Rows that stay and change

- `durable-artifact-set` stays in `references/grove.md`. The record locations
  of its table go to the process skills. Grove keeps the task tree's short
  life and the rule that a durable result lands in a durable record. It loads
  the process skills there.
- `plugin-prerequisite` stays. Its entries for `technical-communication`,
  `codebase-design` and `decision-records` leave the list with their rules.

### Text that no row pins

- *Human-facing communication* in `SKILL.md` goes to person, with its
  citation of `technical-communication`. The common skill directs a load of
  person for every session in its place.
- The three-part request of *Handing a question back to a human* goes to
  person. The handoff for required input stays in `references/execute.md`.
- `references/documentation-toolchain.md` goes whole to documents.
- The rest of each moved file goes with its rows, and its Grove words split
  as above. The flow line of `SPEC-FORMAT.md`, from requirements to execution,
  stays in `references/grove.md`.
- The rules on test seams in `SPEC-FORMAT.md` go to specs, with their citation
  of `codebase-design`.
- The register lines of `SKILL.md` that name a moved file stay as conditions.
  Each directs the load of its receiving skill.
- Each citation that moves leaves the registry of `plugin_fallback.rs`. The
  receiving folder's manifest pins its binding sentence as a row.

### Engineering: 10 rows and one new row

`practices-move-k176` designed this part, and the owner agreed it on
9 December 2026. The working rules leave the common skill for four general
skills in `skills/engineering/plugins/engineering/craft/`. The owner chose
these names, so the table names the skills and not roles. The engineering
folder's manifest receives the rows.

| Rows | Skill | Grove half | Split |
|---|---|---|---|
| `reusable-development-tasks` | `maintaining-a-taskfile` | Unchanged. The register line of `SKILL.md` points to `references/execute.md`, and that section directs the load | The sentence that the Taskfile is not the task notes under `.grove/` stays in `references/execute.md`. The sentence on the owner's `machine-environment` skill moves in the text of question 10 |
| `verify-repo-claims-with-controls` | `checking-a-repository-wide-claim` | Unchanged. The register line of `SKILL.md` directs the load | The example of `.grove/` becomes a directory whose name starts with a dot |
| `control-must-be-seen-to-fail`, `enumerate-then-classify`, `sweep-scope-is-the-claim`, `no-self-invalidating-count` | `checking-a-repository-wide-claim` | Moved trigger | The commands `grove-old` and `grove-llm` of the example take neutral names |
| `check-the-rescued-clause` | `checking-a-repository-wide-claim` | The trigger moves to the register. The predicate becomes `on(deleting prose) @ grove/SKILL.md`. The register line of the claim also directs the load before a session removes a false clause from prose | None |
| `measure-a-frozen-subject`, `one-measurement-one-writer`, `re-run-is-confirmed-item-by-item` | `taking-a-measurement` | Moved trigger, with the trigger "preparing a measurement". A new register line of `SKILL.md` directs the load before a session prepares a measurement, and before it reports or compares a measured result | The opening names `checking-a-repository-wide-claim` in place of "the section above" |
| New: `taskfile-cites-machine-environment-with-fallback` | `maintaining-a-taskfile` | The predicate of `reusable-development-tasks` | It pins the sentence that states what binds without the owner's `machine-environment` skill |

No pinned phrase changes its words, so the list of removed paraphrases does
not change.

### Engineering text that no row pins

- The general part of *Visible delegated work* goes to
  `supervising-delegated-work`. It is the visibility of each task, the
  supervisor's control of the terminal, the multiplexer connection and the
  completion authority. It is also the inline progress and log without a pane.
- The paragraph on `grove run`, and on what Grove enforces for its child,
  stays in `references/execute.md`. That section directs the load of
  `supervising-delegated-work`. A new register line of `SKILL.md` points to
  it when a session delegates work.
- The entry of `machine-environment` leaves the list of craft skills in
  `references/grove.md`, which `plugin-prerequisite` pins. Both entries of
  `machine-environment` leave the registry of `plugin_fallback.rs`.
- Each new skill gets a record of intended semantics in
  `skills/engineering/docs/semantics/`. The record `grove.md` loses the
  working rules. The engineering README and
  `skills/engineering/plugins/engineering/PROVENANCE.md` name the four skills
  and their source, `references/execute.md` at the Grove snapshot.
- The conformance runner reads the four skills as entry points, as the record
  on layers defines for the general skills. Each run that reads core supplies
  the engineering folder, as it supplies the other two general folders. That
  covers the run of core, the aggregate run of each pack and
  `looper/scripts/check-packs.sh`.
- The runner reads no trigger, so it cannot show that a load comes early
  enough. `looper-changes-k101` reads the register lines and the descriptions
  of the claim and measurement skills. Each names the first moment of its
  rules: the removal of a false clause and the preparation of a measurement.
- The design folder's `model-led-development` repeats the pinned phrase of
  `verify-repo-claims-with-controls` in `references/instruments.md`. The
  design folder's cleanup replaces that copy before a run reads both folders.
  The brief of the design folder's review carries this note.
- No screened skill changes. The rerun of the draft stage supplies the new
  skills that the draft stage loads.

The descriptions of the four skills are the session's words.
`practices-move-k182` added the first moment of each rule to the descriptions
of the claim and measurement skills. A review reads all four after
`looper-changes-k101` writes them:

- `maintaining-a-taskfile`: "Run a project's repeatable development work
  through its Taskfile, and add each reusable task that the work reveals. Use
  when you start or continue work in a project, or before setup, build, test
  or release commands."
- `checking-a-repository-wide-claim`: "Check a claim about a whole repository,
  such as 'every X is now Y' or 'that pattern is gone'. Each check has a
  control that must fail on a known defect. Use before you make or correct
  such a claim, or remove a false clause from prose."
- `taking-a-measurement`: "Take a measurement with a suite, a script or a
  sweep whose subjects stay frozen during the run. Use before you start such
  a run, and before you report a measured result or compare two runs."
- `supervising-delegated-work`: "Delegate work to a subagent or a background
  job, keep each task visible, and keep control in the parent session. Use
  when you start, watch or report delegated work."

## Notes

- The conversion comes before the move. The cleanups convert the rules that
  will move, and the application moves the converted text.
- A moved pinned statement changes the conformance manifest of both folders in
  the same change.
- The screen ran before this node. When the move puts a rule into a screened
  skill, `looper-changes` cuts a run of that skill's part of the screen.
- The design folder's review comes after this node. When the receiving skill
  is in the design folder, its cleanup and sitting cover the moved rules.
- The owner's rule on explicit words, lesson L132, reaches Grove's core. This
  node applies it to the rule for questions in `references/execute.md`, to
  the glossary rules in `CONTEXT-FORMAT.md` and to Grove's coined names.
- The owner's word for the spine is "the common skill". The running log of
  `requirements-decisions-k84` holds the owner's words.
- The session's reading, which the owner did not correct: a glossary records
  the explicit word for each thing, and a new term needs a reason.
- A new command name changes the product. So the sitting of this node puts
  each new command name to the owner.
- The requirements skills no longer say "grilling". They say "the full
  interview", and `grilling.md` is now `interview.md`. Grove's core still says
  "grilling" in `SPEC-FORMAT.md`, `references/decompose.md` and
  `references/driver.md`, and the provenance comment of `CONTEXT-FORMAT.md`
  names `grilling.md`. The running log of `requirements-changes-k85` lists
  the explicit words of the requirements skills.
- The sitting `looper-decisions-k100` changed the agreed design of the move.
  The communication folder gets four skills, and the rules for asking reach
  every question that asks a person to decide. The working rules go to the
  engineering folder, and Grove's provider evidence goes. Its running log
  holds each decision in the owner's words.
