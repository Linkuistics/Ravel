# Skill discovery views

Run `task docs:skills`, then open <http://127.0.0.1:8778/#discussion>.
If that port is in use, run `task docs:skills PORT=8884` and open
<http://127.0.0.1:8884/#discussion>. Read each graph from its dark node,
labelled `Start here`. Read each sequence from its first message. The sources
remain editable beside the viewer.

The owner agreed the design on 13 December 2026. Prefer subscription
access. Test OpenCode first and keep direct Claude Code and Codex support.
These views show the contract. The account trials remain open.

- [Delivery diagram for OpenCode](index.html#diagram-harness-channels) — Check [read access](../../specs/skill-discovery.md#read-access-and-delegation) and context in each agent after compaction.
- [Sequence for one blocked OpenCode reply](index.html#diagram-blocked-stop) — Keep [one correction](../../specs/skill-discovery.md#one-correction-per-turn) through child work and steering.
- [Sequence for checking a question](index.html#diagram-question-check) — Showed OpenCode withholding a rejected question and checking the revision before showing it.

The [skill discovery specification](../../specs/skill-discovery.md) is the
authority for these views. The topics "The skill form", "Identifiers and
sources" and "Selection under Lua" show the contract of a Lua configuration
that the owner agreed on 2026-11-27. The owner agreed the topics "Delivery
under Lua" and "Inspection" on 2026-11-28, and "Hooks that block" on
2026-12-05. No release implements the Lua
contract yet. The later topics show the directory delivery
of Ravel 2.0.0, which a Rhai configuration keeps unchanged. The
[design evidence](../../skill-discovery-design-evidence.md) separates the
source observations of Ravel 2.0.0 from its acceptance cases.

The views of the hook discussion, and the two hook views that it changed:

- [Hooks that block → Choose the shape of the tool event](index.html#diagram-tool-event-shapes) — Added the two shapes of a tool event. The owner chose the event `question`.
- [Hooks that block → Declare a handler that can block](index.html#diagram-blocking-events) — Added which events can block and what a block does. A failure blocks nothing.
- [Hooks that block → Check a question before the human sees it](index.html#diagram-question-check) — Added the check before any dialog, and the rewrite after a block.
- [Hooks that block → Keep a turn open once](index.html#diagram-blocked-stop) — Added a turn end blocked once, the correction and the last stop.
- [The skill form → Declare a hook in the metadata](index.html#diagram-hooks) — Changed to seven events, with an object with `block` on `question` or `reply`.
- [Delivery under Lua → Run a skill hook through Ravel](index.html#diagram-hook-run) — Changed: the reply hook reads the texts of the turn. A second block writes nothing.

The views of the agreed delivery design:

- [Delivery under Lua → Build the delivery of a skill selection](index.html#diagram-delivery-parts) — Added the delivery record. Each route form places its parts differently. Only an applied skill reaches the agent whole.
- [Delivery under Lua → Run a skill hook through Ravel](index.html#diagram-hook-run) — Added how a native event reaches the handlers of the applied skills.
- [Inspection → Inspect a configuration before a launch](index.html#diagram-inspection) — Check [account warnings](../../specs/configuration-evaluation.md#account-warnings-on-lua-harness-routes) before a preview that can run tools.

The six views below came with the agreed first slice:

- [The skill form → Read one root entry as a skill](index.html#diagram-skill-form) — Added how Ravel tells a file skill, a directory skill and no skill apart. It also shows where the description comes from.
- [The skill form → Declare a hook in the metadata](index.html#diagram-hooks) — Added the portable events and the handlers `inject` and `run`.
- [Identifiers and sources → Give every skill a namespace](index.html#diagram-namespaces) — Added the three places that give a namespace, and the conflict that no place wins.
- [Identifiers and sources → Protect the configuration directory](index.html#diagram-protection) — Added what Ravel captures from `~/.config/ravel`, and the links that it never follows.
- [Selection under Lua → Resolve the selection of a kind](index.html#diagram-selection) — Added how a route's fields replace the defaults, and the checks before a launch.
- [Selection under Lua → Launch a Lua session with skills](index.html#diagram-lua-launch) — Added the order of a Lua launch, with capture after the evaluation.

The viewer loads Mermaid 12.0.0, so these views need network access. See [the export recipe](../harness-exports.md) for the checked SVG copies. A rendered view proves diagram
delivery. It does not prove executable behaviour.
