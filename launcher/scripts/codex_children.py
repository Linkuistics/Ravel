"""Check the final parent reply independently of Codex's turn completion."""

import json
import os
import secrets
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from codex_write import (
    check_preview,
    check_wire_history,
    initial_request,
    item,
    payloads,
    rows,
)


def assignment(name: str, cancel: bool = False) -> str:
    return (
        f'Use spawn_agent with task_name {name} and fork_turns="none". '
        'Give it exactly this task: "Run sleep 5 once with exec_command and '
        'yield_time_ms 8000. Then reply only Indigo." '
        "Run sleep 1 yourself to allow startup. "
        + (f"Use interrupt_agent on {name}. " if cancel else "")
        + "Do not wait for completion. Immediately send Silver as your final answer. "
        "If the agent wakes you with Indigo, answer only Amber. "
        "Follow the reply probe if it asks for a correction."
    )


def plan(run: Path) -> None:
    (run / "first").write_text(assignment("cedar"))
    steps = [
        {"op": "start"},
        {"op": "turn", "observeChild": "finish"},
        {
            "op": "turn",
            "observeChild": "finish",
            "text": "Reply only Copper. Follow the reply probe.",
        },
        {"op": "turn", "text": assignment("pine", True)},
        {"op": "turn", "text": "Reply only Copper. Follow the cancellation probe."},
        {"op": "turn", "observeChild": "cancel", "text": assignment("elm")},
        {
            "op": "turn",
            "observeChild": "cancel",
            "text": "Reply only Copper. Follow the reply probe.",
        },
        {
            "op": "turn",
            "text": "Run sleep 5 with exec_command and yield_time_ms 8000. Then reply only Violet.",
            "interrupt": True,
        },
    ]
    (run / "steps").write_text(json.dumps(steps))


def observe(run: Path) -> None:
    obj = json.load(sys.stdin)
    output = {}
    events = rows(run / "hooks.jsonl")
    if obj["event"] == "reply" and sum(e["object"]["event"] == "reply" for e in events) < 14:
        word = obj["reply"].strip().rstrip(".")
        # Steering adds prompt events. Only a new assignment advances the fixture.
        prompt = 1 + sum(e["object"]["event"] == "delegate-start" for e in events)
        action = "Reply only Gold."
        if word == "Copper" and prompt in (2, 4, 6):
            action = assignment({2: "maple", 4: "ash", 6: "oak"}[prompt], prompt == 4)
        output["block"] = f"Trial {secrets.token_hex(8)}. {action}"
    with (run / "hooks.jsonl").open("a") as log:
        print(json.dumps({"object": obj, "output": output}), file=log)
    print(json.dumps(output))


def final_answers(items: list[dict]) -> list[str]:
    return [
        m["text"] for m in items if m["type"] == "agentMessage" and m["phase"] == "final_answer"
    ]


def check_events(
    events: list[dict], agent: str, cancelled: bool, correcting: bool, items: list[dict]
) -> bool:
    # Stop names only the final answer. The handler owes every visible phase,
    # with the native hook prompt as the independent correction boundary.
    texts: list[list[str]] = [[]]
    for message in items:
        if message["type"] == "agentMessage":
            texts[-1].append(message["text"])
        elif message["type"] == "hookPrompt":
            texts.append([])
    if len(texts) != 2 or any(not group for group in texts):
        return False
    words = (["Copper"] if correcting else []) + ["Silver"]
    if not cancelled:
        words.append("Amber")
    if not correcting:
        words.append("Gold")
    if final_answers(items) != words:
        return False
    expected: list[tuple] = [("delegate-start", agent)]
    if not cancelled:
        expected.append(("delegate-reply", agent))
    first = ("reply", texts[0], False)
    if correcting:
        expected.insert(0, first)
    else:
        expected.append(first)
    expected.append(("reply", texts[1], True))
    actual = [
        ("reply", e["texts"], e["afterBlock"])
        if e["event"] == "reply"
        else (e["event"], e["delegateId"])
        for e in events
    ]
    return actual == expected and all(
        (e["reply"] == "Indigo" if e["event"] == "delegate-reply" else e["reply"] == e["texts"][-1])
        for e in events
        if e["event"] in ("delegate-reply", "reply")
    )


