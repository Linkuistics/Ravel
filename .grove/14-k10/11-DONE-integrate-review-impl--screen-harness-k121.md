# screen-harness-k121

**Integrates:** screen-harness-k120


## Goal

Triage the findings of `screen-harness-k120` and repair the runner where they
meet the acceptance and material-risk bar. This step unblocks the regression
screen before it spends subscription usage.



## Context

- Read the findings from the commit that names `screen-harness-k120`.
- The reviewed implementation is commit `5ebea4b91c21067cc6955014586f943900698754`,
  from `screen-harness-k64`.
- The producer's `Done when` and the running log of `review-method-k29`,
  questions 1, 3, 4 and 6, remain the contract.
- The runner, its fake test and its instructions live in
  `skills/scripts/regression-screen/`. The root `Taskfile.yml` owns their tasks.

## Done when

- Each finding has a source-backed classification against the agreed bar.
- The valid findings are repaired, with checks that exercise the failing
  conditions. The runner's existing fake-harness task and relevant checks pass.
- The frozen `screen.py`, tasks and `manifest.json` remain unchanged. Any
  acceptance question that needs the owner's decision stays explicit.
- No real model session is started by this integration.

## Notes

This leaf owns the fixes and their verification. Its review's findings are
in the review commit, rather than repeated in this body. The work stays a
flat sibling in the corpus-review node, immediately after the review, so no
cleanup can move its evidence before triage. It directly serves the root
brief's regression-screen condition.

## Decisions (running log)

Each finding comes from commit `fb965342`. New checks reproduced all four
against the unchanged runner, with 26 failures, before any repair.

**P1, the readable wrappers: a real issue, repaired, and a visible
trade-off.** The wrapper named the run directory in the report. The Codex
wrapper and its client's command line named the client inside the
repository. Each session could read both, so they risked the blindness of all
90 sessions.

Each wrapper now writes to a record folder in the sandbox, and
the runner copies that folder to the report. The runner copies the Codex
client into the sandbox. The fakes now read each sandbox file and the command
of each process above them, and they find no hidden location.

The trade-off:
the sandbox does not isolate the file system or the process table, and the
producer accepted that. So each session records the hidden locations that its
own evidence names. The report lists those sessions and states the limit.

**P2, the Codex cleanup marker: a real issue, repaired.** The client writes
`terminated` when it ends the app-server after its last step
(`codex-trial-client.py`, `shut_down`). That can follow a completed turn, and
the runner then dropped a valid session. The runner's own timeout now has its
own mark, `screen-timeout`. The client's turn timeout stays a step error, and
so it stays incomplete. The report lists a server cleanup apart, and the
cleanup changes no result.

**P2, unequal samples: a real issue, repaired within the agreed rule.**
Question 1 of `review-method-k29` says that the screen claims only what its
sessions showed. Dropping a lost session let the loss make or hide a
difference. A lost session is now unknown in each criterion, as a missing
verdict is. The threshold and the three planned sessions stay the same, so
this needs no decision of the owner. It replaces the producer's choice "An
incomplete session leaves the counts".

**P2, the inherited state of the writing rules: a real issue, repaired.**
`TECHNICAL_COMMUNICATION_STATE_DIR` and an absolute `XDG_STATE_HOME` moved
the hook state out of the sandbox, and an off file there switched off every
hook. The runner now removes each `XDG_` and `TECHNICAL_COMMUNICATION_`
variable, so that state falls back into the sandbox home. Ravel reads no
`XDG_` variable.

This session changed none of the frozen `screen.py`, the tasks and
`manifest.json`, and `screen.py verify` passes. No real model session ran. No question needs the
owner's decision.
