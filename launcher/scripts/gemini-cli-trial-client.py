"""Drive one `gemini --acp` through a plan, for scripts/gemini-cli-trial.sh.

    python3 -I gemini-cli-trial-client.py RUN_DIR GEMINI [GEMINI_ARG...]

The trial's harness program runs this client for a run in ACP mode. It starts
GEMINI with the given arguments, which end with `--acp`, and speaks the Agent
Client Protocol of Gemini CLI 0.71.1 on standard input and output: JSON-RPC
2.0, one message per line. The ACP mode is the one way to run Gemini CLI in
an untrusted folder without a terminal. The headless mode refuses such a
folder with exit 55 before any hook.

RUN_DIR/plan.json holds the plan:

    {"cwd": "/abs", "turnTimeout": 900, "exitGrace": 60,
     "steps": [{"op": "new"}, {"op": "prompt", "text": null}]}

Each step is one of these:

    new     session/new for "cwd"; the new session is current
    prompt  session/prompt on the current session, then wait for its result.
            A null "text" sends RUN_DIR/prompt, which holds Ravel's prompt

The client writes these files into RUN_DIR:

    stream.jsonl    each message of Gemini CLI, one per line
    sent.jsonl      each message of the client
    steps.jsonl     one record of each step: its session, its part of the
                    stream, the reply of a prompt, its stop reason, and any
                    error
    permissions.jsonl  each permission request, which the client refuses
    gemini.stderr   the standard error of Gemini CLI
    terminated      present when the client had to end Gemini CLI

The method names and shapes come from the ACP dispatcher in the bundle of the
pinned Gemini CLI (`session/new`, `session/prompt`, `session/update` and
`session/request_permission`). The client cancels each permission request,
and answers any other request of Gemini CLI with an error, so no request
waits. The trial in ACP mode needs no tool.

The exit status is the exit status of Gemini CLI, or 1 when it never started.
"""

import json
import os
import queue
import signal
import subprocess
import sys
import threading
import time


class StepFailed(Exception):
    pass


class Client:
    def __init__(self, run_dir, argv):
        self.run_dir = run_dir
        self.stream = open(os.path.join(run_dir, "stream.jsonl"), "a", encoding="utf-8")
        self.sent = open(os.path.join(run_dir, "sent.jsonl"), "a", encoding="utf-8")
        self.permissions = open(os.path.join(run_dir, "permissions.jsonl"), "a", encoding="utf-8")
        self.lines = 0
        self.lock = threading.Lock()
        self.inbox = queue.Queue()
        self.next_id = 1
        # The notifications that no wait asked for, since the last reset. A
        # prompt reads the chunks of its reply from them.
        self.backlog = []
        stderr = open(os.path.join(run_dir, "gemini.stderr"), "ab")
        self.process = subprocess.Popen(
            argv, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=stderr
        )
        threading.Thread(target=self._read, daemon=True).start()

    def _read(self):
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
        self.process.stdin.write((line + "\n").encode("utf-8"))
        self.process.stdin.flush()

    def request(self, method, params, timeout=120):
        request_id = self.next_id
        self.next_id += 1
        self._write({"jsonrpc": "2.0", "id": request_id, "method": method, "params": params})
        reply = self.wait(lambda m: m.get("id") == request_id and "method" not in m, timeout)
        if "error" in reply:
            raise StepFailed(f"{method}: {json.dumps(reply['error'])}")
        return reply.get("result")

    def wait(self, predicate, timeout):
        """The first message that matches, answering requests on the way."""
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
                raise StepFailed("Gemini CLI closed its output")
            if "method" in message and "id" in message:
                self._answer(message)
                continue
            if predicate(message):
                return message
            self.backlog.append(message)

    def _answer(self, message):
        method = message["method"]
        if method == "session/request_permission":
            self.permissions.write(json.dumps(message.get("params")) + "\n")
            self.permissions.flush()
            self._write(
                {"jsonrpc": "2.0", "id": message["id"], "result": {"outcome": {"outcome": "cancelled"}}}
            )
        else:
            self._write(
                {
                    "jsonrpc": "2.0",
                    "id": message["id"],
                    "error": {"code": -32601, "message": f"the trial client does not answer {method}"},
                }
            )

    def shut_down(self, grace):
        """Close the input, wait for the exit, then end Gemini CLI."""
        try:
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


def prompt_reply(messages, session_id):
    """The text of the agent message chunks of the session, in order."""
    reply = ""
    for message in messages:
        if message.get("method") != "session/update":
            continue
        params = message.get("params") or {}
        update = params.get("update") or {}
        if params.get("sessionId") != session_id or update.get("sessionUpdate") != "agent_message_chunk":
            continue
        content = update.get("content") or {}
        if content.get("type") == "text":
            reply += content.get("text") or ""
    return reply


def main():
    if len(sys.argv) < 3:
        sys.stderr.write("usage: gemini-cli-trial-client.py RUN_DIR GEMINI [GEMINI_ARG...]\n")
        return 2
    run_dir, gemini, args = sys.argv[1], sys.argv[2], sys.argv[3:]
    with open(os.path.join(run_dir, "plan.json"), encoding="utf-8") as handle:
        plan = json.load(handle)
    cwd = plan["cwd"]
    turn_timeout = plan.get("turnTimeout", 900)
    steps_file = open(os.path.join(run_dir, "steps.jsonl"), "a", encoding="utf-8")

    try:
        client = Client(run_dir, [gemini, *args])
    except OSError as error:
        steps_file.write(json.dumps({"op": "launch", "error": str(error)}) + "\n")
        return 1

    session_id = None
    try:
        # No client capabilities: the schema's default offers no file system
        # and no terminal of the client.
        client.request(
            "initialize",
            {"protocolVersion": 1, "clientInfo": {"name": "ravel-gemini-cli-trial", "version": "1"}},
        )
    except StepFailed as error:
        steps_file.write(json.dumps({"op": "initialize", "error": str(error)}) + "\n")
        status, ended = client.shut_down(5)
        return status if status >= 0 else 128 - status

    for index, step in enumerate(plan["steps"]):
        op = step["op"]
        record = {"step": index, "op": op, "streamFrom": client.stream_lines()}
        try:
            if op == "new":
                result = client.request("session/new", {"cwd": cwd, "mcpServers": []})
                session_id = result["sessionId"]
            elif op == "prompt":
                text = step.get("text")
                if text is None:
                    with open(os.path.join(run_dir, "prompt"), encoding="utf-8") as handle:
                        text = handle.read()
                client.backlog = []
                result = client.request(
                    "session/prompt",
                    {"sessionId": session_id, "prompt": [{"type": "text", "text": text}]},
                    turn_timeout,
                )
                record["stopReason"] = (result or {}).get("stopReason")
                record["reply"] = prompt_reply(client.backlog, session_id)
            else:
                raise StepFailed(f"unknown step {op}")
        except (StepFailed, KeyError, TypeError) as error:
            record["error"] = str(error)
        record["sessionId"] = session_id
        record["streamTo"] = client.stream_lines()
        steps_file.write(json.dumps(record) + "\n")
        steps_file.flush()
        if "error" in record:
            break

    status, ended = client.shut_down(plan.get("exitGrace", 60))
    if ended:
        with open(os.path.join(run_dir, "terminated"), "w", encoding="utf-8") as out:
            out.write("1\n")
    return status if status >= 0 else 128 - status


if __name__ == "__main__":
    sys.exit(main())
