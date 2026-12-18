"""Drive one `codex app-server` through a plan, for scripts/codex-trial.sh.

    python3 -I codex-trial-client.py RUN_DIR CODEX [APP_SERVER_ARG...]

The trial's harness program runs this client. It starts `CODEX app-server`
with the given arguments, which hold every `-c` option of Ravel's command
line, and speaks the app-server protocol of Codex 0.172.0 on standard input
and output. The interactive Codex is a client of the same app-server: its
`/clear` starts a thread with the source `clear`
(codex-rs/tui/src/app/session_lifecycle.rs at rust-v0.172.0). So a plan can
reach every source of `SessionStart` without a terminal.

RUN_DIR/plan.json holds the plan:

    {"cwd": "/abs", "turnTimeout": 900, "exitGrace": 60,
     "experimentalApi": false, "answer": "Blue",
     "steps": [{"op": "start"}, {"op": "turn", "text": null}, ...]}

"experimentalApi" opts the connection in to the experimental fields, which a
turn in Plan mode needs. "answer" is the label that the client gives to each
question of the model.

Each step is one of these:

    hooks    hooks/list for the working directory, into hooks-list.json
    models   model/list, into models.json
    start    thread/start with the source `startup`
    clear    thread/start with the source `clear`; the new thread is current
    resume   thread/resume of "threadId"
    fork     thread/fork of "threadId"; the fork is current
    turn     turn/start on the current thread, then wait for turn/completed.
             A null "text" sends RUN_DIR/prompt, which holds Ravel's prompt.
             "mode": "plan" runs the turn in Plan mode, where Codex offers
             request_user_input. "steer" sends input during a command,
             "pending" during a stop check, and "queue" holds the next input
             in the client until this turn completes. "interrupt" cancels a
             running command. "observeChild" waits for the child's completion
             notice even when the parent has already finished.
    compact  thread/compact/start, then wait for the turn that it runs

The client writes these files into RUN_DIR:

    stream.jsonl    each message of the app-server, one per line
    sent.jsonl      each message of the client
    steps.jsonl     one record of each step: its thread, its turn, its part of
                    the stream, the reply of a turn, and any error
    hooks-list.json the result of the last `hooks` step
    codex.stderr    the standard error of the app-server
    terminated      present when the client had to end the app-server

The protocol shapes come from `codex app-server generate-json-schema` of the
pinned Codex. The client answers each approval request with a refusal. It
answers each question request, item/tool/requestUserInput, with the label of
"answer", and the stream records that request. Without "answer", and for any
other request of the server, it answers with an error, so no request waits.

The exit status is the exit status of the app-server, or 1 when it never
started.
"""

import json
import os
import queue
import signal
import subprocess
import sys
import threading
import time
from contextlib import ExitStack
from pathlib import Path

# The answers to the approval requests of the server: a refusal of each.
REFUSALS = {
    "item/commandExecution/requestApproval": {"decision": "decline"},
    "item/fileChange/requestApproval": {"decision": "decline"},
    "applyPatchApproval": {"decision": "abort"},
    "execCommandApproval": {"decision": "abort"},
}


class StepFailed(Exception):
    pass


