# Proposals for Grove's core skills

This file lists the changes to Grove's core skills that need the owner's
decision. The cleanup of each skill makes the edits that keep the meaning. A
change of what an agent must do, must not do or may do is substantive. The
cleanup lists such a change here, and it does not apply it. The owner decides
every proposal of this folder in one sitting, `looper-decisions-k100`. A later
step, `looper-changes-k101`, applies the approved proposals and nothing else.

Each proposal gives four things:

- **Original text:** the text as it stands, with its file.
- **Proposed text:** the replacement, or the new text.
- **Reason:** why the change helps.
- **Axis:** the aim of the review that the change serves. The review has
  three aims. The text is clear for a person. The skill is effective for the
  model. The skill is good for its purpose.

Some proposals also state a **cost** or the **alternatives**. A path without a
folder is relative to `plugins/looper/skills/`. Each original text quotes the
text after the cleanup of the leaf that wrote the proposal. The record of
each skill, in `docs/semantics/`, states the rules of the snapshot text at
commit `d6f362ff`.

Five cleanup leaves write to this file, in this order: `spine-loop-k95`,
`spine-growth-k96`, `spine-formats-k97`, `spine-documents-k98` and
`looper-kinds-k99`. Each leaf adds its own sections.

## The loop part of `grove`

The cleanup of `spine-loop-k95` wrote the proposals in this section.

### A plain and correct description for the common skill

**Original text.** The description in the front matter of `grove/SKILL.md`.
The cleanup did not change it.

```text
Grove's shared methodology spine. It holds the seven constraints, the bootstrap, the execution, decomposition, retirement and commit procedures, the review and integration family files and the six format documents. Use it when a `grove-<kind>` skill directs you here. Use it also in any session inside a grove working tree. Use it to start, resume or continue a task tree under .grove/.
```

**Proposed text.**

```text
The common skill of every Grove session: the skill of each kind loads it first. It holds the seven constraints, how a session starts, and the procedures to do, split, retire and commit a task. It also holds the procedures of the review and integration kinds and the seven format documents. Use it when a `grove-<kind>` skill directs you here, or in any session inside a Grove working tree. Use it also for a task tree under `.grove/` that is new, resumed or continued.
```

**Reason.** The skill now calls itself the common skill, the owner's word, and
the kind skills already use it. "Spine" is a metaphor that a person must
decode. The description also counts six format documents, but the skill holds
seven. They give the formats of a decision record, a brief, a glossary, a
document contract, a figure, a spec and a task. A description that miscounts its own
files misleads the reader who chooses whether to load it.

**Axis.** Clear for a person, and effective for the model, because a harness
shows the description when it offers the skill.

**Cost.** The rule move of `looper-changes-k101` takes some format documents
out of the skill. The application then adjusts the list and the count again.

### Say how a session ends on a stale launch

**Original text.** `grove/references/bootstrap.md`, the first section.

> **A handle that resolves to nothing, or to a terminal (`DONE` /
> `ABANDONED`) leaf, is a stale or hand-edited launch — not work to redo.** A
> terminal leaf is one that a session already retired as done or abandoned.
> Say which of the two cases you got, and stop.

**Proposed text.** The last sentence becomes:

> Say which of the two cases you got, in a visible reply to the human. Then
> end the session with the launch prompt's force-stop command, and change
> nothing in the tree.

**Reason.** "Stop" does not say how the session ends. The same file tells a
session that meets a malformed tree to stop without either ending command.
A person cannot tell whether the stale launch follows that rule too. The
launch prompt gives the force-stop command for a stop without completion. It
leaves the leaf as it is, and a rerun of Grove can resume.

**Axis.** Clear for a person, and good for the purpose. A session that stops
without a result leaves an interactive harness waiting at its prompt.

**Alternatives.** The stale launch can follow the malformed tree, and run no
ending command. That keeps the two stops alike, but the loop then waits for a
person.

### Name the condition for the machine environment without a person's name

**Original text.** `grove/references/execute.md`, the section "Reusable
development tasks".

> On Antony's Mac, use the `machine-environment` skill for tool selection and
> machine configuration ownership before setup or development commands. Its
> personal paths apply when the documented local setup is present.

**Proposed text.**

> When the owner's `machine-environment` skill is installed, use it before
> setup or development commands. It chooses the tools and says who owns the
> machine's configuration. Its personal paths apply when the documented local
> setup is present.

