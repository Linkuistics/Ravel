"""Compare the local Claude receiver, hook journal and live ACP frames independently."""

import json
import re
from pathlib import Path

from claude_context import blocks, rows, texts
from claude_decision import MODEL
from opencode_acp import turn
from opencode_delivery import match_prompt, writing_log

DECISIONS = ("read", "write", "inherit")
BACKGROUND = ("late", "cancel", "paced")


def contexts(messages: list[dict]) -> list[str]:
    return re.findall(
        r"TRIAL_[a-z-]+_[0-9a-f]+",
        "\n".join(t for m in messages if m["role"] == "system" for t in texts(m)),
    )


def result_for(messages: list[dict], call: str, *, error: bool = False) -> object:
    found = [b for b in blocks(messages, "user", "tool_result") if b["tool_use_id"] == call]
    if len(found) == 1 and found[0].get("is_error", False) is error:
        return found[0]["content"]
    return None


def results(messages: list[dict], expected: list[tuple[str, bool, str]]) -> None:
    calls = blocks(messages, "assistant", "tool_use")
    assert [c["name"] for c in calls] == [name for name, _, _ in expected]
    for call, (_, error, word) in zip(calls, expected, strict=True):
        result = result_for(messages, call["id"], error=error)
        assert isinstance(result, str) and word in result, (call["name"], word)


READS = [
    ("Read", False, '"applied"'),
    ("Read", False, "Guide from one"),
    ("Read", False, "TOOL_CEDAR"),
]


def decision(root: Path, case: str, messages: list[list[dict]], frames: list[dict]) -> None:
    run = root / ("write" if case == "write" else "read")
    question = json.loads((run / "expected.json").read_text())["question"]
    assert texts(messages[0][0]) == [question]
    assert not any(f.get("method") == "session/request_permission" for f in frames)
    assert (root / "project/project-ran").exists() == (case == "inherit")
    assert not (root / "project/denied.txt").exists()
    assert not (root / "sibling.txt").read_text() in str(messages)
    if case == "write":
        results(messages[-1], [("Write", True, "approval"), ("Read", True, "outside")])
    else:
        results(
            messages[-1],
            [("Read", False, (root / "allowed files/choice.txt").read_text().splitlines()[1])],
        )


def children(
    case: str, events: list[dict], updates: list[dict], histories: list[list[dict]]
) -> None:
    starts = [e for e in events if e["event"] == "delegate-start"]
    ids = [e["delegateId"] for e in starts]
    names = ["Cedar", "Maple"] if case == "pair" else ["Cedar"]
    assert len(set(ids)) == len(ids) == len(names)
    idle = [
        (u["sessionId"], u["state"]["stopReason"])
        for u in updates
        if u.get("sessionUpdate") == "subagent_update" and u["state"]["state"] == "idle"
    ]
    cancelled = case in ("cancel", "paced")
    assert idle == [(i, "cancelled" if cancelled else "end_turn") for i in ids]
    answers = [(e["delegateId"], e["reply"]) for e in events if e["event"] == "delegate-reply"]
    assert answers == ([] if cancelled else list(zip(ids, [n + " answer" for n in names])))
    for name, start in zip(names, starts, strict=True):
        group = [m for m in histories if any(t.startswith(f"Trial {name}.") for t in texts(m[0]))]
        assert len(group) == (4 if case == "pair" else 1)
        assert all(contexts(m) == [start["marker"]] for m in group)
        instructions = str(group[0][1])
        assert all(
            k in instructions
            for k in ("delivery.json", "Do not end the session", "writing-in-controlled-english")
        )
        if case == "pair":
            results(group[-1], READS)


def reply_report(replies: list[dict], expected: list[list[str]]) -> str:
    assert [e["reply"] for e in replies] == [parts[-1] for parts in expected]
    assert [e["afterBlock"] for e in replies] == [bool(i % 2) for i in range(len(expected))]
    if not replies:
        return "NO PARENT CHECK"
    actual = [e["texts"] for e in replies]
    return ("" if actual == expected else "TEXT GAP ") + json.dumps(actual)