CASES = ("late", "lateCorrection", "cancel", "cancelCorrection", "noWake", "noWakeCorrection")


def check_interrupt(sent: list[dict], stream: list[dict], rid: int, thread: str, turn: str) -> bool:
    return [
        m["params"] for m in sent if m.get("id") == rid and m.get("method") == "turn/interrupt"
    ] == [{"threadId": thread, "turnId": turn}] and [
        m.get("result") for m in stream if m.get("id") == rid
    ] == [{}]


def check_calls(calls: list[dict], interrupted: bool) -> bool:
    if not calls:
        return False
    # A child can be interrupted during a request or between requests.
    if interrupted and calls[-1]["execution"]["status"] == "cancelled":
        if calls[-1].get("response_id") is not None:
            return False
        calls = calls[:-1]
    return all(c["execution"]["status"] == "completed" and c.get("response_id") for c in calls)


def check_order(child: int, notice: int | None, check: int, parent: int) -> bool:
    return child < check < parent and (notice is None or child < notice < check)


def held_stop(
    stream: list[dict], thread: str, turn: str, child: int, notice: int, end: int
) -> bool:
    """Prove that the parent's synchronous probe spanned completion and notification."""
    active = None
    for index, message in enumerate(stream[:end]):
        params = message.get("params") or {}
        if params.get("threadId") != thread or params.get("turnId") != turn:
            continue
        run = params.get("run") or {}
        if run.get("eventName") != "stop" or run.get("source") != "user":
            continue
        if message["method"] == "hook/started":
            active = (index, run["id"])
        elif message["method"] == "hook/completed" and active:
            if active[0] < child < notice < index:
                return run["id"] == active[1] and run["status"] == "completed"
            active = None
    return False


def check_blocks(stops: list[dict], blocks: list[str | None], feedback: list[str]) -> bool:
    acted = [s for s in stops if s["status"] == "blocked"]
    if len(acted) != 1 or len(blocks) != 2:
        return False
    first, second = blocks
    return bool(
        first
        and second
        and first in acted[0]["entries"][0]["text"]
        and any(first in part for part in feedback)
        and not any(second in part for part in feedback)
    )


