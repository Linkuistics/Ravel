# A configuration script asks a model through a harness run

A configuration script asks a model a question with a harness run:
`ravel.run_harness` in Lua, or `ravel::run_harness` in Rhai. The owner names
the harness in settings. The harness authenticates with the owner's
subscription or API account. Ravel holds no model credential and never
calls a model service itself. The
[configuration evaluation specification](../specs/configuration-evaluation.md#llm-calls-through-a-harness)
states the rules.

An explicit `run_harness` sends the requested arguments and returns raw
streams. A [Lua decision](../specs/lua-configuration.md#opencode-decisions)
uses the same runner and budget. Only the adapter knows how to encode
the route and extract the answer. Only the decision helper checks
the choice. A command argument cannot turn a raw run into a decision.

A [decision can use tools](../specs/lua-configuration.md#tools-in-a-decision)
under the same [harness sandbox](ravel-does-not-confine-a-session.md)
as an explicit run. The owner can restrict access through `ask.args`.
The [headless probe](../research/harness-channels-a.md#launch-and-model-selection)
read a file. Filtering the question or ignoring tool output cannot
prevent side effects. This also matters during preview.

This distinction matters for [OpenCode run](https://opencode.ai/docs/cli/).
The [headless probe](../research/harness-channels-a.md#launch-and-model-selection)
found that text rendering changed line endings and trimmed fragments.
Decoding structured events in the adapter costs a dependence on the
event format. It keeps every configuration script from having to
understand fragments, tool output and the end of an answer.

Reuse the owner's logins at the cost of a process per question.
[ChatGPT sign-in](https://opencode.ai/docs/providers/#chatgpt) can
draw on the owner's plan. [Claude Agent](https://opencode.ai/docs/claude-agent)
runs the [unmodified Claude Code program](https://code.claude.com/docs/en/legal-and-compliance#authentication-and-credential-use)
with its own login. A key or an API service can change the bill. The
[account comparison](../skill-discovery-design-evidence.md#which-account-pays)
describes why the name of a model cannot identify the account.

This choice removes Rig, its HTTP client and its TLS stack. Rig released
seven minor versions from June to October 2026. Each one needed a real
exchange with an API key the owner did not use.

The price is a harness process for every LLM call. It costs seconds of start-up
and the context of the harness, where an HTTP request costs one round trip.
Ravel cannot count the tokens of a call, and it cannot check an answer in the
transport. The script reads the usage from the output, and `json_check` checks
the shape of a structured answer. Each account has its own usage limits,
which Ravel cannot see.

The design rejected four other shapes:

- `ravel::llm` through Rig, with Anthropic, OpenAI and OpenAI-compatible
  endpoints in settings. GitHub issue 2 asked for it, and Ravel built it. The
  owner then removed it and amended the issue, because the owner's sign-ins
  cannot fill its credential slot.
- A fourth endpoint type whose transport is a harness. Every call would
  depend on Ravel understanding the output format of that harness. Keeping
  explicit runs raw limits this dependence to adapted decisions.
- A nested `start-session` inside a harness run, with a depth bound in place of
  the re-entry refusal. Each level would have budgets of its own. The outer stop
  cannot reach the process group of the nested managed process, and both levels
  use a kill-grace of 5 seconds. The `ravel` on `PATH` can also be another
  version.
- A host call that evaluates the configuration script again for a nested request. It keeps one
  supervisor, but it is the most new code. The configuration script already holds its own
  route table, so it can call its route function directly.

Reconsider when an owner needs a model service that has no harness. Reconsider
also when the start-up of a harness makes an LLM-assisted selection too slow for
its deadline.
