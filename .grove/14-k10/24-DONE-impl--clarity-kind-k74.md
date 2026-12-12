# clarity-kind-k74

## Goal

Turn the clarity reviewer into a purpose-built kind, with the evidence of the
review.

## Context

- The running log of `review-method-k29`, questions 7 and 8.
- The shared instructions that `clarity-reviewer-k62` wrote.
- The reports of every cleanup review in this node. They show what the
  subagent caught and what it missed.
- The review of the writing application, `writing-changes-k129`, in commit
  `05e46175`. Its fresh reader of the shared instructions marked five limits
  of an isolated read. Its integration, `writing-changes-k130`, left them
  for this kind.

## Done when

- The owner decided where the kind lives. Ask before you build it.
- The kind's skill starts from the shared instructions, and it carries the
  lessons of the reviews.
- The kind meets the one skill form and the pack contract, and its folder's
  checks pass.
- The owner has what is needed to add the kind's route to the configuration.
- The kind ships in this grove's release, with the migration notes.

## Notes

- The owner said that this reviewer is "so important and difficult". Its
  evidence matters more than its length.

## Decisions (running log)

**The kind lives in the communication pack, as `clarity-review`.** On
2026-12-12 the session asked one plain message with three choices and a
recommendation for each. The owner answered:

<!-- tc: off because the owner's words are quoted verbatim -->
> Agreed with all of those
<!-- tc: on -->

No restatement came, and the session asked for none, because no spec or decision record
holds this decision. The owner accepted these three recommendations:

- **Place.** The skill is
  `skills/communication/plugins/communication/skills/grove-clarity-review/`.
  It sits beside the reader rules that its checks come from, and beside the
  shared instructions in the pack's `docs/`. The owner did not choose Grove's
  core or a new pack. Core would reverse the rule move of question 10 of
  `review-method-k29`. A new pack would add a folder for one skill.
- **Name.** The kind is `clarity-review`, not `review-clarity`. Grove's review
  family names five `review-*` kinds, each paired with a producer. A sixth
  would read as the review of a producer that does not exist.
- **A pointer from Grove's review procedure.** Grove's review family file
  gains one sentence. When a review judges a text that a person reads, it may
  cut a `clarity-review` sibling instead of running the reader subagent
  itself.

The same message stated the session's plan. A session of this kind collects
the text. It gives the text to one fresh subagent, with the reader
instructions and nothing else. It then compares that reader's explanation
with the contract that the task names. The owner raised no objection.

**The reader instructions move into the kind, and the maintainers' part
stays in `docs/`.** This is the session's judgement. A pack's `docs/` folder
is not delivered, so a session of the kind cannot read
`skills/communication/docs/clarity-reviewer.md`. The reader part of that
file becomes `reader.md` in the kind's skill folder, with one copy only. The
docs file keeps its path and holds the sources, the source map and the
evidence of the reviews. Its opening sends a reader of the old path to the
new file.

**The pointer in the review procedure applies only where the route exists.**
This is the session's judgement. Ravel 2.0.0 has no command that tells a
session whether a kind has a route. Ravel refuses a session of a kind
without a route, and the loop stops. So a review cuts a `clarity-review` sibling only
when the grove's brief or the owner says that the route exists. Otherwise it
runs the reader subagent itself, as before.

**Grove's default route tables stay unchanged.** This is the session's
judgement. The TypeScript and Rhai assets in `looper/assets/ravel-policy`
belong to Grove v22.15.0, the last Grove release. Their tests pin 23 kinds.
The new kind is opt-in, and the migration note gives the route line.

**The kind carries the lessons of the reviews, and every lesson of the
record.** This is the session's judgement. One delegate summarised the
reports of the 30 reviews. The session checked four of its claims against
the reports, and it dropped one that it could not find.

The five limits that
`writing-changes-k130` left here are settled in `reader.md`. The failures
that the reader cannot see, such as a narrowed meaning or a word swap, are
now comparisons of the session in `SKILL.md`. The shared map stopped at L132,
so the session mapped L131 to L155 too, and `reader.md` gained an item for
each lesson that applies. The maintainers' document records the evidence.

**`reader.md` covers documents as well as skills.** This is the session's
judgement. The owner's agreed pointer sends any text that a person reads to
the kind, not only a skill. For a document, "the agent" in the checks means
the person who acts on it.

**The review procedure states its fallback.** Grove's citation test requires
a sentence that says what binds without a cited skill. The review judges the
read for a person itself when no statement of a route exists, or when the
skill is absent. The test's registry gained that row, and its count became
six.

**The kind table names the pack `CommunicationSkills`.** The editorial row
said `WritingSkills`, the folder's old name, so the session corrected it in
the same change. No test reads the column.

**One new lesson, L155.** A delegate's claims about records need a check
against the records before they enter a document. The session added it to
`launcher/docs/documentation-lessons.md`, by the owner's rule to record each
lesson about documents. It also updated the application of L129, which said
that a later leaf would build the kind.

**Verification.** The checker reports no hard finding in each prose file of
this change.

`task check` passes in `skills/communication` and in
`skills/looper`. A control broke one pinned phrase of the kind, and the
runner failed on it. `task check:pack-form` passes, so Ravel reads the new
skill in the one skill form. The Grove tests `plugin_fallback`,
`composition_guidance`, `session_kind_guidance` and `composition_verbs`
pass. No fresh reader ran on the kind, and no session of the kind ran. The
review `clarity-kind-k210` owns that test.
