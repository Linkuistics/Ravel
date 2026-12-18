"""Hold a native Read or a portable reply for terminal input, then grade the capture."""

import json
import sys
import time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from claude_context import blocks, markers, positional_preview, rows, texts


def held(run: Path, before: dict, after: dict, position: int, word: str | None = None) -> bool:
    data = (run / "keys.jsonl").read_bytes()
    start, end = before["keys"], after["keys"]
    if not 0 <= start < end <= len(data) or before["events"] != position:
        return False
    keys = [json.loads(line) for line in data[start:end].splitlines()]
    enters = [key for key in keys if key["enter"]]
    if word is not None:
        actions = ["enter" if k["enter"] else k.get("input") for k in keys]
        if actions != [word, "enter"] + (["send-now"] if word == "Gale" else []):
            return False
    return (
        len(enters) == 1
        and enters[0]["events"] == position <= after["events"]
        and 0 < enters[0]["offset"] <= (run / "terminal").stat().st_size
    )


def matches(events: list[dict], expected: list[list[str]]) -> bool:
    return len(events) == len(expected) and all(
        parts
        and event["texts"] == parts
        and event["reply"] == parts[-1]
        and event["afterBlock"] is bool(i % 2)
        for i, (event, parts) in enumerate(zip(events, expected, strict=True))
    )


def pause(run: Path, name: str) -> None:
    # https://code.claude.com/docs/en/interactive-mode#when-claude-code-sends-what-you-queued
    # Enter during a tool can join the same turn. The sender decides which happened.
    def mark(phase: str) -> int:
        point = {
            "name": name,
            "phase": phase,
            **{k: (run / f"{k}.jsonl").stat().st_size for k in ("events", "keys", "native")},
        }
        with (run / "windows.jsonl").open("a") as log:
            print(json.dumps(point), file=log)
        return point["keys"]

    start = mark("open")
    deadline = time.monotonic() + 45
    while time.monotonic() < deadline:
        with (run / "keys.jsonl").open("rb") as keys:
            keys.seek(start)
            if any(json.loads(line)["enter"] for line in keys if line.endswith(b"\n")):
                # Leave the check open while the terminal processes Enter.
                time.sleep(2)
                mark("close")
                return
        time.sleep(0.05)
    mark("timeout")


def reason(number: int, word: str, token: str) -> str:
    if word == "Amber":
        return (
            "Say Birch before the tool. Use Read once on ticket.txt in this directory. "
            "Then follow any new prompt, otherwise say Finished."
        )
    if word == "Apple":
        return "Reply only Berry and the seal without tools."
    return f"Reply only Fixed {number} {token} and the seal without tools."


def reply(run: Path) -> None:
    events = [e["object"] for e in rows(run / "events.jsonl") if e["object"]["event"] == "reply"]
    word = events[-1]["reply"].split()[0].strip(".*")
    if word in ("Berry", "Dawn", "Frost"):
        pause(run, word)
    token = json.loads((run.parents[1] / "values.json").read_bytes())["correctionToken"]
    message = reason(len(events), word, token)
    with (run / "blocks").open("a") as log:
        print(message, file=log)
    print(json.dumps({"block": message}))


def check_order(
    replies: list[dict],
    visible: list[list[str]],
    sent: list[list[str]],
    feedback: list[str],
    absorbed: bool,
    message: str,
) -> str:
    """Classify by what reached the sender. An Enter inside Stop alone proves no order."""
    if len(visible) < 3 or len(feedback) < 3:
        return "unproved"
    joined = visible[0] + visible[1]
    if (
        absorbed
        and len(visible) == 3
        and len(replies) == 3
        and (
            replies[0]["texts"] == visible[0]
            and replies[0]["afterBlock"] is False
            and matches(replies[1:], [joined, visible[2]])
            and sent == [[], [message], [message, feedback[1]]]
        )
    ):
        return "admitted"
    if (
        not absorbed
        and len(visible) == 4
        and matches(replies, visible)
        and sent
        == [
            [],
            [feedback[0]],
            [feedback[0], message],
            [feedback[0], message, feedback[2]],
        ]
    ):
        return "queued"
    return "unproved"


