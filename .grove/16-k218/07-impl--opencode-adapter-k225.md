# opencode-adapter-k225

## Goal

Run a session and a headless decision through OpenCode with the
same Ravel contract as Claude Code and Codex.

## Context

Use `harness-contract-k221` and the OpenCode evidence from
`harness-channels-k220`. Test the pinned `opencode` program. Use the
existing adapter and trial boundaries in the launcher. Apply the
clarifications of `harness-contract-k232`.

## Done when

- Add the adapter, launch and inspection paths and test them through the
  public commands. Show that the model selection, arguments, prompt and
  answer survive intact. Test bad settings and an unavailable sign-in.
- Implement the common rules and test all three adapters at the
  command-line seam. Include `ask.args`, a denied write, a permitted
  read and a project plugin without trust. Check warnings without
  skills and without leaking a credential value.
- Exercise the subscription connections in the brief with stand-ins.
  Include the local Claude Code dependency, an expired login, conflicting
  API settings and an auxiliary request to a different service. Check
  that the trial detects a change of account.
- Meet the shared delivery cases in the brief. Switch between two
  non-Kimi model families through OpenRouter by changing the configured
  model. The adapter stays the same. Exercise denial before a dialog and
  a correction before the turn ends. An event after completion alone
  cannot demonstrate that the turn stayed open.
- Test a late and a cancelled child, steering and queued input,
  including during correction. Check context across tools and turns.
  Keep the record and snapshot reads separate from route directories.
  Escape literal pattern characters or refuse the path. Check the
  merge of plugins and permissions with project and owner settings.
  Check a nested command, decision and explicit run for inherited state.
- Provide an opt-in Taskfile trial in an isolated home. Test its driver
  with a substitute program and a fault that each new check detects.
  Report the program version, model, service and observations outside
  the repository. The launcher checks pass without an account.

## Notes

Give the trial task the command and the list of observations still
needed. Simulated results establish only what Ravel sent and how it
handled the responses.
