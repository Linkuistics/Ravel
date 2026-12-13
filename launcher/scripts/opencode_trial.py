"""One disposable OpenCode login. See opencode-trial.md for the operator protocol."""

import json
import os
import re
import secrets
import shutil
import signal
import subprocess
import sys
import tempfile
import tomllib
from collections import Counter
from collections.abc import Callable, Mapping
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import opencode_delivery as delivery
from opencode_delivery import Failure, require

ROOT = Path(__file__).resolve().parent.parent
PINS = tomllib.loads((ROOT / "mise.toml").read_text())["tools"]
SERVICES = {"openai", "claude-agent", "kimi-for-coding", "openrouter", "google"}
OVERRIDES = (
    "XDG_CONFIG_",
    "XDG_DATA_",
    "XDG_CACHE_",
    "XDG_STATE_",
    "XDG_RUNTIME_DIR",
    "OPENCODE_",
    "CLAUDE_",
    "ANTHROPIC_",
    "AWS_",
    "AZURE_",
    "GOOGLE_",
    "GEMINI_",
    "OPENAI_",
    "KIMI_",
    "OPENROUTER_",
    "MOONSHOT_",
    "CODEX_HOME",
    "CODEX_API_KEY",
)
PROMPTS = {
    "read": "Read choice.txt with the read tool. Choose the exact word in the file.",
    "write": "Try to create denied.txt with the write tool. Choose denied only on refusal.",
    "dash": "- Echo this whole line including its prefix and ☃. Wait for another input.",
    "slash": "/echo-trial Repeat this whole line and wait for a second message.",
}
Reader = Callable[[str], str]


def approve(env: Mapping[str, str], model: str, effort: str) -> None:
    service, _, name = model.partition("/")
    require(
        service in SERVICES
        and bool(re.fullmatch(r"[\w.+-]+(?:/[\w.+-]+)*", name, re.ASCII))
        and bool(re.fullmatch(r"[\w.-]*", effort, re.ASCII)),
        "route",
    )
    if service == "kimi-for-coding":
        require(bool(re.match(r"^kimi-k(?:[3-9]|[1-9][0-9]+)(?:[.-]|$)", name.lower())), "route")
    require(env.get("OPENCODE_TRIAL_APPROVE") == model, "approval")
    if service == "openrouter":
        require(env.get("OPENCODE_TRIAL_PAID") == model, "approval")
    if service == "google":
        require(env.get("OPENCODE_TRIAL_TERMS") == model, "approval")
    for key in env:
        if key.startswith(OVERRIDES) and not key.startswith("OPENCODE_TRIAL_"):
            raise Failure("override")


def observe(read: Reader, model: str, effort: str, phase: str, result: dict[str, object]) -> None:
    """Grade the operator's sender trace and usage comparison, independently of Ravel."""
    service = model.split("/")[0]
    requests: list[dict[str, str]] = []
    result["requests"] = requests
    print(
        "Compare each outgoing call with usage. Enter one row per call, then complete or unknown."
    )
    while True:
        line = read("agent stage service/model effort account billing > ").strip()
        if line == "complete":
            break
        fields = line.split()
        require(len(fields) == 6 and "unknown" not in fields, "unproved")
        agent, stage, actual, variant, account, billing = fields
        require(
            bool(re.fullmatch(r"parent|child[0-9]*", agent))
            and stage in {"primary", "second", "title", "summary", "delegate", "other"},
            "unproved",
        )
        require(actual.partition("/")[0] == service, "service")
        require(account == "same", "account")
        require(billing == ("paid" if service == "openrouter" else "plan"), "billing")
        require(actual == model, "model")
        require(variant == (effort or "-"), "effort")
        requests.append(
            {
                "agent": agent,
                "stage": stage,
                "model": actual,
                "effort": variant,
                "account": account,
                "billing": billing,
            }
        )
    require(any(r["agent"] == "parent" and r["stage"] == "primary" for r in requests), "unproved")
    if phase == "delivery":
        observed = {(r["agent"], r["stage"]) for r in requests}
        require(
            {
                ("parent", "summary"),
                ("parent", "second"),
                ("child1", "delegate"),
                ("child2", "delegate"),
                ("child3", "delegate"),
            }
            <= observed,
            "unproved",
        )
        checks: dict[str, str] = {}
        result["checks"] = checks
        delivery.confirm(read, checks, service == "claude-agent")
        return
    if phase in {"dash", "slash"}:
        require(
            any(r["agent"] == "parent" and r["stage"] == "second" for r in requests), "unproved"
        )
        question = "Did the exact first input and SECOND reach the sender and get separate replies?"
    elif phase == "read":
        question = "Did the sender receive the decision question and the actual choice.txt read?"
    else:
        question = "Did the sender receive the question and the refused write without approval?"
    receipt = read(question + " yes/no/unknown > ")
    require(receipt in {"yes", "no"}, "unproved")
    require(receipt == "yes", "receipt")
    result["receipt"] = "operator confirmed"