class Client:
    def __init__(self, stack: ExitStack, run_dir, argv, answer=None):
        self.run_dir = run_dir
        self.answer = answer
        self.stream = stack.enter_context((Path(run_dir) / "stream.jsonl").open("a", encoding="utf-8"))
        self.sent = stack.enter_context((Path(run_dir) / "sent.jsonl").open("a", encoding="utf-8"))
        self.lines = 0
        self.lock = threading.Lock()
        self.inbox = queue.Queue()
        self.next_id = 1
        # The messages that no wait asked for, since the last reset. A turn
        # reads the items of its reply from them.
        self.backlog = []
        stderr = stack.enter_context((Path(run_dir) / "codex.stderr").open("ab"))
        self.process = subprocess.Popen(
            argv, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=stderr
        )
        self.reader = threading.Thread(target=self._read, daemon=True)
        self.reader.start()

    def _read(self):
        assert self.process.stdout is not None
        for raw in self.process.stdout:
            line = raw.decode("utf-8", errors="replace").rstrip("\n")
            with self.lock:
                self.stream.write(line + "\n")
                self.stream.flush()
                self.lines += 1
            try:
                message = json.loads(line)
            except ValueError:
                continue
            if isinstance(message, dict):
                self.inbox.put(message)
        self.inbox.put(None)

    def stream_lines(self):
        with self.lock:
            return self.lines

    def _write(self, message):
        line = json.dumps(message, separators=(",", ":"))
        self.sent.write(line + "\n")
        self.sent.flush()
        assert self.process.stdin is not None
        self.process.stdin.write((line + "\n").encode("utf-8"))
        self.process.stdin.flush()

    def notify(self, method, params=None):
        message = {"jsonrpc": "2.0", "method": method}
        if params is not None:
            message["params"] = params
        self._write(message)

    def request(self, method, params, timeout=120):
        request_id = self.next_id
        self.next_id += 1
        self._write({"jsonrpc": "2.0", "id": request_id, "method": method, "params": params})
        reply = self.wait(lambda m: m.get("id") == request_id and "method" not in m, timeout)
        if "error" in reply:
            raise StepFailed(f"{method}: {json.dumps(reply['error'])}")
        return reply.get("result")

    def wait(self, predicate, timeout):
        """The first message that matches, answering server requests on the way."""
        deadline = time.monotonic() + timeout
        while True:
            left = deadline - time.monotonic()
            if left <= 0:
                raise StepFailed(f"no awaited message within {timeout} seconds")
            try:
                message = self.inbox.get(timeout=left)
            except queue.Empty:
                continue
            if message is None:
                raise StepFailed("the app-server closed its output")
            if "method" in message and "id" in message:
                self._answer(message)
                continue
            if predicate(message):
                return message
            self.backlog.append(message)

    def _answer(self, message):
        method = message["method"]
        if method in REFUSALS:
            self._write({"jsonrpc": "2.0", "id": message["id"], "result": REFUSALS[method]})
        elif method == "item/tool/requestUserInput" and self.answer is not None:
            # The answer maps each question id to its labels
            # (codex-rs/app-server/tests/suite/v2/request_user_input.rs at
            # rust-v0.172.0).
            questions = (message.get("params") or {}).get("questions") or []
            answers = {q.get("id", ""): {"answers": [self.answer]} for q in questions}
            self._write({"jsonrpc": "2.0", "id": message["id"], "result": {"answers": answers}})
        else:
            self._write(
                {
                    "jsonrpc": "2.0",
                    "id": message["id"],
                    "error": {"code": -32601, "message": f"the trial client does not answer {method}"},
                }
            )

    def shut_down(self, grace):
        """Close the input, wait for the exit, then end the app-server."""
        try:
            assert self.process.stdin is not None
            self.process.stdin.close()
        except OSError:
            pass
        try:
            return self.process.wait(timeout=grace), False
        except subprocess.TimeoutExpired:
            pass
        self.process.send_signal(signal.SIGTERM)
        try:
            return self.process.wait(timeout=10), True
        except subprocess.TimeoutExpired:
            self.process.kill()
            return self.process.wait(), True


def turn_reply(messages, thread_id, turn_id):
    """The text of the last agent message of the turn."""
    reply = ""
    for message in messages:
        if message.get("method") != "item/completed":
            continue
        params = message.get("params") or {}
        item = params.get("item") or {}
        if (params.get("threadId") == thread_id and params.get("turnId") == turn_id
                and item.get("type") == "agentMessage"):
            reply = item.get("text") or ""
    return reply


def interrupt(client: Client, thread: str, turn: str) -> int:
    # https://github.com/openai/codex/blob/rust-v0.172.0/codex-rs/app-server-protocol/src/protocol/v2/turn.rs
    rid = client.next_id
    client.next_id += 1
    client._write({
        "jsonrpc": "2.0", "id": rid, "method": "turn/interrupt",
        "params": {"threadId": thread, "turnId": turn},
    })
    return rid


def child_thread(client: Client, thread: str, turn: str) -> str:
    children = [
        m["params"]["item"]["agentThreadId"]
        for m in client.backlog
        if m.get("method") == "item/completed"
        and m["params"]["threadId"] == thread and m["params"]["turnId"] == turn
        and m["params"]["item"]["type"] == "subAgentActivity"
        and m["params"]["item"]["kind"] == "started"
    ]
    if len(children) != 1:
        raise StepFailed("expected one child")
    return children[0]


