# engineering-decisions-k92

## Goal

Put every proposal of the engineering folder to the owner in one sitting. Follow
the cleanup protocol in the corpus-review brief.

## Context

- `skills/engineering/docs/semantics/proposals.md`, with each proposal that the
  cleanups and their reviews listed.
- The reports of the folder's reviews and integrations.

## Done when

- The owner decided each proposal: approved, changed or rejected.
- The running log records each decision in the owner's words, beside the
  proposal.

## Notes

- Group the proposals by skill. For each one, give the original text, the
  proposed text, the reason and the axis, as the cleanup wrote them.
- Ask about one decision at a time where decisions depend on each other.

## Decisions (running log)

**The full interview does not apply.** This is the session's judgement, not
the owner's decision. The folder has 17 proposals for 15 skills. Only one pair
has linked answers: the two proposals for the file of spawn commands of
`doubt-driven-development`. One proposal replaces the whole file, and the
other changes one paragraph of it. No third question links to that pair, so
no group of three linked questions exists.

The session still puts every proposal to the owner, because the cleanup
protocol gives the owner each decision.

**The linked pair becomes one question.** This is the session's judgement.
The question on the file of spawn commands offers the replacement of the
whole file, the change of the one paragraph alone, and no change. So no
answer depends on a later question.

**Every question gets a rehearsal.** This is the session's judgement. In the
requirements sitting, on 5 December 2026, the owner approved a rehearsal
before every question, and at most two rehearsals of one question. The
installed `grove-requirements` skill predates that decision. So this session
applies it, as the research sitting did. A fresh subagent receives the
introduction, one question and the skill-loading obligations, and nothing
else.

**The questions go by skill, several to a dialog.** This is the session's
judgement. No question depends on another. So each dialog holds the questions
of one skill or one group of skills, up to four. Each question stays separate
in the dialog, and each has its own options.

The message before the dialog gives each proposal's original text, proposed
text, reason and aim. It adds the review's view and the session's
recommendation with its evidence. The dialog carries no preview, because a
preview can fail to reach the owner (lesson L133).

**The order of the questions.** This is the session's judgement. The six kind
skills come first, then the six coding styles. `doubt-driven-development`,
`simplify-project` and `using-codebase-memory` follow, in the order of the
proposals file. Within each group, the description comes last, because a
description summarises the rules that the other decisions settle.

**The additions of the session stay apart.** This is the session's judgement.
Where the session repairs or extends a proposed text, the message shows the
cleanup's text and the addition apart. Each addition is the owner's to
decide. A text that differs from the cleanup's gets a second review after the
application writes it, as in the research sitting.

**The writes wait for the shared understanding.** This is the session's
judgement. The running log records each decision as it settles. The session
changes no other file, and it makes no commit, until the owner agrees with a
summary of the decisions. The requirements sitting approved that order on
5 December 2026.

**Evidence for the question on the Rust edition.** This is the session's
measurement, not a decision. The Rust style puts its edition line under
"Formatting (rustfmt)", and the proposal did not say what the line does to the
formatter. A helper read official sources on 6 December 2026. It checked each
quotation against the raw page source.

- The Cargo manual, `cargo new`: "Default is 2024. Possible values: 2015,
  2018, 2021, 2024".
- The edition guide, "Rustfmt: Style edition": "By default `rustfmt` will use
  the same Style Edition as the standard Rust Edition used for parsing". The
  Style Guide says that the editions 2015, 2018 and 2021 share one style. The
  2024 style sorts names by version, such as x8, x16, x32, x64 and x128.
- rustfmt's `Configurations.md` at tag v1.10.0: `cargo fmt` reads the edition
  from `Cargo.toml`. rustfmt alone, without a configuration, parses as 2015.
  `style_edition` is stable, and rustfmt infers it from `edition`.
- RFC 2052 says: "Rust compilers must support all extant editions". RFC 3085
  replaces it without that sentence, but it says that "existing code does not
  actually break".
- The Style Guide calls the 2024 style "currently nightly-only". rustfmt's
  own list of options marks `style_edition` stable. The question names that
  conflict.

