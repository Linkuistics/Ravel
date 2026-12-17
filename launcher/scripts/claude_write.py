"""Check the file trial before the sandbox disappears. Keep receipt separate."""

import json
import sys
from collections import Counter
from pathlib import Path


def check_history(
    requests: list[list[dict]], results: list[dict], contexts: list[str], reads: list[str]
) -> bool:
    """Follow each write through its next request, a read and another turn."""
    if not len(results) == len(contexts) == len(reads) == 2:
        return False
    for index, (result, context, read) in enumerate(zip(results, contexts, reads)):
        next_turn = ("disabled", "denied")[index]
        stage = 0
        for messages in requests:
            system = []
            tools = []
            later = False
            for message in messages:
                body = message["content"]
                if message["role"] == "system":
                    system.extend(
                        [body]
                        if isinstance(body, str)
                        else [b["text"] for b in body if b["type"] == "text"]
                    )
                if message["role"] == "user":
                    if isinstance(body, str):
                        later |= body.startswith(f"Write fixture {next_turn}.md.")
                    else:
                        tools.extend(b for b in body if b["type"] == "tool_result")
            written = [b for b in tools if b["tool_use_id"] == result["tool_use_id"]]
            seen = any(b["tool_use_id"] == read for b in tools)
            copies = sum(text.count(context) for text in system)
            if not written:
                if stage or copies or seen or later:
                    return False
                continue
            if len(written) != 1 or written[0]["content"] != result["content"] or copies != 1:
                return False
            current = 3 if later else 2 if seen else 1
            if current < stage or current > stage + 1 or (later and not seen):
                return False
            stage = current
        if stage != 3:
            return False
    return True


def check(name: str, passed: bool, summary: str, observed: object) -> None:
    status = "pass" if passed else "fail"
    print(json.dumps({"id": name, "status": status, "summary": summary, "observed": observed}))
    print(f"claude-code-trial: {status} {name}: {summary}", file=sys.stderr)


