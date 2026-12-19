"""An answer on another prompt or from a child cannot prove an in-turn correction."""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from opencode_acp import primary, turn


def controls() -> None:
    start = {"sent": True, "id": 1, "method": "session/prompt", "params": {"sessionId": "p"}}
    end = {"id": 1, "result": {"stopReason": "end_turn"}}
    chunk = {
        "sessionUpdate": "agent_message_chunk",
        "content": {"type": "text", "text": "Corrected"},
    }
    reply = {"method": "session/update", "params": {"sessionId": "p", "update": chunk}}
    child = chunk | {"_meta": {"opencode/child-session": {"id": "c", "parentID": "p"}}}
    assert turn([start, reply, end], 1) == ("end_turn", "Corrected")
    permission = {"sent": True, "id": 1, "result": {"outcome": "selected"}}
    assert turn([start, permission, reply, end], 1) == ("end_turn", "Corrected")
    assert turn([start, reply, end, reply], 1) == ("end_turn", "Corrected")
    for frames in (
        [start, end, reply],
        [start, reply, end | {"id": 2}],
        [start, reply | {"params": {"sessionId": "p", "update": child}}, end],
        [start, reply | {"params": {"sessionId": "q", "update": chunk}}, end],
        [start, reply, {"id": 1, "result": {"stopReason": "cancelled"}}],
        [start, reply, reply, end],
    ):
        assert turn(frames, 1) != ("end_turn", "Corrected")

    # The summary call can advertise tools. It still cannot prove delivery to the continuation.
    title = {"messages": [{"content": "title"}]}
    summary = {"messages": [{"content": "summary <template>"}], "tools": ["write"]}
    continuation = {"messages": [{"content": "resume"}], "tools": ["write"]}
    assert primary([title, summary, continuation]) == [[{"content": "resume"}]]
    assert primary([title, summary]) == []


if __name__ == "__main__":
    controls()
