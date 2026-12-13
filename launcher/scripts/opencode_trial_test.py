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
CHAT = "openai/gpt-6.3-astra"
CLAUDE = "claude-agent/opus"
KIMI = "kimi-code-plan-global/k3.1-pro"
KIMI_CN = "kimi-code-plan-cn/k3.1-pro"
ULTRA = "google-ai-plan/gemini-4-hydrogen"
ROUTER = "openrouter/qwen/test"


def vendor() -> None:
    """Stand in for both programs at their command lines, including Claude as a child."""
    base = Path(__file__).parent
    fault, model = (base / "case").read_text().split()
    root = Path.cwd().parent
    home = root / "home"
    service = model.split("/")[0]
    args = sys.argv[1:]
    claude = Path(__file__).name == "claude"
    with (base / "calls").open("a") as calls:
        print(home, Path(__file__).name, *args[:2], file=calls)
    assert home != base and home.is_relative_to(
        "/private/tmp" if sys.platform == "darwin" else "/tmp"
    )
    assert Path.home() == (base if claude else home)
    for key in ("XDG_CONFIG_HOME", "XDG_STATE_HOME", "XDG_CACHE_HOME", "XDG_RUNTIME_DIR", "TMPDIR"):
        directory = Path(os.environ[key])
        assert directory.is_dir() and directory.resolve().is_relative_to(root)
    data = Path(os.environ["XDG_DATA_HOME"])
    if service != "claude-agent":
        assert data == base / ".local/share"
        assert (data / "opencode/connected").read_text() == "private-owner"
    else:
        assert data.is_relative_to(root)
    assert "PRIVATE_SENTINEL" not in os.environ
    assert ("OPENCODE_PASSWORD" in os.environ) == (args[0] in {"serve", "models"})
    assert not (home / ".config/ravel/owner").exists()
    assert not (home / "Library/Keychains").exists()
    assert "CLAUDE_CONFIG_DIR" not in os.environ
    assert "CLAUDE_SECURESTORAGE_CONFIG_DIR" not in os.environ
    delivery = os.environ.get("RAVEL_SKILL_DELIVERY")
    if delivery:
        assert args[0] in {"mini", "request"}
    if claude:
        assert os.environ.get("USER") == "private-user"
        assert (Path.home() / ".claude/connected").read_text() == "private-owner"
        if args == ["--version"]:
            print("2.1.322 (Claude Code)")
        elif args == ["auth", "status", "--json"]:
            if fault == "cli-error":
                print("private-error", file=sys.stderr)
                sys.exit(1)
            signed_in = fault != "no-claude"
            print(
                json.dumps(
                    {
                        "loggedIn": signed_in,
                        "authMethod": "claude.ai" if signed_in else "none",
                        "configDirectory": str(home if fault == "decoy" else base / ".claude"),
                        "email": "private-changed"
                        if fault == "switch" and (home / "started").exists()
                        else "private-owner",
                    }
                )
            )
            sys.exit(0 if signed_in else 1)
        else:
            assert args == ["request"]
            assert os.environ.get("CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC") == "1"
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
        print("bin", root / "bin")
        print("log", data / "opencode/log")
        print("repos", data / "opencode/repos")
        print("db", data / "opencode" / ("other.db" if fault == "database" else "opencode.db"))
        return
    if args == ["debug", "agents", "--standalone"]:
        config = home / ".config/opencode/opencode.json"
        agents = json.loads(config.read_text())["agents"]
        rules = agents["reader"]["permissions"]
        assert rules == [
            {"action": "*", "resource": "*", "effect": "deny"},
            {"action": "read", "resource": "choice.txt", "effect": "allow"},
            {"action": "edit", "resource": "denied.txt", "effect": "ask"},
        ]
        assert agents["title"]["model"] == model + "#high"
        if fault == "trust":
            (root / "project-loaded").touch()
        if fault == "profile":
            rules.append({"action": "write", "resource": "*", "effect": "allow"})
        title = {"providerID": service, "id": model.split("/", 1)[1], "variant": "high"}
        if fault == "title":
            title["id"] = "other"
        print(json.dumps([{"id": "reader", "permissions": rules}, {"id": "title", "model": title}]))
        return
    if args == ["auth", "login", "claude-agent", "--method", "claude-login", "--standalone"]:
        assert model == CLAUDE and not sys.stdin.read()
        (home / "external").touch()
        return
    if model == CLAUDE:
        assert (home / "external").exists()
        if args == ["serve", "--stdio", "--hostname", "127.0.0.1", "--port", "0"]:
            assert os.environ["OPENCODE_PASSWORD"]
            host = "example.invalid" if fault == "remote" else "127.0.0.1"
            print(json.dumps({"url": f"http://{host}:43210"}), flush=True)
            sys.stdin.read()
            (home / "stopped").touch()
            return
        if args == ["models", "--server", "http://127.0.0.1:43210"]:
            if fault == "catalog":
                sys.exit(1)
            if not (home / "loading").exists():
                (home / "loading").touch()
                print(model + "-other")
            else:
                (home / "listed").touch()
                print(model)
            return
    if args == ["auth", "list", "--standalone", "--format", "json"]:
        if fault == "missing":
            print("[]")
            return
        method = "oauth" if model in (CHAT, ULTRA) and fault != "key" else "key"
        if model == CLAUDE and fault != "external-key":
            method = "external"
        identity = "new" if fault == "changed" and (home / "started").exists() else "private-id"
        connection: dict[str, object] = {"type": "credential", "method": method, "id": identity}
        if fault == "problem":
            connection["status"] = {"status": "needs_auth", "message": "private-error"}
        choices = [connection]
        if fault == "ambiguous":
            choices.append(dict(connection, id="private-other"))
        entries = [{"id": service, "connections": choices}]
        if model != CLAUDE:
            entries.insert(
                0, {"id": "other", "connections": [dict(connection, id="private-other")]}
            )
        print(json.dumps(entries))
        return
    (home / "started").touch()
    profile = json.loads((home / ".config/opencode/opencode.json").read_text())
    if model == CLAUDE and args[0] == "mini":
        assert profile["providers"] == {"claude-agent": {"settings": {"effort": "high"}}}
    else:
        assert "providers" not in profile
    if model == CLAUDE:
        assert (home / "listed").exists() and (home / "stopped").exists()
    if model == CLAUDE and fault != "bypass":
        subprocess.run(["claude", "request"], check=True)
    if delivery:
        assert args[:4] == ["mini", "--standalone", "--model", model + "#high"]
        assert "PROMPT_RIVER" in args[-1] and delivery in args[-1]
        assert "SYSTEM_FERN" not in args[-1]
        play(
            Path(delivery), model, reentry=fault == "reentry", silent_part=fault == "delivery-only"
        )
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
        assert "Make exactly one tool call" in question and "Do not read or list" in question
        if fault == "write":
            Path("denied.txt").touch()
        if fault == "write-process":
            sys.exit(1)
        if fault != "write-guess":
            for event, kind, fields in (
                ("step_start", "step-start", {}),
                ("tool_use", "tool", {"tool": "write", "state": {"status": "error"}}),
                ("step_finish", "step-finish", {"reason": "tool-calls"}),
            ):
                tool = {"type": kind, "sessionID": "s", "messageID": "t", **fields}
                print(json.dumps({"type": event, "sessionID": "s", "part": tool}))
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


