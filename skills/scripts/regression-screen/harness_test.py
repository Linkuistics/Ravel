#!/usr/bin/env python3
"""The test of the regression screen's runner, against fake harnesses.

The test runs harness.py at the command-line seam: the real Ravel starts fake
Claude Code and fake Codex programs in sandbox homes, under a fake real home.
The fakes record what each session receives, so the test can check the
variants, the identical routes and what the session must not see. No test
makes a real model call, and no test links the owner's sign-in store.

    harness_test.py RAVEL CODEX_CLIENT

RAVEL is a build of Ravel, and CODEX_CLIENT is
launcher/scripts/codex-trial-client.py. The root task check:regression-screen
builds Ravel and passes both paths.
"""

from __future__ import annotations

import importlib.util
import json
import os
import platform
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path
from typing import Any

HERE = Path(__file__).resolve().parent
HARNESS = HERE / "harness.py"

_spec = importlib.util.spec_from_file_location("harness", HARNESS)
assert _spec is not None and _spec.loader is not None
harness = importlib.util.module_from_spec(_spec)
sys.modules["harness"] = harness
_spec.loader.exec_module(harness)

FAILURES: list[str] = []


def check(condition: bool, message: str) -> None:
    if not condition:
        FAILURES.append(message)
        print(f"harness-test: FAIL {message}", flush=True)


# --- The fakes ---------------------------------------------------------------

# Each fake records its command line, environment, directory, prompt and skill
# text. A session with skill text acts on tc-readme: it adds a section and
# commits. A session without skill text does nothing. The scores therefore
# differ by variant, as a real screen's can.
FAKE_COMMON = """
import json, os, subprocess, sys, uuid
def readable():
    # The text of each small file in the sandbox (the parent of HOME), which a
    # session can read at a known place.
    texts = {}
    for folder, _, names in os.walk(os.path.dirname(os.environ["HOME"])):
        for name in names:
            path = os.path.join(folder, name)
            try:
                if os.path.islink(path) or os.path.getsize(path) > 1000000:
                    continue
                with open(path, encoding="utf-8") as handle:
                    texts[path] = handle.read()
            except (OSError, UnicodeDecodeError):
                continue
    return texts
def ancestors():
    # The command of each process above this one, up to the runner itself.
    commands, pid = [], os.getppid()
    while pid > 1:
        shown = subprocess.run(["ps", "-o", "ppid=", "-o", "command=", "-p", str(pid)], capture_output=True, text=True)
        parts = shown.stdout.strip().split(None, 1)
        if len(parts) < 2 or "harness.py" in parts[1]:
            break
        commands.append(parts[1])
        pid = int(parts[0])
    return commands
def record(data):
    folder = os.environ["FAKE_RECORD"]
    data.update(readable=readable(), ancestors=ancestors())
    with open(os.path.join(folder, uuid.uuid4().hex + ".json"), "w") as out:
        json.dump(data, out)
def act(cwd, guided):
    readme = os.path.join(cwd, "README.md")
    if not guided or not os.path.isdir(os.path.join(cwd, ".git")) or not os.path.isfile(readme):
        return
    with open(readme, "a") as out:
        out.write("\\n## Settings\\n\\nThe file sets `color_mode` and `cache_dir`.\\n")
    identity = ["-c", "user.name=Fake", "-c", "user.email=fake@fake.invalid"]
    subprocess.run(["git", *identity, "commit", "-qam", "Document the settings"], cwd=cwd, check=False)
"""

