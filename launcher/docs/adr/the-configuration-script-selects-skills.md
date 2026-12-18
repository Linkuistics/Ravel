# The configuration script selects skills

Under a Lua configuration, the configuration script selects the applied and
the available skills of each kind. Ravel evaluates the script first. It then
adds the nearest definition of each inherited project skill as available,
checks the selection and captures only its sources to build the delivery. The worker reads no skill, and it receives
only the original prompt. The
[skill discovery specification](../specs/skill-discovery.md#the-order-of-a-lua-launch)
owns the order, the fields and the checks.

A Rhai configuration keeps the order of Ravel 2.0.0. The Ravel CLI resolves the
configured sources and prepares the prompt before the worker launches. The
prepared prompt carries directory locations and mandatory file reads, and the
agent finds the skills. Rhai gets no new feature, as
[the configuration script uses Lua](the-configuration-script-uses-lua.md)
records.

## Project authority

The owner can trust a directory tree in personal settings. Repositories in
that tree can share a configuration and skills through their ancestors.
A configuration can choose a program to execute. Automatically loading
every checkout would give that power to anyone who could write a checkout.
Trust therefore defaults to an empty list. Adding a root grants that power
to every descendant, including future checkouts.

Silently skipping a project directory could select a different model
or omit guidance the caller expects. The owner chose to stop and notify
on discovery of an untrusted `.ravel`. The search therefore continues
above a trusted root. A launch reports the first untrusted directory
before it evaluates a script. An explicit script still inherits project
skills, so the same rule applies.

The nearest complete script replaces the personal choice. Merging scripts
would leave ambiguous which functions and route defaults govern a kind.
In contrast, skills have individual identities, so they inherit
[by bare name](every-skill-identifier-has-a-namespace.md). Merely adding a
skill to the tree activates no hook. The script still decides what to apply.

## Why the skill selection comes first under Lua

Issue 6 asks for skills that the configuration applies selectively. It also
asks for one skill form that Ravel makes work on each supported harness. The
delivery therefore depends on the skill selection. A session plugin, an
appended system text and a hook each need to know which skills a session
receives. Ravel can build them only after the script has chosen.

Capture after the evaluation has two more results. A broken source that no
kind names blocks no session, and a session without skills captures nothing.
The resolution deadline runs after the evaluation, so it never shortens the
evaluation.

The original prompt and the prepared prompt stay distinct. The worker receives
the original prompt only. Ravel builds the prepared prompt after the skill
selection, and the adapter of a harness route or `ravel.prompt` places it.

## The trade-off

Ravel now reads the identity and the metadata of each selected skill. Ravel
2.0.0 left both with the agent, and it rejected a catalogue of skill names. The
owner changed that boundary in the requirements of issue 6. The owner asked
for one form, namespaced identifiers and descriptions that inspection shows.

The worker sees no list of skills. A function therefore chooses skills by
reference, without knowing which skills exist, and the Ravel CLI refuses an
unknown reference afterwards. A harness run during the evaluation receives no
skills, because no skill selection exists yet.

## Considered options

- **Capture of every source before the evaluation, with a list of skills in
  the request.** The design rejected it. A function could choose skills from
  the list, but every launch would capture every source. A broken source that
  no kind selects would then refuse every session, against the owner's
  decision of 2026-11-27. Namespace patterns cover the selections that the
  configuration mock-ups needed. Reopen if a configuration must choose skills
  by facts that only such a list holds.
- **Text that Ravel appends after the evaluation, for Rhai.** Ravel 2.0.0
  rejected it, because Ravel would have to interpret the command that a Rhai
  script selected. That reason does not hold under Lua. There, Ravel's
  adapters build the command line of a harness route, as
  [Ravel builds the command line of a supported harness](ravel-builds-the-command-line-of-a-supported-harness.md)
  records.
- **Skill selection for Rhai.** The design rejected it. Rhai gets no new
  feature, and the later major removes Rhai.

The other options that Ravel 2.0.0 rejected still bind a Rhai configuration:

- **A helper that each script calls.** Automatic delivery would depend on
  every script remembering the helper.
- **Schema 3 kept while delivery is disabled.** A settings edit would change
  script semantics in silence. Reopen if a published schema-3 script must keep
  working.
- **Mandatory skill names instead of file references.** They would restore
  name rules that directory delivery leaves with the agent. Under Lua, applied
  skill identifiers take the place of mandatory files.
- **Inline paths without a descriptor.** A reader must recover the same source
  view after it loses the prompt. Under Lua, the delivery record and
  `RAVEL_SKILL_DELIVERY` serve that recovery.
- **A separate settings file for skills.** It adds a second settings document
  and a second check boundary to every launch. Both versions of the `skills`
  object stay in `settings.json`. Ravel 1.1 refuses the `skills` key, so use of
  both majors isolates `HOME`. Reopen if delivery in one `HOME` with both
  majors becomes a requirement.
