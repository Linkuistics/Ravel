# Proposals for the design skills

This file lists the changes to the design skills that need the owner's
decision. The cleanup of each skill makes the edits that keep the meaning. A
change of what an agent must do, must not do or may do is substantive. The
cleanup lists such a change here, and it does not apply it. The owner decides
every proposal of this folder in one sitting, `design-decisions-k106`. A later
step, `design-changes-k107`, applies the approved proposals and nothing else.

Each proposal gives the original text, the proposed text, the reason and the
axis that it serves. The three axes are clear for a person, effective for the
model and good for the skill's purpose.

## model-led-development

The cleanup of `model-led-core-k102` wrote the proposals in this section.
The cleanup of `model-led-references-k103` found no substantive change in
`references/routing-table.md` or `references/instruments.md`, and it added no
proposal. Each path is relative to
`plugins/design/craft/model-led-development/`.

### A plain description for model-led-development

**Original text.** The description in the front matter of `SKILL.md`. The
conversion split it into sentences, and the cleanup did not change it.

```text
Route a specification question to the instrument that answers it, then let the checked model lead the implementation. Alloy answers with counterexample structures, and Quint answers with counterexample traces. A type system or an argument surface answers some questions for free, and often no model is needed at all. Use it when you write a design document or a specification, or implement against a model that already exists. Use it when you decide whether a property is worth modelling before you build it. Use it also when you distrust a green suite, a coverage report or a reachability table.
```

**Proposed text.**

```text
Choose what can answer a question about a specification, then let a checked model lead the implementation. Alloy models structure and answers with counterexample structures, and Quint models state machines and answers with counterexample traces. The type system or the arguments that a command accepts answer some questions at no cost, and often no model is needed at all. Use it when you write a design document or a specification, or implement against a model that already exists. Use it when you decide whether a property is worth modelling before you build it. Use it also when you distrust a green test suite, a coverage report or a reachability table.
```

**Reason.** A harness shows the description when it lists the skills. A
person and a model read it to decide whether the skill applies. The original
uses "argument surface", which the body no longer uses. It names Alloy and
Quint without saying what each models, and the body now says it. "Route" and
"instrument" are the skill's own words for choosing what answers a question.

The proposed description says what the agent does in the words of the
cleaned-up body. The cases of use stay the same. Question 9 of
`review-method-k29` counts a changed description as substantive.

**Axis.** Clear for a person.

### Say where the log of modelling sessions lives

**Original text.** `references/keeping-a-log.md`, the last paragraph of the
section "Why the log and the skill cannot be one artifact". The cleanup
changed "are not decoration" to "matter".

```text
So **every session that reaches for a formalism *or runs one* appends an entry
before it finishes. One later session turns the whole log into the skill.** The
words *or runs one* matter. A sweep, a control, a scope run and a review are
each an instrument reading. The campaign that measured this practice on itself
found that exactly those sessions are the ones that stop appending (below).
```

**Proposed text.** Option A adds a paragraph after it:

```text
Keep the log as one Markdown file in the project's repository, beside its
design documents. If the project already has such a log, append to it. If it
has none, the first session that needs the log creates it. Each session
appends its entry at the end, and no session rewrites an earlier entry.
```

**Reason.** The skill tells every session that reaches for a formalism, or
runs one, to append an entry. It never says where the log is, who creates it
or how an entry joins it. A person cannot tell whether the skill expects one
log for each project, each model or each session. A model can write the
entry into its reply, where no later session reads it.

The last sentence of option A adds a rule that the skill does not state
today. The file's section on decay shows the harm when a session copies or
annotates another session's entry instead of writing its own. That evidence
does not forbid an annotation beside a new entry. The source log itself
revised some entries in place, such as entry 045. So the owner can take
option A without its last sentence.

**Alternatives.**

- Option B: say only that the project chooses where the log lives, and that
  every session of one project appends to the same log.
- Option C: leave the text as it is. The record of intended semantics then
  states that the skill leaves the location to the agent.

**Recommendation.** Option A. It gives a model one action, and it keeps the
evidence where the design documents and their reviewers can find it.

**Axis.** Effective for the model.

## cli-tool-design

The cleanup of `design-crafts-k104` wrote the proposals in this section. Each
path is relative to `plugins/design/craft/cli-tool-design/`.

### A plain description for cli-tool-design

**Original text.** The description in the front matter of `SKILL.md`. The
conversion and the cleanup did not change it.

```text
Guidelines for designing LLM-friendly command-line tools — structured output, help text with examples, actionable errors, exit codes, consistent flags. Use when designing, writing, auditing, or refactoring a CLI tool.
```

**Proposed text.**

```text
Design a command-line tool that AI agents can learn and drive. It covers structured output, help text with examples, errors that name a remedy, exit codes and consistent flags. Use when you design, write, audit or refactor a command-line tool.
```

**Reason.** A harness shows the description when it lists the skills. A
person and a model read it to decide whether the skill applies. The first
sentence of the original has no verb. "LLM-friendly" and "actionable" are
words that the cleaned-up body replaced with explicit ones. The cases of use
stay the same.

Question 9 of `review-method-k29` counts a changed description as
substantive.

**Axis.** Clear for a person.

### The audit line on identifiers follows the skill's rule

**Original text.** `references/auditing-and-refactoring.md`, the section
"Audit checklist", under "Conventions". The cleanup replaced the coined words
of the original line, "Identifiers are prefix-typed and round-trippable".

```text
- [ ] Identifiers carry a prefix that names their type, and other commands accept them unchanged.
```

**Proposed text.**

```text
- [ ] The identifiers that the tool returns are unambiguous and stable, and other commands accept them unchanged. The tool's own identifiers carry a prefix that names their type.
```

