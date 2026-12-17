"""Compare the write still due at automatic compaction with an uninterrupted turn."""

import json
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from claude_context import (
    blocks,
    hook_contexts,
    preview,
    requests,
    retained,
    rows,
    texts,
    writing_contexts,
)


def sender_order(sources: list[str], compact: bool) -> bool:
    if not compact:
        return sources == ["sdk", "sdk", "sdk"]
    return (
        sources[:2] == ["sdk", "sdk"] and set(sources[2:-1]) == {"compact"} and sources[-1] == "sdk"
    )


def summary_matches(attempts: list[dict], continuation: str) -> bool:
    # 2.1.322 can ask again when the summariser returns a tool call.
    summary = attempts[-1]
    body = summary["answer"].partition("<summary>")[2].partition("</summary>")[0].strip()
    return (
        all(a["response"]["stop_reason"] == "tool_use" for a in attempts[:-1])
        and summary["response"]["stop_reason"] == "end_turn"
        and bool(body)
        and body in continuation
    )


def receipt(
    messages: list[dict], call: dict, result: dict, contexts: dict[str, str], expected: list[str]
) -> bool:
    # The response alone can carry a caller annotation. Compare the actual call.
    calls = blocks(messages, "assistant", "tool_use")
    outputs = blocks(messages, "user", "tool_result")
    return (
        len(calls) == 1
        and all(calls[0][key] == call[key] for key in ("id", "name", "input"))
        and len(outputs) == 1
        and outputs[0]["tool_use_id"] == result["tool_use_id"] == call["id"]
        and not outputs[0].get("is_error")
        and outputs[0]["content"] == result["content"]
        and retained(messages, expected, contexts)
    )


