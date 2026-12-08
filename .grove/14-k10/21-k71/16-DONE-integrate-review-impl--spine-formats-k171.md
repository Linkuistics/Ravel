# spine-formats-k171

**Integrates:** spine-formats-k170

## Goal

Triage the findings of the review of the format part of Grove's common skill,
and apply the repairs that meet the agreed acceptance bar.

## Context

- Read the findings from the commit of `spine-formats-k170`, not from this
  task's body. The reviewed cleanup is `spine-formats-k97`, commit `e30d6621`.
- The five reviewed formats live in
  `skills/looper/plugins/looper/skills/grove/`. Their snapshot is `d6f362ff`,
  under `looper/plugins/grove/skills/grove/`.
- The contract is "The formats" in `skills/looper/docs/semantics/grove.md`.
  The proposals are in `skills/looper/docs/semantics/proposals.md`.
- The node brief and `docs/adr/skills-are-layered-by-subject.md` state the
  later rule move. `docs/adr/project-data-has-one-naming-grammar.md` states
  its naming changes. This integration does not perform that move.

## Done when

- Each finding has been checked against its source and classified under the
  integration procedure. The task records accepted repairs, rejected findings
  and visible trade-offs, with the reason for each.
- Accepted repairs preserve the snapshot's intended behaviour. Substantive
  choices stay unapplied as proposals for `looper-decisions-k100`.
- The record of intended semantics agrees with the repaired contract, and
  pointers and pinned statements remain consistent with their consumers.
- Observations owned by the later documents cleanup or earlier parts keep
  their ownership. They do not silently enlarge this task's acceptance.
- The required folder and project checks pass after the accepted repairs,
  or adverse evidence and its necessary remaining work are recorded honestly.

## Notes

The review was inspection-only and ran no tests, builds, linters, formatters
or conformance checks. Its observations from a model reading for a person
are labelled as such. They are evidence to assess, not proof of human
comprehension or new policy. This is the finite acceptance handoff required
by the corpus-review brief, not another independent review round.

## Decisions (running log)

**The findings come from commit `76cd55e1`.** The review gives four findings
about the format part. It also gives two clarity observations about the
formats and observations for later and earlier parts. Each finding was
checked against the cleaned text, the snapshot `d6f362ff` and the sources
that the review cites.

**Finding 1 is a real issue, and this session repairs it.** The sentence "No
node groups the steps of one artifact" bans each node whose steps serve one
artifact. `decompose.md` makes a pass series a node, and it sends other
compositions to the placement test. `BRIEF-FORMAT.md` now says that no node
exists only because its steps serve one artifact. A node needs the shared
context of the placement test.

The paragraph keeps the flat review chain and
research pair, and it names the pass series as a node. The row of the record
in "Names that changed" now states the same scope.

**Finding 2 is a real issue, and this session repairs it.** The snapshot says
"prefer it everywhere" in `CONTEXT-FORMAT.md`. The conversion `ebb3597c`
wrote "use it everywhere", and no proposal named that change of force. The
text now says "prefer it everywhere" again. No proposal asks for the stronger
rule. The owner's rule on explicit words, lesson L132, also favours the
preference.

**Finding 3 is a real issue in the record, and this session repairs it.**
`SPEC-FORMAT.md` allows a prototype's snippet only when it encodes a decision
more precisely than prose can. The record now states that condition, in its
duty and in its freedom. The record now states the cardinality where it is
obvious, from `CONTEXT-FORMAT.md`.

The record now says that the body carries no kind,
harness or model that routes its own session. `TASK-FORMAT.md` states that
scope. The record also says that the glossary's terms are preferred
everywhere.

**Finding 4 is a real issue of clarity, and this session repairs it.** The
template of `BRIEF-FORMAT.md` said that "the node retires". A node is never
marked, and it is done when no live leaf remains. The template now says "the
node is done". The kind field of `TASK-FORMAT.md` said "One of the kinds
below". The kinds are the installed skills, and the table does not decide
which exist. The field now says that, and the table keeps its four columns.

**The record's claim about pinned wording now matches its evidence.** The
manifest's matcher in `skills/scripts/conformance.awk` ignores case, markup
and whitespace. So the record now says that each pinned phrase still matches.
The phrases that Rust tests pin are unchanged, with their case and markup.

**The two other format observations need no repair here.** "Cites the survey
by primary source" in `ADR-FORMAT.md` is the snapshot's wording. The bridge
already requires that each record cites the survey. A clearer target would
choose between two readings.

"The highest point" in `SPEC-FORMAT.md` needs a
rule for choosing a seam, which `codebase-design` deepens. A local rule would
be a new criterion. The review says that neither earns another session.

**The observations for the documents cleanup go to its leaf.** A note in the
body of `spine-documents-k98` names commit `76cd55e1` and the new
observations. This session does not edit the documents' files.

**The crash observation in `driver.md` goes to the sitting.** It belongs to
the loop part, whose chain is done. A crash between the retirement and the
commit leaves a retired leaf, not a live one. A note in the body of
`looper-decisions-k100` asks the owner whether `looper-changes-k101` repairs
the sentence. The other loop and growth observations already have proposals.

**The format part still adds no proposal.** Each repair restores the
snapshot's meaning or makes a summary agree with its operative rule.
`proposals.md` now says so, and it names the restored preference.

**The checks pass.** The looper folder's `task check` passed: the ShellCheck
lint, the conformance run and its 163 controls. The Rust tests
`composition_guidance` and `session_kind_guidance` passed. They embed
`BRIEF-FORMAT.md` and `TASK-FORMAT.md`. One run of the root `check` then
exited 0. The digest of each changed file before that run matched the file
after it.

No changed sentence holds a pinned phrase. A search of the manifest, the Rust
crates, the test support and the scripts found none. Its control found the
known pin "The node file is mandatory", and a mutated phrase found nothing.
The prose checker reports no hard finding in any changed file.

**This retirement writes no Creator line.** No live review names this leaf,
the session cut no review, and the retirement closes no node.
