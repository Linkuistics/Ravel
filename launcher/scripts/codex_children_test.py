"""Faults in a parent check must remain visible even with a correct final word."""

import runpy
import sys
from collections.abc import Callable
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from codex_children import (
    check_blocks,
    check_calls,
    check_events,
    check_interrupt,
    check_order,
    held_stop,
)


def messages(*parts: str) -> list[dict]:
    return [
        {"type": "hookPrompt"}
        if word == "|"
        else {
            "type": "agentMessage",
            "text": word,
            "phase": "commentary" if word == "Update" else "final_answer",
        }
        for word in parts
    ]


def test_events() -> None:
    start = {"event": "delegate-start", "delegateId": "a"}
    answer = {"event": "delegate-reply", "delegateId": "a", "reply": "Indigo"}
    first = {"event": "reply", "texts": ["Silver", "Amber"], "reply": "Amber", "afterBlock": False}
    fixed = {"event": "reply", "texts": ["Gold"], "reply": "Gold", "afterBlock": True}
    late = messages("Silver", "Amber", "|", "Gold")
    cancel = messages("Silver", "|", "Gold")
    during = messages("Copper", "|", "Silver", "Amber")
    good = [start, answer, first, fixed]
    for events, expected in [
        (good, True),
        ([start, first, answer, fixed], False),
        ([start, answer, answer, first, fixed], False),
        ([start, answer, first | {"texts": ["Amber"]}, fixed], False),
        ([start, answer, first, fixed | {"afterBlock": False}], False),
        ([start, answer], False),
        (good + [fixed], False),
        ([start, answer | {"delegateId": "b"}, first, fixed], False),
    ]:
        assert check_events(events, "a", False, False, late) is expected
    cancelled = [start, first | {"texts": ["Silver"], "reply": "Silver"}, fixed]
    assert check_events(cancelled, "a", True, False, cancel)
    assert not check_events([start, answer, *cancelled[1:]], "a", True, False, cancel)
    assert not check_events([start], "a", True, False, cancel)
    progress = messages("Update", "Silver", "|", "Gold")
    with_update = [start, first | {"texts": ["Update", "Silver"], "reply": "Silver"}, fixed]
    assert check_events(with_update, "a", True, False, progress)
    assert not check_events(cancelled, "a", True, False, progress)
    assert not check_events(
        with_update, "a", True, False, messages("Update", "|", "Silver", "Gold")
    )
    assert not check_events(good, "a", False, False, messages("Silver", "Amber", "Gold"))
    correction = [
        first | {"texts": ["Copper"], "reply": "Copper"},
        start,
        answer,
        fixed | {"texts": ["Silver", "Amber"], "reply": "Amber"},
    ]
    assert check_events(correction, "a", False, True, during)
    assert not check_events(correction[:-1], "a", False, True, during)
    assert check_events(
        [correction[0], start, fixed | {"texts": ["Silver"], "reply": "Silver"}],
        "a",
        True,
        True,
        messages("Copper", "|", "Silver"),
    )
    assert not check_events(
        [start, answer | {"reply": "Wrong"}, first, fixed], "a", False, False, late
    )


def test_interrupt() -> None:
    request = {"id": 8, "method": "turn/interrupt", "params": {"threadId": "a", "turnId": "t"}}
    ack = {"id": 8, "result": {}}
    assert check_interrupt([request], [ack], 8, "a", "t")
    assert not check_interrupt([request], [], 8, "a", "t")
    assert not check_interrupt([request], [ack], 8, "b", "t")
    assert not check_interrupt([request], [ack], 8, "a", "old")
    assert not check_interrupt([request], [ack, ack], 8, "a", "t")


def test_calls() -> None:
    done = {"execution": {"status": "completed"}, "response_id": "answer"}
    cancelled = {"execution": {"status": "cancelled"}, "response_id": None}
    assert check_calls([done], False)
    assert check_calls([done], True)  # interrupted while a tool was running
    assert check_calls([done, cancelled], True)
    assert not check_calls([done, cancelled], False)
    assert not check_calls([cancelled, done], True)
    assert not check_calls([cancelled | {"response_id": "answer"}], True)
    assert not check_calls([{"execution": {"status": "failed"}}], True)
    assert not check_calls([], True)