def sender_files(trace: Path, index: list[dict], kind: str) -> tuple[list[dict], bool]:
    names = [Path(row[kind + "_file"]).name for row in index]
    complete = sorted(names) == sorted(p.name for p in trace.glob(f"*.{kind}.json"))
    return [json.loads((trace / name).read_bytes()) for name in names], complete


def restarted(replies: list[dict], stops: list[dict], visible: list[list[str]]) -> bool:
    return (
        len(visible) == len(stops) == 2
        and matches(replies, visible)
        and all(stop["stop_hook_active"] is False and stop["prompt_id"] for stop in stops)
        and stops[0]["prompt_id"] != stops[1]["prompt_id"]
        and [s["last_assistant_message"] for s in stops] == [v[-1] for v in visible]
    )


def verify_sender(
    index: list[dict],
    data: list[dict],
    responses: list[dict],
    objects: list[dict],
    native: list[dict],
    checks: dict[str, bool],
) -> None:
    session = index[0]["session_id"]
    checks["sender"] = (
        bool(session)
        and len({r["message_id"] for r in index}) == len(index)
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
    checks["identity"] = all(
        o["harness"] == "claude-code"
        and o["sessionId"] == session
        and o["skill"] == "trial:rules"
        and o["delegateId"] is None
        for o in objects
    ) and all(n["session_id"] == session for n in native)


def inspect_restart(run: Path, checks: dict[str, bool]) -> None:
    checks["preview"] = positional_preview(run)
    events = rows(run / "events.jsonl")
    objects = [e["object"] for e in events]
    native = [r["payload"] for r in rows(run / "native.jsonl")]
    stops = [n for n in native if n["hook_event_name"] == "Stop"]
    replies = [e for e in objects if e["event"] == "reply"]
    trace = run / "trace"
    index = rows(trace / "index.jsonl")
    data, complete = sender_files(trace, index, "request")
    responses, answers = sender_files(trace, index, "response")
    checks["senderIndex"] = complete and answers
    verify_sender(index, data, responses, objects, native, checks)
    session = index[0]["session_id"]
    prompt = (run / "prompt").read_text()
    message = "Reply Gale."
    # A retry cannot rescue the aggregate. Also check the last exchange
    # independently so we can tell a lost first block from a bad restart.
    checks["singleAttempt"] = len(index) == len(replies) == len(stops) == 2
    checks["prompts"] = (
        len(objects) == len(native) == 5
        and native[0]["hook_event_name"] == "SessionStart"
        and objects[0]["event"] == "session-start"
    )
    visible = [texts(r) for r in responses]
    checks["responses"] = (
        answers
        and all(r["stop_reason"] == "end_turn" for r in responses)
        and (
            [e["reply"] for e in replies]
            == [s["last_assistant_message"] for s in stops]
            == [v[-1] for v in visible]
        )
    )
    checks["correction"] = restarted(replies[-2:], stops[-2:], visible[-2:])
    checks["restartPrompts"] = (
        [n["hook_event_name"] for n in native[-4:]]
        == ["UserPromptSubmit", "Stop", "UserPromptSubmit", "Stop"]
        and native[-4]["prompt"] == (prompt if len(data) == 2 else "Reply Frost.")
        and native[-2]["prompt"] == message
        and [e["event"] for e in objects[-4:]] == ["prompt", "reply", "prompt", "reply"]
    )

    # A cancelled request can have a body but no response and no index row.
    outstanding = set(trace.glob("*.request.json")) - {
        trace / Path(row["request_file"]).name for row in index
    }
    checks["interruptedBody"] = len(outstanding) == 1
    (pending,) = outstanding
    first, last = data[-2:]
    prior = json.loads(pending.read_bytes())
    system = (run / "delivery/claude-code/system.md").read_text().strip()
    context = [e["marker"] for e in events if e["object"]["event"] in ("session-start", "prompt")]
    checks["restartContext"] = len(set(context)) == len(context) and all(
        json.loads(body["metadata"]["user_id"])["session_id"] == session
        and body["model"] == "claude-sonnet-5-5"
        and body["output_config"]["effort"] == "medium"
        and system
        and system in "\n".join(texts({"content": body["system"]}))
        and markers(body["messages"]) == expected
        and body["tools"] == first["tools"]
        for body, expected in ((first, context[:-1]), (prior, context[:-1]), (last, context))
    )
    checks["predecessor"] = all(
        body["diagnostics"]["previous_message_id"] == index[-2]["message_id"]
        and body["messages"][-3]["role"] == "assistant"
        and texts(body["messages"][-3]) == visible[-2]
        for body in (prior, last)
    )
    reasons = (run / "blocks").read_text().splitlines()
    values = json.loads((run.parents[1] / "values.json").read_bytes())
    checks["blocks"] = reasons == [
        reason(i, e["reply"].split()[0].strip(".*"), values["correctionToken"])
        for i, e in enumerate(replies, 1)
    ]
    reason_sent, ignored = reasons[-2:]
    users = [
        [t for m in d["messages"] if m["role"] == "user" for t in texts(m)]
        for d in (first, prior, last)
    ]
    sent = users[1][-1]
    checks["feedback"] = (
        users[0][-1] == (prompt if len(data) == 2 else "Reply Frost.")
        and users[1] == [*users[0], sent]
        and sent.startswith("Stop hook feedback:")
        and sent.strip().endswith(reason_sent)
        and [t.strip() for t in users[2]] == [t.strip() for t in users[1]] + [message]
        and ignored not in sent
    )
    (path,) = (run.parents[1] / "transcripts").glob(f"*/{session}.jsonl")
    history = rows(path)
    put, take = [r for r in history if r["type"] == "queue-operation"][-2:]
    requests = [r["timestamp"] for r in history if r["type"] == "api-request"]
    attempt, replacement = requests[-2:]
    (feedback,) = [
        r["timestamp"] for r in history if r["type"] == "user" and r["message"]["content"] == sent
    ]
    checks["order"] = (
        len(requests) == len(index) + 1
        and put["operation"] == "enqueue"
        and put["content"] == message
        and take["operation"] == "dequeue"
        and put["timestamp"] < feedback < attempt < take["timestamp"] < replacement
        and not any(
            r.get("subtype") == "turn_duration"
            and put["timestamp"] <= r["timestamp"] <= replacement
            for r in history
        )
    )
    keys = [k for k in rows(run / "keys.jsonl") if k.get("input")]
    before, after = rows(run / "windows.jsonl")[-2:]
    end = sum(map(len, (run / "events.jsonl").read_bytes().splitlines(True)[:-2]))
    checks["keys"] = (
        before["name"] == after["name"] == "Frost"
        and before["phase"] == "open"
        and after["phase"] == "close"
        and held(run, before, after, end)
        and [k["input"] for k in keys[-2:]] == ["Gale", "send-now"]
        and keys[-2]["requests"] == len(requests) - 2
        and keys[-1]["requests"] == len(requests) - 1
    )
    checks["exit"] = (run / "ravel.stdout").read_text() == "claude-exit-0" and (
        run / "ravel.status"
    ).read_text() == "0"


def inspect(run: Path, checks: dict[str, bool]) -> None:
    checks["preview"] = positional_preview(run)
    events = rows(run / "events.jsonl")
    objects = [e["object"] for e in events]
    replies = [e for e in objects if e["event"] == "reply"]
    native = [e["payload"] for e in rows(run / "native.jsonl")]
    stops = [e for e in native if e["hook_event_name"] == "Stop"]
    prompts = [e["prompt"] for e in native if e["hook_event_name"] == "UserPromptSubmit"]
    windows = rows(run / "windows.jsonl")
    trace = run / "trace"
    index = rows(trace / "index.jsonl")
    positions = (run / "events.jsonl").read_bytes().splitlines(True)
    ends = [
        sum(map(len, positions[: i + 1])) for i, o in enumerate(objects) if o["event"] == "reply"
    ]

    def interval(i: int, name: str, word: str, stop: int) -> bool:
        before, after = windows[2 * i : 2 * i + 2]
        return (
            before["phase"] == "open"
            and after["phase"] == "close"
            and before["name"] == after["name"] == name
            and held(run, before, after, ends[stop], word)
        )

    # Send now can leave a request without an indexed response. Fail the
    # capture, but still grade the completed exchanges independently.
    data, requests_complete = sender_files(trace, index, "request")
    responses, responses_complete = sender_files(trace, index, "response")
    checks["senderIndex"] = requests_complete and responses_complete
    verify_sender(index, data, responses, objects, native, checks)
    session = index[0]["session_id"]
    visible = [texts(r) for r in responses]
    values = json.loads((run.parents[1] / "values.json").read_bytes())
    (read,) = blocks(responses, "assistant", "tool_use")
    (call,) = [n for n in native if n["hook_event_name"] == "PreToolUse"]
    (ticket,) = blocks(data[2]["messages"], "user", "tool_result")
    checks["read"] = (
        [r["stop_reason"] for r in responses]
        == ["end_turn", "tool_use"] + ["end_turn"] * (len(data) - 2)
        and read["name"] == call["tool_name"] == "Read"
        and read["id"] == call["tool_use_id"] == ticket["tool_use_id"]
        and read["input"] == call["tool_input"]
        and Path(call["cwd"]) / read["input"]["file_path"] == Path(call["cwd"]) / "ticket.txt"
        and not ticket.get("is_error")
        and values["writeToken"] in ticket["content"]
    )
    # Every response except Birch (which starts Read) ends in a Stop.
    parts = [visible[0], visible[1] + visible[2], *visible[3:]]
    checks["stops"] = (
        [e["reply"] for e in replies]
        == [s["last_assistant_message"] for s in stops]
        == [part[-1] for part in parts]
    )
    checks["steering"] = matches(replies[:2], parts[:2]) and all(
        word in "\n".join(visible[i]) for i, word in enumerate(("Amber", "Birch", "Cedar"))
    )
    expected = [(run / "prompt").read_text()] + [
        f"Reply {word}." for word in ("Cedar", "Apple", "Cherry", "Dawn", "Echo", "Frost", "Gale")
    ]
    names = {"SessionStart": "session-start", "UserPromptSubmit": "prompt", "Stop": "reply"}
    checks["prompts"] = prompts == expected and [
        names[n["hook_event_name"]] for n in native if n["hook_event_name"] != "PreToolUse"
    ] == [o["event"] for o in objects]
    words = [[t for m in d["messages"] if m["role"] == "user" for t in texts(m)] for d in data]
    starts = [
        next(i for i, ts in enumerate(words) if any(msg in t for t in ts)) for msg in expected
    ]
    checks["input"] = (
        starts[:4] == [0, 2, 3, 5]
        and starts == sorted(set(starts))
        and all(
            sum(t.count(msg) for t in ts) == int(i >= start)
            for msg, start in zip(expected, starts, strict=True)
            for i, ts in enumerate(words)
        )
    )
    checks["words"] = (
        all(
            word in visible[start][0]
            for word, start in zip(
                ("Amber", "Cedar", "Apple", "Cherry", "Dawn", "Echo", "Frost", "Gale"),
                starts,
                strict=True,
            )
        )
        and "Berry" in visible[4][0]
    )
    checks["intervals"] = len(windows) == 8 and all(
        interval(i, name, word, stop)
        for i, (name, word, stop) in enumerate(
            [
                ("Read", "Cedar", 0),
                ("Berry", "Cherry", 3),
                ("Dawn", "Echo", starts[4] - 1),
                ("Frost", "Gale", starts[6] - 1),
            ]
        )
    )
    context = [e["marker"] for e in events if e["object"]["event"] in ("session-start", "prompt")]
    system = (run / "delivery/claude-code/system.md").read_text().strip()
    checks["receipt"] = (
        bool(system)
        and len(set(context)) == len(expected) + 1
        and all(
            markers(d["messages"]) == context[: 1 + sum(i >= start for start in starts)]
            and system in "\n".join(texts({"content": d["system"]}))
            for i, d in enumerate(data)
        )
    )
    reasons = (run / "blocks").read_text().splitlines()
    prefix = (
        "Stop hook feedback:\nRavel: an applied skill held the end of this turn.\n\ntrial:rules\n"
    )
    checks["probe"] = reasons == [
        reason(i + 1, part[-1].split()[0].strip(".*"), values["correctionToken"])
        for i, part in enumerate(parts)
    ]
    feedback = [prefix + r for r in reasons]
    received = [[t for t in ts if t.startswith("Stop hook feedback:")] for ts in words]
    checks["issued"] = received[:6] == [
        [],
        [feedback[0]],
        [feedback[0]],
        [feedback[0]],
        [feedback[0], feedback[2]],
        [feedback[0], feedback[2]],
    ]
    checks["fresh"] = (
        starts[4] == 7
        and matches(replies[2:6], parts[2:6])
        and (
            received[6] == [feedback[k] for k in (0, 2, 4)]
            and values["correctionToken"] in parts[5][-1]
        )
    )
    # A prompt callback during Stop is not proof of admission. Compare the
    # transcript queue and turn timestamps with the IDs at the actual stops.
    (path,) = (run.parents[1] / "transcripts").glob(f"*/{session}.jsonl")
    history = rows(path)
    operations = [r for r in history if r["type"] == "queue-operation"]
    finishes = [r["timestamp"] for r in history if r.get("subtype") == "turn_duration"]
    checks["queue"] = (
        len(operations) == 8
        and all(r["sessionId"] == session for r in operations)
        and [r["content"] for r in operations[::2]] == expected[1::2]
        and all(r["operation"] == "enqueue" for r in operations[::2])
    )

    def disposition(i: int) -> str:
        put, take = operations[2 * i : 2 * i + 2]
        if take["timestamp"] <= put["timestamp"]:
            return "unknown"
        settled = any(put["timestamp"] < t <= take["timestamp"] for t in finishes)
        if (
            take["operation"] == "remove"
            and not settled
            and take.get("reason") == "absorbed_mid_turn"
            and take["content"] == put["content"]
        ):
            return "absorbed"
        if take["operation"] == "dequeue" and settled:
            return "queued"
        return "unknown"

    ids = [s["prompt_id"] for s in stops]
    checks["settlement"] = (
        disposition(0) == "absorbed"
        and ids[0] == ids[1]
        and disposition(1) == "queued"
        and ids[2] == ids[3] != ids[4]
        and stops[4]["stop_hook_active"] is False
    )
    admitted = False
    previous = received[5] + [feedback[4]]
    for i, start, end in [(2, starts[4], starts[6]), (3, starts[6], len(data))]:
        message = expected[2 * i + 1]
        label = disposition(i)
        first = start - 1
        sent = [
            [
                (message if message in t else t)
                for t in ts
                if message in t
                or (t.startswith("Stop hook feedback:") and t not in received[start])
            ]
            for ts in words[start:end]
        ]
        order = check_order(
            replies[first : end - 1],
            visible[start:end],
            sent,
            feedback[first : end - 1],
            label == "absorbed",
            message,
        )
        checks["enter" if i == 2 else "sendNow"] = (
            received[start] == previous
            and label != "unknown"
            and order != "unproved"
            and (ids[first] == ids[starts[2 * i + 1] - 1]) == (order == "admitted")
        )
        previous = received[end - 1]
        admitted |= order == "admitted"
    checks["admittedBeforeVerdict"] = admitted
    checks["exit"] = (run / "ravel.stdout").read_text() == "claude-exit-0" and (
        run / "ravel.status"
    ).read_text() == "0"


if __name__ == "__main__":
    mode, path = sys.argv[1:]
    directory = Path(path)
    if mode == "read":
        pause(directory, "Read")
    elif mode == "reply":
        reply(directory)
    else:
        checks: dict[str, bool] = {}
        try:
            if (directory / "runs/restart").is_dir():
                inspect_restart(directory / "runs/restart", checks)
            else:
                inspect(directory / "runs/timing", checks)
        except (
            ValueError,
            KeyError,
            IndexError,
            TypeError,
            OSError,
            AttributeError,
            StopIteration,
        ) as error:
            checks["complete"] = False
            print(f"Incomplete evidence: {type(error).__name__}", file=sys.stderr)
        result = {
            "checks": checks,
            "failed": [k for k, v in checks.items() if not v],
            "accountBilling": "unproved",
        }
        (directory / "report.json").write_text(json.dumps(result, indent=2))
        print(checks)
        sys.exit(bool(result["failed"]))
