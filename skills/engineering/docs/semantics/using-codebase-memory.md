# using-codebase-memory: intended semantics

This record states what the skill `using-codebase-memory` makes an agent do,
what it forbids the agent, and what it leaves the agent free to do. The agent
is any session that queries a graph of a codebase through the program
`codebase-memory-mcp`. A review compares each cleanup of the skill with this
record. A change that would make the record false is substantive, and the
owner decides it.

The record states the rules of the text after the task
`codebase-memory-release-k162`. That text comes from the original, the snapshot
that the section "Sources" names. The cleanup of `project-tools-k91`
converted the two files by the writing rules. Then it added an opening and
plain statements of the tools and terms, and it replaced some words with more
explicit ones. The section "Names that changed" lists them. The cleanup
changed no rule.

The owner then approved two changes for this skill. The section "Changes
that the owner approved" states them. The owner also approved a check of the
skill against the installed release. The task `codebase-memory-release-k156`
checked both files against release 0.10.6, and it changed each rule that no
longer held. The section "Changes for release 0.10.6" states them.

The task `codebase-memory-release-k162` integrated the review of that check. The
section "Corrections after the review" states its changes.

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
  review. Then `engineering-changes-k93` applied the owner's two changes.
- **The check against the release.** `codebase-memory-release-k156` changed
  both files for release 0.10.6. Its running log holds its method and its
  decisions. `codebase-memory-release-k161` reviewed that change, and
  `codebase-memory-release-k162` integrated the review.
- **Dependencies.** The skill describes `codebase-memory-mcp` 0.10.6. Its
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
- **It sends the arguments as JSON on stdin.** The form is
  `printf '%s' '<json>' | codebase-memory-mcp cli <tool>`. The skill says
  that release 0.10.6 deprecates the JSON argument on the command line. It
  names flags and `--args-file` as the other forms, and it gives two silent
  failures of the flag form.
- **It takes the parameter names from the help of the tool.**
  `codebase-memory-mcp cli <tool> --help` lists the parameters, marks the
  required ones and exits `0`. The help writes flags with dashes, and the
  JSON names have underscores. The skill names one parameter that the help
  leaves out: `format` on `query_graph` and `search_code`.
- **It checks each parameter name.** The CLI ignores a JSON parameter that it
  does not know, silently. The agent checks each name against the help before
  a script relies on it.
- **It asks for JSON.** Six tools answer in rows of plain text by default. The
  agent passes `format:"json"` to each of them whenever a script reads the
  answer.
- **It skips the flag `--json`.** That flag wraps the payload in an MCP
  envelope, whose text needs a second parse. The flag adds no signal that a
  script needs.
- **It passes `project` on every call.** The CLI does not infer it from the
  working directory. The agent lists the names with `list_projects`. The two
  exceptions are `list_projects`, which takes no arguments, and
  `index_repository`, which takes `repo_path`.
- **It builds interpolated JSON with `jq -n`.** JSON that does not parse
  becomes an empty argument set. The error then says "missing required
  argument: project", as a call that forgot `project` does.
- **It guards every call.** It sets `set -o pipefail`, and it calls each tool
  through the wrapper `cm`, which the skill gives in full. `cm` sends its
  second argument on stdin. On failure, it prints the error and returns 1.
- **It uses the exit status as the failure signal.** Every call writes log
  lines to stderr, after a success too.
- **It reads stderr after a failure.** For an unknown project, stderr carries
  `hint` and the full `available_projects` list. The agent uses a blanket
  `2>/dev/null` only after it knows that a call works, and never inside a
  loop. In a loop, it calls every tool through `cm`.
- **It handles an unindexed project.** When `list_projects` does not name the
  repository, the agent either indexes it or falls back to Grep. It says which
  of the two it did. The skill's example indexes in the mode `fast`, with the
  JSON on stdin.
- **It reads the list of excluded directories in full.** Each mode can leave
  directories out, and it names them under `excluded`. The list
  `excluded.dirs` can be cut short, so the agent reads `excluded.count` and
  `excluded.truncated`. When `.excluded` yields `null`, nothing was excluded.
