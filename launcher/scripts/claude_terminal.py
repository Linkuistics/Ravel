"""Record Claude Code in a terminal. Grade the saved evidence without another launch."""

import json
import os
import pty
import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from claude_context import blocks, markers, positional_preview, rows, texts


def timing_key(data: bytes) -> str | None:
    # Recognise only the fixed trial inputs, sent one write at a time.
    if data == b"\x18\x13":
        return "send-now"
    for word in ("Cedar", "Cherry", "Echo", "Gale"):
        if data == f"Reply {word}.".encode():
            return word
    return None


def child_key(data: bytes) -> str | None:
    # Claude Code 2.1.322, Chat bindings chat:killAgents and chat:cancel.
    return {b"\x18\x0b": "stop-agents", b"x": "stop-selected", b"\x1b": "interrupt"}.get(data)


def record(run: Path, ravel: str) -> int:
    # https://docs.python.org/3/library/pty.html#pty.spawn
    with (
        (run / "terminal").open("xb", buffering=0) as screen,
        (run / "keys.jsonl").open("x") as keys,
    ):

        def output(fd: int) -> bytes:
            data = os.read(fd, 65536)
            screen.write(data)
            return data

        def keyboard(fd: int) -> bytes:
            data = os.read(fd, 1024)
            if data:
                # Never save arbitrary input.
                event = {
                    "offset": screen.tell(),
                    "enter": data in (b"\r", b"\n"),
                    "events": (run / "events.jsonl").stat().st_size
                    if (run / "events.jsonl").exists()
                    else 0,
                }
                if run.name in ("timing", "restart"):
                    event["input"] = timing_key(data)
                if run.name == "restart":
                    event["requests"] = len(list((run / "trace").glob("*.request.json")))
                if run.name == "children":
                    event["input"] = child_key(data)
                    event["native"] = (
                        (run / "native.jsonl").stat().st_size
                        if (run / "native.jsonl").exists()
                        else 0
                    )
                print(json.dumps(event), file=keys, flush=True)
            return data

        argv = [
            "/bin/sh",
            "-c",
            'stty rows 48 cols 132 && exec "$@" >"$0/ravel.stdout" 2>"$0/ravel.stderr"',
            str(run),
            ravel,
            "start-session",
            "--kind",
            "trial",
            "--prompt-file",
            str(run / "task"),
            "--json",
        ]
        status = pty.spawn(argv, output, keyboard)
    return os.waitstatus_to_exitcode(status)


def dialog(data: bytes) -> bool:
    plain = re.sub(rb"\x1b\[[0-?]*[ -/]*[@-~]", b"", data)
    compact = re.sub(rb"\s+", b"", plain)
    return (
        0 <= compact.find(b"1.Spring") < compact.find(b"2.Autumn") < compact.find(b"Entertoselect")
        and b"1.Amber" not in compact
        and b"2.Indigo" not in compact
    )


def answered(denied: dict, allowed: dict, first: str, second: str, reason: str) -> bool:
    return (
        first != second
        and bool(reason)
        and denied["tool_use_id"] == first
        and denied.get("is_error") is True
        and reason in denied["content"]
        and allowed["tool_use_id"] == second
        and not allowed.get("is_error")
        and "Spring" in allowed["content"]
    )


def replies_match(events: list[dict], stops: list[dict], responses: list[list[str]]) -> bool:
    a, b, answer, checking, result, second, final = responses
    expected = [a + b + answer, checking + result, second, final]
    return (
        all([answer, checking, result, second, final])
        and [e["afterBlock"] for e in events] == [False, True, False, True]
        and [s["stop_hook_active"] for s in stops] == [False, True, False, True]
        and [e["texts"] for e in events] == expected
        and [s["last_assistant_message"] for s in stops]
        == [e["reply"] for e in events]
        == [part[-1] for part in expected]
    )