def wait_turn(
    client: Client, thread_id: str, turn_id: str, step: dict, record: dict, turn_timeout: int
) -> dict:
    run_dir = client.run_dir

    def completed(message: dict) -> bool:
        method = message.get("method")
        data = message.get("params") or {}
        if data.get("threadId") != thread_id:
            return False
        if method == "turn/completed":
            return data["turn"]["id"] == turn_id
        if data.get("turnId") != turn_id or "during" in record:
            return False
        hook = data.get("run") or {}
        command = method == "item/started" and data["item"]["type"] == "commandExecution"
        stop = (
            method == "hook/started"
            and hook.get("eventName") == "stop"
            and hook.get("source") == "sessionFlags"
        )
        if (
            step.get("observeChild") == "cancel" and "cancelRequest" not in record
            and method == "hook/completed" and hook.get("eventName") == "stop"
            and hook.get("source") == "sessionFlags" and hook.get("status") == "completed"
        ):
            # Send at the first unblocked stop. Waiting for turn/completed
            # would make a final check before completion impossible by design.
            child = child_thread(client, thread_id, turn_id)
            ids = [
                m["params"]["turn"]["id"] for m in client.backlog
                if m.get("method") == "turn/started" and m["params"]["threadId"] == child
            ]
            if len(ids) != 1:
                raise StepFailed("no unique child turn to interrupt")
            record["cancelAt"] = client.stream_lines()
            record["cancelRequest"] = interrupt(client, child, ids[0])
        elif command and step.get("interrupt"):
            rid = interrupt(client, thread_id, turn_id)
            record["during"] = {"request": rid, "item": data["item"]["id"]}
        elif command and "queue" in step:
            record["during"] = {"queue": step["queue"], "item": data["item"]["id"]}
        elif (command and "steer" in step) or (stop and "pending" in step):
            if stop:
                deadline = time.monotonic() + 4
                while not (Path(run_dir) / "waiting").exists():
                    if time.monotonic() >= deadline:
                        raise StepFailed("the reply probe did not start")
                    time.sleep(0.02)
            # Keep consuming the same stream. A nested wait can swallow completion.
            # https://github.com/openai/codex/blob/rust-v0.172.0/codex-rs/app-server-protocol/src/protocol/v2/turn.rs
            rid = client.next_id
            client.next_id += 1
            record["during"] = {"request": rid, "item": (hook if stop else data["item"])["id"]}
            client._write(
                {
                    "jsonrpc": "2.0",
                    "id": rid,
                    "method": "turn/steer",
                    "params": {
                        "threadId": thread_id,
                        "expectedTurnId": turn_id,
                        "input": [
                            {
                                "type": "text",
                                "text": step.get("steer") or step["pending"],
                                "text_elements": [],
                            }
                        ],
                    },
                }
            )
        return False

    def monitor(message: dict) -> bool:
        if (
            "pending" in step
            and "during" in record
            and message.get("id") == record["during"]["request"]
            and (message.get("result") or {}).get("turnId") == turn_id
        ):
            (Path(run_dir) / "accepted").touch()
        return completed(message)

    return client.wait(monitor, turn_timeout)


def observe_child(
    client: Client, thread: str, turn: str, step: dict, record: dict, timeout: int
) -> None:
    """Keep reading after parent completion. Never manufacture another parent turn."""
    child = child_thread(client, thread, turn)
    cancel = step["observeChild"] == "cancel"
    if cancel and "cancelRequest" not in record:
        raise StepFailed("no interrupt at the early stop")

    def observed(message: dict) -> bool:
        data = message.get("params") or {}
        if cancel:
            return (
                message.get("method") == "turn/completed" and data["threadId"] == child
                and data["turn"]["status"] == "interrupted"
            )
        item = data.get("item") or {}
        return (
            message.get("method") == "item/completed"
            and data["threadId"] == thread and data["turnId"] == turn
            and item.get("type") == "subAgentActivity"
            and item.get("agentThreadId") == child and item.get("kind") == "completed"
        )

    if not any(observed(m) for m in client.backlog):
        client.wait(observed, timeout)


def main():
    with ExitStack() as stack:
        return run_plan(stack)


