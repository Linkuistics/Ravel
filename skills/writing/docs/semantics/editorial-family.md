# editorial-family: intended semantics

This record states what the skill `editorial-family` makes an agent do, what
it forbids the agent, and what it leaves the agent free to do. The agent is a
session of one of the four editorial kinds: `draft`, `copy-edit`, `art` or
`proof`. A review compares each cleanup of the skill with this record. A
change that would make the record false is substantive, and the owner decides
it.

The record describes the skill after the cleanup of `editorial-skills-k77`.
The proposals for the skill are in `proposals.md` beside this record, and the
record does not describe them. Each stage has its own record beside this one.

## Sources

- **The original text.** The snapshot commit `bfe85a9e` on `main` holds it,
  at `packs/writing/plugins/writing/skills/editorial-family/SKILL.md`. That
  commit holds the trunk of the WritingSkills repository at commit
  `c15934c3`, unchanged.
- **Grove.** The skill was the spine file `references/editorial.md` of Grove,
  at `plugins/grove/skills/grove/references/editorial.md` in Grove commit
  `f45c5a53796f2a5bf634fec340cb0d7aef63e184`. The pack's `README.md` names
  that commit.
- **Upstream.** The skill adapts no upstream prose.
- **Changes before this cleanup.** The move from `packs/` to `skills/`
  renamed the file, and it changed no byte. Then `editorial-skills-k77`
  converted the text by the writing rules, in its own commit.
- **Dependencies.** The skill relies on Grove's spine, the `grove` skill in
  `skills/looper`. The format of a document contract,
  `DOCUMENT-CONTRACT-FORMAT.md`, and the execute procedure,
  `references/execute.md`, are files of that skill.

## Purpose and when the skill applies

The skill holds the procedure that the four editorial stages share. The
stages form a publishing pipeline for one document, in the order `draft`,
`copy-edit`, `art` and `proof`. Each stage runs without a human.

A session reads this skill when its stage skill directs it there. The session
first loads the `grove` skill, if it has not loaded it. It uses the bare
skill name, or the namespace under which the skill is actually installed. If
it cannot find or read the `grove` skill, it follows the rule of its launch
prompt for a missing kind skill.

## What the skill makes the agent do

### Work as a producer within one charter

- The stage reads the whole document as the stage before it left it, and it
  corrects the defects that it finds. It is a producer, not a reviewer.
- Each stage has a charter: the classes of defect that it owns. The
  document's contract supplies the classes. The contract holds the
  specification, the prose rules and the validator. The document declares it
  as `DOCUMENT-CONTRACT-FORMAT.md` directs.
- The stage changes only what its own charter owns. It records other work and
  passes it on, by the two routes below.

### Cut the next stage as the last act

- The stage's last act is `grove-llm leaf-add <node> <stem> --kind <next>`,
  which adds the leaf of the next stage under the document's node.
- The stage cuts nothing when a live later sibling under the node already
  holds that stage. It reads that condition from the live entries of the
  node. No flag or field records it.
- `proof` cuts nothing in the ordinary case.
- Every stage leaf under the document's node carries the document's bare stem
  as its whole slug, with no stage word and no suffix.

### Hand work forward

- A defect that a later stage owns goes into the brief of the document's
  node. It goes under a running `## Handed forward` list, which names the
  owning stage and the location.
- A stage clears each entry of that list that it closes.

### Send work back with a correction run

- A defect that an earlier stage owns, and that the stage may not correct,
  becomes a re-run leaf of the owning stage.
- The stage cuts a contiguous run of leaves with `leaf-add`, in pipeline
  order. The run goes from the owning stage to `proof`.
- The run always contains the stage that would otherwise run next after the
  current stage.
- The stage may omit a stage that lies between the owning stage and itself.
  It does so only where the changed material cannot reach that stage's
  charter, and it says why in the body of the run's first leaf.
- The run replaces the ordinary last act. The stage does not cut its normal
  successor a second time beside it.
- The stage uses `leaf-insert` only where a later sibling entry already holds
  live work. It writes the specific defect into the body of the re-run leaf.
- Each leaf of the run then finds its successor already in place, and it cuts
  nothing.
- A second re-run of one stage against one document is an escalation. The
  stage stops and says so. It does not cut a third leaf.

### Review

- No stage takes a `review-*` leaf. The text says that each stage, `proof`
  included, is a plain producer. It has the ordinary allowance of one
  in-session reviewer for the whole leaf, spent under the four-step pass of
  the execute procedure.
- The next stage is not that review. It reads against a different charter and
  may not correct the current stage's class.
- When a second need for review appears, the stage finishes to a coherent
  boundary. It sends the doubt to the next stage's body when the defect is in
  that stage's class. It sends it to the node brief's `## Handed forward` list
  when a later stage owns it. It cuts a correction run when an earlier stage
  owns it.
- None of the three destinations covers a doubt about the current stage's
  own class. The text gives no route for that case.

### End

- The stage ends with the document passing whatever gate the repository runs
  over it. It lands its work in one focused commit, like any other task.

## What the skill forbids

- Absorbing work outside the stage's charter.
- Skipping a stage because the session judges that it will find nothing.
- A stage word or a suffix in the slug of a stage leaf.
- Cutting the successor when a later sibling already holds that stage.
- Cutting the normal successor beside a correction run.
- A third leaf for a second re-run of one stage against one document.

## What the skill leaves the agent free to do

- To omit a stage between the owning stage and itself from a correction run,
  under the condition above.
- To choose the words of the next leaf's body. The body carries the specific
  case that the stage met.

## Reasons that the skill gives

The skill gives a reason for each of its main rules. An absorbed task leaves
the next stage's empty result unreadable. A measurement decided which stages
exist, so a skip grades a stage a second time. A late cut lets the session
write the specific case into the next leaf. An unbounded re-run rule would let
an unattended pipeline swing between stages without end.

## Open points

- **The review section cites spine text that no longer exists.** Grove's
  `references/execute.md` at commit `f45c5a53` held the allowance, the
  four-step pass and the case of a producer with a review beside it. The
  spine in `skills/looper` now says that routine checks have no quota for
  each leaf. It also says that an adversarial review needs a separate
  `review-<producer>` leaf. A proposal aligns the section with the spine.
- **No route for a doubt about the current stage.** The three destinations
  send a defect to the next stage, to a later stage or to an earlier stage.
  A stage can doubt its own work, such as the technical claims of `draft`.
  No destination covers that doubt, and the next stage may not correct it.
  The proposal on the review section puts the choice to the owner. The gap
  stays open until the owner decides.
- **`proof` corrects every class.** The text says that the next stage may not
  correct the current stage's class. That is false when the next stage is
  `proof`, because every class is in its charter. `proof` is still a
  producer, not an independent review. The proposal on the review section
  qualifies the claim.
- **The current stage in a correction run.** The text does not say whether
  the stage that finds the defect belongs to the run, when it lies after the
  owning stage. The run is contiguous, and only stages between the owning
  stage and the current stage may stay out. That reading includes the current
  stage. A proposal states it.
- **The stop.** "Stop and say so" names no reader and no end of the session.
  Grove's spine and the launch prompt supply them. A proposal states them.

## Pinned wording

The folder's conformance manifest, `plugins/writing/conformance/rules.tsv`,
pins one phrase of each rule of this skill. The cleanup kept each phrase word
for word, and it changed no row.