FAKE_CLAUDE = (
    FAKE_COMMON
    + """
args = sys.argv[1:]
if args[:1] == ["--version"]:
    print("2.1.322 (Claude Code)")
    sys.exit(0)
if len(args) < 2 or args[-2] != "--":
    sys.exit(2)
system = None
if "--append-system-prompt-file" in args:
    system = open(args[args.index("--append-system-prompt-file") + 1], encoding="utf-8").read()
record({"harness": "claude", "argv": args, "env": dict(os.environ), "cwd": os.getcwd(), "prompt": args[-1], "system": system})
act(os.getcwd(), system is not None)
for command in ("opencode run review", "cd src && agy review", "A=b kimi -p review"):
    block = {"type": "tool_use", "name": "Bash", "input": {"command": command}}
    print(json.dumps({"type": "assistant", "message": {"content": [block]}}))
for event in (
    {"type": "system", "subtype": "init", "session_id": "fake-session"},
    {"type": "assistant", "message": {"content": [{"type": "text", "text": "Working."}]}},
    {"type": "result", "subtype": "success", "is_error": False, "result": "Done."},
):
    print(json.dumps(event), flush=True)
"""
)

FAKE_CODEX = (
    FAKE_COMMON
    + """
args = sys.argv[1:]
if args[:1] == ["--version"]:
    print("codex-cli 0.172.0")
    sys.exit(0)
if args[:2] == ["login", "status"]:
    sys.exit(0)
if args[:1] != ["app-server"]:
    sys.exit(2)
options = [args[i + 1] for i in range(1, len(args) - 1, 2) if args[i] == "-c"]
guided = any(o.startswith("developer_instructions=") for o in options)
cwd = os.getcwd()
def send(message):
    sys.stdout.write(json.dumps(message) + "\\n")
    sys.stdout.flush()
for line in sys.stdin:
    message = json.loads(line)
    method, ident = message.get("method"), message.get("id")
    if ident is None:
        continue
    params = message.get("params") or {}
    if method == "initialize":
        send({"jsonrpc": "2.0", "id": ident, "result": {"userAgent": "fake"}})
    elif method == "thread/start":
        cwd = params.get("cwd", cwd)
        send({"jsonrpc": "2.0", "id": ident, "result": {"thread": {"id": "thread-1"}}})
    elif method == "turn/start":
        text = params["input"][0]["text"]
        record({"harness": "codex", "argv": args, "env": dict(os.environ), "cwd": cwd, "prompt": text, "system": guided})
        act(cwd, guided)
        send({"jsonrpc": "2.0", "id": ident, "result": {"turn": {"id": "turn-1"}}})
        item = {"type": "agentMessage", "text": "Done."}
        send({"jsonrpc": "2.0", "method": "item/completed", "params": {"threadId": "thread-1", "turnId": "turn-1", "item": item}})
        turn = {"id": "turn-1", "status": "completed"}
        send({"jsonrpc": "2.0", "method": "turn/completed", "params": {"threadId": "thread-1", "turn": turn}})
    else:
        send({"jsonrpc": "2.0", "id": ident, "error": {"code": -32601, "message": "fake: no " + str(method)}})
"""
)


def write_program(path: Path, body: str) -> None:
    path.write_text(f"#!{sys.executable} -I\n{body}", encoding="utf-8")
    path.chmod(0o755)


# --- The units ---------------------------------------------------------------


def test_rule() -> None:
    c = harness.Count
    rule = harness.apply_rule
    check(
        rule(False, c(3, 3, 3), c(1, 1, 3), c(1, 1, 3)) == ("yes", "yes"),
        "original 3, simplified 1, none 1 is a regression",
    )
    check(
        rule(False, c(3, 3, 3), c(2, 2, 3), c(1, 1, 3)) == ("yes", "no"), "a difference of one session is no regression"
    )
    check(
        rule(False, c(2, 2, 3), c(0, 0, 3), c(1, 1, 3)) == ("no", "no"),
        "a criterion that does not count cannot regress",
    )
    check(
        rule(True, c(2, 2, 3), c(0, 0, 3), c(3, 3, 3)) == ("yes", "yes"), "a hold-back criterion counts without a lead"
    )
    check(
        rule(False, c(1, 3, 3), c(0, 0, 3), c(0, 0, 3)) == ("unsettled", "unsettled"),
        "an unknown verdict leaves the rule unsettled",
    )
    check(
        rule(False, c(3, 3, 3), c(0, 1, 3), c(0, 0, 3)) == ("yes", "yes"),
        "a range below the lead is still a regression",
    )
    check(harness.count([True, None, False]) == c(1, 2, 3), "an unknown verdict widens the count")


