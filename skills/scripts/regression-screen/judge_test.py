#!/usr/bin/env python3
"""Test judge.py against fake Claude Code and Codex programs.

The fakes stand in for the judges. Each fake records the files of its working
directory and checks that its environment names no hidden path. Then it fills
the verdict file, or writes a bad verdict when the prompt names the task
`bad`. The test checks the accepted verdicts, the rejected verdicts, the
refusal to overwrite and what a judge can see.
"""

from __future__ import annotations

import json
import os
import platform
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
JUDGE = HERE / "judge.py"

FAKE = """#!{python} -I
import json, os, re, sys
args = sys.argv[1:]
prompt = args[-1]
task = re.search(r"one packet: (\\S+)\\.md", prompt).group(1)
work = args[args.index("-C") + 1] if "-C" in args else os.getcwd()
hidden = {hidden!r}
leaks = [n for n, v in os.environ.items() if any(h in v for h in hidden)]
record = {{"harness": {name!r}, "files": sorted(os.listdir(work)), "leaks": leaks, "args": args[:-1]}}
open(os.path.join({log!r}, {name!r} + "-" + task + ".json"), "w").write(json.dumps(record))
path = os.path.join(work, task + ".json")
verdicts = json.load(open(path))
for answers in verdicts.values():
    for criterion in answers:
        answers[criterion] = "maybe" if task == "bad" else True
json.dump(verdicts, open(path, "w"))
"""

failures: list[str] = []


def check(condition: bool, message: str) -> None:
    if not condition:
        failures.append(message)


def main(argv: list[str]) -> int:
    with tempfile.TemporaryDirectory(prefix="judge-test.") as scratch:
        root = Path(scratch).resolve()
        report = root / "report"
        folder = report / "judges" / "judge-1"
        folder.mkdir(parents=True)
        (report / "judges" / "README.md").write_text("# The packets\n", encoding="utf-8")
        (report / "judges" / "judge-2").mkdir()
        (report / "judges" / "judge-2" / "secret.md").write_text("other judge\n", encoding="utf-8")
        (report / "key").mkdir()
        packet = {"O-aaaaaa": {"c1": None, "c2": None}, "O-bbbbbb": {"c1": None, "c2": None}}
        for task in ("good", "bad"):
            (folder / f"{task}.md").write_text(f"# The criteria of the task {task}\n", encoding="utf-8")
            (folder / f"{task}.json").write_text(json.dumps(packet), encoding="utf-8")

        home = root / "home"
        store = "Library/Keychains" if platform.system() == "Darwin" else ".claude/.credentials.json"
        for path in (home / store, home / ".codex" / "auth.json"):
            path.parent.mkdir(parents=True, exist_ok=True)
            if path.name == "Keychains":
                path.mkdir()
            else:
                path.write_text("{}", encoding="utf-8")
        bin_dir = root / "bin"
        bin_dir.mkdir()
        log = root / "log"
        log.mkdir()
        hidden = [str(report), str(HERE.parents[2])]
        for name in ("claude", "codex"):
            fake = bin_dir / name
            fake.write_text(FAKE.format(python=sys.executable, hidden=hidden, name=name, log=str(log)))
            fake.chmod(0o755)

        env = {k: v for k, v in os.environ.items() if not k.startswith(("CLAUDE", "CODEX_HOME"))}
        env["HOME"] = str(home)
        git = shutil.which("git")
        assert git
        (bin_dir / "git").symlink_to(git)
        env["PATH"] = str(bin_dir)

        def judge(*arguments: str) -> subprocess.CompletedProcess[str]:
            return subprocess.run(
                [sys.executable, "-I", str(JUDGE), str(report), *arguments],
                env=env, capture_output=True, text=True, check=False,
            )

        done = judge("judge-1", "claude", "m", "high", "good")
        check(done.returncode == 0, f"the claude judge of good failed: {done.stderr}")
        filled = json.loads((folder / "good.json").read_text(encoding="utf-8"))
        check(all(v is True for a in filled.values() for v in a.values()), f"good was not filled: {filled}")
        seen = json.loads((log / "claude-good.json").read_text(encoding="utf-8"))
        check(seen["files"] == ["README.md", "good.json", "good.md"], f"the claude judge saw {seen['files']}")
        check(seen["leaks"] == [], f"the claude judge's environment names a hidden path: {seen['leaks']}")
        check("--model" in seen["args"] and "acceptEdits" in seen["args"], f"claude arguments: {seen['args']}")
        check((report / "judge-runs" / "judge-1" / "good.json").is_file(), "no run record of good")

        done = judge("judge-1", "claude", "m", "high", "good")
        check(done.returncode == 1 and "never overwrites" in done.stderr, f"a second judging of good: {done.stderr}")

        done = judge("judge-1", "codex", "m", "high", "bad")
        check(done.returncode == 1, "a bad verdict file was accepted")
        kept = json.loads((folder / "bad.json").read_text(encoding="utf-8"))
        check(kept == packet, f"a rejected verdict file changed the report: {kept}")
        seen = json.loads((log / "codex-bad.json").read_text(encoding="utf-8"))
        check(seen["files"] == ["README.md", "bad.json", "bad.md"], f"the codex judge saw {seen['files']}")
        check(seen["leaks"] == [], f"the codex judge's environment names a hidden path: {seen['leaks']}")
        check("workspace-write" in seen["args"] and "exec" in seen["args"], f"codex arguments: {seen['args']}")

        done = judge("judge-3", "claude", "m", "high")
        check(done.returncode == 1 and "no judge" in done.stderr, f"an unknown judge: {done.stderr}")

    for failure in failures:
        print(f"judge-test: {failure}", file=sys.stderr)
    if failures:
        return 1
    print("judge-test: every check passed")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
