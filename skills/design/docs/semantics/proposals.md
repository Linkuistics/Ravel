# Proposals for the design skills

This file lists the changes to the design skills that need the owner's
decision. The cleanup of each skill makes the edits that keep the meaning. A
change of what an agent must do, must not do or may do is substantive. The
cleanup lists such a change here, and it does not apply it. The owner decides
every proposal of this folder in one sitting, `design-decisions-k106`. A later
step, `design-changes-k107`, applies the approved proposals and nothing else.

The owner decided every proposal in that sitting, and its running log records
each decision in the owner's words. `design-changes-k107` applied the
approved changes. This file keeps each proposal as the cleanup wrote it.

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

The cleanup of `design-crafts-k104` wrote the first two proposals in this
section. Its review, `design-crafts-k203`, found that the proposal on
identifiers kept a compulsory prefix. The integration `design-crafts-k204`
revised that proposal and added the last two. Each path is relative to
`plugins/design/craft/cli-tool-design/`.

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

The same reference, the section "Anti-patterns to flag":

```text
- **Bare-integer IDs.** They force agents to remember the type of each ID themselves.
```

**Proposed text.** Option A keeps the preference of item 10. It replaces the
audit line:

```text
- [ ] The identifiers that the tool returns are unambiguous and stable, and other commands accept them unchanged. Identifiers that the tool does not own pass through unchanged.
- [ ] Where the tool's own identifiers could be ambiguous, a prefix names their type.
```

It also replaces the anti-pattern:

```text
- **Bare integers as the tool's own IDs.** They force agents to remember the type of each ID themselves. An integer ID that the tool does not own, such as one from an upstream API, passes through unchanged.
```

**Reason.** The audit line restates item 10 of `SKILL.md`, "Stable,
parseable identifiers". Item 10 requires identifiers that are unambiguous,
stable and accepted by other commands unchanged. It says that a prefix that
names the type "beats" a bare integer, which is a preference. It tells the
tool to pass identifiers that it does not own through unchanged. Examples
are a file path and a git SHA.

The audit line requires a prefix on every identifier. An audit then records a
finding against each tool that obeys item 10 for a git SHA. The line also
leaves out the stability that item 10 requires. The anti-pattern flags an
integer from an upstream API, which item 10 tells the tool to pass through.

Option A makes both lines agree with item 10. A tool whose own identifiers
are unambiguous and stable without a prefix, such as UUIDs, passes. Both
options change which findings an audit records, so they are substantive.

**Alternatives.**

- Option B: require a prefix on the tool's own identifiers. The second
  checklist line of option A then reads "The tool's own identifiers carry a
  prefix that names their type." This rule is stronger than item 10, so item
  10 would change to match it.
- Option C: leave both lines as they are. The record of intended semantics
  then states that the audit is stricter than item 10.

**Recommendation.** Option A. It changes no rule of `SKILL.md`, and it stops
findings against identifiers that item 10 allows.

**Axis.** Good for the skill's purpose.

### The audit separates confirmation from a safety override

**Original text.** `references/auditing-and-refactoring.md`, the section
"Audit checklist", under "Behaviour".

```text
- [ ] Destructive commands support `--yes` or `--force` for non-interactive use.
```

**Proposed text.** Option A:

```text
- [ ] Destructive commands support `--yes` for non-interactive confirmation. `--force` overrides safety checks, and it does not replace `--yes`.
```

**Reason.** Item 4 of `SKILL.md` gives the two flags different jobs. `--yes`
gives "non-interactive confirmation". `--force` overrides safety checks, and
it is "distinct from `--yes`". Item 7 asks for a `--yes` alternative to each
interactive confirmation.

The audit line accepts either flag. A new destructive tool with only
`--force` passes the audit, although a driving agent that runs it unattended
then turns off its safety checks.

The three factors that excuse a line do not excuse this case. The tool can
have the intended shape and audience, and no convention that it must keep.
The line comes from the snapshot `0a294100`. The conversion did not cause it.
The proposal changes which findings an audit records, so it is substantive.

**Alternative.** Option B: leave the line as it is. The record of intended
semantics then states that the audit accepts `--force` as the
non-interactive path.

**Recommendation.** Option A. A driving agent that runs a destructive
command without a prompt then keeps the safety checks of the tool.

**Axis.** Effective for the model, and good for the skill's purpose.

