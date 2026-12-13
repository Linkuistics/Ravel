# shared-hook-delivery-k238

## Goal

Demonstrate the shared delivery cases through real launcher commands
with stand-ins for all three adapters. Repair missing behaviour before
the trial driver uses it.

## Context

Use the generated plugin tests of opencode-events-k237 and the direct
adapter tests in launcher/crates/ravel/tests. Apply the skill discovery
specification, especially "Cases of Lua delivery and inspection" and
"One correction per turn". In src/skills/turn.rs the direct adapters
currently take afterBlock from the native flag alone and Claude Code
uses the latest human entry as a boundary. A false flag after a tool
or steering during correction can lose the allowance or earlier text.
The pack-wide check remains with five-harness-packs-k226.

## Done when

- Run the shared cases on all three adapters, with the same applied and
  available skills, real writing rules and off switch, resource, duplicate
  bare names, lost-event and duplicate controls. Keep the generic command
  as a control. Exercise native declarations through the public seam.
- Check the seven payloads, context through tools, turns, compaction and
  delegation, blocks and failure cases. Include earlier text after late
  or cancelled children, steering and queued input during correction, work
  joining during a verdict, recovery and a false stop flag after a tool.
  Keep inspections, permissions, trust and cleanup consistent.
- Run launcher checks offline. Keep any demonstrated vendor limit visible
  and retain the requirement pending an owner decision.

## Decisions (running log)

The direct hooks run as separate commands. Keep turn evidence in a
private directory for one launch, with the same lifetime and identity
checks as the server package. Two simultaneous launches can share the
same delivery record. That record cannot identify a turn or hold its
state. Exercise the commands from the generated settings and trust entries.

The new launches reproduced two failures. With a false native flag
after a tool, both hooks reported an unused allowance. Claude Code also
lost the first correction text at the steering input. Count admissions
since the opening or the block, and compare the admission generation
again after the handlers return. Holding a lock while running a handler
would prevent a prompt from invalidating the verdict.

Keep the launcher tests runnable on their own. A product task also runs
the same launches with the communication pack as a configured source.
The real hooks can then run beside the test recorder without changing
their files or copying the pack into the launcher.

Two equal replies can be distinct. The first duplicate control also
suppressed a correction that repeated the first reply verbatim.
Include the native transcript position when checking a duplicate stop.

Both direct stand-ins then exposed a premature block while a child
was active. Associate the reported child with the open parent turn.
Use a terminal child callback with no answer for the cancellation
case. Require another parent stop in the stand-in, including when
there is no more parent text. The actual delivery of those callbacks
on cancellation remains a question for the direct harness trials.

The lost-record test with a retained transcript recovered two older
answers as part of the new Claude Code reply. Treat loss of the
managed record separately from a known block. Report unknown texts
and a spent allowance rather than searching past a turn boundary.

Both direct adapters ran the write handler twice for a replayed
tool call. Keep digests of recent write IDs with the same job,
including the session and agent in each digest. Two calls can
write the same path. A callback with no destination supplies no
write evidence. Keep each distinct destination in tool order.

An incomplete JSON object let both direct adapters mistake steering
for a new turn. Decode a typed private record with required fields.
Enable derive on the launcher's existing Serde dependency. The same
locked version supplies the derive macros.

## Verification and limits

The product task `mise exec -- task check:shared-hooks` passed on
all three routes with the writing skill. Each launch checked the
handler records, both block reasons and the effect of turning the
writing rules off. The generic command refused before execution.
The direct tests run the commands in the generated settings. Mini's
stand-in loads the generated package. These checks caught duplicate
effects and discarded text before the repairs.

The offline `mise exec -C launcher -- task check` passed. The build
without Rhai passed 539 tests and skipped 30. The default workspace
passed 943 and skipped 49. Each shared test name and outcome matched
across those builds and the product run. SHA-256 matched before and
after for the regular files under launcher and the communication
plugin's craft directory, excluding target and .ruff_cache, plus the
root Taskfile.yml and mise.toml. Ruff also passed on direct.py.

The direct checks supply native transcripts, admission order, tool IDs
and successful write callbacks. Ravel remembers the last 1,024 write
IDs per job. A repeated write without a stable ID cannot be distinguished
from a fresh one by its path. The stand-ins cannot prove how the pinned
programs retain history across compaction, order admissions or wake a
parent after cancellation. A missing terminal child or parent callback
can leave the reply unchecked. Keep those requirements in the real
trials. No account was used and no vendor exception was accepted.
The failing launch cases tested the repairs directly. The outstanding
questions need native observations, so no additional review was cut.
