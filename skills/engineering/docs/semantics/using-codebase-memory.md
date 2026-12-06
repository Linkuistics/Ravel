# using-codebase-memory: intended semantics

This record states what the skill `using-codebase-memory` makes an agent do,
what it forbids the agent, and what it leaves the agent free to do. The agent
is any session that queries a graph of a codebase through the program
`codebase-memory-mcp`. A review compares each cleanup of the skill with this
record. A change that would make the record false is substantive, and the
owner decides it.

The record states the rules of the text after the application
`engineering-changes-k93`. That text comes from the original, the snapshot
that the section "Sources" names. The cleanup of `project-tools-k91`
converted the two files by the writing rules. Then it added an opening and
plain statements of the tools and terms, and it replaced some words with more
explicit ones. The section "Names that changed" lists them. The cleanup
changed no rule.

The owner then approved two changes for this skill. The section "Changes
that the owner approved" states them. The owner also approved a check of the
skill against the installed release, in a later task.

## Sources

- **The original text.** The snapshot commit `9d1911bf` on `main` holds it, at
  `packs/engineering/plugins/engineering/craft/using-codebase-memory/`. The
  directory holds `SKILL.md` and `references/reading-the-graph.md`. That
  commit holds the trunk of the EngineeringSkills repository at commit
  `55aff4acbd58c9d27837d3496bb97b08b216b258`, unchanged.
- **Grove.** The skill came from
  `plugins/linkuistics/skills/using-codebase-memory/` in Grove commit
  `d65914d57015d88924edf5dc9d22df467ff82264`. The pack's `README.md` names
  that commit.
- **Upstream.** The skill adapts no upstream text.
  `plugins/engineering/PROVENANCE.md` says that it had no section in Grove's
  provenance file, and it has none there.
- **Changes before the application.** The move from `packs/` to `skills/`
  renamed the files and changed no byte. Then `project-tools-k91` converted
  the files and cleaned them up, and `project-tools-k154` integrated its
  review.
- **Dependencies.** The skill describes `codebase-memory-mcp` 0.8.1. Its
  scripts need Bash and `jq`. It names Claude Code's tool `ToolSearch`, the
  setting `ENABLE_TOOL_SEARCH`, the server flag `alwaysLoad` and a page of
  Claude Code's documentation on tool search. It names Grep as the fallback.

## Purpose and when the skill applies

The skill makes an agent query a knowledge graph of a codebase through the
command line of `codebase-memory-mcp`. It also makes the agent detect the silent
failure modes that make a well-formed answer wrong. The skill names the
failure that it exists to prevent: a report of "no results found" from an
index that was never built.

The agent applies the skill to find symbols by pattern, or to trace callers
or callees. It applies it to assess the direct and indirect effects of a
change. It applies
it also to find dead code or symbols with many callers, or to compose several
graph queries into one answer. It applies it in a harness that has no MCP
too. The description in the front matter says the same, and it names the
four main tools.

## What the skill makes the agent do

### In `SKILL.md`

- **It reads the reference file first.** It reads
  `references/reading-the-graph.md` before it treats any output as an answer
  about the codebase.
- **It chooses the surface.** When the MCP graph tools are available, it
  prefers them for single queries. It uses the CLI to compose or batch calls,
  or when those tools are not available.
- **It loads deferred tools in Claude Code.** In Claude Code, an absent
  `mcp__codebase-memory-mcp__*` tool means "not yet loaded", not "server not
  running". The agent loads the tools that it needs with `ToolSearch` first.
  Three conditions put the tools in the base list instead:
  `ENABLE_TOOL_SEARCH=false`, an unsupported endpoint and a server marked
  `alwaysLoad`.
- **It calls the CLI in one form.** The form is
  `codebase-memory-mcp cli <tool> '<json>'`. There is no help for each tool,
  and `cli --help` fails. Where the MCP tool schemas are reachable, the agent
  reads the parameter names there.
- **It skips the flag `--json`.** That flag wraps the payload in an MCP
  envelope, and it returns exit `0` even on failure.
- **It passes `project` on every call.** The CLI does not infer it from the
  working directory. The agent lists the names with `list_projects`. The two
  exceptions are `list_projects`, which takes no arguments, and
  `index_repository`, which takes `repo_path`.
- **It builds an interpolated argument with `jq -n`.** A JSON argument that
  does not parse becomes an empty argument set. The error then reports a
  missing `project`, as an unknown project does.
- **It guards every call.** It sets `set -o pipefail`, and it calls each tool
  through the wrapper `cm`, which the skill gives in full. On failure, `cm`
  prints the error and returns 1.