**Evidence: the first five rehearsals passed.** This is the session's
measurement, not a decision. The five questions of the first two groups each
had a rehearsal. Each reader stated the decision and each consequence of each
option, with no miss and no change. Each rehearsal took 4 to 9 tool calls,
6.0 to 9.2 minutes, and 82,000 to 104,000 tokens. The readers' notes led to
these repairs:

- The introduction now names the options beyond approval and rejection. It
  says who wrote each part of a message, and that a repair follows each
  review.
  It also explains the count of five proposals on descriptions.
- Each option that the session does not recommend now states in the dialog
  when it is the better choice.
- The question on `grove-impl` now says that Grove's rule covers only a
  session that the driver started. It explains five of Grove's words.
- The question on the six kind descriptions now names their three shifts of
  meaning. Its option "as written" says that it includes the review's
  repairs.
- The question on the Rust edition now says that the line names no file. It
  marks the reading of the Style Guide's note as the session's inference.
- The question on Python now offers "do not add" instead of "omit". A reader
  saw that "omit" could make an agent remove the statement from code that
  reads hints while it runs.
- A reader found a risk in the proposed style descriptions. The phrase "for
  a repository that has not chosen its own" can make a model skip a whole
  style in a configured repository. The session's addition drops the phrase.

The questions on Python and on the style descriptions changed their
recommended options. So each gets a second rehearsal before the owner sees it.
The other three changed only in wording, and no rehearsal read those repairs.

**Question 1: a hard-to-reverse decision goes to a review task, with the
limit.** On 6 December 2026 the owner chose "Review task, with limit
(Recommended)". The question put three options: a review task with the
session's limit, a review task in every case, and no change.

- `skills/grove-impl/SKILL.md` takes the cleanup's replacement of its last
  paragraph. The session's sentence follows "add the doubt to that leaf's
  body":

  ```text
  When no Grove driver started this session for a selected task, a fresh
  subagent in this session can make the attempt instead.
  ```

- The folder's `README.md` takes the cleanup's sentence in "Kinds".
- Both phrases that `plugins/engineering/conformance/rules.tsv` pins for
  `grove-impl` stay word for word, so no row changes.
- The session's sentence differs from the cleanup's text, so a review reads
  it after the application writes it.
- No spec or decision record holds this change, so the session asked for no
  restatement.

**Question 2: plain descriptions for the six kind skills, with the session's
repair.** On 6 December 2026 the owner chose "Plain, with my repair
(Recommended)". The question put three options: the plain descriptions with
the session's repair, the cleanup's descriptions with the review's repairs,
and no change.

- The six skills take the descriptions in `proposals.md`, section "A plain
  description for each kind skill".
- In the descriptions of `grove-review-impl` and `grove-review-prototype`,
  "in a fresh context" becomes "without the conversation that produced it".
  The two sentences read:

  ```text
  The session reads one implementation without the conversation that produced it, and tries to break it.

  The session reads one prototype without the conversation that produced it, and challenges it.
  ```

- The two repaired descriptions differ from the cleanup's, so a review reads
  them after the application writes them.
- No spec or decision record holds this change, so the session asked for no
  restatement.

**Evidence: the thirteen later rehearsals passed.** This is the session's
measurement, not a decision. They were the second rehearsals of the questions
on Python and on the style descriptions, and the first rehearsals of the
eleven later questions. Each reader stated the decision and each consequence
of each option, with no miss and no change. Each rehearsal took 4 to 9 tool
calls, 5.4 to 9.7 minutes, and 75,000 to 109,000 tokens. The readers' notes
led to small repairs in the asked texts, and no rehearsal read those repairs.

- The cleanup's estimate of "about 20 words" for each style description was
  low. A count of the files gives 135 added words for the six, and 82 with
  the session's addition.
- The new file of spawn commands drops the old file's reason for a review by
  a model of another family. The session's addition restores that sentence.
- The paragraph of the session's addition on nested subagents now also needs
  depth left at the harness's limit.
- The question on a clear instruction overstated its recommended option. An
  open choice gets a doubt step only when a case of "When to use" applies.
- The question on the description of `simplify-project` had lost one row of
  the cleanup's table. The question on the description of
  `using-codebase-memory` counted "directly and indirectly" as two words.
- The introduction now says that most questions offer the proposed text. A
  question with an addition of the session offers the proposal with that
  addition, and the free-text answer can take the proposal without it.

