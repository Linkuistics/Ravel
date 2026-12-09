# practices-move-k176

## Goal

Design the move of Grove's general working rules into the engineering folder,
as practices that improve implementation work. Get the owner's agreement on
the design and on the names of the receiving skills.

## Context

- The running log of `looper-decisions-k100`, question 8, with the owner's
  words and the classifications that the session checked.
- The rules are in `references/execute.md` of the common skill. They are the
  Taskfile rule, `reusable-development-tasks`, and the six rules for checking
  a claim about the repository. They are also the three rules on the
  provenance of a measurement, and the general part of visible delegated
  work.
- `docs/adr/skills-are-layered-by-subject.md` shows how a rule splits into a
  general part and a Grove part. The map "The rule move, row by row" in the
  node brief shows the same split, row by row.
- The owner's rule for names, in the same running log. A skill is named for
  the activity that it lets the model do, as specifically as possible.

## Done when

- The design names each engineering skill that receives the rules, with a
  name of an activity. It names the Grove part that stays, its owner and its
  directed load.
- It cites SWEBOK, ISO/IEC/IEEE 12207 and Essence for the placement, after a
  bounded check of each citation.
- It names the conformance rows that move, and the manifests that change.
- It states whether a receiving skill is one of the screened skills, and the
  cost of that.
- The owner agreed the design and the names, and restated the design in the
  owner's own words.
- The decision record `skills-are-layered-by-subject` records the placement.
- When the design is load-bearing enough for an independent challenge, its
  last act cuts a `review-design` leaf with `leaf-insert` on the next sibling
  entry.

## Notes

- `looper-changes-k101` applies this design with the sitting's other
  decisions.
- The sentence on the owner's machine skill moves with the Taskfile rule, in
  the wording that the owner approved for question 10.

## Decisions (running log)

**Evidence: the bounded check of the three classifications.** This is the
session's measurement, not a decision. The primary pages of SWEBOK, ISO and
OMG refused automated reads with HTTP 403, so the check stopped at these
sources:

- ISO/IEC/IEEE 12207:2017, from the publisher's preview of the first edition.
  Clause 1.4 reads: "This document does not prescribe a specific software life
  cycle model, development methodology, method, modelling approach, or
  technique." The parties select the methods and techniques. The contents list
  Infrastructure Management (6.2.2), Measurement (6.3.7), Implementation
  (6.4.7) and Verification (6.4.9) as processes. A second edition of April
  2026 exists. The session read only its Wikipedia article.
- SWEBOK V4.0, revised as V4.0a in September 2025. Its Wikipedia article lists
  the 18 knowledge areas. Software Engineering Process is one area, separate
  from Software Construction, Software Quality and Engineering Foundations. A
  search summary of the official topic list puts measurement, empirical methods
  and experimental techniques in Engineering Foundations. The topics of the
  other areas stayed unread.
- Essence 1.2, through Kemell and others, PROFES 2020. The kernel has seven
  alphas, and Way of Working is one of them. Practices compose a method, and a
  method describes a way of working. The OMG text stayed unread.

**Evidence: one skill outside Grove repeats a pinned phrase.** This is the
session's measurement. `model-led-development/references/instruments.md`, in
the design folder, holds "clean-here plus dirty-there cannot be produced by a
broken instrument". That is the pinned phrase of
`verify-repo-claims-with-controls`. A search with the line breaks removed
found it there and in `references/execute.md`, and in no other skill file.
Today no conformance run reads the design folder's `craft/`.

**The question gets a rehearsal.** This is the session's judgement. The owner
approved a rehearsal before every question on 5 December 2026, for the
requirements kind. The looper sitting applied it to its own questions, and so
does this session.

**Evidence: the first rehearsal failed.** This is the session's measurement.
The reader took the decision as the number of skills and their names. It
missed that the owner's agreement also approves the split, the Grove passages
that stay and the loads. It could not state the cost of option B, because the
merged skill had no name and the count of skills fitted only option A.

It also asked for "pins", "the sitting" and "the node's brief" in plain words,
and for a reply item that rejects one of the three rules. The rewrite repairs
each point.

**Evidence: the second rehearsal passed.** This is the session's measurement.
The reader stated the decision, what the agreement approves, and each
consequence of each option, with no miss and no change.

Its notes led to three repairs of wording. The merged name of option B replaces names 2 and 3. The
rerun of the draft stage gives its sessions the new skills. The load section
names the existing lines for groups 1 and 2. No rehearsal read these repairs,
because they change no decision and no option.

**One plain message asks for the choice and the sentence.** This is the
session's judgement, by lesson L144. The decision record will hold the
placement, so the owner's own sentence comes back in the same reply.

**The agreed design goes into the node brief and the decision record.** This
is the session's judgement. No spec records the skill corpus, so the agreed
design goes into the node's brief, as for `core-rules-move-k164`. The brief's
map gains the rows of the working rules. The decision record
`skills-are-layered-by-subject` records the placement.

**The owner chose option A, with four skills, and changed one verb.** This is
the owner's decision, on 9 December 2026. The owner wrote:

<!-- tc: off because the owner's words are quoted verbatim -->
> A, four skills.
>
> the proposed are ok except that to 'maintain' is better than to 'keep'.
>
> The move rationalises the skill locations according to the development
> ontology.
<!-- tc: on -->

The four skills are `maintaining-a-taskfile`,
`checking-a-repository-wide-claim`, `taking-a-measurement` and
`supervising-delegated-work`. The reply rejects none of the three rules that
shaped the proposal. So the split, the two Grove passages that stay and the
four loads stand as proposed. The last sentence is the owner's restatement,
and the decision record holds it.

**The remark on "keep" can reach past this design.** This is the session's
judgement. The sitting named the process folder's skill
`keeping-the-glossary`, and the question cited that name for
`keeping-a-taskfile`. The owner's remark can apply to it too. That name is
outside this design, so it stays as the sitting decided. A note in
`skill-renames-k178` puts it to the owner.