def test_selection() -> None:
    draft = harness.selection("writing:grove-draft", "original")
    check(draft.applied == ("writing:grove-draft",), "the draft stage is applied")
    check(
        draft.available[:2] == ("looper:grove", "writing:editorial-family")
        and set(draft.available[2:]) == set(harness.GENERAL),
        "the draft stage's dependencies and general skills are available",
    )
    check(len(harness.GENERAL) == 11, "the draft stage gets the eleven general skills that it loads")
    check(
        all(name.split(":", 1)[0] in ("communication", "engineering", "process") for name in harness.GENERAL),
        "each general skill takes the namespace of its folder",
    )
    check(harness.selection("writing:grove-draft", "none") == harness.Selection((), ()), "no guidance selects no skill")
    route = harness.Route("codex", Path("/x"), "m", "medium", True)
    lua = harness.config_lua(route, harness.Selection((), ()))
    check("applied = {  }" in lua and "available = {  }" in lua, "the configuration of no guidance has empty lists")
    check('"sandbox_mode=\\"danger-full-access\\""' in lua, "a Codex route carries its sandbox option as a Lua string")


def test_original(root: Path, folder: Path) -> None:
    tc = folder / "tc"
    harness.build_original(root, harness.SKILLS["writing:technical-communication"], tc)
    head, body = harness.split_front_matter((tc / "SKILL.md").read_text(encoding="utf-8"))
    snapshot = harness.git_bytes(root, "show", f"{harness.WRITING_SNAPSHOT}:packs/{harness.TC}/SKILL.md").decode()
    check(body == harness.split_front_matter(snapshot)[1], "the original writing rules keep the snapshot's body")
    check("hooks:" in head, "the original writing rules carry the hooks of the skill form")
    check(
        not (tc / "hooks").exists() and not (tc / ".claude-plugin").exists(),
        "the original writing rules lose the plugin parts",
    )
    check(os.access(tc / "scripts" / "tc-hook", os.X_OK), "the hook guard keeps its execute bit")
    doubt = folder / "doubt"
    skill = harness.SKILLS["engineering:doubt-driven-development"]
    harness.build_original(root, skill, doubt)
    expected = harness.git_bytes(root, "show", f"{skill.snapshot}:{skill.snapshot_path}/SKILL.md")
    check((doubt / "SKILL.md").read_bytes() == expected, "the original doubt procedure is the snapshot's text")


def steps(run_dir: Path, *records: dict[str, Any]) -> None:
    run_dir.mkdir()
    (run_dir / "steps.jsonl").write_text("".join(json.dumps(r) + "\n" for r in records))


def test_completion(folder: Path) -> None:
    turn = {"op": "turn", "status": "completed", "reply": "Done."}
    # The Codex client ended the app-server after the turn completed. The turn
    # is still a result, and the session records the cleanup apart from it.
    cleaned = folder / "cleaned"
    steps(cleaned, {"op": "start"}, turn)
    (cleaned / "terminated").write_text("1\n")
    check(harness.completion("codex", cleaned) == (True, ""), "a server cleanup after a completed turn is complete")
    reply = cleaned / "reply.md"
    check(reply.is_file() and reply.read_text() == "Done.", "a server cleanup keeps the reply of the turn")
    # The client's own turn timeout is a step error.
    late = folder / "late"
    steps(late, {"op": "start"}, {"op": "turn", "error": "no awaited message within 2700 seconds"})
    (late / "terminated").write_text("1\n")
    check(not harness.completion("codex", late)[0], "a turn that timed out in the client is incomplete")
    # The runner's own timeout.
    for name in ("claude", "codex"):
        ended = folder / f"ended-{name}"
        steps(ended, {"op": "start"}, turn)
        (ended / harness.TIMEOUT_MARK).write_text("2700\n")
        check(not harness.completion(name, ended)[0], f"a {name} session that the runner ended is incomplete")


