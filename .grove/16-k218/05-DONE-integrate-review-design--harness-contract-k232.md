# harness-contract-k232

**Integrates:** harness-contract-k231

## Goal

Triage the findings of the review of the harness contract. Apply the findings
that meet the agreed acceptance and material-risk threshold. Finish before
the Gemini CLI removal and the OpenCode adapter build on the contract.

## Context

- Read the findings from the commit of `harness-contract-k231`. They are in
  `launcher/docs/design/harness-contract-review.md`. Its locations refer to
  the reviewed commit `c5e5911e`, so check each against the current tree.
- The producer is `harness-contract-k221`. Its committed design, its `Done
  when` list, the root brief and the owner's decisions in its running log
  remain the contract.
- `gemini-cli-removal-k222`, `opencode-adapter-k225` and
  `opencode-trial-k229` consume the contract after this integration.

## Done when

- Each review finding is checked against the source and classified by the
  integration procedure.
- Any accepted change is in the specifications, the decision records, the
  views and the affected briefs. Any accepted trade-off or rejected finding
  has its reason recorded.
- The contract gives the adapter and trial leaves one choice wherever the
  review found two. A finding that needs substantial redesign or an owner
  decision follows the integration procedure for that work.

## Notes

The review is findings only. This task owns each change and its
verification. Read the review's commit rather than treating its findings as
the acceptance list of this task. Ask the owner for a decision only where the
procedure requires it. Ask for the choice and the owner's own sentence
together, as the root brief states.

## Decisions (running log)

**F1 and F2 — unclear contract.** I read the findings in `aeabd21b`.
The OpenCode probe recorded a parent idle before the child answered and
a second idle after notification.

The runner can take more input before it finishes. Keep the
originating turn open through child work, including
the last cancellation and any wake it causes. Require a parent check
even when cancellation adds no text. An adapter that misses that check
fails the trial. The review's example for Claude Code remains a test
case without evidence for the pinned version.

A human input that the model uses before settlement steers the open
turn. It runs its prompt handlers but keeps the same correction limit
and text boundary. An input that waits until settlement opens a new
turn. This resolves the conflicting reset rules and keeps the owner's
limit even across a tool call, summary or child notification.

**F9 — unclear contract.** The experiment recorded the marker on
the request after a write. It did not measure retention.

Give each agent one context entry per event in its own history.
Keep the entry while that part of history remains.
Across compaction preserve the
selection, fresh session context and any result still due on its first
request. Test retention separately from handler counts.

**F10 — real contradictions and minor wording defects.** The generic
requirement also forbade the host to build arguments for a decision.
Limit that promise to explicit runs. Keep the common fields and
explain the service in an OpenCode model ID. The two live direct
trials still assumed five programs. Use the shared contract there.

The checker reproduced all five hard findings in the account evidence.
The preparatory change repaired those and the existing prose in the
affected specifications and briefs.

**F3 — real risk and a trade-off.** The credentials requirement
explicitly preserves an inherited API key. The Claude Code wrapper
example needs that behaviour. The substitute service saw a title
request on another model. Neither fact identifies the actual bill.

Keep credentials and auxiliary settings under the owner's control.
Report relevant names present and the risk of extra requests, even
without skills. Check every account separately. This preserves the
owner's API routes and subscription preference. No change of billing
authority needs agreement here.

**F7 — unclear contract.** The Claude Agent evidence places the
request in Claude Code, outside OpenCode's HTTP hooks. Hold work on
observable setup and delivery errors. Require independent evidence
of receipt, effective settings and billing in the trial. Where that
evidence is missing, leave the corresponding claim open.

**F8 — incomplete handoff.** The owner expressed willingness to
compare Pi if it works better. The accepted summary makes comparison
necessary on failure. It does not require a second trial after success.

Even after success, put the experimental dependency and a possible Pi
comparison to the owner with the results. Keep both direct routes.
That decision needs the trial evidence and belongs in the agreed
discussion after the trial.

**F4 — real gap.** The Lua script cannot name paths that Ravel
captures later. An OpenCode project permission alone misses the record
and snapshots. Require read access to the exact delivery paths for each
agent. A denial takes precedence. Test denied neighbours and access
after compaction without human help.

**F5 — real leak between jobs.** The current scrub in `run.rs` covers
the launch controls and skill variables. The proposed OpenCode layer
would remain in the caller environment.

Mark only Ravel's generated layer. Strip it before a nested
evaluation and each child launch.
Leave an unmarked owner value intact. Refuse a conflicting overlay
because replacing it could lose an owner restriction.

**F6 — real risk and a trade-off.** The headless probe read a file.
The current Lua worker passes the route arguments, and the host runs
in the caller's directory. The existing confinement decision leaves
the sandbox to the owner and the harness.

Keep that boundary for each decision. Pass `ask.args` unchanged.
Require trust before project code loads. Give no automatic approval
or extra tool privileges.

Warn that untrusted input can direct a tool within existing grants,
even in preview. Test a denied write and a
deliberately permitted read. The prompt filter cannot stop either.

**Existing trial gaps.** The eight gaps in the review need evidence
from the adapter and trial tasks. They already own that work. I made
the cases explicit there and in the direct trials. The views describe
the same limits. No new test boundary or separate redesign is needed.

## Verification

I compared the reviewed text with the adapter and worker paths and
the recorded probes. I checked the extra cases against the owner's
requirements. The review stays as written in `aeabd21b`.

The prose checker found no hard errors. The strict glossary check
passed. Both view catalogues parsed. The local links on added lines
resolved to files, headings or diagram entries. The five exports
matched fresh renders byte for byte. The inspection diagram also
rendered.

I checked SHA-256 before and after each run. The prose check covered
the changed Markdown, its checker and the launcher mise file. The view
and glossary checks covered the diagram sources, exports, catalogues
and glossary. They included the Taskfile, mise file, prose scripts,
book word rules, Bun, Mermaid CLI and Chrome.

These checks cover the design. I ran no account trial or launcher
test suite. The adapter and trial tasks still need to prove behaviour
on each connection.