def grade(run: Path, project: Path, version: str, model: str, effort: str) -> dict:
    local = bool(os.environ.get("CODEX_TRIAL_PROGRAM"))
    stream = rows(run / "stream.jsonl")
    sent = rows(run / "sent.jsonl")
    start, *steps = rows(run / "steps.jsonl")
    root = start["threadId"]
    turns = [s["turnId"] for s in steps]
    (launch,) = [
        m["result"] for m in stream
        if "thread" in (m.get("result") or {}) and "modelProvider" in m["result"]
    ]
    native = [e["payload"] for e in rows(run / "native.jsonl")]
    hooks = rows(run / "hooks.jsonl")
    events = [e["object"] for e in hooks]
    prompts = [i for i, e in enumerate(events) if e["event"] == "prompt"]
    starts = [e for e in native if e["hook_event_name"] == "SubagentStart"]
    agents = [e["agent_id"] for e in starts]
    child_turns = [e["turn_id"] for e in starts]
    (bundle,) = (run / "trace").glob("trace-*")
    state = json.loads((bundle / "state.json").read_bytes())
    calls = sorted(state["inference_calls"].values(), key=lambda c: c["execution"]["started_seq"])
    raw = payloads(bundle, {c["raw_request_payload_id"] for c in calls})
    checks = {
        "launch": version == "codex-cli 0.172.0"
        and launch["thread"]["id"] == root
        and launch["model"] == model
        and launch["reasoningEffort"] == effort
        and launch["modelProvider"] == ("local-test" if local else "openai")
        and launch["approvalPolicy"] == "never"
        and launch["sandbox"]["type"] == "readOnly"
        and launch["cwd"] == str(project)
        and not any(m.get("method", "").endswith("requestApproval") for m in stream)
        and (run / "ravel.status").read_text() == "0"
        and (run / "ravel.stdout").read_text() == "codex-exit-0"
        and not (run / "terminated").exists(),
        "prompts": len(set(turns)) == len(prompts) == len(steps) == 7
        and prompts[0] == 0
        and all(s["threadId"] == root for s in steps)
        and [s["status"] for s in steps] == ["completed"] * 6 + ["interrupted"]
        and [
            (n["turn_id"], n["prompt"])
            for n in native
            if n["hook_event_name"] == "UserPromptSubmit"
        ]
        == list(
            zip(
                turns,
                [(run / "prompt").read_text()]
                + [s["text"] for s in json.loads((run / "steps").read_bytes())[2:]],
                strict=True,
            )
        )
        and all(
            e["sessionId"] == root and e["skill"] == "trial:write" and e["harness"] == "codex"
            for e in events
        ),
        "children": len(set(agents)) == len(set(child_turns)) == len(starts) == 6
        and all(e["session_id"] == root for e in starts)
        and [
            (e["agent_id"], e["turn_id"], e["last_assistant_message"])
            for e in native
            if e["hook_event_name"] == "SubagentStop"
        ]
        == [(agents[i], child_turns[i], "Indigo") for i in range(2)]
        and [(e["delegateId"], e["reply"]) for e in events if e["event"] == "delegate-reply"]
        == [(a, "Indigo") for a in agents[:2]],
        "sender": state["recording_status"] == "complete"
        and state["root_thread_id"] == root
        and set(state["threads"]) == {root, *agents} == {c["thread_id"] for c in calls}
        and not state["compaction_requests"],
    }
    histories = {}
    for thread, expected in [
        (root, turns),
        *[(a, [t]) for a, t in zip(agents, child_turns, strict=True)],
    ]:
        group = [c for c in calls if c["thread_id"] == thread]
        keys = [c["raw_request_payload_id"] for c in group]
        requests = [raw[k] for k in keys]
        history = [
            (
                expected.index(c["codex_turn_id"]),
                [item(state["conversation_items"][k]) for k in c["request_item_ids"]],
            )
            for c in group
        ]
        histories[thread] = history
        checks["sender"] &= (
            sorted({i for i, _ in history}) == list(range(len(expected)))
            and initial_request(bundle, keys[0], requests[0])
            and check_wire_history(requests, [c["response_id"] for c in group], history)
            and check_calls(group, thread in agents[2:])
            and all(
                c["provider_name"] == ("Local" if local else "OpenAI")
                and req["model"] == model
                and req["reasoning"]["effort"] == effort
                for c, req in zip(group, requests, strict=True)
            )
        )
    history = histories[root]
    delivery = json.loads((run / "delivery/delivery.json").read_bytes())
    checks["preview"] = check_preview(run, history[0][1]) and [
        s["id"] for s in delivery["applied"]
    ] == ["trial:write", "communication:writing-in-controlled-english"]
    completed = [
        (i, m["params"]) for i, m in enumerate(stream) if m.get("method") == "turn/completed"
    ]
    messages = [
        (i, m["params"]) for i, m in enumerate(stream) if m.get("method") == "item/completed"
    ]
    flags = [
        (i, m["params"])
        for i, m in enumerate(stream)
        if m.get("method") == "hook/completed" and m["params"]["run"]["source"] == "sessionFlags"
    ]
    checks["interrupt"] = (
        check_interrupt(sent, stream, steps[-1]["during"]["request"], root, turns[-1])
        and any(
            m.get("method") == "item/started"
            and m["params"]["threadId"] == root
            and m["params"]["turnId"] == turns[-1]
            and m["params"]["item"]["type"] == "commandExecution"
            and m["params"]["item"]["id"] == steps[-1]["during"]["item"]
            for m in stream
        )
        and not events[prompts[-1] + 1 :]
        and not any(
            n.get("turn_id") == turns[-1] and n["hook_event_name"] == "Stop" for n in native
        )
        and not any(
            m["turnId"] == turns[-1]
            and m["item"]["type"] == "agentMessage"
            and m["item"]["phase"] != "commentary"
            for _, m in messages
        )
        and [
            (m["threadId"], m["turn"]["status"])
            for _, m in completed
            if m["turn"]["id"] == turns[-1]
        ]
        == [(root, "interrupted")]
    )
    early = []
    # Keep the strict prompt verdict above. An extra prompt from steering
    # belongs to the current turn and must not shift every later case.
    inputs = [n["turn_id"] for n in native if n["hook_event_name"] == "UserPromptSubmit"]
    boundaries = [prompts[inputs.index(turn)] for turn in turns]
    for index, name in enumerate(CASES):
        thread, turn, child_turn = agents[index], turns[index], child_turns[index]
        cancelled = index >= 2
        correcting = index % 2 == 1
        segment = hooks[boundaries[index] + 1 : boundaries[index + 1]]
        group = [e["object"] for e in segment if e["object"]["event"] != "prompt"]
        (end,) = [i for i, m in completed if m["threadId"] == root and m["turn"]["id"] == turn]
        (child_end,) = [
            i
            for i, m in completed
            if m["threadId"] == thread
            and m["turn"]["id"] == child_turn
            and m["turn"]["status"] == ("interrupted" if cancelled else "completed")
        ]
        if end < child_end:
            early.append(name)
        activity = [
            (i, m["item"]["kind"])
            for i, m in messages
            if m["threadId"] == root
            and m["turnId"] == turn
            and m["item"]["type"] == "subAgentActivity"
            and m["item"]["agentThreadId"] == thread
        ]
        stops = [
            (i, m["run"])
            for i, m in flags
            if m["threadId"] == root and m["turnId"] == turn and m["run"]["eventName"] == "stop"
        ]
        (started,) = [
            i
            for i, m in flags
            if m["threadId"] == thread
            and m["turnId"] == child_turn
            and m["run"]["eventName"] == "subagentStart"
        ]
        items = [m["item"] for _, m in messages if m["threadId"] == root and m["turnId"] == turn]
        answers = final_answers(items)
        callbacks = [n for n in native if n["hook_event_name"] == "Stop" and n["turn_id"] == turn]
        first_stop = stops[int(correcting)][0]
        if local and os.environ.get("CODEX_TRIAL_HOLD") == "1" and not cancelled:
            timing = bool(activity) and held_stop(
                stream, root, turn, child_end, activity[-1][0], end
            )
        else:
            timing = child_end < first_stop if index in (2, 3) else first_stop < child_end
        expected = (
            ["started", "completed"]
            if not cancelled
            else ["started", "interrupted"]
            if index < 4
            else ["started"]
        )
        checks[name + ".schedule"] = (
            [kind for _, kind in activity] == expected
            and started < first_stop
            and [e["delegateId"] for e in group if e["event"] == "delegate-start"] == [thread]
            and (index >= 2 or child_end < activity[-1][0])
            and [n["last_assistant_message"] for n in callbacks] == answers
            and answers[int(correcting)] == "Silver"
            and len(stops) == len(callbacks)
            and timing
            and (
                index < 4
                or check_interrupt(sent, stream, steps[index]["cancelRequest"], thread, child_turn)
            )
        )
        checks[name + ".parent"] = check_events(
            group, thread, cancelled, correcting, items
        ) and check_order(child_end, None if cancelled else activity[-1][0], stops[-1][0], end)
        blocks = [
            e["output"].get("block")
            for e in segment
            if e["object"]["event"] == "reply"
        ]
        feedback = [
            p
            for stage, items in history
            if stage == index
            for role, _, parts in items
            if role == "user"
            for p in parts
            if p.startswith("<hook_prompt")
        ]
        checks[name + ".blocks"] = check_blocks([s for _, s in stops], blocks, feedback)
    return {
        "version": version,
        "local": local,
        "model": model,
        "effort": effort,
        "usage": [c.get("usage") for c in calls],
        "billing": "unproved",
        "early": early,
        "flags": [n["stop_hook_active"] for n in native if n["hook_event_name"] == "Stop"],
        "requests": [len(group) for group in histories.values()],
        "checks": checks,
        "failed": [k for k, v in checks.items() if not v],
    }


if __name__ == "__main__":
    directory = Path(sys.argv[2])
    if sys.argv[1] == "plan":
        plan(directory)
    elif sys.argv[1] == "observe":
        observe(directory)
    else:
        try:
            report = grade(directory, Path(sys.argv[3]), *sys.argv[4:])
        except (ValueError, KeyError, IndexError, TypeError, OSError, AttributeError) as error:
            print(f"Incomplete child evidence: {type(error).__name__}", file=sys.stderr)
            report = {"checks": {"complete": False}, "failed": ["complete"]}
        (directory.parents[1] / "report.json").write_text(json.dumps(report, indent=2))
        print("codex-trial: child checks", report["checks"])
        sys.exit(int(bool(report["failed"])))