- **It checks coverage before it concludes that a symbol is absent.** It calls
  `check_index_coverage` with `paths`, a list of files, or `scopes`, a list of
  directory prefixes. An item of `paths` has a `status`, a `freshness` and a
  `recommended_action`. An item of `scopes` has a `status` and a list of
  `entries`, and no action. The agent pages the entries with `scope_offset`.
- **It finishes or qualifies an absence claim.** A path is covered only when
  its action is `use_graph_with_best_effort_caveat`. A scope is covered only
  when its status is `no_recorded_issue`. For each item that is not covered,
  the agent searches the source with Grep, or it indexes the project again
  and checks again. Until then, it reports the absence as unconfirmed and
  names the files that the graph does not cover. Full coverage is a
  best-effort signal, not proof.
- **It checks the rules again on a newer build.** The behaviour was checked
  against 0.10.6 on 6 December 2026. On a newer build, the agent checks the
  stream, format and truncation rules again before it trusts a script to
  them.

### In `references/reading-the-graph.md`

- **It reads the note of `ingest_traces`.** The tool accepts a payload and
  does not change the graph in 0.10.6. Its `status: "accepted"` alone reads
  like success.
- **It spells the mode of `index_repository` exactly.** The modes are `full`,
  the default, `moderate`, `fast` and `cross-repo-intelligence`. The last
  requires `target_projects`, and `["*"]` means all. An unrecognised mode
  silently runs as `full`.
- **It reads the two shapes of JSON.** Flat rows have `cols` and `rows`.
  Grouped rows have `cols` and `groups`, and a qualified name is the group's
  `qn_prefix`, a dot and the row's `name`. The agent finds a column by its
  name in `cols`, not by its position.
- **It uses `query` alone or with `file_pattern`.** In `search_graph`,
  `query` silently overrides `name_pattern`, `qn_pattern`, `semantic_query`,
  `label`, `min_degree` and `max_degree`. `file_pattern` narrows a `query`
  search. Without `query`, the other selectors and filters narrow the main
  rows as expected.
- **It reads semantic matches apart, and it filters them itself.** The
  matches of `semantic_query` arrive under `semantic.rows`. With
  `semantic_query` alone, the main rows and `total` cover every node. No
  selector or filter narrows the semantic matches, and only `limit` bounds
  them. The agent filters them by their columns `qn`, `label`, `file` and
  `score`. The file gives an example.
- **It pages a truncated result.** `search_graph` returns at most `limit`
  rows, by default 50. The agent reads `total` and `has_more`. It pages with
  `offset` until `has_more` is false, or it moves the question into
  `query_graph`.
- **It reads the total of a trace, not its rows.** A page of `trace_path`
  holds at most `limit` rows, by default 100. `callers_total` or
  `callees_total` is exact on every page, and it counts every node within
  `depth`. The agent pages with `next_cursor` passed back as `cursor`, or it
  raises `limit`.
- **It finds high fan-in with Cypher.** `min_degree` filters on the total of
  in-degree and out-degree. `relationship` does not make it directional, and
  `search_graph` has no `direction` parameter. The degree counts five edge
  types, so `in` is not a count of callers.
- **It checks a short name.** A name that several symbols share returns
  `status: "ambiguous"` with suggestions and exit `0` in `trace_path` and
  `get_code_snippet`. The agent checks `.status`, or it passes the
  `qualified_name`.
- **It checks each caller when the default finds few callers.**
  `include_tests` is false by default, so callers in test files drop out. An
  edge can also be a false link from a heuristic match of names. So the agent
  runs the trace again with `include_tests: true` and
  `include_evidence: true`. For each row whose `strategy` is `heuristic` or
  `unresolved`, it reads the caller's source with `get_code_snippet`. It
  counts that row only when the source calls the traced symbol. It reports
  the callers in tests apart from the others.
- **It knows the keys of a trace.** `direction` defaults to `both`. The key
  is `callers` for `inbound`, `callees` for `outbound` and both keys for
  `both`.