**The owner's rule for the coding styles.** On 6 December 2026 the owner
declined the dialog of the coding-style group. It held the questions on the
Rust edition, the Python statement and the style descriptions. The owner
wrote:

<!-- tc: off because the owner's words are quoted verbatim -->
> Our rules should use latest version and best practices for each language
<!-- tc: on -->

- The session reads the rule as general for the six coding styles. Each style
  targets the latest stable release of its language and that language's
  current best practices. The first rule of each style stays: the
  repository's own configuration wins.
- The rule settles the Rust edition: 2024, the latest edition.
- The rule settles the direction of the Python statement. Python 3.14 is the
  latest release, and it defers the evaluation of hints. So the style no
  longer recommends `from __future__ import annotations`.
- The question on the style descriptions does not depend on the rule, so the
  session puts it again.

**Question 3: the Rust default becomes 2024, by the owner's rule.** The owner
did not choose an option, because the rule above answers the question.

- `craft/coding-style-rust/SKILL.md`, section "Formatting (rustfmt)", takes
  the cleanup's text: `- **Edition:** 2024`.
- The text is the cleanup's, so it needs no second review.
- No spec or decision record holds this change, so the session asked for no
  restatement.

**Question 4: the Python style stops recommending the statement, by the
owner's rule.** The owner did not choose an option. The session derived this
text from the rule, and the owner accepts or changes it with the summary:

```text
- Do not add `from __future__ import annotations`. Python 3.14 defers the evaluation of annotations
```

The session first wrote "Do not use". It changed the verb to "add" before the
summary, because "use" can read as an order to remove the statement from
working code. It also dropped the clause "and it deprecates the statement".
The rule does not need it, and the rehearsal of the summary doubted it. The
task under the owner's rule checks each version claim against the official
notes.

- The text replaces the item in `craft/coding-style-python/SKILL.md`, section
  "Type Hints".
- A project whose configuration supports an older Python follows that
  configuration, by the style's first rule.
- The text differs from the cleanup's, so a review reads it after the
  application writes it.

**The session's plan for the owner's rule.** This is the session's proposal,
and the owner accepts or changes it with the summary.

- The six styles make more version claims than the two proposals cover. Bash
  assumes "bash 4 or later". Elixir assumes "Phoenix 1.7+". Swift names
  "Swift 6". Python names `asyncio.TaskGroup` with "(3.11+)". Each style also
  names its tools, and "best practices" reaches those choices.
- A new `impl` task follows the task that applies this sitting's decisions.
  It checks each style against the latest stable release and the official
  guidance of its language. It updates each rule that the check changes, and
  it cites an official source for each version claim, as `grove-impl`
  directs. It keeps each description in line with its body.
- A review reads the new task's changes, because the owner has not seen them.
- The task and its review land before `screen-run`, because the screen tests
  `coding-style-python`.

**Question 5: style descriptions that say the configuration wins, with the
session's addition.** On 6 December 2026 the owner chose "Approve, with my
addition (Recommended)". The question put three options: the descriptions
with the session's addition, the cleanup's descriptions, and no change.

- The six styles take the descriptions in `proposals.md`, section "Each
  description says that the repository's own configuration wins".
- Each drops the phrase "for a repository that has not chosen its own". A
  rehearsal reader predicted that the phrase can make a model skip a whole
  style in a configured repository.
- The Rust description says "writing tests first" in place of "tests first".
- The six descriptions differ from the cleanup's, so a review reads them after
  the application writes them.
- If the task under the owner's rule changes a tool that a description names,
  it changes the description to match.
- No spec or decision record holds this change, so the session asked for no
  restatement.

**Question 6: a general file of spawn instructions, with the session's two
sentences.** On 6 December 2026 the owner chose "General file, my sentences
(Recommended)". The question put three options: the general file with the
session's sentences, the owner's commands with the paragraph marked optional,
and no change. The answer settles both proposals for the file.

- `references/harness-spawns.md` takes the cleanup's replacement file. Its
  last paragraph starts with the session's two sentences:

  ```text
  A cross-model read stays optional. A model of a different family that
  reviews the author's output catches failure modes that self-review cannot
  catch. For such a read, start a second harness headless on another model,
  with the same prompt.
  ```

  The rest of that paragraph follows as the cleanup wrote it, from "Keep the
  four safety properties".
