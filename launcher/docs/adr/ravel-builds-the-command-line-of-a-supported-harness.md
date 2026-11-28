# Ravel builds the command line of a supported harness

A Lua route to a supported harness names a harness entry, a provider, a model
and an effort. Ravel's adapter for that harness builds the command line. The
supported harnesses are Claude Code, Codex and Gemini CLI. The adapter writes
the model, the effort, the directories and the prompt in each harness's own
form. Other harness options pass unchanged in the route's `args`.

Any other program takes a command route, with its own program and arguments. The
[Lua configuration specification](../specs/lua-configuration.md#harness-adapters)
states the forms.

The owner chose the adapters on 2026-11-27, with options as verbatim
arguments. Ravel 2.0.0 built no argument that is specific to a harness: a Rhai
script writes every argument itself. Under Lua, that rule no longer holds for a
harness route. It still holds for a Rhai selection and for a command route.

The trade-off is abstraction over harnesses against a release of Ravel for each
renamed option. Ravel's purpose is an abstraction over harnesses that a
subscription bills. A harness entry whose program is a wrapper can also reach
an API-billed model service, with the same adapter. A route that names a model
and an effort reads the same on each harness. Its labels in the notice are the
values that the harness receives, so the two cannot drift apart.

The skill adapters of issue 6 add their own options, such as `--plugin-dir` and `-c developer_instructions`, and
the Gemini CLI adapter adds a session home. With one adapter per harness, one
place knows the command line of that harness. The
[skill discovery specification](../specs/skill-discovery.md#native-delivery-on-a-supported-harness)
states those options.

The price is that Ravel now knows four options of each supported harness. A
harness release that renames the model, effort, directory or prompt option
needs a Ravel release. The opt-in smoke tasks find such a change. Gemini CLI
has no effort option, so a route with an effort refuses there. A new harness
option needs no release, because a route passes it in `args`, and the adapter
checks nothing in it.

The design rejected three alternatives:

- The script writes the whole command line, as in Rhai 2.0. The model and the
  effort then appear twice. A skill adapter would also have to insert its
  flags into an argument vector that the script wrote as strings.
- Named option tables for each harness, such as `codex = { approvals = "never" }`.
  Ravel would check each name and map it to a flag. Each new harness option
  would then need a Ravel release.
- The adapter chosen from the name of the program. A wrapper script or a
  renamed binary would then get the wrong adapter in silence. A harness entry
  names its adapter instead.

Reconsider when a supported harness renames these options faster than Ravel
releases. Reconsider also when the harnesses agree on one command-line form.