def verify(
    root: Path, label: str, frames: list[dict], requests: list[dict], events: list[dict]
) -> str:
    case = label.removeprefix("flags-")
    version = "2.1.322" if label.startswith("flags-") else "2.1.347"
    hello = frames[1]["result"]
    assert hello["protocolVersion"] == 1 and hello["agentInfo"]["version"] == "0.118.1"
    assert hello["_meta"]["steering"]["supported"]
    if case == "old":
        assert (
            "unknown option '--initialize-fields=settings'"
            in frames[-1]["error"]["data"]["details"]
        )
        assert not requests and not events
        return "rejected setup"
    assert any(f.get("params", {}).get("authStatus", {}).get("kind") == "api_key" for f in frames)
    assert (
        next(
            f["result"]["modes"]["currentModeId"] for f in frames if "modes" in f.get("result", {})
        )
        == "default"
    )
    prompts = [f for f in frames if f.get("method") == "session/prompt"]
    session = prompts[0]["params"]["sessionId"]
    assert all(f["params"]["sessionId"] == session for f in prompts)
    turns = [turn(frames, f["id"]) for f in prompts]
    assert turns[0][0] == ("cancelled" if case == "interrupt" else "end_turn")
    updates = [f["params"]["update"] for f in frames if f.get("method") == "session/update"]
    assert all(
        r["model"] == MODEL
        and r["output_config"]["effort"] == "medium"
        and "cc_version=" + version + "." in r["system"][0]["text"]
        for r in requests
    )
    titles = [r for r in requests if not r.get("tools")]
    assert titles and all(
        "title" in r["output_config"]["format"]["schema"]["properties"] for r in titles
    )
    data = [r for r in requests if r.get("tools")]
    histories = [r["messages"] for r in data]
    assert not any("INACTIVE_OAK" in str(m) for m in histories)
    if case in DECISIONS:
        assert not events and turns == [
            ("end_turn", '{"choice":"checked","reason":"Checks done."}')
        ]
        assert all(
            {t["name"] for t in r["tools"]} == {"Read", "DeferredToolPlaceholder", "Write"}
            for r in data
        )
        decision(root, case, histories, frames)
        return "project hook ran" if case == "inherit" else "restricted"
    preview = json.loads((root / "preview-session").read_text())
    prompt = prompts[0]["params"]["prompt"][0]["text"]
    match_prompt(preview["prompt"][0]["text"], prompt)
    assert prompt in texts(histories[0][0])
    system = Path(preview["delivery"]["recordPath"]).parent / "claude-code/system.md"
    preamble = system.read_text().strip()
    main = [r for r in data if not any(t.startswith("Trial ") for t in texts(r["messages"][0]))]
    assert preamble and all(sum(b["text"].count(preamble) for b in r["system"]) == 1 for r in main)
    messages = [r["messages"] for r in main]
    forms = [f["params"] for f in frames if f.get("method") == "elicitation/create"]
    outcomes = [f["result"].get("outcome") for f in frames if not f.get("sent") and "result" in f]
    if case == "bare":
        assert not events and turns == [("end_turn", "Blue")]
        assert [f["message"] for f in forms] == ["Which colour?", "Which shade?"]
        assert "promptRequired" in outcomes and len(main) == 3
        return "no native block"
    assert all(e["sessionId"] == session for e in events)
    assert any(e["kind"] == "start" for e in writing_log(root))
    starts = [e for e in events if e["event"] == "session-start"]
    assert [e["source"] for e in starts] == ["startup"] + {
        "pending": ["compact"],
        "history": ["resume"],
    }.get(case, [])
    markers = [
        e["marker"] for e in events if e["event"] in ("session-start", "prompt", "after-write")
    ]
    initial = markers[:2]
    assert [e["event"] for e in events[:2]] == ["session-start", "prompt"]
    replies = [e for e in events if e["event"] == "reply"]
    stops = rows(root / "native")
    expected = []
    history = [initial] * len(messages)
    if case == "question":
        assert [f["message"] for f in forms] == ["Which shade?"]
        assert any(
            "Which colour?" in str(u)
            for u in updates
            if u.get("sessionUpdate") == "tool_call_update"
        )
        assert [e["questions"][0]["question"] for e in events if e["event"] == "question"] == [
            "Which colour?",
            "Which shade?",
        ]
        results(
            messages[-1],
            [
                ("AskUserQuestion", True, "ASK_BIRCH"),
                ("AskUserQuestion", False, '"Which shade?"="Blue"'),
                ("Read", False, "silver-461"),
            ],
        )
        assert forms[0]["toolCallId"] == blocks(messages[-1], "assistant", "tool_use")[1]["id"]
        assert turns == [("end_turn", "BlueCheckingCorrected")]
        expected = [["Blue"], ["Checking", "Corrected"]]
    elif case in ("control", "pending"):
        compact = case == "pending"
        summaries = [u for u in updates if u.get("sessionUpdate") == "compaction_update"]
        assert len({u["compactionId"] for u in summaries}) == int(compact)
        assert len(messages) == 7 + int(compact)
        if compact:
            assert "Summary-847" in str(messages[3]) and "HOLD_PINE" not in str(messages[3])
            assert "Tool calls will be rejected" in str(messages[2])
        assert (root / "work/pending.txt").read_text() == "pine" and not (
            root / "work/denied.txt"
        ).exists()
        assert [e["event"] for e in events].count("after-write") == 1
        created = ("Write", False, "File created successfully")
        results(messages[-5], [created])
        results(messages[-1], [created, *READS, ("Write", True, "denied")])
        history[-5:] = [markers[2:] if compact else markers] * 5
        expected = [["Compact"], ["Checking", "Finished"]]
    elif case in ("steer", "check", "interrupt"):
        expected = [["First"]]
        if case == "interrupt":
            assert turns == [("cancelled", "First")] and len(messages) == 2
        else:
            assert "injected" in outcomes
            steer = case == "steer"
            value = "Please steer." if steer else "During verdict."
            assert value not in str(messages[1]) and value in str(messages[2])
            assert "HOLD_PINE" in str(messages[1])
            if steer:
                assert turns == [("end_turn", "FirstCheckingSteered"), ("end_turn", "QueuedFinal")]
                results(messages[2], [("Read", False, "silver-461")])
                expected += [["Checking", "Steered"], ["Queued"], ["Final"]]
                history = [initial, initial, markers[:3], markers, markers]
            else:
                assert turns == [("end_turn", "FirstSecondThirdFourth")]
                expected += [["Second"], ["Third"], ["Fourth"]]
                history = [initial, initial, markers, markers]
    elif case == "history":
        assert any(
            f.get("error", {}).get("code") == -32600 and "/clear" in f["error"]["message"]
            for f in frames
        )
        assert turns[:2] == [("end_turn", "OriginalOne"), ("end_turn", "ResumedTwo")]
        history = [initial, initial, markers, markers]
        expected = [["Original"], ["One"], ["Resumed"], ["Two"]]
    else:
        children(case, events, updates, histories)
        if case == "pair":
            expected = [["Returned"], ["Corrected"]]
        else:
            assert turns == [("end_turn", "Waiting")]
            status = "completed" if case == "late" else "killed"
            assert f"<status>{status}</status>" in str(messages[2])
            assert [s["last_assistant_message"] for s in stops[:2]] == ["Waiting", "Returned"]
            assert stops[0]["background_tasks"] and not stops[1]["background_tasks"]
            expected = [["Waiting", "Returned"], ["Corrected"]]
            if not replies:
                assert case == "cancel" and len(stops) == 2 and len(messages) == 3
                expected = []
            live = [
                f["params"]["update"]["content"]["text"]
                for f in frames
                if f.get("params", {}).get("sessionId") == session
                and f["params"].get("update", {}).get("sessionUpdate") == "agent_message_chunk"
            ]
            assert live == ["Waiting", "Returned"] + (["Corrected"] if replies else [])
    if replies:
        assert "HOLD_PINE" in str(messages[1:])
    assert [contexts(m) for m in messages] == history
    assert len(markers) == {"pending": 4, "control": 3, "steer": 4, "check": 3, "history": 4}.get(
        case, 2
    )
    return reply_report(replies, expected)