- **It pushes counting, sorting and a global top-N into `query_graph`.** It
  groups by `qualified_name`, not by `name`. With `format:"json"`, the
  response is `{columns, rows, total}`, and each value is a string. A query
  returns every row up to a ceiling of 100,000, unless `max_rows` is lower.
- **It filters with `WHERE`.** Release 0.8.1 capped a traversal from a node
  pinned with an inline property map at 10 rows. Release 0.10.6 does not.
  `WHERE` gives the true count on both.
- **It composes across tools in Bash.** It uses Bash to run a second tool on
  each result of the first. It calls each tool through `cm`, never with a
  blanket `2>/dev/null`. The file gives two examples: disambiguate, then
  trace, and rank in Cypher, then get each source.

## What the skill forbids

- The agent does not treat any output as an answer before it reads the
  reference file.
- It does not report "no results found" from an index that was never built.
- It does not use the flag `--json` of the CLI.
- It does not rely on a parameter name that it has not checked against the
  help of the tool.
- It does not call a tool without `project`, except the two exceptions.
- It does not build interpolated JSON by hand.
- It does not pipe a bare call into `jq` without the guard.
- It does not read text on stderr as a failure.
- It does not discard stderr with a blanket `2>/dev/null` before it knows
  that the call works. In a loop, it never uses one.
- It does not report an absence for files that the coverage check did not
  cover, unless it marks the absence as unconfirmed.
- It does not send `query` with another selector or filter, except
  `file_pattern`.
- It does not read `semantic.rows` as narrowed by a selector or filter.
- It does not sort or aggregate a truncated page client-side.
- It does not read the number of rows of a trace page as the count of
  callers.
- It does not use `min_degree` to find high fan-in.
- It does not trust a short name in `trace_path` without a check of
  `.status`.
- It does not count a `heuristic` or `unresolved` row of a trace as a caller
  before its source shows the call.
- It does not group a count by the bare `name`.
- It does not pin a node with an inline property map. It writes `WHERE`.

## What the skill leaves the agent free to do

- The agent chooses between the MCP tools and the CLI, by the rule above.
- It chooses the mode of an index. The modes `full` and `moderate` index more
  and cost more.
- It chooses between an index and a fallback to Grep, and it says which.
- It sets `include_tests` and the direction of a trace.
- It pages a trace with the cursor, or it raises `limit`.

## Reasons that the skill gives

- Each silent failure returns well-formed JSON and exit `0`, and it reads
  exactly like a smaller true answer.
- A call that fails outright is loud: empty stdout, an error on stderr and
  exit `1`.
- Release 0.10.6 warns that the JSON argument on the command line is
  deprecated and will be removed.
- The flag form ignores a value of the wrong type, and it cannot ask
  `query_graph` for JSON.
- A misspelt JSON parameter name is ignored. A call with `name_patern`
  returned every node of the graph.
- The envelope of `--json` needs a second parse, and the exit status is the
  same without it.
- A bare `| jq` reports its own exit `0` after a failed call. In a loop, the
  failure becomes one fewer row of a plausible answer.
- The CLI reaches every harness that has a shell, and one question becomes
  one script.
- A sort of 50 rows out of 2008 answers a question about an arbitrary 2.5% of
  the matches.
- An ambiguous short name exits `0` and has no `callers_total`, so a script
  that counts rows reads "nothing calls this".
- `WHERE` gives the true count on release 0.8.1 and on 0.10.6.
- A heuristic match of names can link a call to the wrong function. Two
  callers of a test helper were such false links.
- A call with an impossible `label` and `file_pattern` returned no main rows
  and one semantic match.
- `no_recorded_issue` is a best-effort signal, and a scope reports no action.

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

## Changes for release 0.10.6

The task `codebase-memory-release-k156` checked each rule of both files
against `codebase-memory-mcp` 0.10.6 on 6 December 2026. It read the help of
the program, the help of each tool and the MCP schemas that the server
returns. It tested each rule with a real call. It took the counts from an
export of TestAnyware commit `c708bebc`, indexed in the default mode, with
23,580 nodes. The counts of the earlier text came from an earlier state of the
same codebase.

### Rules that changed