### The short audit lines keep the exceptions of SKILL.md

**Original text.** These passages of `references/auditing-and-refactoring.md`.
The section "Audit checklist", after the scoping paragraph:

```text
Answer each remaining line with yes or no. Each "no" is a finding.
```

The same section, under "Output" and under "Errors":

```text
- [ ] No ANSI colour or progress animation in non-TTY output.
```

```text
- [ ] Common errors name their remedy.
```

The section "Anti-patterns to flag":

```text
- **Inconsistent exit codes.** `1` for everything, or `0` on partial failures.
```

The section "When refactoring an existing tool", steps 1, 3 and 4:

```text
1. Add `--json` everywhere that it is missing. Do not change defaults.
```

```text
3. Audit and rewrite the error messages, with an actionable remedy and error codes.
4. Add examples to every `--help`.
```

**Proposed text.** Option A changes each passage.

```text
Answer each remaining line with yes or no. A "no" in the first five groups is a finding. A "no" in the group "Discoverability" is an observation, because `SKILL.md` makes those subcommands optional.
```

```text
- [ ] No progress animation in non-TTY output, and no ANSI colour there unless the caller asks for it, such as with `--color always`.
```

```text
- [ ] Common errors name their remedy, or say that none exists.
```

```text
- **Inconsistent exit codes.** `0` on partial failures, or `1` for every failure where a caller needs to branch on the reason.
```

```text
1. Add `--json` to each command that emits data and lacks it. Do not change defaults.
```

```text
3. Audit and rewrite the error messages. Each names its remedy, or says that none exists, and carries an error code where a program reads it.
4. Add examples to the `--help` of each command that an agent invokes directly.
```

Option A also adds a sentence at the end of the scoping paragraph of the
refactor section:

```text
The exceptions that `SKILL.md` gives for one command also hold here.
```

**Reason.** The audit reference gives short forms of the rules in `SKILL.md`.
Six of them leave out an exception or an option that `SKILL.md` states. In
each case below, the audit records a finding where `SKILL.md` allows the
choice:

- A tool without `capabilities`, `schema` or `llm-instructions`. "Optional
  but valuable" calls these subcommands optional. The rule "Each 'no' is a
  finding" gives no way to tell an optional choice from a failed rule.
- A caller that gives `--color always` for captured output. Item 7 allows the
  colour.
- An error that has no remedy and says so. Item 3 allows it, so that the
  driving agent stops retrying.
- A tool with one non-zero code, whose callers never branch on the reason.
  Item 8 makes zero and non-zero the minimum.
- A command that emits only a status line, or a rarely used internal
  subcommand. Items 1 and 2 excuse them. Steps 1 and 4 say "everywhere" and
  "every `--help`". The scoping paragraph of the refactor names only the
  three factors for a whole tool.

The anti-pattern on bare integers has the same gap. The proposal "The audit
line on identifiers follows the skill's rule" takes it. Each passage comes
from the snapshot `0a294100`, and the conversion did not cause it. The
proposal changes which findings an audit records, so it is substantive. It
adds none of the optional subcommands.

**Alternatives.**

- Option B: change no line, and add one sentence before the checklist: "Each
  line is a short form of a rule in `SKILL.md`. Where they differ, the rule
  in `SKILL.md` decides, with its exceptions." It is shorter, but a model that
  walks the lines must still find each exception itself.
- Option C: leave the passages as they are. The record of intended semantics
  then lists each case where the audit is stricter than `SKILL.md`.

**Recommendation.** Option A. Each line then gives the right answer where it
is read, without a second look at `SKILL.md`.

**Axis.** Clear for a person, effective for the model, and good for the
skill's purpose.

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

## grove-design

The cleanup of `design-kinds-k105` wrote the proposals in this section. Each
path is relative to `plugins/design/skills/grove-design/`.

### A plain description for grove-design

**Original text.** The description in the front matter of `SKILL.md`. The
conversion and the cleanup did not change it.

```text
The `design` session kind — given requirements, establish how, and deliver a spec, an ADR set, or both. Use when a grove mandate names this skill, or when running a `design` session in a grove working tree.
```

**Proposed text.**

```text
The skill for a Grove `design` session. The session takes settled requirements and establishes how to build them. It delivers a spec, a set of decision records, or both, and it leads its discussions with diagrams. Use when the launch prompt names this skill, or when running a `design` session in a Grove working tree.
```

