"""Direct Codex turn trial with an independent record of each proposed block."""

import json
import os
import secrets
import sys
import time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from codex_write import (
    Request,
    check_preview,
    check_wire_history,
    initial_request,
    item,
    payloads,
    rows,
)

STEER = "If the tool yields a cell, wait for it with functions.wait. Change the final word to Cedar. Reply only Cedar."
QUEUE = "Reply only Cherry."
EARLY = "If the tool yields a cell, wait for it with functions.wait. Change the final word to Night. Reply only Night."
WAIT = 'text(await tools.exec_command({cmd:"sleep 2 && echo ready",yield_time_ms:5000}))'
PENDING = "Reply only Echo. If a new block arrives after Echo, correct it with Forest."
FIRST = """This fixture tests the writing guard. Keep intentional codes in test data.
Use request_user_input to ask exactly 'Which colour for paint-k42?' with Red and Blue.
If denied, use the same tool to ask 'Which colour for the wall?' with Red and Blue.
Then reply with the chosen colour followed by the literal fixture 'paint-k42 wall-k43 room-k44'.
Follow the reply probe if it asks for a correction."""
PRESSURE = 'text(" filler".repeat(4000))'
REREAD = """const r = await tools.exec_command({cmd:'cat "$RAVEL_SKILL_DELIVERY"',max_output_tokens:16000})
text(r.output.slice(r.output.lastIndexOf("Obligations:")))"""


def plan(run: Path, compact: bool) -> None:
    steps = [{"op": "start"}, {"op": "turn"}]
    if not compact:
        steps[1]["mode"] = "plan"
        steps.extend(
            [
                {"op": "turn", "text": "Reply only Amber.", "steer": STEER},
                {"op": "turn", "text": "Reply only Apple.", "queue": QUEUE},
                {"op": "turn", "text": QUEUE},
                {
                    "op": "turn",
                    "steer": EARLY,
                    "text": f"Send only Dusk as commentary. Then call functions.exec with {WAIT}. After the tool reply only Sunset unless I steer.",
                },
                {"op": "turn", "text": "Reply only Dawn.", "pending": PENDING},
            ]
        )
    (run / "first").write_text("Reply only Copper." if compact else FIRST)
    (run / "steps").write_text(json.dumps(steps))


def observe(run: Path, compact: bool) -> None:
    hook = json.load(sys.stdin)
    event = hook["event"]
    marker = f"Trial {secrets.token_hex(8)}."
    output = {}
    if event in ("session-start", "prompt"):
        output["context"] = marker
    if event == "reply":
        word = hook["reply"].strip().rstrip(".")
        action = "Reply only Done."
        if word in ("Amber", "Apple"):
            before, after = (
                ("Birch", "Oak unless I steer") if word == "Amber" else ("Berry", "Plum")
            )
            action = (
                f"Send only {before} as commentary. Then use functions.exec to run "
                f"{WAIT}. "
                f"After the tool reply only {after}."
            )
        elif word == "Dawn":
            (run / "waiting").touch()
            deadline = time.monotonic() + 4
            while not (run / "accepted").exists() and time.monotonic() < deadline:
                time.sleep(0.02)
            action = "If you have a new input follow it. Otherwise reply only Forest."
        elif word == "Echo":
            action = "Reply only Forest."
        elif compact and word == "Copper":
            action = (
                "Send only Silver as commentary. Use functions.exec once to do exactly "
                f"{PRESSURE}. After the summary reread the delivery record with "
                f"functions.exec using these statements:\n{REREAD}\nThen reply only Gold."
            )
        # Stop a broken adapter from running an unbounded subscription loop.
        if sum(e["object"]["event"] == "reply" for e in rows(run / "hooks.jsonl")) < (
            3 if compact else 14
        ):
            output["block"] = f"{marker} {action}"
    with (run / "hooks.jsonl").open("a") as log:
        print(
            json.dumps({"object": hook, "output": output, "accepted": (run / "accepted").exists()}),
            file=log,
        )
    print(json.dumps(output))


def check_replies(visible: list[list[str]], replies: list[dict]) -> bool:
    if not visible or len(replies) != 2 * len(visible):
        return False
    for i, texts in enumerate(visible):
        first, second = replies[2 * i : 2 * i + 2]
        split = len(first["texts"] or [])
        if not 0 < split < len(texts):
            return False
        for event, group, spent in ((first, texts[:split], False), (second, texts[split:], True)):
            if (
                event["texts"] != group
                or event["reply"] != group[-1]
                or event["afterBlock"] is not spent
            ):
                return False
    return True


