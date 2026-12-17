# trial-review-k243

## Goal

Resume the paused human review on the original page and saved record.
Keep the owner blind until the protocol permits disclosure. The human's
judgements are the deliverable. Do not run a new trial.

## Context

- Read the operator script in the brief first. The resume note is the
  section "2026-11-29, review suspended" in
  `.grove/22-k22/01-k592/24-ABANDONED-prototype--trial-review-k47.md`
  at the private bookmark `improve-initial-design-decomposition-skill`
  (`7942148a17d2`). Read that section through jj. The current workspace
  has no task tree. Its archived leaf stays closed.
- Resolve paths under the trial root again. Keep `review/responses.jsonl`,
  `review/operator-log.jsonl`, `review/overhead.jsonl` and the original
  `review/packages/compare` with `compare.sha256`. Never rebuild the
  comparison package. Use the original tools in the old workspace.
  Check the saved state through programs only.

## Done when

- Before inviting the owner, run the prescribed program-only preflight
  against `MANIFEST.sha256` and the package digests with a scratch record,
  scratch page and the required helper check. Confirm authorised use of
  the subscription. A stand-in is for previews only. The check must leave
  the real record untouched. A failed page is never presented.
- From Terminal outside the multiplexer, restart `trials:review:serve`
  on the saved record and package with its question log. Put
  `trials:review:proxy` in front of it. Use the operator's O1 and only
  the scripted exchanges. The owner uses the one review page.
- Complete comparison, prediction, live conversations and walkthroughs
  in the frozen order. At each sitting and commit point check and commit
  the record, presented packages and log privately. Preserve missing slots
  as missing. Keep pauses, unattended time, helper overhead, faults,
  breaches and deviations distinct. If paused, preserve the resume point
  and leave the work live.
- Only after all blind judgements and live ratings are committed, follow
  the script's opening step. Record the first permitted map read with
  its time and commit. Commit the final walkthrough record and stop the
  services. Give the reporting task a safe locator and integrity checks.

## Notes

Do not inspect sealed data, runs, the burden record or blind package
contents to troubleshoot a failed check. Use qualified programs and the
separate coordinator role. Preserve the frozen inputs. Keep the operator
transcript private. No blind answers or material in the Ravel task tree.
