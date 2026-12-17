"""Exercise the positional launch and terminal evidence without an account."""

import json
import os
import subprocess
import sys
import tempfile
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))


def test_launch(work: Path, mode: str) -> None:
    owner = work / "owner"
    (owner / "Library/Keychains").mkdir(parents=True)
    (owner / ".claude").mkdir()
    (owner / ".claude/.credentials.json").touch()
    fake = work / "terminal-fake"
    fake.write_text(f"""#!{sys.executable}
import os, sys
if '--version' in sys.argv:
    print('fixture')
else:
    assert all(os.isatty(i) for i in range(3))
    assert '-p' not in sys.argv and sys.argv[-2] == '--'
    assert 'ANTHROPIC_API_KEY' not in os.environ
    print('Positional', sys.argv[-1].encode().hex(), flush=True)
""")
    fake.chmod(0o700)
    report = work / "capture"
    env = dict(
        os.environ,
        HOME=str(owner),
        ANTHROPIC_API_KEY="must-not-reach-the-terminal",
        CLAUDE_TRIAL_ONLY=mode,
        CLAUDE_TRIAL_PROGRAM=str(fake),
        CLAUDE_TRIAL_REPORT=str(report),
        CLAUDE_TRIAL_TRACE="0",
    )
    trial = ["bash", str(Path(__file__).with_name("claude-code-trial.sh"))]
    refused = subprocess.run(trial, env=env, capture_output=True, timeout=60, check=False)
    assert refused.returncode and b"separate consent" in refused.stderr, refused.stderr
    result = subprocess.run(
        trial,
        env=dict(env, CLAUDE_TRIAL_TRACE="1"),
        input=b"",
        capture_output=True,
        timeout=60,
        check=False,
    )
    run = report / "runs" / mode
    assert result.returncode == 1 and (run / "terminal").exists(), result.stderr
    assert (
        b"Positional " + (run / "prompt").read_bytes().hex().encode()
        in (run / "terminal").read_bytes()
    )
    assert not Path((run / "delivery-path").read_text()).exists()
    checks = json.loads((report / "report.json").read_bytes())["checks"]
    assert checks["preview"] and not checks["complete"]

    from claude_context import positional_preview

    for name in ("argv", "prompt", "task", "delivery-env"):
        path = run / name
        original = path.read_bytes()
        path.write_bytes(original + b"extra")
        assert not positional_preview(run), name
        path.write_bytes(original)


def test_dialog() -> None:
    from claude_terminal import dialog

    visible = b"1. Spring\r\n2. Autumn\r\nEnter to select"
    assert dialog(visible)
    assert not dialog(visible.replace(b"Enter to select", b""))
    assert not dialog(b"1. Amber\r\n2. Indigo\r\n" + visible)
    assert not dialog(b"Spring and Autumn")
    assert not dialog(b"Enter to select" + visible)
    assert not dialog(visible + b"1.Amber")
    assert not dialog(visible.replace(b"Autumn", b"Winter"))


def test_question_results() -> None:
    from claude_terminal import answered

    denied = {"tool_use_id": "a", "content": "hook error: reason", "is_error": True}
    allowed = {"tool_use_id": "b", "content": 'The answer is "Spring"'}
    assert answered(denied, allowed, "a", "b", "reason")
    for changed in (dict(denied, content=""), dict(denied, is_error=False), allowed):
        assert not answered(changed, allowed, "a", "b", "reason")
    for changed in (dict(allowed, content="Autumn"), dict(allowed, is_error=True), denied):
        assert not answered(denied, changed, "a", "b", "reason")


def test_replies() -> None:
    from claude_terminal import replies_match

    responses = [[], [], ["Spring"], ["Checking"], ["Word"], ["Next"], ["Corrected"]]
    events = [
        {"texts": parts, "reply": parts[-1], "afterBlock": after}
        for parts, after in [
            (["Spring"], False),
            (["Checking", "Word"], True),
            (["Next"], False),
            (["Corrected"], True),
        ]
    ]
    stops = [
        {"last_assistant_message": e["reply"], "stop_hook_active": e["afterBlock"]} for e in events
    ]
    assert replies_match(events, stops, responses)
    for i, event in enumerate(events):
        for change in ({"afterBlock": not event["afterBlock"]}, {"texts": None}, {"reply": "bad"}):
            changed = events.copy()
            changed[i] = {**event, **change}
            assert not replies_match(changed, stops, responses)
        assert not replies_match(events, stops[:i] + stops[i + 1 :], responses)
    assert not replies_match(events, stops, [*responses[:3], [], *responses[4:]])
    assert not replies_match(events + events[-1:], stops, responses)


def test_question() -> None:
    from claude_terminal import question_matches

    question = {
        "header": "Choice",
        "question": "Which one?",
        "options": [{"label": "A"}, {"label": "B"}],
    }
    call = {"name": "AskUserQuestion", "id": "q", "input": {"questions": [question]}}
    native = {"tool_name": "AskUserQuestion", "tool_use_id": "q", "tool_input": call["input"]}
    event = {
        "questions": [
            {
                "header": "Choice",
                "question": "Which one?",
                "options": [
                    {"label": "A", "description": None, "preview": None},
                    {"label": "B", "description": None, "preview": None},
                ],
            }
        ]
    }
    assert question_matches(call, native, event, ["A", "B"])
    assert not question_matches(call, native, event, ["B", "A"])
    assert not question_matches(call, dict(native, tool_use_id="x"), event, ["A", "B"])
    assert not question_matches(call, native, {"questions": []}, ["A", "B"])


if __name__ == "__main__":
    for mode in ("terminal", "timing"):
        with tempfile.TemporaryDirectory() as directory:
            test_launch(Path(directory), mode)
    test_dialog()
    test_question_results()
    test_replies()
    test_question()
