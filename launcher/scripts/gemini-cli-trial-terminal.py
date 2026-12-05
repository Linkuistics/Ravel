"""Drive one interactive Gemini CLI on a pseudo-terminal, for scripts/gemini-cli-trial.sh.

    python3 -I gemini-cli-trial-terminal.py RUN_DIR GEMINI [GEMINI_ARG...]

The trial's harness program runs this driver for a run in the interactive
mode. Gemini CLI 0.71.1 offers `ask_user` only in that mode, and the mode needs
a terminal. The driver starts GEMINI with the given arguments, which end with
Ravel's `--prompt-interactive=PROMPT`, on a new pseudo-terminal. It records
each byte of the output, answers each question dialog, and ends the session
after the turn.

A question dialog shows the footer `Enter to select` under a choice question
(packages/cli/src/ui/components/AskUserDialog.tsx in the pinned bundle). Enter
selects the highlighted option (packages/cli/src/ui/hooks/useSelectionList.ts),
and one question submits on that choice. Gemini CLI runs the BeforeTool hook
before the confirmation (packages/core/src/scheduler/scheduler.ts,
`_processToolCall`), so a denied `ask_user` never shows the footer. Each footer
that the driver sees therefore stands for a dialog that the human would see.

The driver ends the session when RUN_DIR/<endFile> holds a record that matches
an entry of "endWhen", and the terminal is quiet. It sends two Ctrl-C presses,
because a second press within the warning window runs `/quit`
(packages/cli/src/ui/AppContainer.tsx). The first press also cancels a running
request, so the driver never presses Ctrl-C before the end of the turn.

RUN_DIR/plan.json holds the plan:

    {"turnTimeout": 900, "exitGrace": 60, "columns": 120, "rows": 40,
     "dialogMarker": "Enter to select", "answerKeys": "\\r",
     "endFile": "probe.jsonl",
     "endWhen": [{"event": "reply", "object.afterBlock": true}],
     "settle": 3, "settleLimit": 30, "idleLimit": 120}

Each key of an "endWhen" entry is a dotted path into a record, and the record
matches when each path holds its value. "settle" is the quiet time in seconds
that the driver waits for after the end, and "settleLimit" bounds that wait.
When no record matches, a terminal that stays quiet for "idleLimit" seconds
also ends the turn. While Gemini CLI works, its spinner writes to the terminal,
so only the idle prompt stays quiet that long. The driver ignores the other
keys of the plan.

The driver writes these files into RUN_DIR:

    terminal.log   each byte that Gemini CLI wrote to the terminal
    terminal.txt   the same output without escape sequences
    dialogs.jsonl  one record of each dialog that the driver answered, with
                   the screen text before its answer
    driver.jsonl   one record of each action of the driver: "end" when a record
                   matched, "idle" or "timeout" when none did
    terminated     present when the driver had to end Gemini CLI

The exit status is the exit status of Gemini CLI, or 1 when it never started.
"""

import fcntl
import json
import os
import re
import select
import struct
import subprocess
import sys
import termios
import time
from typing import Any

# A control sequence, an operating system command, a device control string, or
# another escape of two bytes.
ESCAPES = re.compile(
    rb"\x1b\[[0-?]*[ -/]*[@-~]|\x1b\][^\x07\x1b]*(?:\x07|\x1b\\)|\x1bP[^\x1b]*\x1b\\|\x1b[@-Z\\-_]|\x1b."
)
CTRL_C = b"\x03"
# Gemini CLI repeats a frame before it handles a key, so the driver ignores the
# output for this long after an answer.
REARM_SECONDS = 2.0
# The time between the appearance of a dialog and its answer, so that the
# dialog can handle keys.
ANSWER_DELAY_SECONDS = 1.0
# The time between the two Ctrl-C presses, inside the warning window of 1 s.
PRESS_GAP_SECONDS = 0.4


def plain(data: bytes) -> str:
    """The text of terminal output without escape sequences."""
    return ESCAPES.sub(b"", data).decode("utf-8", errors="replace")


def holds(record: Any, path: str, value: Any) -> bool:
    for key in path.split("."):
        if not isinstance(record, dict) or key not in record:
            return False
        record = record[key]
    return record == value


def end_reached(path: str, conditions: list[dict[str, Any]]) -> bool:
    """Whether a record of the JSON-lines file at path matches a condition."""
    try:
        with open(path, encoding="utf-8") as handle:
            lines = handle.readlines()
    except OSError:
        return False
    for line in lines:
        try:
            record = json.loads(line)
        except ValueError:
            continue
        for condition in conditions:
            if all(holds(record, key, value) for key, value in condition.items()):
                return True
    return False