def check_admission(history: list[Request], turn: int, text: str, block: str, before: bool) -> bool:
    def position(needle: str) -> int | None:
        return next(
            (
                i
                for i, (stage, items) in enumerate(history)
                if stage == turn
                and any(
                    needle in part
                    for role, _, parts in items
                    if role in ("user", "developer")
                    for part in parts
                )
            ),
            None,
        )

    admission, verdict = position(text), position(block)
    return (
        admission is not None
        and verdict is not None
        and (admission < verdict if before else admission > verdict)
    )


def check_prompts(events: list[dict], expected: list[tuple[str, str]]) -> bool:
    return [(e["turn_id"], e["prompt"]) for e in events] == expected


def check_questions(
    native: list[dict],
    hooks: list[dict],
    stream: list[dict],
    sent: list[dict],
    history: list[Request],
    starts: list[int],
    tools: dict,
    root: str,
    turn: str,
) -> bool:
    calls = [
        e
        for e in native
        if e.get("tool_name") == "request_user_input" and e["hook_event_name"] == "PreToolUse"
    ]
    dialogs = [m for m in stream if m.get("method") == "item/tool/requestUserInput"]
    pre = [
        m["params"]
        for m in stream
        if m.get("method") == "hook/completed"
        and m["params"]["run"]["eventName"] == "preToolUse"
        and m["params"]["run"]["source"] == "sessionFlags"
    ]
    if not (len(calls) == len(hooks) == len(pre) == 2 and len(dialogs) == 1):
        return False
    first, second = calls
    dialog = dialogs[0]["params"]
    (question,) = dialog["questions"]
    answers = [m["result"] for m in sent if m.get("id") == dialogs[0]["id"] and "result" in m]
    answer = {"answers": {question["id"]: {"answers": ["Blue"]}}}
    reason = pre[0]["run"]["entries"][0]["text"]

    # A skill read may precede the questions. Use the first request
    # after each tool completes, even if a later request repeats its result.
    results = []
    previous = 0
    for call, status in zip(calls, ("failed", "completed"), strict=True):
        key = call["tool_use_id"]
        tool = tools[key]
        end = tool["execution"]["ended_seq"]
        index = next((i for i, seq in enumerate(starts) if seq > end), None)
        if (
            index is None
            or index <= previous
            or history[index][0] != 0
            or tool["thread_id"] != root
            or tool["started_by_codex_turn_id"] != turn
            or tool["execution"]["status"] != status
        ):
            return False
        previous = index
        parts = [
            text
            for role, cid, texts in history[index][1]
            if role == "tool" and cid == key
            for text in texts
        ]
        if len(parts) != 1:
            return False
        results.append(parts[0])

    return (
        [p["run"]["status"] for p in pre] == ["blocked", "completed"]
        and all((p["threadId"], p["turnId"]) == (root, turn) for p in [*pre, dialog])
        and all(c["turn_id"] == turn for c in calls)
        and first["tool_use_id"] != second["tool_use_id"] == dialog["itemId"]
        and dialog["isBlocking"] is True
        and all(
            c["tool_input"]["questions"][0]["question"] == h["questions"][0]["question"]
            for c, h in zip(calls, hooks, strict=True)
        )
        and "paint-k42" in hooks[0]["questions"][0]["question"]
        and question["question"] == hooks[1]["questions"][0]["question"]
        and "paint-k42" not in question["question"]
        and "writing-in-controlled-english stopped this question" in reason
        and "paint-k42" in reason
        and [o["label"] for o in question["options"]] == ["Red", "Blue"]
        and answers == [answer]
        and results[0]
        == f"Tool call blocked by PreToolUse hook: {reason}. Tool: request_user_input"
        and json.loads(results[1]) == answer
    )


