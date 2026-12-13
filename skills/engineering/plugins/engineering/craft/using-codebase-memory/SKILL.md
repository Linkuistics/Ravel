---
name: using-codebase-memory
description: Query a knowledge graph of a codebase from any shell, through the command line of codebase-memory-mcp. Search for symbols, run Cypher queries, trace callers and callees, and read the source of a symbol. The tools are search_graph, query_graph, trace_path and get_code_snippet. The skill also covers the silent failures that make a well-formed answer wrong. Use it to find symbols by pattern, or to trace callers or callees. Use it to assess the direct and indirect effects of a change, or to find dead code or symbols with many callers. Use it to compose several graph queries into one answer, or in a harness that has no MCP. Use it also to diagnose the CBM startup error about a pre-coordination or unverified generation and recover an abandoned socket on macOS.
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
calls. It serves fifteen tools in two ways: over MCP, and over a command line
interface (CLI). MCP, the Model Context Protocol, lets a harness call the tools
of a server directly. A harness is the program that runs the agent, such as
Claude Code.

The tool set is identical on both. Only the calling convention differs. The
CLI reaches every harness that has a shell. With it, one question becomes one
script, instead of one turn of the conversation for each call.

> The behaviour was checked against `codebase-memory-mcp 0.10.6` on
> 6 December 2026. `codebase-memory-mcp --version` prints the installed build.
> On a newer build, check the stream, format and truncation rules again before
> you trust a script to them.

**Read [`references/reading-the-graph.md`](references/reading-the-graph.md) before
you treat any output as an answer about the codebase.** The failure modes that
corrupt an *answer* are all silent. A truncated page, an ignored filter, a
misspelt parameter name and an ambiguous symbol name all return well-formed
JSON and exit `0`. Each one reads exactly like a smaller true answer. (A call
that fails outright is loud: empty stdout, an error on stderr and exit `1`.
Guard for it as "Guard every call" below shows.)

That file carries the fifteen tools and the search modes, and it says which
modes silently override the others. It also carries the default page sizes of
`search_graph` and `trace_path`, and the two shapes of a JSON response. It
gives the rules for Cypher, the query language of the graph, and how to
compose several calls into one script.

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

A call names one tool and sends its arguments as one JSON object on stdin:

    printf '%s' '<json>' | codebase-memory-mcp cli <tool>

The CLI also takes the JSON as an argument after the tool name. Release
`0.10.6` warns that this form is deprecated and will be removed. The CLI also
takes flags, such as `--project`, and a file of JSON with `--args-file`. This
skill sends JSON on stdin, through the wrapper `cm` below. The flag form has
silent failures of its own. It ignores a value of the wrong type, and it
cannot ask `query_graph` for JSON.

**Take the parameter names from the help of the tool.** The command
`codebase-memory-mcp cli <tool> --help` lists the parameters of that tool,
marks the required ones and exits `0`. The help writes each name as a flag
with dashes, such as `--name-pattern`. The JSON name has underscores, such as
`name_pattern`. The help lists the same parameters as the MCP tool schemas.
Both leave out one parameter: `query_graph` and `search_code` also accept
`format`.

**Check each name, because the CLI ignores a misspelt one.** The CLI drops a
JSON parameter that it does not know, with no error and no warning. A
`search_graph` call with `name_patern` instead of `name_pattern` returns every
node of the graph. So check each name against the help before a script relies
on it.

**Ask for JSON.** Six tools answer in rows of plain text by default:
`search_graph`, `trace_path`, `query_graph`, `search_code`, `get_architecture`
and `detect_changes`. Pass `format:"json"` to each of them whenever a script
reads the answer. The other tools that this skill uses answer in JSON without
it. The reference file shows the two shapes of the JSON.

**Skip the `--json` flag.** It wraps the payload in an MCP envelope:
`.content[0].text`, a JSON *string* that needs a second parse. It adds no
signal that a script needs, because the exit status is the same with it and
without it. Plain `cli` gives the payload directly on stdout.

**Pass `project` on every call.** The CLI does not infer it from the working
directory. A call without it fails, even inside an indexed repo. Project names
come from paths. List them with `codebase-memory-mcp cli list_projects`. There
are two exceptions: `list_projects` takes no arguments, and `index_repository`
takes `repo_path`.

