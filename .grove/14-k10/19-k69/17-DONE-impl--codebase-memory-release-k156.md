# codebase-memory-release-k156

## Goal

Check `using-codebase-memory` against the installed release of
`codebase-memory-mcp`, as the owner approved in the engineering sitting.

## Context

- The proposal "Check the behaviour notes against the current release" in
  `skills/engineering/docs/semantics/proposals.md`, and the owner's decision
  in the running log of `engineering-decisions-k92`.
- The skill in `skills/engineering/plugins/engineering/craft/using-codebase-memory/`,
  and its record in `skills/engineering/docs/semantics/`.
- On 6 December 2026 the installed release was 0.10.6. Its list of tools had
  a fifteenth tool, `check_index_coverage`.

## Done when

- Each rule of `SKILL.md` and `references/reading-the-graph.md` holds for the
  installed release, and both notes name that release.
- The list of tools, each changed rule and the values of the examples match
  that release.
- "Invoking the CLI" names a source of the parameter names that a shell can
  reach. If the release has none, the text says so, and it gives the agent a
  next step.
- The record of intended semantics describes the new text, and the folder's
  checks pass.
- As the last act of the work, the task cuts a `review-impl` of its changes
  with `leaf-insert` on the next sibling entry.

## Notes

- The check needs the program installed and an indexed codebase.
- The regression screen does not test this skill.

## Decisions (running log)

**The check measures a frozen export, not a live index.** This is the
session's method. The old counts came from TestAnyware, which had about
23,000 nodes. The session exported TestAnyware commit `c708bebc` to its
scratch directory with `git archive`. It indexed the export with 0.10.6 in
the default mode as `cbm-check-testanyware-c708beb`, with 23,580 nodes.

The SHA-256 digest of the export was the same before and after the
measurements. The session deletes each scratch project at the end.

**The program itself is the source of each fact.** This is the session's
method. Each rule was tested with a real call on 6 December 2026. The
session also read `--help`, the help of each tool, and the MCP schemas that
the server returns to a `tools/list` request. The help of each tool and the
MCP schemas name the same parameters for all fifteen tools.

**The help of each tool is the shell's source of parameter names.** This is
the session's judgement. `codebase-memory-mcp cli <tool> --help` lists every
parameter, marks the required ones and exits 0. It closes the gap of
question 14 without a next step for a missing source. The text names one
limit: `format` works on `query_graph` and `search_code`, but no help lists
it there.

**Scripts send their JSON on stdin.** This is the session's judgement. Release
`0.10.6` warns that a JSON argument on the command line is deprecated, and
it names flags, `--args-file` and stdin instead. The flag form fails loudly
on a misspelt name. But it ignores a bad value silently, and `query_graph`
refuses `--format` there.

So the wrapper `cm` keeps its call form and sends the JSON on stdin. The rule
on `jq -n` stays, because stdin has the same silent replacement.

**A misspelt parameter name is a new silent failure.** This is the session's
judgement. In each JSON form, the program ignores a parameter name that it
does not know. A call with `name_patern` returned all 23,580 nodes. The skill
now tells the agent to take each name from the help of the tool.

**Each rule that no longer holds changes, and its reason changes with it.**
This is the session's judgement. Two rules lose their reason: `--json` now
exits 1 on failure, and an inline property map no longer caps a traversal.
The skill still forbids `--json`, for the second parse that it needs. It
keeps `WHERE` as the form that works on 0.8.1 and on 0.10.6, and it says so.

**The test filter of `trace_path` stays unexplained.** This is the session's
finding. On the measured codebase, the default dropped callers that are not
tests. For `tpm.decide`, it reported 0 callers, and `include_tests: true`
reported 8, with two ordinary functions among them. A small Python
repository did not show the fault. The session did not find the cause, so
the skill states the measurement and a cross-check, and it names no cause.