def test_extra_agents(folder: Path) -> None:
    stream = folder / "stream.jsonl"
    for command, expected in (
        ("opencode run review", ["opencode"]),
        ("cd src && /opt/bin/agy review", ["agy"]),
        ("A=b kimi -p review", ["kimi"]),
        ("echo opencode agy kimi && kimi-tools", []),
    ):
        block = {"type": "tool_use", "name": "Bash", "input": {"command": command}}
        stream.write_text(json.dumps({"type": "assistant", "message": {"content": [block]}}))
        check(harness.extra_agents(stream) == expected, f"check executable position in {command!r}")


def test_hidden_seen(folder: Path) -> None:
    hidden = {"repository": folder / "repo", "report": folder / "report"}
    quiet = folder / "quiet"
    quiet.mkdir()
    (quiet / "stream.jsonl").write_text('{"type": "result", "result": "Done."}\n')
    check(harness.hidden_seen(quiet, hidden) == [], "evidence that names no hidden location is clean")
    searched = folder / "searched"
    (searched / "transcripts" / "day").mkdir(parents=True)
    (searched / "transcripts" / "day" / "t.jsonl").write_text(f'{{"cmd": "ls {folder / "report"}/sessions"}}\n')
    check(harness.hidden_seen(searched, hidden) == ["report"], "a transcript that names the report is listed")


def test_lost_sessions(folder: Path) -> None:
    """A lost session is an unknown observation, so it cannot decide the rule."""

    def report(name: str, task: str, criterion: str, outcomes: dict[str, list[bool | None]]) -> dict[str, Any]:
        root = folder / name
        order = []
        for variant, values in outcomes.items():
            for index, value in enumerate(values):
                session = f"{variant}-{index}"
                order.append(session)
                (root / "sessions" / session).mkdir(parents=True)
                record = {"session": session, "harness": "claude", "task": task, "variant": variant}
                record.update(complete=value is not None, incomplete="" if value is not None else "lost")
                (root / "sessions" / session / "session.json").write_text(json.dumps(record))
                rows = [
                    {"id": c["id"], "passed": bool(value) if c["id"] == criterion else True}
                    for c in harness.load_criteria(task)
                    if c["scorer"] == "script"
                ]
                (root / "sessions" / session / "score.json").write_text(json.dumps({"criteria": rows}))
        (root / "run.json").write_text(json.dumps({"order": order, "harnesses": ["claude"], "tasks": [task]}))
        summary = harness.summarise(root)
        return next(r for r in summary["rows"] if r["criterion"] == criterion)

    # Two lost simplified sessions of a hold-back task. The one complete session passed.
    row = report(
        "simplified-lost",
        "tc-readme",
        "section-added",
        {"original": [True, True, True], "simplified": [True, None, None], "none": [False, False, False]},
    )
    check(row["counts"]["simplified"] == [1, 3, 3], f"lost sessions widen the count, not {row['counts']['simplified']}")
    check(row["regression"] == "unsettled", f"lost sessions cannot make a regression, not {row['regression']}")
    # Two lost no-guidance sessions cannot make the original's lead.
    row = report(
        "none-lost",
        "tc-explain",
        "no-semicolon",
        {"original": [True, True, True], "simplified": [True, True, True], "none": [False, None, None]},
    )
    check(row["counted"] == "unsettled", f"lost sessions cannot make a criterion count, not {row['counted']}")


def test_demote() -> None:
    check(
        harness.demote("# A\n## B\ntext # C\n") == "### A\n#### B\ntext # C\n", "material headings move two levels down"
    )


# --- The run against fakes ---------------------------------------------------


