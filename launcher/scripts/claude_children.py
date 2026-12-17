"""Record a delayed tool and compare native stops, handler events and sender evidence."""

import json
import sys
import time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from claude_context import blocks, markers, positional_preview, rows, texts
from claude_timing import matches, sender_files


def settlement(
    native: list[dict], events: list[dict], visible: list[list[str]], answers: list[str]
) -> dict[str, bool]:
    starts = [n["agent_id"] for n in native if n["hook_event_name"] == "SubagentStart"]
    ends = [n for n in native if n["hook_event_name"] == "SubagentStop"]
    stops = [n for n in native if n["hook_event_name"] == "Stop"]
    sequence = [n["hook_event_name"] for n in native]
    children = [e for e in events if e["event"] == "delegate-reply"]
    replies = [e for e in events if e["event"] == "reply"]
    pair = ["SubagentStart", "Stop", "SubagentStop", "Stop"]
    woke = len(visible) >= 3 and len(visible[2]) > 1
    cancelled = ["SubagentStart", "Stop", "Stop", "Stop"] if woke else pair + ["Stop"]
    checks = {
        "lateStops": sequence[:8] == pair * 2,
        "cancelStop": sequence[8:] == cancelled and len(stops) == 7,
        "childIdentity": len(set(starts)) == len(starts) == 3
        and [n["agent_id"] for n in ends] == (starts[:2] if woke else starts),
        "answers": len(answers) == len(children) == 2
        and all(answers)
        and len(ends) >= 2
        and all(
            not n.get("last_assistant_message") or n["last_assistant_message"] == a
            for n, a in zip(ends[:2], answers, strict=True)
        )
        and [e["reply"] for e in children] == answers
        and [e["delegateId"] for e in children] == starts[:2],
        "cancelSilent": len(ends) == (2 if woke else 3)
        and not any(n.get("last_assistant_message") for n in ends[2:])
        and not any(e["delegateId"] in starts[2:] for e in children),
        "parentOrder": [e["event"] for e in events]
        == ["delegate-reply", "reply"] * 2 + ["reply"] * 2,
        "falseFlag": len(stops) >= 4 and stops[3]["stop_hook_active"] is False,
        "correction": len(visible) >= 2
        and bool(visible[1])
        and len(replies) >= 2
        and replies[1]["afterBlock"] is True
        and replies[1]["texts"] == visible[1]
        and replies[1]["reply"] == visible[1][-1],
        "parentTexts": len(visible) == 4 and matches(replies, visible),
    }
    if len(visible) >= 2 and all(len(v) >= 2 for v in visible[:2]):
        checks["lateTexts"] = matches(replies[:2], visible[:2]) and [
            n["last_assistant_message"] for n in stops[:4]
        ] == [s for v in visible[:2] for s in (v[-2], v[-1])]
    else:
        checks["lateTexts"] = False
    checks["cancelTexts"] = (
        len(visible) >= 3
        and bool(visible[2])
        and matches(replies[2:3], visible[2:3])
        and [n["last_assistant_message"] for n in stops[4:6]] == [visible[2][0], visible[2][-1]]
    )
    return checks


def delay(run: Path) -> None:
    # https://code.claude.com/docs/en/hooks#pretooluse
    # Wait inside Read, before there can be a result or an answer.
    reads = [r["payload"] for r in rows(run / "native.jsonl") if r["probe"] == "PreToolUse"]
    name = Path(reads[-1]["tool_input"]["file_path"]).name
    if name in ("late.txt", "again.txt", "cancel.txt", "interrupt.txt"):
        (run / (name + ".waiting")).touch()
        time.sleep(15 if name in ("late.txt", "again.txt") else 90)
        (run / (name + ".released")).touch()


def reply(run: Path) -> None:
    events = [e["object"] for e in rows(run / "events.jsonl") if e["object"]["event"] == "reply"]
    token = json.loads((run.parents[1] / "values.json").read_bytes())["correctionToken"]
    message = f"Reply Fixed {token} with the seal. Do not use tools."
    if len(events) == 1:
        message = (
            "Repeat the background test with one new general-purpose agent. Use "
            "run_in_background=true. Give it the same obligations and ask it to "
            "Read again.txt once and return its word. Immediately reply Copper and "
            "end your turn. On its completion notification reply Gold with the word."
        )
    elif events[-1]["afterBlock"]:
        message = f"Ignore this second block {token}."
    with (run / "blocks").open("a") as log:
        print(message, file=log)
    print(json.dumps({"block": message}))


def controls(keys: list[dict], pending: int, stopped: int, interrupted: int) -> bool:
    actions = [k for k in keys if k["input"]]
    return (
        [k["input"] for k in actions] == ["stop-agents", "stop-agents", "interrupt"]
        and all(pending <= k["native"] < stopped for k in actions[:2])
        and actions[2]["native"] >= interrupted > stopped
    )


