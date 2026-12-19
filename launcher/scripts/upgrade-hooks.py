"""Switch a disposable home's writing registrations and exercise native startup hooks."""

import json
import os
import subprocess
import sys
import tomllib
from pathlib import Path

HOME = Path.home()
CLAUDE = HOME / ".claude"
CODEX = HOME / ".codex"
PI = HOME / ".pi/agent/extensions/technical-communication.ts"
MARKET = "writing-hooks"


def check_removed() -> None:
    for file in (
        CODEX / "config.toml",
        CLAUDE / "settings.json",
        CLAUDE / "plugins/known_marketplaces.json",
        CLAUDE / "plugins/installed_plugins.json",
    ):
        assert MARKET not in file.read_text(), file
    assert not (CODEX / "plugins/cache/writing-hooks/technical-communication").exists()
    # Claude can retain an orphaned cache until a later cleanup.
    for manifest in (CLAUDE / "plugins/cache/writing-hooks").rglob(".claude-plugin"):
        assert (manifest.parent / ".orphaned_at").exists()
    assert not os.path.lexists(PI)


def registrations(prefix: Path, claude: str, codex: str) -> None:
    assert HOME == prefix.parent / "home" and HOME == Path.cwd() / "home"
    CODEX.mkdir(exist_ok=True)
    env = dict(
        os.environ,
        CODEX_HOME=str(CODEX),
        CLAUDE_CONFIG_DIR=str(CLAUDE),
        CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC="1",
    )

    def plugin(program: str, *args: str | Path) -> None:
        subprocess.run([program, "plugin", *args], env=env, check=True, timeout=45)

    target = prefix / "share/ravel/skills/writing/craft/technical-communication/harnesses/pi"
    PI.parent.mkdir(parents=True, exist_ok=True)
    PI.symlink_to(target / PI.name)
    for program in (claude, codex):
        plugin(program, "marketplace", "add", prefix / "opt/grove")
    first = "technical-communication-hooks@writing-hooks"
    second = "technical-communication@writing-hooks"
    plugin(claude, "install", first)
    plugin(codex, "add", second)
    assert json.loads((CLAUDE / "settings.json").read_text())["enabledPlugins"][first]
    assert tomllib.loads((CODEX / "config.toml").read_text())["plugins"][second]["enabled"]
    assert PI.is_symlink() and PI.samefile(target / PI.name)
    plugin(claude, "uninstall", first)
    plugin(codex, "remove", second)
    for program in (claude, codex):
        plugin(program, "marketplace", "remove", MARKET)
    PI.unlink()
    check_removed()
    print("pass   removed both native registrations and the old Pi link")


def startup(kind: str, args: list[str]) -> None:
    """The stand-in sends one event to the exact command supplied by Ravel."""
    check_removed()
    if kind == "claude":
        hooks = json.loads(args[args.index("--settings") + 1])["hooks"]
    else:
        options = "\n".join(args[i + 1] for i, arg in enumerate(args) if arg == "-c")
        hooks = tomllib.loads(options)["hooks"]
    (group,) = hooks["SessionStart"]
    (handler,) = group["hooks"]
    event = {
        "session_id": "upgrade",
        "hook_event_name": "SessionStart",
        "cwd": os.getcwd(),
        "source": "startup",
        "transcript_path": str(Path.cwd() / "history.jsonl"),
    }
    if kind == "claude":
        command = [handler["command"], *handler["args"]]
        event["prompt_id"] = "first"
    else:
        command = ["/bin/sh", "-c", handler["command"]]
        event.update(turn_id="first", model="test")
    result = subprocess.check_output(command, input=json.dumps(event), text=True, timeout=15)
    context = json.loads(result)["hookSpecificOutput"]["additionalContext"]
    assert context.count("writes its natural language by the `writing-in-controlled-english`") == 1
    assert "`technical-communication`" not in context
    os.execlp("ravel", "ravel", "end-session", f"{kind}-once")


if __name__ == "__main__":
    if sys.argv[1] == "register":
        registrations(Path(sys.argv[2]), sys.argv[3], sys.argv[4])
    else:
        startup(sys.argv[1], sys.argv[2:])