**Reason.** A harness shows the description when it lists the skills. A
person and a model read it to decide whether the skill applies. The first
sentence of the original has no verb. "ADR set" and "grove mandate" are
Grove's own words, which the cleaned-up body explains or replaces.

The proposed text follows the descriptions that the owner approved for the kinds
of the engineering and looper folders. It adds the visual discussion, which
is the default working surface of the body. The cases of use stay the same.

Question 9 of `review-method-k29` counts a changed description as
substantive.

**Axis.** Clear for a person.

### Say what the visual document is for in a session with no human present

**Original text.** `references/visual-design-discussion.md`, the first
paragraph of the section "Present in a browser". The conversion split its
sentences.

```text
When the design discussion starts, start or reuse a browser presentation.
Give the human its URL. Serve the visual document at a stable browser URL. Do
not wait for a separate request for diagrams or for hosting.
```

**Proposed text.** Option A adds a paragraph after it:

```text
A `design` session normally runs with no human present. When no person takes
part in the discussion, still write the visual document and keep it beside
the spec or the decision records. Do not start a server. Name the path of
the visual document in the session's report instead of a URL.
```

**Reason.** `SKILL.md` says that a `design` session normally runs with no
human present. The guide tells the agent to start a browser presentation when
the discussion starts, and to give the human its URL. The skill does not say
what the agent does when no person takes part.

A model can start a server
that nobody opens. It can also skip the visual document, although the skill
makes it the default working surface. A person cannot tell which of the two
the owner intends.

**Alternatives.**

- Option B: say that the browser presentation and the visual document apply
  only when a person takes part. A session with no human present then writes
  only the spec or the decision records.
- Option C: leave the text as it is. The skill then still does not say what
  the agent does when no person takes part. The record of intended semantics
  keeps the question as an open point.
- Option D: say that the agent serves the visual document at a browser URL
  whether or not a person takes part. The original text does not say this.
  So this option is a new policy, like options A and B.

**Recommendation.** Option A. It keeps the diagrams that a later reader and
the review of the design use. It avoids a server that nobody opens.

**Axis.** Effective for the model.

## grove-review-design

The cleanup of `design-kinds-k105` wrote the proposal in this section.

### A plain description for grove-review-design

**Original text.** The description in the front matter of `SKILL.md`. The
conversion and the cleanup did not change it.

```text
The `review-design` session kind — a fresh-context, inspection-only adversarial read of one design artifact — a spec, an ADR set, or both, producing findings and no fixes. Use when a grove mandate names this skill, or when running a `review-design` session in a grove working tree.
```

**Proposed text.**

```text
The skill for a Grove `review-design` session. The session reads one design artifact without the conversation that produced it, and tries to break it. The artifact is a spec, a set of decision records, or both. The session inspects without changing anything, and it reports findings without fixes. Use when the launch prompt names this skill, or when running a `review-design` session in a Grove working tree.
```

**Reason.** The first sentence of the original has no verb, and it nests one
dash inside another. "Fresh-context", "inspection-only" and "ADR set" are
compressed words that the cleaned-up body explains. The proposed text follows
the description that the owner approved for `grove-review-impl`. The cases of
use stay the same.

Question 9 of `review-method-k29` counts a changed description as
substantive.

**Axis.** Clear for a person.

## grove-integrate-review-design

The cleanup of `design-kinds-k105` wrote the proposal in this section.

### A plain description for grove-integrate-review-design

**Original text.** The description in the front matter of `SKILL.md`. The
conversion and the cleanup did not change it.

```text
The `integrate-review-design` session kind — triage one `review-design` leaf's findings and apply the real ones. Use when a grove mandate names this skill, or when running an `integrate-review-design` session in a grove working tree.
```

**Proposed text.**

```text
The skill for a Grove `integrate-review-design` session. The session checks each finding of one `review-design` session, and it applies the findings that are real. Use when the launch prompt names this skill, or when running an `integrate-review-design` session in a Grove working tree.
```

**Reason.** "Triage" and "leaf" are words that a person must learn first.
The proposed text follows the description that the owner approved for
`grove-integrate-review-impl`. The cases of use stay the same.

Question 9 of `review-method-k29` counts a changed description as
substantive.

**Axis.** Clear for a person.

## visual-design-discussion

The cleanup of `design-kinds-k105` found no substantive change in this
skill, and it added no proposal.
