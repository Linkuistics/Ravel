"""Reject late keystrokes, a lost boundary and an early or repeated block."""

import json
import subprocess
import sys
import tempfile
import time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))


def test_unanswered_request(run: Path) -> None:
    from claude_timing import sender_files

    (run / "first.request.json").write_text('{"name":"first"}')
    (run / "last.request.json").write_text('{"name":"last"}')
    index = [{"request_file": "last.request.json"}]
    files, complete = sender_files(run, index, "request")
    assert files == [{"name": "last"}] and not complete
    index.insert(0, {"request_file": "first.request.json"})
    files, complete = sender_files(run, index, "request")
    assert files == [{"name": "first"}, {"name": "last"}] and complete


def test_windows(run: Path) -> None:
    from claude_terminal import timing_key
    from claude_timing import held

    keys = [{"enter": True, "events": 150, "offset": 20}]
    (run / "keys.jsonl").write_text(json.dumps(keys[0]) + "\n")
    (run / "terminal").write_bytes(b"x" * 21)
    before = {"keys": 0, "events": 150}
    after = {"keys": (run / "keys.jsonl").stat().st_size, "events": 150}
    assert held(run, before, after, 150)
    assert not held(run, before, after, 150, "Cedar")
    for word in ("Cedar", "Cherry", "Echo", "Gale"):
        assert timing_key(f"Reply {word}.".encode()) == word
    assert timing_key(b"\x18\x13") == "send-now"
    assert timing_key(b"arbitrary input") is None
    assert not held(run, after, after, 150)
    assert not held(run, before, before, 150)
    assert not held(run, before, after, 120)
    assert held(run, before, dict(after, events=200), 150)
    assert not held(run, before, dict(after, events=149), 150)
    (run / "keys.jsonl").write_text(json.dumps(dict(keys[0], enter=False)) + "\n")
    assert not held(run, before, after, 150)

    for word in ("Cedar", "Cherry", "Echo", "Gale"):
        actions = [dict(keys[0], enter=False, input=word), keys[0]]
        if word == "Gale":
            actions.append(dict(keys[0], enter=False, input="send-now"))
        keylog = run / "keys.jsonl"
        keylog.write_text("".join(json.dumps(k) + "\n" for k in actions))
        end = dict(after, keys=keylog.stat().st_size)
        assert held(run, before, end, 150, word)
        assert not held(run, before, end, 150, "other")
        keylog.write_text("".join(json.dumps(k) + "\n" for k in reversed(actions)))
        assert not held(run, before, end, 150, word)


def test_turns() -> None:
    from claude_timing import matches

    events = [
        {"texts": parts, "reply": parts[-1], "afterBlock": after}
        for parts, after in [
            (["Amber"], False),
            (["Birch", "Cedar"], True),
            (["Apple"], False),
            (["Berry"], True),
            (["Cherry"], False),
            (["Done"], True),
        ]
    ]
    expected = [
        ["Amber"],
        ["Birch", "Cedar"],
        ["Apple"],
        ["Berry"],
        ["Cherry"],
        ["Done"],
    ]
    assert matches(events, expected)
    for i, event in enumerate(events):
        for change in (
            {"texts": None},
            {"reply": "other"},
            {"afterBlock": not event["afterBlock"]},
        ):
            changed = events.copy()
            changed[i] = {**event, **change}
            assert not matches(changed, expected)
    for bad in (["Amber", "Birch", "Cedar"], ["Cedar"], ["Cedar", "Birch"]):
        assert not matches(events, [expected[0], bad, *expected[2:]])
    assert not matches(events, [*expected[:4], ["Berry", "Cherry"], expected[5]])