| Rule | Release 0.8.1, as the earlier text said | Release 0.10.6 |
|---|---|---|
| The tools | Fourteen tools | Fifteen tools. `check_index_coverage` is new. The table also corrects `index_status`, `detect_changes`, `search_code`, `get_code_snippet` and `get_architecture` |
| The calling form | A JSON argument after the tool name | The program deprecates that form. The skill sends JSON on stdin, and `cm` sends its second argument on stdin |
| The help of a tool | No help for each tool, and `cli --help` fails | `cli <tool> --help` lists the parameters and exits `0`. `cli --help` prints the usage and exits `0` |
| The format of an answer | JSON | Six tools answer in text unless the call passes `format:"json"`. The reference file gives the two shapes of the JSON |
| `--json` | Exit `0` on failure | Exit `1` on failure. The rule stays, for the second parse |
| JSON that does not parse | The same message as an unknown project | "missing required argument: project", the message of a forgotten `project`. An unknown project has its own message |
| Excluded directories | Only the mode `fast` names them | Each mode can name them, and the mode `full` excluded `vendored`. The list can be cut short: `fast` listed 5 of 12 |
| `query` in `search_graph` | Overrides every other selector and filter | `file_pattern` now narrows a `query` search. The others are still ignored |
| `semantic_query` | No statement of where the matches arrive | The matches arrive under `semantic.rows`. Alone, it lists every node in the main rows |
| The page of `search_graph` | 200 rows by default | 50 rows by default |
| The page of `trace_path` | A hard cap of 100, with no total | Pages of 100 rows by default, with an exact total, `truncated`, `next_cursor` and a working `limit` |
| The degree | Counts every edge type | Counts five edge types. `search_graph` has no `direction` parameter |
| A shared short name | An empty `callers` array | `status: "ambiguous"`, with suggestions and exit `0` |
| The default direction of a trace | No statement | `both`, with both keys |
| Cypher answers | `{columns, rows, total}` | The same with `format:"json"`. Each value is a string, and `max_rows` sets a lower limit than 100,000 |
| The inline property map | Caps a traversal at 10 rows | No cap. The skill keeps `WHERE`, which is right on both releases |

The examples changed with the rules. Each asks for JSON, and each reads the
grouped rows by column name. `get_code_snippet` has `start_line`, `end_line`
and `callers`, and no `lines` or `complexity`. The first example of "Compose
across tools, not within one" now uses `cleanup`. Both functions named
`wait_for_socket` are in test files, so the default trace drops all their
callers.

### Rules that the check added

- The agent takes each parameter name from the help of the tool, and it
  checks each name. A call with `name_patern` returned every node of the
  graph.
- The agent uses the exit status as the failure signal, because every call
  writes log lines to stderr.
- The agent reads `excluded.count` and `excluded.truncated`, and it calls
  `check_index_coverage` before it concludes that a symbol is absent.
- The agent reads `callers_total`, not the number of rows of a trace page.
- The agent checks `.status` before it trusts a short name.
- When the default trace finds few callers, the agent runs it again with
  `include_tests: true` and compares the answers.

The check added these rules because each closes a silent failure of 0.10.6.
The review of the task reads them. The section "Corrections after the review"
changes the rule on coverage and the rule on few callers.

### Rules that held

These rules held for 0.10.6, and their text did not change:

- `project` on every call.
- `jq -n` for interpolated JSON.
- The failure streams and the guard.
- The `hint` and `available_projects` of an unknown project.

The rules on an
unindexed project, the absent key `excluded` and the four modes held too. An
unknown mode still runs as `full`, and `cross-repo-intelligence` still refuses
without `target_projects`. `ingest_traces` still changes nothing, and
`relationship` still narrows only by participation. A count grouped by the
bare name still merges symbols.

## Corrections after the review

The review `codebase-memory-release-k161` found three rules of the check that
did not hold. The task `codebase-memory-release-k162` tested each finding with
real calls on 6 December 2026, and it corrected each rule. Its running log
holds the evidence.

