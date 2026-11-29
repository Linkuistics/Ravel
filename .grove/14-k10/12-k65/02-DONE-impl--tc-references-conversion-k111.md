# tc-references-conversion-k111

## Goal

Convert the second half of `technical-communication` by the writing rules, before any cleanup edit
of the skill. Make no other edit.

## Context

- The files that this leaf covers:
  - `references/words.md`, `references/verbs.md` and `references/sentences.md`
  - `references/punctuation.md` and `references/noun-clusters.md`
- The original text is at the snapshot commit `bfe85a9e`, under
  `packs/writing/plugins/writing/craft/technical-communication/`.
- Question 13 of `review-method-k29`: the conversion of a skill is its own
  change, before any other edit of that skill.
- The cleanup protocol in the corpus-review brief, steps 1 to 4.
- The shared instructions of the clarity reviewer, from
  `clarity-reviewer-k62`.

## Done when

- Each file that this leaf covers is converted whole, as its own change. The
  checker passes, or a marked departure accepts each finding.
- Quotations of a person and licence texts keep their words. Upstream prose
  converts, and its provenance comment says "adapted".
- Each reworded pinned statement has its new row in the folder's conformance
  manifest, in the same change. Its retired wording is in the folder's list
  of removed paraphrases.
- The leaf made no other edit. It removed no repetition, moved no text and
  changed no meaning.
- The folder's checks and the root `check` pass.

## Notes

- This leaf ends the conversion of `technical-communication`. No cleanup edit of the
  skill comes before it.
- `tc-references-k76` cleans up these files after the conversion. Its review
  compares the snapshot text with the cleaned-up text, so it covers this
  conversion. This leaf cuts no review.
- Meaning wins over a rule. Where a rule would weaken the behaviour of the
  skill, keep the wording and mark a departure.
- The skill is too large for one session, so several leaves convert it. The
  integration `review-plan-k109` gives the reason.

## Decisions (running log)

**The five files matched the snapshot.** On 2026-11-30 each file matched its
text at `bfe85a9e`. The checker reported no hard and no advisory
finding in any of them. So the conversion reads for the rules that the checker
cannot test, as `tc-core-conversion-k110` did. These are `condition-first`,
`clear-pronoun`, `literal-sense`, `no-slang` for idioms, `ing-forms`,
`phrasal-verb` beyond the checker's list and the aim of one meaning.

**No pinned statement changes.** No row of the writing folder's manifest or of
core's manifest has a file of `technical-communication` as its owner. So no
row changes, and the writing folder needs no list of removed paraphrases.

**No provenance comment applies.** None of the five files carries a provenance
comment, a quotation of a person or upstream prose.

**The examples and the tables stay as they are.** Each `Before:` example is a
deliberate fault inside a code block, which the skill puts outside its scope.
The table rows are labels, and several of them repeat the core table of
`SKILL.md`, so a change would break that agreement.

**Each file lands with `jj commit` and the file as its fileset.** That keeps
this running log out of the conversion changes.

**The changes, by rule.** Each file landed as its own change, and the checker
passed each one after its edit.

- `condition-first`: six commands now open with their condition. One is in
  `words.md`, one in `verbs.md`, three in `sentences.md`, one in
  `punctuation.md`, and `noun-clusters.md` has one.
- `literal-sense` and `no-slang`: "keep to", "earns its place", "pet name",
  "the neighbouring case", "in disguise", "shrinks to", "speaks of", "stand
  next to", "sit at one level" and "a pile of them" became literal words.
- `clear-pronoun`: in `words.md`, "it uses them often" could point to code,
  commands and tools, so it now names "these verbs". In `no-slang`, "it has no
  entry" now names the word. In `sentences.md`, "Repeat the article when it
  does not" now names the adjective.
- `phrasal-verb` and `ing-forms`: "make up an abbreviation without defining
  it" became "invent an abbreviation unless you define it". "A made-up one"
  became "an invented one". "One explaining sentence" became "one
  sentence that explains the step".
- One meaning: "A rare word is not a domain term because you like it" also
  read as "it is a domain term, but not for that reason". "Compare only the
  words that compare" did not say which forms it limits. Both now state the
  rule once.

**"A passive in disguise" keeps its point.** A first draft wrote "a passive
that hides its actor", which holds for every passive. The point of the
original is that a writer can miss this passive, so the text now says "a
passive that is easy to miss".

**"Unpack" and "put back" stay.** "Unpack a cluster" is the term that
`noun-clusters.md` uses in each of its rules, and its sense is clear from the
examples. "Put back the missing words" is transparent, as "leave out" was for
`tc-core-conversion-k110`.

**Defects that the cleanup owns.** The conversion left these, because each
fix changes a fact or adds teaching. `tc-references-k76` decides them.

- `words.md`, under "The project's own verbs", says "This repository's prose"
  and describes a task tree, a version-control workflow and a Rust code base.
  The skill now ships to any repository, so "this repository" names no fixed
  project.
- `punctuation.md` names "the reply log", its `words` field and its `per_100`
  field without a local explanation.
- The table row of `passive-voice` in `verbs.md` says "Use the passive only
  when". The core table of `SKILL.md` has no "only".

**The checks pass.** The writing folder's checks passed after the last
conversion. One run of the root `check` passed every step, up to the check of
the regression screen. That run included the launcher's 911 tests.

**This leaf cuts no review, and it names no provider evidence.** No live
review names this leaf, and this launch carries no provider evidence.
