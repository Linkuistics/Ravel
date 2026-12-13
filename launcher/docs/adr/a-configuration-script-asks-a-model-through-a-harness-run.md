# A configuration script asks a model through a harness run

A configuration script asks a model a question with a harness run:
`ravel.run_harness` in Lua, or `ravel::run_harness` in Rhai. The owner names
the harness in settings. The harness authenticates with the owner's
subscription or API account. Ravel holds no model credential and never
calls a model service itself. The
[configuration evaluation specification](../specs/configuration-evaluation.md#llm-calls-through-a-harness)
states the rules.

The host capability stays generic. It runs the program of a harness entry with
the arguments and the standard input that the script gives. It parses no output
of a harness.

The Lua helper `ravel.decide` runs on top of it, as the
[Lua configuration specification](../specs/lua-configuration.md#a-kind-that-a-model-routes)
states. The helper takes the arguments of a headless run from the harness
adapter, as
[Ravel builds the command line of a supported harness](ravel-builds-the-command-line-of-a-supported-harness.md)
records. It reads the answer from standard output only. It adds no host
capability.

The trade-off is the sign-ins that the owner already uses against the weight of
a harness process. A subscription sign-in works only in its own harness.
Anthropic permits the sign-in of a Claude subscription only in the unmodified
Claude Code program. Its terms forbid software that collects, stores or passes
on a sign-in or a session token
([legal and compliance](https://code.claude.com/docs/en/legal-and-compliance#authentication-and-credential-use)).
The Codex documentation tells a general API caller to use a Platform API key
([Codex authentication](https://learn.chatgpt.com/docs/auth)).

A subscription route uses the existing sign-in. An API route leaves the
key with the harness or the owner's wrapper. For example, OpenCode can
reach [OpenRouter](https://opencode.ai/docs/providers/) this way without
a new host capability.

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
- A fourth endpoint type whose transport is a harness. Ravel would then parse
  the output of each harness in its host, and a change of output format in a
  harness release would change Ravel.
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
