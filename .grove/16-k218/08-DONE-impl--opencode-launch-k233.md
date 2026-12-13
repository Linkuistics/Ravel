# opencode-launch-k233

## Goal

Launch OpenCode Mini and route a kind through an OpenCode decision.
Prove both through public commands with an empty skill selection.

## Context

Use the pinned program and the OpenCode evidence of harness-channels-k220.
Build on the host decision request and warnings in opencode-adapter-k225.
Follow the three launcher specifications, including configuration of one job.

## Done when

- Accept the adapter in settings. Check bad settings, unavailable sign-in,
  model, effort, arguments, exact prompt and completed answer in inspection,
  preview and launch. Reject unsupported values and ambiguous or broken
  streams. Check raw runs, headless_args, output limits and cleanup.
- Extend the shared account and decision cases to OpenCode. Exercise
  ask.args, a denied write, a permitted read and a project plugin without
  trust. Check warnings without skills and without leaking values.
  Switch between two non-Kimi families on OpenRouter by model alone.
- Support literal route directories, preserve owner and project restrictions
  and plugins, and isolate generated settings. Test nested commands,
  decisions, explicit runs and adapted jobs, including granted reads.
  Refuse a conflicting layer. Keep skill delivery explicit and refuse
  unsupported selections until opencode-delivery-k234.
- Run launcher checks offline. Leave actual account usage to opencode-trial-k229.

## Decisions (running log)

OpenCode 2.5.1 appends inline permission rules after the project's and
the owner's. The last matching rule wins. Use a private permission-only
plugin to prepend literal external directory requests to each agent's
rules. Leave all existing rules in place and give later denials and
questions priority. Reject paths whose spelling would broaden a pattern.
Keep the plugin separate from skill delivery. Give a decision no skills.

Decode only a successful decision, after capture and cleanup. Require
the pinned renderer’s session and message identifiers and a complete
step with a stop reason. Keep menu validation in Lua. Reject malformed
events even after a plausible answer.

A parser-only check of the pinned Mini with an empty home found that
a separate prompt beginning with --help printed help. With --model
as the prompt, the parser reported missing values. The joined form
--prompt=TEXT reached terminal validation for both and for the Unicode
test input. Use it for the whole prompt, including the preview marker.
This check used no model. Refuse options that override the private
server, prompt or selected model or auto-approve a tool.

The source loader discovers project plugin directories and declarations
before a later plugin can establish trust. Refuse these adapted jobs
where project code cannot be ruled out. Keep ordinary permission rules
and the owner's own plugin configuration intact. Reuse the launcher's
directory identity check for cleanup, including on a failed decision.

Use the host reader thread for the decision's project check. It keeps
the runtime free to watch cancellation and the evaluation deadline.
Classify a stop without any answer text as a failed run. The empty
step probe had reached menu validation as an invalid answer.

## Verification

The final offline `mise exec -- task check` in `launcher/` passed.
The default suite passed 930 tests and skipped 49. The build without
Rhai passed 526 and skipped 30. Every passing test in that build
passed by name in the default suite, including the 32 focused adapter
and Lua decision tests. SHA-256 matched before and after for all
3,913 regular files under `launcher/` outside `target/`, including
manifests, scripts, sources and fixtures.

The public command tests caught the incomplete stream and missing text
cases before the fixes. A stand-in loaded the generated module and
checked the order of its permissions against owner and project denials.
Separate commands exercised inherited settings and cleanup after a
package replacement. These checks cannot establish which rules a real
server applies or which account pays. No account ran.

The project check is conservative. It refuses local plugin sources,
substitutions and project configuration it cannot read as plain JSON
within 1 MiB. Literal paths containing wildcards or backslashes refuse.
Skill delivery remains with opencode-delivery-k234. Check actual access,
model selection and prompt receipt in opencode-trial-k229.