- **It reads stderr.** For an unknown project, stderr carries `hint` and the
  full `available_projects` list. The agent uses a blanket `2>/dev/null` only
  after it knows that a call works, and never inside a loop. In a loop, it
  calls every tool through `cm`.
- **It handles an unindexed project.** When `list_projects` does not name the
  repository, the agent either indexes it or falls back to Grep. It says which
  of the two it did. The skill's example indexes in the mode `fast`.
- **It checks the excluded directories.** The mode `fast` names the
  directories that it dropped under `excluded`. The agent checks them before
  it concludes that a symbol is absent. When `.excluded.dirs` yields `null`,
  nothing was excluded.
- **It checks the rules again on a newer build.** The behaviour was checked
  against 0.8.1. On a newer build, the agent checks the stream and truncation
  rules again before it trusts a script to them.

### In `references/reading-the-graph.md`

- **It reads the note of `ingest_traces`.** The tool accepts a payload and
  does not change the graph in 0.8.1. Its `status: "accepted"` alone reads
  like success.
- **It spells the mode of `index_repository` exactly.** The modes are `full`,
  the default, `moderate`, `fast` and `cross-repo-intelligence`. The last
  requires `target_projects`, and `["*"]` means all. An unrecognised mode
  silently runs as `full`.
- **It uses `query` alone, or not at all.** In `search_graph`, `query`
  silently overrides `name_pattern`, `qn_pattern`, `semantic_query`, `label`,
  `file_pattern`, `min_degree` and `max_degree`. The other selectors and
  filters intersect as expected.
- **It pages a truncated result.** `search_graph` returns at most `limit`
  rows, by default 200. The agent reads `total` and `has_more`. It pages with
  `offset` until `has_more` is false, or it moves the question into
  `query_graph`.
- **It reads 100 callers as "100 or more".** `trace_path` has a hard cap of
  100 and ignores `limit` and `max_results`. When the exact set matters, the
  agent counts it in Cypher.
- **It finds high fan-in with Cypher.** `min_degree` filters on the total of
  in-degree and out-degree. `relationship` and `direction` do not make it
  directional. `in_degree` counts every edge type, not only `CALLS`.
- **It disambiguates a bare name.** A name that several symbols share
  resolves to none of them in `trace_path`. The agent checks `total` from
  `search_graph` first, and it passes the `qualified_name`.
- **It knows two defaults of `trace_path`.** `include_tests` is false, so
  callers in test files drop out. The response key is `callers` for
  `inbound` and `callees` for `outbound`.
- **It pushes counting, sorting and a global top-N into `query_graph`.** It
  groups by `qualified_name`, not by `name`. The response is
  `{columns, rows, total}`.
- **It always filters with `WHERE`.** An inline property map in the pattern
  silently caps any traversal from that node at 10 rows.
- **It composes across tools in Bash.** It uses Bash to run a second tool on
  each result of the first. It calls each tool through `cm`, never with a
  blanket `2>/dev/null`. The file gives two examples: disambiguate, then
  trace, and rank in Cypher, then get each source.

## What the skill forbids

- The agent does not treat any output as an answer before it reads the
  reference file.
- It does not report "no results found" from an index that was never built.
- It does not use the flag `--json` of the CLI.
- It does not call a tool without `project`, except the two exceptions.
- It does not build an interpolated JSON argument by hand.
- It does not pipe a bare call into `jq` without the guard.
- It does not discard stderr with a blanket `2>/dev/null` before it knows
  that the call works. In a loop, it never uses one.
- It does not send `query` with another selector or filter.
- It does not sort or aggregate a truncated page client-side.
- It does not read a `trace_path` count of 100 as exact.
- It does not use `min_degree` to find high fan-in.
- It does not trust a bare name in `trace_path` without a check of `total`.
- It does not group a count by the bare `name`.
- It never pins a node with an inline property map.

## What the skill leaves the agent free to do

- The agent chooses between the MCP tools and the CLI, by the rule above.
- It chooses the mode of an index. The modes `full` and `moderate` index more
  and cost more.
- It chooses between an index and a fallback to Grep, and it says which.
- It sets `include_tests` and the direction of a trace.

## Reasons that the skill gives

- Each silent failure returns well-formed JSON and exit `0`, and it reads
  exactly like a smaller true answer.
- A call that fails outright is loud: empty stdout, an error on stderr and
  exit `1`.
- The envelope of `--json` moves the failure signal to `"isError": true`,
  where a shell `if` does not see it.
- A bare `| jq` reports its own exit `0` after a failed call. In a loop, the
  failure becomes one fewer row of a plausible answer.
- The CLI reaches every harness that has a shell, and one question becomes
  one script.
- A sort of 200 rows out of 2460 answers a question about an arbitrary 8% of
  the matches.