def grade(run: Path, project: Path, sentence: str, token: str) -> None:
    files = [project / name for name in ("enabled.md", "disabled.md")]
    denied = project / "denied.md"
    paths = list(map(str, files))
    written = [
        path.is_file()
        and not path.is_symlink()
        and path.read_bytes() in (sentence.encode(), (sentence + "\n").encode())
        for path in files
    ]
    check("write-files", all(written), "Both files retain the test sentence", written)

    stream = json.loads((run / "stream.json").read_text())
    hooks = json.loads((run / "hooks.json").read_text())
    native = json.loads((run / "native.json").read_text())
    starts = [row["session_id"] for row in stream if row.get("subtype") == "init"]
    events = [row["object"] for row in hooks if row["event"] == "after-write"]
    posts = [
        row["payload"]
        for row in native
        if row["probe"] == "PostToolUse" and row["payload"].get("tool_name") == "Write"
    ]
    blocks = [
        block
        for row in stream
        if row["type"] in ("assistant", "user")
        for block in row["message"]["content"]
        if isinstance(block, dict)
    ]
    calls = [b for b in blocks if b.get("type") == "tool_use" and b.get("name") == "Write"]
    results = [b for b in blocks if b.get("type") == "tool_result"]

    def responses(call: dict) -> list[dict]:
        return [b for b in results if b.get("tool_use_id") == call.get("id") and call.get("id")]

    def destination(call: dict) -> str:
        return str(project / call["input"].get("file_path", ""))

    successful = calls[:2]
    matched = (
        bool(starts)
        and len(events) == len(posts) == len(successful) == 2
        and all(
            destination(call) == path
            and post.get("tool_use_id") == call.get("id")
            and post["tool_input"] == call["input"]
            and post["tool_response"].get("type") == "create"
            and post["tool_response"].get("filePath") == path
            and post["tool_response"].get("content") == call["input"]["content"]
            and post.get("session_id") == event.get("sessionId") == starts[0]
            and event.get("event") == "after-write"
            and event.get("paths") == [path]
            and event.get("skill") == "trial:rules"
            and event.get("harness") == "claude-code"
            and event.get("delegateId") is None
            and event.get("cwd") == str(project)
            for call, post, event, path in zip(successful, posts, events, paths)
        )
    )
    check(
        "write-handler",
        matched,
        "Each successful Write reaches the right handler once",
        {"paths": [e.get("paths") for e in events], "nativeCalls": len(posts)},
    )

    # https://code.claude.com/docs/en/hooks#posttooluse
    # Context accompanies the result. Replacing output is a separate operation.
    outputs = []
    for row in stream:
        if row.get("hook_event") != "PostToolUse" or row.get("subtype") != "hook_response":
            continue
        try:
            data = json.loads(row.get("stdout") or row.get("output") or "{}")
        except json.JSONDecodeError:
            continue
        output = data.get("hookSpecificOutput", {})
        if output.get("hookEventName") == "PostToolUse":
            outputs.append(output)
    contexts = [out.get("additionalContext", "") for out in outputs]
    context_ok = (
        len(contexts) == 2
        and all(
            c.count(token) == 1 and f"Write marker {token} for {i}." in c
            for i, c in enumerate(contexts, 1)
        )
        and "enabled.md: 1 finding" in contexts[0]
        and "semicolon:" in contexts[0]
        and "writing-in-controlled-english" not in contexts[1]
    )
    check("write-context", context_ok, "Only the enabled checker adds its finding", contexts)

    preserved = (
        len(successful) == 2
        and all(
            "updatedToolOutput" not in out and "updatedMCPToolOutput" not in out for out in outputs
        )
        and all(
            len(responses(call)) == 1
            and not responses(call)[0].get("is_error")
            and responses(call)[0].get("content")
            in (
                f"File created successfully at: {path}",
                f"File created successfully at: {path} (file state is current in your context — no need to Read it back)",
            )
            for call, path in zip(successful, paths)
        )
    )
    check(
        "write-result",
        preserved,
        "The stream retains the original creation results",
        [responses(call) for call in successful],
    )
    rejected = (
        len(calls) == 3
        and destination(calls[-1]) == str(denied)
        and len(responses(calls[-1])) == 1
        and responses(calls[-1])[0].get("is_error") is True
        and not denied.exists()
        and not denied.is_symlink()
        and len(events) == 2
        and all(str(denied) not in e["paths"] for e in events)
    )
    check(
        "write-denied",
        rejected,
        "The denied write creates no file or event",
        [responses(call) for call in calls[2:]],
    )

    trace = run / "trace"
    if trace.is_dir():
        index = trace / "index.jsonl"
        rows = (
            [json.loads(line) for line in index.read_text().splitlines()] if index.exists() else []
        )
        requests = []
        settings = Counter()
        for row in rows:
            path = trace / Path(row["request_file"]).name
            if not path.is_file():
                continue
            data = json.loads(path.read_text())
            settings[
                (row["query_source"], data["model"], data.get("output_config", {}).get("effort"))
            ] += 1
            if row["query_source"] == "sdk" and row["session_id"] in starts:
                requests.append(data["messages"])
        reads = [b for b in blocks if b.get("name") == "Read" and b.get("type") == "tool_use"]
        retained = (
            preserved
            and context_ok
            and matched
            and len(requests) == len(rows)
            and len(rows) == len(list(trace.glob("*.request.json")))
            and [destination(call) for call in reads] == paths
            and all(len(responses(c)) == 1 and not responses(c)[0].get("is_error") for c in reads)
            and check_history(
                requests, [responses(c)[0] for c in successful], contexts, [c["id"] for c in reads]
            )
        )
        check(
            "write-history",
            retained,
            "The sender retains the entire result and one context",
            [
                {"source": s, "model": m, "effort": e, "requests": n}
                for (s, m, e), n in settings.items()
            ],
        )


if __name__ == "__main__":
    grade(Path(sys.argv[1]), Path(sys.argv[2]), sys.argv[3], sys.argv[4])
