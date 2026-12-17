# codex-file-events-k254

## Goal

Prove that real Codex edits reach the shipped writing checker and
preserve the tool result.

## Context

The existing Codex trial selects read-only access and synthetic rules.
The pack test constructs the event. Neither exercises a successful
patch. See the direct Codex conditions in the root brief and the
[Claude file trial](../launcher/docs/skill-discovery-design-evidence.md#direct-claude-code-file-trial)
for the checker's temporary directory exclusions.

## Done when

- Add a disposable writable project and apply the communication pack
  alongside a probe. Check a successful patch, its destination paths,
  moves and multiple files. Toggle the writing switch between edits.
  Require the expected findings and no false event on a failed edit.
- Compare native input and portable events. Check the context and
  original result on the next request, after a tool and on a new turn.
  Use fresh markers. Check a denied write outside the grant.
- Run the offline faults and approved live cases. Record results and
  outstanding gaps under the root conditions. The history trial owns
  compaction while a write is pending.
