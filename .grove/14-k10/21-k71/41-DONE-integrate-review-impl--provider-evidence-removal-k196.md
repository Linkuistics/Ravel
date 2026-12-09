# provider-evidence-removal-k196

**Integrates:** provider-evidence-removal-k195


## Goal

Triage the findings of `provider-evidence-removal-k195` and apply those that
meet the agreed acceptance and material-risk threshold.



## Context

- Read the findings from the review's own commit, found by its handle. The
  reviewed producer is `provider-evidence-removal-k177`.
- The owner's decision is question 13 in `looper-decisions-k100`. Preserve
  its removal of the provider-evidence rule and mechanism, historical records
  and the installed Grove 22.15.0 boundary.

## Done when

- Each finding has a source-based disposition, and any accepted repair has
  been applied and verified through the appropriate project checks.
- The task records the verification results and any remaining limitations.

## Notes

- This is the immediate sibling after the review so its file coordinates
  remain usable. It comes before `screen-rerun-k190`.
- General clarity observations do not enlarge the removal's acceptance.

## Decisions (running log)

- **The P2 finding is a real issue, and this session repaired the artifact.**
  The finding is in the review's commit `9c9a7168`. At the current tree,
  `configure-grove/references/policy.md` lines 89 to 92 named
  `examples/grove-review.rhai`. Commit `98749391` deleted that file, and
  `looper/assets/ravel-policy/examples/` now holds only `grove-static.rhai`,
  `grove-static.ts` and `static.rhai`. A person who follows the passage can
  import a file that does not exist, and the configuration then refuses to
  load. The conformance manifest pins no sentence of the passage.
- **The repair keeps the true part of the passage.** The passage now names
  only `examples/grove-static.rhai`, which imports `examples/static.rhai` by
  its path. The header of `grove-static.rhai` says the same. The passage still
  says that Ravel embeds no Grove module, and it still offers the authorised
  absolute import.
- **No other live text names a deleted asset.** A search of the current text
  looked for every file that `98749391` deleted. It skipped `.git`, `.grove`,
  build output, the changelog and the audit inventories. Apart from the passage,
  it found only historical records: the semantics records, the proposals
  record, and the evidence and audit documents. The launcher book names
  `review.rhai` only as an example of an entry file name. The same search
  found `grove-static.rhai` in nine files, so the instrument works.
- **The other concerns of the review need no change.** The review reported
  them as inspected and clear. General clarity observations do not enlarge
  this removal's acceptance, as the task's notes state.

## Verification

- `mise exec -C skills/looper -- task check` exited 0 after the repair. It
  ran the ShellCheck lint, the conformance run of core with the three general
  folders, and 213 runner controls, which all passed.
- `mise exec -C looper -- task check` exited 0 after the repair. Its nextest
  run reported 1,361 tests run, 1,361 passed and 27 skipped. This also gives
  the producer's removal the executable check that the review could not
  report.
- The checker of `technical-communication` reports no hard finding in
  `references/policy.md`.

## Limitations

- No check reads a file name in plain prose, so the checks above cannot show
  that the passage names only existing files. The search in the running log
  shows that.
- No Ravel 1.1 build ran the 1.x policies in the release and smoke scripts.
  The review compared them with the installed 1.1.0 source, and this session
  added no 1.x trial.
- The full root check, `task check` at the repository root, did not run. The
  repair touches only the looper skills folder, and the two component checks
  above cover it and the producer's code.
