# block-trials-k133

## Goal

Observe the blocks on the real Claude Code. Add the probe of the blocks to the
Claude Code trial task, and run that trial with the owner's sign-in.

## Context

- The section "Actual harness trials" of
  `launcher/docs/specs/skill-discovery.md` states the probe. A probe skill
  blocks the first question and the first end of a turn. The trial records
  the `texts` of a turn with a text before a tool call.
- `hook-form-adapters-k81` implemented the event `question`, the blocks,
  `texts` and `afterBlock` in the three adapters. Tests at the command-line
  seam cover them with fake harnesses only.
- The Claude Code trial runs `claude -p` with stream-json input and output.
  A `-p` run offers `AskUserQuestion` only with a permission host.
- The design named open points for this trial. Does the Claude Code
  transcript hold every text at `Stop`? What does the terminal show after a
  denied question?

## Done when

- The Claude Code trial task holds the probe of the blocks, and its test
  against a fake Claude Code passes in the launcher's `check`.
- The report of the real Claude Code trial records each observation of the
  probe, outside the repository. The evidence document summarises it.
- Each observation that contradicts the spec reaches the spec or a gap, or
  becomes new work.

## Notes

- A real trial spends subscription usage. Ask the owner before the run.
- `codex-block-trial-k134` owns the Codex probe and its real run.
  `gemini-block-probe-k135` owns the Gemini CLI probe. The real Gemini CLI
  trial stays with `gemini-cli-trial-k33`.

## Decisions (running log)

**The leaf splits by harness, into flat siblings.** The question probe needs
different machinery on each harness. Claude Code keeps `-p` and gains a
permission host. Codex needs Plan mode over its app-server protocol. Gemini
CLI needs its interactive mode, and so a driver with a pseudo-terminal. The
three slices do not fit one session.

Each slice is a vertical slice, with its own test and its own real run, so
the slices stay siblings under `hook-checks-k66`. This leaf keeps Claude Code. `codex-block-trial-k134`
comes before `reply-checks-k82`, because its real observations feed those
checks. `gemini-block-probe-k135` comes after `reply-checks-k82`, because its
real run waits for `gemini-cli-trial-k33` in any case.

**The Claude Code question uses an MCP permission tool.** The section "Tools
that require user interaction" of <https://code.claude.com/docs/en/hooks>
states the condition for a `-p` run. The run offers `AskUserQuestion` "only when it has a
permission host …, such as an MCP tool you pass with
`--permission-prompt-tool`". Hooks run before every permission step, so a denial of
`PreToolUse` acts before the host
(<https://code.claude.com/docs/en/agent-sdk/permissions>, "How permissions
are evaluated"). A call of the permission tool therefore stands for the
dialog. The trial keeps `-p`, and a blocked question shows no call of the
tool.

The Agent SDK uses the undocumented value `stdio` of the same option,
so this leaf does not use it.

**The owner allowed one real run on Sonnet.** On 2026-12-05 the owner
answered a question that named the cost: five short sessions, one with a
delegate, on the default model Sonnet. The owner chose "Run it on Sonnet
(Recommended)". The run started after the launcher's `check` passed whole.

**The real run passed all 17 checks.** Claude Code 2.1.322 ran the model
`claude-sonnet-5-5`. The report is outside the repository, and the "Block
trial record" of `launcher/docs/skill-discovery-design-evidence.md`
summarises it. One observation reached the spec. Claude Code opens the result
of a denied question with `PreToolUse:AskUserQuestion hook error:`. No
observation contradicts the spec.

**Two open points stay open, and the spec keeps its gap.** The run cannot show
whether the transcript itself held the last text at `Stop`, because Ravel adds
`last_assistant_message` when the transcript lacks it. The gap
`transcript_lag` stays. A `-p` run has no terminal, so the run shows only the
result of the denied call in the stream.

**No adversarial review of this leaf.** The change is trial tooling. Its test
sees each new check fail under a fault of the fake, and each check passed in
the real run. `hook-form-adapters-k81` set the same precedent.
