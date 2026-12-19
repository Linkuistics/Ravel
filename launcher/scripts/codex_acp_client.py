"""Account-free comparison with the published Codex ACP adapter. Trial use only."""

import json
import os
import shlex
import subprocess
import sys
import threading
import time
from pathlib import Path
from typing import IO

sys.path.insert(0, str(Path(__file__).resolve().parent))
from acp_client import AcpClient
from codex_write import rows

CONTINUE = ("Continue after the first child update.", "Continue after the second child update.")


def same_turn(stream: list[dict], root: str, turn: str) -> bool:
    return [
        (m["method"], m["params"]["turn"]["id"])
        for m in stream
        if m.get("method") in ("turn/started", "turn/completed") and m["params"]["threadId"] == root
    ] == [("turn/started", turn), ("turn/completed", turn)]


def relay(run: Path, program: str, args: list[str]) -> int:
    """Record the two native streams. Forward each line unchanged."""
    flags = (run / "server-argv").read_text().split("\0")[:-1]
    with subprocess.Popen(
        [program, *args, *flags], stdin=subprocess.PIPE, stdout=subprocess.PIPE
    ) as server:
        assert server.stdin and server.stdout

        def copy(source: IO[bytes], destination: IO[bytes], name: str) -> None:
            with (run / name).open("xb") as log:
                for line in source:
                    log.write(
                        json.dumps({"at": time.monotonic_ns(), **json.loads(line)}).encode() + b"\n"
                    )
                    log.flush()
                    destination.write(line)
                    destination.flush()
            destination.close()

        threading.Thread(
            target=copy, args=(sys.stdin.buffer, server.stdin, "sent.jsonl"), daemon=True
        ).start()
        copy(server.stdout, sys.stdout.buffer, "stream.jsonl")
        return server.wait(timeout=5)


