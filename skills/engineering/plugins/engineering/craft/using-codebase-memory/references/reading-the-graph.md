# Reading graph answers that can mislead

The calling mechanics — which surface, the `project` parameter, `jq -n` argument
building, and the `cm` guard wrapper — are in `using-codebase-memory`'s
`SKILL.md`. This file shows how a well-formed response can still give a wrong
answer, and how to detect each case. The examples assume that `P` holds the
project name and that the wrapper function `cm` of `SKILL.md` is defined.

The counts in this file come from one indexed codebase, the measured codebase.
Its graph has about 23,000 nodes.

The behaviour was checked against `codebase-memory-mcp 0.8.1`.

## The fourteen tools

| Tool | For |
|---|---|
| `list_projects` | what is indexed (no arguments) |
| `index_repository` | index a repo — `repo_path`, optional `mode` |
| `index_status` | `{project, nodes, edges, status}` |
| `detect_changes` | files changed since the index, and the symbols they touch |
| `delete_project` | drop an index |
| `search_graph` | find symbols — the main search tool |
| `search_code` | text search over the corpus (results under `total_results`) |
| `query_graph` | Cypher, the query language of the graph, with aggregation and `ORDER BY` |
| `trace_path` | callers, callees, data flow, cross-service |
| `get_code_snippet` | a symbol's `source` plus its metrics, by `qualified_name` |
| `get_graph_schema` | node labels, their properties, and edge types with counts |
| `get_architecture` | layers, clusters, entry points, routes, hotspots |
| `manage_adr` | decision records held in the graph |
| `ingest_traces` | accepts runtime traces — see below before relying on it |

In version 0.8.1, `ingest_traces` does **not** change the graph. It accepts a payload and
says so: `{"status":"accepted", "traces_received":0, "note": "Runtime edge
creation from traces not yet implemented"}`. Read the `note`. `status: "accepted"`
alone reads like success.

`index_repository`'s `mode` is `full` (the default), `moderate`, `fast`, or
`cross-repo-intelligence` — the last also **requires** `target_projects` (use
`["*"]` for all). An unrecognised mode is not rejected: it silently routes to
`full`, the slowest one, so a typo costs time rather than raising an error.

## `query` is exclusive, and everything else composes

`search_graph` selects rows in three ways:

- `query`: full-text search, ranked by BM25, a standard ranking of text
  matches. It splits camelCase names into words, and it is best for
  natural-language discovery.
- `name_pattern` and `qn_pattern`: a regex over the name or the qualified name.
- `semantic_query`: an **array** of keywords, for vector search, which matches
  by meaning.

`label`, `file_pattern`, `min_degree` and `max_degree` narrow the selection.

**`query` overrides every other one of those, silently.** Send it with any of
them, and the tool ignores the rest. There is no error and no warning, only
unfiltered results that you will read as filtered:

```bash
cm search_graph "$(jq -nc --arg p "$P" '{project:$p, query:"wait socket", limit:5}')" \
  | jq -r '.total'                                                          # 257
cm search_graph "$(jq -nc --arg p "$P" '{project:$p, query:"wait socket", label:"NoSuchLabel", limit:5}')" \
  | jq -r '.total'                                                          # 257 — label ignored
```

An impossible `name_pattern`, a nonexistent `label`, a `file_pattern` that
matches nothing and `min_degree:10000` each return the same 257 rows. Treat
`query` as a whole search, not as one clause of a search. Use it alone. Or drop
it, and express the constraint in the modes that *do* compose. Everything
except `query` intersects as you would expect.

## Results are truncated by default

`search_graph` returns at most `limit` rows, with a **default of 200**. It says
so only in two fields that you have to look at. `total` is the full match
count, and `has_more` is true when there are more.

```bash
cm search_graph "$(jq -nc --arg p "$P" '{project:$p, label:"Function", min_degree:10}')" \
  | jq -c '{total, rows: (.results|length), has_more}'
# {"total":2460,"rows":200,"has_more":true}
```

Sorting or aggregating those 200 rows client-side answers a question about an
arbitrary 8% of the matches, not about the codebase. Page with `offset` until
`has_more` is false, or push the whole question into `query_graph`.

`trace_path` truncates too, and worse. Its response carries no `total` and no
`has_more`, and the cap is **hard at 100**. The tool ignores both `limit` and
`max_results`. A symbol whose true caller count is 123 returns 100, and
nothing in the payload says so. Read 100 as "100 or more, and this tool cannot
tell you which". When the exact set matters, count it in Cypher.

## Degree filters are not directional

A node's degree is its number of edges. Its in-degree counts the edges that
point to it, and its out-degree counts the edges that leave it.

`min_degree` filters on **total** degree, `in_degree + out_degree`. When you add
`relationship` and `direction`, the filter does not become directional. Those
two narrow the candidate set by whether a node takes part in that edge type at
all. At `min_degree:10` on the measured codebase, they removed 2 rows out of
2460.

