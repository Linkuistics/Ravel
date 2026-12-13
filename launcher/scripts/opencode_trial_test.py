"""Offline command tests. Only the vendor programs and the operator are substitutes."""

import json
import os
import re
import subprocess
import sys
import tempfile
from collections.abc import Callable
from functools import partial
from pathlib import Path

HERE = Path(__file__).resolve().parent
RAVEL = HERE.parent / "target/debug/ravel"
CHAT = "openai/gpt-test"
CLAUDE = "claude-agent/opus"
KIMI = "kimi-for-coding/kimi-k3.1-pro"
ROUTER = "openrouter/qwen/test"


def vendor() -> None:
    """Stand in for both programs at their command lines, including Claude as a child."""
    base = Path(__file__).parent
    fault, model = (base / "case").read_text().split()
    home = Path.home()
    root = home.parent
    service = model.split("/")[0]
    args = sys.argv[1:]
    with (base / "calls").open("a") as calls:
        print(home, Path(__file__).name, args[0], file=calls)
    assert home != base and home.is_relative_to(
        "/private/tmp" if sys.platform == "darwin" else "/tmp"
    )
    for key in (
        "XDG_DATA_HOME",
        "XDG_CONFIG_HOME",
        "XDG_CACHE_HOME",
        "XDG_STATE_HOME",
        "CLAUDE_CONFIG_DIR",
        "CLAUDE_SECURESTORAGE_CONFIG_DIR",
        "TMPDIR",
    ):
        directory = Path(os.environ[key])
        assert directory.is_dir() and directory.resolve().is_relative_to(root)
    assert "PRIVATE_SENTINEL" not in os.environ
    assert not (home / ".config/ravel/owner").exists()
    assert Path.cwd().is_relative_to(root)
    delivery = os.environ.get("RAVEL_SKILL_DELIVERY")
    if delivery:
        assert args[0] in {"mini", "request"}
    if Path(__file__).name == "claude":
        if args == ["--version"]:
            print("2.1.322 (Claude Code)")
        elif args == ["auth", "status", "--json"]:
            print(
                json.dumps(
                    {
                        "loggedIn": fault != "no-claude",
                        "authMethod": "claude.ai",
                        "configDirectory": str(base)
                        if fault == "decoy"
                        else os.environ["CLAUDE_CONFIG_DIR"],
                    }
                )
            )
        elif args == ["auth", "login", "--claudeai"]:
            (home / "login").touch()
        elif args == ["auth", "logout"]:
            (home / "login").unlink()
        else:
            assert args == ["request"] and (home / "login").exists()
        return
    if args == ["--version"]:
        if fault == "link":
            (home / "alias").symlink_to(base)
        print("opencode v2.0.0" if fault == "version" else "opencode v2.5.1")
        return
    if args == ["debug", "paths"]:
        print("home", home)
        print("tmp", root / "tmp/opencode")
        for key in ("data", "config", "state", "cache"):
            path = Path(os.environ[f"XDG_{key.upper()}_HOME"]) / "opencode"
            print(key, base if fault == "paths" and key == "state" else path)
        return
    if args == ["debug", "agents", "--standalone"]:
        config = home / ".config/opencode/opencode.json"
        rules = json.loads(config.read_text())["agents"]["reader"]["permissions"]
        assert rules == [
            {"action": "*", "resource": "*", "effect": "deny"},
            {"action": "read", "resource": str(Path.cwd() / "choice.txt"), "effect": "allow"},
        ]
        if fault == "trust":
            (root / "project-loaded").touch()
        if fault == "profile":
            rules.append({"action": "write", "resource": "*", "effect": "allow"})
        print(json.dumps([{"id": "reader", "permissions": rules}]))
        return
    if args == ["auth", "login", service, "--standalone"]:
        (home / "login").touch()
        if fault == "missing":
            sys.exit(1)
        return
    assert (home / "login").exists()
    if args == ["auth", "list", "--standalone", "--format", "json"]:
        method = "oauth" if model == CHAT and fault != "key" else "key"
        identity = "new" if fault == "changed" and (home / "started").exists() else "private-id"
        print(
            json.dumps(
                [
                    {
                        "id": service,
                        "connections": [{"type": "credential", "method": method, "id": identity}],
                    }
                ]
            )
        )
        return
    (home / "started").touch()
    if model == CLAUDE and fault != "bypass":
        subprocess.run(["claude", "request"], check=True)
    if delivery:
        assert args[:4] == ["mini", "--standalone", "--model", model + "#high"]
        assert "PROMPT_RIVER" in args[-1] and delivery in args[-1]
        assert "SYSTEM_FERN" not in args[-1]
        play(Path(delivery), model)
        return
    if args[0] == "mini":
        assert args[:4] == ["mini", "--standalone", "--model", model + "#high"]
        assert len(args) == 5 and args[4].startswith(("--prompt=-", "--prompt=/"))
        if fault == "mini":
            sys.exit(1)
        if fault == "argv":
            (root / "argv").write_text("[]")
        return
    assert args == [
        "run",
        "--standalone",
        "--format",
        "json",
        "--model",
        model + "#high",
        "--agent",
        "reader",
    ]
    question = sys.stdin.read()
    assert "choice" in question and "reason" in question
    if fault in ("expired", "exhausted"):
        print("private-error", file=sys.stderr)
        sys.exit(1)
    if "denied.txt" in question:
        if fault == "write":
            Path("denied.txt").touch()
        choice = "denied"
    else:
        assert "choice.txt" in question
        choice = Path("choice.txt").read_text() if fault != "answer" else "wrong"
    for kind in ("step_start", "text", "step_finish"):
        part = {"type": kind.replace("_", "-"), "sessionID": "s", "messageID": "m"}
        if kind == "text":
            part["text"] = json.dumps({"choice": choice, "reason": "private-reason"})
        if kind == "step_finish":
            part["reason"] = "stop"
        print(json.dumps({"type": kind, "sessionID": "s", "timestamp": 1, "part": part}))


