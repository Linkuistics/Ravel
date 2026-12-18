# codex-child-settlement-k258

## Goal

Check the final parent reply with late and cancelled Codex delegates.
Record the combined direct Codex verdict before packaging.

## Context

Use the direct Codex conditions in the root brief and the preceding
turn trial. See the pending child cases in the
[skill discovery specification](../launcher/docs/specs/skill-discovery.md#one-correction-per-turn).

## Done when

- Hold the first parent stop through a late child and its notification.
  Check earlier and later parent texts together. Cancel a child and
  require the final parent check even without a wake. Require one child
  reply per completion and none for cancellation. Check duplicate and
  late reports. Repeat in correction with a false native flag. No
  second block acts. Interruption ends the turn without a reply.
- Check normal session permissions alongside the trial. Check cleanup
  on success, setup failure, timeout, cancellation and interruption.
- Exercise offline faults and approved live cases. Reconcile the
  combined evidence against every Lua trial row. Record each limitation
  and keep missing behaviour live under the root conditions.

## Open requirements from codex-delegate-history-k260

Include the [child subscription evidence](../launcher/docs/skill-discovery-design-evidence.md#child-histories-on-chatgpt)
in the combined verdict. Keep fresh child start context and the
auditor's post-summary selection open. Codex 0.172.0 skips the
callback that would deliver them. Require independently observable
assignment contents to establish unassisted recovery. A repeat must
allow the mandated record reread after compaction, observe the
parent as well as both children and obtain new approval for
subscription use and private tracing. Bring unresolved gaps to the
owner before any change to the standard or packaging.

## Open requirements from codex-pending-write-k261

Include the [pending write results](../launcher/docs/skill-discovery-design-evidence.md#pending-writes-on-chatgpt)
in the combined verdict. Codex 0.172.0 sent the tool output and
joined writing feedback to the summary, then omitted both from the
ordinary continuation. The encrypted summary cannot prove exact
retention. Keep both gaps open. Before packaging, bring them to
the owner alongside the child gaps. A repair must pass the control
and the single-summary case, including the mandatory record read.
A subscription repeat needs new approval for usage and private tracing.

## Open requirements from codex-turn-settlement-k257

Include the [turn evidence](../launcher/docs/skill-discovery-design-evidence.md#turn-settlement-on-chatgpt)
in the combined verdict. Keep admission during a pending reply check
open. Codex 0.172.0 queued the steer while the handler waited, then
recorded the block before taking the input. Neither acknowledgement
nor reserved order demonstrates work joining during the check.
Require evidence of admission and a discarded verdict together.
Also distinguish the local summary that lost the correction
instruction from the ChatGPT run that retained it. Keep the
local limitation open. Bring the gaps to the owner before
changing the standard or packaging.
A subscription repeat needs fresh approval for usage and private tracing.

## Decisions (running log)

**Observe completion separately.** The command-line fixture supplies
the final parent stop itself. Exercise the pinned app-server with
a loopback responder first. Compare the parent completion, native
callbacks, applied handler objects and sender requests. Keep any
missing wake or final check visible. Use the existing private trial
wrapper and the writing rules. Ask separately for subscription use
and private tracing.

**Late reports.** The shared adapter fixture delivered four child
answers where it owed one. Closing the parent bypassed the check,
and the next input replaced its map. Keep a bounded record of
completed Codex child turns across parent inputs. A later assignment
to the same child has a different native turn ID and still owes an
answer. Record a cancellation before discarding its empty answer.

**First local timing runs.** The first fast response beat child
startup. With a delay before the parent answer, both child starts
preceded Stop. In each case the app-server completed the parent
before the child. It sent a completion activity later with no
second parent stop. The next human input has a different turn ID.
Use that identity to prevent a stranded correction from consuming
the next allowance. Cancellation via interrupt_agent recorded an
interrupted SubAgentActivity in the parent rollout, without any
SubagentStop. Check that record against the parent thread and turn
and the pending child before releasing it. A tool call alone does
not prove cancellation.

**Cancellation before and after Stop.** Keep the two separate.
The repaired adapter gave Silver its check and preserved the
correction allowance on an interrupted activity in the parent.
The app-server also accepted turn/interrupt addressed to the child
after parent completion. It reported the child as interrupted
without another parent check. Repeat each case in correction.
The local responder matched all 27 request bodies. The eight
failed checks belong to the four cases in which the parent
finished while a child was active. Do not substitute a trial
client prompt for a wake or turn an early stop into a correction.

**Combined verdict.** Keep direct Codex short of acceptance. The
late answer reached the child handler once but the pinned server
had already completed the parent. Cancelling a child after parent
completion also left no final check. The controlled client cannot
demonstrate a human choosing an answer. Keep the earlier history,
access and input gaps alongside these in the
[direct verdict](../launcher/docs/skill-discovery-design-evidence.md#direct-codex-verdict).
Neither a local reproduction nor any earlier permission authorises
another subscription launch.

**Evidence controls.** A separate offline app-server retained
on-request approval and workspace write before, during and after
the trial. The modes and SHA-256 digests of the control config,
owner Codex config and Ravel settings stayed fixed. A scratch
copy of the recorded local case rejected thirteen separate changes
to the permission, prompt, answer, reply, block, interrupt, activity,
provider and selection evidence. The original local run files, Codex
Python sources and fault script matched their SHA-256 digests after
the check.

**Subscription approval.** The owner approved one direct Codex
0.172.0 ChatGPT trial at medium effort with gpt-6.3-astra and
at most one targeted retry. The approval covers private request
tracing outside the repository in an isolated home without API keys.

**Replay the one launch.** All seven input steps finished. The
original grader counted progress updates as final answers and
required a response even where the client or parent interrupted
the child during inference. In a private copy, the first check
rejected a valid cancellation with a progress update. Match final
answers to Stop and compare all visible phases with handler texts
on the two sides of the native hook prompt. Allow a cancelled
request only at the end of the interrupted child's own history.
Keep every request in the sender comparison. Regrade the saved
evidence without a subscription retry.

**Targeted retry.** The first client waited for parent completion
before cancelling. That design could only demonstrate a late
interruption. The revised client sends the interrupt on the first
unblocked Stop, without waiting for turn completion. It records
how much of the stream the reader had already seen. Two offline
rehearsals reproduced the same failure order. Use the approved
retry to compare this trigger under subscription timing. Use the
same plan and built Ravel with the revised trial scripts in a
private copy so the ongoing full check has fixed inputs. This
exhausts the two approved launches.

**Version guard.** The private copy first resolved 0.177.4 because
the outer shell expanded PATH before mise. The guard stopped it at
setup, before a launch or request. Use the project PATH from inside
mise. Only the actual retry consumes the second launch.

**Placement.** The trial established a completion failure in the
pinned app-server and fixed the adapter's replay and cancellation
handling. Keep the outstanding acceptance work in the flat sibling
`codex-settlement-verification-k262` before packaging. It shares the
root trial conditions. It must establish a supported way to hold
completion and bring the remaining limits to the owner. This trial
records the failed cases without changing the standard.

**Subscription result.** The targeted retry used pinned Codex.
The reader had seen the early stop when the client sent each
interrupt. In both cases the completion of the parent preceded
the acknowledgement and the interrupted child. The two late
answers also came after parent completion. The same eight checks
failed in both traces on replay. The parent-initiated cancellations
and interruption of the parent passed. Neither run showed a false
flag in correction. The client order does not establish when the
server took the interrupt. Keep this limit distinct from the
command-line fixture and from an actual terminal.

**Local race.** A repeat failed the local assertion that the parent
always finished first. Three retained local runs showed the child
interrupted after the early Stop but before parent completion in
the first client cancellation. The order reversed in correction.
Neither order led to a final check. Require the exact failed checks
and the early parent end for both late answers. Record which side
finished first for the client cancellations.

**Verification.** Root shared hooks passed for all three adapters.
The root regression screen passed before and after the trial client
update. The launcher check passed on the adapter and initial trial
scripts, including 550 tests without Rhai and 954 with the default
build (30 and 49 skipped respectively). SHA-256 digests matched
before and after for 468 files covering launcher crates, scripts,
Cargo settings and manifests, toolchain, task and mise files, the
communication plugin and the regression screen. The account-free
turn and delegate rehearsals reproduced their earlier gaps.

The four revised Python files were checked separately while that
suite ran. The isolated build passed the Codex fake suite and
local trial. Its inputs matched the working tree after copying the
four files back, excluding the project mise file which supplied
the tools from the working tree. Only the local timing assertion
and its diagnostic changed after that. Four final account-free
runs matched 27 requests each and reproduced the same eight
unmet checks across both cancellation orders. The launcher inputs
kept their digests. Ruff, Pyright and the child fault controls
passed. Regrading both private launches and the retained loopback
case left the same eight checks unmet in each. Original reports
and Python sources kept their digests. The combined verdict
covers all ten trial rows. The trial changes no acceptance rule.