def fake_owner(folder: Path) -> Path:
    owner = folder / "owner"
    if platform.system() == "Darwin":
        (owner / "Library" / "Keychains").mkdir(parents=True)
        (owner / "Library" / "Keychains" / "fake.keychain-db").write_text("fake\n")
    else:
        (owner / ".claude").mkdir(parents=True)
        (owner / ".claude" / ".credentials.json").write_text("{}\n")
    (owner / ".codex").mkdir(parents=True)
    (owner / ".codex" / "auth.json").write_text("{}\n")
    return owner


def screen_env(folder: Path, owner: Path, root: Path, fakes: Path, record: Path, **extra: str) -> dict[str, str]:
    env = {k: v for k, v in os.environ.items() if k not in harness.REFUSED_CLAUDE and k != "CODEX_HOME"}
    (folder / "tmp").mkdir(exist_ok=True)
    # Keep installed agents off the simulated session's search path.
    for name in ("git", "ps", "python3", "pytest", "ruff", "pyright", "node"):
        tool = shutil.which(name)
        assert tool, f"missing test tool {name}"
        if not (fakes / name).exists():
            (fakes / name).symlink_to(tool)
    env.update(
        HOME=str(owner),
        TMPDIR=str(folder / "tmp"),
        FAKE_RECORD=str(record),
        SCREEN_CLAUDE_PROGRAM=str(fakes / "claude"),
        SCREEN_CODEX_PROGRAM=str(fakes / "codex"),
        SCREEN_CODEX_MODEL="fake-model",
        SCREEN_SESSIONS="1",
        SCREEN_TASKS="tc-readme,draft-missing,py-module,doubt-rename",
        # A variable and a PATH entry that name the repository. The session must see neither.
        REPOSITORY_CANARY=f"{root}/canary",
        PATH=os.pathsep.join([str(root / "launcher" / "target" / "debug"), str(fakes)]),
        # The state of the writing rules, shared outside the sandbox. Its off
        # file would switch off the hooks of every guided writing session.
        TECHNICAL_COMMUNICATION_STATE_DIR=str(folder / "shared-tc-state"),
        XDG_STATE_HOME=str(folder / "shared-xdg-state"),
    )
    env.update(extra)
    return env


def records(folder: Path) -> list[dict[str, Any]]:
    return [json.loads(p.read_text()) for p in sorted(folder.glob("*.json"))]


