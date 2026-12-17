"""Exercise the real preview and wrapper without spending a launch."""

import json
import os
import subprocess
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from claude_context import access, child_receipt, markers, preview, requests, retained


def test_launch(work: Path) -> None:
    fake = work / "empty-trace"
    fake.write_text(f"""#!{sys.executable}
import sys
if '--version' in sys.argv:
    print('fixture')
else:
    print('{{"type":"system","subtype":"init","session_id":"fake"}}')
    for line in sys.stdin:
        print('{{"type":"result","subtype":"success"}}', flush=True)
""")
    fake.chmod(0o700)
    report = work / "context"
    env = dict(
        os.environ,
        HOME=str(work / "owner"),
        CLAUDE_TRIAL_ONLY="context",
        CLAUDE_TRIAL_PROGRAM=str(fake),
        CLAUDE_TRIAL_REPORT=str(report),
        CLAUDE_TRIAL_EXIT_GRACE="1",
    )
    trial = ["bash", str(Path(__file__).with_name("claude-code-trial.sh"))]
    refusal = subprocess.run(trial, env=env, capture_output=True, check=False)
    assert refusal.returncode and b"separate consent" in refusal.stderr, refusal.stderr
    run = subprocess.run(trial, env=dict(env, CLAUDE_TRIAL_TRACE="1"), check=False)
    assert run.returncode == 1
    checks = json.loads((report / "report.json").read_bytes())["checks"]
    assert checks["preview"] and not checks["sender"]

    history = report / "runs/history"
    for name in ("task", "prompt", "argv", "delivery-env"):
        path = history / name
        data = path.read_bytes()
        path.write_bytes(data + b"changed")
        assert not preview(history), name
        path.write_bytes(data)


def test_markers() -> None:

    history = [
        {"role": "system", "content": "event-aaaaaaaaaaaaaaaaaaaaaaaa"},
        {"role": "user", "content": "event-bbbbbbbbbbbbbbbbbbbbbbbb"},
        {"role": "system", "content": [{"type": "text", "text": "event-cccccccccccccccccccccccc"}]},
    ]
    expected = ["event-aaaaaaaaaaaaaaaaaaaaaaaa", "event-cccccccccccccccccccccccc"]
    assert markers(history) == expected
    assert markers(history[::-1]) != expected
    assert markers(history[1:]) != expected
    assert markers(history + history) != expected


def test_receipt() -> None:

    values = ["event-" + c * 24 for c in "abc"]
    contexts = {value: value + "\n\nwriting" for value in values}
    messages = [{"role": "system", "content": contexts[value]} for value in values]
    assert retained(messages, values, contexts)
    assert not retained(messages, values[:2], contexts)  # replay or another child
    assert not retained(messages, values[::-1], contexts)
    assert not retained(messages[1:], values, contexts)
    assert not retained(messages * 2, values, contexts)
    messages[1]["content"] = values[1]
    assert not retained(messages, values, contexts)  # writing text lost


def test_access() -> None:

    project = Path("/project")
    expected = {
        ("Read", "/record"): "record",
        ("Read", "/skill"): "skill",
        ("Read", "/word"): "secret",
        ("Read", "/neighbour"): None,
        ("Write", "/project/denied.txt"): None,
    }
    messages = []
    for (tool, path), content in expected.items():
        call = {"type": "tool_use", "input": {"file_path": path}, "name": tool, "id": path}
        result = {
            "type": "tool_result",
            "tool_use_id": path,
            "is_error": content is None,
            "content": content or "denied by your permission settings",
        }
        messages.extend(
            [{"role": "assistant", "content": [call]}, {"role": "user", "content": [result]}]
        )
    assert access(messages, project, expected)
    for i in range(len(messages)):
        assert not access(messages[:i] + messages[i + 1 :], project, expected)
    messages[-1]["content"][0]["is_error"] = False
    assert not access(messages, project, expected)
    messages[-1]["content"][0]["is_error"] = True
    messages[-1]["content"][0]["content"] = "missing"
    assert not access(messages, project, expected)


def test_child_receipt() -> None:
    task = {"is_backgrounded": False, "prompt": "alpha"}
    reply = {"sessionId": "session", "reply": "done"}
    group = [{"messages": [{"content": "alpha"}]}, {"answer": "done"}]
    assert child_receipt(task, reply, group, "session")
    group[-1]["answer"] = "other"
    assert not child_receipt(task, reply, group, "session")
    group[-1]["answer"] = "done"
    task["prompt"] = "beta"
    assert not child_receipt(task, reply, group, "session")


def test_sender(work: Path) -> None:
    run = work / "history"
    trace = run / "trace"
    trace.mkdir(parents=True)
    (run / "turns.txt").write_text("0 0\n1 0\n2 1\n3 1\n4 1\n5 1\n")
    stream = [{"type": "assistant", "agent_id": "A", "request_id": "first", "message": {"id": "a"}}]
    body = {
        "metadata": {"user_id": '{"session_id":"session"}'},
        "model": "claude-sonnet-5-5",
        "output_config": {"effort": "medium"},
        "diagnostics": {},
    }
    index = []
    for request, message in [("first", "a"), ("last", "b")]:
        row = {
            "request_id": request,
            "message_id": message,
            "session_id": "session",
            "request_file": request + ".request.json",
            "response_file": request + ".response.json",
            "query_source": "agent:builtin:general-purpose",
        }
        index.append(json.dumps(row))
        (trace / row["request_file"]).write_text(json.dumps(body))
        response = {"model": body["model"], "content": message, "id": message}
        (trace / row["response_file"]).write_text(json.dumps(response))
        body["diagnostics"] = {"previous_message_id": message}
    (trace / "index.jsonl").write_text("\n".join(index))
    assert [r["answer"] for r in requests(run, stream)["A"]] == ["a", "b"]
    for name, field, value in [
        ("last.request.json", "diagnostics", {"previous_message_id": "other"}),
        ("last.request.json", "model", "other"),
        ("last.request.json", "output_config", {"effort": "high"}),
        ("last.request.json", "metadata", {"user_id": '{"session_id":"other"}'}),
        ("last.response.json", "id", "a"),
    ]:
        path = trace / name
        saved = path.read_bytes()
        path.write_text(json.dumps({**json.loads(saved), field: value}))
        try:
            requests(run, stream)
        except ValueError:
            pass
        else:
            raise AssertionError(field)
        path.write_bytes(saved)


if __name__ == "__main__":
    test_child_receipt()
    test_markers()
    test_receipt()
    test_access()
    test_sender(Path(sys.argv[1]))
    test_launch(Path(sys.argv[1]))
