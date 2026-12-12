# skill-renames-k212

**Reviews:** skill-renames-k179

## Goal

Look for a rename that changed an instruction, broke a load or left a user
with a stale selection. Challenge the evidence for the owner's exception
separately for each screened skill. This review comes before the next
change to the communication pack so it can examine the same files.

## Context

Compare the commit of `skill-renames-k179` with its parent
`51efc1c0f5b74490e5635f89af2cb147a92a680a`. Both tables in
`skill-renames-k178` give the names. The corpus brief gives the one-time
exception. Use the skill files under `skills/<folder>/plugins/` in both
trees and the records and proposals in `skills/<folder>/docs/semantics/`
to check what each skill should do.

## Done when

- Check each folder, name field, active citation, resource, directed load
  and conformance rule against the tables. Check the pack spec, glossary
  and migration list in `release-k14`. Check that the common skill and
  session kinds keep their names and that shared skills name activities.
- Look for lost provenance, historical evidence, licences or user settings.
  Distinguish a link that opens a current file from a name in a quotation,
  snapshot, upstream credit or state path. Check the writing rules' switch.
- Examine `skills/scripts/regression-screen/reports/skill-renames.md`.
  Can reversing the substitutions hide an unrelated edit? Would a stale
  load fail? Compare the original and renamed files and the actual targets
  of loads and references, including the process pack and the editorial
  procedure. Identify any skill that needs a behavioural rerun under the
  owner's rule.
- Inspect `skills/scripts/pack-form.py`, the regression runner and its
  tests. Check the frozen identifiers, installed paths, selections, shared
  dependencies, digests and reports for both guided variants. Check what
  the unguided variant receives. Use stand-ins for any runner checks.
- Report concrete findings with locations and consequences. State what
  the evidence cannot establish about model behaviour.

## Notes

The root brief's blind review restrictions apply. Leave the subscription
runs to their own tasks.
