"""Rehearse a file trial without an account. Compare sender evidence with HTTP input."""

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


def rehearse(root: Path) -> None:
    report = root / "report"
    run = report / "runs/write"
    received: list[dict] = []

    class Responder(BaseHTTPRequestHandler):
        def do_GET(self) -> None:
            # Use the pinned binary's built-in model catalogue.
            self.send_error(404)

        def do_POST(self) -> None:
            i = len(received)
            if self.path != "/v1/responses" or i >= 10 or "Authorization" in self.headers:
                self.send_error(400)
                return
            body = self.rfile.read(int(self.headers["Content-Length"]))
            if self.headers.get("Content-Encoding") == "zstd":
                body = zstd.decompress(body)
            received.append(json.loads(body))
            result = output(i, run)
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
if [ "$1" != app-server ]; then exec codex "$@"; fi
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
                    "CODEX_TRIAL_ONLY": "write",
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
    assert len(received) == 10 and received == [records[key] for key in ids]
    assert not Path(json.loads((run / "plan.json").read_bytes())["cwd"]).exists()
    assert not Path((run / "delivery-path").read_text()).exists()
    print("The ten loopback requests match the trace. The temporary project and delivery are gone.")


if __name__ == "__main__":
    with tempfile.TemporaryDirectory(prefix="codex-file-test-") as tmp:
        rehearse(Path(tmp).resolve())