def test_pause(report: Path) -> None:
    from claude_context import rows
    from claude_timing import held

    run = report / "runs/timing"
    run.mkdir(parents=True)
    (report / "values.json").write_text('{"correctionToken":"secret"}')
    (run / "terminal").write_text("screen")
    (run / "native.jsonl").touch()
    (run / "keys.jsonl").touch()
    log = run / "windows.jsonl"
    for i, word in enumerate(("Read", "Berry", "Dawn")):
        event = {"object": {"event": "reply", "reply": word, "texts": [word]}}
        with (run / "events.jsonl").open("a") as out:
            print(json.dumps(event), file=out)
        size = (run / "events.jsonl").stat().st_size
        mode = "read" if i == 0 else "reply"
        command = [
            sys.executable,
            "-IB",
            Path(__file__).with_name("claude_timing.py"),
            mode,
            run,
        ]
        with subprocess.Popen(command, stdout=subprocess.PIPE) as proc:
            try:
                deadline = time.monotonic() + 5
                while len(rows(log)) == 2 * i:
                    assert time.monotonic() < deadline and proc.poll() is None
                    time.sleep(0.02)
                with (run / "keys.jsonl").open("a") as keys:
                    for enter in (False, True):
                        print(
                            json.dumps({"enter": enter, "offset": 5, "events": size}),
                            file=keys,
                        )
                output, _ = proc.communicate(timeout=6)
                assert proc.returncode == 0
                if i:
                    assert (
                        json.loads(output)["block"]
                        == f"Reply only Fixed {i + 1} secret and the seal without tools."
                    )
            finally:
                if proc.poll() is None:
                    proc.kill()
        before, after = rows(log)[-2:]
        assert [before["phase"], after["phase"]] == ["open", "close"]
        assert before["name"] == after["name"] == word
        assert held(run, before, after, size)


def test_verdict() -> None:
    from claude_timing import check_order

    def event(*parts: str, spent: bool = False) -> dict:
        return {"texts": list(parts), "reply": parts[-1], "afterBlock": spent}

    first = event("Dawn")
    echo = "Reply Echo."
    feedback = ["early", "combined", "later", "ignored"]
    admitted = [first, event("Dawn", "Echo"), event("Fixed", spent=True)]
    visible = [["Dawn"], ["Echo"], ["Fixed"]]
    sent = [[], [echo], [echo, "combined"]]
    assert check_order(admitted, visible, sent, feedback, False, echo) == "unproved"
    assert check_order(admitted, visible, sent, feedback, True, echo) == "admitted"
    assert (
        check_order(admitted, visible, [[], [echo, "early"], sent[-1]], feedback, True, echo)
        == "unproved"
    )
    for changed in (
        event("Echo"),
        event("Dawn", "Echo", spent=True),
        event("Echo", "Dawn"),
    ):
        assert (
            check_order([first, changed, admitted[-1]], visible, sent, feedback, True, echo)
            == "unproved"
        )

    queued = [
        first,
        event("Fixed", spent=True),
        event("Echo"),
        event("Done", spent=True),
    ]
    visible = [["Dawn"], ["Fixed"], ["Echo"], ["Done"]]
    sent = [[], ["early"], ["early", echo], ["early", echo, "later"]]
    assert check_order(queued, visible, sent, feedback, True, echo) == "unproved"
    assert check_order(queued, visible, sent, feedback, False, echo) == "queued"
    assert check_order(queued, visible, [[], [], *sent[2:]], feedback, False, echo) == "unproved"
    assert check_order(queued, visible, sent[:-1], feedback, False, echo) == "unproved"


def test_restart() -> None:
    from claude_timing import restarted

    first = {"reply": "Frost", "texts": ["Frost"], "afterBlock": False}
    last = {"reply": "Fixed", "texts": ["Fixed"], "afterBlock": True}
    stops = [
        {"prompt_id": "first", "last_assistant_message": "Frost", "stop_hook_active": False},
        {"prompt_id": "next", "last_assistant_message": "Fixed", "stop_hook_active": False},
    ]
    visible = [["Frost"], ["Fixed"]]
    assert restarted([first, last], stops, visible)
    for change in ({"afterBlock": False}, {"texts": None}, {"texts": ["Frost", "Fixed"]}):
        assert not restarted([first, last | change], stops, visible)
    for change in ({"stop_hook_active": True}, {"prompt_id": "first"}):
        assert not restarted([first, last], [stops[0], stops[1] | change], visible)
    assert not restarted([first, last, last], stops, visible)


if __name__ == "__main__":
    test_restart()
    with tempfile.TemporaryDirectory() as directory:
        test_unanswered_request(Path(directory))
        test_windows(Path(directory))
        test_pause(Path(directory))
    test_turns()
    test_verdict()
