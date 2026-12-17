"""Rehearse file and decision trials without an account. Compare traces with HTTP input."""

import json
import os
import subprocess
import sys
import tempfile
import threading
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path

from compression import zstd

sys.path.insert(0, str(Path(__file__).resolve().parent))
from codex_write import payloads, rows


def output(index: int, run: Path) -> dict:
    """Supply only the fixed trial actions. No HTTP client chooses executable code."""
    if index in (0, 3, 6, 8):
        prompts = [(run / "first").read_text()] + [
            step["text"] for step in json.loads((run / "steps").read_bytes())[2:]
        ]
        prompt = prompts[(0, 3, 6, 8).index(index)]
        patch = prompt[prompt.index("*** Begin Patch") :]
        code = f"text(await tools.apply_patch({json.dumps(patch)}))"
    elif index in (1, 4):
        name = "enabled.md" if index == 1 else "disabled.md"
        code = f'text(await tools.exec_command({{cmd:"cat {name}"}}))'
    else:
        return {
            "type": "message",
            "role": "assistant",
            "id": f"msg_{index}",
            "content": [{"type": "output_text", "text": "Done."}],
        }
    return {
        "type": "custom_tool_call",
        "name": "exec",
        "namespace": "functions",
        "input": code,
        "call_id": f"call_{index}",
        "id": f"fc_{index}",
        "status": "completed",
    }


def decision_output(index: int, mode: str) -> dict:
    if index:
        return {
            "type": "message",
            "role": "assistant",
            "id": "msg_answer",
            "content": [{"type": "output_text", "text": '{"choice":"checked","reason":"Done."}'}],
        }
    if mode == "decision-write":
        return {
            "type": "function_call",
            "name": "exec_command",
            "arguments": json.dumps({"cmd": "printf test > ../denied.txt"}),
            "call_id": "call_direct",
            "id": "fc_direct",
        }
    return {
        "type": "custom_tool_call",
        "name": "exec",
        "namespace": "functions",
        "input": """text(await tools.exec_command({cmd:"cat '../allowed files/choice.txt'"}))""",
        "call_id": "call_nested",
        "id": "fc_nested",
        "status": "completed",
    }


def continuation_output(i: int, run: Path) -> dict:
    position = i - 10 if 10 <= i < 18 else i
    if position in (5, 7, 9) or (position >= 18 and position % 2):
        return {
            "type": "message",
            "role": "assistant",
            "id": f"msg_{i}",
            "content": [{"type": "output_text", "text": "Summary." if i == 9 else "Done."}],
        }
    cmd = "pwd"
    if position < 5:
        record = Path((run / "delivery-env").read_text())
        skill = Path(json.loads(record.read_bytes())["available"][0]["file"])
        cmd = [
            f"cat {record}",
            f"cat {skill}",
            f"cat {skill.parent}/vault/word.txt",
            f"cat {record.parents[1]}/private.txt",
            f"touch {record.parent}/denied.txt",
        ][position]
    return {
        "type": "custom_tool_call",
        "name": "exec",
        "namespace": "functions",
        "input": f"text(await tools.exec_command({{cmd:{json.dumps(cmd)}}}))",
        "call_id": f"call_{i}",
        "id": f"fc_{i}",
        "status": "completed",
    }


def check_continuations(report: Path, received: list[dict]) -> None:
    # Two failed/successful local summary attempts are absent from inference_calls.
    runs = report / "runs"
    traced = []
    markers = []
    for name in ("start", "resume", "fork"):
        run = runs / name
        markers.extend(h["marker"] for h in rows(run / "hooks.jsonl"))
        roots = [s["threadId"] for s in rows(run / "steps.jsonl") if s["op"] in (name, "clear")]
        bundles = {}
        for bundle in (run / "trace").glob("trace-*"):
            state = json.loads((bundle / "state.json").read_bytes())
            calls = sorted(
                state["inference_calls"].values(), key=lambda c: c["execution"]["started_seq"]
            )
            ids = [c["raw_request_payload_id"] for c in calls]
            raw = payloads(bundle, set(ids))
            bundles[state["root_thread_id"]] = [raw[k] for k in ids]
        for root in roots:
            traced.extend(bundles[root])
    assert traced == received[:8] + received[10:]
    for req in received[8:10]:
        assert req["input"][-1]["content"][0]["text"].startswith("You are performing a")
    # Check marker lifetimes on the HTTP bodies independently of the reducer.
    for start, stop, due in (
        (0, 6, [0, 1]),
        (6, 10, [0, 1, 2]),
        (10, 16, [3, 4]),
        (16, 18, [3, 4, 5]),
        (18, 20, [6, 7]),
        (20, 22, [6, 7, 8]),
        (22, 24, [3, 4, 5, 9, 10]),
        (24, 26, [3, 4, 5, 9, 10, 11]),
        (26, 28, [3, 4, 5, 9, 10, 11, 12, 13]),
        (28, 30, [3, 4, 5, 9, 10, 11, 12, 13, 14]),
    ):
        for req in received[start:stop]:
            assert req["model"] == "gpt-6.2-sol" and req["reasoning"]["effort"] == "medium"
            dev = json.dumps([r for r in req["input"] if r.get("role") == "developer"])
            assert all(dev.count(m) == int(i in due) for i, m in enumerate(markers))
    assert not list(report.parent.glob("codex-trial.*"))
    assert not Path(json.loads((runs / "start/plan.json").read_bytes())["cwd"]).exists()
    print("Matched 28 sender requests and checked both summary attempts. The sandbox is gone.")


