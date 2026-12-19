"""A child, a replay or a quoted answer cannot stand in for live parent delivery."""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from claude_acp_checks import contexts, reply_report, result_for
from opencode_acp import turn


def test_live_answer() -> None:
    start = {"sent": True, "method": "session/prompt", "id": 3, "params": {"sessionId": "p"}}
    chunk = {"sessionUpdate": "agent_message_chunk", "content": {"text": "Corrected"}}
    reply = {"params": {"sessionId": "p", "update": chunk}}
    child = {"params": {"sessionId": "c", "update": chunk}}
    end = {"id": 3, "result": {"stopReason": "end_turn"}}
    assert turn([start, child, end, reply], 3) == ("end_turn", "")
    assert turn([start, reply, end], 3) == ("end_turn", "Corrected")

    answer = {"type": "tool_result", "tool_use_id": "second", "content": "Blue"}
    for result in [answer, answer | {"is_error": True}]:
        messages = [{"role": "user", "content": [result]}]
        assert result_for(messages, "second", error=bool(result.get("is_error"))) == "Blue"
        for wrong in (
            messages * 2,
            [{"role": "assistant", "content": [result]}],
            [{"role": "user", "content": [result | {"tool_use_id": "first"}]}],
            [{"role": "user", "content": [{"type": "text", "text": "Blue"}]}],
            [{"role": "user", "content": [result | {"is_error": not result.get("is_error")}]}],
        ):
            assert result_for(wrong, "second", error=bool(result.get("is_error"))) is None


def test_reply_history() -> None:
    expected = [["Queued"]]
    answer = {"reply": "Queued", "afterBlock": False, "texts": ["Queued"]}
    assert reply_report([answer], expected) == '[["Queued"]]'
    for stale in (None, ["Steered", "Queued"]):
        assert reply_report([answer | {"texts": stale}], expected).startswith("TEXT GAP ")
    assert reply_report([], []) == "NO PARENT CHECK"


def test_missing_feedback() -> None:
    start = {"role": "system", "content": "TRIAL_session-start_abc"}
    write = {"role": "system", "content": [{"type": "text", "text": "TRIAL_after-write_def"}]}
    assert contexts([write, start]) == ["TRIAL_after-write_def", "TRIAL_session-start_abc"]
    assert contexts([write | {"role": "user"}, start]) == ["TRIAL_session-start_abc"]


if __name__ == "__main__":
    test_live_answer()
    test_missing_feedback()
    test_reply_history()
