"""Fault controls for the Codex turn trial. No account or trace required."""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from codex_turns import (
    Request,
    check_admission,
    check_order,
    check_prompts,
    check_questions,
    check_replies,
    check_retention,
    check_stops,
)


def test_replies() -> None:
    # A second block, the old text after a tool or a fresh allowance on
    # steering must all fail. Only the queued turn can reset the boundary.
    visible = [["Amber", "Birch", "Cedar"], ["Cherry", "Done"]]
    replies = [
        {"texts": texts, "reply": texts[-1], "afterBlock": bool(i % 2)}
        for i, texts in enumerate([["Amber"], ["Birch", "Cedar"], ["Cherry"], ["Done"]])
    ]
    assert check_replies(visible, replies)
    for fault in (["Cedar"], ["Amber", "Birch", "Cedar"], ["Cedar", "Birch"], None):
        assert not check_replies(visible, [replies[0], replies[1] | {"texts": fault}, *replies[2:]])
    for i in range(4):
        for fault in ({"afterBlock": not i % 2}, {"reply": "wrong"}):
            bad = replies.copy()
            bad[i] = replies[i] | fault
            assert not check_replies(visible, bad)
    assert not check_replies(visible, replies[:-1])
    assert not check_replies(visible, replies + replies[-1:])


def test_admission() -> None:
    # The first sender history containing the input decides the order.
    history: list[Request] = [
        (0, []),
        (0, [("user", None, ["held"])]),
        (0, [("user", None, ["held", "steer"])]),
        (1, [("user", None, ["next"])]),
    ]
    assert check_admission(history, 0, "steer", "held", False)
    assert not check_admission(history, 0, "steer", "held", True)
    assert not check_admission(history, 1, "steer", "held", False)
    assert not check_admission(history, 0, "missing", "held", True)
    assert not check_admission(history, 0, "steer", "missing", False)
    assert check_admission(history, 0, "held", "steer", True)
    assert not check_admission(history, 0, "next", "held", False)


def test_prompts() -> None:
    expected = [("a", "first"), ("a", "steer"), ("b", "queue")]
    events = [{"turn_id": turn, "prompt": text} for turn, text in expected]
    assert check_prompts(events, expected)
    assert not check_prompts(events[:1] + events[2:], expected)
    assert not check_prompts(events + events[:1], expected)
    events[1]["turn_id"] = "b"
    assert not check_prompts(events, expected)


def test_stops() -> None:
    events = [{"output": {"block": b}} for b in ("first", "ignored")]
    stream = [
        {
            "method": "hook/completed",
            "params": {
                "turnId": "turn",
                "run": {
                    "eventName": "stop",
                    "source": "sessionFlags",
                    "status": status,
                    "entries": [{"text": "first"}],
                },
            },
        }
        for status in ("blocked", "completed")
    ]
    history: list[Request] = [(0, [("user", None, ["<hook_prompt>first</hook_prompt>"])])]
    assert check_stops(stream, events, ["turn"], history)
    # The marker alone cannot replace the correction instruction.
    complete = [{"output": {"block": "first. Run A && B."}}, events[1]]
    detail = stream[0]["params"]["run"]["entries"][0]
    detail["text"] = "first. Run A && B."
    assert not check_stops(stream, complete, ["turn"], history)
    escaped: list[Request] = [
        (0, [("user", None, ["<hook_prompt>first. Run A &amp;&amp; B.</hook_prompt>"])])
    ]
    assert check_stops(stream, complete, ["turn"], escaped)
    detail["text"] = "first"
    pending = {"output": {"block": "discarded"}, "object": {"texts": ["Dawn"], "afterBlock": False}}
    trial = [pending, *events]
    assert check_stops([stream[1], *stream], trial, ["turn"], history, discarded=True)
    assert not check_stops([stream[0], *stream], trial, ["turn"], history, discarded=True)
    assert not check_stops(stream, events, ["turn"], [])
    assert not check_stops(stream, events[:1], ["turn"], history)
    assert not check_stops(stream, events, ["other"], history)
    history[0][1].append(("user", None, ["<hook_prompt>ignored</hook_prompt>"]))
    assert not check_stops(stream, events, ["turn"], history)
    stream[1]["params"]["run"]["status"] = "blocked"
    assert not check_stops(stream, events, ["turn"], history)


