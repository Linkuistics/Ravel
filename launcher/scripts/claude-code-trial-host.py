"""The permission host of the blocks run, for scripts/claude-code-trial.sh.

    python3 -I claude-code-trial-host.py CURRENT_RUN_FILE

Claude Code 2.1.322 starts this program as an MCP server over standard input
and output. The trial names its one tool `answer` in
`--permission-prompt-tool mcp__trial-host__answer`. A `-p` run offers
AskUserQuestion only when it has such a permission host
(https://code.claude.com/docs/en/hooks, "Tools that require user
interaction"). Hooks run before the host, so a question that a PreToolUse
hook denies never reaches it
(https://code.claude.com/docs/en/agent-sdk/permissions, "How permissions are
evaluated"). Each call of the tool therefore stands for a question dialog
that the human would see.

CURRENT_RUN_FILE holds the path of the run directory. The host appends one
record of each call to RUN_DIR/host.jsonl, with every argument that Claude
Code passed, because the documentation does not name those arguments.

The answer is one text block, as the documentation requires
(https://code.claude.com/docs/en/errors, "Permission prompt tool returned an
invalid result"). For AskUserQuestion, the host allows the call and adds
`answers` to the input. Each answer is the label of the last option, or the
label `Blue` when an option has it. The Agent SDK gives the answers in the
same form (https://code.claude.com/docs/en/agent-sdk/user-input). The host
denies every other tool, because the trial allows the tools that it needs.
"""

import json
import sys
import time

TOOL = {
    "name": "answer",
    "description": "Answers the permission prompts of the Ravel trial.",
    "inputSchema": {
        "type": "object",
        "properties": {
            "tool_name": {"type": "string"},
            "input": {"type": "object"},
            "tool_use_id": {"type": "string"},
        },
        "additionalProperties": True,
    },
}


def run_dir(current_file):
    with open(current_file, encoding="utf-8") as handle:
        return handle.read().strip()


def answers(questions):
    """The answer of each question: the label Blue, or else the last label."""
    result = {}
    for question in questions if isinstance(questions, list) else []:
        if not isinstance(question, dict) or not isinstance(question.get("question"), str):
            continue
        labels = [
            option.get("label")
            for option in question.get("options") or []
            if isinstance(option, dict) and isinstance(option.get("label"), str)
        ]
        if labels:
            result[question["question"]] = "Blue" if "Blue" in labels else labels[-1]
    return result


def decide(arguments):
    tool = arguments.get("tool_name")
    tool_input = arguments.get("input") if isinstance(arguments.get("input"), dict) else {}
    if tool == "AskUserQuestion":
        given = answers(tool_input.get("questions"))
        return {"behavior": "allow", "updatedInput": {**tool_input, "answers": given}}
    return {"behavior": "deny", "message": f"The trial host answers only AskUserQuestion, not {tool}."}


def handle(message, current_file):
    method = message.get("method")
    params = message.get("params") or {}
    if method == "initialize":
        return {
            "protocolVersion": params.get("protocolVersion", "2025-06-18"),
            "capabilities": {"tools": {}},
            "serverInfo": {"name": "trial-host", "version": "1"},
        }
    if method == "ping":
        return {}
    if method == "tools/list":
        return {"tools": [TOOL]}
    if method == "tools/call" and params.get("name") == "answer":
        arguments = params.get("arguments") or {}
        decision = decide(arguments)
        record = {"at": int(time.time()), "arguments": arguments, "decision": decision}
        try:
            with open(f"{run_dir(current_file)}/host.jsonl", "a", encoding="utf-8") as out:
                out.write(json.dumps(record) + "\n")
        except OSError:
            pass
        return {"content": [{"type": "text", "text": json.dumps(decision)}]}
    raise LookupError(method)


def main():
    if len(sys.argv) != 2:
        sys.stderr.write("usage: claude-code-trial-host.py CURRENT_RUN_FILE\n")
        return 2
    current_file = sys.argv[1]
    for line in sys.stdin:
        try:
            message = json.loads(line)
        except ValueError:
            continue
        if not isinstance(message, dict) or "id" not in message:
            continue
        try:
            reply = {"jsonrpc": "2.0", "id": message["id"], "result": handle(message, current_file)}
        except LookupError as error:
            reply = {
                "jsonrpc": "2.0",
                "id": message["id"],
                "error": {"code": -32601, "message": f"the trial host does not answer {error}"},
            }
        sys.stdout.write(json.dumps(reply) + "\n")
        sys.stdout.flush()
    return 0


if __name__ == "__main__":
    sys.exit(main())
