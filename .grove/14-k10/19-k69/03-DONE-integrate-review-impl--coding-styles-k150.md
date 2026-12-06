# coding-styles-k150

## Goal

Triage the findings of `coding-styles-k149`, the review of the cleanup
`coding-styles-k89`, and apply the changes that meet the shared integration
threshold. Settle this review chain before the engineering sitting.

## Context

- Read the findings from the commit of `coding-styles-k149`, not from this
  task body. Its report includes the original comparison, twelve fresh
  clarity reads, source evidence and limits.
- The cleanup's committed artifact and twelve intended-semantics records
  are under `skills/engineering/`. Its original snapshot is `9d1911bf`,
  under `packs/engineering/plugins/engineering/`.
- The engineering brief and inherited cleanup protocol govern policy
  changes. The sitting `engineering-decisions-k92` owns the owner's
  decisions. `engineering-changes-k93` applies the approved proposals.
- Grove's common `references/integrate-review.md` owns classification,
  acceptance, trade-offs and the boundary of this integration.

## Done when

- Every finding is verified against its source and classified, with the
  reason recorded. Repairs and accepted trade-offs meet the shared
  acceptance and material-risk threshold.
- Any needed substantive policy change is left for the owner's decision.
  The skills, records and proposals agree with the resulting contract.
- Appropriate post-change verification is recorded through the repository's
  documented Taskfile entry points.

## Notes

This body carries the review's handle rather than its finding list. A
finding may be rejected on evidence. Optional improvements do not become
completion obligations merely because the review recorded them.

## Decisions (running log)

**Finding 1 is a real issue, and the repair keeps the original scope.** On
6 December 2026 this session compared the two review kinds with snapshot
`9d1911bf`. The snapshot had no opening, and it gave the whole procedure to
`references/review.md`. That file tells a review to inspect the committed
changes, the source, the requirements or specifications and the recorded
verification evidence. The new sentence "It inspects the implementation
only" can exclude that evidence.

The repair says that the session inspects without changing anything. It
also says that `references/review.md` names what the session reads. The two
records and the two proposed descriptions get the same repair. The repair
restores the original rule, so it is not a proposal for the owner.

**The prototype opening no longer says "tries to break it".** For a
prototype, `references/review.md` asks whether it probes its question, and
it says that the review is not a code review. "Tries to break it" invites a
code review. The prototype opening and its proposed description now say
that the session challenges the prototype. The original description says
"adversarial read", and it stays unchanged.

**Finding 2 is a real issue in three records, and no body changes.** The
Swift record turned "Tests must be parallelizable" into "Tests must run in
parallel". The Elixir record turned two "avoid" rules into "No" rules, and
it added a condition about `with`. This session checked every "No" and
"Never" rule of the six style records against the snapshot. The Python and
TypeScript rules match the force of their originals. The Elixir record also
dropped "only" from the opt-out of `async: true`, and the repair restores
it. Nobody asked for a stronger rule, so no proposal follows.

**Finding 3 is a real issue, and the owner keeps the choice.** This session
read the versioned Python 3.14 notes in full on 6 December 2026. They say
that the future statement "is now deprecated". They say that its removal
"will not happen until after Python 3.13 reaches its end of life in 2029".

<!-- tc: depart spelling,long-sentence because the sentence quotes the Python notes verbatim -->
The notes also say that "the behavior of code using `from __future__ import
annotations` is unchanged" in 3.14. The `__future__` reference lists the
mandatory release as "Never", and its footnote says the change was
"ultimately canceled". So the import is optional, and a library that
supports 3.12 or 3.13 does not always need it. The proposal's reason and
cost now carry those facts. Its proposed text and alternatives stay for the
owner.

**The review needs no new round.** The three repairs restore the original
text or repair the evidence of a proposal. None redesigns a skill.

**The repairs pass the folder's checks.** After the last edit, this session
ran `task check` in `skills/engineering` and the root `task check:pack-form`.
Both exited 0. The conformance aggregate reported that every assertion
holds. The pack-form check reported that every pack uses the one skill
form, and each of its controls failed as it must.

The writing checker
reports no hard finding in the seven edited files. A search for the retired
wording found no copy outside the review's own report. The same search
found the new wording where this session wrote it.