- **Semantic matches.** The text said that the other selectors and filters
  narrow each other. No selector or filter narrows `semantic.rows`, and only
  `limit` bounds them. The reference file now limits the claim to the main
  rows. A new section, "Filters do not narrow semantic matches", tells the
  agent to filter the semantic matches by their columns.
- **Callers that the default dropped.** The text said that the default trace
  dropped two callers that are not tests. Those two callers called a
  different function with the same short name, so their links were false.
  The trace marks such a link `heuristic` when the call asks for
  `include_evidence: true`. The reference file now states the false links,
  and it gives the steps that check each caller by its strategy or its
  source.
- **The coverage check.** The text said that each item reports a `status` and
  a `recommended_action`. An item of `scopes` has no action. `SKILL.md` now
  describes both shapes, and it says when a path or a scope is covered. It
  also says what the agent does for an item that is not covered, and how it
  reports the absence until then.

Two smaller corrections came with them. The example of an inline property map
now says what `QN` holds. The trace of 165 callers now names
`include_tests: true`, because the default trace of that symbol returned no
callers.

## Names that changed

The cleanup replaced these words with more explicit words, by the owner's
rule on explicit words. Each pair names the same thing.

| Original name | Name now | Where |
|---|---|---|
| "a round-trip per call" | "one turn of the conversation for each call" | `SKILL.md`, the opening |
| "Behaviour verified against" | "The behaviour was checked against" | Both files |
| "Re-check" | "check … again" | `SKILL.md`, the version note |
| "guard for it as below" | "Guard for it as "Guard every call" below shows" | `SKILL.md` |
| "the two truncation caps" | "the default page sizes of `search_graph` and `trace_path`", after the check against 0.10.6 | `SKILL.md` |
| "Two lines fix it for a whole script" | "Two additions fix this for a whole script: `set -o pipefail`, and a wrapper function `cm` for every call" | `SKILL.md` |
| "fall back to Grep" | "fall back to a text search with Grep" | `SKILL.md` |
| "Reading the graph without being lied to" | "Reading graph answers that can mislead" | The title of the reference file |
| "This file is what stands between a well-formed response and a wrong answer" | "This file shows how a well-formed response can still give a wrong answer, and how to detect each case" | The reference file |
| "the workhorse" | "the main search tool" | The table of tools |
| "does **not** currently change the graph" | "In version 0.10.6, … does **not** change the graph" | `ingest_traces` |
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
for a blanket `2>/dev/null`, and the old words of the description. The task
`codebase-memory-release-k156` closed two more: the newer release, and the
parameter names without the schemas. The task
`codebase-memory-release-k162` closed the test filter of `trace_path`: the
two callers that the default dropped were false links. These points stay.

- **The facts about Claude Code.** The skill says that Claude Code defers MCP
  tools by default, and it names three conditions that load them at once. No
  task read Claude Code's documentation to check those facts.
- **The program's own descriptions.** The skill follows the program's
  behaviour where its descriptions differ. No help lists `format` for
  `query_graph` or `search_code`, but both accept it. The description of
  `semantic_query` names `semantic_results`, and the key is `semantic`. The
  description of `trace_path` names `next`, and the key is `next_cursor`. A
  newer build can bring them together.
- **Edge counts vary.** Two indexes of the same files in the mode `full` had
  96,703 and 96,721 edges. The node counts were the same. The skill quotes no
  edge count.

## Socket recovery on macOS

On 13 December 2026 the owner requested a remedy for repeated startup
failures. The description and the section on an active generation direct
the agent to `references/socket-recovery.md`. The agent treats the
message as a failure to verify the endpoint. It cannot infer that another
agent is running. It checks the build, environment, processes and files.

The tool `scripts/recover_socket.py` covers one macOS layout of release
0.10.6. It inspects by default. Removal needs the owner's authority and
the token of the same socket. The tool repeats the checks with exclusive
locks and removes only the two names of the refused socket. It preserves
the database, records and locks. A different state stops recovery.
The agent verifies the original connection and query afterwards.

## Pinned wording and other documents

The folder's conformance manifest pins no phrase of this skill. The
pack's socket check runs the recovery tool against private fixtures.
