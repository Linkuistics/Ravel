# reply-checks-k137

**Reviews:** `reply-checks-k82`

## Goal

Try to break the hooks that the leaf `reply-checks-k82` built in the writing
pack. Judge the three axes of the corpus review: clear for a person, effective
for the model and good for the skill's purpose.

## Context

- **The artifact.** The commit of `reply-checks-k82`, against its parent
  `cae056d1`. It changes these files:
  - `skills/writing/plugins/writing/craft/technical-communication/scripts/ste-lint.py`:
    the section "the reader checks of the hooks", the log of version 2 and
    the self-test `_selftest_hooks`.
  - `skills/writing/plugins/writing/craft/technical-communication/scripts/tc_hook.py`.
  - The front matter and the sections "The always-on layers" and "The
    checker" of the skill's `SKILL.md`.
  - `skills/scripts/pack-form.py`, the root task `check:pack-form`.
  - The record
    `skills/writing/docs/adr/documents-and-questions-are-gated-replies-are-measured-and-sent-back.md`.
  - The spec `skills/writing/docs/specs/technical-communication.md`, the user
    guide, the record of intended semantics and the design views.
- **The contract.** The owner's decisions in the running log of
  `writing-decisions-k78`: questions 7, 8, 9, 10 (the messages), 12 and 27.
  The hook form in `launcher/docs/specs/skill-discovery.md`, sections
  "Hooks", "Blocks", "The question event" and "The texts of a turn".
- **The record of intended semantics** in
  `skills/writing/docs/semantics/technical-communication.md`, section "The
  hooks", and the list "What the agent must do".
- Read the shared instructions of the clarity reviewer in
  `skills/writing/docs/clarity-reviewer.md` before the read for a person.

## Done when

- Each finding names its file and line, the decision or the passage of the
  contract that it breaks, and a concrete input that shows it.
- The report labels axis 1 as judged by a model that reads for a person, by
  lesson L41.
- The review cuts an integration step only if it has findings worth acting
  on, as `references/integrate-review.md` directs.

## Notes

The specific doubts:

- **What the question check counts.** Does it count each task handle and
  option code that the owner meant, and nothing else? Look at the masking of
  code spans, link targets and quotations. Look at previews, and at names of
  the same shape as an option code.
- **The count at the stop.** Does the count match question 9 on texts across a
  tool call, on a repeated code span, on an exempt text, and after a block?
  Does the fallback to the reply alone change what counts?
- **The reader of diagram labels.** Find D2 or Mermaid sources whose box or
  arrow text it misses. Find sources whose keys, attributes or comments it
  reports as text. The owner's words were "diagrams I read stay plain".
- **The messages.** Does each message say what to write instead, by question
  10? Can the model act on it at once? A model could put a code in code font
  instead of plain words. Does the message invite that?
- **The log of version 2.** Can an analysis follow the series of version 1
  through the marked records? Do `seq`, `since_start`, `last` and
  `after_block` hold for a turn with texts that have no prose words?
- **The new text of the skill.** The owner narrowed the proposals of
  questions 7 and 8, so the sentences in `SKILL.md` are not the approved text.
  Does a fresh reader of the skill alone take from them what the hooks do?

## Decisions (running log)

**The review stays inspection-only.** The inspected producer is commit
`905c3c18`, with its preceding conversion `7de77d21`, against `cae056d1`.
The working copy was empty at entry. No test, build, lint or format command
runs in this review. Counterexamples below are derived from the source, not
reported as executions.

**Diagram labels need integration.** The reader misses visible state names,
quoted flowchart text and labels inherited from a D2 class. These are failures
of the agreed label check, not requests to widen its policy. An integration
belongs immediately after this review, before the Gemini probe, so that the
reported source coordinates do not drift.

**The log has an unresolved contract difference.** The new writer retains the
old omission of texts without prose words. The owner's later choice says one
record for each text. The integration must assess this difference against the
owner's choice, rather than treat the new implementation's spec as approval.

## Findings

The implementation findings below affect the second and third axes: whether
the instructions work for the model and fulfil the skill's purpose. Each is
priority 2: a repair or an explicit resolution of the contract is needed.

### 1. Preserve records for visible texts without prose words

**Where:** `skills/writing/plugins/writing/craft/technical-communication/scripts/ste-lint.py:1359`.
The filtering at lines 1358–1361 drops every result for which `score_reply`
returns `None`. That function returns `None` at lines 1340–1341 whenever the
text has no prose words.

