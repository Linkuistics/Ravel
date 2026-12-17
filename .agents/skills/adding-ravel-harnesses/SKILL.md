---
name: adding-ravel-harnesses
description: Use when adding, upgrading or verifying a Ravel harness adapter, provider, subscription connection or model service, or assessing parity for a new route.
---

# Adding a harness or provider to Ravel

Start at the process that sends the model request. A harness runs the
agent and tools. A service runs the model. The same harness can use
several services. Record the harness version, connection, model, effort,
account type and platform for each combination you intend to support.

## Choose the change

| What changes | Where to work |
| --- | --- |
| Service on an existing harness | Keep the adapter. Check the harness connection, model ID, effort mapping, sign-in, auxiliary models and credential warnings. Exercise the new connection separately. |
| Agent program or protocol | Pin it in `launcher/mise.toml`. Check its help, schema and versioned source. Follow `Adapter::ALL` in `launcher/crates/ravel/src/adapters.rs` through configuration, inspection, execution, delivery, hook translation and decision decoding. |
| Arbitrary command | A command route carries prompt guidance only. Refuse applied hooks it cannot deliver. |

For example, OpenCode selects a connection through `model`, such as
`claude-agent/opus`. Set `effort` separately. The Lua `provider` label
alone neither switches connections nor establishes who bills the call.
Check who actually sends Claude requests and where title, summary and
child requests go.

## Follow one launch through the checkout

Use the checkout root for paths, even when a client loads a cached
copy of this skill. Follow the [adapter](../../../launcher/crates/ravel/src/adapters.rs)
from `interactive` and `decision_args`. Keep the shared argument
builder consistent with `headless`. Check `account_warnings` even on
routes with no skills.

For interactive routes, follow
[delivery](../../../launcher/crates/ravel/src/skills/delivery.rs)
from `deliver` to the native channel. Map
[each hook](../../../launcher/docs/specs/skill-discovery.md#hooks-on-each-harness)
to the pinned program's callbacks. Preserve the common Markdown
skill form. Keep generated files and environment changes scoped to
one job. Check a nested launch for inherited delivery or result state.

Use `ravel inspect-config` to check static declarations before
`ravel preview-session`. The latter can spend usage and run tools
when the configuration asks a model to choose a route.

## Build and test the route

1. Compare the [launch forms](../../../launcher/docs/specs/lua-configuration.md#harness-adapters)
   with the [trial table](../../../launcher/docs/specs/skill-discovery.md#lua-harness-trials).
   Map each row to a test, a versioned source and an observable failure.
   Preserve the owner's trust and permission restrictions. Surface known
   gaps in inspection and refuse unsupported requirements with a remedy.
2. Start with fake executables on a private PATH. Compare preview and
   launch, including exact prompt bytes, model, effort, directories and
   argument order. Exercise interactive input and a headless decision.
   Give the decision no session skills. Check permitted reads, denied
   writes and a denial followed by a plausible answer and exit zero.
3. Follow the [trial scripts](../../../launcher/scripts/) and
   [Taskfile](../../../launcher/Taskfile.yml). Add offline fault controls
   to the launcher's `check` and keep live runs opt-in. Rehearse with
   the pinned binary and a loopback responder where possible.
   For a new OpenCode connection, follow the
   [connection checks](../../../launcher/scripts/opencode-trial.md),
   including Mini timing and delegate ordering. For a new adapter,
   extend the shared hook cases and run them with the other adapters.
   From the repository root run

   ```sh
   mise exec -C launcher -- task check
   mise exec -- task check:shared-hooks
   ```

## Collect evidence

- Exercise the shipped writing skill, its switch and all seven events.
  Mark each result separately, including identical prompts. Match agent,
  thread, turn and tool IDs to the first eligible outgoing request, a
  later tool and the next turn. Reconstruct incremental requests.
- Check startup, resume, fork, clear and successful and failed summaries.
  Retire replaced results, preserve pending writes and isolate two
  delegates, including one with its own role. Verify unaided record,
  skill and resource reads outside the project and denied neighbours
  and writes. Only applied hooks run.
- Observe a rejected question before any dialog and an allowed control.
  Hold a reply once, then exercise tools, steering, queues, cancellation
  and late children. Only the next turn restores the block allowance.
- Obtain approval for account use, launch count, retries and private
  tracing. Isolate the home, link only the intended sign-in and exclude
  API keys for subscription trials. Check cleanup and the normal session
  on success, failure and interruption.
- Update the [evidence](../../../launcher/docs/skill-discovery-design-evidence.md),
  specs, examples and book. Separate local delivery, sender payload,
  model actions, service settings and account usage. A quote or hook log
  cannot establish sender receipt. A usage total cannot establish the bill.
  Keep traces private, record gaps as unproved, repair and repeat affected
  tests. Bring remaining gaps to the owner before changing the contract.

## Common mistakes when extending a trial

| Observation | Next check |
| --- | --- |
| The preview looks right | Compare the actual launch, stdin, prompt delimiters and outgoing model settings. Test leading dashes, slash commands, Unicode and trailing newlines. |
| A decision returned a valid choice | Put a decoy choice in tool output. Accept only the completed primary answer. A reported permission failure must fail the run. |
| A hook ran | Check registration, trust, handler order and the complete joined result. Change one marker at a time in a copy of the trace. The corresponding check must fail even when the reply quotes the marker. |
| A child quoted a marker | Its transcript can include the parent's actions. Match the child's own first request and the final reply to its creation. Check that a cancelled child contributes no invented reply. |
| The model went idle | A tool result or child can wake it. Check the final parent text after notifications settle. Distinguish steering an open turn from a queued input opening the next one. |
| A write tool returned | Match actual destinations in order, including moves and partial writes. Check denied and failed operations. A shell command falls outside the file hook. |
| A service reports zero cost | Compare [account conditions](../../../launcher/docs/specs/lua-configuration.md#model-effort-and-directories) with independent usage records. Preserve owner settings in production. Report possible overrides by variable name only. |

For each trial record the intended route, actual sender, stage, expected
effect, observation, failing control and remaining uncertainty. On upgrades
recheck version-sensitive trust hashes, callbacks and ordering before
reusing earlier evidence. Keep task recipes in the component Taskfile
and durable findings in launcher docs so the next maintainer can repeat them.