**Build the JSON with `jq -n` whenever it interpolates anything.** The CLI
silently replaces JSON that does not parse with an empty argument set. The
error then says "missing required argument: project". A call that forgot
`project` gives the same message. So that message reads as *either* a
forgotten `project` *or* a quoting mistake. An unknown project gives a
different message: "project not found or not indexed".

**Guard every call.** On failure, stdout is empty, the error goes to stderr and
the exit status is `1`. So a bare `| jq` sees nothing, and it reports the exit
`0` of `jq` itself. In a loop, a failed call then becomes one fewer row of a
plausible answer. Two additions fix this for a whole script: `set -o pipefail`,
and a wrapper function `cm` for every call. `cm` sends its second argument on
stdin:

```bash
set -o pipefail

cm() {  # cm <tool> [<json>]  — JSON on stdout, or a loud failure and exit 1
  local out err; err=$(mktemp)
  if ! out=$(printf '%s' "${2-}" | codebase-memory-mcp cli "$1" 2>"$err"); then
    printf 'codebase-memory-mcp %s failed:\n' "$1" >&2; cat "$err" >&2
    rm -f "$err"; return 1
  fi
  rm -f "$err"; printf '%s' "$out"
}
```

Use the exit status as the failure signal. Every call also writes log lines
that start with `level=info` to stderr, after a success too. So text on stderr
does not mean that the call failed.

After a failure, read that stderr, and do not discard it. For an unknown
project, it carries `hint` and the full `available_projects` list. Use a
blanket `2>/dev/null` only after you know that a call works, and never inside
a loop. In a loop, call every tool through `cm`.

## When CBM reports an active generation

If the CLI says `pre-coordination or unverified CBM generation is active`,
read [Recover an abandoned socket](references/socket-recovery.md).
A live process, a different build or an abandoned connection can cause
a startup failure. The message alone cannot tell you which. The number
of agents running tells you nothing about the socket.

On macOS with release 0.10.6, the [recovery tool](scripts/recover_socket.py)
checks one specific failure. It leaves the socket in place by default.
Follow the checks in the reference before removal. Keep the locks and
the graph database intact. After recovery, retry the original query
through the normal connection.

## When the graph has no answer

An unindexed project is not an empty graph. If `list_projects` does not name the
repo that you are in, do one of two things. Index it with this command:

```bash
jq -nc --arg r "$PWD" '{repo_path:$r, mode:"fast"}' \
  | codebase-memory-mcp cli index_repository \
  | jq -c '{project, status, nodes, edges, excluded}'
```

Or fall back to a text search with Grep. Say which of the two you did.

Each mode can leave directories out of the index, and it names them under
`excluded`. The `fast` mode leaves out more files than the others, and it skips
similarity and semantic edges. The `full` and `moderate` modes index more and
cost more.

The list `excluded.dirs` can be cut short. `excluded.count` gives the full
number of directories, and `excluded.truncated` is `true` when the list is
cut. When the mode dropped nothing, the key is **absent entirely**. So when
`.excluded` yields `null`, it means "nothing excluded", not "field missing".

Before you conclude that a symbol is absent, check that the index covers the
files where it would be. Call `check_index_coverage` with `paths`, a list of
files, or `scopes`, a list of directory prefixes. Both take paths relative to
the root of the repository, and `.` names the root. The two answer in
different shapes:

- Each item of `paths` has a `status`, a `freshness` and a
  `recommended_action`. For a file in an excluded directory, the status is
  `excluded` and the action is `read_source_and_reindex`.
- Each item of `scopes` has a `status` and a list of `entries`, and it has no
  action. Each entry names a file or directory that the index does not fully
  cover, with its `kind`, such as `not_indexed_dir` or `parse_partial`. When
  `has_more` is `true`, call again with `scope_offset` set to `next_offset`.

Then finish the claim. A path is covered only when its action is
`use_graph_with_best_effort_caveat`. A scope is covered only when its status
is `no_recorded_issue`. For each file or directory that is not covered, search
its source with Grep. Or index the project again, and check its coverage
again. Until you do, report the absence as unconfirmed, and name the files
that the graph does not cover.

Even full coverage is a best-effort signal, not proof, and the response says
so in its `caveat`.

A report of "no results found" from an index that was never built is the
failure mode that this skill exists to prevent.
