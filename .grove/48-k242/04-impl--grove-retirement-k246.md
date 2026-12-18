# grove-retirement-k246

## Goal

Leave issue 9 complete in Ravel and make it safe to remove the two local
Grove directories. The review workspace depends on the main checkout's
jj store. Removing that store first could destroy the only usable copy.

## Context

Use the reviewed report, the finished revision and the owner's retention
decision in `pack-shipping-k12`. Check that any required owner decisions,
applications and review integrations have landed. Check the remaining
work against issue 9, including its handover comment.

## Done when

- Retain only material needed to verify the report and complete the
  guidance. For each retained item identify its consumer, provenance and
  integrity check. Preserve necessary private evidence outside both old
  directories and outside Ravel history. Do not archive the full checkout
  or task tree by default.
- With both old paths inaccessible to the check, verify the retained
  files and digests, check the report's claims and references against
  them, and exercise the revised guidance and its checks. A new path
  that resolves through the old store fails this test. Resolve gaps
  before removing anything.
- Check workspaces, private changes, running readers and any unrelated
  work that disposal could lose. Give the owner the exact local paths,
  what survives and the verification result. Obtain explicit approval
  before irreversible removal. Retire the dependent workspace before
  the main checkout and verify the retained evidence again. Respect an
  owner choice to perform removal personally and record that handoff
  accurately.
- With the owner's approval, close issue 9 against the report and
  revision. Leave the archived remote and its history intact. Record
  any remaining dependency or withheld action honestly.

## Notes

A report that still needs either old directory is unfinished. Preserve
the originals if verification fails. This task concerns the local source
directories. The installed package transition belongs to `release-k14`.
