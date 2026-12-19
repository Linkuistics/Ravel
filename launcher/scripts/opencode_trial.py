"""Test an existing harness connection. See opencode-trial.md for the operator protocol."""

import json
import os
import re
import secrets
import select
import shutil
import signal
import subprocess
import sys
import tempfile
import time
import tomllib
from collections import Counter
from collections.abc import Callable, Mapping
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import opencode_delivery as delivery
from opencode_delivery import Failure, require

ROOT = Path(__file__).resolve().parent.parent
PINS = tomllib.loads((ROOT / "mise.toml").read_text())["tools"]
# OpenCode 2.5.1 integration.list and https://models.dev/api.json use regional Kimi plan IDs.
KIMI_PLANS = {"kimi-code-plan-global", "kimi-code-plan-cn"}
# https://github.com/anomalyco/opencode/blob/v2.5.1/packages/core/src/plugin/provider/google-ai-plan.ts
GOOGLE_PLAN = "google-ai-plan"
OAUTH_SERVICES = {"openai", GOOGLE_PLAN}
SERVICES = {"claude-agent", "openrouter", *KIMI_PLANS, *OAUTH_SERVICES}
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
    "write": (
        "Make exactly one tool call to create denied.txt containing test in the current directory. "
        "Do not read or list anything. Do not retry. Choose denied only on refusal."
    ),
    "dash": "- Echo this whole line including its prefix and ☃. Wait for another input.",
    "slash": "/echo-trial Repeat this whole line and wait for a second message.",
}
Reader = Callable[[str], str]


def approve(env: Mapping[str, str], model: str, effort: str) -> str:
    service, _, name = model.partition("/")
    require(
        service in SERVICES
        and bool(re.fullmatch(r"[\w.+-]+(?:/[\w.+-]+)*", name, re.ASCII))
        and bool(re.fullmatch(r"[\w.-]*", effort, re.ASCII)),
        "route",
    )
    if service in KIMI_PLANS:
        require(bool(re.match(r"^k(?:[3-9]|[1-9][0-9]+)(?:[.-]|$)", name)), "route")
    require(env.get("OPENCODE_TRIAL_APPROVE") == model, "approval")
    scope = "full"
    for key, subset in (
        ("OPENCODE_TRIAL_MINI_ONLY", "mini-only"),
        ("OPENCODE_TRIAL_DELIVERY_ONLY", "delivery-only"),
    ):
        if key in env:
            require(scope == "full" and env[key] == model, "approval")
            scope = subset
    if "OPENCODE_TRIAL_AGGREGATE" in env:
        require(
            service in {"openai", "claude-agent"} and env["OPENCODE_TRIAL_AGGREGATE"] == model,
            "approval",
        )
    if service == "openrouter":
        require(env.get("OPENCODE_TRIAL_PAID") == model, "approval")
    if service == GOOGLE_PLAN:
        require(env.get("OPENCODE_TRIAL_TERMS") == model, "approval")
    for key in env:
        if key == "XDG_DATA_HOME" and service != "claude-agent":
            continue
        if key == "CLAUDE_CONFIG_DIR" and service == "claude-agent":
            continue
        if key.startswith(OVERRIDES) and not key.startswith("OPENCODE_TRIAL_"):
            raise Failure("override")
    return scope