```bash
cm search_graph "$(jq -nc --arg p "$P" '{project:$p, label:"Function", min_degree:10, limit:5}')" \
  | jq -r '.results[] | "in=\(.in_degree) out=\(.out_degree) \(.name)"'
# in=0 out=11 above_pane_sets_autoscroll_up   <- in_degree 0, past a min_degree of 10
```

Exactly half the rows that filter returned on the measured codebase had
`in_degree: 0`. So "find high fan-in functions", the functions with many
callers, is not a `search_graph` call. It is a Cypher query.

`in_degree` also counts **every** edge type, not just `CALLS` — `USAGE`,
`DEFINES`, `DECORATES` and a dozen more all contribute (`get_graph_schema` lists
them with counts). A symbol with `in_degree: 40` whose inbound edges are all
`USAGE` has no callers at all, and `trace_path` will correctly say so.

## A bare name may not resolve

`trace_path` takes `function_name`. A name that several symbols share resolves
to none of them. You get an empty `callers` array and exit `0`, which reads
exactly like "nothing calls this". Check `total` from `search_graph` before you
trust a bare name. Pass the `qualified_name` instead, because `trace_path`
accepts one. On the measured codebase, the same query then returned 67 callers instead of
0.

Two more `trace_path` defaults shape the answer. First, `include_tests` is
**false**, so the tool drops callers in test files. On a symbol that tests call
heavily, that is most of its callers. One symbol of the measured codebase reports **1** caller by
default and **100** with `include_tests: true`. Nothing but the flag tells
"barely used" from "used everywhere in the suite". Second, the response key
follows the direction: `callers` for `inbound`, and `callees` for `outbound`.

## Push aggregation into Cypher

`query_graph` runs Cypher server-side, which is where any question involving
counting, sorting or a global top-N belongs — over the whole graph rather than a
truncated page:

```bash
cm query_graph "$(jq -nc --arg p "$P" '{project:$p, query:
  "MATCH (f:Function)<-[:CALLS]-() RETURN f.qualified_name AS qn, count(*) AS fan_in ORDER BY fan_in DESC LIMIT 5"}')" \
  | jq -r '.rows[] | @tsv'
```

Group by `qualified_name`, not `name` — the same ambiguity that defeats
`trace_path` silently inflates a `count(*)` grouped on the bare name, summing
eight unrelated `wait_for_socket`s into one row. The response is columnar:
`{columns, rows, total}`, where `rows` is an array of arrays in `columns` order
and `total` is the row count.

### Filter with `WHERE`, never an inline property map

Pinning a node with a property map in the pattern, as in
`(f:Function {qualified_name: '…'})`, **silently truncates any traversal off it
to 10 rows**:

```bash
cy() { cm query_graph "$(jq -nc --arg p "$P" --arg q "$1" '{project:$p, query:$q}')"; }

cy "MATCH (f:Function {qualified_name: '$QN'})<-[:CALLS]-() RETURN count(*) AS n" | jq -c '.rows'
# [["10"]]    <- capped, and nothing in the response says so
cy "MATCH (f:Function)<-[:CALLS]-() WHERE f.qualified_name = '$QN' RETURN count(*) AS n" | jq -c '.rows'
# [["123"]]   <- the true count
```

Every high-fan-in symbol of the measured codebase returns exactly `10` in the first form.
There is no `has_more`, and `total` counts the rows *returned*, so the response
looks complete. Worse, the two forms **agree** whenever the true result is under
10. So the first form passes every small test case, and it is wrong on every
large one. The cap is on the traversal, not on the match. That narrowness is not
worth remembering: always write `WHERE`.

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
cm search_graph "$(jq -nc --arg p "$P" '{project:$p, label:"Function", name_pattern:"^wait_for_socket$"}')" \
  | jq -r '.results[] | select(.in_degree > 0) | .qualified_name' \
  | while read -r qn; do
      cm trace_path \
        "$(jq -nc --arg p "$P" --arg f "$qn" '{project:$p, function_name:$f, direction:"inbound", depth:1}')" \
      | jq -c --arg qn "$qn" '{symbol:$qn, callers:(.callers|length)}'
    done
```

Rank in Cypher, then get the source of each hit. One script does this, instead
of one turn of the conversation for each symbol:

```bash
cm query_graph "$(jq -nc --arg p "$P" '{project:$p, query:
  "MATCH (f:Function)<-[:CALLS]-() RETURN f.qualified_name AS qn, count(*) AS fan_in ORDER BY fan_in DESC LIMIT 5"}')" \
  | jq -r '.rows[][0]' \
  | while read -r qn; do
      cm get_code_snippet "$(jq -nc --arg p "$P" --arg q "$qn" '{project:$p, qualified_name:$q}')" \
      | jq -c '{name, file_path, lines, complexity}'
    done
```
