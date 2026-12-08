# spine-documents-k173

**Integrates:** spine-documents-k172

## Goal

Triage the review of the document part of Grove's common skill, and apply
its accepted findings. Follow the cleanup protocol of the corpus-review
brief. Read the findings from the review's own commit, not from this body.

## Context

- The review is `spine-documents-k172`, beside this leaf. Its commit holds
  its findings, the comparison with the fresh clarity read and its limits.
- The producer is `spine-documents-k98`, commit `f59f445b`. Its seven files
  are under `skills/looper/plugins/looper/skills/grove/`.
- The original text is at `d6f362ff`, under
  `looper/plugins/grove/skills/grove/`.
- The contract is the part "The documents" of
  `skills/looper/docs/semantics/grove.md`. The proposals are in
  `skills/looper/docs/semantics/proposals.md`.
- The subject-layer decision record and the row map in this node's brief
  govern the later rule move. This integration does not perform that move.
- The next cleanup is `looper-kinds-k99`. The sitting
  `looper-decisions-k100` decides the folder's substantive proposals.

## Done when

- Each finding is checked against the artifacts and classified by the
  integration procedure's acceptance and material-risk threshold.
- Accepted repairs preserve the original obligations and exceptions. A
  substantive policy choice remains unapplied as a proposal for the owner.
- The record of intended semantics agrees with the settled source rules.
- Observations about the earlier parts of the common skill are assessed
  separately, with their existing proposals and ownership preserved.
  Optional observations do not become obligations merely by being listed.
- The relevant checks pass after any repair, and the task records their
  actual evidence and limits. The review's static inspection is not a
  passing test result.

## Notes

This is a finite repair-and-triage handoff ahead of the next cleanup and
sitting. It serves the root requirement that each cleanup receive a review
and that the owner decide each substantive change. It adds no adversarial
review round and no task per reader mark. Flat siblings retain the existing
brief chain and context.

## Decisions (running log)

**The findings come from commit `a7ca947c`.** The review gives five findings
about the document part. It also gives clarity observations about the
documents and observations about earlier parts. This session checked each
finding against the cleaned text, the snapshot `d6f362ff` and the sources
that the review cites.

**Finding 1 is a real issue, and this session repairs it.** The cleanup said
that the session that cuts the document's leaf "cuts the leaves of the
document's editorial stages". The family skill `editorial-family` creates
`draft` first, and each stage cuts the next stage as its last act. The
decision record `a-reader-checkpoint-is-a-requirements-leaf` schedules the
checkpoint leaves only.

`DOCUMENT-CONTRACT-FORMAT.md` now says that the
session cuts one checkpoint leaf for each declared checkpoint, placed so that
the read runs when `proof` is done. It also says that the stages still arrive
one at a time. The record's duty and its settled reading now say the same.

**Finding 2 is a real issue, and this session repairs it.** The new opening
of `references/review.md` said that a producer is "an earlier leaf".
`retire.md` and `decompose.md` define a producer as a leaf or a node. The
text now says "an earlier leaf or node", and the record says the same.

**Finding 3 is a real issue, and this session repairs it.** The cleanup's
recipe promised images in VS Code whenever a request named the first step.
The New Markdown Editor loads no workspace images in Restricted Mode, so the
promise was false for that route. The snapshot's instruction also
disappeared, and no source withdraws it from other local reads.

The recipe
now tells the requester to specify the step that opens the folder. It says
that the step serves the built-in preview and not that editor, so the
requester checks that the figures load. This restores the snapshot's
instruction, so it needs no proposal. The record's settled reading now says
so.

**Finding 4 is a real issue in the record, and this session repairs it.** The
record now keeps the rules of mood in a procedure step and their normative
exception. It states that only the capitalised keywords carry their BCP 14
meaning. It tags a code block with its language only when it has one. The
house style already stated each rule.

**Finding 5 is a real issue, and this session repairs it.** The openings of
`references/review.md` and `references/integrate-review.md` said that the
kinds "run alone, with no person present". `SKILL.md` and the glossary say
that the mark predicts, and that any kind may stop and ask a human. Each
opening now says that the kinds normally run alone, and that a session may
still stop and ask a human. The record says the same for both families.

**Two clarity observations get a small repair.** Each concerns text that the
cleanup added, and each repair makes the text agree with its source.

- The cleanup said that sequence and state views "show the detail below
  those levels", which reads as below the code level. The evidence AR-03
  puts them below C4, for contracts and behaviour. `FIGURE-FORMAT.md` now
  says that they "sit below C4 and show contracts and behaviour". The pinned
  rule is unchanged. The record's settled reading now cites AR-03.
- The cleanup explained noise as a finding "which the reviewer raised
  because it lacked context". The operative test is that the session can
  neither reproduce nor derive the finding. The explanation now states that
  test, and it claims no cause.

**The other document observations need no repair here.** The path base of
a contract declaration, "the page's own bytes", the pronoun in the title
rule and the exchange-sketch sentences on SVG are the snapshot's words. The
precedence walk keeps its pinned rule, and its example already helps. The
review calls each one optional. None blocks acceptance or carries a material
risk that the sources show.

**The observations about earlier parts need no new work.** Their chains are
done, and the review labels them as reader observations. The crash
observation on `driver.md` already has a note in `looper-decisions-k100`.
The stale launch, the invalid evidence and the common skill's description
already have proposals.

The other marks concern wording whose operative rule
stands elsewhere. Examples are the opening of `retire.md`, the kind row of
`TASK-FORMAT.md` and "task-tree-scheme §5" in `commit.md`. None blocks
acceptance. This session edits none of those files and adds no note to the
sitting. The review's commit keeps the list.

**This integration adds no proposal.** Each repair restores the snapshot's
meaning or makes a new explanation agree with its source. `proposals.md` now
says so. The proposal for a first document set's default format stays
unapplied, for the sitting.

**The checks pass.** The first run of `plugin_fallback` failed. The new
sentence said "the `editorial-family` skill", and the test reads that form
as an unaudited citation of an outside skill. The sentence now says "the
family skill `editorial-family`", as `TASK-FORMAT.md` does, and the test
passes.

The looper folder's `task check` passed: the ShellCheck lint,
the conformance run and its 163 controls. One run of the root `check` then
exited 0. The digest of each changed file before that run matched the file
after it. The prose checker reports no hard finding in any changed file.

No changed sentence holds a pinned phrase, and the conformance run shows
that each pin still matches. No Rust test other than `plugin_fallback` reads
the changed files.

**This retirement writes no Creator line.** No live review names this leaf,
the session cut no review, and the retirement closes no node.
