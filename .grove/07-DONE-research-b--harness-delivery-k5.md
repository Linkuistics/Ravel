# harness-delivery-k5

## Goal

Survey how a launcher can deliver skills, and the hooks that skills need, to
coding-agent harnesses. Answer two questions. How far can one generic delivery
through the prompt reach across harnesses? What can one launch configure on
each supported harness?

## Context

- The supported harnesses are Claude Code, Codex and Gemini CLI. Generic
  harnesses, such as Pi and Hermes, are outside that set.
- Ravel launches a harness as a child process, with arguments, an environment
  and a prompt. Today it delivers skills as directories that the harness reads,
  and it stays neutral about harnesses. That neutrality ends for skill
  delivery.
- Root brief, "Research to commission". Issue 6, "Desired user experience" and
  step 5. Issue 4, on per-harness configuration and hooks.

## Done when

The survey answers these questions for each consumer below, in sections named
by the consumer's subject.

- **The skill-contract design** (`skill-contract`):
  - What reaches the model when a skill arrives in the prompt alone? What is
    lost on compaction, on a continuation and in a delegated subagent?
  - How large a prompt does each harness accept, and how does each fail when
    the prompt is too large?
  - Which native mechanisms exist for skills, instructions and plugins? Which
    of them a launch can set without a change to the user's home directory?
  - How does each harness declare a hook, and which hook events exist? Which
    of them a launch can set from the command line or the environment?
  - How does a native skill name collide with a skill that the user installed?
- **The three adapter implementations** (`claude-code-adapter`,
  `codex-adapter`, `gemini-cli-adapter`):
  - The exact flags, environment variables and files for a launch-scoped
    configuration, with the versions that the sources describe.
  - The sign-in that a sandbox home needs for a real trial.
- **The prompt-only delivery for other harnesses** (`skill-selection`):
  - Does delivery through the prompt alone give a usable skill on Pi and
    Hermes? Does it satisfy the hook goals of issue 4 there?
- **The configuration prototype** (`configuration-experience`):
  - Which delivery modes and limitations does an inspection need to name?

## Notes

- Search for what went wrong after real use. Bug reports, change logs that
  remove a flag, and posts about lost instructions after compaction are the
  evidence. A feature list is not.
- The fallback to beat is "put every skill in the prompt, on every harness".
  Show where it fails, with a citation.
- These harnesses change monthly. Give the date and version of each source.
- Record silence where the search found no primary source.

## Decisions (running log)

- Keep this survey independent of the `research-a` artifact. Use the shared
  brief and primary vendor sources, local pinned CLI help and reported failures.
  Distinguish documentation claims, local observations and design implications.
- The locally pinned launch surfaces are Claude Code 2.1.322, Codex CLI
  0.172.0 and Gemini CLI 0.71.1. Their `--version` and `--help` commands ran
  on 2026-11-26. These checks made no model calls and establish no real-trial
  result or authentication success.
- Write the independent survey to `docs/research/harness-delivery-b.md`, with
  sections for every named consumer. Keep vendor documentation, historical
  incident reports and adapter design implications distinct. A missing fixed
  prompt limit or inheritance guarantee is recorded as a search limit rather
  than supplied from inference.
- Native skill loading and executable hooks have separate contracts. The
  survey records collision rules, recovery budgets and hook trust/lifecycle
  limits so the following design can choose explicit alternatives. It changes
  no adapter, skill format or recorded architecture decision.

## Deliverable and verification

- [Independent survey B](../docs/research/harness-delivery-b.md).
- Checked all six consumer sections and all five walk-away checks against the
  brief. Every Markdown source reference resolves, with no unused definition.
- All 47 source destinations returned HTTP 200. The survey's SHA-256 was
  unchanged before and after that check:
  `31d05aec9be7c9ad9a1f6da25b985c6846233492ac671751558e9caa3cf85a22`.
- The pinned CLI help/version checks were read-only. No model calls,
  authenticated harness trials or product test suites ran for this
  documentation-only survey.
