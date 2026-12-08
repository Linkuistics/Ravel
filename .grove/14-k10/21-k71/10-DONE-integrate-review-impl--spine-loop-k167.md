# spine-loop-k167

**Integrates:** spine-loop-k166


## Goal

Triage the findings of the review of the loop part of Grove's common skill,
and apply the repairs that meet the review family's acceptance threshold.



## Context

Read the findings from the commit of `spine-loop-k166`, which reviews the
cleanup `spine-loop-k95`. That commit also distinguishes observations owned
by the later cleanups from the findings about this part.

The corpus-review protocol and the rule-move map in the brief chain bind
this integration. The owner's sitting decides substantive policy proposals.

## Done when

- Each finding is verified against the artifact and classified by the
  integration family's procedure.
- Accepted repairs of this part are applied and verified. Any substantive
  change remains a proposal for the sitting, unless already authorised.
- Observations owned by the later cleanups have an explicit handoff without
  expanding this integration into their cleanup work.

## Notes

This is one sibling before the remaining cleanups. It directly unblocks the
corpus review's acceptance of the common skill's loop part. This triage alone
needs no new node and no additional review round.

## Decisions (running log)

**The findings come from commit `7b93c0ff`.** The review gives five findings
about the loop part, and observations for the three later cleanups. Each
finding was checked against the cleaned text, the snapshot `d6f362ff` and the
sources that the review cites.

**Finding 1 is a real issue, and this session repairs it.** The parser in
`task_name.rs` returns `Foreign` only for a name that starts with neither a
digit nor an underscore. Another name that breaks the grammar is
`Malformed`, and `TASK-FORMAT.md` says that it stops tree operations. The
cleanup's definition of a foreign file in `driver.md` erased that boundary.

The cleanup's new sentence for the third constraint in `SKILL.md` widened it
the same way. Both now keep the boundary. The fifth constraint keeps the
snapshot's words, because the third now states the boundary beside it.

**Finding 2 is a real issue, and this session repairs it.** `TASK-FORMAT.md`
holds a table of kinds, so "no other Grove skill lists them" is false. The
snapshot's words were false too. `SKILL.md` now says that the table describes
the methodology's kinds, and that the table does not decide which kinds
exist. The rule of open kinds stays.

**Finding 3 is a real issue, and this session repairs it.** The cleanup added
"Its first step is to read Markdown files" to the second constraint. That
order contradicts the bootstrap, and the cleanup applied it while a proposal
replaced it. The sentence is gone. The proposal's original text now quotes
the snapshot's words, which are the text after the cleanup again.

**Finding 4 is a real issue in the record, and this session repairs it.** The
record named the exchange and teaching rules, but not their obligations and
exceptions. It now states each obligation of the exchange rules and of the
nine teaching rules.

**Finding 5 is a real issue of clarity, and this session repairs it.** The
review shows no lost rule. But the cleanup protocol requires a skill that a
person can understand, and the fresh reader could not apply the verification
procedure. `execute.md` now has a bounded example of the clean read, the two
controls and a deliberate defect. It says what "seen to fail" means, how a
claim decides its candidates, and why a search from the claim does not go
stale.

The example uses a mutation of a scratch file, as the controls of
`skills/scripts/conformance.test.sh` do. The rule still allows a mutation of
the pattern or of the flags. The example does not settle whether each control
needs its own planted subject. The rule did not settle it either, so the
repair leaves that reading as it was.

**The two disputed readings and the four proposals stand as the review
assessed them.** No proposal is approved here. The sitting
`looper-decisions-k100` decides them.

**The observations for the later cleanups go to their leaves.** Each later
cleanup reads this review's commit, `7b93c0ff`, for its own observations:
`spine-growth-k96`, `spine-formats-k97` and `spine-documents-k98`. This
session does not edit their files. A line in each of their bodies names the
commit, so the handoff does not depend on a person remembering it.

**The conformance runner needs two example names changed.** The runner reads
each backticked `.md` token as a path that must resolve in a shipped skill.
The example names a README file in plain words, and the cross-tree control
searches a directory, `changelog/`. Neither change affects what the example teaches.

**The checks pass.** The looper folder's `task check` passed: the ShellCheck
lint, the conformance run and its 163 controls. One run of the root `check`
then exited 0. The digest of each changed file before that run matched the
file after it. The prose checker reports no hard finding in any changed file.