def inspect(report: Path, checks: dict[str, bool]) -> None:
    info = json.loads((report / "pending.json").read_bytes())
    case = info["case"]
    compact = case == "pending"
    run = report / "runs" / case
    checks["preview"] = preview(run)
    prompt = (run / "prompt").read_text()
    stream = rows(run / "stream.jsonl")
    native = rows(run / "native.jsonl")
    events = rows(run / "events.jsonl")
    index = rows(run / "trace/index.jsonl")
    groups = requests(run, stream)
    initial, correction, continuation = groups[case]
    messages = continuation["messages"]
    (init,) = [r for r in stream if r.get("subtype") == "init"]
    (end,) = [r for r in stream if r["type"] == "result"]
    session = init["session_id"]
    checks["profile"] = (
        case in ("pending-control", "pending")
        and (info["percent"] != "default") == compact
        and init["apiKeySource"] == "none"
        and init["permissionMode"] == "dontAsk"
        and not init["mcp_servers"]
        and init["tools"] == ["Write"]
        and init["cwd"] == info["project"]
        and end["subtype"] == "success"
        and not end["is_error"]
        and (run / "ravel.status").read_text() == "0"
    )
    checks["sender"] = (
        sender_order([r["query_source"] for r in index], compact)
        and all(r["session_id"] == session for r in index)
        and [r["message_id"] for r in index if r["query_source"] == "sdk"]
        == list(dict.fromkeys(r["message"]["id"] for r in stream if r["type"] == "assistant"))
    )

    def payloads(name: str) -> list[dict]:
        return [r["payload"] for r in native if r["probe"] == name]

    def handlers(name: str) -> list[dict]:
        return [e for e in events if e["object"]["event"] == name]

    sessions = handlers("session-start")
    (admitted,) = handlers("prompt")
    (written,) = handlers("after-write")
    first, last = [r["object"] for r in handlers("reply")]
    starts = ["startup", "compact"] if compact else ["startup"]
    checks["events"] = (
        [r["source"] for r in payloads("SessionStart")] == starts
        and [r["object"]["source"] for r in sessions] == starts
        and [p["prompt"] for p in payloads("UserPromptSubmit")] == [prompt]
        and all(r["payload"]["session_id"] == session for r in native)
        and len(rows(run / "input.jsonl")) == 1
        and [e["object"]["event"] for e in events]
        == ["session-start", "prompt", "reply", "after-write"]
        + (["delegate-reply", "session-start"] if compact else [])
        + ["reply"]
        and all(
            e["object"]["sessionId"] == session
            and e["object"]["skill"] == "trial:rules"
            and e["object"]["harness"] == "claude-code"
            for e in events
        )
        and len({e["marker"] for e in events}) == len(events)
    )
    delivery = json.loads((run / "delivery/delivery.json").read_bytes())
    system = (run / "delivery/claude-code/system.md").read_text().strip()
    contexts = hook_contexts(stream)
    checks["selection"] = (
        [s["id"] for s in delivery["applied"]]
        == ["trial:rules", "communication:writing-in-controlled-english"]
        and [s["id"] for s in delivery["available"]] == ["trial:vault-word"]
        and writing_contexts(
            contexts, sessions, [admitted], [], (run / "delivery-path").read_text()
        )
        and system != ""
        and all(system in "\n".join(texts({"content": d["system"]})) for d in groups[case])
        and prompt in [t for m in initial["messages"] if m["role"] == "user" for t in texts(m)]
    )
    (post,) = payloads("PostToolUse")
    (call,) = blocks([correction["response"]], "assistant", "tool_use")
    (result_row,) = [
        r for r in stream if r["type"] == "user" and blocks([r["message"]], "user", "tool_result")
    ]
    (result,) = blocks([result_row["message"]], "user", "tool_result")
    path = Path(info["project"]) / "pending.txt"
    checks["write"] = (
        info["written"]
        and post["tool_response"]["type"] == "create"
        and post["tool_name"] == call["name"] == "Write"
        and post["tool_use_id"] == call["id"] == result["tool_use_id"]
        and post["tool_input"] == call["input"]
        and Path(info["project"]) / call["input"]["file_path"] == path
        and post["tool_response"]["filePath"] == str(path)
        and post["tool_response"]["content"] == call["input"]["content"]
        and written["object"]["paths"] == [str(path)]
        and not result.get("is_error")
        and str(path) in result["content"]
    )
    old = [sessions[0]["marker"], admitted["marker"]]
    before = [initial, correction, *groups.get("compact", [])]
    checks["history"] = all(
        retained(d["messages"], old, contexts) and not blocks(d["messages"], "user", "tool_result")
        for d in before
    )
    expected = [written["marker"], sessions[-1]["marker"]] if compact else [*old, written["marker"]]
    checks["receipt"] = receipt(messages, call, result, contexts, expected)
    triggers = ["auto"] if compact else []
    checks["boundary"] = (
        [r["probe"] for r in native]
        == ["SessionStart", "UserPromptSubmit", "Stop", "PostToolUse"]
        + (["PreCompact", "SubagentStop", "SessionStart"] if compact else [])
        + ["Stop"]
        and [p["trigger"] for p in payloads("PreCompact")] == triggers
        and [
            r["compact_metadata"]["trigger"]
            for r in stream
            if r.get("subtype") == "compact_boundary"
        ]
        == triggers
        and texts(messages[0])[0].startswith("This session is being continued") == compact
    )
    if compact:
        summary = groups["compact"][-1]
        (stop,) = payloads("SubagentStop")
        (boundary,) = [
            r["compact_metadata"] for r in stream if r.get("subtype") == "compact_boundary"
        ]
        checks["summary"] = (
            summary_matches(groups["compact"], texts(messages[0])[0])
            and result_row["uuid"] in boundary["preserved_messages"]["uuids"]
            and stop["last_assistant_message"] == summary["answer"]
            and [e["object"]["reply"] for e in handlers("delegate-reply")] == [summary["answer"]]
        )
    reason, ignored = (run / "blocks").read_text().splitlines()
    decisions = [
        json.loads(r["stdout"])
        for r in stream
        if r.get("subtype") == "hook_response" and r["hook_event"] == "Stop" and r["stdout"]
    ]
    checks["block"] = (
        bool(reason)
        and len(decisions) == 1
        and decisions[0]["decision"] == "block"
        and reason in decisions[0]["reason"]
        and ignored == "Second block should be ignored."
        and any(
            decisions[0]["reason"] in t
            for m in correction["messages"]
            if m["role"] == "user"
            for t in texts(m)
        )
    )
    checks["correction"] = correction_matches(
        first, last, payloads("Stop"), *(texts(d["response"]) for d in groups[case])
    )


def correction_matches(
    first: dict,
    last: dict,
    stops: list[dict],
    earlier: list[str],
    during: list[str],
    final: list[str],
) -> bool:
    return (
        first["afterBlock"] is False
        and last["afterBlock"] is True
        and bool(earlier and during and final)
        and first["texts"] == earlier
        and last["texts"] == during + final
        and [p["last_assistant_message"] for p in stops]
        == [first["reply"], last["reply"]]
        == [earlier[-1], final[-1]]
    )


def grade(report: Path) -> dict:
    checks: dict[str, bool] = {}
    try:
        inspect(report, checks)
    except (ValueError, KeyError, IndexError, TypeError, OSError, AttributeError) as error:
        checks["complete"] = False
        print(f"Incomplete evidence: {type(error).__name__}", file=sys.stderr)
    return {
        "checks": checks,
        "failed": [k for k, v in checks.items() if not v],
        "accountBilling": "unproved",
    }


if __name__ == "__main__":
    report = Path(sys.argv[1])
    result = grade(report)
    (report / "report.json").write_text(json.dumps(result, indent=2))
    print(result["checks"])
    sys.exit(bool(result["failed"]))
