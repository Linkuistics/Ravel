"""Offline command tests. Only the vendor programs and the operator are substitutes."""

import json
import os
import subprocess
import sys
import tempfile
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
    assert not os.environ.get("RAVEL_SKILL_DELIVERY")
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
            for phase in ("read", "write", "dash", "slash"):
                observations.extend(
                    [
                        f"parent primary {model} high same {billing}",
                        f"parent title {model} high same {billing}",
                    ]
                )
                if phase in ("dash", "slash") and fault != "second":
                    observations.append(f"parent second {model} high same {billing}")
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

            def operator(_: str) -> str:
                if fault == "interrupt":
                    raise KeyboardInterrupt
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
                assert data["model"] == model and data["version"] == "opencode v2.5.1"
                assert list(data["observations"]) == ["read", "write", "dash", "slash"]
                assert len(data["observations"]["slash"]["requests"]) == 3
                assert calls.read_text().count("opencode mini") == 2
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
