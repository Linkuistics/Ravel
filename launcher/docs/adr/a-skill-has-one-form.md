# A skill has one form

Under a Lua configuration, a skill is a Markdown file `NAME.md`, or a
directory `NAME` that holds `SKILL.md` and the resources of the skill. Optional
YAML front matter carries a `description` and `hooks`. Ravel reads only those
keys and `name`, which must equal NAME. Any other key has no effect on any
harness.

A hook maps one of six portable events to `inject` or `run`. Ravel
maps each event to each supported harness, and each native hook runs
`ravel skills hook`. A `run` program receives the same JSON fields on every
harness, and no hook of the form blocks. A handler that the harness of the
route cannot carry refuses the session. The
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

A hook of the form uses one of six events, and it only adds context or
observes. A skill cannot use an event that only one harness has, and it cannot
block a tool or a reply. A need for such an event waits for a Ravel release
that adds it. Ravel stands in the path of every hook call. In return, one
handler serves every harness, where the writing rules carry a code path for
each harness today.

A handler that a harness cannot carry refuses each session that applies its
skill there. The owner chose that on 2026-11-28, so no hook goes missing in
silence. A skill with a `delegate-reply` handler therefore cannot be applied on
Gemini CLI, which has no delegate event. Nor can any skill with hooks be
applied on a harness without an adapter. The remedy is a route whose harness
carries the handler, as
[a supported harness receives skills through its own channels](a-supported-harness-receives-skills-through-its-own-channels.md#full-skill-support-needs-a-capable-harness-route)
records. An offer of the skill as available is no remedy, because it changes
the meaning of the skill.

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
- **A `name` key as the identifier.** The configuration mock-ups rejected it,
  and the owner accepted that on 2026-11-26. The path gives the identifier, so
  a file cannot claim a name that collides with another skill.

Reopen the hook contract when a skill needs a behaviour that no portable event
can carry. Add the event to the form, and give each harness that lacks it a
documented gap.