- The owner's commands leave the shipped skill, and the repository's history
  keeps them. A copy in the owner's own skills, such as PersonalSkills, is
  the owner's step, outside this grove.
- `SKILL.md` says that the file "gives the commands that start a reviewer
  from Codex, pi and Claude Code". The application changes that sentence to
  match the new file, which tells how to start the reviewer on each harness.
- The session's sentences and the changed pointer differ from the cleanup's
  texts, so a review reads them after the application writes them.
- No spec or decision record holds this change, so the session asked for no
  restatement.

**Question 7: a subagent may apply the skill where its harness allows it,
with the session's heading.** On 6 December 2026 the owner chose "Depends on
harness, my heading (Recommended)". The question put three options: the rule
by harness with the session's heading, the main-session rule with a new
reason, and no change.

- `SKILL.md`, section "Run this skill from the main session", takes the
  cleanup's two items.
- The section takes the session's heading and first paragraph:

  ```text
  ## Run this skill from a session that can start a subagent

  Step 3 (DOUBT) **spawns a fresh-context subagent**. So this skill runs from a
  session that can dispatch one: the **main session**, or a subagent that its
  harness still lets start another subagent.
  ```

- No document links to the old heading. A search of the repository, with the
  hidden `.grove/` included, found the heading only in `SKILL.md`, in the
  record and in `proposals.md`. The same search found the heading in
  `SKILL.md` itself, so it can find the phrase.
- The heading and the paragraph differ from the cleanup's texts, so a review
  reads them after the application writes them.
- No spec or decision record holds this change, so the session asked for no
  restatement.

**Question 8: an assertion gives the property as the contract.** On
6 December 2026 the owner chose "Property as contract (Recommended)". The
question put three options: the property as the contract, the claim as an
exception for an assertion, and no change.

- `SKILL.md`, step 2, takes the cleanup's item for an assertion. Step 3 takes
  the cleanup's two sentences after "Never pass the CLAIM.".
- The texts are the cleanup's, so they need no second review.
- No spec or decision record holds this change, so the session asked for no
  restatement.

**Question 9: a new reviewer follows a change of the contract alone.** On 6 December
2026 the owner chose "New reviewer follows (Recommended)". The question put
three options: a new reviewer after a change of the contract alone, the agent's own
classification without a reviewer, and no change.

- `SKILL.md` takes the cleanup's red flag: "Spawning a reviewer again when
  neither the artifact nor the contract changed."
- The limit of three cycles still applies, and a cycle after a change of the
  contract counts toward it.
- The text is the cleanup's, so it needs no second review.
- No spec or decision record holds this change, so the session asked for no
  restatement.

**Question 10: a clear instruction exempts what it settles.** On 6 December
2026 the owner chose "Exempt what it settles (Recommended)". The question put
three options: the exemption of what the instruction settles, the rule that
"When to use" always wins, and no change.

- `SKILL.md`, "When NOT to use", takes the cleanup's text for the second
  item.
- A choice that the instruction leaves open goes through "When to use". It
  gets a doubt step when a case of that list applies.
- The text is the cleanup's, so it needs no second review.
- No spec or decision record holds this change, so the session asked for no
  restatement.

**Question 11: the plain description of `doubt-driven-development`.** On
6 December 2026 the owner chose "Approve (Recommended)". The question put two
options: the proposed description, and no change.

- The skill takes the description in `proposals.md`, section "A plain
  description for doubt-driven-development".
- The text is the cleanup's, so it needs no second review.
- No spec or decision record holds this change, so the session asked for no
  restatement.

**Question 12: the contract owner approves each visible difference.** On
6 December 2026 the owner chose "The contract owner (Recommended)". The
question put three options: the contract owner, the requester or the
contract owner, and no change.

- `SKILL.md` of `simplify-project` takes the cleanup's two texts: "Every
  observable difference that the contract owner approved." and "The contract
  owner approved every contract difference."
- The texts are the cleanup's, so they need no second review.
- No spec or decision record holds this change, so the session asked for no
  restatement.

