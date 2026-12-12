# Documents and questions are gated, and replies are measured and sent back

The always-on layer of `writing-in-controlled-english` treats a document, a question
and a reply differently. The owner decided each of the four hooks below in the
writing sitting of 4 December 2026.

- **The document gate.** After each write of a prose document, a hook checks the
  whole file. It gives the findings to the model beside the result of the tool.
  The model fixes them, or marks a justified departure, before it finishes.
- **The check on diagram labels.** The gate also reads the text in the boxes and
  on the arrows of a D2 or Mermaid source. It reports each task handle and
  option code there, whatever the level of `coded-reference`. A symbol and a
  code span do not count.
- **The question check.** Before the harness shows a question dialog to the
  human, a hook reads the question, its header, its options and their previews.
  One task handle or one option code refuses the question, with the findings.
  The model then asks again in plain words. A symbol and a code span do not
  count, so a preview can still show a configuration example.
- **Every text of a turn, and the blocked stop.** After a turn, a hook scores
  each text that the model showed the human in that turn, also a text before a
  tool call. Each text gets its own record in the reply log. Task handles,
  option codes and symbols count at the stop, and a code span counts from its
  second appearance in the turn. With 3 or more over all the texts of the turn,
  the hook holds the end of the turn and returns its findings. The model then
  sends a plain correction at once. The stop holds at most once in each turn.

The document gate and the check on diagram labels use the quiet channel, not a
block. On every harness the write stays on disk whatever the hook returns. The
blocking channels show the human an error, or tell the model that the write
failed. Added context gives the same findings with no failure and no extra
turn ([harness survey](../research/harness-hooks-a.md), findings 6 and 7).

The question check and the blocked stop act on coded references alone. The
checker finds `passive-voice` by word shape, not by grammar, so a block on it
would act on false alarms.

## The series of the reply log

Version 2 of the reply log starts with these hooks. It writes one record for
each text of a turn. The record of the last text carries `last`, so an
analysis can follow the old series through the marked records alone. Each
record says whether a block came before it.

The blocked stop acts on the writing itself. So the series before and after
the change do not measure the same thing, also through the marked records. The
owner accepted that cost on 29 November 2026, when the corpus review took on all
of Linkuistics/Ravel#8.

## Considered options

- **Gate replies too.** Accepted, in the form of the blocked stop. Issue 8
  showed that a scored problem must reach the model during the session. A
  text is on screen before any check can run on it, so the block adds a second
  text, the correction. The limit of one block in each turn keeps the cost to
  one more message, also on Codex, which sets no limit of its own.
- **Score only the last text of a turn.** Rejected: in issue 8, the text that
  failed came before a tool call. No hook scored it.
- **Count every pattern in the question check.** Rejected by the owner. A
  symbol or a code span in a preview or a description is often a pointer to a
  file or a configuration example. Reopen if questions that reason with symbols
  reach the human.
- **Instruction only, with no checks.** Rejected: it leaves no evidence, and an
  instruction fades over a long session. Reopen if the experiment ends and the
  skill keeps only its instruction.
- **Block a document write that has findings.** Rejected for the reasons of the
  quiet channel above. Reopen if the log and field use show that the model
  ignores findings that it gets as added context.
