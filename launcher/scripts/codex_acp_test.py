"""Reject a replacement prompt or mere acknowledgement as a continuation."""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
import codex_acp as acp


def test_continuation() -> None:
    end = {"method": "turn/completed", "params": {"threadId": "root", "turn": {"id": "t"}}}
    start = {"method": "turn/started", "params": end["params"]}
    other = {"method": "turn/started", "params": {"threadId": "root", "turn": {"id": "u"}}}
    request = {
        "client_metadata": {"thread_id": "root", "turn_id": "t"},
        "input": [{"role": "user", "content": [{"text": "steer"}]}],
    }
    assert acp.admitted([request], "root", "t", "steer")
    assert not acp.admitted([], "root", "t", "steer")
    assert not acp.admitted([request], "child", "t", "steer")
    assert not acp.admitted([request], "root", "u", "steer")
    assert not acp.admitted(
        [request | {"input": [{"role": "assistant", "content": [{"text": "steer"}]}]}],
        "root",
        "t",
        "steer",
    )
    assert acp.same_turn([start, end], "root", "t")
    for broken in ([start], [start, end, other], [end, start], [start, start, end]):
        assert not acp.same_turn(broken, "root", "t")


def test_child_updates() -> None:
    idle = {
        "sessionUpdate": "subagent_update",
        "sessionId": "p:subagent:a",
        "state": {"state": "idle", "stopReason": "end_turn"},
    }
    reply = {
        "sessionUpdate": "session_message",
        "senderSessionId": "p:subagent:a",
        "recipientSessionId": "p",
        "content": [{"type": "text", "text": "Indigo"}],
    }
    assert acp.child_updates([idle, reply], "p", ["a"], ["Indigo"])
    assert not acp.child_updates([idle, reply, reply], "p", ["a"], ["Indigo"])
    assert not acp.child_updates([idle, reply], "p", ["b"], ["Indigo"])
    assert not acp.child_updates([idle, reply], "p", ["a"], [])
    assert not acp.child_updates([idle], "p", ["a"], ["Indigo"])
    cancel = idle | {"state": {"state": "idle", "stopReason": "cancelled"}}
    assert acp.child_updates([cancel], "p", ["a"], [])
    assert not acp.child_updates([cancel, reply], "p", ["a"], [])


def test_delegate_history() -> None:
    task = {
        "sessionUpdate": "session_message",
        "messageId": "call_0:to:a",
        "senderSessionId": "p",
        "recipientSessionId": "p:subagent:a",
    }
    link = {
        "sessionUpdate": "session_message",
        "messageId": "m",
        "senderSessionId": "p",
        "senderMessageId": "call_0:to:a",
    }
    reply = {
        "sessionUpdate": "session_message",
        "senderSessionId": "p:subagent:a",
        "recipientSessionId": "p",
        "content": [{"type": "text", "text": "Done."}],
    }
    assert acp.delegate_history([task, link, reply], "p", ["a"])
    for fault in (
        [],
        [link],
        [task, task],
        [task | {"recipientSessionId": "other"}],
        [task, link | {"content": ["visible"]}],
    ):
        assert not acp.delegate_history([*fault, reply], "p", ["a"])
    assert not acp.delegate_history([task, reply, reply], "p", ["a"])


def test_form() -> None:
    colour = {"title": "Which colour for the wall?", "oneOf": [{"const": "Red"}, {"const": "Blue"}]}
    form = {
        "method": "elicitation/create",
        "id": 3,
        "params": {"toolCallId": "call_1", "requestedSchema": {"properties": {"colour": colour}}},
    }
    answer = {"sent": True, "id": 3, "result": {"action": "accept", "content": {"colour": "Blue"}}}
    assert acp.revised_only([form, answer])
    assert not acp.revised_only([form, form, answer])
    assert not acp.revised_only([form, answer | {"id": 4}])
    colour["title"] = "Which colour for paint-k42?"
    assert not acp.revised_only([form, answer])


def test_parent_messages() -> None:
    item = {"type": "agentMessage", "id": "m", "text": "Silver"}
    native = [{"method": "item/completed", "params": {"threadId": "p", "item": item}}]
    message = {
        "sessionUpdate": "agent_message_chunk",
        "messageId": "m",
        "content": {"text": "Silver"},
    }
    event = {"method": "session/update", "params": {"sessionId": "p", "update": message}}
    assert acp.parent_messages(native, [event], "p")
    assert not acp.parent_messages(native, [event, event], "p")
    assert not acp.parent_messages(native, [event], "child")
    message["content"]["text"] = "Gold"
    assert not acp.parent_messages(native, [event], "p")


if __name__ == "__main__":
    test_continuation()
    test_child_updates()
    test_delegate_history()
    test_form()
    test_parent_messages()