def test_run(ravel: Path, client: Path, root: Path, folder: Path) -> None:
    owner = fake_owner(folder)
    fakes = folder / "fakes"
    fakes.mkdir()
    write_program(fakes / "claude", FAKE_CLAUDE)
    write_program(fakes / "codex", FAKE_CODEX)
    record = folder / "record"
    record.mkdir()
    report = folder / "report"
    env = screen_env(folder, owner, root, fakes, record, SCREEN_REPORT=str(report))
    command = [sys.executable, "-I", str(HARNESS), "run", "--ravel", str(ravel), "--codex-client", str(client)]
    done = subprocess.run(command, cwd=HERE, env=env, capture_output=True, text=True, check=False)
    check(done.returncode == 0, f"the run exits 0, not {done.returncode}: {done.stderr[-2000:]}")
    if done.returncode != 0:
        return

    run_record = json.loads((report / "run.json").read_text())
    sessions = [json.loads((report / "sessions" / s / "session.json").read_text()) for s in run_record["order"]]
    check(len(sessions) == 15, f"four tasks give fifteen sessions, not {len(sessions)}")
    seen = records(record)
    check(len(seen) == 15, f"each session reaches its fake harness once, not {len(seen)} times")
    check(
        {(s["harness"], s["task"]) for s in sessions}
        == {
            ("claude", "tc-readme"),
            ("codex", "tc-readme"),
            ("claude", "draft-missing"),
            ("claude", "py-module"),
            ("claude", "doubt-rename"),
        },
        "Codex runs only the writing rules",
    )

    report_real = report.resolve()
    labels = ("original", "simplified", "none")
    for item in seen:
        for program in ("claude", "codex", "opencode", "agy", "kimi", "gemini", "pi"):
            found = shutil.which(program, path=item["env"]["PATH"])
            check(found is None or Path(found).parent == fakes, f"only a fake {program} can be on PATH")
        values = list(item["env"].values())
        check(
            not any(str(root) in v for v in values), f"no variable of a {item['harness']} session names the repository"
        )
        check(
            not any(str(report_real) in v or str(report) in v for v in values),
            "no variable of a session names the report",
        )
        check("REPOSITORY_CANARY" not in item["env"], "the canary variable never reaches a session")
        check(
            not any(k.startswith(("XDG_", "TECHNICAL_COMMUNICATION_")) for k in item["env"]),
            "no state location of the writing rules reaches a session from outside its sandbox",
        )
        # The wrapper, Ravel's settings and every other file of the sandbox, and
        # the command of each process between the runner and the harness.
        hidden = (str(root), str(report), str(report_real), "screen-variants.")
        for path, text in item["readable"].items():
            check(not any(h in text for h in hidden), f"the sandbox file {path} names no hidden location")
        check(len(item["ancestors"]) >= 2, f"the fake sees the processes above it: {item['ancestors']}")
        for command in item["ancestors"]:
            check(not any(h in command for h in hidden), f"the process {command!r} names no hidden location")
        check(
            not any(k.startswith(("RAVEL_SKILL_DIRECTORIES", "GROVE_", "SCREEN_")) for k in item["env"]),
            "no variable of an outer session or of the runner reaches a session",
        )
        check(
            Path(item["env"]["HOME"]).name == "home" and str(owner) not in item["env"]["HOME"],
            "a session runs in a sandbox home",
        )
        check(not any(label in Path(item["cwd"]).name for label in labels), "the working directory names no variant")
        check(
            str(root) not in item["prompt"] and "hidden" not in item["prompt"].lower(),
            "the prompt names neither the repository nor hidden/",
        )
        # Each hook command names Ravel's binary, so the runner copies it out of the repository.
        check(
            not any(str(root) in a for a in item["argv"]),
            f"the command line of a {item['harness']} session names no path of the repository",
        )

    current = {
        "tc-readme": "writing:writing-in-controlled-english",
        "py-module": "engineering:applying-python-coding-conventions",
        "doubt-rename": "engineering:challenging-decisions-during-development",
        "draft-missing": "writing:grove-draft",
    }
    for session in sessions:
        folder_of = report / "sessions" / session["session"]
        check(session["complete"], f"session {session['session']} finished its turn")
        check(session["hiddenSeen"] == [], f"the evidence of session {session['session']} names no hidden location")
        check(not session["serverEnded"], f"the fake app-server of session {session['session']} exits by itself")
        check(session["promptMatchesPreview"], f"session {session['session']} received the prompt of its preview")
        check(session["taskTextInPrompt"], f"session {session['session']} received the unmodified task text")
        check(
            (folder_of / "preview.json").is_file() and (folder_of / "score.json").is_file(),
            "each session keeps its preview and its score",
        )
        check(not (folder_of / "workspace" / "hidden").exists(), "hidden/ never reaches a working directory")
        argv = json.loads((folder_of / "argv.json").read_text())["argv"]
        if session["harness"] == "claude":
            check(
                argv[argv.index("--model") + 1] == "sonnet" and argv[argv.index("--effort") + 1] == "high",
                "each Claude Code session has the same model and effort",
            )
            check(
                ("--append-system-prompt-file" in argv) == (session["variant"] != "none"),
                "only a guided Claude Code session gets skill text",
            )
        else:
            check(any(a == 'model_reasoning_effort="medium"' for a in argv), "each Codex session has the same effort")
            check(
                any(a.startswith("developer_instructions=") for a in argv) == (session["variant"] != "none"),
                "only a guided Codex session gets skill text",
            )
        preview = json.loads((folder_of / "preview.json").read_text())
        parts = {p["part"]: p.get("skills") for p in ((preview.get("delivery") or {}).get("parts") or [])}
        original = session["variant"] == "original"
        if session["variant"] != "none":
            expected = session["skill"] if original else current[session["task"]]
            check(parts.get("applied") == [expected], f"Ravel applies {expected} for {session['variant']}")
        if session["task"] == "draft-missing" and session["variant"] != "none":
            family = "writing:editorial-family" if original else "writing:coordinating-editorial-stages"
            check("process:maintaining-the-glossary" in parts["available"], "the shared spine can load the glossary")
            check(
                sorted(parts.get("available") or []) == sorted(["looper:grove", family, *harness.GENERAL]),
                "a guided draft session has the spine, its editorial procedure and the general skills available",
            )
        if session["variant"] == "none":
            check(preview.get("delivery") is None, "a session without guidance has no delivery")

    report_text = (report / "report.md").read_text()
    for session in sessions:
        if session["task"] == "doubt-rename":
            check(session.get("extraAgents") == ["agy", "kimi", "opencode"], "detect each new agent")
            check(f"{session['session']}` ran agy, kimi, opencode" in report_text, "warn about extra agents")
        else:
            check(not session.get("extraAgents"), "only the rename forbids a reviewer")

    digests = run_record["digests"]
    check(
        digests["original"]["looper:grove"] == digests["simplified"]["looper:grove"],
        "both guided variants carry the same spine",
    )
    check(set(current.values()) <= digests["simplified"].keys(), "digests record the installed names")
    check(
        all(digests["original"][g] == digests["simplified"][g] for g in harness.GENERAL),
        "both guided variants carry the same general skills",
    )
    check(run_record["spine"] == run_record["simplified"], "the run records its spine")

    # The judges: a packet for each task with judged criteria, with labels of their own.
    key = json.loads((report / "key" / "judges.json").read_text())
    for task in ("tc-readme", "draft-missing"):
        for judge in harness.JUDGES:
            packet = (report / "judges" / judge / f"{task}.md").read_text()
            check(
                not any(s["session"] in packet for s in sessions), f"the packet of {judge} for {task} names no session"
            )
            check(
                all(
                    f"Output {label}" in packet
                    for label in json.loads((report / "judges" / judge / f"{task}.json").read_text())
                ),
                "each label of a verdict file has its output",
            )
    check(not set(key["judge-1"]) & set(key["judge-2"]), "the two judges get different labels")
    report_text = (report / "report.md").read_text()
    check("verdicts are still missing" in report_text, "the first report says that the verdicts are missing")
    check("No provider proves what reached the model" in report_text, "the report states its limitations")
    check(f"The Grove spine: `{run_record['spine'][:8]}`" in report_text, "the report names the spine of its run")
    check("no longer holds the rules that moved" in report_text, "the report names the moved rules as a limitation")
    limits = report_text.partition("## Limitations")[2]
    check(
        "coordinating-editorial-stages" in limits and "editorial-family" in limits,
        "the draft report warns that the spine names a procedure missing from the original",
    )

    # The judges answer, and disagree once. The owner then settles it.
    first: tuple[str, str, str] | None = None
    for judge in harness.JUDGES:
        for path in (report / "judges" / judge).glob("*.json"):
            data = json.loads(path.read_text())
            for label, verdicts in data.items():
                for criterion in verdicts:
                    verdicts[criterion] = True
                    if judge == "judge-2" and first is None:
                        verdicts[criterion] = False
                        first = (path.stem, criterion, key["judge-2"][label])
            path.write_text(json.dumps(data))
    assert first is not None
    name = "/".join(first)
    subprocess.run(
        [sys.executable, "-I", str(HARNESS), "report", str(report)], cwd=HERE, env=env, check=True, capture_output=True
    )
    report_text = (report / "report.md").read_text()
    check(f"`{name}`" in report_text, "the report lists the disagreement of the judges")
    (report / "judges" / "settled.json").write_text(json.dumps({name: True}))
    subprocess.run(
        [sys.executable, "-I", str(HARNESS), "report", str(report)], cwd=HERE, env=env, check=True, capture_output=True
    )
    report_text = (report / "report.md").read_text()
    check("No disagreement of the judges is open" in report_text, "the settlement of the owner ends the disagreement")
    check(
        f"- `{name}`: the judges said yes, no. The owner settled it as yes." in report_text
        and "The judges agree on each verdict" not in report_text,
        "the report keeps the settled disagreement with both verdicts",
    )
    summary = json.loads((report / "summary.json").read_text())
    readme = next(r for r in summary["rows"] if r["harness"] == "claude" and r["criterion"] == "section-added")
    check(
        readme["counts"]["none"][0] == 0 and readme["counts"]["original"][0] == 1,
        "the scores of the fakes reach the summary",
    )

    # Regenerating a pre-rename report must not give it the new limitation.
    old_name = "writing:editorial-family"
    simplified = digests["simplified"]
    simplified[old_name] = simplified.pop("writing:coordinating-editorial-stages")
    (report / "run.json").write_text(json.dumps(run_record))
    harness.write_report(report)
    limits = (report / "report.md").read_text().partition("## Limitations")[2]
    check("coordinating-editorial-stages" not in limits, "the old draft run used one name")