def test_blocks() -> None:
    held = {"status": "blocked", "entries": [{"text": "Trial 1. Reply Gold."}]}
    passed = {"status": "completed"}
    first, second = "Trial 1. Reply Gold.", "Trial 2. Reply Gold."
    feedback = ["<hook_prompt>Trial 1. Reply Gold.</hook_prompt>"]
    pair: list[str | None] = [first, second]
    assert check_blocks([held, passed], pair, feedback)
    assert check_blocks([passed, held, passed], pair, feedback)
    assert not check_blocks([held, held], pair, feedback)
    assert not check_blocks([held, passed], pair, ["<hook_prompt>Trial 1.</hook_prompt>"])
    assert not check_blocks([held, passed], pair, feedback + [second])
    assert not check_blocks([held, passed], [first], feedback)
    assert not check_blocks([held, passed], [first, None], feedback)
    assert not check_blocks([passed], pair, feedback)


def test_order() -> None:
    # Stream positions of the child end, notification, last check and parent end.
    assert check_order(3, 4, 5, 6)
    assert check_order(3, None, 4, 5)
    assert not check_order(3, 4, 2, 6)
    assert not check_order(3, 5, 4, 6)
    assert not check_order(3, 4, 6, 5)
    assert not check_order(5, None, 3, 4)


def test_held_stop() -> None:
    def hook(method: str, status: str) -> dict:
        run = {"id": "h", "eventName": "stop", "source": "user", "status": status}
        return {"method": method, "params": {"threadId": "p", "turnId": "t", "run": run}}

    start = hook("hook/started", "running")
    end = hook("hook/completed", "completed")
    stream = [{}, start, {}, {}, end, {}]
    assert held_stop(stream, "p", "t", 2, 3, 5)
    assert not held_stop(stream, "p", "other", 2, 3, 5)
    assert not held_stop(stream, "child", "t", 2, 3, 5)
    assert not held_stop(stream, "p", "t", 0, 3, 5)
    assert not held_stop(stream, "p", "t", 2, 5, 6)
    assert not held_stop(stream, "p", "t", 2, 3, 3)
    end["params"]["run"]["status"] = "failed"
    assert not held_stop(stream, "p", "t", 2, 3, 5)


def test_cancel_at_stop() -> None:
    # A wait for parent completion before interrupting cannot test a held turn.
    wait_turn = runpy.run_path(str(Path(__file__).with_name("codex-trial-client.py")))["wait_turn"]
    sent: list[dict] = []
    parent = {"threadId": "p", "turnId": "t"}
    item = {"type": "subAgentActivity", "kind": "started", "agentThreadId": "a"}
    child = {"threadId": "a", "turn": {"id": "child"}}
    stop = {"source": "sessionFlags", "eventName": "stop"}

    class Client:
        next_id = 8
        run_dir = "."
        backlog = (
            {"method": "item/completed", "params": parent | {"item": item}},
            {"method": "turn/started", "params": child},
        )

        def stream_lines(self) -> int:
            return 4

        def _write(self, request: dict) -> None:
            sent.append(request)

        def wait(self, predicate: Callable[[dict], bool], timeout: int) -> None:
            for status in ("blocked", "completed", "completed"):
                run = stop | {"status": status}
                assert not predicate({"method": "hook/completed", "params": parent | {"run": run}})
                assert len(sent) == int(status == "completed")

    record = {}
    wait_turn(Client(), "p", "t", {"observeChild": "cancel"}, record, 10)
    assert record == {"cancelRequest": 8, "cancelAt": 4}
    assert check_interrupt(sent, [{"id": 8, "result": {}}], 8, "a", "child")


if __name__ == "__main__":
    test_held_stop()
    test_cancel_at_stop()
    test_blocks()
    test_order()
    test_calls()
    test_events()
    test_interrupt()