**Reason.** The skill ships to every user of Grove. A person who reads "On
Antony's Mac" cannot tell whether the rule applies to them. The condition that
a session can test is whether the skill is installed. The new text states that
condition.

**Axis.** Clear for a person, and good for the purpose.

**Cost.** The rule then applies on any machine where the skill is installed,
not only on one Mac. Today that skill is in the owner's own skills alone, so
the effect is the same.

### Make the second constraint agree with the bootstrap

**Original text.** `grove/SKILL.md`, the second of the seven constraints.

> 2. **Read, don't run.** A session bootstraps by *reading markdown*.

**Proposed text.**

> 2. **Read, don't run.** A session bootstraps by *reading markdown*. The
>    read-only `grove-llm` commands that find those files, `resolve` and
>    `brief-chain`, count as reading.

**Reason.** The bootstrap runs `grove-llm resolve` and `grove-llm
brief-chain` before it reads the brief chain. A person who reads "Read, don't
run" sees a contradiction. The proposed text keeps the constraint's name and
its point: the session runs nothing that changes the tree before it knows its
task.

**Axis.** Clear for a person.

**Alternatives.** The bootstrap can say that its two commands only read the
tree, and the constraint stays as it is.

## The growth part of `grove`

The cleanup of `spine-growth-k96` wrote the proposals in this section.

### Give the stop for invalid provider evidence its actor and its state

**Original text.** `grove/references/retire.md`, the section "Naming your
provider evidence on what you finish".

<!-- tc: depart synonym-rotation because the quotation keeps the skill's words, and "correct" in this file is an adjective -->
> - **Invalid evidence stops for repair before committing retirement.** Never
>   retain an earlier attempt, invent a provider, or fall back to legacy data.

**Proposed text.**

> - **Invalid evidence stops for repair before committing retirement.** Never
>   retain an earlier attempt, invent a provider, or fall back to legacy data.
>   Check the receipt before you run `leaf-retire`, so that the leaf is still
>   live when the check fails. Then state the defect in a visible reply to the
>   human, and leave the work uncommitted. Run the force-stop command of the
>   launch prompt as your last action. The owner then takes one of two
>   remedies, and reruns Grove. A rerun picks the same live leaf, and its
>   session finds the work done.
>   - The owner repairs the policy that produced the receipt. The rerun
>     session has a valid receipt, and it records that receipt.
>   - The owner routes the kind through a policy that records no evidence.
>     The rerun session has no receipt, so it removes any Creator line. After
>     that session retires the leaf, the owner declares the provider on the
>     review.

**Reason.** The current text names no repair actor and no state for the
retirement. The procedure renames the leaf before it names the evidence. A
session that stops at that point leaves a `DONE` rename in the uncommitted
working copy. The driver then skips the leaf, and the next session's commit
would also hold this task's work.

The session cannot repair the receipt
itself, because evidence comes only from its own environment. The caller's
opt-in provenance wrapper puts the receipt there, from the owner's policy. The
review of the loop part raised the gap, and
`looper/docs/grove-provider-evidence.md` does not close it.

A declaration alone is not a remedy. The rerun session still has the invalid
receipt, so it stops again. A declaration on the pending review does not
survive either, because the finishing session replaces or removes each Creator
line. So each remedy states its order.

This stop concerns the receipt in the session's own environment. A missing or
invalid Creator line on a review is a different case. There the review policy
refuses until the line is repaired or the provider is declared. The proposal
does not change that case.

**Axis.** Clear for a person, effective for the model and good for the
skill's purpose.

**Cost.** The check moves ahead of the rename, which changes the order of the
steps. The session of the rerun reads the finished work again before it
retires.

**Alternatives.** The order can stay, with a rule that the session undoes the
rename. No command undoes a retirement. The common skill forbids a repair by
hand only after a tree command refuses a malformed tree, in
`references/bootstrap.md`. It allows a reorder by hand, in
`references/retire.md`.

So the choice is between a new command and a written rule for a rename by
hand. A new command would check the name that it writes. A rename by hand can
leave a malformed name, and then each tree command refuses.

## The format part of `grove`

The cleanup of `spine-formats-k97` adds no proposal. It settled each
observation of the two earlier reviews as a reading of the snapshot text. In
each case the file's own words, a related file or the upstream source support
one reading. The record of `grove`, in "Readings that the cleanup settled" of
"The formats", lists each reading, so the review can challenge it. A reading
that the review rejects becomes a proposal for the sitting.

