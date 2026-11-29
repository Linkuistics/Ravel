# screen-harness-k120

**Reviews:** screen-harness-k64

## Goal

Try to break the runner of the regression screen before `screen-run-k70`
spends about 100 sessions of subscription usage on it. Nobody can recover that
usage. A fault in the variants, the blinding or the rule makes the whole run
worthless, and a fake harness cannot show every such fault.

## Context

- The artifact, in the commit of `screen-harness-k64`:
  - `skills/scripts/regression-screen/harness.py`, the runner.
  - `skills/scripts/regression-screen/harness_test.py`, its test against fake
    harnesses.
  - The section "Running the screen" of
    `skills/scripts/regression-screen/README.md`.
  - The tasks `check:regression-screen`, `regression-screen` and
    `regression-screen:report` in the root `Taskfile.yml`.
- Its contract: the `Done when` of `screen-harness-k64`, and the running log
  of `review-method-k29`, questions 1, 3, 4 and 6.
- The frozen part that the runner calls and must not change: `screen.py`, the
  tasks and `manifest.json` in the same folder, from `screen-fixtures-k63`.
- The seam of real harness trials that the runner follows:
  `launcher/scripts/harness-sandbox.sh`, `launcher/scripts/claude-code-trial.sh`,
  `launcher/scripts/codex-trial.sh` and `launcher/scripts/codex-trial-client.py`.
- Ravel's launch and preview: `launcher/docs/specs/skill-discovery.md`, the
  sections on `ravel preview-session` and on native delivery, and
  `launcher/docs/specs/lua-configuration.md`, the forms of each adapter.

## Done when

- The review reports its findings, and it changes no file.
- Each finding names the passage of the artifact, or of its contract, that it
  concerns. It also names the session or the count that it would make wrong.

## Notes

The review answers these doubts.

1. **Do the three variants differ only in their skill selection?** Look for
   anything else that can differ between them. Examples are the prompt, the
   environment, the working directory, the route and the order of the
   sessions. Others are the state of a home and a file that a session can
   read.
2. **Is the original variant the text of the snapshot commits?** The writing
   rules at `bfe85a9e` predate Ravel's skill form. Check how the runner builds
   their original variant. Find whether the build can change the text that
   reaches a session, or hide a difference from the snapshot.
3. **Can a session learn its variant, the path of this repository or the
   hidden tests?** Look at the prompt, the environment and the command line
   of the harness. Also look at the files in the sandbox. Look at each file
   that Ravel or a harness writes where a session can read it.
4. **Are the judges blind?** Check the packets, their order and their labels.
   Check what a judge needs to read beside its own folder.
5. **Does the summary apply the method's rule?** Check the counts and the
   hold-back criteria. Check how it treats a missing or disputed verdict and
   an incomplete session. Check a difference in the number of sessions.
6. **Does a real harness behave as the fakes assume?** The test cannot run a
   real session. Compare each assumption of the fakes and the wrappers with
   the pinned Claude Code 2.1.322 and Codex 0.172.0. Use their sources and
   the launcher's trials as the evidence. Examples are print mode with a
   positional prompt, the stream-json output and the app-server protocol.
   Others are the permission settings and the commit in `tc-readme`.
7. **Does the test fail when the runner is wrong?** Look for a property of
   the `Done when` that no check of `harness_test.py` would catch if it broke.