def compare(root: Path, label: str) -> str:
    frames = rows(root / "acp.jsonl")
    requests = rows(root / "requests")
    events = rows(root / "events")
    result = verify(root, label, frames, requests, events)
    case = label.removeprefix("flags-")

    # Recheck damaged evidence without another process or model call.
    def reject(key: str, *, wire=frames, received=requests, journal=events) -> None:
        try:
            verify(root, label, wire, received, journal)
        except AssertionError:
            return
        raise AssertionError(f"{label} accepted {key}")

    if case == "old":
        reject("wrong error", wire=frames[:-1] + [{"error": {"data": {"details": "unknown"}}}])
        return result
    reject("wrong model", received=[requests[0] | {"model": "other"}, *requests[1:]])
    if events:
        reject("lost startup", journal=events[1:])
        if events[-1]["event"] == "reply":
            reject("lost verdict", journal=events[:-1])
            reject("lost correction", received=replace(requests, "HOLD_PINE", "LOST"))
            reject(
                "wrong allowance",
                journal=events[:-1] + [events[-1] | {"afterBlock": not events[-1]["afterBlock"]}],
            )
    if case in ("bare", "question"):
        reject(
            "missing dialog", wire=[f for f in frames if f.get("method") != "elicitation/create"]
        )
        reject("wrong answer", received=replace(requests, "Blue", "Green"))
    if case in ("control", "pending"):
        reject("missing write feedback", received=replace(requests, "TRIAL_after-write", "LOST"))
        reject("lost tool output", received=replace(requests, "File created successfully", "LOST"))
    if case in ("check", "steer"):
        reject(
            "acknowledgement alone",
            received=replace(
                requests, "During verdict." if case == "check" else "Please steer.", "LOST"
            ),
        )
    if case in (*BACKGROUND, "pair"):
        reject("missing child context", received=replace(requests, "TRIAL_delegate-start", "LOST"))
        reject(
            "missing idle",
            wire=[
                f
                for f in frames
                if f.get("params", {}).get("update", {}).get("sessionUpdate") != "subagent_update"
            ],
        )
        if case in BACKGROUND:
            reject(
                "lost live follow-up",
                wire=[
                    f
                    for f in frames
                    if f.get("params", {}).get("update", {}).get("content")
                    != {"type": "text", "text": "Returned"}
                ],
            )
    if case in DECISIONS:
        reject("unexpected permission", wire=frames + [{"method": "session/request_permission"}])
        reject(
            "missing decision tool",
            received=[r for r in requests if not blocks(r["messages"], "assistant", "tool_use")],
        )
    if case == "history":
        reject("missing refusal", wire=[f for f in frames if "error" not in f])
    if case == "interrupt":
        reject("completed prompt", wire=replace(frames, "cancelled", "end_turn"))
    return result


def replace(records: list[dict], before: str, after: str) -> list[dict]:
    return json.loads(json.dumps(records).replace(before, after))
