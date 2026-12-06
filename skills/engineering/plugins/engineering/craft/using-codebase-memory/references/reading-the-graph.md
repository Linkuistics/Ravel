# Reading graph answers that can mislead

The calling mechanics are in `using-codebase-memory`'s `SKILL.md`: which
surface to use, the `project` parameter, JSON on stdin built with `jq -n`,
`format:"json"`, and the `cm` guard wrapper. This file shows how a
well-formed response can still give a wrong answer, and how to detect each
case. The examples assume that `P` holds the project name and that the
wrapper function `cm` of `SKILL.md` is defined.

The counts in this file come from one indexed codebase, the measured codebase.
It was indexed in the default mode, and its graph has 23,580 nodes.

The behaviour was checked against `codebase-memory-mcp 0.10.6`.

## The fifteen tools

| Tool | For |
|---|---|
| `list_projects` | what is indexed (no arguments) |
| `index_repository` | index a repo — `repo_path`, optional `mode` |
| `index_status` | `{project, nodes, edges, status}`, and the files that the index could not fully cover |
| `check_index_coverage` | whether the index covers given files or path prefixes, and for a file what to do when it does not |
| `detect_changes` | the files of a Git diff, and the symbols that the change can affect |
| `delete_project` | drop an index |
| `search_graph` | find symbols — the main search tool |
| `search_code` | text search over the files (counts under `total_results` and `total_grep_matches`) |
| `query_graph` | Cypher, the query language of the graph, with aggregation and `ORDER BY` |
| `trace_path` | callers, callees, data flow, cross-service |
| `get_code_snippet` | a symbol's `source`, its lines and its counts of callers and callees, by `qualified_name` |
| `get_graph_schema` | node labels, their properties, and edge types with counts |
| `get_architecture` | a summary of languages, packages and entry points, and on request layers, clusters, routes and hotspots |
| `manage_adr` | decision records held in the graph |
| `ingest_traces` | accepts runtime traces — see below before relying on it |

In version 0.10.6, `ingest_traces` does **not** change the graph. It accepts a
payload and says so. For one trace, it returns `{"status":"accepted",
"traces_received":1, "note": "Runtime edge creation from traces not yet
implemented"}`. Read the `note`. `status: "accepted"` alone reads like success.

`index_repository`'s `mode` is `full` (the default), `moderate`, `fast`, or
`cross-repo-intelligence` — the last also **requires** `target_projects` (use
`["*"]` for all). An unrecognised mode is not rejected: it silently routes to
`full`, the slowest one, so a typo costs time rather than raising an error.

## Ask for JSON, and read its two shapes

Six tools answer in rows of plain text unless the call passes
`format:"json"`: `search_graph`, `trace_path`, `query_graph`, `search_code`,
`get_architecture` and `detect_changes`. Their JSON comes in two shapes:

- **Flat rows.** `cols` names the columns, and each item of `rows` is an
  array in that order. `query_graph` names its columns `columns`. A
  `search_graph` call with `query` returns this shape, with the whole
  qualified name in the column `qn`.
- **Grouped rows.** `cols` names the columns, and `groups` holds one object
  for each shared prefix of qualified names. Each group has a `qn_prefix` and
  its own `rows`, and each row holds the short `name`. So a qualified name is
  the `qn_prefix`, a dot and the `name`. Other `search_graph` calls return
  this shape. `trace_path` returns it under `callers` and `callees`.

Find a column by its name in `cols`, not by its position. This call prints the
qualified name and the in-degree of each function named `cleanup`:

```bash
cm search_graph "$(jq -nc --arg p "$P" '{project:$p, label:"Function", name_pattern:"^cleanup$", format:"json"}')" \
  | jq -r '.cols as $c | .groups[] | .qn_prefix as $q | .rows[]
           | "\($q).\(.[$c|index("name")]) in=\(.[$c|index("in")])"'
```

## `query` overrides most other selectors

