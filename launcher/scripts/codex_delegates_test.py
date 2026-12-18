"""A child's own first input and later history must carry only its due result."""

import json
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import codex_delegates as trial

markers = ["parent mark", "cedar mark", "maple mark", "compact mark"]
joined = "Record and rules\n\ncedar mark"
role = "Role instructions"


def dev(text: str) -> tuple[str, None, list[str]]:
    return "developer", None, [text]


def test_history() -> None:
    before = [dev(role), dev(joined)]
    later = [*before, ("tool", "read", ["file"])]
    fresh = [dev(role), dev("compact mark")]

    def holds(items: list, due: str = joined) -> bool:
        return trial.check_context(items, role, markers, [due])

    assert holds(before) and holds(later) and holds(fresh, markers[3])
    assert not holds(before[1:])
    assert not holds(before[:-1])
    assert not holds([dev(role), dev(markers[1])])
    assert not holds([dev(role), ("assistant", None, [joined])])
    for extra in [*before, *map(dev, markers)]:
        assert not holds([*later, extra])
    assert not holds([*fresh, dev(joined)], markers[3])
    assert not holds([dev(role)], markers[3])


def test_events() -> None:
    start = {
        "event": "delegate-start",
        "sessionId": "root",
        "delegateId": "cedar",
        "reply": None,
        "skill": "trial:observe",
        "harness": "codex",
        "source": None,
    }
    reply = dict(start, event="delegate-reply", reply="Done.")
    native = [
        {
            "hook_event_name": "SubagentStart",
            "session_id": "root",
            "agent_id": "cedar",
            "turn_id": "a",
        },
        {
            "hook_event_name": "SubagentStop",
            "session_id": "root",
            "agent_id": "cedar",
            "turn_id": "a",
            "last_assistant_message": "Done.",
        },
    ]
    assert trial.match_events(native, [start, reply])
    for bad in (
        dict(start, delegateId="maple"),
        dict(start, event="prompt"),
        dict(start, skill="trial:vault-word"),
        dict(start, sessionId="other"),
    ):
        assert not trial.match_events(native, [bad, reply])
    assert not trial.match_events(native, [start, dict(reply, reply="Other")])
    assert not trial.match_events(native, [start])
    assert not trial.match_events(native, [start, start, reply])


def test_assignments() -> None:
    def message(i: int, text: str) -> dict:
        return {
            "id": str(i),
            "type": "agent_message",
            "author": "/root",
            "recipient": "/root/cedar",
            "content": [{"type": "encrypted_content", "encrypted_content": text}],
        }

    first = message(1, trial.ACCESS)
    second = message(2, trial.PRESSURE)
    third = message(3, trial.ACCESS)
    requests = [{"input": [first]}, {"input": [first, second]}, {"input": [third]}]
    assert trial.check_assignments(requests, "/root/cedar")
    assert not trial.check_assignments(requests, "/root/maple")
    opaque = [{"input": [message(i, str(i)) for i in range(3)]}]
    assert trial.check_assignments(opaque, "/root/cedar", ["0", "1", "2"])
    assert not trial.check_assignments(opaque, "/root/cedar")
    assert not trial.check_assignments(opaque, "/root/cedar", ["0", "2", "1"])
    assert not trial.check_assignments(opaque, "/root/cedar", ["0", "1"])
    assert not trial.check_assignments(requests[:-1], "/root/cedar")
    for bad in (
        message(3, trial.ACCESS + " /record"),
        dict(third, author="/root/maple"),
        dict(third, content=[{"type": "input_text", "text": "/record"}, *third["content"]]),
    ):
        assert not trial.check_assignments([*requests[:-1], {"input": [bad]}], "/root/cedar")


def test_recovery_read() -> None:
    command = {
        "started_by_codex_turn_id": "summary",
        "thread_id": "cedar",
        "execution": {"started_seq": 12, "ended_seq": 14, "status": "completed"},
        "raw_invocation_payload_id": "invoke",
        "raw_result_payload_id": "result",
    }
    calls = [
        {"thread_id": "cedar", "codex_turn_id": "summary", "execution": {"started_seq": seq}}
        for seq in (10, 16)
    ]
    read = 'cat "$RAVEL_SKILL_DELIVERY"'

    def holds(commands: list, cmd: str = read, output: str = "record", code: int = 0) -> bool:
        raw = {
            "invoke": {"payload": {"arguments": json.dumps({"cmd": cmd})}},
            "result": {
                "type": "code_mode_response",
                "value": {"output": output, "exit_code": code},
            },
        }
        return trial.check_recovery(commands, calls, raw, "/delivery", "record")

    assert holds([command])
    assert holds([command], "cat /delivery")
    assert not holds([])
    assert not holds([command, command])
    assert not holds([dict(command, thread_id="maple")])
    assert not holds([dict(command, started_by_codex_turn_id="prior")])
    assert not holds([dict(command, execution=dict(command["execution"], started_seq=9))])
    assert not holds([dict(command, execution=dict(command["execution"], ended_seq=17))])
    assert not holds([command], "cat /other")
    assert not holds([command], read + " && pwd")
    assert not holds([command], output="truncated")
    assert not holds([command], code=1)


def test_parent_replacement() -> None:
    due = ["startup", "first", "second", "refresh", "last"]

    def holds(i: int, parts: list[str]) -> bool:
        history = [(0, due[:2]), (1, due[:3]), (1, due[3:4]), (2, due[3:])]
        turn, _ = history[i]
        history[i] = turn, parts
        return trial.parent_history(
            [(j, [dev(role), *map(dev, texts)]) for j, texts in history], role, due, due, 2
        )

    assert holds(2, ["refresh"])
    assert not holds(2, [])
    assert not holds(1, due[:2])
    assert not holds(2, ["second", "refresh"])
    assert not holds(3, ["refresh", "refresh", "last"])


if __name__ == "__main__":
    test_recovery_read()
    test_parent_replacement()
    test_assignments()
    test_history()
    test_events()