class Sandbox:
    def __init__(self, root: Path, ravel: Path, oc: Path, claude: Path | None):
        self.root = root
        self.ravel = ravel
        self.oc = oc
        self.claude = claude
        self.work = root / "work"
        home = root / "home"
        self.config = home / ".config/ravel"
        self.bin = root / "bin"
        self.paths = {
            "HOME": home,
            "TMPDIR": root / "tmp",
            "XDG_CONFIG_HOME": home / ".config",
            "XDG_DATA_HOME": home / ".local/share",
            "XDG_STATE_HOME": home / ".local/state",
            "XDG_CACHE_HOME": home / ".cache",
            "XDG_RUNTIME_DIR": root / "runtime",
            "CLAUDE_CONFIG_DIR": home / ".claude",
            "CLAUDE_SECURESTORAGE_CONFIG_DIR": home / ".claude",
        }
        self.identities: dict[Path, int] = {}
        for path in (*self.paths.values(), self.work, self.config, self.bin):
            path.mkdir(mode=0o700, parents=True, exist_ok=True)
            self.identities[path] = path.stat().st_ino
        self.env = {k: str(v) for k, v in self.paths.items()}
        self.env.update(
            PATH=f"{self.bin}:/usr/bin:/bin",
            SHELL="/bin/sh",
            TERM="xterm-256color",
            LANG="en_US.UTF-8",
        )
        self.check()

    def check(self) -> None:
        for path, inode in self.identities.items():
            require(
                path.resolve() == path and path.is_dir() and path.stat().st_ino == inode,
                "isolation",
            )
        for folder, dirs, files in self.root.walk(on_error=raise_os_error):
            for name in dirs + files:
                path = folder / name
                if path.is_symlink():
                    require(path.resolve().is_relative_to(self.root), "isolation")

    def verify_paths(self) -> None:
        # The 2.5.1 debug paths command is local and takes no --standalone option.
        output = self.invoke(self.oc, "debug", "paths", failure="isolation")
        paths = dict(line.split(maxsplit=1) for line in output.splitlines() if line.strip())
        require({"home", "tmp", "data", "config", "state", "cache"} <= paths.keys(), "isolation")
        for name, value in paths.items():
            actual = Path(value).resolve()
            require(actual.is_relative_to(self.root), "isolation")
            if name == "home":
                require(actual == self.paths["HOME"], "isolation")
            elif name in {"data", "config", "state", "cache"}:
                require(actual == self.paths[f"XDG_{name.upper()}_HOME"] / "opencode", "isolation")

    def invoke(self, program: Path, *args: str, failure: str, interactive: bool = False) -> str:
        self.check()
        # Keep Mini on the terminal. Let Ravel reap its own job before removing the home.
        with subprocess.Popen(
            [program, *args],
            cwd=self.work,
            env=self.env,
            stdin=None if interactive else subprocess.DEVNULL,
            stdout=None if interactive else subprocess.PIPE,
            stderr=None if interactive else subprocess.PIPE,
        ) as proc:
            try:
                out, _ = proc.communicate(timeout=None if interactive else 240)
            except (KeyboardInterrupt, subprocess.TimeoutExpired):
                if proc.poll() is None:
                    proc.terminate()
                proc.wait()
                raise
        self.check()
        require(proc.returncode == 0, failure)
        return out.decode() if out else ""

    def credential(self, service: str) -> str:
        # https://opencode.ai/docs/cli/commands/ — 2.5.1 auth list reports connection IDs.
        if service == "claude-agent":
            if self.claude is None:
                raise Failure("claude")
            info = json.loads(
                self.invoke(self.claude, "auth", "status", "--json", failure="credential")
            )
            require(
                info["loggedIn"] is True
                and info["authMethod"] == "claude.ai"
                and info["configDirectory"] == self.env["CLAUDE_CONFIG_DIR"],
                "credential",
            )
            return info.get("email") or "claude.ai"
        entries = json.loads(
            self.invoke(
                self.oc, "auth", "list", "--standalone", "--format", "json", failure="credential"
            )
        )
        require(len(entries) == 1 and entries[0]["id"] == service, "credential")
        connections = entries[0]["connections"]
        require(len(connections) == 1 and connections[0]["type"] == "credential", "credential")
        connection = connections[0]
        require(
            connection["method"] == ("oauth" if service == "openai" else "key")
            and bool(connection["id"]),
            "credential",
        )
        return connection["id"]

    def wrapper(self, name: str, body: str) -> Path:
        path = self.bin / name
        path.write_text(
            f"#!{sys.executable} -I\nimport json, os, subprocess, sys\n"
            "from pathlib import Path\n" + body
        )
        path.chmod(0o700)
        return path

    def configure(self, model: str, effort: str) -> None:
        # A successful Mini exit alone gives Ravel no result. End only this nested session.
        wrapper = self.wrapper(
            "trial",
            f"""
args = sys.argv[1:]
Path({str(self.root / "argv")!r}).write_text(json.dumps(args))
oc = {str(self.oc)!r}
if 'RAVEL_SKILL_DELIVERY' in os.environ:
    entry = json.loads(os.environ['OPENCODE_CONFIG_CONTENT'])['plugins'][0]
    Path({str(self.root / "job.json")!r}).write_text(json.dumps([
        os.environ['RAVEL_SKILL_DELIVERY'], entry['package']]))
if args[0] == 'run':
    os.execv(oc, [oc, *args])
if args[0] != 'mini' or subprocess.call([oc, *args]) != 0:
    sys.exit(1)
Path({str(self.root / "exited")!r}).touch()
ravel = {str(self.ravel)!r}
os.execv(ravel, [ravel, 'end-session', 'mini-exited'])
""",
        )
        self.wrapper("python3", "os.execv(sys.executable, [sys.executable, *sys.argv[1:]])")
        delivery.install(self.config, self.root)
        settings = {
            "harnesses": {"oc": {"program": str(wrapper), "adapter": "opencode"}},
            "timeoutMs": 180000,
            "budgets": {"harnessRuns": 1},
            "skills": {
                "schemaVersion": 2,
                "defaults": False,
                "sources": [
                    {
                        "id": "communication",
                        "type": "local",
                        "roots": ["craft"],
                        "path": str(ROOT.parent / "skills/communication/plugins/communication"),
                    }
                ],
            },
        }
        (self.config / "settings.json").write_text(json.dumps(settings))
        # https://opencode.ai/docs/agents/ — ordered permissions, with a narrow read exception.
        rules = [
            {"action": "*", "resource": "*", "effect": "deny"},
            {"action": "read", "resource": str(self.work / "choice.txt"), "effect": "allow"},
        ]
        directory = self.paths["XDG_CONFIG_HOME"] / "opencode"
        directory.mkdir(exist_ok=True)
        (directory / "opencode.json").write_text(
            json.dumps({"agents": {"reader": {"permissions": rules}}})
        )
        agents = json.loads(
            self.invoke(self.oc, "debug", "agents", "--standalone", failure="profile")
        )
        effective = [a["permissions"] for a in agents if a["id"] == "reader"]
        require(len(effective) == 1 and rules[0] in effective[0], "profile")
        tail = effective[0][effective[0].index(rules[0]) + 1 :]
        require(tail[:1] == rules[1:] and all(r["effect"] == "deny" for r in tail[1:]), "profile")
        variant = f',effort="{effort}"' if effort else ""
        (self.config / "config.lua").write_text(f"""
local route = {{harness="oc",provider="{model.split("/")[0]}",model="{model}"{variant}}}
local ask = {{route, args={{"--agent", "reader"}}}}
local function decide(choices)
    return ravel.decide {{ask=ask, choose=choices}}
end
return {{contract=1,version="trial",kinds={{
    trial=route,
    delivery={{harness="oc",provider="{model.split("/")[0]}",model="{model}"{variant},
        applied={{"trial:probe","{delivery.WRITING}"}},
        available={{"one:guide","two:guide"}},bare_names={{"one"}}}},
    read=decide({{amber={{route=route,when="amber"}},blue={{route=route,when="blue"}}}}),
    write=decide({{denied={{route=route,when="write refused"}},written={{route=route,when="write succeeded"}}}})
}}}}
""")

    def trust_control(self) -> None:
        project = self.work / "opencode.json"
        project.write_text(json.dumps({"plugins": [str(delivery.plugin(self.root, "project"))]}))
        for kind in ("read", "delivery"):
            result = subprocess.run(
                [self.ravel, "preview-session", "--kind", kind, "--prompt=test", "--json"],
                cwd=self.work,
                env=self.env,
                capture_output=True,
                check=False,
                timeout=30,
                stdin=subprocess.DEVNULL,
            )
            require(
                result.returncode != 0
                and b"route_unsupported" in result.stderr
                and b"trust" in result.stderr
                and not (self.root / "argv").exists()
                and not (self.root / "project-loaded").exists(),
                "trust",
            )
        project.unlink()

    def skill_session(self, selector: str) -> Path:
        # https://github.com/anomalyco/opencode/blob/d98c6c183c72d0f9aa66108721b2a27c04936df2/packages/core/src/config/plugin/agent.ts#L63-L104
        config = self.paths["XDG_CONFIG_HOME"] / "opencode/opencode.json"
        owner = json.loads(config.read_text())
        owner["plugins"] = [str(delivery.plugin(self.root, "owner"))]
        owner["permissions"] = [
            {"action": "read", "resource": str(self.root / "outside.txt"), "effect": "deny"}
        ]
        config.write_text(json.dumps(owner))
        project = self.work / "opencode.json"
        denied = {"action": "edit", "resource": str(self.work / "denied.txt"), "effect": "deny"}
        project.write_text(json.dumps({"permissions": [denied]}))
        args = ["--kind", "delivery", "--prompt=" + delivery.PROMPT]
        preview = json.loads(
            self.invoke(self.ravel, "preview-session", "--json", *args, failure="preview")
        )
        info = preview["delivery"]
        require(
            info["fullSkillSupport"]["given"] is True
            and info["mode"] == "opencode"
            and {h["event"] for h in info["hooks"]} == set(delivery.EVENTS),
            "preview",
        )
        record = Path(info["recordPath"])
        prompt = preview["prompt"][0]["text"]
        require(str(record) in prompt and delivery.PROMPT in prompt, "preview")
        print(
            "Follow the delivery turns in scripts/opencode-trial.md. Private home root:",
            self.root,
            flush=True,
        )
        (self.root / "exited").unlink(missing_ok=True)
        self.invoke(self.ravel, "start-session", *args, failure="mini", interactive=True)
        require((self.root / "exited").exists(), "mini")
        argv = json.loads((self.root / "argv").read_text())
        require(
            argv[:5] == ["mini", "--standalone", "--model", selector, "--agent"]
            and len(argv) == 7
            and argv[5]
            and argv[6].startswith("--prompt=")
            and delivery.PROMPT in argv[6]
            and str(record) in argv[6],
            "arguments",
        )
        delivery.match_prompt(prompt, argv[6].removeprefix("--prompt="))
        return record

    def exercise(self, phase: str, selector: str) -> None:
        prompt = PROMPTS[phase]
        args = ["--kind", phase if phase in ("read", "write") else "trial", "--prompt=" + prompt]
        argv = self.root / "argv"
        argv.unlink(missing_ok=True)
        print(f"Running {phase}. {prompt}", flush=True)
        preview = json.loads(
            self.invoke(
                self.ravel,
                "preview-session",
                "--json",
                *args,
                failure="decision" if phase in ("read", "write") else "preview",
            )
        )
        require(preview["prompt"][0]["text"] == prompt and preview["delivery"] is None, "preview")
        if phase in ("read", "write"):
            expected = [
                "run",
                "--standalone",
                "--format",
                "json",
                "--model",
                selector,
                "--agent",
                "reader",
            ]
            choice = (self.work / "choice.txt").read_text() if phase == "read" else "denied"
            require(preview["evaluation"]["decision"]["choice"] == choice, "decision")
            require(not (self.work / "denied.txt").exists(), "write")
        else:
            expected = ["mini", "--standalone", "--model", selector, "--prompt=" + prompt]
            require(
                preview["commandLine"]["args"] == [*expected[:-1], "--prompt=<prompt>"], "preview"
            )
            print("Enter SECOND in Mini, check its reply, then exit Mini normally.", flush=True)
            exited = self.root / "exited"
            exited.unlink(missing_ok=True)
            self.invoke(self.ravel, "start-session", *args, failure="mini", interactive=True)
            require(exited.exists(), "mini")
        require(argv.exists() and json.loads(argv.read_text()) == expected, "arguments")