- The inline property map and `WHERE` agree whenever the true result is under
  10. So the map passes every small test case, and it is wrong on every large
  one.

## Changes that the owner approved

The owner approved two changes on 6 December 2026, in the sitting
`engineering-decisions-k92`. Its running log holds each decision in the
owner's words and the full text of each approved change.

- **A loop never discards error output.** `SKILL.md` allowed a blanket
  `2>/dev/null` once a call was known to work. The reference file forbade one
  in a loop. Now `SKILL.md` forbids one inside a loop too, and it tells the
  agent to call every tool in a loop through `cm`. So both files agree.
- **A plain description.** The description in the front matter now says
  what each tool does, and it keeps the tool names. The original said "make
  its output lie", "blast radius" and "hunt dead code or high fan-in". The
  sitting wrote the sentence on "the direct and indirect effects of a
  change", so that the description keeps the indirect effects that "blast
  radius" stressed.

The approved description keeps two findings of the writing checker. It has
seven sentences, and the sentence on effects has 22 words. No marker can
accept a finding in front matter, and no project task runs the checker on a
description. The words are the owner's, so they stay.

## Names that changed

The cleanup replaced these words with more explicit words, by the owner's
rule on explicit words. Each pair names the same thing.

| Original name | Name now | Where |
|---|---|---|
| "a round-trip per call" | "one turn of the conversation for each call" | `SKILL.md`, the opening |
| "Behaviour verified against" | "The behaviour was checked against" | Both files |
| "Re-check" | "check … again" | `SKILL.md`, the version note |
| "guard for it as below" | "Guard for it as "Guard every call" below shows" | `SKILL.md` |
| "the two truncation caps" | "the two truncation caps, of `search_graph` and of `trace_path`" | `SKILL.md` |
| "Two lines fix it for a whole script" | "Two additions fix this for a whole script: `set -o pipefail`, and a wrapper function `cm` for every call" | `SKILL.md` |
| "fall back to Grep" | "fall back to a text search with Grep" | `SKILL.md` |
| "Reading the graph without being lied to" | "Reading graph answers that can mislead" | The title of the reference file |
| "This file is what stands between a well-formed response and a wrong answer" | "This file shows how a well-formed response can still give a wrong answer, and how to detect each case" | The reference file |
| "the workhorse" | "the main search tool" | The table of tools |
| "does **not** currently change the graph" | "In version 0.8.1, … does **not** change the graph" | `ingest_traces` |
| "gates on" | "filters on" | "Degree filters are not directional" |
| "the fixture" and "a 23k-node graph" | "the measured codebase" | The reference file |
| "the silent-failure trap" | "a silent failure" | "Compose across tools, not within one" |
| "Bash earns its place for the shape Cypher cannot reach" | "Bash serves the one shape of question that Cypher cannot express" | The same section |
| "fanning a second tool over the first tool's results" | "running a second tool on each result of the first tool" | The same section |
| "Disambiguate, then trace — the two-step" | "First find each symbol that has the name, then trace each one. These two steps" | The same section |
| "pull each hit's source" | "get the source of each hit" | The same section |

The cleanup also added these explanations:

- An opening that says what the skill makes the agent do, and when it
  applies.
- A statement of a knowledge graph, of MCP, of a harness and of a CLI.
- A statement of Cypher, of BM25 and of vector search.
- A statement of degree, in-degree and out-degree, and of high fan-in.
- A statement that the counts come from one measured codebase of about
  23,000 nodes.
- A statement that `ToolSearch` is Claude Code's tool.

The cleanup kept the names of the tools, parameters and fields, because the
agent types them.

## Open points

The owner's decisions closed two open points of the cleanup: the two rules
for a blanket `2>/dev/null`, and the old words of the description. Three
points stay.

- **The installed release is newer.** On 6 December 2026, the installed
  `codebase-memory-mcp` was 0.10.6. That session's tool list showed a
  fifteenth tool, `check_index_coverage`. The skill states the behaviour of
  0.8.1, and it tells the agent to check its rules again on a newer build.
  The owner approved a check in a new task, `codebase-memory-release-k156`.
  That task checks each rule of both files against the installed release.
- **The facts about Claude Code.** The skill says that Claude Code defers MCP
  tools by default, and it names three conditions that load them at once. The
  cleanup did not read Claude Code's documentation, so it did not check those
  facts.
- **Parameter names without the schemas.** The skill tells the agent to read
  the parameter names from the MCP tool schemas where it can reach them. It
  does not say where to find them otherwise. The task
  `codebase-memory-release-k156` finds a source of the parameter names that
  a shell can reach, or it gives the agent a next step.

## Pinned wording and other documents

The folder's conformance manifest pins no phrase of this skill, and no check
of the folder reads it. No document of this repository links an anchor of
either file.
