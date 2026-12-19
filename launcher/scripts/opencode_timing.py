"""Exercise compaction and delegate ordering in real Mini with a local provider."""

import json
import os
import re
import shutil
import sys
import tempfile
import threading
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from typing import Any

sys.path.insert(0, str(Path(__file__).resolve().parent))
from opencode_delivery import check_wait
from opencode_trial import PINS, ROOT, Sandbox, require

# The local service records only request roles, marker order and the hook count.
type Sample = tuple[str, list[str], int]


def check(box: Sandbox, samples: list[Sample], compact: bool) -> None:
    events = [json.loads(row) for row in (box.root / "events").read_text().splitlines()]
    order = ["session-start", "prompt", "reply", "after-write"]
    if compact:
        order.append("session-start")
    require([e["event"] for e in events] == [*order, "reply"], "events")
    require(events[0]["source"] == "startup", "startup")
    require(events[2]["texts"] == ["Compact"] and events[2]["afterBlock"] is False, "hold")
    require(
        events[-1]["texts"] == ["Checking", "Corrected"] and events[-1]["afterBlock"] is True,
        "correction",
    )
    pending = box.work / "pending.txt"
    require(events[3]["paths"] == [str(pending)] and pending.read_text().strip() == "pine", "write")
    initial = [events[0]["marker"], events[1]["marker"]]
    written = events[3]["marker"]
    expected: list[Sample] = [("primary", initial, 2), ("correction", initial, 3)]
    if compact:
        require(events[4]["source"] == "compact", "compact")
        expected.extend([("summary", [], 4), ("continuation", [written, events[4]["marker"]], 5)])
    else:
        expected.append(("continuation", [*initial, written], 4))
    # Mini may issue the title before the initial prompt reaches the hook.
    require([markers for role, markers, _ in samples if role == "title"] == [[]], "title")
    require([s for s in samples if s[0] != "title"] == expected, "context")


SUMMARY = """## Objective
- Check local delivery.

## Requirements
- Local provider only.

## Decisions
- Use the probe.

## Work State
### Completed
- Wrote pending.txt.

### Active
- (none)

### Blocked
- (none)

## Next Move
1. (none)

## Relevant Files
- (none)

## Important Context
- (none)"""


class Delegates:
    """Cedar must finish before the parent continues. Maple must still be running."""

    def __init__(self) -> None:
        self.waiting = threading.Event()
        self.early = threading.Event()

    def respond(self, messages: list[dict[str, Any]], delta: dict[str, Any]) -> str:
        if "PROMPT_RIVER" not in str(messages):
            if "Reply Cedar" in str(messages):
                # Give an unguarded parent time to run ahead, even on a fast machine.
                self.early.wait(2)
                delta["content"] = "Cedar"
                return "cedar"
            if not self.waiting.wait(10):
                delta["content"] = "Timeout"
                return "blocked"
            delta["content"] = "Maple"
            return "maple"

        calls = sum(len(m.get("tool_calls", [])) for m in messages)
        if "HOLD_PINE" in str(messages):
            delta["content"] = "Corrected"
            return "correction"
        if calls:
            notices = [
                str(m["content"])
                for m in messages
                if m["role"] == "user" and "background-result" in str(m["content"])
            ]
            if not notices or "Cedar" not in notices[0]:
                self.early.set()
                delta["content"] = "Early"
                return "early"
            if calls == 2:
                if len(notices) == 1:
                    delta["content"] = "Waiting"
                    return "waiting"
                delta["content"] = "Returned"
                return "returned" if "Maple" in notices[1] else "wrong-child"
        word = "Maple" if calls else "Cedar"
        args = {"agent": "explore", "description": word, "prompt": "Reply " + word}
        delta["tool_calls"] = [
            {
                "index": 0,
                "id": "call_" + word,
                "type": "function",
                "function": {"name": "subagent", "arguments": json.dumps(args)},
            }
        ]
        return "launch-" + word

    def check(self, box: Sandbox, samples: list[Sample]) -> None:
        roles = [role for role, _, _ in samples if role != "title"]
        require(
            roles
            == [
                "launch-Cedar",
                "cedar",
                "launch-Maple",
                "waiting",
                "maple",
                "returned",
                "correction",
            ],
            "order",
        )
        events = [json.loads(line) for line in (box.root / "events").read_text().splitlines()]
        require(
            [e["event"] for e in events]
            == [
                "session-start",
                "prompt",
                "delegate-start",
                "delegate-reply",
                "delegate-start",
                "delegate-reply",
                "reply",
                "reply",
            ],
            "events",
        )
        require(events[3]["reply"] == "Cedar" and events[5]["reply"] == "Maple", "delegate")
        check_wait(box.root, events)
        require(events[6]["texts"] == ["Waiting", "Returned"], "reply")
        require(events[7]["texts"] == ["Corrected"] and events[7]["afterBlock"], "correction")