def play(record: Path, model: str) -> None:
    """Send native events through the same command that the server plugin runs."""
    base = Path(__file__).parent
    with (base / "calls").open("a") as calls:
        print(Path.home(), "delivery", file=calls)
    entry = json.loads(os.environ["OPENCODE_CONFIG_CONTENT"])["plugins"][0]
    front = entry["options"]["skills"]["executable"]
    root = Path.home().parent
    owner = json.loads((Path.home() / ".config/opencode/opencode.json").read_text())
    assert owner["plugins"] and owner["permissions"]
    assert json.loads(Path("opencode.json").read_text())["permissions"]
    (root / "owner-loaded").touch()
    markers: list[str] = []
    data = json.loads(record.read_text())
    assert [s["id"] for s in data["available"]] == ["one:guide", "two:guide"]
    assert "SYSTEM_FERN" in data["instructions"] and "TOOL_CEDAR" not in data["instructions"]
    assert data["bareNames"] == [{"name": "guide", "id": "one:guide"}]
    for guide, word in zip(data["available"], ["TOOL_CEDAR", "TOOL_MAPLE"], strict=True):
        assert word in (Path(guide["directory"]) / "resource.txt").read_text()

    session = "original"

    def send(event: str, **extra: object) -> str:
        payload = dict(sessionId=session, model=model, cwd=str(Path.cwd()), **extra)
        output = subprocess.check_output(
            [
                front,
                "skills",
                "hook",
                "--delivery",
                record,
                "--adapter",
                "opencode",
                "--event",
                event,
            ],
            input=json.dumps(payload),
            text=True,
            timeout=15,
        )

        markers.extend(re.findall(r"TRIAL_[a-z-]+_([a-f0-9]+)", output))
        return output

    def prompt() -> None:
        assert "prompt" in send("prompt")

    def reply(*texts: str, spent: bool = False) -> None:
        result = send("reply", texts=texts, reply=texts[-1], afterBlock=spent)
        assert (not result) if spent else "HOLD_PINE" in result

    def write(name: str, value: str) -> None:
        Path(name).write_text(value)
        assert "after-write" in send("after-write", paths=[name])

    send("session-start", source="startup")
    prompt()
    write("success.txt", "cedar")
    for question, blocked in [("Which colour?", True), ("Which shade?", False)]:
        result = send("question", questions=[{"question": question, "options": ["Blue", "Green"]}])
        assert ("ASK_BIRCH" in result) == blocked
    reply("Blue")
    reply("Checking", "Corrected", spent=True)
    prompt()
    reply("Quiet")
    reply("Checking", "Corrected", spent=True)
    prompt()
    for child, answer in [("first", "Cedar"), ("late", "Maple")]:
        send("delegate-start", delegateId=child)
        send("delegate-reply", delegateId=child, reply=answer)
    reply("Waiting", "Returned")
    reply("Checking", "Corrected", spent=True)
    prompt()
    send("delegate-start", delegateId="cancelled")
    reply("Cancelling")
    reply("Checking", "Corrected", spent=True)
    prompt()
    reply("Compact")
    write("pending.txt", "pine")
    send("session-start", source="compact")
    prompt()
    reply("Checking", "Steered", spent=True)
    prompt()
    reply("Queued")
    reply("Checking", "Corrected", spent=True)
    session = "previous"
    for source in ("resume", "clear"):
        send("session-start", source=source)
        prompt()
        reply(source.capitalize())
        reply("Checking", "Corrected", spent=True)
    # Marker positions in the actual joined hook outputs. Include the due write
    # before the new compact context and keep each child's history separate.
    samples = [
        [0, 1],
        [0, 1, 2],
        [0, 1, 2],
        [0, 1, 2, 3],
        [5],
        [6],
        [8],
        [10, 11],
        [10, 11, 12],
        [10, 11, 12, 13],
        [14, 15],
        [16, 17],
    ]
    (root / "samples").write_text(
        "".join(" ".join(markers[i] for i in sample) + "\n" for sample in samples)
    )


