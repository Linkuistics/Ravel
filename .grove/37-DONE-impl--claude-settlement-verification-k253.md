# claude-settlement-verification-k253

## Goal

Verify the repaired Claude Code adapter under live timing before
packaging. Establish what the pinned program can actually do
when cancellation has no wake and when input arrives during a check.

## Context

Read the [combined verdict](../launcher/docs/skill-discovery-design-evidence.md#direct-claude-code-verdict)
and the child and input timing sections above it. The root brief
governs approval. No approved launch remains. Ask before another
real launch, including usage and private tracing. Keep reports private.

The [trial procedures](../launcher/docs/specs/skill-discovery.md#evidence-by-program)
use the terminal recorder. The command-line controls in
`launcher/crates/ravel/tests/support/direct.py` supply transcript
entries before callbacks. A real transcript can lag those callbacks.

## Done when

- Check when the child tool result and system origin become readable.
  Repeat the late child, correction and cancellation checks with approval.
  Compare each handler with its sender response and native stop.
  Require one child answer per completed agent, none on cancellation,
  one prompt per human input, ordered parent texts and one effective
  block per turn. Keep the correction spent across a false flag.
  Exercise cancellation in correction too. Check duplicate and late
  callbacks and rule out a reply after interruption.
- Establish a way to cancel without waking the parent. The stop
  shortcut in the child trial did wake it. Check that the earlier
  parent text alone reaches a final check even without a wake.
  If the program can end without that check, record the failure and
  keep it open. A constructed final callback does not prove it.
- Establish a path for admission before the first verdict before
  repeating the input case. Enter and send now both reached the
  sender too late. Check that work admitted before the verdict
  invalidates it and both texts reach the check with a fresh allowance.
  Repeat send now after a block. Require only the correction texts
  and a spent allowance despite a false native flag. Account for
  an interrupted request separately from its replacement.
- Test ordinary session permissions alongside the trial and cleanup
  after interruption. Check the unmatched summary event in the
  history trial against the rule for control messages. Use failing
  offline controls, repair defects and update the combined verdict.
  Keep unobserved delivery, request identity and charges distinct
  from verified results. Keep unmet requirements live.

## Notes

Preserve the [shared contract](../launcher/docs/specs/skill-discovery.md#lua-harness-trials).
If the pinned interface cannot provide an observation, document
the concrete limit before asking the owner how to proceed.

## Decisions (running log)

**Match stops to started agents.** The manual summary produced a
native stop with an empty agent type and no start. Its text reached
a delegate handler. The history grader dropped the extra event and
the pending write grader required it. Check the complete list of
handler events in both. Use the session and agent at start to
identify an answer. A named session can give an internal agent
a nonempty type. A real agent can return text that looks like a
summary. Exercise repeats after settlement and during the next turn.

**Trial limit, 18 December.** The owner answered “Approve up to five
launches and private tracing”. This covers Claude Code 2.1.322 with
Sonnet on the existing subscription, background delegates, an ordinary
session alongside the trial and targeted retries. Keep all tracing in
disposable test homes. Use no API keys. Keep reports private and
leave ordinary settings alone.

**Measure flush delay.** The child repeat used one launch and
the concurrent ordinary session used one. Three remain. On the
repeat both handbacks and all three system origins appeared after
the corresponding callbacks. The notification added an extra
prompt in each case. The first parent check had no list. The check
after cancellation included texts from the preceding correction.
The second child result became readable about 80 ms after its stop.
Wait briefly for the specific matching evidence when it can lag.
Keep human lookalikes, cancellations and missing evidence separate.

**Account for both cancellations.** The third launch repeats the
child case with a second cancellation during correction. Record
which control stopped each agent. Check the earlier and later
texts separately from each child report. The direct command-line
test with a delayed transcript failed before the wait and passed
with it. The wait has a 500 ms limit and checks for a changed file
size every 20 ms outside the turn lock.

**Separate the two writes.** On the third launch both child
answers reached the handlers. The prompt hooks waited 500 ms
and still saw no origin. For both handbacks and both cancellations
Claude wrote the origin after the hook returned. It wrote the
enqueue and dequeue while the hook was running. Check that pair
for the exact session and text before a user entry. A human
lookalike without a dequeue must still reach its handler. Use the
later system origin for the cancellation decision at Stop. The
individual stop key woke the parent too. Its notification names
the killed task by ID, unlike the stop-all shortcut.

**Fourth launch.** The child trial passed. Both cancellation
controls woke the parent, including the individual stop during
correction. A parent interruption during Read gave no further
request or reply. Reserve the last launch for send now after
a block. Use the sender's first correction request as the signal
to send, and compare it with the replacement. No supported
control has established earlier admission during Stop. Do not
repeat the unproductive first-verdict experiment.

**Opening check.** Launch five exhausted the allowance. In the
first check Claude flushed five session metadata records before
the enqueue. The check lost its block and the next list wrongly
included the opening text. A direct check with those records failed
at the missing block. Allow just those additional record types.
Keep rejecting evidence of a dequeue, admission or unknown work.
Another attempt in that session interrupted the correction request.
Keep the failed opening and the absent response visible.

**Use only the most recent queue pair.** A prompt that repeats
an earlier notice still belongs to the human when the latest
operation is an enqueue. The added case lost that prompt when
the reader skipped back to a preceding dequeue. Require both
IDs and examine only the two most recent session operations.

**Keep the observations separate.** In private copies of the
manual and automatic summary captures, removing only the extra
delegate reply turned each updated grade from failure to success.
The native summary stop remains. On the interrupted correction,
check the unindexed request body separately and compare its
predecessor, contexts and feedback with the replacement. Retain
a failed index check and the failed opening attempt. Two passes
rejected the same 107 changes to the child report and 31 to the
timing report after adding checks for missing callbacks.

**Replay before another live launch.** Two offline runs through
the rebuilt launcher checked Frost alone and issued the missing
block after the saved metadata and enqueue arrived. Both runs
suppressed the saved manual and automatic summary stops and their
duplicates. The fake supplied no sender evidence. A live repeat
still needs fresh owner approval.

**Two more launches.** The owner answered “I have insufficient
context to answer your first question.

Yes, you may use more launches.” The request covered up to two
more Sonnet launches under the same private tracing conditions.
Use one for the opening verdict and interrupted correction and one
for the automatic summary. The first answer leaves the acceptance
standard unsettled. Explain the risks of an unchecked parent reply
and a correction spent on an obsolete answer.

**Live opening repeat.** On the first additional launch the
opening metadata appeared about 83 ms after Stop. The block
stood. The interrupted correction and replacement shared the
preceding response, system instructions and feedback. Only the
replacement carried Gale. The check saw only its one text and
a spent allowance despite a false native flag. The sender index
alone failed. No response or identity for the interrupted body
can be inferred. Use the remaining launch for automatic compaction
at the previously measured eight percent threshold.

**Automatic summary repeat.** The second additional launch
used the remaining approval. The eight percent threshold triggered
automatic compaction. The summariser sent its native stop and no
delegate handler ran. All twelve checks passed, including one
copy of the pending write result and the correction's two texts.
The stream recorded success and the wrapper ended the program
after its 60-second grace.

**Live evidence on Claude Code 2.1.322.** The owner agreed to
accept the two offline checks for this version, retain both
behaviour rules and report the live cases as unproved. A known
failure still blocks packaging. Retry on upgrade or when a
supported way to trigger either order becomes available.

The owner's answer and restatement were “I agree, we cannot gate our delivery on requiring a change from Anthropic. The asynchrony is implicit and doesn't allow us to guarantee the ordering of events in the session relative to further async input from the user.”

**Verification boundary.** The launcher check passed with 550
tests without Rhai and 954 workspace tests. The root shared
hooks check passed all three with the writing pack. The before
and after digests matched for launcher crates, scripts, Cargo
and nextest configuration, manifests, lockfile, tool pins,
Taskfiles and the communication plugin. Traced runs also checked
the launcher binary, observation scripts and ordinary settings.
Two passes rejected the same 25 changes to the final timing
capture. Reinserting a summary reply failed the event and summary
checks. The six private reports contained no links. No launch
remains. Keep interrupted request identity, receipt and charges
unproved.