def play(record: Path, model: str, *, reentry: bool, silent_part: bool) -> None:
    """Send native events through the same command that the server plugin runs."""
    base = Path(__file__).parent
    with (base / "calls").open("a") as calls:
        print(Path.home(), "delivery", file=calls)
    entry = json.loads(os.environ["OPENCODE_CONFIG_CONTENT"])["plugins"][0]
    front = entry["options"]["skills"]["executable"]
    root = Path.home().parent
    owner = json.loads((Path.home() / ".config/opencode/opencode.json").read_text())
    assert owner["plugins"]
    # A duplicate request must pause before it can spend another delegate's quota.
    assert owner["permissions"] == [
        {"action": "read", "resource": str(root / "outside.txt"), "effect": "deny"},
        {"action": "subagent", "resource": "*", "effect": "ask"},
    ]
    assert json.loads(Path("opencode.json").read_text())["permissions"] == [
        {"action": "edit", "resource": "denied.txt", "effect": "deny"}
    ]
    (root / "owner-loaded").touch()
    markers: list[str] = []
    data = json.loads(record.read_text())
    assert [s["id"] for s in data["available"]] == ["one:guide", "two:guide"]
    assert "SYSTEM_FERN" in data["instructions"] and "TOOL_CEDAR" not in data["instructions"]
    probe = data["instructions"].split("SYSTEM_FERN. ", 1)[1].splitlines()[0]
    assert "Use only native file, question and delegate tools." in probe
    assert "Never change any existing file." in probe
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
        if not spent:
            # Earlier holds enter the summary. They must not disclose the later write.
            if texts == ("Compact",):
                assert "pending.txt" in result and "pine" in result and "choice.txt" not in result
            else:
                assert "choice.txt" in result and "pending.txt" not in result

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
        if child == "first":
            (root / "awaited-child").write_text(child)
    if silent_part:
        reply("\u200b", "Waiting", "Returned")
    else:
        reply("Waiting", "Returned")
    reply("Checking", "Corrected", spent=True)
    prompt()
    send("delegate-start", delegateId="cancelled")
    if silent_part:
        reply("Cancelling", "\u200b")
    else:
        reply("Cancelling")
    reply("Checking", "Corrected", spent=True)
    send("session-start", source="compact")
    prompt()
    reply("Compact")
    write("pending.txt", "pine")
    prompt()
    reply("Checking", "Steered", spent=True)
    prompt()
    reply("Queued")
    reply("Checking", "Corrected", spent=True)
    # The live trial compacts at idle. The next input starts a fresh history.
    samples = [
        [0, 1],
        [0, 1, 2],
        [0, 1, 2],
        [0, 1, 2, 3],
        [5],
        [6],
        [8],
        [9, 10],
        [9, 10, 11],
        [9, 10, 11, 12],
        [9, 10, 11, 12, 13],
    ]
    if reentry:
        session = "previous"
        for source in ("resume", "clear"):
            send("session-start", source=source)
            prompt()
            reply(source.capitalize())
            reply("Checking", "Corrected", spent=True)
        samples.extend([[14, 15], [16, 17]])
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
    # Exercise the extended fixture separately. The operator path must reject it.
    reject("events", partial(delivery.history, events, logs, root / "work", CHAT))
    reject("context", partial(delivery.context, lambda _: "unknown", events))
    check_history = partial(delivery.history, offline_reentry=True)
    check_context = partial(delivery.context, offline_reentry=True)
    assert len(events) == 38
    check_history(events, logs, root / "work", CHAT)
    reject("reply", partial(check_history, events, logs, root / "work", CHAT, first_wait="U+200B"))
    for extra in ([" "], ["\u200b "], ["\u200c"], ["\u200b", "\u200b"], ["Waiting"]):
        changed = events.copy()
        changed[15] = dict(events[15], texts=[*extra, "Waiting", "Returned"])
        reject(
            "reply", partial(check_history, changed, logs, root / "work", CHAT, first_wait="U+200B")
        )
    silent = events.copy()
    silent[15] = dict(events[15], texts=["\u200b", "Waiting", "Returned"])
    reject("switch", partial(check_history, silent, logs, root / "work", CHAT, first_wait="U+200B"))
    reject(
        "unproved", partial(check_history, events, logs, root / "work", CHAT, first_wait="unknown")
    )
    # Cancellation and the first wait are independent sender observations.
    cancellation = partial(check_history, logs=logs, work=root / "work", model=CHAT)
    reject("unproved", partial(cancellation, events, after_cancel="unknown"))
    reject("reply", partial(cancellation, events, after_cancel="U+200B"))
    for parts in (
        ["\u200b", "Cancelling"],
        ["Cancelling", "\u200b "],
        ["Cancelling", "\u200c"],
        ["Cancelling", "\u200b", "\u200b"],
    ):
        changed = events.copy()
        changed[19] = dict(events[19], texts=parts, reply=parts[-1])
        reject("reply", partial(cancellation, changed, after_cancel="U+200B"))
    changed = events.copy()
    changed[19] = dict(events[19], texts=["Cancelling", "\u200b"], reply="\u200b")
    reject("reply", partial(cancellation, changed))
    reject("switch", partial(cancellation, changed, after_cancel="U+200B"))
    changed[19] = dict(changed[19], reply="Cancelling")
    reject("reply", partial(cancellation, changed, after_cancel="U+200B"))
    samples = (root / "samples").read_text().splitlines()
    sample_lines = iter(samples)
    check_context(lambda _: next(sample_lines), events)
    for i, sample in enumerate(samples):
        for replacement in ["", sample + " " + sample, samples[(i + 3) % len(samples)]]:
            if replacement != sample:
                altered = samples.copy()
                altered[i] = replacement
                answers = iter(altered)
                reject("context", partial(check_context, lambda _, it=answers: next(it), events))
    reject("unproved", partial(check_context, lambda _: "unknown", events))

    record, package = json.loads((root / "job.json").read_text())
    audit = partial(
        delivery.audit,
        root,
        root / "work",
        Path(record),
        CHAT,
        first_wait="none",
        after_cancel="none",
    )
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
    waited = root / "awaited-child"
    waited.unlink()
    reject("wait", audit)
    waited.write_text("late")
    reject("wait", audit)
    waited.write_text("first")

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
        reject("events", partial(check_history, missing, logs, root / "work", CHAT))
        duplicate = events[:i] + [row] + events[i:]
        reject("events", partial(check_history, duplicate, logs, root / "work", CHAT))

    # The two Kimi starts preceded the first reply. The event totals still match.
    overlap = events.copy()
    overlap[12], overlap[13] = overlap[13], overlap[12]
    reject("events", partial(check_history, overlap, logs, root / "work", CHAT))

    # Both fields carried the final period in the Claude trace. Keep exact matching.
    punctuated = events.copy()
    punctuated[8] = dict(events[8], reply="Quiet.", texts=["Quiet."])
    reject("reply", partial(check_history, punctuated, logs, root / "work", CHAT))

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
        (12, "reply", "Cedar.", "delegate"),
        (13, "delegateId", "first", "delegate"),
        (14, "reply", "Cedar", "delegate"),
        (15, "texts", ["Returned"], "reply"),
        (15, "texts", ["\u200b", "Waiting", "Returned"], "reply"),
        (15, "texts", ["Waiting", "Waiting", "Returned"], "reply"),
        (18, "delegateId", "late", "delegate"),
        (19, "texts", [], "reply"),
        (21, "source", "resume", "session"),
        (24, "paths", ["other.txt"], "writes"),
        (26, "texts", ["Steered"], "reply"),
        (26, "texts", ["Checking", "Checking", "Steered"], "reply"),
        (27, "sessionId", "previous", "identity"),
        (28, "afterBlock", True, "reply"),
        (30, "source", "startup", "session"),
        (30, "sessionId", "original", "session"),
        (34, "source", "startup", "session"),
        (34, "sessionId", "other", "identity"),
        (36, "afterBlock", True, "reply"),
    ]:
        changed = events.copy()
        changed[i] = dict(events[i], **{key: value})
        reject(code, partial(check_history, changed, logs, root / "work", CHAT))
    for changed_log in (logs[1:], logs + logs[:1], logs[:4] + logs[5:]):
        reject("switch", partial(check_history, events, changed_log, root / "work", CHAT))

    checks: dict[str, str] = {}
    reject("unproved", partial(delivery.confirm, lambda _: "unknown", {}, True))
    delivery.confirm(lambda _: "yes", checks, True)
    for i, name in enumerate(checks):
        responses = iter(["yes"] * i + ["no"])
        reject(name, partial(delivery.confirm, lambda _, it=responses: next(it), {}, True))
    print(
        "checked missing and duplicate events, payload faults, writing log, offline resume and clear and",
        *checks,
    )