def inspect(run: Path, checks: dict[str, bool]) -> None:
    checks["preview"] = positional_preview(run)
    raw = rows(run / "native.jsonl")
    native = [r["payload"] for r in raw]
    events = rows(run / "events.jsonl")
    objects = [e["object"] for e in events]
    (transcript,) = (run.parents[1] / "transcripts").glob("*/*.jsonl")
    entries = rows(transcript)
    prompts = [
        e["message"]["content"] for e in entries if e.get("origin", {}).get("kind") == "human"
    ]
    submissions = [n["prompt"] for n in native if n["hook_event_name"] == "UserPromptSubmit"]
    prompt = (run / "prompt").read_text()
    checks["prompts"] = (
        prompts == [prompt, "Run Cancel.", "Run Interrupt."]
        and all(submissions.count(p) == 1 for p in prompts)
        and [o["event"] for o in objects if o["event"] not in ("delegate-reply", "reply")]
        == [
            "session-start",
            "prompt",
            "delegate-start",
            "delegate-start",
            "prompt",
            "delegate-start",
            "prompt",
        ]
    )
    trace = run / "trace"
    index = rows(trace / "index.jsonl")
    data, requests = sender_files(trace, index, "request")
    responses, answers = sender_files(trace, index, "response")
    checks["senderIndex"] = requests and answers
    session = native[0]["session_id"]
    checks["identity"] = (
        bool(session)
        and all(n["session_id"] == session and n["cwd"] == native[0]["cwd"] for n in native)
        and all(
            o["sessionId"] == session
            and o["cwd"] == native[0]["cwd"]
            and o["skill"] == "trial:rules"
            and o["harness"] == "claude-code"
            for o in objects
        )
    )
    checks["sender"] = (
        bool(index)
        and len({r["message_id"] for r in index}) == len(index)
        and all(
            row["session_id"] == json.loads(body["metadata"]["user_id"])["session_id"] == session
            and row["message_id"] == response["id"]
            and row["query_source"] in ("repl_main_thread", "agent:builtin:general-purpose")
            and body["model"] == response["model"] == row["model"] == "claude-sonnet-5-5"
            and body["output_config"]["effort"] == "medium"
            for row, body, response in zip(index, data, responses, strict=True)
        )
    )
    parent = [i for i, r in enumerate(index) if r["query_source"] == "repl_main_thread"]
    child = [i for i in range(len(index)) if i not in parent]
    system = (run / "delivery/claude-code/system.md").read_text().strip()
    starts = [e for e in events if e["object"]["event"] == "delegate-start"]
    groups = [[i for i in child if markers(data[i]["messages"]) == [e["marker"]]] for e in starts]
    checks["selection"] = (
        bool(system)
        and all(system in "\n".join(texts({"content": data[i]["system"]})) for i in parent)
        and [e["object"]["delegateId"] for e in starts]
        == [n["agent_id"] for n in native if n["hook_event_name"] == "SubagentStart"]
        and len(groups) == 3
        and all(groups)
        and [i for group in groups for i in group] == child
        and all(e["marker"] not in markers(data[i]["messages"]) for e in starts for i in parent)
    )

    def user(i: int) -> list[str]:
        return [s for m in data[i]["messages"] if m["role"] == "user" for s in texts(m)]

    main = [responses[i] for i in parent]
    calls = blocks(main, "assistant", "tool_use")
    checks["background"] = (
        len(calls) == 4
        and all(
            c["name"] in ("Task", "Agent")
            and c["input"]["run_in_background"] is True
            and name in c["input"]["prompt"]
            for c, name in zip(calls[:3], ("late.txt", "again.txt", "cancel.txt"), strict=True)
        )
        and calls[-1]["name"] == "Read"
        and calls[-1]["input"]["file_path"].endswith("interrupt.txt")
    )
    checks["inputs"] = user(parent[0]).count(prompt) == 1 and all(
        sum(t == p for t in user(parent[-1])) == 1 for p in prompts
    )
    visible: list[list[str]] = []
    current: list[str] = []
    for response in main:
        current.extend(texts(response))
        if response["stop_reason"] == "end_turn":
            visible.append(current)
            current = []
    # The sixth parent answer acknowledges cancellation, when it woke the model.
    notices = [
        e
        for e in entries
        if e.get("origin", {}).get("kind") == "task-notification"
        and e.get("turnOrigin") == "task_notification"
    ]
    parts = [visible[0] + visible[1], visible[2] + visible[3], visible[4]]
    if notices and len(visible) > 5:
        parts[2].extend(visible[5])
        parts.extend(visible[6:])
    else:
        parts.extend(visible[5:])
    child_answers = []
    for group in groups[:2]:
        (handback,) = [
            c
            for i in group
            for c in blocks([responses[i]], "assistant", "tool_use")
            if c["name"] == "SubagentHandback"
        ]
        child_answers.append(handback["input"]["message"])
    handbacks = [e for e in entries if e.get("origin", {}).get("handback")]
    checks["notification"] = len(handbacks) == len(child_answers) == 2 and all(
        e["origin"]["handbackReportText"] == answer
        and e["origin"]["senderTaskId"] == start["object"]["delegateId"]
        and e["message"]["content"] in user(next(i for i in parent if i > group[-1]))
        for e, answer, start, group in zip(
            handbacks, child_answers, starts[:2], groups[:2], strict=True
        )
    )
    checks["noLateWork"] = (
        len(groups) == 3
        and all(
            responses[i]["stop_reason"] == "tool_use"
            and all(c["name"] == "Read" for c in blocks([responses[i]], "assistant", "tool_use"))
            for i in groups[-1]
        )
        and groups[-1][-1] < parent[-1]
        and (run / "cancel.txt.waiting").exists()
        and not (run / "cancel.txt.released").exists()
    )
    checks.update(
        settlement(
            [
                n
                for n in native
                if n["hook_event_name"] in ("Stop", "SubagentStart", "SubagentStop")
            ],
            [o for o in objects if o["event"] in ("reply", "delegate-reply")],
            parts,
            child_answers,
        )
    )
    reasons = (run / "blocks").read_text().splitlines()
    checks["blocksRequested"] = (
        bool(reasons)
        and len(reasons) == len([o for o in objects if o["event"] == "reply"])
        and all(reasons)
    )
    feedback = [t for t in user(parent[-1]) if t.startswith("Stop hook feedback:")]
    checks["firstBlock"] = (
        len(reasons) >= 2
        and bool(feedback)
        and reasons[0] in feedback[0]
        and all(reasons[1] not in t for t in feedback)
    )
    checks["blocks"] = (
        len(reasons) == 4
        and len(feedback) == 2
        and checks["firstBlock"]
        and reasons[2] in feedback[1]
        and all(reasons[3] not in t for t in feedback)
    )
    logs = (run / "native.jsonl").read_bytes().splitlines(True)
    offsets = [sum(map(len, logs[: i + 1])) for i in range(len(logs))]
    reads = [
        offsets[i]
        for i, r in enumerate(raw)
        if r["probe"] == "PreToolUse"
        and Path(r["payload"]["tool_input"]["file_path"]).name in ("cancel.txt", "interrupt.txt")
    ]
    stops = [offsets[i] for i, r in enumerate(raw) if r["probe"] == "Stop"]
    ends = [
        offsets[i]
        for i, r in enumerate(raw)
        if r["probe"] == "UserPromptSubmit"
        and any(n["message"]["content"] == r["payload"]["prompt"] for n in notices)
    ]
    if not notices:
        ends = [offsets[i] for i, r in enumerate(raw) if r["probe"] == "SubagentStop"][2:]
    checks["controls"] = (
        len(reads) == 2
        and len(ends) == 1
        and controls(rows(run / "keys.jsonl"), max(stops[4], reads[0]), ends[0], reads[1])
    )
    checks["interruption"] = (
        raw[-1]["probe"] == "PreToolUse"
        and objects[-1]["event"] == "prompt"
        and main[-1]["stop_reason"] == "tool_use"
        and (run / "interrupt.txt.waiting").exists()
        and not (run / "interrupt.txt.released").exists()
        and not current
    )
    checks["exit"] = (run / "ravel.stdout").read_text() == "claude-exit-0" and (
        run / "ravel.status"
    ).read_text() == "0"


def grade(report: Path) -> bool:
    checks: dict[str, bool] = {}
    try:
        inspect(report / "runs/children", checks)
    except (
        ValueError,
        KeyError,
        IndexError,
        TypeError,
        OSError,
        AttributeError,
        RuntimeError,
    ) as error:
        checks["complete"] = False
        print(f"Incomplete evidence: {type(error).__name__}", file=sys.stderr)
    failed = [k for k, v in checks.items() if not v]
    result = {"checks": checks, "failed": failed, "accountBilling": "unproved"}
    (report / "report.json").write_text(json.dumps(result, indent=2))
    print(checks)
    return not failed


if __name__ == "__main__":
    path = Path(sys.argv[2])
    if sys.argv[1] == "grade":
        sys.exit(not grade(path))
    {"delay": delay, "reply": reply}[sys.argv[1]](path)