The review `spine-formats-k170` supported each reading. Its integration,
`spine-formats-k171`, also adds no proposal. Each repair restores the
snapshot's meaning or makes a summary agree with its operative rule. One
repair restores "prefer it everywhere" in `CONTEXT-FORMAT.md`. The conversion
had made that preference an unconditional rule without a proposal.

## The document part of `grove`

The cleanup of `spine-documents-k98` wrote the proposal in this section. It
settled the other observations of the three earlier reviews as readings of the
snapshot text. The record of `grove` lists each reading in "Readings that the
cleanup settled" of "The documents", so the review can challenge it.

The review `spine-documents-k172` qualified two readings, on the local read in
VS Code and on the time of a reader checkpoint. Its integration,
`spine-documents-k173`, adds no proposal. Each repair restores the snapshot's
meaning or makes a new explanation agree with its source. One repair restores
the snapshot's instruction for a local read in VS Code, with the condition
that the facts support. The proposal below stays unapplied, for the sitting.

### Give a first document set a default format

**Original text.** `grove/DOCUMENT-CONTRACT-FORMAT.md`, the table under
"Absent parts".

```text
| format and media | the set's existing format, figures in the page's own bytes only, and the raw file as the viewing environment |
```

**Proposed text.** The row becomes:

```text
| format and media | the set's existing format, or for a set with no document yet, the format of the repository's other documentation, else Markdown. Figures are in the page's own bytes only, and the raw file is the viewing environment |
```

**Reason.** The default names "the set's existing format". The first document
of a new set has no existing format, so the default gives the stage nothing to
apply. The same file says that an absent part blocks no stage, and the format
rule asks the session to choose the format with the human. A person cannot tell
whether the stage continues, asks the human or stops.

The review of the format part raised the gap. The design `looper/docs/specs/documentation-guidance.md`
states the same default, and it does not cover a first document either.

**Axis.** Clear for a person, effective for the model and good for the
skill's purpose.

**Cost.** The default adds a choice that no human made. A document that later
needs another format changes format after its first draft.

**Alternatives.**

- **Ask the human.** The stage stops and asks for the format, as the format
  rule asks. The rule that an absent part blocks no stage then gets an
  exception.
- **Keep the text.** The gap stays, and each session decides it alone.

**Recommendation.** The proposed text. A repository usually has one
documentation format, and Markdown reads correctly as a raw file, which is the
default viewing environment.

## The kind skills and `configure-grove`

The cleanup of `looper-kinds-k99` wrote the proposals in this section. They
cover `grove-planning`, `grove-review-planning`,
`grove-integrate-review-planning`, `grove-finish` and `configure-grove`.

### Plain descriptions for the four kind skills

**Original text.** The descriptions in the front matter of the four kind
skills. The cleanup did not change them.

```text
grove-planning: The `planning` session kind. Given the design, it grows the tree, and it finds the smallest independently useful working increments before it cuts any leaf. Use when a grove mandate names this skill, or when running a `planning` session in a grove working tree.

grove-review-planning: The `review-planning` session kind — a fresh-context, inspection-only adversarial read of one planned subtree, producing findings and no fixes. Use when a grove mandate names this skill, or when running a `review-planning` session in a grove working tree.

grove-integrate-review-planning: The `integrate-review-planning` session kind — triage one `review-planning` leaf's findings and apply the real ones. Use when a grove mandate names this skill, or when running an `integrate-review-planning` session in a grove working tree.

grove-finish: The `finish` session kind, the driver-owned sentinel that tears down the whole grove. It proposes the complete finish cycle, waits for explicit human confirmation, promotes, tears down and ends on the row that matches. Use when a grove mandate names this skill, or when running a `finish` session in a grove working tree.
```

**Proposed text.**

```text
grove-planning: The skill for a Grove `planning` session. The session turns a settled design into the task tree that delivers it. It finds the smallest stages that each leave the product working before it cuts any task. Use when the launch prompt names this skill, or when running a `planning` session in a Grove working tree.

grove-review-planning: The skill for a Grove `review-planning` session. The session reads one planned part of the task tree without the conversation that produced it, and tries to break it. It inspects without changing anything, and it reports findings without fixes. Use when the launch prompt names this skill, or when running a `review-planning` session in a Grove working tree.

grove-integrate-review-planning: The skill for a Grove `integrate-review-planning` session. The session checks each finding of one `review-planning` session, and it applies the findings that are real. Use when the launch prompt names this skill, or when running an `integrate-review-planning` session in a Grove working tree.

grove-finish: The skill for a Grove `finish` session, which ends a grove. The session proposes to keep what should outlive the grove and to delete the task tree. It waits for the human's explicit confirmation, does both, and ends in the way that matches what it did. Use when the launch prompt names this skill, or when running a `finish` session in a Grove working tree.
```

