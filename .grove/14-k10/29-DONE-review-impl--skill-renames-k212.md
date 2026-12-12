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

## Decisions (running log)

**The review inspects and does not run checks.** The artifact is commit
`6aced954`, with `51efc1c0` as its parent. No test, build, lint, format,
conformance run or harness session ran. Scripts in a scratch directory
compared the two trees from version control. Each instrument had a
control that failed on a planted defect before its clean result counted.
No fresh reader ran, because this leaf checks names, loads and evidence,
not the clarity of new text.

**The renames themselves hold.** Exactly the 17 approved skills changed
names, and each folder matches its front matter. Every directed load in
the new tree reaches a skill that exists. Outside the decomposition
catalogue, 13 changed files carry edits that the reversal of the
substitutions does not explain. Each of those edits is deliberate. The
catalogue cards differ only in their digests and card links.

**The exception holds for each screened skill.** A separate script
reproduced every count and digest in the report on the renames. Each
substitution site in the screened skills names the skill. None is a path,
a plugin identifier or a quotation. So the reversal hides no edit there.
No screened skill needs a rerun under the owner's rule.

**Two findings earn an integration step.** The findings are in this
session's commit description. One concerns the hook layers of installed
users. The other concerns the shared spine in a future rerun of the draft
stage. Four smaller findings are optional. The integration step goes
before `sentence-in-plain-message-k207`, because that is the first entry
with live work after this review.