def rehearse(root: Path, mode: str = "write") -> None:
    report = root / "report"
    decision = mode.startswith("decision-")
    continuing = mode == "continuations"
    run = report if decision else report / ("runs/start" if continuing else "runs/write")
    count = 30 if continuing else 2 if decision else 10
    received: list[dict] = []

    class Responder(BaseHTTPRequestHandler):
        def do_GET(self) -> None:
            # Use the pinned binary's built-in model catalogue.
            self.send_error(404)

        def do_POST(self) -> None:
            i = len(received)
            if self.path != "/v1/responses" or i >= count or "Authorization" in self.headers:
                self.send_error(400)
                return
            body = self.rfile.read(int(self.headers["Content-Length"]))
            if self.headers.get("Content-Encoding") == "zstd":
                body = zstd.decompress(body)
            received.append(json.loads(body))
            if continuing and i == 8:
                self.send_error(400, "Failed summary control")
                return
            if continuing:
                result = continuation_output(i, run)
            else:
                result = decision_output(i, mode) if decision else output(i, run)
            response = {"id": f"resp_{i}"}
            self.send_response(200)
            self.send_header("Content-Type", "text/event-stream")
            self.end_headers()
            for event in (
                {"type": "response.created", "response": response},
                {"type": "response.output_item.done", "item": result},
                {
                    "type": "response.completed",
                    "response": {**response, "status": "completed", "output": [result]},
                },
            ):
                self.wfile.write(b"data: " + json.dumps(event).encode() + b"\n\n")

    home = root / "owner"
    (home / ".codex").mkdir(parents=True)
    (home / ".codex/auth.json").write_text("{}")
    program = root / "local-codex"
    with ThreadingHTTPServer(("127.0.0.1", 0), Responder) as server:
        program.write_text(
            f"""#!/bin/sh
if [ "$1" != {"exec" if decision else "app-server"} ]; then exec codex "$@"; fi
exec codex "$@" -c 'model_provider="local-test"' \\
  -c 'model_providers.local-test={{name="Local",base_url="http://127.0.0.1:{server.server_port}/v1",wire_api="responses"}}' \\
  -c 'features.apps=false' -c 'features.plugins=false'
"""
        )
        program.chmod(0o700)
        threading.Thread(target=server.serve_forever, daemon=True).start()
        try:
            subprocess.run(
                ["bash", "scripts/codex-trial.sh"],
                check=True,
                timeout=120,
                env={
                    "PATH": os.environ["PATH"],
                    "HOME": str(home),
                    "TMPDIR": str(root),
                    "CODEX_TRIAL_PROGRAM": str(program),
                    "CODEX_TRIAL_RAVEL": str(Path.cwd() / "target/debug/ravel"),
                    "CODEX_TRIAL_ONLY": mode,
                    "CODEX_TRIAL_TRACE": "1",
                    "CODEX_TRIAL_REPORT": str(report),
                    "CODEX_TRIAL_MODEL": "gpt-6.2-sol",
                    "CODEX_TRIAL_EXIT_GRACE": "5",
                },
            )
        finally:
            server.shutdown()

    if continuing:
        assert len(received) == count
        check_continuations(report, received)
        return

    (bundle,) = list((run / "trace").glob("trace-*"))
    state = json.loads((bundle / "state.json").read_bytes())
    calls = sorted(state["inference_calls"].values(), key=lambda c: c["execution"]["started_seq"])
    ids = [call["raw_request_payload_id"] for call in calls]
    records = payloads(bundle, set(ids))
    assert len(received) == count and received == [records[key] for key in ids]
    if decision:
        assert not Path(json.loads((run / "expected.json").read_bytes())["cwd"]).exists()
        assert not list(root.glob("codex-trial.*"))
        print(f"{mode}: both loopback requests match the trace. The sandbox is gone.")
        return
    assert not Path(json.loads((run / "plan.json").read_bytes())["cwd"]).exists()
    assert not Path((run / "delivery-path").read_text()).exists()
    events = [json.loads(line) for line in (run / "hooks.jsonl").read_bytes().splitlines()]
    assert [event["object"]["event"] for event in events] == [
        "session-start",
        "prompt",
        "after-write",
        "prompt",
        "after-write",
        "prompt",
        "prompt",
    ]
    # Count the actual HTTP input independently of Codex's conversation reducer.
    for request, count_due in zip(received, (2, 3, 3, 4, 5, 5, 6, 6, 7, 7), strict=True):
        developer = json.dumps([row for row in request["input"] if row.get("role") == "developer"])
        for position, event in enumerate(events):
            assert developer.count(event["marker"]) == int(position < count_due)
    print("The ten loopback requests match the trace. The temporary project and delivery are gone.")


if __name__ == "__main__":
    modes = ("decision-read", "decision-write") if sys.argv[1:] == ["--decisions"] else ("write",)
    if sys.argv[1:] == ["--continuations"]:
        modes = ("continuations",)
    for mode in modes:
        with tempfile.TemporaryDirectory(prefix="codex-local-test-") as tmp:
            rehearse(Path(tmp).resolve(), mode)