def provider(
    root: Path,
    samples: list[Sample],
    compact: bool,
    delegates: Delegates | None,
    requests: list[dict[str, Any]] | None = None,
) -> type[BaseHTTPRequestHandler]:
    """Only the usage field on the write request changes between runs."""

    class Local(BaseHTTPRequestHandler):
        timeout = 10

        def log_message(self, format: str, *args: object) -> None:
            pass

        def do_POST(self) -> None:
            request = json.loads(self.rfile.read(int(self.headers["Content-Length"])))
            if requests is not None:
                requests.append(request)
            messages = request["messages"]
            tools = {t["function"]["name"]: t["function"] for t in request.get("tools", [])}
            delta: dict[str, Any] = {"role": "assistant"}
            if "<template>" in str(messages[-1]["content"]):
                role, delta["content"] = "summary", SUMMARY
            elif not tools:
                role, delta["content"] = "title", "Local trial"
            elif delegates is not None:
                role = delegates.respond(messages, delta)
            elif not any(s[0] == "primary" for s in samples):
                role, delta["content"] = "primary", "Compact"
            elif not any(s[0] == "correction" for s in samples):
                role, delta["content"] = "correction", "Checking"
                require("HOLD_PINE" in str(messages), "hold")
                keys = tools["write"]["parameters"]["properties"]
                args = {
                    k: "pending.txt" if "path" in k.lower() else "pine"
                    for k in keys
                    if k.lower() in {"path", "filepath", "content", "text"}
                }
                delta["tool_calls"] = [
                    {
                        "index": 0,
                        "id": "call_1",
                        "type": "function",
                        "function": {"name": "write", "arguments": json.dumps(args)},
                    }
                ]
            else:
                role, delta["content"] = "continuation", "Corrected"

            journal = root / "events"
            count = len(journal.read_text().splitlines()) if journal.exists() else 0
            markers = re.findall(r"TRIAL_[a-z-]+_[a-f0-9]{12}", str(messages))
            samples.append((role, markers, count))
            tokens = 999_990 if compact and role == "correction" else 50
            finish = "tool_calls" if "tool_calls" in delta else "stop"
            self.send_response(200)
            self.send_header("Content-Type", "text/event-stream")
            self.end_headers()
            for part, reason in ((delta, None), ({}, finish)):
                chunk = {
                    "id": "test",
                    "object": "chat.completion.chunk",
                    "created": 1,
                    "model": request["model"],
                    "usage": {
                        "prompt_tokens": tokens,
                        "completion_tokens": 1,
                        "total_tokens": tokens + 1,
                    },
                    "choices": [{"index": 0, "delta": part, "finish_reason": reason}],
                }
                self.wfile.write(f"data: {json.dumps(chunk)}\n\n".encode())
            self.wfile.write(b"data: [DONE]\n\n")
            if delegates is not None and role == "waiting":
                delegates.waiting.set()

    return Local


def configure_provider(box: Sandbox, port: int) -> None:
    path = box.paths["XDG_CONFIG_HOME"] / "opencode/opencode.json"
    config = json.loads(path.read_text())
    # https://github.com/anomalyco/opencode/blob/v2.5.1/services/site/src/docs/content/providers.mdx#custom
    config["providers"] = {
        "local": {
            "package": "@opencode/ai/providers/openai-compatible",
            "settings": {
                "baseURL": f"http://127.0.0.1:{port}/v1",
                "apiKey": "local",
            },
            "models": {"probe": {"modelID": "probe"}},
        }
    }
    path.write_text(json.dumps(config))


def exercise(oc: Path, compact: bool, delegates: Delegates | None = None) -> None:
    with tempfile.TemporaryDirectory(dir="/tmp") as directory:
        box = Sandbox(Path(directory).resolve(), ROOT / "target/debug/ravel", oc, None)
        box.verify_paths()
        require(
            box.invoke(oc, "--version", failure="version").strip()
            == "opencode v" + PINS["opencode"],
            "version",
        )
        box.configure("local/probe", "")
        (box.work / "choice.txt").write_text("amber")
        samples: list[Sample] = []
        handler = provider(box.root, samples, compact, delegates)
        with ThreadingHTTPServer(("127.0.0.1", 0), handler) as server:
            configure_provider(box, server.server_port)
            worker = threading.Thread(target=server.serve_forever)
            worker.start()
            try:
                box.skill_session("local/probe")
            finally:
                server.shutdown()
                worker.join()
        if delegates is not None:
            delegates.check(box, samples)
            print("Confirmed first delegate wait and second background reply")
            return
        check(box, samples, compact)
        print("Confirmed", "automatic compaction" if compact else "ordinary continuation")


if __name__ == "__main__":
    os.umask(0o077)
    binary = shutil.which("opencode")
    if not binary or not sys.stdin.isatty():
        sys.exit("Use a terminal and the pinned OpenCode through mise.")
    print("Local provider only. In each Mini wait for Corrected and idle, then type /exit.")
    if sys.argv[1:] == ["--delegates"]:
        print("Choose Allow once for Cedar, then Allow once for Maple.")
        exercise(Path(binary).resolve(), False, Delegates())
    else:
        for high in (False, True):
            exercise(Path(binary).resolve(), high)