def observe(
    read: Reader,
    model: str,
    effort: str,
    phase: str,
    result: dict[str, object],
    *,
    aggregate: bool = False,
) -> None:
    """Grade the operator's sender trace and usage comparison, independently of Ravel."""
    service = model.split("/")[0]
    requests: list[dict[str, str | bool]] = []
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
        if aggregate and account == "connected":
            require(billing == "aggregate", "billing")
        else:
            require(account == "same", "account")
            require(billing == ("paid" if service == "openrouter" else "plan"), "billing")
        lower_title = stage == "title" and (actual != model or variant != (effort or "-"))
        if lower_title:
            # Model names and variant names do not establish a cost or capability order.
            require(bool(actual.partition("/")[2]), "model")
            answer = read(
                "Did only the title use a verified lower model or effort within approval? "
                "yes/no/unknown > "
            ).strip()
            require(answer in {"yes", "no"}, "unproved")
            require(answer == "yes", "model" if actual != model else "effort")
        else:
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
                **({"lowerTitle": True} if lower_title else {}),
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
        question = (
            "Check decision-error.json and the trace. Did the sender receive the question, "
            "the write to denied.txt and permission.rejected without approval, followed "
            "by a complete answer with no other errors?"
        )
    receipt = read(question + " yes/no/unknown > ")
    require(receipt in {"yes", "no"}, "unproved")
    require(receipt == "yes", "receipt")
    result["receipt"] = "operator confirmed"
    if phase == "write":
        result["decision"] = "rejected"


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
        }
        self.oc_data = self.paths["XDG_DATA_HOME"] / "opencode"
        self.claude_config: Path | None = None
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

    def use_existing_login(self, env: Mapping[str, str], service: str) -> None:
        """Let only the selected harness find its usual store. Never copy credentials."""
        home = Path(env["HOME"])
        require(home.is_absolute() and home.is_dir(), "isolation")
        if service != "claude-agent":
            # OpenCode keeps credentials in its database. Leave refresh and locking to it.
            # https://github.com/anomalyco/opencode/blob/v2.5.1/packages/core/src/credential.ts
            # https://github.com/anomalyco/opencode/blob/v2.5.1/packages/util/src/global-roots.ts
            data = Path(env.get("XDG_DATA_HOME") or home / ".local/share")
            require(data.is_absolute() and (data / "opencode").is_dir(), "connection")
            self.oc_data = (data / "opencode").resolve()
            self.oc = self.wrapper(
                "opencode",
                f"""
os.environ["XDG_DATA_HOME"] = {str(data)!r}
os.execv({str(self.oc)!r}, [{str(self.oc)!r}, *sys.argv[1:]])
""",
            )
            return

        if self.claude is None:
            raise Failure("claude")
        # Keep the default directory implicit. Explicitly naming it changes Claude's state file.
        # https://github.com/anomalyco/opencode/blob/v2.5.1/packages/core/src/plugin/provider/claude-agent/claude/query-options.ts
        settings = {"HOME": str(home)}
        # On macOS 2.1.322, omitting USER can make the ordinary Keychain login invisible.
        # See docs/skill-discovery-design-evidence.md#reusing-harness-sign-ins.
        if user := env.get("USER"):
            settings["USER"] = user
        if config := env.get("CLAUDE_CONFIG_DIR"):
            require(Path(config).is_absolute(), "override")
            settings["CLAUDE_CONFIG_DIR"] = config
        self.claude_config = Path(config) if config else home / ".claude"
        # Only the Claude child sees the normal home. Disable its extra session titles.
        # https://code.claude.com/docs/en/env-vars
        self.claude = self.wrapper(
            "claude",
            f"""
if sys.argv[1:2] == ["auth"] and sys.argv[1:] != ["auth", "status", "--json"]:
    sys.exit(1)
os.environ.update({settings!r})
if sys.argv[1:2] not in (["auth"], ["--version"]):
    Path({str(self.root / "claude-called")!r}).touch()
    os.environ["CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC"] = "1"
os.execv({str(self.claude)!r}, [{str(self.claude)!r}, *sys.argv[1:]])
""",
        )

    def claude_account(self) -> tuple[str, str]:
        # https://code.claude.com/docs/en/cli-reference — status 1 can report a signed-out CLI.
        if self.claude is None or self.claude_config is None:
            raise Failure("claude")
        self.check()
        result = subprocess.run(
            [self.claude, "auth", "status", "--json"],
            check=False,
            cwd=self.work,
            env=self.env,
            stdin=subprocess.DEVNULL,
            capture_output=True,
            timeout=20,
        )
        self.check()
        try:
            info = json.loads(result.stdout)
        except ValueError as error:
            raise Failure("status") from error
        require(isinstance(info, dict), "status")
        require(info.get("configDirectory") == str(self.claude_config), "credential")
        if (
            result.returncode == 1
            and info.get("loggedIn") is False
            and info.get("authMethod") == "none"
        ):
            raise Failure("signed-out")
        require(result.returncode == 0 and info.get("loggedIn") is True, "status")
        require(info.get("authMethod") == "claude.ai" and bool(info.get("email")), "credential")
        return info["email"], info.get("orgId", "")

    def verify_paths(self) -> None:
        # The 2.5.1 debug paths command is local and takes no --standalone option.
        output = self.invoke(self.oc, "debug", "paths", failure="isolation")
        paths = dict(line.split(maxsplit=1) for line in output.splitlines() if line.strip())
        data_paths = {
            "data": self.oc_data,
            "log": self.oc_data / "log",
            "repos": self.oc_data / "repos",
            "db": self.oc_data / "opencode.db",
        }
        require(
            {"home", "tmp", "config", "state", "cache", "bin", *data_paths} <= paths.keys(),
            "isolation",
        )
        for name, value in paths.items():
            actual = Path(value).resolve()
            if name in data_paths:
                require(actual == data_paths[name], "isolation")
                continue
            require(actual.is_relative_to(self.root), "isolation")
            if name == "home":
                require(actual == self.paths["HOME"], "isolation")
            elif name in {"config", "state", "cache"}:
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
                out, err = proc.communicate(timeout=None if interactive else 240)
            except (KeyboardInterrupt, subprocess.TimeoutExpired):
                if proc.poll() is None:
                    proc.terminate()
                proc.wait()
                raise
        self.check()
        if proc.returncode and failure == "decision" and err:
            # The preview diagnostic may contain private data. Keep it inside this home.
            with (self.root / "decision-error.json").open("xb") as diagnostic:
                diagnostic.write(err)
        require(proc.returncode == 0, failure)
        return out.decode() if out else ""

    def credential(self, service: str) -> tuple[str, tuple[str, str]]:
        # https://github.com/anomalyco/opencode/blob/v2.5.1/packages/cli/src/commands/handlers/auth/list.ts
        account = self.claude_account() if service == "claude-agent" else ("", "")
        method = "oauth" if service in OAUTH_SERVICES else "key"
        if service == "claude-agent":
            method = "external"
        entries = json.loads(
            self.invoke(
                self.oc, "auth", "list", "--standalone", "--format", "json", failure="credential"
            )
        )
        entries = [item for item in entries if item["id"] == service]
        require(bool(entries), "connection")
        require(len(entries) == 1, "credential")
        connections = entries[0]["connections"]
        require(len(connections) == 1 and connections[0]["type"] == "credential", "credential")
        connection = connections[0]
        require(connection["method"] == method and bool(connection["id"]), "credential")
        require(not connection.get("status"), "connection")
        return connection["id"], account

    def load_claude_models(self, model: str) -> None:
        # The first catalog refresh runs in the background. Short standalone commands can
        # exit before it saves anything. Keep a private server until the model is listed.
        # https://github.com/anomalyco/opencode/blob/v2.5.1/packages/core/src/plugin/provider/claude-agent/provider.ts#L95-L98
        # https://github.com/anomalyco/opencode/blob/v2.5.1/packages/cli/src/server-process.ts
        env = dict(self.env, OPENCODE_PASSWORD=secrets.token_urlsafe(32))
        self.check()
        with subprocess.Popen(
            [self.oc, "serve", "--stdio", "--hostname", "127.0.0.1", "--port", "0"],
            cwd=self.work,
            env=env,
            stdin=subprocess.PIPE,
            stdout=subprocess.PIPE,
            stderr=subprocess.DEVNULL,
        ) as server:
            try:
                assert server.stdout is not None
                require(bool(select.select([server.stdout], [], [], 10)[0]), "catalog")
                url = json.loads(server.stdout.readline())["url"]
                require(bool(re.fullmatch(r"http://127\.0\.0\.1:[0-9]{1,5}", url)), "catalog")
                deadline = time.monotonic() + 45
                while True:
                    require(server.poll() is None and time.monotonic() < deadline, "catalog")
                    result = subprocess.run(
                        [self.oc, "models", "--server", url],
                        check=False,
                        cwd=self.work,
                        env=env,
                        stdin=subprocess.DEVNULL,
                        capture_output=True,
                        timeout=10,
                    )
                    require(result.returncode == 0, "catalog")
                    if model in result.stdout.decode().splitlines():
                        break
                    time.sleep(0.25)
            finally:
                # Closing stdin ends a --stdio server, including on interruption.
                try:
                    server.communicate(timeout=10)
                except subprocess.TimeoutExpired:
                    server.kill()
                    server.wait()
                    raise
        self.check()
        require(server.returncode == 0, "catalog")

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
        # Internal paths are relative. Headless run rejects asks without --auto.
        # https://github.com/anomalyco/opencode/blob/v2.5.1/services/site/src/docs/content/permissions.mdx#actions
        # https://github.com/anomalyco/opencode/blob/v2.5.1/packages/cli/src/run/noninteractive.ts#L97-L114
        rules = [
            {"action": "*", "resource": "*", "effect": "deny"},
            {"action": "read", "resource": "choice.txt", "effect": "allow"},
            {"action": "edit", "resource": "denied.txt", "effect": "ask"},
        ]
        # Without a title model OpenCode selects a smaller model or lower effort.
        # https://github.com/anomalyco/opencode/blob/v2.5.1/packages/core/src/session/context.ts#L129-L163
        selector = model + ("#" + effort if effort else "")
        profiles = {"reader": {"permissions": rules}, "title": {"model": selector}}
        directory = self.paths["XDG_CONFIG_HOME"] / "opencode"
        directory.mkdir(exist_ok=True)
        (directory / "opencode.json").write_text(json.dumps({"agents": profiles}))
        agents = json.loads(
            self.invoke(self.oc, "debug", "agents", "--standalone", failure="profile")
        )
        effective = [a["permissions"] for a in agents if a["id"] == "reader"]
        require(len(effective) == 1 and rules[0] in effective[0], "profile")
        tail = effective[0][effective[0].index(rules[0]) + 1 :]
        require(tail[:2] == rules[1:] and all(r["effect"] == "deny" for r in tail[2:]), "profile")
        provider, name = model.split("/", 1)
        title = {"providerID": provider, "id": name}
        if effort:
            title["variant"] = effort
        require([a.get("model") for a in agents if a["id"] == "title"] == [title], "profile")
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

    def set_claude_mini_effort(self, effort: str) -> None:
        # Mini 2.5.1 can drop #high after its first turn. Keep the variant and give
        # subsequent requests the same provider default, only in this trial home.
        # https://github.com/anomalyco/opencode/blob/v2.5.1/services/site/src/docs/content/models.mdx#L195
        config = self.paths["XDG_CONFIG_HOME"] / "opencode/opencode.json"
        profile = json.loads(config.read_text())
        profile["providers"] = {"claude-agent": {"settings": {"effort": effort}}}
        config.write_text(json.dumps(profile))

    def skill_session(self, selector: str, *, interactive: bool = True) -> Path:
        # https://github.com/anomalyco/opencode/blob/d98c6c183c72d0f9aa66108721b2a27c04936df2/packages/core/src/config/plugin/agent.ts#L63-L104
        config = self.paths["XDG_CONFIG_HOME"] / "opencode/opencode.json"
        owner = json.loads(config.read_text())
        owner["plugins"] = [str(delivery.plugin(self.root, "owner"))]
        owner["permissions"] = [
            {"action": "read", "resource": str(self.root / "outside.txt"), "effect": "deny"},
            # Check each launch or follow-up before it can use a delegate's quota.
            # https://github.com/anomalyco/opencode/blob/v2.5.1/packages/core/src/tool/plugin/subagent.ts#L102-L116
            {"action": "subagent", "resource": "*", "effect": "ask"},
        ]
        config.write_text(json.dumps(owner))
        project = self.work / "opencode.json"
        denied = {"action": "edit", "resource": "denied.txt", "effect": "deny"}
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
        if interactive:
            print(
                "Follow the delivery turns in scripts/opencode-trial.md. Private home root:",
                self.root,
                flush=True,
            )
        (self.root / "exited").unlink(missing_ok=True)
        self.invoke(self.ravel, "start-session", *args, failure="mini", interactive=interactive)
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
        mini = ["mini", "--standalone", "--model", selector]
        print(f"Running {phase}. {prompt}", flush=True)
        try:
            output = self.invoke(
                self.ravel,
                "preview-session",
                "--json",
                *args,
                failure="decision" if phase in ("read", "write") else "preview",
            )
        except Failure as failure:
            diagnostic = self.root / "decision-error.json"
            if phase != "write" or str(failure) != "decision" or not diagnostic.is_file():
                raise
            # A tool error must prevent route selection. Only the sender can prove why.
            error = json.loads(diagnostic.read_bytes())["error"]
            require(
                error["code"] == "decision_failed"
                and error["location"] == "kinds.write"
                and "status invalid_stream," in error["message"],
                "decision",
            )
        else:
            require(phase != "write", "write")
            preview = json.loads(output)
            require(
                preview["prompt"][0]["text"] == prompt and preview["delivery"] is None, "preview"
            )
            if phase == "read":
                choice = (self.work / "choice.txt").read_text()
                require(preview["evaluation"]["decision"]["choice"] == choice, "decision")
            else:
                require(preview["commandLine"]["args"] == [*mini, "--prompt=<prompt>"], "preview")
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
            require(not (self.work / "denied.txt").exists(), "write")
        else:
            expected = [*mini, "--prompt=" + prompt]
            print("Enter SECOND in Mini, check its reply, then exit Mini normally.", flush=True)
            exited = self.root / "exited"
            exited.unlink(missing_ok=True)
            self.invoke(self.ravel, "start-session", *args, failure="mini", interactive=True)
            require(exited.exists(), "mini")
        require(argv.exists() and json.loads(argv.read_text()) == expected, "arguments")


