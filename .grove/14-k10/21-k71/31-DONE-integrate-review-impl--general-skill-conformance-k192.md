# general-skill-conformance-k192

**Integrates:** general-skill-conformance-k191

## Goal

Triage the committed review of the general-skill conformance extension. Apply
the repairs needed to meet the producer's agreed acceptance conditions, and
verify the resulting runner before the later leaves move their rules.

## Context

- Read the findings from the commit of `general-skill-conformance-k191`.
- The producer is `general-skill-conformance-k184`. Its completion conditions
  and recorded verification bound this integration.
- `docs/adr/skills-are-layered-by-subject.md`, sections "How a session
  reaches a general skill" and "Checks".
- `looper/docs/specs/external-pack-contract.md`, sections "References between
  skills" and "Conformance".

## Done when

- Every finding of the named review has a source-grounded classification
  against the acceptance and material-risk threshold.
- Necessary repairs and their regression controls are complete. The runner,
  its documentation and the producer's completion conditions agree.
- Appropriate folder and aggregate checks pass, through the repository's
  existing Taskfile entry points. The record distinguishes new verification
  from the producer's earlier evidence.

## Notes

This sibling runs immediately after the review because the following rule
moves consume the instrument being reviewed. Read the findings from that
review rather than treating them as obligations repeated here. The existing
`screen-rerun-k190` owns the real screen runs; this integration does not
duplicate them. Optional cleanup of unchanged skill prose does not enlarge
the runner repair.

## Decisions (running log)

**The session classifies each finding against the source.** This is the session's
judgement. The findings come from commit `25fe0f20`, the review's commit. The
session read each cited line of `skills/scripts/conformance.sh`,
`conformance.awk` and `conformance.test.sh` at that commit.

- **The first finding, on the delivered total, is a real issue.** `check_row` in `conformance.awk` counts an unseen
  row in `grove_unchecked`. Its loop over the bound kinds then adds each
  passing local kind to `path_checks`, the total of loaded-path checks. So
  the asking fixture alone counts `fixture-asking-names-the-trade-off` as not
  checked and as delivered. That breaks the producer's condition "it counts no
  such row as delivered". The repair keeps the path check of each local kind,
  and it stops the count for an unseen row.
- **The second finding, on `--rules` alone, is a real issue.** `--rules` sets `core_overridden`, and that empties
  the default general set. So `--rules` with the shipped manifest reads the
  shipped core without the three folders. That breaks the condition "each run
  that reads core supplies the three general folders". The contract makes a
  fixture of a core that `--skills` names, and of nothing else. Every caller
  of `--rules` in the controls also passes `--skills`. So the repair lets
  `--skills` alone choose a fixture core.
- **The third finding, on a symbolic link to a folder, is a real issue.** `source_dir` and `script_dir` take the logical
  `pwd`, so an alias of a general folder is a different string. A `--pack`
  alias of a general folder of the run is then read twice. That breaks the
  contract's promise to read such a folder once, as a general folder. The
  repair takes each source path with `pwd -P`. A copy at another physical
  path stays a second folder, as the existing control requires.
- **The ADR sentence is a contract stated unclearly.** "The text of the
  writing rules does not change, so their part does not run" in
  `docs/adr/skills-are-layered-by-subject.md` is false since the producer.
  The producer changed `technical-communication`, and `screen-rerun-k190` runs
  its part. The repair rewrites the sentence and does not change the screen
  leaf.

The review found no defect in the other doubts. The session accepts those
results and does not reopen them.

**The new controls failed on the unrepaired runner.** This is the session's
measurement. The session wrote the controls before the repairs and ran them
on the runner at the review's commit. Six controls failed, each with the
diagnostic of its finding. The first was the delivered total of the asking
folder alone. The second and third were a symbolic link to a general folder,
in the aggregate and alone. The last three were the three folders of the
shipped core with `--rules` alone.

**A guard keeps the local kinds of an unchecked row.** This is the session's
judgement. A repair that stops checking those kinds would also lower the total.
So a new control drops the load of `grove-ask` and requires the failure for
the unchecked row. The session broke a scratch copy of the engine in that
way, and the guard failed.

**The default folders take their physical path too.** This is the session's
measurement and its repair. The broken copy ran in a scratch tree whose skill
folders were symbolic links. There the alone control of the alias failed,
because the runner joined the default paths as strings. Each default folder
now takes its physical path. In that tree the repaired runner passed every
control, and the broken engine failed the guard alone.

**The folder and pack checks pass after the repair.** This is the session's
measurement, on the uncommitted working tree, and it is new verification. The controls passed, 205 in all. The `check` of
each of the seven skill folders exited 0, and that includes ShellCheck on the
runner. `check:packs` passed all five packs, alone and in the aggregate.
`check-packs.test.sh` exited 0.

The digests of 20 subject files matched
before and after the run: the runner, its controls, `check-packs.sh` and its
controls, the Taskfiles and the manifests. The first attempt at the digests
read no file, so the session ran the whole measurement again.

**The root check does not run again.** This is the session's judgement. The
repair changes the runner, its controls, the contract and one ADR paragraph.
Each entry point that runs the runner ran above. The root `check` adds the
launcher, Grove's crates, the pack form, the screen's harness and
UniversalGrammar, and none of them reads these files. The producer's root
check is that earlier evidence.

**No shipped total changes.** This is the session's measurement. The runner
at the review's commit and the repaired runner give the same totals for the
communication folder alone. No general folder holds a moved row yet.