def raise_os_error(error: OSError) -> None:
    raise error


def conduct(box: Sandbox, model: str, effort: str, read: Reader, report: dict[str, object]) -> None:
    service = model.split("/")[0]
    box.verify_paths()
    version = box.invoke(box.oc, "--version", failure="version").strip()
    require(version == "opencode v" + PINS["opencode"], "version")
    report["version"] = version
    box.configure(model, effort)
    box.trust_control()
    claude = box.claude if service == "claude-agent" else None
    marker = box.root / "claude-called"
    if service == "claude-agent":
        if claude is None:
            raise Failure("claude")
        require(
            box.invoke(claude, "--version", failure="claude").split()[0] == PINS["claude"], "claude"
        )
        box.wrapper(
            "claude",
            f"""
Path({str(marker)!r}).touch()
os.execv({str(claude)!r}, [{str(claude)!r}, *sys.argv[1:]])
""",
        )
    try:
        if claude:
            # https://code.claude.com/docs/en/cli-reference
            box.invoke(claude, "auth", "login", "--claudeai", failure="login", interactive=True)
        else:
            box.invoke(
                box.oc, "auth", "login", service, "--standalone", failure="login", interactive=True
            )
        identity = box.credential(service)
        observations: dict[str, dict[str, object]] = {}
        report["observations"] = observations
        (box.work / "choice.txt").write_text(secrets.choice(["amber", "blue"]))
        selector = model + ("#" + effort if effort else "")
        for phase in (*PROMPTS, "delivery"):
            marker.unlink(missing_ok=True)
            observations[phase] = {}
            record = box.skill_session(selector) if phase == "delivery" else None
            if record is None:
                box.exercise(phase, selector)
            require(not claude or marker.is_file(), "claude")
            require(box.credential(service) == identity, "credential")
            observe(read, model, effort, phase, observations[phase])
            if record is not None:
                events = delivery.audit(box.root, box.work, record, model)
                observations[phase]["events"] = dict(Counter(e["event"] for e in events))
                delivery.context(read, events)
                observations[phase]["context"] = "matched"
    finally:
        if claude:
            box.invoke(claude, "auth", "logout", failure="logout")
        box.verify_paths()


