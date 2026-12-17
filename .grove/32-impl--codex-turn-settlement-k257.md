# codex-turn-settlement-k257

## Goal

Check direct Codex question and reply blocks when input arrives
before a turn ends.

## Context

The existing Plan probe observes a denied question and a second
question at the client. Its correction uses no tool. Its client waits
for completion before sending new input. Apply the direct Codex
conditions and the [turn rule](../launcher/docs/specs/skill-discovery.md#one-correction-per-turn).

## Done when

- Reuse valid block evidence. Show denial before a visible question,
  receipt of the reason, an allowed revision and its answer. Check
  the writing rules and a probe requesting a block at each reply.
- Check ordered texts, one correction through a tool and compaction,
  and a new allowance only on the next turn. Exercise steering during
  correction and queued input separately. Check prompt counts, the
  spent allowance and the text boundary. Admit work before a verdict
  and after it takes effect. Check actual admission order.
- Exercise faults offline and record the approved live observations.
  The child trial owns the pending child cases.
