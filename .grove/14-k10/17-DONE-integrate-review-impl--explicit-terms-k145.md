# explicit-terms-k145

**Integrates:** explicit-terms-k144

## Goal

Triage the findings of `explicit-terms-k144` against the owner's rule on
explicit words, and apply the repairs that meet the acceptance and material
risk threshold. Let the research cleanup proceed with consistent shared
instructions.

## Context

- Read the findings from the commit that retires `explicit-terms-k144`.
  The task body is not a substitute for that report.
- The reviewed producer is `explicit-terms-k141`, commit `d5428f1e`.
  Its task gives the agreed acceptance conditions and the source of the
  owner's direction.
- The changed texts are the words reference of `technical-communication`,
  the shared clarity instructions and the record of intended semantics.
  Their repository paths and passages are in the review's commit.
- Follow the inherited corpus cleanup protocol. The review makes no claim
  that the producer's writing-folder or root checks passed.

## Done when

- Each finding is verified against the source and classified as an unclear
  contract, a real issue, a visible trade-off or noise.
- Necessary repairs satisfy the owner's rule, and the related instructions
  and semantic record agree. Optional polish creates no new obligation.
- The writing-folder checks and root `check` pass, with their results
  recorded. Report adverse evidence and any limitation honestly.

## Notes

This is one bounded integration beside the review, before the research node.
Its purpose is the root brief's consistent, reviewed skill corpus. Rejecting
a finding is an ordinary outcome. The charter does not require accepting the
reviewer's interpretation. A new policy sitting or another adversarial round
needs a substantive reason of its own.

## Decisions (running log)

**F1 is a real issue, and it earns a repair.** The rule `synonym-rotation` in
`references/words.md` says "The word that the code uses wins", with no limit.
The rule `domain-terms` now replaces an unclear project term in text that a
person reads. The example of `domain-terms` replaces "the spine", and Grove's
own skill text calls itself the spine. So a later cleanup can keep that word
and cite the first rule. That puts the consistent application of the owner's
rule at risk, which is the purpose of this change.

The record of intended semantics states the same two rules without an order.
The repair keeps the code's word as the choice between synonyms. In text that
a person reads, `domain-terms` decides first. The repair adds no new test.

**A related sentence needs no repair.** The rule `no-coined-words` says that a
name that the project gives to its own command, tool or type is a domain term.
That only admits the name as a word that exists. It does not say that the name
stays. The rule `domain-terms` then decides, and it keeps a name that the reader
types in a command or meets in a tool. The two rules give one answer.

**The other doubts of the review need no repair, as the review found.** The
new rule names skill files itself, so the label "text for other models" does
not decide it. A field name that the reader knows counts as an explicit word.
The plain-word rules still let a writer leave out a term that the text does
not need.

The source maps name the heading "A more explicit word replaces a defined
term", which exists. The marks of the fresh reader on older passages are noise for this change.
The reader lacked the enclosing skill, or the marked text did not change here.

**No manifest row changes.** A sweep of every conformance manifest under
`skills/` finds neither changed passage. The same command finds a known pinned
phrase in the writing manifest, as a control.

**The checks pass on the committed repair.** The writing folder's `task check`
passed before the commit. The first root `check` failed one launcher test,
`a_signal_after_the_deadline_wins_and_the_report_keeps_the_timeout`. It
reported "no run started" after 23 seconds under parallel load. Alone, the
test passed in 20 seconds, close to its own limit.

The second root `check` passed the launcher. It then failed two checks of the
regression screen's runner. The runner refuses a working tree that changes a
screened skill, and the repair was not yet committed. The third root `check`
ran on the committed repair, and every component passed. That includes all
922 launcher tests and the runner's test.