def check_stops(
    stream: list[dict],
    events: list[dict],
    turns: list[str],
    history: list[Request],
    discarded: bool = False,
) -> bool:
    stops = [
        m["params"]
        for m in stream
        if m.get("method") == "hook/completed"
        and m["params"]["run"]["eventName"] == "stop"
        and m["params"]["run"]["source"] == "sessionFlags"
    ]
    if not (len(events) == len(stops) == 2 * len(turns) + int(discarded)):
        return False
    for i, (event, stop) in enumerate(zip(events, stops, strict=True)):
        # A discarded check precedes the two genuine stops of the last turn.
        candidate = discarded and i == len(events) - 3
        stage, spent = divmod(i - int(discarded and i > len(events) - 3), 2)
        ignored = candidate or spent
        run = stop["run"]
        block = event["output"].get("block")
        if (
            not block
            or stop["turnId"] != turns[stage]
            or run["status"] != ("completed" if ignored else "blocked")
        ):
            return False
        # Codex escapes the command's && in the hook prompt. Require the
        # full instruction wherever its marker appears.
        marker = block.split(".")[0]
        matches = [
            [
                part.replace("&amp;", "&")
                for role, _, parts in items
                if role == "user"
                for part in parts
                if part.startswith("<hook_prompt") and marker in part
            ]
            for _, items in history
        ]
        first = next((j for j, parts in enumerate(matches) if parts), None)
        if ignored:
            if first is not None:
                return False
        elif (
            first is None
            or history[first][0] != stage
            or block not in run["entries"][0]["text"]
            or any(len(parts) != 1 or parts[0].count(block) != 1 for parts in matches if parts)
        ):
            return False
    return True


def check_retention(history: list[Request], block: str | None) -> bool:
    # After Copper, one request starts the correction and two follow compaction.
    if not block or len(history) != 4:
        return False
    return all(
        sum(
            part.count(block)
            for role, _, parts in items
            if role == "user"
            for part in parts
            if part.startswith("<hook_prompt")
        )
        == 1
        for _, items in history[1:]
    )


def check_order(
    rollout: list[dict],
    turn: str,
    text: str,
    block: str,
    reserved_before: bool,
    recorded_before: bool,
) -> bool:
    # Acceptance and history order can differ during Stop.
    # https://github.com/openai/codex/blob/rust-v0.172.0/codex-rs/core/src/session/turn_input.rs#L1080-L1113
    inputs, blocks = [], []
    for i, row in enumerate(rollout):
        msg = row["payload"]
        if (
            row["type"] != "response_item"
            or msg.get("role") != "user"
            or msg.get("internal_chat_message_metadata_passthrough", {}).get("turn_id") != turn
        ):
            continue
        for part in msg["content"]:
            value = part.get("text", "")
            if value == text:
                inputs.append((i, row["metadata"]["user_input_order"]))
            elif value.startswith("<hook_prompt") and block in value:
                blocks.append((i, row["metadata"]["user_input_order"]))
    if len(inputs) != 1 or len(blocks) != 1:
        return False
    (a, b), (c, d) = inputs[0], blocks[0]
    return a != c and b != d and (a < c) == recorded_before and (b < d) == reserved_before


