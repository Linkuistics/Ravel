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
from codex_write import payloads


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


def rehearse(root: Path, mode: str = "write") -> None:
    report = root / "report"
    decision = mode.startswith("decision-")
    run = report if decision else report / "runs/write"
    count = 2 if decision else 10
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
    for mode in modes:
        with tempfile.TemporaryDirectory(prefix="codex-local-test-") as tmp:
            rehearse(Path(tmp).resolve(), mode)
