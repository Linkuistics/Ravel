"""A wake is not a verdict. Check both the callback sequence and the actual answers."""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))


def test_controls() -> None:
    from claude_terminal import child_key

    assert child_key(b"\x18\x0b") == "stop-agents"
    assert child_key(b"\x1b") == "interrupt"
    assert child_key(b"x") == "stop-selected"
    assert child_key(b"arbitrary") is None


def test_settlement() -> None:
    from claude_children import settlement

    def stop(text: str) -> dict:
        return {
            "hook_event_name": "Stop",
            "last_assistant_message": text,
            "stop_hook_active": False,
        }

    def child(name: str, answer: str = "") -> dict:
        return {
            "hook_event_name": "SubagentStop",
            "agent_id": name,
            "last_assistant_message": answer,
        }

    def reply(*parts: str, spent: bool = False) -> dict:
        return {"event": "reply", "texts": list(parts), "reply": parts[-1], "afterBlock": spent}

    def start(name: str) -> dict:
        return {"hook_event_name": "SubagentStart", "agent_id": name}

    calls = [
        start("one"),
        stop("A"),
        child("one", "first"),
        stop("B"),
        start("two"),
        stop("C"),
        child("two", "second"),
        stop("D"),
        start("three"),
        stop("E"),
        child("three"),
        stop("E"),
        start("four"),
        stop("F"),
        child("four"),
        stop("F"),
    ]
    events = [
        {"event": "delegate-reply", "delegateId": "one", "reply": "first"},
        reply("A", "B"),
        {"event": "delegate-reply", "delegateId": "two", "reply": "second"},
        reply("C", "D", spent=True),
        reply("E"),
        reply("F", spent=True),
    ]
    visible = [["A", "B"], ["C", "D"], ["E"], ["F"]]
    answers = ["first", "second"]
    assert all(settlement(calls, events, visible, answers).values())
    for records in (events, calls):
        for i in range(len(records)):
            saved = records.pop(i)
            assert not all(settlement(calls, events, visible, answers).values()), i
            records.insert(i, saved)
    for i, change in [
        (0, {"delegateId": "two"}),
        (0, {"reply": "wrong"}),
        (1, {"texts": ["B", "A"]}),
        (3, {"texts": ["B", "C", "D"]}),
        (3, {"afterBlock": False}),
        (4, {"reply": "D"}),
    ]:
        changed = events.copy()
        changed[i] = dict(events[i], **change)
        assert not all(settlement(calls, changed, visible, answers).values())
    for i, change in [
        (7, {"stop_hook_active": True}),
        (15, {"stop_hook_active": True}),
        (14, {"last_assistant_message": "fake"}),
        (10, {"last_assistant_message": "fake"}),
        (4, {"agent_id": "one"}),
        (1, {"last_assistant_message": "wrong"}),
    ]:
        changed = calls.copy()
        changed[i] = dict(calls[i], **change)
        assert not all(settlement(changed, events, visible, answers).values())
    for extra in (reply("A"), {"event": "delegate-reply", "delegateId": "three", "reply": "fake"}):
        assert not all(settlement(calls, events + [extra], visible, answers).values())
    assert not all(settlement(calls, events, visible, ["wrong", "second"]).values())
    # The cancelled child may wake its parent without SubagentStop.
    # Successful children returned through a tool with no native stop text.
    woke = calls[:10] + [stop("acknowledged"), start("four"), stop("F"), stop("done")]
    woke[2] = child("one")
    woke[6] = child("two")
    events[4] = reply("E", "acknowledged")
    visible[2].append("acknowledged")
    events[5] = reply("F", "done", spent=True)
    visible[3].append("done")
    assert all(settlement(woke, events, visible, answers).values())
    assert not all(settlement(woke, events[:4], visible, answers).values())
    assert not all(settlement(woke, events, visible, ["first"]).values())


def test_windows() -> None:
    from claude_children import controls

    keys = [
        {"input": "stop-agents", "native": 20},
        {"input": "stop-agents", "native": 20},
        {"input": "stop-selected", "native": 42},
        {"input": "interrupt", "native": 50},
    ]
    windows = [(20, 40), (42, 45)]
    assert controls(keys, windows, 50)
    assert not controls(keys, [(21, 40), (42, 45)], 50)
    assert not controls(keys, [(20, 40), (43, 45)], 50)
    assert not controls(keys, [(20, 40), (41, 42)], 50)
    assert not controls(keys, windows, 51)
    assert not controls(keys[1:], windows, 50)
    assert not controls(keys[:-1], windows, 50)


if __name__ == "__main__":
    test_controls()
    test_settlement()
    test_windows()