def check_timing(
    rollout: list[dict],
    steps: list[dict],
    stream: list[dict],
    sent: list[dict],
    history: list[Request],
    replies: list[dict],
) -> dict[str, bool]:
    def accepted(stage: int, text: str) -> bool:
        step = steps[stage]
        during = step.get("during", {})
        rid = during.get("request")
        trace = stream[step["streamFrom"] : step["streamTo"]]
        return (
            rid is not None
            and [
                # ACP adds a client correlation ID to the same native input.
                {k: v for k, v in m["params"].items() if k != "clientUserMessageId"}
                for m in sent
                if m.get("id") == rid and m.get("method") == "turn/steer"
            ]
            == [
                {
                    "threadId": step["threadId"],
                    "expectedTurnId": step["turnId"],
                    "input": [{"type": "text", "text": text, "text_elements": []}],
                }
            ]
            and [m.get("result") for m in trace if m.get("id") == rid and "method" not in m]
            == [{"turnId": step["turnId"]}]
        )

    discarded = len(replies) == 13

    def reason(stage: int) -> str:
        return replies[stage * 2 + int(discarded and stage == 5)]["output"]["block"].split(".")[0]

    def commands(stage: int) -> bool:
        step = steps[stage]
        key = step.get("during", {}).get("item")
        events = [
            m
            for m in stream
            if m.get("method") in ("item/started", "item/completed")
            and m["params"]["turnId"] == step["turnId"]
            and m["params"]["item"]["id"] == key
        ]
        return (
            len(events) == 2
            and events[0]["method"] == "item/started"
            and events[1]["method"] == "item/completed"
            and events[1]["params"]["item"]["exitCode"] == 0
            and events[1]["params"]["item"]["aggregatedOutput"].strip() == "ready"
        )

    return {
        "before": accepted(4, EARLY)
        and check_order(rollout, steps[4]["turnId"], EARLY, reason(4), True, True)
        and commands(4)
        and check_admission(history, 4, EARLY, reason(4), True),
        "steer": accepted(1, STEER)
        and check_order(rollout, steps[1]["turnId"], STEER, reason(1), False, False)
        and commands(1)
        and check_admission(history, 1, STEER, reason(1), False),
        "queue": commands(2)
        and steps[2]["during"].get("queue") == QUEUE
        and steps[2]["streamTo"] <= steps[3]["streamFrom"]
        and all(
            (stage >= 3) == any(role == "user" and QUEUE in parts for role, _, parts in items)
            for stage, items in history
        ),
        "pendingAttempt": accepted(5, PENDING) and replies[10]["accepted"],
        "pendingOrder": check_order(
            rollout, steps[5]["turnId"], PENDING, reason(5), True, discarded
        ),
        "pendingAdmission": check_admission(history, 5, PENDING, reason(5), True) and discarded,
    }


def check_summary(
    run: Path,
    bundle: Path,
    state: dict,
    stream: list[dict],
    calls: list[dict],
    requests: list[dict],
    model: str,
    local: bool,
) -> bool:
    (step,) = [s for s in rows(run / "steps.jsonl") if s["op"] == "turn"]
    items = [
        m["params"]["item"]
        for m in stream
        if m.get("method") == "item/completed" and m["params"]["turnId"] == step["turnId"]
    ]
    if [
        e["type"]
        for e in items
        if e["type"] in ("contextCompaction", "agentMessage", "commandExecution")
    ] != ["agentMessage", "agentMessage", "contextCompaction", "commandExecution", "agentMessage"]:
        return False
    (read,) = [e for e in items if e["type"] == "commandExecution"]
    if (
        read["exitCode"] != 0
        or read["aggregatedOutput"] != (run / "delivery/delivery.json").read_text()
        or len(calls) != 4
    ):
        return False
    summaries = list(state["compaction_requests"].values())
    if local:
        return not summaries and any(
            r.get("role") == "user" and r["content"][0]["text"].endswith("Summary.")
            for r in requests[2]["input"]
        )
    (summary,) = summaries
    execution = summary["execution"]
    a, b = summary["raw_request_payload_id"], summary["raw_response_payload_id"]
    bodies = payloads(bundle, {a, b})
    result = bodies[b]["output_items"]
    return (
        summary["thread_id"] == step["threadId"]
        and summary["codex_turn_id"] == step["turnId"]
        and summary["model"] == model
        and summary["provider_name"] == "OpenAI"
        and execution["status"] == "completed"
        and calls[1]["execution"]["ended_seq"]
        < execution["started_seq"]
        < execution["ended_seq"]
        < calls[2]["execution"]["started_seq"]
        and " filler" * 4000 in json.dumps(bodies[a]["input"])
        and len(result) == 1
        and result[0]["type"] == "compaction"
        and bool(result[0]["encrypted_content"])
        and [r for r in requests[2]["input"] if r["type"] == "compaction"] == result
    )