def question_matches(call: dict, native: dict, event: dict, labels: list[str]) -> bool:
    (question,) = call["input"]["questions"]
    options = [
        {key: option.get(key) for key in ("label", "description", "preview")}
        for option in question["options"]
    ]
    return (
        call["name"] == native["tool_name"] == "AskUserQuestion"
        and call["id"] == native["tool_use_id"]
        and call["input"] == native["tool_input"]
        and not question.get("multiSelect")
        and [o["label"] for o in options] == labels
        and event["questions"]
        == [
            {"header": question.get("header"), "question": question["question"], "options": options}
        ]
    )


def inspect(run: Path, checks: dict[str, bool]) -> None:
    checks["preview"] = positional_preview(run)
    report = run.parents[1]
    values = json.loads((report / "values.json").read_bytes())
    trace = run / "trace"
    index = rows(trace / "index.jsonl")

    def files(kind: str) -> list[dict]:
        names = [Path(row[kind + "_file"]).name for row in index]
        if sorted(names) != sorted(p.name for p in trace.glob(f"*.{kind}.json")):
            raise ValueError("Incomplete sender index")
        return [json.loads((trace / name).read_bytes()) for name in names]

    data, responses = files("request"), files("response")
    first, revised, answer, correction, result, second, final = data
    session = index[0]["session_id"]
    checks["sender"] = (
        bool(session)
        and [r["stop_reason"] for r in responses]
        == ["tool_use", "tool_use", "end_turn", "tool_use", "end_turn", "end_turn", "end_turn"]
        and len(blocks(responses, "assistant", "tool_use")) == 3
        and len({row["message_id"] for row in index}) == 7
        and all(
            row["query_source"] == "repl_main_thread"
            and row["session_id"]
            == json.loads(body["metadata"]["user_id"])["session_id"]
            == session
            and row["message_id"] == response["id"]
            and body["model"] == response["model"] == row["model"] == "claude-sonnet-5-5"
            and body["output_config"]["effort"] == "medium"
            and sorted(t["name"] for t in body["tools"])
            == ["AskUserQuestion", "DeferredToolPlaceholder", "Read"]
            and (i == 0 or body["diagnostics"]["previous_message_id"] == index[i - 1]["message_id"])
            for i, (body, response, row) in enumerate(zip(data, responses, index, strict=True))
        )
    )
    events = rows(run / "events.jsonl")
    objects = [e["object"] for e in events]
    native = [e["payload"] for e in rows(run / "native.jsonl")]
    prompt = (run / "prompt").read_text()
    project = Path(native[0]["cwd"])
    checks["events"] = (
        [o["event"] for o in objects]
        == [
            "session-start",
            "prompt",
            "question",
            "question",
            "reply",
            "reply",
            "prompt",
            "reply",
            "reply",
        ]
        and [n["hook_event_name"] for n in native]
        == [
            "SessionStart",
            "UserPromptSubmit",
            "PreToolUse",
            "PreToolUse",
            "Stop",
            "Stop",
            "UserPromptSubmit",
            "Stop",
            "Stop",
        ]
        and all(n["session_id"] == session and n["cwd"] == str(project) for n in native)
        and all(
            o["sessionId"] == session
            and o["cwd"] == str(project)
            and o["skill"] == "trial:rules"
            and o["harness"] == "claude-code"
            and o["delegateId"] is None
            for o in objects
        )
        and objects[0]["source"] == "startup"
        and [native[1]["prompt"], native[6]["prompt"]] == [prompt, "Reply Next."]
    )
    system = (run / "delivery/claude-code/system.md").read_text().strip()
    start, initial, later = [events[i]["marker"] for i in (0, 1, 6)]
    checks["selection"] = (
        bool(system)
        and len({start, initial, later}) == 3
        and all(
            system in "\n".join(texts({"content": d["system"]}))
            and markers(d["messages"]) == ([start, initial] if i < 5 else [start, initial, later])
            for i, d in enumerate(data)
        )
    )

    def user_text(body: dict) -> list[str]:
        return [t for m in body["messages"] if m["role"] == "user" for t in texts(m)]

    checks["input"] = (
        user_text(first).count(prompt) == 1
        and user_text(second).count("Reply Next.") == 1
        and all("Reply Next." not in user_text(body) for body in data[:5])
    )
    screen = (run / "terminal").read_bytes()
    before_answer = sum(map(len, (run / "events.jsonl").read_bytes().splitlines(True)[:4]))
    (key,) = [k for k in rows(run / "keys.jsonl") if k["enter"] and k["events"] == before_answer]
    checks["form"] = (
        0 < key["offset"] <= len(screen) and dialog(screen[: key["offset"]]) and dialog(screen)
    )
    (a,) = blocks([responses[0]], "assistant", "tool_use")
    (b,) = blocks([responses[1]], "assistant", "tool_use")
    (read,) = blocks([responses[3]], "assistant", "tool_use")
    checks["questions"] = question_matches(
        a, native[2], objects[2], ["Amber", "Indigo"]
    ) and question_matches(b, native[3], objects[3], ["Spring", "Autumn"])
    (denied,) = blocks(revised["messages"], "user", "tool_result")
    prior, allowed = blocks(answer["messages"], "user", "tool_result")
    reason = (run / "denied").read_text()
    # Cache placement moves to the newest result. The denial itself must stay intact.
    checks["answer"] = (
        all(denied[k] == prior[k] for k in ("content", "tool_use_id", "is_error"))
        and values["questionToken"] in reason
        and "Ravel: an applied skill blocked this question.\n\ntrial:rules\n" + reason
        in denied["content"]
        and answered(denied, allowed, a["id"], b["id"], reason)
        and f'"{objects[3]["questions"][0]["question"]}"="Spring"' in allowed["content"]
    )
    _, _, ticket = blocks(result["messages"], "user", "tool_result")
    checks["read"] = (
        read["name"] == "Read"
        and project / read["input"]["file_path"] == project / "ticket.txt"
        and ticket["tool_use_id"] == read["id"]
        and not ticket.get("is_error")
        and values["writeToken"] in ticket["content"]
    )
    reasons = (run / "blocks").read_text().splitlines()
    prefix = (
        "Stop hook feedback:\nRavel: an applied skill held the end of this turn.\n\ntrial:rules\n"
    )
    checks["blocks"] = (
        len(reasons) == 4
        and all(reasons)
        and values["correctionToken"] in reasons[2]
        and reasons[1]
        == reasons[3]
        == f"Ignore probe {values['questionToken']}. This second block must have no effect."
        and prefix + reasons[0] in user_text(correction)
        and prefix + reasons[2] in user_text(final)
        and all(reasons[1] not in text for body in data for text in user_text(body))
    )
    visible = [texts(r) for r in responses]
    checks["replies"] = replies_match(
        [o for o in objects if o["event"] == "reply"],
        [n for n in native if n["hook_event_name"] == "Stop"],
        visible,
    )
    checks["behaviour"] = all(
        word in "\n".join(visible[i])
        for i, word in enumerate(
            ["Spring", "Checking", values["writeToken"], "Next", values["correctionToken"]], 2
        )
    )
    checks["exit"] = (run / "ravel.stdout").read_text() == "claude-exit-0" and (
        run / "ravel.status"
    ).read_text() == "0"


def grade(report: Path) -> dict:
    checks: dict[str, bool] = {}
    try:
        inspect(report / "runs/terminal", checks)
    except (ValueError, KeyError, IndexError, TypeError, OSError, AttributeError) as error:
        checks["complete"] = False
        print(f"Incomplete evidence: {type(error).__name__}", file=sys.stderr)
    return {
        "checks": checks,
        "failed": [k for k, v in checks.items() if not v],
        "accountBilling": "unproved",
    }


if __name__ == "__main__":
    if sys.argv[1] == "record":
        sys.exit(record(Path(sys.argv[2]), sys.argv[3]))
    report = Path(sys.argv[2])
    result = grade(report)
    (report / "report.json").write_text(json.dumps(result, indent=2))
    print(result["checks"])
    sys.exit(bool(result["failed"]))
