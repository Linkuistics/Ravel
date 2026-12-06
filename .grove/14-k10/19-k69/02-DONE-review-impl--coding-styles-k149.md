# coding-styles-k149

**Reviews:** coding-styles-k89

## Goal

Challenge the cleanup of the six coding styles and the six kind skills of
`impl` and `prototype`. The coding styles set the default style of every
session that writes Bash, Elixir, Python, Rust, Swift or TypeScript. Each
style yields to the repository's own configuration. `grove-impl` and
`grove-prototype` give the rules of two Grove kinds. The four review and
integration kinds point to the family procedures in Grove's common skill. A
lost rule here changes the code that later sessions write, and how Grove
reviews it.

## Context

- **The original text.** The snapshot commit `9d1911bf`, under
  `packs/engineering/plugins/engineering/`. Compare these files:
  - `craft/coding-style-bash/SKILL.md`, `craft/coding-style-elixir/SKILL.md`
    and `craft/coding-style-python/SKILL.md`
  - `craft/coding-style-rust/SKILL.md`, `craft/coding-style-swift/SKILL.md`
    and `craft/coding-style-typescript/SKILL.md`
  - `skills/grove-impl/SKILL.md` and `skills/grove-prototype/SKILL.md`
  - `skills/grove-review-impl/SKILL.md` and
    `skills/grove-review-prototype/SKILL.md`
  - `skills/grove-integrate-review-impl/SKILL.md` and
    `skills/grove-integrate-review-prototype/SKILL.md`
- **The cleaned-up text.** The same files under
  `skills/engineering/plugins/engineering/`. Twelve commits of
  `coding-styles-k89` convert one file each, and the leaf's last commit holds
  the other edits. Compare each conversion commit with the snapshot too.
- **The contract.** The 12 records of intended semantics in
  `skills/engineering/docs/semantics/`, one for each skill, named after it.
- **The proposals.** `skills/engineering/docs/semantics/proposals.md`, the
  sections "The six kind skills", "The six coding styles" and "grove-impl".
- **The rules of the folder.**
  `skills/engineering/plugins/engineering/conformance/rules.tsv`.
- **The common skill that the kind skills cite.** Grove's `grove` skill in
  `skills/looper/plugins/looper/skills/grove/`: `SKILL.md`,
  `references/execute.md`, `references/review.md` and
  `references/integrate-review.md`.
- **The siblings in other folders.** The cleaned-up review and integration
  kinds of `skills/requirements/` and the research kinds of
  `skills/research/`, with their records and the running logs of their
  sittings.
- **The regression screen.** `skills/scripts/regression-screen/`, whose tasks
  `py-module` and `py-config` run `coding-style-python`.
- **The method.** The running log of `coding-styles-k89`, and the cleanup
  protocol in `_corpus-review.md`. Question 9 of `review-method-k29` defines
  a substantive change, and it removes the key `paths`. Lesson L132 of
  `launcher/docs/documentation-lessons.md` holds the owner's rule on
  explicit words.
- **The shared instructions of the clarity reviewer.**
  `skills/writing/docs/clarity-reviewer.md`.

## Done when

- The review reports its findings, and it changes no file.
- The report judges the three axes: clear for a person, effective for the
  model and good for the purpose of each skill.
- Each finding names its file and passage, and the axis that it concerns.
- The report labels axis 1 as judged by a model that reads for a person, by
  lesson L41.

## Notes

The review answers these doubts.

1. **A changed rule in a style.** Most items of the styles were fragments
   with a semicolon, and the conversion made sentences of them. Compare each
   item with the original. Look for a rule whose scope, force or condition
   moved. Look hardest at these items:
   - the Python items on `pyproject.toml`, on mypy and on poetry,
   - the Elixir item on transitive dependencies,
   - the TypeScript items on errors in each layer and on the package manager,
   - the Bash and Elixir items that said "gate in CI",
   - the Rust section "Function Parameters", which moved out of "Formatting
     (rustfmt)".
