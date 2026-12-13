# Ravel builds the command line of a supported harness

A Lua route to a supported harness names a harness entry, a provider, a model
and optional effort. Ravel's adapter for that harness builds the command line.
It writes the model, the effort, the directories and the prompt in the
harness's own form. Other options pass unchanged in the route's `args`.

Any other program takes a command route, with its own program and arguments. The
[Lua configuration specification](../specs/lua-configuration.md#harness-adapters)
states the forms.

OpenCode serves multiple model families through one adapter. The
[subscription trials](../skill-discovery-design-evidence.md#subscription-results-through-17-december-2026)
demonstrate the same skill checks on ChatGPT, Claude Agent and Kimi
Code. Keep direct Claude Code and Codex routes available independently.
Prefer the owner's subscription where available.

Each adapter owes interactive sessions, headless decisions,
inspection and [full skill support](a-supported-harness-receives-skills-through-its-own-channels.md#full-skill-support-needs-a-capable-harness-route).
A [service change](../research/harness-channels-a.md#changing-the-model-family)
uses the [OpenCode model selector](https://opencode.ai/docs/models).
The service still needs its own trial. Choosing an adapter by billing
account would duplicate the tool and hook logic.

Ravel omits separate Antigravity CLI and Kimi Code CLI adapters.
They would preserve their native user interfaces but need additional
protocols and tests. The
[comparative evidence](../research/harness-channels-a.md#what-would-count-as-parity)
leaves context delivery and completion timing open. Revisit those
adapters for needs that OpenCode cannot meet.

[Pi can request a correction just before a turn ends](../skill-discovery-design-evidence.md#which-program-controls-the-skills).
OpenCode has an experimental callback for that purpose and a built-in
Claude connection. Pi needs a separate Claude extension. Compare that
combination on the same tests if the OpenCode callback or a subscription
connection fails. The current choice accepts the cost of retesting
reply timing on each OpenCode upgrade. A different program needs
its own adapter design.

Remove the deprecated [Gemini CLI](https://formulae.brew.sh/formula/gemini-cli)
adapter. Its options and extensions cannot transfer to a new program.
An [explicit migration](../specs/configuration-evaluation.md#replace-a-gemini-cli-entry)
preserves the owner's choice of service and avoids silently changing
billing. A direct command remains the owner's responsibility.

The owner chose the adapters on 2026-11-27, with options as verbatim
arguments. Ravel 2.0.0 built no argument that is specific to a harness: a Rhai
script writes every argument itself. Under Lua, that rule no longer holds for a
harness route. It still holds for a Rhai selection and for a command route.

The trade-off is abstraction over harnesses against a release of Ravel for each
renamed option. The owner can use a subscription through its own harness.
A harness entry whose program is a wrapper can also reach
an API-billed model service, with the same adapter.

Keep the owner's auxiliary model choices. Replacing them can send
data to a different service. [Warn about possible account overrides](../specs/configuration-evaluation.md#account-warnings-on-lua-harness-routes)
because an inherited key can change the bill. A wrapper can require
that key, so Ravel preserves it.

The fields for model and effort stay the same. OpenCode needs the connection in the
model ID, for example `claude-agent/opus`. The notice reports requested
values. Only a trial can establish the actual model, effort and service.

The skill adapters of issue 6 add their own options, such as `--plugin-dir`
and `-c developer_instructions`. With one adapter per harness, one
place knows the command line of that harness. The
[skill discovery specification](../specs/skill-discovery.md#native-delivery-on-a-supported-harness)
states those options.

The price is that Ravel must track the options of each supported harness. A
harness release that renames the model, effort, directory or prompt option
needs a Ravel release. The opt-in smoke tasks find such a change. A new harness
option needs no release, because a route passes it in `args`, and the owner
avoids conflicting options.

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
