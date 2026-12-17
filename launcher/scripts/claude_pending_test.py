"""Check the pending-write trial without a sign-in."""

import json
import os
import subprocess
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from claude_context import preview


def test_launch(work: Path) -> None:
    fake = work / "pending-fake"
    fake.write_text(f"""#!{sys.executable}
import os, sys
if '--version' in sys.argv:
    print('fixture')
else:
    print(os.environ.get('CLAUDE_AUTOCOMPACT_PCT_OVERRIDE', 'default'), file=sys.stderr)
    for line in sys.stdin:
        print('{{"type":"result","subtype":"success"}}', flush=True)
""")
    fake.chmod(0o700)
    for case, pct in [("pending-control", "default"), ("pending", "7")]:
        report = work / case
        env = dict(
            os.environ,
            HOME=str(work / "owner"),
            CLAUDE_TRIAL_ONLY=case,
            CLAUDE_TRIAL_PROGRAM=str(fake),
            CLAUDE_TRIAL_REPORT=str(report),
            CLAUDE_TRIAL_EXIT_GRACE="1",
            CLAUDE_TRIAL_PERCENT="7",
        )
        trial = ["bash", str(Path(__file__).with_name("claude-code-trial.sh"))]
        refusal = subprocess.run(trial, env=env, capture_output=True, check=False)
        assert refusal.returncode and b"separate consent" in refusal.stderr, refusal.stderr
        attempt = subprocess.run(trial, env=dict(env, CLAUDE_TRIAL_TRACE="1"), check=False)
        run = report / "runs" / case
        assert attempt.returncode == 1 and preview(run)
        assert (run / "claude.stderr").read_text().strip() == pct
        assert "complete" in json.loads((report / "report.json").read_bytes())["failed"]


def test_receipt() -> None:
    from claude_pending import receipt

    old, prompt, write, fresh = ["event-" + letter * 24 for letter in "abcd"]
    contexts = {key: key + " full" for key in (old, prompt, write, fresh)}
    result = {"type": "tool_result", "tool_use_id": "one", "content": "complete"}
    call = {
        "type": "tool_use",
        "id": "one",
        "name": "Write",
        "input": {},
        "caller": {"type": "direct"},
    }

    def exercise(compact: bool) -> None:
        expected = [write, fresh] if compact else [old, prompt, write]

        def holds(
            outputs: list[dict], markers: list[str], calls: list[dict], short: bool = False
        ) -> bool:
            history = [
                {
                    "role": "assistant",
                    "content": [{k: v for k, v in c.items() if k != "caller"} for c in calls],
                },
                {"role": "user", "content": outputs},
                *[{"role": "system", "content": m if short else contexts[m]} for m in markers],
            ]
            return receipt(history, call, result, contexts, expected)

        assert holds([result], expected, [call])
        for bad in (
            [],
            [result, result],
            [dict(result, content="part")],
            [dict(result, tool_use_id="other")],
            [dict(result, is_error=True)],
        ):
            assert not holds(bad, expected, [call])
        for marker in expected:
            assert not holds([result], [m for m in expected if m != marker], [call])
            assert not holds([result], [*expected, marker], [call])
        assert not holds([result], expected[::-1], [call])
        assert not holds([result], expected, [call], True)
        assert not holds([result], expected, [])
        assert not holds([result], expected, [dict(call, input={"content": "wrong"})])
        if compact:
            assert not holds([result], [old, *expected], [call])

    exercise(False)
    exercise(True)


def test_summary() -> None:
    from claude_pending import summary_matches

    retry = {"response": {"stop_reason": "tool_use"}, "answer": "Writing"}
    done = {"response": {"stop_reason": "end_turn"}, "answer": "<summary>Old work.</summary>"}
    continuation = "This session is being continued. Summary: Old work."
    assert summary_matches([done], continuation)
    assert summary_matches([retry, done], continuation)
    assert not summary_matches([done, retry], continuation)
    assert not summary_matches([done, done], continuation)
    assert not summary_matches([done], "This session is being continued. Other work.")


def test_correction() -> None:
    from claude_pending import correction_matches

    first = {"texts": ["Ready"], "reply": "Ready", "afterBlock": False}
    last = {"texts": ["Writing", "Finished"], "reply": "Finished", "afterBlock": True}
    stops = [{"last_assistant_message": text} for text in ("Ready", "Finished")]

    def matches(reply: dict) -> bool:
        return correction_matches(first, reply, stops, ["Ready"], ["Writing"], ["Finished"])

    assert matches(last)
    assert not matches(dict(last, afterBlock=False))
    assert not matches(dict(last, reply="Writing"))
    for changed in [None, ["Finished"], ["Finished", "Writing"], ["Ready", "Writing", "Finished"]]:
        assert not matches(dict(last, texts=changed))


def test_order() -> None:
    from claude_pending import sender_order

    primary = ["sdk", "sdk", "sdk"]
    automatic = ["sdk", "sdk", "compact", "compact", "sdk"]
    assert sender_order(primary, False)
    assert sender_order(automatic, True)
    assert not sender_order(primary, True)
    assert not sender_order(automatic, False)
    for misplaced in (["compact", *primary], [*primary, "compact"], [*automatic, "sdk"]):
        assert not sender_order(misplaced, True)


if __name__ == "__main__":
    test_launch(Path(sys.argv[1]))
    test_receipt()
    test_order()
    test_summary()
    test_correction()