`search_graph` selects rows in three ways:

- `query`: full-text search, ranked by BM25, a standard ranking of text
  matches. It splits camelCase names into words, and it is best for
  natural-language discovery.
- `name_pattern` and `qn_pattern`: a regex over the name or the qualified name.
- `semantic_query`: an **array** of keywords, for vector search, which matches
  by meaning. Its matches arrive under `semantic.rows`, apart from the main
  rows. A call with `semantic_query` alone lists every node of the graph in
  its main rows, and `total` counts them all.

`label`, `file_pattern`, `min_degree` and `max_degree` narrow the main rows.

**`query` overrides `name_pattern`, `qn_pattern`, `semantic_query`, `label`,
`min_degree` and `max_degree`, silently.** Send it with any of them, and the
tool ignores them. There is no error and no warning, only unfiltered results
that you will read as filtered:

```bash
cm search_graph "$(jq -nc --arg p "$P" '{project:$p, query:"wait socket", limit:5, format:"json"}')" \
  | jq -r '.total'                                                          # 265
cm search_graph "$(jq -nc --arg p "$P" '{project:$p, query:"wait socket", label:"NoSuchLabel", limit:5, format:"json"}')" \
  | jq -r '.total'                                                          # 265 — label ignored
```

An impossible `name_pattern`, a nonexistent `label` and `min_degree:10000`
each return the same 265 rows. `file_pattern` is the exception: it does narrow
a `query` search, and a pattern that matches nothing returns no rows. Treat
`query` as a whole search, not as one clause of a search. Use it alone or with
`file_pattern`. Or drop it, and express the constraint in the modes that *do*
compose.

Without `query`, the other selectors and filters narrow the main rows
as you would expect. None of them narrows the semantic matches.

## Filters do not narrow semantic matches

The matches of `semantic_query` ignore `label`, `file_pattern`,
`name_pattern`, `qn_pattern`, `min_degree` and `max_degree`. Only `limit`
bounds their number. On the measured codebase, one call sent `semantic_query`
with a nonexistent `label` and a `file_pattern` that matched nothing. Its
`total` was 0 and its main rows were empty. Its `semantic.rows` still held a
function.

So filter the semantic matches yourself. `semantic.cols` names their columns:
`qn`, `label`, `file` and `score`. This call keeps the functions in a `src`
directory and prints their qualified names:

```bash
cm search_graph "$(jq -nc --arg p "$P" '{project:$p, semantic_query:["socket"], limit:20, format:"json"}')" \
  | jq -r '.semantic.cols as $c | .semantic.rows[]
           | select(.[$c|index("label")] == "Function" and (.[$c|index("file")] | test("/src/")))
           | .[$c|index("qn")]'
```

## Results are truncated by default

`search_graph` returns at most `limit` rows, with a **default of 50**. It says
so only in two fields that you have to look at. `total` is the full match
count, and `has_more` is true when there are more. `count` is the number of
rows returned.

```bash
cm search_graph "$(jq -nc --arg p "$P" '{project:$p, label:"Function", min_degree:10, format:"json"}')" \
  | jq -c '{total, count, has_more}'
# {"total":2008,"count":50,"has_more":true}
```

Sorting or aggregating those 50 rows client-side answers a question about an
arbitrary 2.5% of the matches, not about the codebase. Page with `offset` until
`has_more` is false, or push the whole question into `query_graph`.

`trace_path` truncates too. A page holds at most `limit` rows, by default
100. Every page gives the exact count in `callers_total` or `callees_total`.
That count covers every node that the trace reaches within `depth`, so set
`depth:1` for the direct callers only. When a page is cut, the response
carries `truncated: true` and `next_cursor`. Pass `next_cursor` back as
`cursor`, with every other argument unchanged, to get the next page. Or raise
`limit`.

On the measured codebase, one symbol with 165 callers, traced with
`include_tests: true`, returned 100 rows and `callers_total: 165`. With `limit:500`, it returned all 165 rows. Read
`callers_total`, not the number of rows.