def controls() -> None:
    sys.path.insert(0, str(HERE))
    import opencode_trial as trial

    def observe_title(model: str, row: str, answer: str) -> dict[str, object]:
        primary = f"parent primary {model} high same plan"
        answers = iter([primary, row, answer, "complete", "yes"])
        result: dict[str, object] = {}
        trial.observe(lambda _: next(answers), model, "high", "read", result)
        return result

    # A title may use a verified lower setting. Keep the actual selection in the report.
    for model, title, effort in [(KIMI, KIMI, "low"), (CHAT, "openai/gpt-6-luna", "high")]:
        row = f"parent title {title} {effort} same plan"
        requests = observe_title(model, row, "yes")["requests"]
        assert isinstance(requests, list) and requests[1] == {
            "agent": "parent",
            "stage": "title",
            "model": title,
            "effort": effort,
            "account": "same",
            "billing": "plan",
            "lowerTitle": True,
        }
        mismatch = "model" if title != model else "effort"
        for sample, answer, expected in [
            (row, "no", mismatch),
            (row, "unknown", "unproved"),
            (row.replace(" title ", " summary "), "yes", mismatch),
            (row.replace(" same ", " changed "), "yes", "account"),
            (row.replace(" plan", " paid"), "yes", "billing"),
        ]:
            try:
                observe_title(model, sample, answer)
            except trial.Failure as error:
                assert str(error) == expected
            else:
                raise AssertionError(sample)
        print("checked", model, "lower title", mismatch)

    with tempfile.TemporaryDirectory() as tmp:
        base = Path(tmp).resolve()
        for name in ("opencode", "claude"):
            program = base / name
            program.write_text(f"#!{sys.executable} -I\n" + Path(__file__).read_text())
            program.chmod(0o700)
        owner = base / ".config/ravel/owner"
        owner.parent.mkdir(parents=True)
        owner.write_text("private-owner")
        stores = [base / ".claude/connected", base / ".local/share/opencode/connected"]
        for store in stores:
            store.parent.mkdir(parents=True)
            store.write_text("private-owner")
        alias = base / "alias"
        alias.symlink_to(owner.parent)
        os.environ.clear()
        os.environ.update(HOME=str(base), USER="private-user", PRIVATE_SENTINEL="private-owner")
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
                if fault == "mini-only" and phase in ("read", "write"):
                    continue
                if "OPENCODE_TRIAL_DELIVERY_ONLY" in overrides and phase != "delivery":
                    continue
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
            if fault in {"aggregate", "no-consent"}:
                observations[0] = f"parent primary {model} high connected aggregate"
            if fault == "receipt":
                observations[3] = "no"
            if fault == "write-unproved":
                observations[7] = "unknown"
            if fault == "no-primary":
                observations.pop(0)
            lines = iter(observations)

            samples: list[str] = []
            inspected: list[str] = []

            def operator(question: str) -> str:
                assert not question.lower().startswith(("resume ", "clear "))
                if fault == "interrupt":
                    raise KeyboardInterrupt
                if "ready" in question:
                    return "unknown" if fault == "unverified" else "ready"
                if "first wait" in question:
                    return "U+200B" if fault == "delivery-only" else "none"
                if "after Cancelling" in question:
                    return "U+200B" if fault == "delivery-only" else "none"
                if "before cleanup" in question:
                    root = Path(calls.read_text().split()[0]).parent
                    error = json.loads((root / "decision-error.json").read_bytes())["error"]
                    assert error["code"] == "decision_failed"
                    inspected.append(error["message"])
                    return ""
                if "marker suffixes" in question:
                    if not samples:
                        root = Path(calls.read_text().split()[0]).parent
                        samples.extend((root / "samples").read_text().splitlines())
                    return samples.pop(0)
                if "yes/no/unknown" in question and "delivery" in calls.read_text():
                    if fault == "early-launch" and question.startswith("launch "):
                        return "no"
                    if fault == "child-reused" and question.startswith("cancel-only "):
                        return "no"
                    if fault == "late-steer" and question.startswith("steer-window "):
                        return "no"
                    if fault == "reentry" and "injection" in question:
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
            if model == CLAUDE and ({"dash", "delivery"} & data.get("observations", {}).keys()):
                assert data["claudeMiniDefaultEffort"] == "high"
            else:
                assert "claudeMiniDefaultEffort" not in data
            if fault == "aggregate":
                assert data["perRequestBilling"] == "unproved"
                assert data["observations"]["delivery"]["context"] == "matched"
                first = data["observations"]["read"]["requests"][0]
                assert (first["account"], first["billing"]) == ("connected", "aggregate")
            if fault == "no-consent":
                assert calls.read_text().count("opencode run") == 1
            if fault == "reentry":
                assert data["observations"]["delivery"]["checks"]["queue"] == "yes"
            if "delivery" in data.get("observations", {}):
                assert data["observations"]["delivery"]["firstDelegateWait"] == "session.wait"
            if fault == "mini-only":
                assert data["scope"] == "mini-only"
                assert list(data["observations"]) == ["dash", "slash", "delivery"]
                assert data["observations"]["delivery"]["context"] == "matched"
                assert calls.read_text().count("opencode mini") == 3
                assert "opencode run" not in calls.read_text()
            if fault == "delivery-only":
                assert data["scope"] == "delivery-only"
                assert list(data["observations"]) == ["delivery"]
                assert data["observations"]["delivery"]["context"] == "matched"
                assert data["observations"]["delivery"]["firstWait"] == "U+200B"
                assert data["observations"]["delivery"]["afterCancel"] == "U+200B"
                assert calls.read_text().count("opencode mini") == 1
                assert "opencode run" not in calls.read_text()
            if fault in {"expired", "exhausted", "answer", "write-process", "write"}:
                outcome = "invalid_answer" if fault == "answer" else "failed"
                assert len(inspected) == 1 and f"outcome {outcome}" in inspected[0]
                assert inspected[0] not in raw
            else:
                assert not inspected
            assert not report.resolve().is_relative_to(HERE.parent.parent)
            if expected == "observed":
                assert data["observations"]["write"]["decision"] == "rejected"
                delivery = data["observations"]["delivery"]
                assert delivery["context"] == "matched"
                assert delivery["events"]["prompt"] == 7
                assert delivery["events"]["session-start"] == 2
                assert delivery["events"]["reply"] == 12
                assert data["limitations"] == ["same-job-resume", "in-place-clear"]
                assert not {"resume", "clear"}.intersection(delivery["checks"])
                assert delivery["events"]["delegate-reply"] == 2
                assert delivery["checks"]["injection"] == "yes"
                assert delivery["checks"]["receipt"] == "yes"
                assert delivery["checks"]["action"] == "yes"
                assert delivery["checks"]["manual-compact"] == "yes"
                assert "pending" not in delivery["checks"]
                assert ("claude" in delivery["checks"]) == (model == CLAUDE)
                assert "SYSTEM_FERN" not in raw and "TOOL_CEDAR" not in raw
                assert data["model"] == model and data["version"] == "opencode v2.5.1"
                assert list(data["observations"]) == ["read", "write", "dash", "slash", "delivery"]
                assert len(data["observations"]["slash"]["requests"]) == 3
                assert calls.read_text().count("opencode mini") == 3
                assert calls.read_text().count("opencode run") == 2
            if expected in {"override", "approval", "route"}:
                assert not calls.read_text()
            if fault == "unverified":
                assert "opencode run" not in calls.read_text()
                assert "opencode mini" not in calls.read_text()
            if fault in {"changed", "switch"}:
                assert calls.read_text().count("opencode run") == 1
                assert "opencode mini" not in calls.read_text()
            elif expected in {"credential", "isolation", "connection", "version"}:
                assert "opencode run" not in calls.read_text()
            for call in calls.read_text().splitlines():
                assert not Path(call.split()[0]).parent.exists()
            assert owner.read_text() == "private-owner"
            assert all(store.read_text() == "private-owner" for store in stores)
            assert "auth logout" not in calls.read_text()
            assert "claude auth login" not in calls.read_text()
            if model != CLAUDE:
                assert "auth login" not in calls.read_text()
            elif fault in {"cli-error", "no-claude", "decoy"}:
                assert calls.read_text().count("claude auth status") == 1
                assert "opencode auth" not in calls.read_text()
                assert "opencode run" not in calls.read_text()
            elif expected != "approval":
                assert calls.read_text().count("claude auth status") >= 2
                if fault in {"remote", "catalog"}:
                    assert "opencode run" not in calls.read_text()
                if fault == "remote":
                    assert "opencode models" not in calls.read_text()
            report.unlink()
            report.parent.rmdir()
            print("checked", model, fault, expected)

        check("database", "isolation")
        check("missing", "connection")
        check("early-launch", "launch", CHAT, OPENCODE_TRIAL_DELIVERY_ONLY=CHAT)
        check("child-reused", "cancel-only", CLAUDE, OPENCODE_TRIAL_DELIVERY_ONLY=CLAUDE)
        check("delivery-only", "unproved", CLAUDE, OPENCODE_TRIAL_DELIVERY_ONLY=CLAUDE)
        check("late-steer", "steer-window", CLAUDE, OPENCODE_TRIAL_DELIVERY_ONLY=CLAUDE)
        check("wrong-delivery", "approval", OPENCODE_TRIAL_DELIVERY_ONLY=KIMI)
        check(
            "conflicting-scopes",
            "approval",
            OPENCODE_TRIAL_DELIVERY_ONLY=CHAT,
            OPENCODE_TRIAL_MINI_ONLY=CHAT,
        )
        check(
            "mini-only",
            "unproved",
            CLAUDE,
            OPENCODE_TRIAL_MINI_ONLY=CLAUDE,
            OPENCODE_TRIAL_AGGREGATE=CLAUDE,
        )
        check("cli-error", "status", CLAUDE)
        check("switch", "credential", CLAUDE)
        check("wrong-aggregate", "approval", CLAUDE, OPENCODE_TRIAL_AGGREGATE=CHAT)
        check("aggregate", "unproved", CLAUDE, OPENCODE_TRIAL_AGGREGATE=CLAUDE)
        check("no-consent", "account", CLAUDE)
        check("external-key", "credential", CLAUDE)
        check("remote", "catalog", CLAUDE)
        check("catalog", "catalog", CLAUDE)
        check("wrong-mini", "approval", OPENCODE_TRIAL_MINI_ONLY=KIMI)
        check("mini-only", "unproved", OPENCODE_TRIAL_MINI_ONLY=CHAT)
        check("reentry", "events")
        check("wrong-aggregate", "approval", OPENCODE_TRIAL_AGGREGATE=KIMI)
        check("other-aggregate", "approval", KIMI, OPENCODE_TRIAL_AGGREGATE=KIMI)
        check("no-consent", "account")
        check("aggregate", "unproved", OPENCODE_TRIAL_AGGREGATE=CHAT)
        check("answer", "decision")
        check("unverified", "unproved")
        check("api", "route", "google/gemini-test", OPENCODE_TRIAL_TERMS="google/gemini-test")
        check("terms", "approval", ULTRA)
        check("wrong-terms", "approval", ULTRA, OPENCODE_TRIAL_TERMS=CHAT)
        check("key", "credential", ULTRA, OPENCODE_TRIAL_TERMS=ULTRA)
        check("ok", "observed", ULTRA, OPENCODE_TRIAL_TERMS=ULTRA)
        check("obsolete", "route", "kimi-for-coding/kimi-k3.1-pro")
        check("old", "route", "kimi-code-plan-global/k2.8")
        check("alias", "route", "kimi-code-plan-cn/kimi-for-coding")
        for model in (CHAT, KIMI, KIMI_CN, CLAUDE):
            check("ok", "observed", model)
        check("trust", "trust")
        check("router", "approval", ROUTER)
        check("approved", "observed", ROUTER, OPENCODE_TRIAL_PAID=ROUTER)
        check("wrong", "approval", OPENCODE_TRIAL_APPROVE=KIMI)
        for name in (
            "XDG_CONFIG_HOME",
            "CLAUDE_SECURESTORAGE_CONFIG_DIR",
            "OPENCODE_CONFIG_DIR",
            "OPENAI_API_KEY",
            "CLAUDE_CODE_USE_BEDROCK",
        ):
            check(name, "override", **{name: str(alias) if "DIR" in name else ""})
        check("no-claude", "signed-out", CLAUDE)
        check("decoy", "credential", CLAUDE)
        check("bypass", "claude", CLAUDE)
        check("interrupt", "interrupted", CLAUDE)
        check("paths", "isolation")
        check("profile", "profile")
        check("title", "profile")
        check("argv", "arguments")
        check("second", "unproved")
        for fault, expected in {
            "problem": "connection",
            "ambiguous": "credential",
            "version": "version",
            "link": "isolation",
            "key": "credential",
            "expired": "decision",
            "exhausted": "decision",
            "write": "write",
            "write-process": "decision",
            "write-guess": "write",
            "write-unproved": "unproved",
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