**Contract:** question 7 of `writing-decisions-k78`, lines 226–240, chooses
one record for each text and says the position counts count texts. The owner's
restatement is "the log will score everything I see". Question 27 carries
that decision into the record on gates. The new skill repeats one record for
each text at lines 214–217.

**Concrete input:** after a start record, give `log_turn` these texts, with
`after_block=False`:

```json
["First a look.", "`x` `x` `x` `x`"]
```

The first text produces record 1 with `last=False`. The second produces no
record, although its three repeated spans make `turn_block` hold the stop.
A subsequent call with `["Here is the plain correction."]` and
`after_block=True` writes record 2, rather than record 3. The original turn
has no marked last record. An all-code correction likewise leaves no record
with `after_block=True`.

**Why it matters:** the log cannot account for every text that caused a block,
and its positions omit visible texts. The self-test at lines 2553–2563 and the
new spec at line 207 deliberately describe this omission, but neither is an
owner decision narrowing question 7. Version 1 also omitted code-only replies;
this finding does not claim that version 1 recorded them. It concerns the
new per-text contract. If retaining the omission is intentional, record that
as a substantive proposal for owner decision and reconcile the summaries.

### 2. Read the names displayed by Mermaid state diagrams

**Where:** `skills/writing/plugins/writing/craft/technical-communication/scripts/ste-lint.py:1777`.
The fallback for every kind other than a flowchart or sequence diagram reads
only quoted strings, square brackets and text after a colon. It never adds
implicit state names to `shown`.

**Contract:** question 12 of `writing-decisions-k78`, lines 390–402, requires
each task handle and option code in the boxes and on the arrows of a D2 or
Mermaid source to reach the model. The skill at lines 204–207 and the record's
diagram-label item carry that rule without restricting Mermaid to two kinds.

**Concrete input:** write this complete Mermaid source to a checked `.mmd`
file outside the skipped path classes:

```mermaid
stateDiagram-v2
  A1 --> B2
```

The two boxes display `A1` and `B2`. The fallback collects no label from the
transition, so neither code reaches the gate. A standalone `A1` state has the
same failure. Mermaid's [state-diagram reference](https://mermaid.js.org/syntax/stateDiagram#transitions)
states that transition IDs define states and that a description can replace
their displayed names. This syntax is also used in the repository's
`launcher/docs/design/rhai-configuration/evaluation-states.mmd`.

**Why it matters:** an ordinary supported source can keep exactly the coded
box text the owner required the gate to report. The new spec's description of
the fallback at lines 438–442 documents the algorithm, but it does not resolve
this acceptance gap.

### 3. Respect quotation boundaries in Mermaid flowchart labels

**Where:** `skills/writing/plugins/writing/craft/technical-communication/scripts/ste-lint.py:1697`.
The node reader uses the first closing-shape string, including one inside a
quoted label, as the end of the node.

**Contract:** the same diagram-label decision requires each option code in
the displayed box text to reach the model. A quotation in Mermaid syntax is
not itself a code-span exemption.

**Concrete input:** write this complete source to a checked `.mmd` file:

```mermaid
flowchart LR
  x["Use ] before A1"]
```

The displayed label contains `A1`. The reader ends it at the first `]`, after
`Use `, and marks `x` as labelled. The remaining fragment supplies no implicit
node label, so `A1` is lost. The corresponding input
`x["Use A1 before ]"]` is detected, although only the position of the code
within the same label changed. Mermaid's [flowchart reference](https://mermaid.js.org/syntax/flowchart.html#special-characters-that-break-syntax)
permits quotation marks around troublesome label characters.

**Why it matters:** even the explicitly supported flowchart reader can report
a coded diagram as clean. This is separate from support for other diagram
kinds: its cause is the premature delimiter search.

### 4. Resolve D2 class labels that a box actually displays

**Where:** `skills/writing/plugins/writing/craft/technical-communication/scripts/ste-lint.py:1627`.
The reader ignores class definitions, and treats a class application as an
attribute without resolving its label. It therefore falls back to the object's
key even when a class provides the displayed label.

**Contract:** question 12 and the record's diagram-label item require the
text a reader sees in each box. The spec at lines 428–435 and the semantics
record's diagram-label item say a key is the label only when no label exists.

**Concrete input:** write this complete source to a checked `.d2` file:

```d2
classes: {
  coded: {
    label: A1
  }
}
x: {
  class: coded
}
```

