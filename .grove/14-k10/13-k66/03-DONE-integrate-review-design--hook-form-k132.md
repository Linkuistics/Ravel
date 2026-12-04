# hook-form-k132

**Integrates:** hook-form-k131

## Goal

Triage the findings of the review of the hook-form design, and apply the
findings that meet the agreed acceptance and material-risk threshold.

## Context

- Read the findings from the commit of `hook-form-k131`. They are in the
  section "Hook form design review" of
  `launcher/docs/skill-discovery-design-evidence.md`.
- The producer is `hook-form-k80`. Its committed design, the hook-checks
  brief, and the cited writing-sitting decisions remain the contract.
- `hook-form-adapters-k81` consumes the design after this integration.

## Done when

- Each review finding is checked against the source and classified by the
  integration procedure.
- Any accepted repair is in the design and its affected references. Any
  accepted trade-off or rejected finding has its reason recorded.
- The design is coherent for the adapter implementation. If a finding
  needs substantial redesign or a new owner decision, the integration
  follows its procedure for that work.

## Notes

The review is findings only. This task owns each repair and its verification.
Read the review's commit rather than treating its findings as this task's
acceptance checklist.

## Decisions (running log)

**F1 is a real issue, and the design changes.** The session read the pinned
Gemini CLI source at `7059de51` again, as data. Gemini CLI keeps one hook
state for each prompt of the human. That state keeps the first request and
joins every response text, and a block resets neither. Each `AfterAgent`
payload of that prompt therefore holds the human's prompt as its `prompt`,
also after a block. When the correction calls a tool, the next payload also
has `stop_hook_active` `false`, so the design could not see the block.

**The repair finds each block in the transcript.** Gemini CLI records the
message of a block as the text of a new user record, and Ravel's line for a
reply opens that message. The turn starts at the newest user record whose text
opens with the event's `prompt`. Each later user record that opens with
Ravel's line is a block of that turn, and `texts` starts after the newest one.
Ravel keeps no state of its own, and each new prompt of the human moves the
start. This is the review's smallest correction, so it earns no producer step
and no second review round.

**When the transcript fails on Gemini CLI, no block acts.** Without the
transcript, Ravel cannot tell there whether a block already acted. A block
that Ravel allowed could then follow each correction that calls a tool, up to
the bound of 100 turns. Question 2 of the owner says that no skill can loop
on any harness, and the agreed design says that a broken part blocks nothing.
`afterBlock` is therefore `true` on Gemini CLI when Ravel cannot read the
transcript or find the start of the turn. This applies two agreed decisions,
so it needs no new decision of the owner.

**The term "Turn" contradicted the limit.** The glossary and the spec let the
message of a block open a new turn. The limit of one block in each turn then
allowed a block after each correction. The section "Blocks", the form record,
the views and the owner's restatement all keep the turn open across a block.
The repair states that meaning: a turn runs from a prompt of the human to an
end that no block holds. This is a contract stated unclearly, and the repair
of F1 depends on it.

**`reply` on Gemini CLI joins every text of the turn.** The same hook state
gives `AfterAgent` a response that joins each text since the human's prompt,
also across a block. The gap of the HTML comments already sends a handler to
`reply` for every text. The table of sources now states that fact.

**F2 is a real issue, and the contract changes.** The three adapter sections
said that only the event after a tool has a matcher. The Gemini CLI section
also gave a skill with only a `question` handler no hook. Both statements
contradict the table of native events and the adapter cases. The sections now
name the matcher of the event before a tool, and the rule of an empty
`hooks.json` counts `question`. Each adapter case adds a skill whose only
handler is `question`.

**The other assessments need no change.** The review's table of the other
stated doubts adds no finding. Two of its rows lead back to F1 and F2. Each
other row names a gap or a choice that the owner's agreement already covers,
so each is a visible trade-off.