class Client(AcpClient):
    def __init__(self, run: Path, child: subprocess.Popen[bytes], scenario: str) -> None:
        super().__init__(run, child)
        self.scenario = scenario
        self.root = ""

    def answer(self, msg: dict) -> None:
        if msg["method"] == "elicitation/create":
            self.send(id=msg["id"], result={"action": "accept", "content": {"colour": "Blue"}})
        else:
            super().answer(msg)

    def turn(self, step: dict) -> dict:
        path = self.run / "stream.jsonl"
        offset = path.read_bytes().count(b"\n")
        stream: list[dict] = []
        events: list[dict] = []
        commands: list[dict] = []
        stops: list[dict] = []
        position = 0
        record: dict = {"op": "turn", "threadId": self.root, "streamFrom": offset}
        text = step.get("text") or (self.run / "prompt").read_text()
        prompt = self.request(
            "session/prompt", sessionId=self.root, prompt=[{"type": "text", "text": text}]
        )
        steer = None
        idle = False
        child = None
        cancelled = False
        responses: set[int] = set()
        deadline = time.monotonic() + 40
        while time.monotonic() < deadline:
            msg = self.receive(0.02)
            params = msg.get("params", {})
            update = params.get("update", {})
            if update.get("sessionUpdate") == "subagent_update":
                child = update["sessionId"]
                idle |= update.get("state", {}).get("state") == "idle"
            if "result" in msg:
                responses.add(msg["id"])
            if steer and msg.get("id") == steer and "result" in msg and "pending" in step:
                (self.run / "accepted").touch()
            # Read complete native records once. The trial uses native events
            # for the direct control's timing, never to send or edit input.
            with path.open("rb") as log:
                log.seek(position)
                for line in log:
                    if not line.endswith(b"\n"):
                        break
                    position += len(line)
                    stream.append(json.loads(line))
                    if len(stream) <= offset:
                        continue
                    event = stream[-1]
                    params = event.get("params", {})
                    if params.get("threadId") != self.root:
                        continue
                    events.append(event)
                    if (
                        event.get("method") == "item/started"
                        and params["item"]["type"] == "commandExecution"
                    ):
                        commands.append(params["item"])
                    if event.get("method") == "hook/completed":
                        hook = params["run"]
                        if hook["source"] == "sessionFlags" and hook["eventName"] == "stop":
                            stops.append(hook)
            if not cancelled:
                if (
                    step.get("observeChild") == "cancel"
                    and child
                    and stops
                    and stops[-1]["status"] == "completed"
                ):
                    self.send(method="session/cancel", params={"sessionId": child})
                    cancelled = True
                if step.get("interrupt") and commands:
                    self.send(method="session/cancel", params={"sessionId": self.root})
                    cancelled = True
            reason = None
            if commands and "steer" in step:
                reason = step["steer"]
            if "pending" in step and (self.run / "waiting").exists():
                reason = step["pending"]
            if step.get("observeChild") == "finish" and idle:
                reason = CONTINUE[int("text" in step)]
            if reason and steer is None:
                # https://github.com/agentclientprotocol/codex-acp/blob/71ac83e8/docs/steering.md
                steer = self.request(
                    "_session/steering",
                    sessionId=self.root,
                    prompt=[] if self.scenario == "empty" else [{"type": "text", "text": reason}],
                    _meta={"steering": {"idleBehavior": "promptRequired"}},
                )
            if (
                prompt in responses
                and (not step.get("observeChild") or idle)
                and (not steer or steer in responses)
            ):
                break
        else:
            raise TimeoutError("prompt")
        (end,) = [m["params"]["turn"] for m in events if m.get("method") == "turn/completed"]
        assert same_turn(events, self.root, end["id"])
        record.update(turnId=end["id"], status=end["status"], streamTo=len(stream))
        sent = rows(self.run / "sent.jsonl")
        if cancelled:
            rid = [m["id"] for m in sent if m.get("method") == "turn/interrupt"][-1]
            if step.get("interrupt"):
                record["during"] = {"request": rid, "item": commands[0]["id"]}
            else:
                record["cancelRequest"] = rid
        if "steer" in step or "pending" in step:
            rid = [m["id"] for m in sent if m.get("method") == "turn/steer"][-1]
            record["during"] = {"request": rid, "item": (commands or stops)[0]["id"]}
        if "queue" in step:
            record["during"] = {"queue": step["queue"], "item": commands[0]["id"]}
        return record

    def execute(self) -> None:
        plan = json.loads((self.run / "plan.json").read_bytes())
        init = self.call(
            "initialize",
            protocolVersion=1,
            clientCapabilities={"subagents": {}, "elicitation": {"form": {}}},
        )
        assert init["protocolVersion"] == 1 and init["_meta"]["steering"]["supported"]
        self.root = self.call("session/new", cwd=plan["cwd"], mcpServers=[])["sessionId"]
        # https://github.com/agentclientprotocol/codex-acp/blob/71ac83e8/docs/session-title.md
        self.call("session/set_title", sessionId=self.root, title="Local trial")
        with (self.run / "steps.jsonl").open("w") as log:
            print(json.dumps({"op": "start", "threadId": self.root}), file=log, flush=True)
            for step in plan["steps"][1:]:
                if "mode" in step:
                    self.call(
                        "session/set_config_option",
                        sessionId=self.root,
                        configId="collaboration_mode",
                        value=step["mode"],
                    )
                print(json.dumps(self.turn(step)), file=log, flush=True)
                if "mode" in step:
                    self.call(
                        "session/set_config_option",
                        sessionId=self.root,
                        configId="collaboration_mode",
                        value="default",
                    )

        if self.scenario in ("pending", "delegates"):
            self.call("session/close", sessionId=self.root)
            self.call("_session/read", sessionId=self.root, cwd=plan["cwd"])


def drive(run: Path, program: Path, flags: list[str]) -> None:
    tap = run / "app-server"
    command = shlex.join(
        [sys.executable, "-IB", str(Path(__file__).resolve()), "relay", str(run), str(program)]
    )
    tap.write_text(f'#!/bin/sh\nexec {command} "$@"\n')
    tap.chmod(0o700)
    mode = "workspace-write" if 'sandbox_mode="workspace-write"' in flags else "read-only"
    # https://github.com/agentclientprotocol/codex-acp/blob/71ac83e8/src/index.ts
    env = dict(
        os.environ, CODEX_PATH=str(tap), MODEL_PROVIDER="local-test", INITIAL_AGENT_MODE=mode
    )
    with (
        (run / "adapter.stderr").open("wb") as err,
        subprocess.Popen(
            ["node", program.with_name("adapter.mjs")],
            stdin=subprocess.PIPE,
            stdout=subprocess.PIPE,
            stderr=err,
            env=env,
        ) as child,
    ):
        try:
            Client(run, child, program.with_name("scenario").read_text()).execute()
        finally:
            assert child.stdin
            child.stdin.close()
            try:
                child.wait(timeout=8)
            except subprocess.TimeoutExpired:
                child.kill()
                raise
        assert child.returncode == 0


if __name__ == "__main__":
    if sys.argv[1] == "relay":
        sys.exit(relay(Path(sys.argv[2]), sys.argv[3], sys.argv[4:]))
    drive(Path(sys.argv[1]), Path(sys.argv[2]), sys.argv[3:])