2. **The rule that holds back.** Each style says that the repository's own
   configuration wins. The regression screen tests that rule with
   `py-config`. Judge whether the new opening paragraph, or any other edit,
   weakens it.
3. **The explicit words in the kind skills.** The cleanup replaced coined
   words. Examples are "the shared spine", "AFK", "HITL", "constraint 2",
   "walk-away-able" and "the doubt pass". Judge whether each new word names
   the same thing, with the same force. Judge also each word that stayed,
   such as "leaf", "kind", "handle" and "fresh context".
4. **The new explanations.** Check each explanation that the cleanup added
   against Grove's common skill or the skill that owns the term. The terms
   are a grove, a leaf, a kind, a handle, a fresh context, the common skill
   and Context7. Check also the statement that any session may stop and ask a
   person.
5. **The openings.** Each kind skill now opens with one or two sentences on
   what its session does, before the load instruction. Judge whether that
   order changes when or whether a session loads the `grove` skill.
6. **The removed key.** The cleanup removed the key `paths` from each style.
   Check in `launcher/docs/specs/skill-discovery.md` that Ravel reads no such
   key. Check also that no check or test reads it.
7. **The records.** Check that each record states the original. Look for a
   rule that a record leaves out or misstates. Look also for a statement that
   is true of the cleaned-up text but not of the original. Check each row of
   the tables "Names that changed", and each list "Edits of the cleanup".
8. **The proposals.** Challenge each one.
   - The proposal on `grove-impl` reads the section "Review ownership inside
     a picked leaf" of `references/execute.md`. Check that reading, and check
     that the section "leaf-wide review allowance" is gone.
   - The two version proposals cite official sources. Check each quoted
     sentence and its date. The fetch read the deprecation passage of the
     Python 3.14 notes only as a summary.
   - The two proposals on descriptions follow the descriptions that the
     research sitting approved. Check each proposed text against the body of
     its skill.
9. **An unflagged change.** A substantive change that the cleanup made
   without a proposal joins the proposals, for the owner.

For axis 1, give a fresh subagent only two things, as the cleanup protocol in
`_corpus-review.md` states. They are one cleaned-up skill directory and the
shared instructions of the clarity reviewer. Give each skill its own
subagent. Compare each explanation with its record.

`coding-style-python` is screened. Its simplified variant takes the text of
`HEAD`, so `screen-run` reads this cleanup after the application. The review
judges the text alone.

The integration, if the review cuts one, owns each correction.

## Decisions (running log)

**The review is inspection-only.** On 6 December 2026 this session compared
the snapshot, each conversion and the final producer commit. It ran no test,
build, lint or format command. The producer's running log records a passing
root check and a stable digest. That is recorded evidence, not a fresh result
of this review. No skill, semantics record, proposal or implementation file
was edited by this review.

**Each skill had its own fresh reader.** Twelve separate subagents received
one cleaned-up skill directory each and the shared clarity instructions.
They also received the mandatory frozen session guidance. They received no
original, semantics record, proposal or conclusion. Each returned an
explanation, marked passages and limits. The review below compares those
explanations with the source and records. These were bounded clarity reads,
not additional adversarial reviews of the producer.

**Three findings warrant integration.** The new review openings can narrow
the evidence a reviewer reads. Two semantics records strengthen the original
rules. The Python proposal leaves decision-relevant source evidence until
after the owner decides. The report gives the passages and consequences.
Other reader observations are retained below without making them repair
obligations. Integration must triage these findings against the original
contract, rather than treating this review as a prescribed fix list.

**The integration is a sibling in this node.** The findings concern the
existing cleanup's acceptance: preserve its behaviour, record the original
semantics accurately, and give the owner verified proposals. One bounded
integration directly unblocks the engineering sitting. The root brief
requires every cleanup's review to be settled. The next live sibling is
`doubt-driven-k90`, so the integration goes immediately before it. No parent
closes while that work and the sitting remain live. No new review round is
required for this findings-only handoff.

## Review report

Clarity for a person, the first axis of this review, was judged by a model
that reads for a person. It is a stand-in's verdict, not a person's.

