---
name: using-codebase-memory
description: Query a knowledge graph of a codebase from any shell, through the command line of codebase-memory-mcp. Search for symbols, run Cypher queries, trace callers and callees, and read the source of a symbol. The tools are search_graph, query_graph, trace_path and get_code_snippet. The skill also covers the silent failures that make a well-formed answer wrong. Use it to find symbols by pattern, or to trace callers or callees. Use it to assess the direct and indirect effects of a change, or to find dead code or symbols with many callers. Use it to compose several graph queries into one answer, or in a harness that has no MCP.
harnesses: [any]
---

# Using codebase-memory from the shell

This skill makes an agent query a graph of a codebase through the program
`codebase-memory-mcp`. It also makes the agent read each answer without
trusting one that is silently wrong. Apply it to find symbols, to trace callers
or callees, or to measure what a change affects. Apply it to find dead code or
functions with many callers. Apply it also to combine several queries in one
answer, or in a harness that has no MCP.

`codebase-memory-mcp` indexes a codebase into a knowledge graph: a database of
the code's symbols, such as functions, and the relations between them, such as
calls. It serves fourteen tools in two ways: over MCP, and over a command line
interface (CLI). MCP, the Model Context Protocol, lets a harness call the tools
of a server directly. A harness is the program that runs the agent, such as
Claude Code.

The tool set is identical on both. Only the calling convention differs. The
CLI reaches every harness that has a shell. With it, one question becomes one
script, instead of one turn of the conversation for each call.

> The behaviour was checked against `codebase-memory-mcp 0.8.1`. On a newer
> build, check the stream and truncation rules again before you trust a script
> to them.

**Read [`references/reading-the-graph.md`](references/reading-the-graph.md) before
you treat any output as an answer about the codebase.** The failure modes that
corrupt an *answer* are all silent. A truncated page, an ignored filter, an
unresolved name and a capped traversal all return well-formed JSON and exit
`0`. Each one reads exactly like a smaller true answer. (A call that fails
outright is loud: empty stdout, an error on stderr and exit `1`. Guard for it
as "Guard every call" below shows.)

That file carries the fourteen tools and the search modes, and it says which
modes silently override the others. It also carries the two truncation caps,
of `search_graph` and of `trace_path`. It gives the rules for Cypher, the query
language of the graph, and how to compose several calls into one script.

## Which surface to use

If the MCP graph tools are available to you, prefer them for single queries.
They take typed arguments and need no shell quoting. Use the CLI to compose or
batch calls, or when those tools are not available.

In Claude Code, MCP tools are [deferred by default][toolsearch]. A deferred tool
is absent from the base tool list until you load it. So an absent
`mcp__codebase-memory-mcp__*` tool means "not yet loaded", not "server not
running". Load what you need first, with Claude Code's tool `ToolSearch`. This
call loads two of the tools:

    ToolSearch("select:mcp__codebase-memory-mcp__search_graph,mcp__codebase-memory-mcp__trace_path")

Deferral is the default, not a guarantee. Three conditions put the tools in
the base list instead, where you can call them without a load. They are
`ENABLE_TOOL_SEARCH=false`, an unsupported endpoint and a server marked
`alwaysLoad`.

[toolsearch]: https://code.claude.com/docs/en/mcp#scale-with-mcp-tool-search

## Invoking the CLI

    codebase-memory-mcp cli <tool> '<json>'

There is no help for each tool. The CLI reads `cli --help` as a tool name, and
the call fails. The parameter names live in the MCP tool schemas. Where you can
reach those schemas, read the names there. In Claude Code, `ToolSearch` reaches
them.

**Skip the `--json` flag.** It wraps the payload in an MCP envelope:
`.content[0].text`, a JSON *string* that needs a second parse. It also returns
exit `0` even on failure. The failure signal moves inside the envelope, to
`"isError": true`, where a shell `if` does not see it. Plain `cli` gives clean
stdout and an honest exit status.

**Pass `project` on every call.** The CLI does not infer it from the working
directory. A call without it fails, even inside an indexed repo. Project names
come from paths. List them with `codebase-memory-mcp cli list_projects`. There
are two exceptions: `list_projects` takes no arguments, and `index_repository`
takes `repo_path`.

**Build the argument with `jq -n` whenever it interpolates anything.** The CLI
silently replaces a JSON argument that does not parse with an empty argument
set. The error then reports the *missing* `project`, which is the same message
that an unknown project produces. So "project not found" reads as *either* an
unindexed project *or* a quoting mistake.

**Guard every call.** On failure, stdout is empty, the error goes to stderr and
the exit status is `1`. So a bare `| jq` sees nothing, and it reports the exit
`0` of `jq` itself. In a loop, a failed call then becomes one fewer row of a
plausible answer. Two additions fix this for a whole script: `set -o pipefail`,
and a wrapper function `cm` for every call:

```bash
set -o pipefail

cm() {  # cm <tool> <json>  — JSON on stdout, or a loud failure and exit 1
  local out err; err=$(mktemp)
  if ! out=$(codebase-memory-mcp cli "$@" 2>"$err"); then
    printf 'codebase-memory-mcp %s failed:\n' "$1" >&2; cat "$err" >&2
    rm -f "$err"; return 1
  fi
  rm -f "$err"; printf '%s' "$out"
}
```

Read that stderr, and do not discard it. For an unknown project, it carries
`hint` and the full `available_projects` list. Use a blanket `2>/dev/null` only
after you know that a call works, and never inside a loop. In a loop, call
every tool through `cm`.

## When the graph has no answer

An unindexed project is not an empty graph. If `list_projects` does not name the
repo that you are in, do one of two things. Index it with this command:

```bash
codebase-memory-mcp cli index_repository "$(jq -nc --arg r "$PWD" '{repo_path:$r, mode:"fast"}')" \
  | jq -c '{project, status, nodes, edges, excluded: .excluded.dirs}'
```

Or fall back to a text search with Grep. Say which of the two you did.

The `fast` mode skips similarity and semantic edges, and it filters the file
set. Where it dropped directories, it names them under `excluded`. Check those
directories before you conclude that a symbol is absent. When the mode dropped
nothing, the key is **absent entirely**. So when `.excluded.dirs` yields
`null`, it means "nothing excluded", not "field missing". The `full` and
`moderate` modes index more and cost more.

A report of "no results found" from an index that was never built is the
failure mode that this skill exists to prevent.