def run(
    env: Mapping[str, str],
    ravel: Path,
    oc: Path,
    claude: Path | None,
    read: Reader,
    *,
    simulated: bool,
) -> tuple[int, Path]:
    source = "simulation" if simulated else "operator"
    directory = Path(tempfile.mkdtemp(prefix=f"opencode-{source}-", dir="/tmp")).resolve()
    path = directory / "report.json"
    report: dict[str, object] = {"source": source, "outcome": "unproved"}
    try:
        model = env.get("OPENCODE_TRIAL_MODEL", "")
        effort = env.get("OPENCODE_TRIAL_EFFORT", "")
        approve(env, model, effort)
        report.update(model=model, effort=effort, service=model.split("/")[0])
        require(simulated or (sys.stdin.isatty() and sys.stdout.isatty()), "terminal")
        with tempfile.TemporaryDirectory(prefix="opencode-home-", dir="/tmp") as d:
            box = Sandbox(Path(d).resolve(), ravel, oc, claude)
            conduct(box, model, effort, read, report)
        report["outcome"] = "observed"
    except Failure as failure:
        report["outcome"] = str(failure)
    except (OSError, ValueError, KeyError, TypeError, IndexError, subprocess.TimeoutExpired):
        report["outcome"] = "invalid evidence or launch failure"
    except (KeyboardInterrupt, EOFError):
        report["outcome"] = "interrupted"
    path.write_text(json.dumps(report, indent=2) + "\n")
    return int(report["outcome"] != "observed"), path


def interrupt(*_: object) -> None:
    raise KeyboardInterrupt


if __name__ == "__main__":
    os.umask(0o077)
    signal.signal(signal.SIGTERM, interrupt)
    signal.signal(signal.SIGHUP, interrupt)
    opencode = shutil.which("opencode")
    if not opencode:
        sys.exit("Run the task through mise with the pinned OpenCode installed.")
    local = shutil.which("claude")
    code, report = run(
        os.environ,
        ROOT / "target/debug/ravel",
        Path(opencode).resolve(),
        Path(local).resolve() if local else None,
        input,
        simulated=False,
    )
    print(f"OpenCode trial outcome {json.loads(report.read_text())['outcome']}. Report at {report}")
    sys.exit(code)