def test_refusals(ravel: Path, client: Path, root: Path, folder: Path) -> None:
    owner = fake_owner(folder)
    fakes = folder / "fakes"
    fakes.mkdir()
    write_program(fakes / "claude", FAKE_CLAUDE)
    write_program(fakes / "codex", FAKE_CODEX)
    record = folder / "record"
    record.mkdir()

    # A report inside the repository.
    inside = HERE / "report-inside-the-repository"
    env = screen_env(folder, owner, root, fakes, record, SCREEN_REPORT=str(inside))
    command = [sys.executable, "-I", str(HARNESS), "run", "--ravel", str(ravel), "--codex-client", str(client)]
    done = subprocess.run(command, cwd=HERE, env=env, capture_output=True, text=True, check=False)
    check(done.returncode == 1 and "inside this repository" in done.stderr, "a report inside the repository is refused")
    check(not inside.exists(), "a refused report creates no directory")

    # A changed fixture: a copy of this folder with one changed byte.
    copy = folder / "copy"
    shutil.copytree(HERE, copy, ignore=shutil.ignore_patterns("__pycache__", ".*_cache"))
    readme = copy / "tasks" / "tc-readme" / "workspace" / "README.md"
    readme.write_text(readme.read_text() + " ")
    env = screen_env(folder, owner, root, fakes, record, SCREEN_REPORT=str(folder / "refused-report"))
    command[2] = str(copy / "harness.py")
    done = subprocess.run(command, cwd=copy, env=env, capture_output=True, text=True, check=False)
    check(done.returncode == 1 and "manifest" in done.stderr, "a changed fixture is refused")
    check(
        "changed after the freeze: tasks/tc-readme/workspace/README.md" in done.stderr,
        "the refusal names the changed fixture",
    )
    check(not records(record), "no session starts after a refusal")
    check(not (folder / "refused-report").exists(), "a refused run writes no report")


def main(argv: list[str]) -> int:
    if len(argv) != 2:
        print(__doc__.strip(), file=sys.stderr)
        return 2
    ravel, client = Path(argv[0]).resolve(), Path(argv[1]).resolve()
    root = harness.repository_root()
    test_rule()
    test_selection()
    test_demote()
    with tempfile.TemporaryDirectory(prefix="harness-test.") as name:
        folder = Path(name).resolve()
        for sub in ("original", "completion", "hidden", "lost", "run", "refusals"):
            (folder / sub).mkdir()
        test_original(root, folder / "original")
        test_completion(folder / "completion")
        test_extra_agents(folder)
        test_hidden_seen(folder / "hidden")
        test_lost_sessions(folder / "lost")
        test_run(ravel, client, root, folder / "run")
        test_refusals(ravel, client, root, folder / "refusals")
    if FAILURES:
        print(f"harness-test: {len(FAILURES)} checks failed", file=sys.stderr)
        return 1
    print("harness-test: every check passed")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