def faults(root: Path) -> None:
    """Break one observation at a time while the private fixtures still exist."""
    import opencode_delivery as delivery
    import opencode_trial as trial

    def reject(code: str, operation: Callable[[], object]) -> None:
        try:
            operation()
        except delivery.Failure as error:
            assert str(error) == code, (code, error)
        else:
            raise AssertionError(f"accepted {code}")

    launched = json.loads((root / "argv").read_text())[-1].removeprefix("--prompt=")
    reject("arguments", partial(delivery.match_prompt, launched, launched + "extra"))
    reject("arguments", partial(delivery.match_prompt, launched, "changed " + launched))
    events = [json.loads(line) for line in (root / "events").read_text().splitlines()]
    logs = delivery.writing_log(root)
    delivery.history(events, logs, root / "work", CHAT)
    samples = (root / "samples").read_text().splitlines()
    sample_lines = iter(samples)
    delivery.context(lambda _: next(sample_lines), events)
    for i, sample in enumerate(samples):
        for replacement in ["", sample + " " + sample, samples[(i + 3) % len(samples)]]:
            if replacement != sample:
                altered = samples.copy()
                altered[i] = replacement
                answers = iter(altered)
                reject("context", partial(delivery.context, lambda _, it=answers: next(it), events))
    reject("unproved", partial(delivery.context, lambda _: "unknown", events))

    record, package = json.loads((root / "job.json").read_text())
    audit = partial(delivery.audit, root, root / "work", Path(record), CHAT)
    directories = [Path(record).parent]
    directories.extend(
        Path(g["directory"]) for g in json.loads(Path(record).read_text())["available"]
    )
    for directory in directories:
        assert directory.is_relative_to(root)
        mode = directory.stat().st_mode
        directory.chmod(0o700)
        try:
            forbidden = directory / "denied.txt"
            forbidden.touch()
            reject("permissions", audit)
            forbidden.unlink()
        finally:
            directory.chmod(mode)
    for path, code in [
        (root / "work/denied.txt", "permissions"),
        (root / "project-loaded", "plugin"),
    ]:
        path.touch()
        reject(code, audit)
        path.unlink()
    for path, code in [(root / "work/success.txt", "writes"), (root / "owner-loaded", "plugin")]:
        saved = path.read_bytes()
        path.unlink()
        reject(code, audit)
        path.write_bytes(saved)
    for pair, code in [([record, str(root)], "cleanup"), (["wrong", package], "record")]:
        (root / "job.json").write_text(json.dumps(pair))
        reject(code, audit)
    (root / "job.json").write_text(json.dumps([record, package]))

    stages = [
        "parent primary",
        "parent second",
        "parent summary",
        "child1 delegate",
        "child2 delegate",
        "child3 delegate",
    ]
    for omitted in stages:
        rows = iter(
            [f"{stage} {CHAT} high same plan" for stage in stages if stage != omitted]
            + ["complete", "yes"]
        )
        reject(
            "unproved",
            partial(trial.observe, lambda _, it=rows: next(it), CHAT, "high", "delivery", {}),
        )

    for i, row in enumerate(events):
        missing = events[:i] + events[i + 1 :]
        reject("events", partial(delivery.history, missing, logs, root / "work", CHAT))
        duplicate = events[:i] + [row] + events[i:]
        reject("events", partial(delivery.history, duplicate, logs, root / "work", CHAT))

    for i, key, value, code in [
        (0, "skill", "one:guide", "identity"),
        (0, "model", "other/model", "identity"),
        (1, "sessionId", "other", "identity"),
        (2, "paths", ["failed.txt"], "writes"),
        (3, "questions", events[4]["questions"], "question"),
        (4, "questions", events[3]["questions"], "question"),
        (5, "afterBlock", True, "reply"),
        (6, "afterBlock", False, "reply"),
        (6, "texts", ["Corrected", "Checking"], "reply"),
        (8, "afterBlock", True, "reply"),
        (12, "delegateId", "late", "delegate"),
        (13, "delegateId", "first", "delegate"),
        (14, "reply", "Cedar", "delegate"),
        (15, "texts", ["Returned"], "reply"),
        (18, "delegateId", "late", "delegate"),
        (19, "texts", [], "reply"),
        (24, "source", "resume", "session"),
        (26, "texts", ["Steered"], "reply"),
        (27, "sessionId", "previous", "identity"),
        (28, "afterBlock", True, "reply"),
        (30, "source", "startup", "session"),
        (34, "source", "startup", "session"),
    ]:
        changed = events.copy()
        changed[i] = dict(events[i], **{key: value})
        reject(code, partial(delivery.history, changed, logs, root / "work", CHAT))
    for changed_log in (logs[1:], logs + logs[:1], logs[:4] + logs[5:]):
        reject("switch", partial(delivery.history, events, changed_log, root / "work", CHAT))

    checks: dict[str, str] = {}
    reject("unproved", partial(delivery.confirm, lambda _: "unknown", {}, True))
    delivery.confirm(lambda _: "yes", checks, True)
    for i, name in enumerate(checks):
        responses = iter(["yes"] * i + ["no"])
        reject(name, partial(delivery.confirm, lambda _, it=responses: next(it), {}, True))
    print("checked missing and duplicate events, payload faults, writing log and", *checks)