The class supplies `A1` as the box label, but the reader collects only `x`.
Conversely, changing the object key to `B2` and the class label to `Plain`
reports `B2`, although that key is hidden by the label. D2's
[class reference](https://d2lang.com/tour/classes/) defines attribute reuse
and local overrides.

**Why it matters:** the same omission produces both missed reader text and
instructions to rewrite an invisible key. Skipping unused class definitions
is sensible; ignoring labels of an applied class loses the agreed surface.

## Clarity read and its limits

Clarity for a person, the first axis of this review, was judged by a model
that reads for a person. It is a stand-in's verdict, not a person's.

A fresh subagent received the cleaned skill and the shared clarity-reviewer
instructions, with no original, semantics record, proposals or producer
conclusions. It inventoried all 17 files and read the main skill, its ten
references, both always-on texts, the licence, and reader-facing script text.
It ran no checker and made no executable-behaviour claims. No file was
unreadable, and it found no file without a route from another passage.

Its independent explanation understood the scope, precedence, sentence
limits, manual checks, conversion, switch, document findings, refused
questions, per-text logging and the one-correction limit. It understood that
the first reply is already visible when the stop acts. This supports the broad
meaning of the new hook layers, subject to the implementation findings above.

The reader marked these passages. They are supplementary observations rather
than further repair obligations:

- **Gap:** `SKILL.md`, "Existing documents", introduces "jj", "parent
  change" and "working copy on top" without identifying that version-control
  tool. A reader familiar with Git can stop there. This predates the reviewed
  change and does not earn scope for this integration.
- **Slow:** `scripts/tc_hook.py:5` and `:69`, and the wrapper's opening,
  explain "form" through "skill form". The concrete input object is described
  later. This wording largely predates the change.
- **Slow:** `scripts/tc_hook.py:203` and `scripts/ste-lint.py:1417` introduce
  the historical "writing sitting" without explaining the private term. The
  present rule is recoverable, so this is optional wording work.
- **Misreading:** `scripts/ste-lint.py:701` says quotations "are checked as
  code is not", while the main scope and punctuation reference exclude them.
  This old docstring contradicts its intended account; the executable masking
  does exclude quotations. It is outside the new behaviour.
- **Gap:** `scripts/ste-lint.py:1355` says a "block came before the texts",
  while the file also uses "block" for a unit of prose. The new field means a
  held end of the turn. The external hook contract resolves it, so clarify it
  if this docstring is touched during repair.
- **Misreading:** `scripts/ste-lint.py:1491` and `:1529` say the human cannot
  follow the matched codes and that the text reasons with them. For example,
  `The drawing language, D2, supports labels.` matches without establishing
  either claim. The main skill at lines 135–137 correctly says a pattern
  cannot establish whether a plain statement came first. The messages already
  give positive instructions for the retry or correction. The owner accepted
  pattern false alarms, so this observation concerns the strength of the
  explanation, not whether the check may block.

The fresh reader left external dependencies unopened: the controlled-English
standard, project house conventions, Ravel's hook specification, version-control
tools, Grove and historical provenance. The parent used the hook specification
and the owner's decisions for the implementation comparison. Reader clarity
was not inferred from mechanical checker scores.

## Inspection evidence and remaining verification

Graph verification used project
`Users-antony-Development-AgenticOrchestration-Ravel.gh-issue-6`, generation
`2026-12-05T02:48:09Z`, at Tier 2. Searches of `*tc_hook.py` and the relevant
symbols of `*ste-lint.py` were complete for those queries. Exact snippets and
the stop's inbound and outbound trace were read. The trace included an
unrelated edge to a fixture's `Cart.add`; no claim relies on it.

Coverage checks covered each relied-on source, contract, task and task file.
The three diagram sources had untracked freshness metadata and were read
directly. The scripts scope excludes bytecode caches; this review relies on
the source files, not those caches. No recorded parse gap was reported for
the inspected Python files. These are best-effort graph signals, not a claim
of exhaustive correctness or a repository-wide absence of other defects.

The self-test definitions cover the reconstructed question with 16 option codes,
plain rewrites, repeated spans, exemptions, sample diagrams and log fields.
The root pack-form script exercises fake native payloads, the one-block cap,
the switch and record marks. The log tests explicitly expect the omission in
finding 1; the diagram examples do not cover findings 2–4. This review does
not assert that any task passed. Integration owns executable counterexamples,
repairs and the required pack and root checks.

The launcher's fallback to `reply` alone when `texts` is unavailable is an
explicit contract limitation, not a new defect in this producer. Its one-block
cap and the correction boundary are likewise owned by Ravel. The reader's
matching of repeated spans, the reply exemption and the positive correction
messages were inspected without finding another material obligation here.
