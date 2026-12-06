#!/usr/bin/env python3
"""Run one blind judge of the regression screen on its packets.

    judge.py REPORT JUDGE HARNESS MODEL EFFORT [TASK ...]

The runner writes one packet for each judge and task to REPORT/judges/JUDGE/.
This script starts one session for each packet, on HARNESS (claude or codex)
with MODEL at EFFORT. Without a TASK, it judges every packet of JUDGE.

Each session starts in a fresh sandbox home of the runner, with the owner's
sign-in and nothing else of the real home. Its working directory holds a copy
of the judges' README and of one packet. So the judge sees neither the other
judge, nor the key, nor the sessions, nor this repository. Its environment
holds no path of the report or of the repository.

After the session, the script reads the verdict file of the copy. It accepts
the file only when it has the same labels and criteria as the packet, and a
true or false for each of them. It then writes the verdicts to the report.
It refuses a packet whose verdicts in the report are not all null, so it never
overwrites a verdict. A rejected file leaves the verdicts null, and the
summary counts a missing verdict as unknown. The session's output goes to
REPORT/judge-runs/JUDGE/, outside the judges' folders.

Environment:
  SCREEN_JUDGE_TIMEOUT  the seconds of one session before the script ends it
                        (default: 3600)
"""

from __future__ import annotations

import importlib.util
import json
import os
import shutil
import subprocess
import sys
from pathlib import Path
from typing import Any

HERE = Path(__file__).resolve().parent

spec = importlib.util.spec_from_file_location("harness", HERE / "harness.py")
assert spec is not None and spec.loader is not None
harness = importlib.util.module_from_spec(spec)
sys.modules["harness"] = harness
spec.loader.exec_module(harness)

PROMPT = """You are one of two judges of a screen. The judges work separately.

This folder holds README.md and one packet: {task}.md and {task}.json. Read
README.md, then {task}.md. For each output and each criterion, decide from the
material of that output alone whether the answer to the criterion is yes or
no. Then replace each null in {task}.json with true for yes or false for no.

Change no other file and no other part of {task}.json. Read nothing outside
this folder. Each criterion has the answer yes or no, so give an answer for
each one, also when the material leaves you in doubt."""


def verdicts_valid(packet: dict[str, Any], filled: Any) -> str:
    """An empty string when FILLED answers PACKET in full, or else the reason."""
    if not isinstance(filled, dict) or set(filled) != set(packet):
        return "the labels differ from the packet"
    for label, criteria in packet.items():
        answers = filled[label]
        if not isinstance(answers, dict) or set(answers) != set(criteria):
            return f"the criteria of {label} differ from the packet"
        for criterion, value in answers.items():
            if not isinstance(value, bool):
                return f"{label} {criterion} is {value!r}, not true or false"
    return ""


def command(name: str, program: Path, model: str, effort: str, work: Path, record: Path, prompt: str) -> list[str]:
    if name == "claude":
        return [
            str(program),
            "-p",
            "--model",
            model,
            "--effort",
            effort,
            "--permission-mode",
            "acceptEdits",
            "--allowedTools",
            "Read,Edit,Write,Glob,Grep",
            "--output-format",
            "stream-json",
            "--verbose",
            "--",
            prompt,
        ]
    # codex exec, Codex 0.172.0: `codex exec --help` lists -m, -c, -s,
    # --skip-git-repo-check, --json, -o and -C.
    return [
        str(program),
        "exec",
        "-m",
        model,
        "-c",
        f'model_reasoning_effort="{effort}"',
        "-c",
        'approval_policy="never"',
        "-s",
        "workspace-write",
        "--skip-git-repo-check",
        "--json",
        "-o",
        str(record / "reply.md"),
        "-C",
        str(work),
        prompt,
    ]


def judge_task(report: Path, judge: str, name: str, model: str, effort: str, task: str, timeout: int) -> bool:
    folder = report / "judges" / judge
    verdict_file = folder / f"{task}.json"
    packet = json.loads(verdict_file.read_text(encoding="utf-8"))
    if any(value is not None for answers in packet.values() for value in answers.values()):
        raise harness.HarnessError(f"{verdict_file} holds verdicts already; this script never overwrites one")

    owner_home = Path(os.environ["HOME"]).resolve()
    harness.refuse_inherited(name, owner_home)
    program = harness.harness_program(name, None)
    runs = report / "judge-runs" / judge
    runs.mkdir(parents=True, exist_ok=True)
    sandbox = harness.Sandbox.create(name, owner_home)
    try:
        work = sandbox.root / "work"
        shutil.copy2(report / "judges" / "README.md", work / "README.md")
        shutil.copy2(folder / f"{task}.md", work / f"{task}.md")
        shutil.copy2(verdict_file, work / f"{task}.json")
        sandbox.record.mkdir()
        env = sandbox.environment((harness.repository_root(), report))
        argv = command(name, program, model, effort, work, sandbox.record, PROMPT.format(task=task))
        harness.note(f"{judge} judges {task} on {name} {model} at {effort}")
        with open(runs / f"{task}.out", "wb") as out, open(runs / f"{task}.stderr", "wb") as err:
            process = subprocess.Popen(argv, cwd=work, env=env, stdin=subprocess.DEVNULL, stdout=out, stderr=err)
            try:
                status = process.wait(timeout=timeout)
            except subprocess.TimeoutExpired:
                process.kill()
                status = process.wait()
                harness.note(f"{judge} {task}: ended at the timeout of {timeout} seconds")
        if (sandbox.record / "reply.md").is_file():
            shutil.copy2(sandbox.record / "reply.md", runs / f"{task}.reply.md")
        sandbox.check_link()
        try:
            filled = json.loads((work / f"{task}.json").read_text(encoding="utf-8"))
        except (OSError, json.JSONDecodeError) as error:
            filled = None
            reason = f"the verdict file does not parse: {error}"
        else:
            reason = verdicts_valid(packet, filled)
        record = {"judge": judge, "task": task, "harness": name, "model": model, "effort": effort,
                  "status": status, "accepted": not reason, "reason": reason}
        (runs / f"{task}.json").write_text(json.dumps(record, indent=2) + "\n", encoding="utf-8")
        if reason:
            harness.note(f"{judge} {task}: rejected the verdicts, so they stay null: {reason}")
            return False
        verdict_file.write_text(json.dumps(filled, indent=2) + "\n", encoding="utf-8")
        harness.note(f"{judge} {task}: accepted the verdicts")
        return True
    finally:
        sandbox.remove()


def main(argv: list[str]) -> int:
    if len(argv) < 5 or argv[2] not in harness.HARNESSES:
        print(__doc__.strip(), file=sys.stderr)
        return 2
    report = Path(argv[0]).resolve()
    judge, name, model, effort = argv[1:5]
    try:
        if judge not in harness.JUDGES:
            raise harness.HarnessError(f"no judge {judge}; the judges are {', '.join(harness.JUDGES)}")
        if harness.inside(report, harness.repository_root()):
            raise harness.HarnessError(f"the report directory {report} is inside this repository")
        folder = report / "judges" / judge
        tasks = argv[5:] or sorted(p.stem for p in folder.glob("*.json"))
        if not tasks:
            raise harness.HarnessError(f"no packets in {folder}")
        timeout = int(os.environ.get("SCREEN_JUDGE_TIMEOUT", "3600"))
        accepted = [judge_task(report, judge, name, model, effort, task, timeout) for task in tasks]
    except harness.HarnessError as error:
        print(f"judge: {error}", file=sys.stderr)
        return 1
    return 0 if all(accepted) else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