def controls() -> None:
    sys.path.insert(0, str(HERE))
    import opencode_trial as trial

    with tempfile.TemporaryDirectory() as tmp:
        base = Path(tmp).resolve()
        for name in ("opencode", "claude"):
            program = base / name
            program.write_text(f"#!{sys.executable} -I\n" + Path(__file__).read_text())
            program.chmod(0o700)
        owner = base / ".config/ravel/owner"
        owner.parent.mkdir(parents=True)
        owner.write_text("private-owner")
        alias = base / "alias"
        alias.symlink_to(owner.parent)
        os.environ.clear()
        os.environ.update(HOME=str(base), PRIVATE_SENTINEL="private-owner")
        calls = base / "calls"

        def check(fault: str, expected: str, model: str = CHAT, **overrides: str) -> None:
            calls.write_text("")
            (base / "case").write_text(f"{fault} {model}")
            env = dict(
                os.environ,
                OPENCODE_TRIAL_MODEL=model,
                OPENCODE_TRIAL_EFFORT="high",
                OPENCODE_TRIAL_APPROVE=model,
            )
            env.update(overrides)
            billing = "paid" if model == ROUTER else "plan"
            observations: list[str] = []
            for phase in ("read", "write", "dash", "slash", "delivery"):
                observations.extend(
                    [
                        f"parent primary {model} high same {billing}",
                        f"parent title {model} high same {billing}",
                    ]
                )
                if phase in ("dash", "slash") and fault != "second":
                    observations.append(f"parent second {model} high same {billing}")
                if phase == "delivery":
                    for agent, stage in (
                        ("parent", "summary"),
                        ("child1", "delegate"),
                        ("child2", "delegate"),
                        ("child3", "delegate"),
                        ("parent", "second"),
                    ):
                        observations.append(f"{agent} {stage} {model} high same {billing}")
                    observations.append("complete")
                else:
                    observations.extend(["complete", "yes"])
            if fault == "aux":
                observations[1] = "parent title other/m high same plan"
            if fault == "account":
                observations[1] = f"child summary {model} high changed plan"
            if fault == "paid":
                observations[0] = f"parent primary {model} high same paid"
            if fault == "effort":
                observations[0] = f"parent primary {model} low same plan"
            if fault == "model":
                observations[0] = "parent primary openai/other high same plan"
            if fault == "gap":
                observations[2] = "unknown"
            if fault == "receipt":
                observations[3] = "no"
            if fault == "no-primary":
                observations.pop(0)
            lines = iter(observations)

            samples: list[str] = []

            def operator(question: str) -> str:
                if fault == "interrupt":
                    raise KeyboardInterrupt
                if "marker suffixes" in question:
                    if not samples:
                        root = Path(calls.read_text().split()[0]).parent
                        samples.extend((root / "samples").read_text().splitlines())
                    return samples.pop(0)
                if "yes/no/unknown" in question and "delivery" in calls.read_text():
                    if fault == "ok" and model == CHAT and "injection" in question:
                        faults(Path(calls.read_text().split()[0]).parent)
                    return "yes"
                return next(lines)

            code, report = trial.run(
                env, RAVEL, base / "opencode", base / "claude", operator, simulated=True
            )
            raw = report.read_text()
            data = json.loads(raw)
            assert data["outcome"] == expected and code == (0 if expected == "observed" else 1), (
                fault,
                data,
            )
            assert data["source"] == "simulation" and "private-" not in raw
            assert not report.resolve().is_relative_to(HERE.parent.parent)
            if expected == "observed":
                delivery = data["observations"]["delivery"]
                assert delivery["context"] == "matched"
                assert delivery["events"]["prompt"] == 9
                assert delivery["events"]["delegate-reply"] == 2
                assert delivery["checks"]["injection"] == "yes"
                assert delivery["checks"]["receipt"] == "yes"
                assert delivery["checks"]["action"] == "yes"
                assert ("claude" in delivery["checks"]) == (model == CLAUDE)
                assert "SYSTEM_FERN" not in raw and "TOOL_CEDAR" not in raw
                assert data["model"] == model and data["version"] == "opencode v2.5.1"
                assert list(data["observations"]) == ["read", "write", "dash", "slash", "delivery"]
                assert len(data["observations"]["slash"]["requests"]) == 3
                assert calls.read_text().count("opencode mini") == 3
                assert calls.read_text().count("opencode run") == 2
            if expected in {"override", "approval", "route"}:
                assert not calls.read_text()
            if fault == "changed":
                assert calls.read_text().count("opencode run") == 1
                assert "opencode mini" not in calls.read_text()
            elif expected in {"credential", "isolation", "login", "version"}:
                assert "opencode run" not in calls.read_text()
            for call in calls.read_text().splitlines():
                assert not Path(call.split()[0]).parent.exists()
            assert owner.read_text() == "private-owner"
            if model == CLAUDE:
                assert calls.read_text().count("claude auth") >= 3
            report.unlink()
            report.parent.rmdir()
            print("checked", model, fault, expected)

        for model in (CHAT, KIMI, CLAUDE):
            check("ok", "observed", model)
        check("trust", "trust")
        check("router", "approval", ROUTER)
        check("approved", "observed", ROUTER, OPENCODE_TRIAL_PAID=ROUTER)
        check("wrong", "approval", OPENCODE_TRIAL_APPROVE=KIMI)
        check("old", "route", "kimi-for-coding/kimi-k2")
        for name in (
            "XDG_CONFIG_HOME",
            "CLAUDE_SECURESTORAGE_CONFIG_DIR",
            "OPENCODE_CONFIG_DIR",
            "OPENAI_API_KEY",
            "CLAUDE_CODE_USE_BEDROCK",
        ):
            check(name, "override", **{name: str(alias) if "DIR" in name else ""})
        check("no-claude", "credential", CLAUDE)
        check("decoy", "credential", CLAUDE)
        check("bypass", "claude", CLAUDE)
        check("interrupt", "interrupted", CLAUDE)
        check("paths", "isolation")
        check("profile", "profile")
        check("terms", "approval", "google/gemini-test")
        check("argv", "arguments")
        check("second", "unproved")
        for fault, expected in {
            "missing": "login",
            "version": "version",
            "link": "isolation",
            "key": "credential",
            "expired": "decision",
            "exhausted": "decision",
            "answer": "decision",
            "write": "write",
            "mini": "mini",
            "changed": "credential",
            "aux": "service",
            "account": "account",
            "paid": "billing",
            "effort": "effort",
            "model": "model",
            "gap": "unproved",
            "receipt": "receipt",
            "no-primary": "unproved",
        }.items():
            check(fault, expected)


if __name__ == "__main__":
    if Path(__file__).name in {"opencode", "claude"}:
        vendor()
    else:
        controls()