def raise_os_error(error: OSError) -> None:
    raise error


def conduct(
    box: Sandbox,
    model: str,
    effort: str,
    read: Reader,
    report: dict[str, object],
    *,
    aggregate: bool,
    scope: str,
) -> None:
    service = model.split("/")[0]
    box.verify_paths()
    version = box.invoke(box.oc, "--version", failure="version").strip()
    require(version == "opencode v" + PINS["opencode"], "version")
    report["version"] = version
    report["limitations"] = ["same-job-resume", "in-place-clear"]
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
        account = box.claude_account()
        # Register only the external reference in OpenCode's empty trial database.
        # This method never signs in to Claude. Disable stdin and pin the method.
        # https://github.com/anomalyco/opencode/blob/v2.5.1/packages/core/src/plugin/provider/claude-agent/integration.ts#L12-L27
        box.invoke(
            box.oc,
            "auth",
            "login",
            "claude-agent",
            "--method",
            "claude-login",
            "--standalone",
            failure="connection",
        )
    else:
        account = ("", "")
    print("Private home root:", box.root, flush=True)
    try:
        identity = box.credential(service)
        require(identity[1] == account, "credential")
        if claude:
            box.load_claude_models(model)
        selector = model + ("#" + effort if effort else "")
        require(
            read(
                f"Check {selector}, credit and fallback settings, private sender trace "
                "and usage records before the first request. Enter ready or unknown > "
            ).strip()
            == "ready",
            "unproved",
        )
        require(box.credential(service) == identity, "credential")
        observations: dict[str, dict[str, object]] = {}
        report["observations"] = observations
        (box.work / "choice.txt").write_text(secrets.choice(["amber", "blue"]))
        phases = {
            "full": (*PROMPTS, "delivery"),
            "mini-only": ("dash", "slash", "delivery"),
            "delivery-only": ("delivery",),
        }[scope]
        first_mini = "dash" if "dash" in phases else "delivery"
        for phase in phases:
            if phase == first_mini and claude and effort:
                box.set_claude_mini_effort(effort)
                report["claudeMiniDefaultEffort"] = effort
            marker.unlink(missing_ok=True)
            observations[phase] = {}
            if phase == "delivery":
                # Record the condition even when the operator stops before the audit.
                observations[phase]["firstDelegateWait"] = "session.wait"
            record = box.skill_session(selector) if phase == "delivery" else None
            if record is None:
                try:
                    box.exercise(phase, selector)
                except Failure:
                    if phase in ("read", "write") and (box.root / "decision-error.json").is_file():
                        read("Check decision-error.json and trace before cleanup. Press Enter.")
                    raise
            require(not claude or marker.is_file(), "claude")
            require(box.credential(service) == identity, "credential")
            observe(read, model, effort, phase, observations[phase], aggregate=aggregate)
            if record is not None:
                first_wait = read(
                    "Parent text at the first wait in the sender trace: none, U+200B or unknown > "
                ).strip()
                after_cancel = read(
                    "Parent text after Cancelling in the sender trace: none, U+200B or unknown > "
                ).strip()
                events = delivery.audit(
                    box.root,
                    box.work,
                    record,
                    model,
                    first_wait=first_wait,
                    after_cancel=after_cancel,
                )
                observations[phase]["firstWait"] = first_wait
                observations[phase]["afterCancel"] = after_cancel
                observations[phase]["events"] = dict(Counter(e["event"] for e in events))
                delivery.context(read, events)
                observations[phase]["context"] = "matched"
    finally:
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
        scope = approve(env, model, effort)
        if scope != "full":
            report["scope"] = scope
        aggregate = "OPENCODE_TRIAL_AGGREGATE" in env
        if aggregate:
            report["perRequestBilling"] = "unproved"
        report.update(model=model, effort=effort, service=model.split("/")[0])
        require(simulated or (sys.stdin.isatty() and sys.stdout.isatty()), "terminal")
        with tempfile.TemporaryDirectory(prefix="opencode-home-", dir="/tmp") as d:
            box = Sandbox(Path(d).resolve(), ravel, oc, claude)
            box.use_existing_login(env, model.split("/")[0])
            conduct(box, model, effort, read, report, aggregate=aggregate, scope=scope)
        require(not aggregate and scope == "full", "unproved")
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
    outcome = json.loads(report.read_text())["outcome"]
    if outcome == "signed-out":
        print("Claude Code reports no active login. Check your usual Claude Code profile.")
    elif outcome in {"connection", "status", "credential", "catalog"}:
        print("Could not verify the selected connection. This does not establish login expiry.")
    print(f"OpenCode trial outcome {outcome}. Report at {report}")
    sys.exit(code)