**Reason.** A harness shows the description when it chooses a skill, and a
person reads it in a list of skills. The originals use "session kind",
"sentinel", "fresh-context, inspection-only adversarial read", "triage" and
"a grove mandate". A person who has not seen Grove cannot decode them.

The sittings of the engineering, requirements and research folders approved the
same form for the kind skills of their folders. The writing folder kept the
older form for its four editorial kinds. The design folder's review comes
after this node.

**Axis.** Clear for a person, and effective for the model.

**Cost.** A harness matches a description against the task. The new wording
changes the words that it matches. The launch prompt names the skill
directly, so a Grove launch does not depend on the match.

**Alternatives.**

- **Keep the descriptions.** The four kind skills of this folder then read
  differently from those of the other folders.

**Recommendation.** The proposed text.

### Correct the statement that a Rhai selection launches no process

**Original text.** `configure-grove/SKILL.md`, "Verify and report".

```text
Selection runs trusted code. A Rhai selection can read files but writes none and
launches no process.
```

**Proposed text.**

```text
Selection runs trusted code. A Rhai selection can read files, and it writes
none. It launches a harness only through `ravel::run_harness`, within the
budget `budgets.harnessRuns` of the settings. The budget is 0 by default.
```

**Reason.** Ravel 2.0.0, the release that the skill describes, gives a
configuration script `ravel::run_harness`. The changelog of v2.0.0 and
`launcher/docs/specs/rhai-configuration.md` say so, and the budget defaults
to 0. So the original is true only while the owner sets no budget. An agent
that trusts it can miss a harness run when it verifies a policy, and a
fixture run can then launch a real model. `model-selection.md` already
describes a policy that hands the prompt to a deciding agent, which is such a
run.

**Axis.** Good for the skill's purpose, and effective for the model.

**Cost.** None beyond the edit.

**Alternatives.**

- **Fold it into the next proposal.** The correction then waits for the
  release that ships Lua, although it is true of the installed release now.

**Recommendation.** The proposed text, now.

### Bring `configure-grove` up to date with the launcher's next release

**Original text.** The whole skill describes Ravel 2.0.0 with a Rhai
configuration alone. These passages state facts that the launcher's source in
this repository no longer holds:

- `SKILL.md`: "Ravel reads the owner’s Rhai configuration", and the table row
  for `~/.config/ravel/config.rhai`.
- `SKILL.md`: "Ravel has no verb that inspects routing, and none that installs
  anything."
- `references/policy.md`: "Ravel has no `init` or `inspect`", and "There is no
  selection-only command".
- `references/policy.md`: "No `inspect:` reproduction is available".
- The paths `assets/ravel-policy/...` and the Taskfile target
  `task ravel:review`, which name Grove's repository root. In this repository
  they are under `looper/`.

**Proposed text.** No text yet. The release that ships Lua rewrites these
passages from the agreed specs:

- The Lua configuration, `~/.config/ravel/config.lua`, as the primary
  language, with Rhai still read. `launcher/docs/specs/lua-configuration.md`
  states it, and the refusal `config_conflict` when both entries exist.
- The inspection commands `ravel inspect-config` and `ravel preview-session`,
  which `launcher/docs/specs/skill-discovery.md` states. They replace the
  fixture runs where a preview can show the route.
- The paths of Grove's assets and Taskfile target, as `pack-shipping-k12`
  decides them.

**Reason.** The launcher's source embeds Lua 5.5 through `mlua`, and it has
both inspection commands. They are not released yet, and the installed Ravel
is 2.0.0. The skill must describe the installed contract, so an edit now
would teach commands that the installed Ravel refuses. An edit after the
release is needed. Otherwise the skill tells the agent that no inspection
command exists, and that only Rhai configures a launch.

**Axis.** Good for the skill's purpose.

**Cost.** Until the release, the skill and the launcher's source disagree. A
reader of the repository can take the skill as stale.

**Alternatives.**

- **Rewrite now for the next release.** The skill then teaches commands that
  the installed Ravel does not have.
- **Describe both releases.** The skill then states each fact for each
  release. That doubles the text that the agent reads, and it adds a
  migration story that the clarity rules mark.

**Recommendation.** Give the rewrite to the release work. The sitting can ask
the owner whether `pack-shipping-k12` or the leaf `release` owns it.