def run_plan(stack: ExitStack) -> int:
    if len(sys.argv) < 3:
        sys.stderr.write("usage: codex-trial-client.py RUN_DIR CODEX [APP_SERVER_ARG...]\n")
        return 2
    run_dir, codex, args = sys.argv[1], sys.argv[2], sys.argv[3:]
    with open(os.path.join(run_dir, "plan.json"), encoding="utf-8") as handle:
        plan = json.load(handle)
    cwd = plan["cwd"]
    turn_timeout = plan.get("turnTimeout", 900)
    steps_file = stack.enter_context((Path(run_dir) / "steps.jsonl").open("a", encoding="utf-8"))

    try:
        client = Client(stack, run_dir, [codex, "app-server", *args], plan.get("answer"))
    except OSError as error:
        steps_file.write(json.dumps({"op": "launch", "error": str(error)}) + "\n")
        return 1

    thread_id = None
    # The model and the effort of the current thread, which the settings of a
    # collaboration mode must name.
    thread_settings = {}
    # turn/start.collaborationMode needs the capability experimentalApi
    # (codex-rs/app-server-protocol/src/protocol/v2/turn.rs at rust-v0.172.0).
    capabilities = {"experimentalApi": True} if plan.get("experimentalApi") else {}
    try:
        client.request(
            "initialize",
            {"clientInfo": {"name": "ravel-codex-trial", "version": "1"}, "capabilities": capabilities},
        )
        client.notify("initialized")
    except StepFailed as error:
        steps_file.write(json.dumps({"op": "initialize", "error": str(error)}) + "\n")
        status, ended = client.shut_down(5)
        return status

    queued = None
    for index, step in enumerate(plan["steps"]):
        op = step["op"]
        record = {"step": index, "op": op, "streamFrom": client.stream_lines()}
        try:
            if op == "hooks":
                result = client.request("hooks/list", {"cwds": [cwd]})
                with open(os.path.join(run_dir, "hooks-list.json"), "w", encoding="utf-8") as out:
                    json.dump(result, out)
            elif op == "models":
                result = client.request("model/list", {})
                with open(os.path.join(run_dir, "models.json"), "w", encoding="utf-8") as out:
                    json.dump(result, out)
            elif op in ("start", "clear"):
                source = "startup" if op == "start" else "clear"
                result = client.request("thread/start", {"cwd": cwd, "sessionStartSource": source})
                thread_id = result["thread"]["id"]
                thread_settings = {"model": result.get("model"), "effort": result.get("reasoningEffort")}
            elif op in ("resume", "fork"):
                result = client.request(f"thread/{op}", {"threadId": step["threadId"], "cwd": cwd})
                thread_id = result["thread"]["id"]
                thread_settings = {"model": result.get("model"), "effort": result.get("reasoningEffort")}
            elif op == "turn":
                if step.get("disableWriting"):
                    (Path(os.environ["TECHNICAL_COMMUNICATION_STATE_DIR"]) / "off").touch()
                text = step.get("text")
                if queued is not None:
                    text, queued = queued, None
                if text is None:
                    with open(os.path.join(run_dir, "prompt"), encoding="utf-8") as handle:
                        text = handle.read()
                client.backlog = []
                params = {"threadId": thread_id, "input": [{"type": "text", "text": text, "text_elements": []}]}
                if step.get("mode"):
                    # A collaboration mode overrides the model and the effort, so
                    # it names those of the thread. A null developer_instructions
                    # selects the built-in instructions of the mode. They are a
                    # section of their own, beside the developer message of the
                    # configuration (codex-rs/core/src/session/world_state.rs).
                    params["collaborationMode"] = {
                        "mode": step["mode"],
                        "settings": {
                            "model": thread_settings.get("model"),
                            "reasoning_effort": thread_settings.get("effort"),
                            "developer_instructions": None,
                        },
                    }
                result = client.request("turn/start", params)
                turn_id = result["turn"]["id"]
                record["turnId"] = turn_id
                if thread_id is None:
                    raise StepFailed("turn requires an active thread")
                done = wait_turn(client, thread_id, turn_id, step, record, turn_timeout)
                queued = record.get("during", {}).get("queue")
                record["status"] = ((done.get("params") or {}).get("turn") or {}).get("status")
                record["reply"] = turn_reply(client.backlog, thread_id, turn_id)
                if step.get("observeChild"):
                    observe_child(client, thread_id, turn_id, step, record, turn_timeout)
            elif op == "compact":
                client.request("thread/compact/start", {"threadId": thread_id})
                done = client.wait(
                    lambda m, thread_id=thread_id: m.get("method") == "turn/completed"
                    and (m.get("params") or {}).get("threadId") == thread_id,
                    turn_timeout,
                )
                record["status"] = done["params"]["turn"].get("status")
                record["turnId"] = ((done.get("params") or {}).get("turn") or {}).get("id")
            else:
                raise StepFailed(f"unknown step {op}")
        except (StepFailed, KeyError, TypeError) as error:
            record["error"] = str(error)
        record["threadId"] = thread_id
        record["streamTo"] = client.stream_lines()
        steps_file.write(json.dumps(record) + "\n")
        steps_file.flush()
        if "error" in record:
            break

    status, ended = client.shut_down(plan.get("exitGrace", 60))
    client.reader.join(timeout=2)
    if ended:
        with open(os.path.join(run_dir, "terminated"), "w", encoding="utf-8") as out:
            out.write("1\n")
    return status if status >= 0 else 128 - status


if __name__ == "__main__":
    sys.exit(main())
