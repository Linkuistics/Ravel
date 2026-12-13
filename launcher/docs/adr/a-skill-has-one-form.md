# A skill has one form

Under a Lua configuration, a skill is a Markdown file `NAME.md`, or a
directory `NAME` that holds `SKILL.md` and the resources of the skill. Optional
YAML front matter carries a `description` and `hooks`. Ravel reads only those
keys and `name`, which must equal NAME. Any other key has no effect on any
harness.

A hook maps one of seven portable events to `inject` or `run`. Ravel
maps each event to each supported harness, and each native hook runs
`ravel skills hook`. A `run` program receives the same JSON fields on every
harness. A handler that the harness of the route cannot carry refuses the
session.

A `run` handler of `question` or `reply` can block. The harness then shows no
question dialog, or the turn stays open for a correction. Ravel lets one block
of `reply` act in each turn, and a failing handler blocks nothing. The
[skill discovery specification](../specs/skill-discovery.md#the-skill-form)
owns the form.

The owner stated the requirement on 2026-11-26:

<!-- tc: off because the owner's words are quoted verbatim -->
> I really want to have a single skill authoring and metadata form that Ravel
> is responsible for making work as identically as possible across all
> supported harnesses.
<!-- tc: on -->

The author of a skill therefore writes no manifest and no hook file for any
harness. The form is the shape of the Agent Skills standard, which every one of
the 64 installed skills already uses. Those skills fit the form with no edit,
Grove's skills and DesignSkills included.

## The trade-off

A key that only one harness understands has no effect, so a skill behaves the
same way on every harness. Installed skills use `paths` and
`disable-model-invocation`, and each of them loses the effect that Claude Code
gave it. The skill selection of each kind takes the place of
`disable-model-invocation`. A misspelt key is not refused, but static
inspection shows it and the description that results.

A hook of the form uses one of seven events. It adds context or observes, and
on two events it can block. A skill cannot use an event that only one harness
has, and it can block only the question tool and the end of a turn. A need for
another event waits for a Ravel release that adds it, as `question` did. Ravel
stands in the path of every hook call. In return, one handler serves every
harness, where the writing rules carried a code path for each harness.

A handler that a harness cannot carry refuses each session that applies its
skill there. The owner chose that on 2026-11-28, so no hook goes missing in
silence. A skill with hooks therefore cannot be applied on a command route.
The remedy is a route whose harness
carries the handler, as
[a supported harness receives skills through its own channels](a-supported-harness-receives-skills-through-its-own-channels.md#full-skill-support-needs-a-capable-harness-route)
records. An offer of the skill as available is no remedy, because it changes
the meaning of the skill.

## The question event and the block

The writing sitting of the corpus review decided two checks on 2026-12-04, for
Linkuistics/Ravel#8. One refuses a question to the human that reasons with
task handles or option codes, before the human sees it. The other holds the end
of a turn with such codes once, so the model sends a plain correction. Neither
fits a hook that only adds context or observes.

The owner chose on 2026-12-05 between two shapes of the tool event. The event
`question` names one situation, as `after-write` names a write. Each handler
receives the questions in one shape on every harness. The owner also chose
that Ravel, not each skill, lets one block of `reply` act in each turn.

Every supported harness must let the handler deny a question before
the dialog appears and hold the end of a turn for a correction. The
model must receive the reason in both cases. The trials of
[Claude Code](../skill-discovery-design-evidence.md#block-trial-record)
and [Codex](../skill-discovery-design-evidence.md#codex-block-trial-record)
show how to check both effects. A notification after the dialog opens
or the turn ends comes too late.

The [OpenCode probe](../research/harness-channels-a.md#where-a-plugin-runs)
used the [callback before the runner finishes](https://github.com/anomalyco/opencode/blob/d98c6c183c72d0f9aa66108721b2a27c04936df2/packages/core/src/session/runner/llm.ts#L199-L214).
One human prompt can cause several such callbacks, even before a child
replies. The [turn rule](../specs/skill-discovery.md#one-correction-per-turn)
keeps the allowance with the input that opened the turn. A child that
finishes or a human who steers the work can add to the reply.
Neither gives the model another correction. Waiting for child work can
delay a check, but an early check could miss the final text.

The block has costs. Each later tool situation needs an event of its own. A
blocked reply is already on screen, so the correction is a second text. No
skill can ask for a second correction in one turn.

The adapter must supply the texts of the turn in order and recognise an
earlier block even when a correction calls a tool. If the adapter reads
a transcript for this information, a change to its format can require
a Ravel release.

## Considered options

- **Refuse a skill with a key outside the form.** The owner rejected it on
  2026-11-27. It would catch a misspelt key. But 46 installed skills carry
  `harnesses`, and Grove's skills cannot change in this grove, so they would
  need an exception.
- **Copy a key outside the form into the native skill files.** The owner
  rejected it on 2026-11-27. Claude Code would keep `paths`, and the same skill
  would then behave differently on each harness.
- **Native hook declarations for each harness.** The owner rejected them on
  2026-11-27. Each author would write and test each harness, which is the work
  that one form removes.
- **A launch that shows a hook that cannot run.** The owner rejected it on
  2026-11-28. Inspection and the notice would name the gap, and the skill
  would work on every harness without that hook. But a session could then lose
  a hook that its owner relies on, such as a check after each write.
- **One event before any tool, with a filter of tool kinds.** The owner
  rejected it on 2026-12-05. Ravel would define each tool kind, its tool on
  each harness and one shape of its input, and only the question kind had a
  use.
- **A limit of blocks in each skill.** The owner rejected it on 2026-12-05.
  A skill without a guard would keep a turn open without end on Codex, which
  sets no limit of its own.
- **A block when a handler fails.** The design rejected it. A broken skill
  would hold every question or every turn. Codex also lets a call through when
  its hook fails.
- **A metadata key that marks a handler that can block.** The design rejected
  it. Support requires both blocks, and inspection marks such handlers
  anyway. Reopen it if the support requirement changes.
- **A `name` key as the identifier.** The configuration mock-ups rejected it,
  and the owner accepted that on 2026-11-26. The path gives the identifier, so
  a file cannot claim a name that collides with another skill.

Reopen the hook contract when a skill needs a behaviour that no portable event
can carry. Adding an event to the form commits every supported harness to
that event. The event `question` followed this path.