class Driver:
    def __init__(self, run_dir: str, plan: dict[str, Any]) -> None:
        self.run_dir = run_dir
        self.plan = plan
        self.actions = open(os.path.join(run_dir, "driver.jsonl"), "a", encoding="utf-8")
        self.dialogs = open(os.path.join(run_dir, "dialogs.jsonl"), "a", encoding="utf-8")
        self.log = open(os.path.join(run_dir, "terminal.log"), "ab")
        self.started = time.monotonic()

    def note(self, action: str, **fields: Any) -> None:
        record = {"action": action, "at": round(time.monotonic() - self.started, 3), **fields}
        self.actions.write(json.dumps(record) + "\n")
        self.actions.flush()

    def run(self, argv: list[str]) -> int:
        plan = self.plan
        master, slave = os.openpty()
        size = struct.pack("HHHH", plan.get("rows", 40), plan.get("columns", 120), 0, 0)
        fcntl.ioctl(slave, termios.TIOCSWINSZ, size)
        env = dict(os.environ)
        env.setdefault("TERM", "xterm-256color")
        try:
            # The terminal is no controlling terminal of the session, so a
            # Ctrl-C byte reaches Gemini CLI as a key and never as a signal.
            process = subprocess.Popen(argv, stdin=slave, stdout=slave, stderr=slave, env=env)
        except OSError as error:
            self.note("launch", error=str(error))
            os.close(slave)
            os.close(master)
            return 1
        os.close(slave)
        self.note("launch", pid=process.pid)
        status, ended = self.loop(process, master)
        os.close(master)
        if ended:
            with open(os.path.join(self.run_dir, "terminated"), "w", encoding="utf-8") as out:
                out.write("1\n")
        self.log.close()
        with open(os.path.join(self.run_dir, "terminal.log"), "rb") as handle:
            text = plain(handle.read())
        with open(os.path.join(self.run_dir, "terminal.txt"), "w", encoding="utf-8") as out:
            out.write(text)
        self.note("exit", status=status, ended=ended)
        return status if status >= 0 else 128 - status

    def loop(self, process: subprocess.Popen[bytes], master: int) -> tuple[int, bool]:
        plan = self.plan
        marker = re.sub(r"\s+", "", plan.get("dialogMarker", "Enter to select"))
        answer = plan.get("answerKeys", "\r").encode("utf-8")
        end_file = os.path.join(self.run_dir, plan.get("endFile", "probe.jsonl"))
        end_when = plan.get("endWhen", [])
        settle = plan.get("settle", 3)
        settle_limit = plan.get("settleLimit", 30)
        turn_timeout = plan.get("turnTimeout", 900)
        idle_limit = plan.get("idleLimit", 120)
        grace = plan.get("exitGrace", 60)

        window = ""
        last_output = time.monotonic()
        rearm_until = 0.0
        marker_at: float | None = None
        end_at: float | None = None
        presses: list[float] = []
        open_terminal = True
        while True:
            now = time.monotonic()
            if open_terminal:
                ready, _, _ = select.select([master], [], [], 0.2)
                if ready:
                    try:
                        data = os.read(master, 65536)
                    except OSError:
                        data = b""
                    if data:
                        self.log.write(data)
                        self.log.flush()
                        last_output = time.monotonic()
                        if last_output >= rearm_until:
                            window = (window + plain(data))[-20000:]
                    else:
                        # Every holder of the terminal closed it.
                        open_terminal = False
            else:
                time.sleep(0.2)
            now = time.monotonic()
            if process.poll() is not None and not open_terminal:
                return process.returncode, False
            if presses:
                if len(presses) == 1 and now - presses[0] >= PRESS_GAP_SECONDS:
                    self.send(master, CTRL_C)
                    presses.append(now)
                    self.note("quit", press=2)
                if process.poll() is not None:
                    return process.returncode, False
                if now - presses[0] >= grace:
                    self.note("terminate", after=grace)
                    return self.terminate(process), True
                continue
            # A dialog: answer it after a short delay.
            if marker in re.sub(r"\s+", "", window):
                if marker_at is None:
                    marker_at = now
                elif now - marker_at >= ANSWER_DELAY_SECONDS:
                    self.dialogs.write(
                        json.dumps({"at": round(now - self.started, 3), "screen": window[-2000:]}) + "\n"
                    )
                    self.dialogs.flush()
                    self.send(master, answer)
                    self.note("answer", keys=answer.decode("utf-8"))
                    window = ""
                    marker_at = None
                    rearm_until = now + REARM_SECONDS
            # The end of the turn: quit once the terminal is quiet.
            if end_at is None and end_reached(end_file, end_when):
                end_at = now
                self.note("end")
            if end_at is None and now - last_output >= idle_limit:
                end_at = now
                self.note("idle", after=idle_limit)
            timed_out = now - self.started >= turn_timeout
            if timed_out and end_at is None:
                self.note("timeout", after=turn_timeout)
            quiet = end_at is not None and (now - last_output >= settle or now - end_at >= settle_limit)
            if quiet or timed_out:
                if process.poll() is not None:
                    return process.returncode, False
                self.send(master, CTRL_C)
                presses.append(now)
                self.note("quit", press=1)

    def send(self, master: int, data: bytes) -> None:
        try:
            os.write(master, data)
        except OSError as error:
            self.note("send", error=str(error))

    def terminate(self, process: subprocess.Popen[bytes]) -> int:
        process.terminate()
        try:
            return process.wait(timeout=10)
        except subprocess.TimeoutExpired:
            process.kill()
            return process.wait()


def main() -> int:
    if len(sys.argv) < 3:
        sys.stderr.write("usage: gemini-cli-trial-terminal.py RUN_DIR GEMINI [GEMINI_ARG...]\n")
        return 2
    run_dir, argv = sys.argv[1], sys.argv[2:]
    with open(os.path.join(run_dir, "plan.json"), encoding="utf-8") as handle:
        plan = json.load(handle)
    return Driver(run_dir, plan).run(argv)


if __name__ == "__main__":
    sys.exit(main())