### Findings that warrant integration

**1. Preserve the evidence scope in the review openings. Priority: P2.
Axes: clarity for a person, effectiveness for the model, fitness for purpose.**

The new opening of
`skills/engineering/plugins/engineering/skills/grove-review-impl/SKILL.md`,
lines 9–11, says “It inspects the implementation only”. The same lines of
`grove-review-prototype/SKILL.md` say “It inspects the prototype only”. The
snapshot and the conversion commits had neither restriction. They delegated
the procedure to the common review file.

That file, `skills/looper/plugins/looper/skills/grove/references/review.md`,
lines 1–6, expressly requires the producer's committed changes, source,
requirements or specifications, and recorded verification evidence. Its
prototype criterion at lines 12–14 asks whether the prototype probes the
question it was built for. An artifact alone cannot establish either its
contract or whether it probes that question. “Inspection-only” restricts
the review's actions; “the implementation only” can restrict its evidence.

The fresh prototype reader expressly concluded that the local text “limits
inspection to the prototype”. The implementation reader could not determine
the inspection boundaries and noted that “tries to break it” could imply
running tests. Both show an actionable ambiguity before the family file is
loaded, rather than merely a preferred phrasing. The prototype opening also
omits the distinction between probing the intended question and reviewing
code, making that ambiguity more consequential for its purpose.

The records `skills/engineering/docs/semantics/grove-review-impl.md` and
`grove-review-prototype.md`, under “Purpose and when the skill applies”,
repeat the restriction and attribute it to the original. Their “What the
skill forbids” sections nevertheless say the local skill forbids nothing.
The plain-description proposal repeats the new “only” sentences, so a
repair must reach the records and proposed summaries as well as the bodies.

Integration should distinguish inspecting without changing or executing
from excluding contract and verification evidence. If excluding that
evidence is intended, it is an unflagged substantive change and belongs in
the owner's proposals, not in a supposedly meaning-preserving cleanup.

**2. Keep the force of the original rules in the semantics records.
Priority: P2. Axes: effectiveness for the model, fitness for purpose.**

`skills/engineering/docs/semantics/coding-style-swift.md`, line 73, says
“Tests must run in parallel”. The original Swift skill says “Tests must be
parallelizable”, and the cleaned-up skill at line 45 says “Tests must be
parallelisable”. Being safe to run concurrently does not require every
test invocation to run concurrently. A sequential diagnostic invocation
can satisfy the original and fail the new record. The fresh Swift reader
understood the code and test rules without discovering a mandatory parallel
test invocation. The body preserved the original; the new contract did not.

`skills/engineering/docs/semantics/coding-style-elixir.md`, lines 88–89,
likewise turns “Avoid deeply nested `case`” and “Avoid runtime
monkey-patching” into “No” rules. Those are preferences with judgement in
the original and in the cleaned-up body, not categorical prohibitions.
The added condition about calls that `with` can chain also does not occur
in the original restriction itself. A semantics record is the contract for
later reviews, so these differences can cause a later integration to alter
behaviour to satisfy a rule that the owner never approved.

Correct the records against the snapshot. If either stronger rule is
desired, propose it explicitly for the owner. This finding does not ask
the integration to weaken or redesign the current skill bodies.

**3. Resolve the Python proposal's source caveat before the sitting.
Priority: P2. Axes: effectiveness for the model, fitness for purpose.**

`skills/engineering/docs/semantics/proposals.md`, lines 178–190, correctly
identifies Python 3.14's deferred annotations, but says a library supporting
3.12 or 3.13 still “needs” the future import. It leaves the deprecation
passage for the application to read after the owner's decision, and treats
deprecation as conditional.

