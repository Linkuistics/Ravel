# claude-context-history-k248

## Goal

Check what Claude Code sends on the first request and through changes
of history, including work in two delegates.

## Context

The earlier main trial used fixed markers and one delegate. The
[write trial](../launcher/docs/skill-discovery-design-evidence.md#direct-claude-code-file-trial)
checks retention until the next turn. Use the shared direct trial
conditions in the root brief and the Lua harness trial table.

## Done when

- Compare the stream launch with preview and the intact caller
  prompt. Verify a second input and fresh context on startup, resume,
  clear and successful manual compaction. Distinguish admitted prompts
  from commands and the summary. Check one copy through tools and a
  later turn and no replay after summary.
- Observe two real delegates from their first requests through distinct
  starts and replies. Check isolation, selected instructions and the
  writing pack. Read the record, an available skill and its resource
  outside the project, including after compaction and in the children.
  Check denied neighbours and writes and that only applied hooks run.
- Add failing offline controls. Run the affected real cases and repair
  failures within the approval. Record outcomes beside the earlier
  evidence and carry the remaining launch count to the next trial.

## Notes

Use unique markers for each event. The pending write trial
`claude-pending-write-k250` owns automatic continuation and the write
and correction that cross compaction. The turn trial
`claude-turn-settlement-k249` owns the interactive preview comparison
and late and cancelled children.

## Decisions (running log)

**Measure history at the sender.** Keep the file trial as evidence
for write retention and the switch. Extend the opt-in stream trial
with fresh markers from each handler, two separate child assignments
and an evaluated preview. Compare the prepared text except for the
two delimiters' nonce. Use the shipped communication source and an
available skill with a hook that must stay silent. Check real reads
and denials through tool results. Keep account billing separate.

**Keep the modes distinct.** The existing stream wrapper sends the
first prompt on standard input and waits for a result before each
command. It can exercise manual compaction, clear and resume. It
cannot show terminal behaviour or put a summary between a write
and its next request. Test those paths separately. Preserve the
remaining allowance for the turn tests.

**History and resume, 17 December.** The stream trial used two
launches with Sonnet and private tracing. Five remain. Both previews
matched the actual arguments and caller bytes. The first index has
20 entries. The resume index has one. Keep the capture unchanged and
test the detailed checks on those private files. The two general
purpose agents have start and stop records. The summariser has a
stop alone, as in the November run. Report it separately.

**Check child answers at both ends.** The first mutation pass showed
that a changed response could pass when the stop and handler agreed.
Match each child assignment to its first request. Match the final
response to both the stop and the handler. The last child text is
absent from the stream. Follow its previous message ID in the sender
trace and verify the ID of the answer.

**Separate the two remaining timings.** The trace places the completed
write on the second request, long before the summary. Testing a write
still due needs a different driver that can trigger compaction during
a turn. Use one flat sibling for that interval, including the correction
that must survive it. The turn trial already needs a real terminal for
the question. Compare the interactive launch with preview there, in
the same two-input session. Both tests share the root conditions and
allowance. Neither needs a new parent or a duplicate subscription run.

## Verification

The [history evidence](../launcher/docs/skill-discovery-design-evidence.md#direct-claude-code-history-trial)
covers both previews, all 21 sender requests and the five admitted
inputs. The stream, hook records and saved child transcripts agree.
The response to the summary explains the extra stop. The disposable
project and delivery paths were gone after cleanup. The report had
mode 0700 and no links. Per-request billing stays unproved.

The final grader passed on the saved bodies. Two offline passes
rejected 127 and 19 altered copies. These included deletion and
duplication of every marker in each request, swapped child contexts,
a changed child response, replay after a summary, missing denials,
altered results and duplicate events. These executable controls
test the claim directly. A review of the same public text cannot
establish what reached each child. The trial changes no ordinary
launch or recorded design decision.

The launcher's `task check` passed. Without Rhai, 539 tests passed
and 30 were skipped. The workspace passed 943 and skipped 49.
The Claude trial task passed against the fakes. Ruff and Pyright
passed on both Python files. The new trial passages passed the
writing checker and their local links resolved.

The SHA-256 lists matched before and after the capture and checks
for the launcher crates, scripts, Cargo and nextest settings,
manifest, lockfile, tool pins, Taskfile and communication plugin.
The private capture, grader and writing instructions matched before
and after replay. Five approved launches remain. The two remaining
cases stay live under the root brief.