**Reason.** The line restates item 10 of `SKILL.md`, "Stable, parseable
identifiers". Item 10 prefers a prefix that names the type, and it tells the
tool to pass identifiers that it does not own through unchanged. Examples
are a file path and a git SHA.

The audit line requires a prefix on every identifier. An audit then records a
finding against each tool that obeys item 10 for a git SHA. The line also
leaves out the stability that item 10 requires. The proposal makes the line
agree with item 10. It changes which findings an audit records, so it is
substantive.

**Alternative.** Leave the line as it is. The record of intended semantics
then states that the audit line is stricter than item 10.

**Recommendation.** The proposed text.

**Axis.** Good for the skill's purpose.

## codebase-design

The cleanup of `design-crafts-k104` wrote the proposal in this section. The
path is relative to `plugins/design/craft/codebase-design/`.

### A plain description for codebase-design

**Original text.** The description in the front matter of `SKILL.md`. The
conversion split its last sentence in two and changed no word.

```text
Shared vocabulary and checkable principles for deep modules, structural simplicity, and testable seams — Ousterhout, Hickey, and Feathers, language-neutral. Use when designing or reviewing a module's interface, restructuring coupled code or state, or deciding where a seam goes. Use also when judging whether an abstraction earns its place, or making code more testable.
```

**Proposed text.**

```text
Design or review the structure of code with one vocabulary and principles drawn from Ousterhout, Hickey and Feathers, in any language. It covers modules with simple interfaces, concerns that vary independently, and places where a test can replace behaviour. Use when you design or review a module's interface, restructure coupled code or state, or decide where a seam goes. Use also when you judge whether an abstraction pays for itself, or make code easier to test.
```

**Reason.** The description is the first text that a person and a model read,
before the glossary. "Deep modules", "structural simplicity" and "testable
seams" assume the vocabulary that the body explains. The first sentence has
no verb.

The proposed text says what each of the three subjects means in plain words.
It keeps "seam" in the cases of use, because the field uses the word. A
person who decides where a seam goes knows it. The cases of use stay the
same.

**Axis.** Clear for a person.

## decision-records

The cleanup of `design-crafts-k104` wrote the proposal in this section. The
path is relative to `plugins/design/craft/decision-records/`.

### Merge decision-records into recording-decisions

**Original text.** The whole skill: `SKILL.md` and
`LICENSES/mattpocock-skills.LICENSE`. The skill states the set of decision
records as the fewest records that explain the current design. It also states
these subjects:

- what one record holds
- the rework in place, and the identity by slug
- the test of when to write a record, with the qualifying examples
- the template

**Proposed text.** The design folder no longer ships `decision-records`. Its
content joins the general skill `recording-decisions` of the process folder,
and the merged skill keeps that name. These are the parts of the move:

1. Fold the content into `recording-decisions/decision-record-format.md`.
   Keep each rule that both texts state once, in the wording of the format.
   The process manifest pins that wording. Three of its rows pin a phrase:
   "All three, not any one", "never appends a superseding record" and
   "bridge pointing both ways". Add to the format the content that only
   `decision-records` holds:
   - the reason not to number records
   - what a record leaves out
   - the kinds of decision that clear the test
   - the template
   - the section on considered options, with what would reopen each
   - the section on consequences
2. Settle the conflict below on the rejected alternative.
3. Remove the sentence of the format that points to `decision-records`, "The
   `decision-records` skill goes deeper into the philosophy and the
   template. What binds without it is stated here." Remove the row
   `decision-record-format-cites-decision-records-with-fallback` of the
   process manifest, which pins its second sentence. The layering record
   says that this citation ends when the two skills merge.
4. Move the licence file to `recording-decisions/LICENSES/`, and move the
   section "`decision-records`" of `plugins/design/PROVENANCE.md` to the
   provenance file of the process folder. The section's facts stay: the
   template, the examples and the test are adapted from `mattpocock/skills`
   at `b8be62ff`, and the rest is original.
5. Change each citation of `decision-records` to `recording-decisions`:
   `codebase-design/SKILL.md`, the engineering skill `simplify-project` and
   its record, and the READMEs of the design and process folders.
6. Bring the record of `recording-decisions` up to date, and retire the
   record `decision-records.md` of this folder.

**The conflict on the rejected alternative.** The two texts disagree on
when a record names the rejected alternative.

- `decision-records` names it "only when the rejection is non-obvious and
  someone will otherwise propose it again". A record can be one paragraph
  with no alternative in it.
- The format's minimal record always holds four things. One of them is "the
  rejected alternative, and the reason for its rejection".

The test of when to write a record requires a real trade-off in both texts.
So each record that passes the test has a rejected alternative to name.

**Options.**

- Option A: keep the format's rule. Every record names its rejected
  alternative and the reason, in one sentence at least. The section on
  considered options stays optional, for several alternatives or for what
  would reopen each.
- Option B: keep the rule of `decision-records`. A record names the rejected
  alternative only when its rejection is not obvious. The format's list of
  four things then marks the alternative as conditional.

**Recommendation.** Option A. The format binds each Grove session that
considers a record today, and its rule costs one sentence for each record. A record that omits the
alternative invites a later reader to propose it again, which is the harm
that both texts name.

**Reason for the merge.** The two skills state the same test, the same
minimal record and the same rule of rework in place, in different words. A
session that loads both reads two statements of one rule. The record
[skills are layered by subject](../../../../docs/adr/skills-are-layered-by-subject.md)
puts the project records in the process folder. It states this merge at this
folder's sitting, and `looper-decisions-k100` chose the name
`recording-decisions`. The merge moves a skill to another folder, so question
9 of `review-method-k29` counts it as substantive.

**Axis.** Good for the skill's purpose.