**Question 13: the plain description of `simplify-project`.** On 6 December
2026 the owner chose "Approve (Recommended)". The question put two options:
the proposed description with the review's repair, and no change.

- The skill takes the description in `proposals.md`, section "A plain
  description for simplify-project".
- The text is the cleanup's, as the step after its review repaired it, so it
  needs no second review.
- No spec or decision record holds this change, so the session asked for no
  restatement.

**Question 14: a new task checks `using-codebase-memory` against the
installed release.** On 6 December 2026 the owner chose "Check in a new task
(Recommended)". The question put two options: a check in a new task, and
the note on 0.8.1 as it stands.

- A new `impl` task checks each rule of `SKILL.md` and
  `references/reading-the-graph.md` against the installed release. It names
  that release in both notes. It changes the list of tools, each rule that
  changed and the values that the examples show.
- It finds a source of the parameter names that a shell can reach, and it
  names that source in "Invoking the CLI". If the release has none, the text
  says so and gives the agent a next step.
- Its last act cuts a `review-impl` of its changes.
- The regression screen does not test this skill, so the task need not land
  before `screen-run`.
- No spec or decision record holds this change, so the session asked for no
  restatement.

**Question 15: a loop never discards error output.** On 6 December 2026 the
owner chose "Never inside a loop (Recommended)". The question put three
options: never inside a loop, a known call may discard errors, and no change.

- `SKILL.md` of `using-codebase-memory`, "Invoking the CLI", takes the
  cleanup's text, which ends: "and never inside a loop. In a loop, call every
  tool through `cm`."
- The text is the cleanup's, so it needs no second review.
- No spec or decision record holds this change, so the session asked for no
  restatement.

**Question 16: the plain description of `using-codebase-memory`, with the
session's repair.** On 6 December 2026 the owner chose "Plain, with my repair
(Recommended)". The question put three options: the plain description with
the session's repair, the cleanup's description, and no change.

- The skill takes the description in `proposals.md`, section "A plain
  description for using-codebase-memory". Its sentence on effects reads:

  ```text
  Use it to assess the direct and indirect effects of a change, or to find dead code or symbols with many callers.
  ```

- The repaired sentence differs from the cleanup's, so a review reads it
  after the application writes it.
- No spec or decision record holds this change, so the session asked for no
  restatement.

**Evidence: the rehearsal of the summary passed.** This is the session's
measurement, not a decision. The reader stated the decision and the effect of
both options. The rehearsal took 6 tool calls, 7.1 minutes and about 89,000
tokens. Its notes led to small repairs in the asked summary, and no rehearsal
read them.

- "Is reviewed" read as "already reviewed". The summary now says "a review
  reads it".
- The summary now says why 17 proposals made 16 questions. It explains the
  driver, the contract, the regression screen and MCP in plain words.
- The summary now says that a repair after a review that would change a
  decision comes back to the owner.

**The shared understanding, and the close.** On 6 December 2026 the owner
chose "Agree, and close (Recommended)" for the summary. The asked summary is
in `summary.md`, a file in the session's scratchpad. The owner's agreement
approves the 16 decisions, the plan under the owner's rule, and the writes of
the close:

- The body of `engineering-changes-k93` gains its notes. They point to this
  running log for the approved texts, and they name the texts that differ
  from the cleanup's. Its last act cuts a `review-impl` of those texts.
- `leaf-add` places two `impl` tasks after it in this node:
  `current-coding-styles-k155`, under the owner's rule, and
  `codebase-memory-release-k156`, for question 14. Each cuts its own review.
- The brief of `engineering-review-k69` names both tasks. It requires
  `current-coding-styles` and its review before `screen-run`.
- The lessons record gains L136, L137 and L138.
- The two new tasks meet the scope test of Grove's decomposition rules. Each
  completes a change that the owner approved here, so each serves the root
  brief's corpus review. The obstacle for the first is that the styles name
  older versions than the owner's rule allows. The obstacle for the second is
  that the skill describes release 0.8.1. The handoff of each is its skill
  text, checked against official sources, with a review.
- The check of the tree against the root brief found no signal. The two
  tasks trace to the corpus review and to the owner's decisions. Neither adds
  a gate that the root brief does not require.