The [versioned Python 3.14 notes](https://docs.python.org/3.14/whatsnew/3.14.html#from-future-import-annotations),
read on 6 December 2026, explicitly describe the statement as deprecated,
with removal after Python 3.13's end of life in 2029. They say its behaviour
remains unchanged in 3.14: it produces string annotations. That is different
from 3.14's default deferred evaluation. The
[future-statement reference](https://docs.python.org/3.14/library/__future__.html#future.annotations)
also records that making this feature mandatory was cancelled. Supporting
3.12 or 3.13 does not, by itself, establish that every library needs it.
Whether a library needs postponed annotation evaluation depends on its
annotations and runtime consumers. This last conclusion is an inference
from the documented optional semantics, not a claim that the import is
invalid for older versions.

The owner is deciding a default that can affect libraries supporting both
older and newer Python. The known deprecation and semantic distinction
belong in that decision's evidence, before approval. Amend the proposal's
reason and cost; leave the choice of default to the owner. No version rule
has been applied by this review. The quoted sentences about deferred
evaluation are accurate, but do not establish the proposal's universal need
claim.

### Comparison of the twelve skills

The table records the fresh readers' explanations and the material result
of comparing each with its original and semantics record. Every skill was
read as a whole. The six styles each contain only `SKILL.md`. The six kind
directories do too, except `grove-impl`, which also contains its MIT licence.

| Skill | Fresh reader's explanation | Result against the original |
|---|---|---|
| `coding-style-bash` | Defaults for scripts, local function variables, exit-status errors, tests first, and a Python or Rust rewrite when Bash outgrows its limits | Rules retained, including CI failure on findings and the one-line test exemption |
| `coding-style-elixir` | Defaults for modules, tagged outcomes, supervision, dependencies, web work and tests | Body retained the rules; finding 2 concerns the record's stronger prohibitions |
| `coding-style-python` | Defaults for formatting, types, exceptions, async work, dependencies and tests, yielding to repository choices | Rules retained; finding 3 concerns the proposed future default, not the current body |
| `coding-style-rust` | Defaults for formatting, parameters, errors, Tokio, tests and shared dependency versions | Rules retained; moving the parameter heading out of rustfmt does not change its limit or the discretion to refactor |
| `coding-style-swift` | Defaults for formatting, errors, concurrency, dependencies and tests | Body retained the rules; finding 2 concerns the record's added execution requirement |
| `coding-style-typescript` | Defaults for strict types, boundary validation and errors, async work, runtime support, dependencies and tests | No changed obligation established in the readonly, per-layer handler or package-manager edits |
| `grove-impl` | Load the common skill, verify version-dependent decisions from official sources, cite them, flag unverifiable ones, and independently challenge hard-to-reverse decisions | The four steps, exemptions, source order and durable citation remain; the obsolete review reference is already proposed for decision |
| `grove-prototype` | Build a cheap disposable artifact for a person's reaction; the reaction is the result | Purpose retained, including the human involvement and restriction on polish |
| `grove-review-impl` | Load the common skill and review procedure, inspect the implementation and report findings without fixes | Finding 1: new wording can narrow the evidence scope |
| `grove-review-prototype` | Load the common skill and review procedure, inspect the prototype and report findings without fixes | Finding 1: the reader took the local scope literally; purpose still depends on the family criterion |
| `grove-integrate-review-impl` | Load the common skill and family procedure, locate one review by its stable name, check findings and apply valid ones | Local additions do not remove the family procedure's acceptance threshold or right to accept trade-offs |
| `grove-integrate-review-prototype` | Load the common skill and family procedure and process the named prototype review | The family file still decides what the prototype taught and normally discards it; the local summary does not replace that procedure |

### Other clarity observations and their disposition

These are findings of the fresh readers, not additional repair obligations.
Their main explanations matched the retained rules except as noted above.
They do not prove that a human or a working agent would respond the same way.

- **All six style openings.** Each reader asked whether any repository
  configuration replaces the entire skill or only the corresponding
  defaults. This tension already exists in the original “wherever they
  exist” and “default for a repo that has not decided”. The cleanup retains
  the authority rule and its list of sources. The `py-config` fixture makes
  the intended practical case concrete: its own line length, quotes, mypy,
  test directory and CI remain authoritative. No regression of that rule
  is established by the text comparison. A broader change of precedence
  needs an owner proposal, not a silent repair.
- **Bash, description, Error Handling and Testing.** “Local-scoped
  functions” can mean local function visibility rather than local
  variables. “Locally suppressed” leaves the forms of `set -e` suppression
  open. The relationship between test-first work and trivial one-liners
  needs interpretation. These are inherited; the existing description
  proposal replaces the first phrase with functions with local variables.
- **Elixir, Naming & Modules, Error Handling, Concurrency & OTP,
  Dependencies and Web Framework.** Readers could not reconcile the
  raising parser variant with recoverable outcomes, distinguish trivial
  state, choose exact pins versus version constraints, determine the depth
  of a dependency review, or tell how the Phoenix assumption applies to an
  existing project. All are already present in the snapshot. Moving the
  positive supervised-work instruction before its prohibition is an
  optional editorial improvement, not a changed safety requirement.
- **Python, Formatting & Linting, Error Handling and Dependencies.**
  Readers asked how new code in an existing mypy project is treated, when
  exception chaining applies, what returning `Optional` means and how
  exclusive `pyproject.toml` use fits existing packaging. The original
  semicolon clauses carry the same overlapping scopes. Existing-project
  mypy and Poetry or pip-tools permission was not removed.
- **Rust, description, Formatting, Async Code, Testing and Dependencies.**
  The reader wanted explanations of the error libraries and Tokio, a
  shorthand example, a permitted action for necessary blocking work, a
  base for `tests/` and a destination for deviation justifications. Those
  gaps are inherited. They do not demonstrate loss of a source rule.
- **Swift, Formatting and Dependencies.** The reader asked what happens
  without a linter configuration, what establishes Swift 6 support, how
  mixed app/library repositories are classified and where a deviation from
  pins is justified. Those conditions were already open in the snapshot.
  None supports the stronger parallel-execution record in finding 2.
- **TypeScript, Error Handling, Async Code and Runtime.** The reader asked
  which parsing operations are boundaries, how returning or aggregating
  promises fits “always await”, where runtime-specific APIs are flagged
  and how runtime minima are inferred from two different settings. Those
  are inherited ambiguities. The cleanup keeps the single handler in each
  layer and the existing package manager ahead of the new-project default.
- **All six kind skills, descriptions and load paragraphs.** Readers
  found the identifiers, “mandate” and procedure names harder than the
  concrete purposes. The description proposal addresses much of this.
  The missing-skill response and the general workflow are explicit
  dependencies on the launch prompt and common skill. Their absence from
  the directory-only read is a limit of that read, not evidence that each
  kind should duplicate them. The imperative to load `grove` remains the
  first operation after the descriptive opening. No instruction authorises
  doing task work before that load.
- **Implementation kind, framework section.** The reader asked whether
  the version condition applies to renames and plumbing, what to do with a
  non-exact manifest, where a non-code citation or unverifiable-source note
  goes, and how the independent challenge acts. The source has these same
  open boundaries. The proposal addresses the obsolete review route. The
  explanation of Context7 identifies its service and two query operations.
- **Prototype kind, final paragraphs.** The reader asked how work awaits a
  person, where the reaction is recorded and what “presentable” permits.
  The common skill owns waiting and retirement, while the original already
  forbids polish. “Normally” does not permit inventing a human reaction.
- **Review kinds, input paragraph.** “Beside” or “next to” can mean
  filesystem adjacency rather than the producer identified by the task.
  The original already used “beside”; the common workflow and the task's
  `Reviews` handle identify the producer. This is a useful future wording
  improvement, not a new producer-identification mechanism.
- **Integration kinds, opening and final paragraphs.** One reader could
  not tell whether “real” means factually true or worth repair, or where
  “your task body” is. The expressly loaded family file supplies the four
  classifications and the acceptance threshold; the common bootstrap
  supplies the task. The local summaries remain subject to those rules.

The command terms “leaf”, “kind” and “handle” remain for the reason the
cleanup protocol allows: Grove's core and its commands still use them.
Their new explanations match the common skill. The explicit replacements
for AFK, HITL, the common skill, source-independent logic and durable
citations preserve their meaning. Any session may still ask a person.

### Proposals, references, provenance and verification evidence

- **Plain descriptions of the kinds.** Naming the launch prompt follows
  the approved research descriptions, confirmed against question 5 of
  `research-decisions-k87`. The proposed review descriptions inherit
  finding 1; approving the general approach does not settle that scope.
- **Descriptions of the six styles.** Stating repository precedence
  matches the bodies. The Bash description also removes the misleading
  function-scope phrase. These remain proposals; the review applied none.
- **Rust 2024.** The [release announcement](https://blog.rust-lang.org/2025/02/20/Rust-1.85.0/)
  and [edition guide](https://doc.rust-lang.org/edition-guide/rust-2024/index.html),
  read on 6 December 2026, support the quoted stabilisation sentence,
  20 February 2025 release date and Rust 1.85.0 requirement. This remains
  an owner choice of default, not a correction applied during cleanup.
- **Python annotations.** The quoted deferred-evaluation statements are
  accurate. Finding 3 supplies the missing distinction and source caveat.
- **Hard-to-reverse decisions.** The common `references/execute.md`
  contains “Review ownership inside a picked leaf” and no section for the
  named allowance. It requires a separate leaf for adversarial review;
  ordinary bounded checks have no quota. Proposal A states that route,
  retains the citation and doubt, and covers the README reference. Its
  scope is a launched Grove leaf that adopted its mandate, as the common
  file specifies; a revised proposal must not generalise that route to
  standalone uses of doubt outside that condition.
- **Removed metadata.** The specification's metadata section and the
  current `launcher/crates/ravel/src/skills/form.rs`, lines 123–196,
  recognise only description, name and hooks. Other keys are recorded as
  ignored. The test at lines 505–535 explicitly includes `paths` to assert
  that it changes nothing. Thus a test mentions the key; it does not use
  it to select applicable files. The examined pack-form check, conformance
  inventory and screen variant builder impose no such selection. Removal
  is also expressly authorised by question 9 of `review-method-k29`.
- **Resources and rights.** The common skill and both family reference
  files exist at the named destinations. The two pinned phrases of
  `grove-impl` remain verbatim, and the manifest does not pin changed
  wording. Its upstream attribution still says adapted; its MIT licence
  is byte-identical to the snapshot. No other reviewed skill has an added
  or removed resource. No licence or provenance defect was found in this
  bounded comparison.
- **Recorded checks and the screen.** The producer recorded a root check,
  conformance control and unchanged before/after engineering digests. No
  raw per-step transcript was supplied as a committed artifact, so this
  review does not independently certify those runs. The screen's Python
  entry points to the current skill tree and its simplified default is
  `HEAD`. The real regression screen remains later work, not evidence
  supplied by this review.

### Scope and evidence limits

Reviewed producer commit `09c0317f` and the twelve conversion commits from
`58b31fc7` through `bab96b9b`, against snapshot `9d1911bf`. The comparison
included the twelve complete skill files, twelve complete semantics records,
the proposals, manifest, README and original licence. Supporting reads
included the brief chain, method decision, clarity instructions, common
procedures, requirements siblings, approved research descriptions, skill
form specification and parser, and Python screen task and configuration.
The review makes no claim about unrelated repository code or sealed trial
material, which was not opened.

Graph verification used project
`Users-antony-Development-AgenticOrchestration-Ravel.gh-issue-6`, generation
`2026-12-05T06:06:03Z`. Metadata and form searches were paged to completion
within their files; the broader metadata search was only discovery. Coverage
checks found no recorded gaps on the evidence paths, but the cleaned skills
had changed metadata and the new records were not tracked in that generation.
The review therefore read their current source directly. Trace results were
used as candidate pointers, not as proof of exhaustive callers. No absence
claim relies on stale graph metadata.

The frozen session discovery descriptor is
`/Users/antony/.cache/ravel/skills/v1/descriptors/35d1f045f959ac6e7b30c40bfaf868b66d6dae9437c86240324b8071806c6798/directories.json`.
