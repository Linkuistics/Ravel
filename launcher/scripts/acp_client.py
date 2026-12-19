"""Trial-only ACP over stdio. Log both directions in the private run directory.

Use call for serial setup. During a prompt use request and receive so that
an intervening request cannot swallow a completion. Override answer for
the forms the fixture accepts. Unknown requests receive no permission.
"""

import json
import queue
import subprocess
import threading
import time
from pathlib import Path


class AcpClient:
    def __init__(self, run: Path, child: subprocess.Popen[bytes]) -> None:
        self.run = run
        self.child = child
        self.inbox: queue.Queue[dict] = queue.Queue()
        self.next_id = 0
        threading.Thread(target=self.read, daemon=True).start()

    def read(self) -> None:
        assert self.child.stdout
        for line in self.child.stdout:
            self.inbox.put({"at": time.monotonic_ns(), **json.loads(line)})
        self.inbox.put({})

    def record(self, message: dict) -> None:
        with (self.run / "acp.jsonl").open("a") as log:
            print(json.dumps(message), file=log)

    def send(self, **fields: object) -> None:
        assert self.child.stdin
        msg = {"jsonrpc": "2.0", **fields}
        self.record({"at": time.monotonic_ns(), "sent": True, **msg})
        self.child.stdin.write(json.dumps(msg).encode() + b"\n")
        self.child.stdin.flush()

    def request(self, method: str, **params: object) -> int:
        self.next_id += 1
        self.send(id=self.next_id, method=method, params=params)
        return self.next_id

    def receive(self, timeout: float) -> dict:
        try:
            msg = self.inbox.get(timeout=timeout)
        except queue.Empty:
            return {}
        assert msg, "adapter exited"
        self.record(msg)
        if "error" in msg:
            raise ValueError(msg["error"])
        if "method" in msg and "id" in msg:
            self.answer(msg)
        return msg

    def answer(self, msg: dict) -> None:
        self.send(id=msg["id"], error={"code": -32601, "message": "unsupported"})

    def call(self, method: str, **params: object) -> dict:
        rid = self.request(method, **params)
        deadline = time.monotonic() + 20
        while time.monotonic() < deadline:
            msg = self.receive(1)
            if msg.get("id") == rid and "method" not in msg:
                return msg["result"]
        raise TimeoutError(method)
