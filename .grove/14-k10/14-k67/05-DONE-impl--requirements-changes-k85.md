# requirements-changes-k85

## Goal

Apply the changes that the owner approved in the requirements sitting. Follow the
cleanup protocol in the corpus-review brief.

## Context

- The running log of the requirements sitting.
- `skills/requirements/docs/semantics/proposals.md` and the records beside it.
- The owner's rule on explicit words, in the same running log, and lesson
  L132 of `launcher/docs/documentation-lessons.md`. When a term is unclear, a
  text uses a more explicit word, and it does not add a definition.

## Done when

- Each approved change is applied, in the owner's text where the owner
  changed it.
- No rejected proposal is applied.
- The approved texts use explicit words in place of coined terms, as the
  running log records. "The common skill" replaces "spine".
- The three requirements skills, their records and the folder's README use
  explicit words in place of the coined terms that the folder owns. Examples
  are "grilling", "fog" and "HITL". A file name or a rule ID that carries
  such a term may change too, and each reference changes with it.
- Names that Grove's core uses in its commands, such as "leaf", "node" and
  "kind", stay until the cleanup of Grove's core.
- The threshold's text says that a chain counts as one group, in the sentence
  that the running log gives.
- The row of the seam rule in `rules.tsv` has a name that matches the heading
  of its section.
- Each record of intended semantics describes the new text.
- Each reworded pinned statement has its new row in the conformance manifest,
  and its retired wording is in the list of removed paraphrases.
- The folder's checks and the root `check` pass.
- As the last act of the work, a `review-impl` with the slug
  `requirements-changes` is cut with `leaf-add` in this node. The owner has
  not seen the explicit words, so they need that review.

## Decisions (running log)

**The chain sentence.** The threshold's text gains the sentence that the
sitting's rehearsal of question 4 gave: "When A links to B, and B links to C,
the three form one group." The owner's "yes" to the summary approved it as
one of the three added points.

**The explicit words.** These replace the coined terms that the folder owns.
Lesson L132 already names the first pair.

- "a full grilling" and "a grilling" become "the full interview". "A grilling
  question" becomes "an interview question". "A grilling move" becomes "one
  of the interview's questions".
- "Fog" becomes "uncertainty about the shape of the work". "No real fog"
  becomes "the shape of the work is already clear".
- "HITL" goes. The sentence says that a person answers the session's
  questions while it runs.
- "The shared spine" and "Grove's spine" become "the common skill", by the
  owner's word.
- "The bootstrap leaf" and "the bootstrap session" become "the first leaf"
  and "the session of the first leaf". Grove's core uses "bootstrap" for the
  reading at the start of every session, so the old name collided with it.
  "A fresh grove" becomes "a new grove". The identifier
  `fresh-grove-start-contract` stays, because it is Grove's name.
- "Fits one sitting" becomes "fits one session". In this project a sitting is
  the owner's decision session, so the old word had two meanings.

**The names that stay.** "Leaf", "node", "kind", "driver", "mandate" and
"grove" are Grove's names, and they stay until the cleanup of Grove's core.
"Reader checkpoint" is the name of a part of Grove's document contract, so
the body keeps it as the pointer to that part. The approved description does
not use it. The descriptions of the two review skills keep "mandate", because
no approved proposal changes them and the term is Grove's.

**The renames.** `grilling.md` becomes `interview.md`. Four rule IDs change:
`grilling-procedure` becomes `full-interview-procedure`, `grilling-threshold`
becomes `full-interview-threshold`, `pre-decided-is-not-a-grilling-question`
becomes `pre-decided-is-not-an-interview-question`, and
`agree-the-seams-during-grilling` becomes
`agree-the-test-seams-while-the-human-is-here`, after its heading. The load
condition becomes `on(the threshold for the full interview is met)`. The new
rule's row is `rehearse-each-question-before-you-ask-it`, class `B`, load
`static({requirements})`, with no pinned phrase, like each other row of
`SKILL.md`.

**References outside the folder.** The README of Grove's core skills,
`skills/looper/README.md`, points to the file as part of today's layout, so
it changes. Records of the past keep the old name: the changelog, the record
of repository moves, the evaluation logs, the "Applied by" lists of specs and
the provenance comment of `CONTEXT-FORMAT.md`. `looper/plugins/README.md` and
`looper/docs/USAGE.md` point to the archived RequirementsSkills repository,
where the old name still holds. Grove's core prose still says "grilling" in
`SPEC-FORMAT.md`, `references/decompose.md` and `references/driver.md`. The
brief of `looper-review-k71` gains a note, because that review owns the text.

**No list of removed paraphrases.** No pinned phrase changes. The renamed rows
keep their phrases, and the new row has none. So the folder needs no
`removed-paraphrases.tsv`, as in the writing application.

**`proposals.md` keeps the proposals as the cleanups wrote them.** A new
paragraph says that the owner decided them and that this task applied them,
as the writing application did.

**The checks pass.** The folder's `task check` passes alone and with Grove's
core, and the new row adds one loaded-path check. A scratch copy that pointed
`SKILL.md` back to `grilling.md` failed three assertions, so the check follows
the renamed file. The root `check` passed after the last edit. A sweep of the
folder for "grill", "fog", "HITL", "spine", "sitting", "bootstrap" and "fresh
grove" left only records of the past, upstream paths and Grove's own names.
The same sweep found each term in Grove's core.

**The review is cut.** `leaf-add` placed `requirements-changes-k142`, kind
`review-impl`, in this node. No provider evidence is set in this session, so
its body carries no Creator line.