def test_retention() -> None:
    # A scripted Gold can conceal a missing correction after the summary.
    entry = ("user", None, ["<hook_prompt>first. Reply Gold.</hook_prompt>"])
    history: list[Request] = [(0, []), (0, [entry]), (0, [entry]), (0, [entry])]
    assert check_retention(history, "first. Reply Gold.")
    faults: list[Request] = [
        (0, []),
        (0, [entry, entry]),
        (0, [("user", None, ["first. Reply Gold."])]),
    ]
    for fault in faults:
        history[2] = fault
        assert not check_retention(history, "first. Reply Gold.")


def test_questions() -> None:
    reason = "writing-in-controlled-english stopped this question about paint-k42"
    questions = [
        {"id": "a", "question": text, "options": [{"label": "Red"}, {"label": "Blue"}]}
        for text in ("Which paint-k42?", "Which colour?")
    ]
    hooks = [{"questions": [q]} for q in questions]
    calls = [
        {
            "tool_name": "request_user_input",
            "hook_event_name": "PreToolUse",
            "turn_id": "t",
            "tool_use_id": key,
            "tool_input": hook,
        }
        for key, hook in zip(("x", "y"), hooks, strict=True)
    ]
    root = {"threadId": "r", "turnId": "t"}
    stream = [
        {
            "method": "hook/completed",
            "params": root
            | {
                "run": {
                    "eventName": "preToolUse",
                    "source": "sessionFlags",
                    "entries": [{"text": reason}],
                    "status": status,
                }
            },
        }
        for status in ("blocked", "completed")
    ]
    dialog = {
        "id": 5,
        "method": "item/tool/requestUserInput",
        "params": root | hooks[1] | {"itemId": "y", "isBlocking": True},
    }
    stream.append(dialog)
    sent = [{"id": 5, "result": {"answers": {"a": {"answers": ["Blue"]}}}}]
    history: list[Request] = [
        (0, []),
        (
            0,
            [
                (
                    "tool",
                    "x",
                    [f"Tool call blocked by PreToolUse hook: {reason}. Tool: request_user_input"],
                )
            ],
        ),
        (0, [("tool", "y", ['{"answers":{"a":{"answers":["Blue"]}}}'])]),
    ]

    starts = [15, 21, 27]
    tools = {
        key: {
            "thread_id": "r",
            "started_by_codex_turn_id": "t",
            "execution": {"ended_seq": end, "status": status},
        }
        for key, end, status in (("x", 19, "failed"), ("y", 25, "completed"))
    }

    def passes() -> bool:
        return check_questions(calls, hooks, stream, sent, history, starts, tools, "r", "t")

    assert passes()
    # An instruction read before the questions shifts both continuations.
    starts.insert(0, 10)
    history.insert(0, (0, [("tool", "read", ["fixture"])]))
    assert passes()
    starts.pop(0)
    history.pop(0)
    # Finding the correct result later cannot excuse a missing first delivery.
    starts.insert(1, 20)
    history.insert(1, (0, []))
    assert not passes()
    starts.pop(1)
    history.pop(1)
    stream.insert(1, dialog | {"params": root | hooks[0] | {"itemId": "x"}})
    assert not passes()
    stream.pop(1)
    dialog["params"]["itemId"] = "x"
    assert not passes()
    dialog["params"]["itemId"] = "y"
    sent[0]["result"]["answers"]["a"]["answers"] = ["Red"]
    assert not passes()
    sent[0]["result"]["answers"]["a"]["answers"] = ["Blue"]
    history[1][1].clear()
    assert not passes()


def test_order() -> None:
    def row(text: str, order: int) -> dict:
        return {
            "type": "response_item",
            "metadata": {"user_input_order": order},
            "payload": {
                "role": "user",
                "content": [{"text": text}],
                "internal_chat_message_metadata_passthrough": {"turn_id": "t"},
            },
        }

    # Reservation can precede the block while delivery follows it.
    records = [row("<hook_prompt>verdict</hook_prompt>", 25), row("input", 24)]
    assert check_order(records, "t", "input", "verdict", True, False)
    assert not check_order(records, "t", "input", "verdict", True, True)
    assert not check_order(records, "t", "input", "verdict", False, False)
    assert not check_order(records, "other", "input", "verdict", True, False)
    assert not check_order(records * 2, "t", "input", "verdict", True, False)


if __name__ == "__main__":
    test_retention()
    test_stops()
    test_questions()
    test_order()
    test_replies()
    test_admission()
    test_prompts()
