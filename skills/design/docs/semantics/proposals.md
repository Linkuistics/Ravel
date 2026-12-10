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