## Degree filters are not directional

A node's degree is its number of edges. Its in-degree counts the edges that
point to it, and its out-degree counts the edges that leave it. In the rows of
`search_graph`, the columns `in` and `out` hold them.

`min_degree` filters on **total** degree, `in + out`. When you add
`relationship`, the filter does not become directional. `relationship`
narrows the candidate set by whether a node takes part in that edge type at
all. At `min_degree:10` on the measured codebase, `relationship:"CALLS"`
removed 10 rows out of 2008. `search_graph` has no `direction` parameter, so
it ignores one silently.

```bash
cm search_graph "$(jq -nc --arg p "$P" '{project:$p, label:"Function", min_degree:10, limit:3000, format:"json"}')" \
  | jq -r '.cols as $c | first(.groups[].rows[] | select(.[$c|index("in")] == 0))
           | "in=\(.[$c|index("in")]) out=\(.[$c|index("out")]) \(.[$c|index("name")])"'
# in=0 out=15 test_health_exec_and_download_reply_during_a_command   <- in-degree 0, past a min_degree of 10
```

Of the 2008 rows that this filter returned on the measured codebase, 859 had
in-degree 0. So "find high fan-in functions", the functions with many callers,
is not a `search_graph` call. It is a Cypher query.

The degree counts five edge types: `CALLS`, `USAGE`, `CALL_REFERENCE`,
`INHERITS` and `IMPLEMENTS`. It leaves out the others, such as `DEFINES` and
`TESTS` (`get_graph_schema` lists every edge type with its count). So `in` is
still not a count of callers. One symbol of the measured codebase has `in`
509: 373 `CALLS` edges and 136 `USAGE` edges. A symbol whose inbound edges are
all `USAGE` has no callers at all, and `trace_path` will correctly say so.

## A bare name may not resolve

`trace_path` takes `function_name`, and `get_code_snippet` takes
`qualified_name`. Both also accept a short name. A name that several symbols
share resolves to none of them. The response then holds
`status: "ambiguous"`, a message and a list of `suggestions` with qualified
names. The exit status is `0`, and the response has no `callers_total`. So a
script that counts the rows of `callers` reads "nothing calls this".

Check `.status` before you trust a short name, or pass the `qualified_name`.
On the measured codebase, `wait_for_socket` names two functions, and the short
name returned both as suggestions. A name that no symbol has fails loudly,
with exit `1`.

Two more `trace_path` defaults shape the answer. First, `include_tests` is
**false**, so the tool drops callers in test files. On a symbol that tests
call heavily, that is most of its callers. One helper in a test file of the
measured codebase reports **0** callers by default and **188** with
`include_tests: true`.

An edge of the graph is not always a real call. The program resolves some
calls by a heuristic match of names, and that match can name the wrong
function.

On the measured codebase, a helper inside a test module reported 0
callers by default and 8 with `include_tests: true`. Six were tests. The
other two were functions outside the tests. Their source called a different
function with the same short name, so those two links were false.
`include_evidence: true` marked them `heuristic`, with confidence 0.55.

When the default reports few or no callers, check each caller before you
conclude:

1. Run the trace again with `include_tests: true` and `include_evidence: true`.
2. Read the columns `strategy` and `confidence` of each row.
3. For each row whose `strategy` is `heuristic` or `unresolved`, read the
   caller's source with `get_code_snippet`.
4. Count that row as a caller only when its source calls the traced symbol.

Report the callers in tests apart from the other callers. A row is a candidate,
not a caller, until its strategy or its source shows the call.

Second, `direction` defaults to `both`. The response key follows the
direction: `callers` for `inbound`, `callees` for `outbound`, and both keys
for `both`.

## Push aggregation into Cypher

`query_graph` runs Cypher server-side, which is where any question involving
counting, sorting or a global top-N belongs — over the whole graph rather than a
truncated page:

```bash
cm query_graph "$(jq -nc --arg p "$P" '{project:$p, format:"json", query:
  "MATCH (f:Function)<-[:CALLS]-() RETURN f.qualified_name AS qn, count(*) AS fan_in ORDER BY fan_in DESC LIMIT 5"}')" \
  | jq -r '.rows[] | @tsv'
```

Group by `qualified_name`, not `name`. The ambiguity that defeats
`trace_path` also inflates a `count(*)` grouped on the bare name, silently. On
the measured codebase, it summed the two unrelated `wait_for_socket` functions,
with 4 and 2 callers, into one row of 6.

With `format:"json"`, the response is columnar: `{columns, rows, total}`.
`rows` is an array of arrays in `columns` order, and `total` is the row count.
Each value in `rows` is a string, counts included, so convert a count with
`tonumber` before `jq` compares it. A query returns every row up to a ceiling
of 100,000, unless `max_rows` sets a lower limit.

### Filter with `WHERE`, not an inline property map

Release 0.8.1 silently capped a traversal off a node pinned with an inline
property map at 10 rows. An example of such a pin is
`(f:Function {qualified_name: '…'})`. Release 0.10.6 does not cap it. On the
measured codebase, both forms below counted 165 callers of one symbol. Write
`WHERE`, which gives the true count on both releases. In the example, `QN`
holds the qualified name of that symbol:

```bash
cy() { cm query_graph "$(jq -nc --arg p "$P" --arg q "$1" '{project:$p, query:$q, format:"json"}')"; }

cy "MATCH (f:Function)<-[:CALLS]-() WHERE f.qualified_name = '$QN' RETURN count(*) AS n" | jq -c '.rows'
# [["165"]]   <- the true count, on 0.8.1 and on 0.10.6
cy "MATCH (f:Function {qualified_name: '$QN'})<-[:CALLS]-() RETURN count(*) AS n" | jq -c '.rows'
# [["165"]]   <- the same on 0.10.6; 0.8.1 returned [["10"]]
```

## Compose across tools, not within one

Cypher covers everything that one query can express. Bash serves the one shape
of question that Cypher cannot express: **running a second tool on each result
of the first tool**. Each intermediate result stays in the shell instead of
passing through the conversation. A loop is also where a silent failure does
the most damage. A failed call contributes nothing to stdout, so the loop
iterates fewer times, and the output looks like a smaller true answer. Use the
`cm` wrapper from `SKILL.md`, never a blanket `2>/dev/null`.

First find each symbol that has the name, then trace each one. These two steps
turn a name into its real callers:

```bash
cm search_graph "$(jq -nc --arg p "$P" '{project:$p, label:"Function", name_pattern:"^cleanup$", format:"json"}')" \
  | jq -r '.cols as $c | .groups[] | .qn_prefix as $q | .rows[]
           | select(.[$c|index("in")] > 0) | "\($q).\(.[$c|index("name")])"' \
  | while read -r qn; do
      cm trace_path \
        "$(jq -nc --arg p "$P" --arg f "$qn" '{project:$p, function_name:$f, direction:"inbound", depth:1, format:"json"}')" \
      | jq -c --arg qn "$qn" '{symbol:$qn, callers:.callers_total}'
    done
```

Rank in Cypher, then get the source of each hit. One script does this, instead
of one turn of the conversation for each symbol:

```bash
cm query_graph "$(jq -nc --arg p "$P" '{project:$p, format:"json", query:
  "MATCH (f:Function)<-[:CALLS]-() RETURN f.qualified_name AS qn, count(*) AS fan_in ORDER BY fan_in DESC LIMIT 5"}')" \
  | jq -r '.rows[][0]' \
  | while read -r qn; do
      cm get_code_snippet "$(jq -nc --arg p "$P" --arg q "$qn" '{project:$p, qualified_name:$q}')" \
      | jq -c '{name, file_path, start_line, end_line, callers}'
    done
```