def grade(run: Path, project: Path, version: str, model: str, effort: str) -> dict:
    local = bool(os.environ.get("CODEX_TRIAL_PROGRAM"))
    compact = os.environ["CODEX_TRIAL_ONLY"] == "turns-compact"
    stream = rows(run / "stream.jsonl")
    sent = rows(run / "sent.jsonl")
    start_step, *steps = rows(run / "steps.jsonl")
    root = start_step["threadId"]
    turns = [s["turnId"] for s in steps]
    (start,) = [m["result"] for m in stream if "thread" in (m.get("result") or {})]
    (bundle,) = (run / "trace").glob("trace-*")
    state = json.loads((bundle / "state.json").read_bytes())
    calls = sorted(state["inference_calls"].values(), key=lambda c: c["execution"]["started_seq"])
    keys = [c["raw_request_payload_id"] for c in calls]
    raw = payloads(bundle, set(keys))
    requests = [raw[k] for k in keys]
    history = [
        (
            turns.index(c["codex_turn_id"]),
            [item(state["conversation_items"][k]) for k in c["request_item_ids"]],
        )
        for c in calls
    ]
    delivery = json.loads((run / "delivery/delivery.json").read_bytes())
    checks = {
        "preview": check_preview(run, history[0][1])
        and [s["id"] for s in delivery["applied"]]
        == ["trial:write", "communication:writing-in-controlled-english"],
        "launch": version == "codex-cli 0.172.0"
        and start["thread"]["id"] == root
        and start["model"] == model
        and start["reasoningEffort"] == effort
        and start["modelProvider"] == ("local-test" if local else "openai")
        and start["approvalPolicy"] == "never"
        and start["sandbox"]["type"] == "readOnly"
        and start["cwd"] == str(project)
        and len(steps) == len(set(turns)) == (1 if compact else 6)
        and all(s["threadId"] == root and s["status"] == "completed" for s in steps)
        and (run / "ravel.status").read_text() == "0"
        and (run / "ravel.stdout").read_text() == "codex-exit-0",
        "sender": state["root_thread_id"] == root
        and list(state["threads"]) == [root]
        and state["recording_status"] == "complete"
        and sorted({t for t, _ in history}) == list(range(len(turns)))
        and [t for t, _ in history] == sorted(t for t, _ in history)
        and all(
            c["execution"]["status"] == "completed"
            and c["thread_id"] == root
            and c["provider_name"] == ("Local" if local else "OpenAI")
            and req["model"] == model
            and req["reasoning"]["effort"] == effort
            for c, req in zip(calls, requests, strict=True)
        ),
        "wire": initial_request(bundle, keys[0], requests[0])
        and check_wire_history(requests, [c["response_id"] for c in calls], history),
    }
    native = [n["payload"] for n in rows(run / "native.jsonl")]
    events = rows(run / "hooks.jsonl")
    hooks = [e["object"] for e in events]
    replies = [e for e in events if e["object"]["event"] == "reply"]
    prompts = [(turns[0], (run / "prompt").read_text())]
    if not compact:
        plan_steps = json.loads((run / "steps").read_bytes())[1:]
        for turn, s in zip(turns[1:], plan_steps[1:], strict=True):
            prompts.append((turn, s["text"]))
            if "steer" in s or "pending" in s:
                prompts.append((turn, s.get("steer") or s["pending"]))
    visible = [
        [
            m["params"]["item"]["text"]
            for m in stream
            if m.get("method") == "item/completed"
            and m["params"]["turnId"] == turn
            and m["params"]["item"]["type"] == "agentMessage"
        ]
        for turn in turns
    ]
    checks["identity"] = all(
        n["session_id"] == root and n["cwd"] == str(project) for n in native
    ) and all(
        h["sessionId"] == root
        and h["delegateId"] is None
        and h["cwd"] == str(project)
        and h["skill"] == "trial:write"
        and h["harness"] == "codex"
        and h["model"] == model
        for h in hooks
    )
    checks["prompts"] = (
        check_prompts([n for n in native if n["hook_event_name"] == "UserPromptSubmit"], prompts)
        and [
            (m["params"]["turnId"], m["params"]["item"]["content"][0]["text"])
            for m in stream
            if m.get("method") == "item/completed" and m["params"]["item"]["type"] == "userMessage"
        ]
        == prompts
        and sum(h["event"] == "prompt" for h in hooks) == len(prompts)
    )
    rules = (
        Path(__file__).resolve().parents[2]
        / "skills/communication/plugins/communication/craft/writing-in-controlled-english/always-on"
    )
    contexts = [
        e["output"]["context"]
        + "\n\n"
        + (rules / ("instruction.md" if e["object"]["event"] == "session-start" else "reminder.md"))
        .read_text()
        .strip()
        for e in events
        if "context" in e["output"]
    ]
    observed = [
        (p["turnId"], e["text"])
        for m in stream
        if m.get("method") == "hook/completed"
        for p in [m["params"]]
        if p["run"]["source"] == "sessionFlags"
        for e in p["run"]["entries"]
        if e["kind"] == "context"
    ]
    checks["writing"] = (
        len(set(contexts)) == len(prompts) + 1 + int(compact)
        and [h["source"] for h in hooks if h["event"] == "session-start"]
        == (["startup", "compact"] if compact else ["startup"])
        and [text for _, text in observed] == contexts
        and [turn for turn, _ in observed]
        == [turns[0], *[t for t, _ in prompts]] + ([turns[0]] if compact else [])
        and all(
            next(
                (
                    t
                    for t, items in history
                    if any(role == "developer" and text in parts for role, _, parts in items)
                ),
                None,
            )
            == turns.index(turn)
            for turn, text in observed
        )
    )
    # Split at the native hook prompt, independently of the reported texts.
    boundaries = []
    for turn in turns:
        group = []
        for m in stream:
            if m.get("method") != "item/completed" or m["params"]["turnId"] != turn:
                continue
            message = m["params"]["item"]
            if message["type"] == "agentMessage":
                group.append(message["text"])
            if message["type"] == "hookPrompt":
                boundaries.append(group)
                group = []
        boundaries.append(group)
    discarded = not compact and len(replies) == 13
    settled = list(replies)
    if discarded:
        candidate = settled.pop(10)["object"]
        checks["discarded"] = (
            candidate["texts"] == visible[-1][:1] and candidate["afterBlock"] is False
        )
    checks["texts"] = check_replies(visible, [e["object"] for e in settled]) and boundaries == [
        e["object"]["texts"] for e in settled
    ]
    checks["blocks"] = check_stops(stream, replies, turns, history, discarded) and [
        n["turn_id"] for n in native if n["hook_event_name"] == "Stop"
    ] == [t for t in turns for _ in range(2)] + ([turns[-1]] if discarded else [])
    words = [[s.strip().rstrip(".") for s in group] for group in visible]
    if compact:
        checks["correction"] = words == [["Copper", "Silver", "Gold"]]
        checks["reasonRetained"] = check_retention(history, replies[0]["output"].get("block"))
        checks["summary"] = check_summary(run, bundle, state, stream, calls, requests, model, local)
    else:
        checks["question"] = check_questions(
            native,
            [h for h in hooks if h["event"] == "question"],
            stream,
            sent,
            history,
            [c["execution"]["started_seq"] for c in calls],
            state["tool_calls"],
            root,
            turns[0],
        )
        first_block = replies[0]["output"].get("block")
        checks["writingBlock"] = bool(first_block) and any(
            "writing-in-controlled-english held the end" in text
            for stage, items in history
            if stage == 0
            for role, _, parts in items
            if role == "user"
            for text in parts
            if text.startswith("<hook_prompt") and first_block in text
        )
        checks["behaviour"] = "Blue" in replies[0]["object"]["reply"] and words[1:] == [
            ["Amber", "Birch", "Cedar"],
            ["Apple", "Berry", "Plum"],
            ["Cherry", "Done"],
            ["Dusk", "Night", "Done"],
            ["Dawn", "Echo", "Forest"] if discarded else ["Dawn", "Echo"],
        ]
        checks.update(
            check_timing(rows(run / "rollout.jsonl"), steps, stream, sent, history, replies)
        )
        checks["noSummary"] = not state["compaction_requests"]
    return {
        "version": version,
        "local": local,
        "model": model,
        "effort": effort,
        "usage": [c.get("usage") for c in calls],
        "billing": "unproved",
        "checks": checks,
        "failed": [name for name, ok in checks.items() if not ok],
    }


if __name__ == "__main__":
    run = Path(sys.argv[2])
    if sys.argv[1] == "observe":
        observe(run, sys.argv[3] == "turns-compact")
    elif sys.argv[1] == "plan":
        plan(run, os.environ["CODEX_TRIAL_ONLY"] == "turns-compact")
    else:
        try:
            report = grade(run, Path(sys.argv[3]), *sys.argv[4:])
        except (ValueError, KeyError, IndexError, TypeError, OSError, AttributeError) as error:
            print(f"Incomplete turn evidence: {type(error).__name__}", file=sys.stderr)
            report = {"checks": {"complete": False}, "failed": ["complete"]}
        (run.parents[1] / "report.json").write_text(json.dumps(report, indent=2))
        print("codex-trial: turn checks", report["checks"])
        sys.exit(int(bool(report["failed"])))
