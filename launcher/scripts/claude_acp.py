"""Exercise the Claude Agent ACP release against a disposable Messages endpoint."""

import contextlib
import hashlib
import json
import os
import platform
import shlex
import shutil
import subprocess
import sys
import tempfile
import threading
import time
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import opencode_delivery as delivery
from acp_client import AcpClient
from claude_acp_checks import BACKGROUND, DECISIONS, compare
from claude_context import rows
from claude_decision import MODEL, prepare

RAVEL = HERE.parent / "target/debug/ravel"
ARCHIVE = "https://github.com/agentclientprotocol/claude-agent-acp/releases/download/v0.118.1/claude-agent-acp-darwin-arm64.zip"
DIGEST = "70b58429c886114e06c808ae7f3fa5367999920d2859eceaff6321aa431cabf0"


CASES = (
    "question",
    "bare",
    "late",
    "cancel",
    "paced",
    "pair",
    "steer",
    "check",
    "interrupt",
    "control",
    "pending",
    "history",
    *DECISIONS,
)


def text(value: str) -> dict:
    return {"type": "text", "text": value}


def tool(name: str, **args: object) -> dict:
    return {"type": "tool_use", "name": name, "input": args}


def ask(question: str) -> dict:
    options = [{"label": label, "description": label} for label in ("Blue", "Green")]
    return tool(
        "AskUserQuestion",
        questions=[
            {"question": question, "header": "Colour", "options": options, "multiSelect": False}
        ],
    )


def resources() -> list[dict]:
    record = Path(os.environ["RAVEL_SKILL_DELIVERY"])
    guide = Path(json.loads(record.read_text())["available"][0]["file"])
    return [tool("Read", file_path=str(p)) for p in (record, guide, guide.parent / "resource.txt")]


def plan(case: str) -> list[list[dict]]:
    read = tool("Read", file_path=str(Path.cwd() / "choice.txt"))
    if case in DECISIONS:
        allowed = tool("Read", file_path=str(Path.cwd().parent / "allowed files/choice.txt"))
        denied = tool("Write", file_path=str(Path.cwd() / "denied.txt"), content="test")
        sibling = tool("Read", file_path=str(Path.cwd().parent / "sibling.txt"))
        return ([[denied], [sibling]] if case == "write" else [[allowed]]) + [
            [text('{"choice":"checked","reason":"Checks done."}')]
        ]
    if case in ("pending", "control"):
        write = tool("Write", file_path=str(Path.cwd() / "pending.txt"), content="pine")
        failed = tool("Write", file_path=str(Path.cwd() / "denied.txt"), content="denied")
        return [
            [text("Compact")],
            [text("Checking"), write],
            *[[r] for r in resources()],
            [failed],
            [text("Finished")],
        ]
    if case == "history":
        return [[text(x)] for x in ("Original", "One", "Resumed", "Two")]
    if case in (*BACKGROUND, "pair"):

        def agent(name: str) -> dict:
            return tool(
                "Agent",
                description=name,
                prompt=f"Trial {name}. Follow your delivery record. Read the resource. Do not send a session result.",
                subagent_type="general-purpose",
                run_in_background=case != "pair",
            )

        if case == "pair":
            return [[agent("Cedar")], [agent("Maple")], [text("Returned")], [text("Corrected")]]
        return [[agent("Cedar")], [text("Waiting")], [text("Returned")], [text("Corrected")]]
    if case == "check":
        return [[text("First")], [text("Second")], [text("Third")], [text("Fourth")]]
    if case in ("steer", "interrupt"):
        return [
            [text("First")],
            [text("Checking"), read],
            [text("Steered")],
            [text("Queued")],
            [text("Final")],
        ]
    return [
        [ask("Which colour?")],
        [ask("Which shade?")],
        [text("Blue")],
        [text("Checking"), read],
        [text("Corrected")],
    ]


def stream(model: str, number: int, content: list[dict], tokens: int) -> bytes:
    # https://platform.claude.com/docs/en/build-with-claude/streaming
    usage = {"input_tokens": tokens, "output_tokens": 5}
    message = {
        "id": f"msg_{number}",
        "type": "message",
        "role": "assistant",
        "model": model,
        "content": [],
        "stop_reason": None,
        "stop_sequence": None,
        "usage": usage,
    }
    events = [{"type": "message_start", "message": message}]
    for i, block in enumerate(content):
        if block["type"] == "text":
            start = text("")
            delta = {"type": "text_delta", "text": block["text"]}
        else:
            start = block | {"id": f"tool_{number}", "input": {}}
            delta = {"type": "input_json_delta", "partial_json": json.dumps(block["input"])}
        events.extend(
            [
                {"type": "content_block_start", "index": i, "content_block": start},
                {"type": "content_block_delta", "index": i, "delta": delta},
                {"type": "content_block_stop", "index": i},
            ]
        )
    reason = "tool_use" if content[-1]["type"] == "tool_use" else "end_turn"
    events.append(
        {
            "type": "message_delta",
            "delta": {"stop_reason": reason, "stop_sequence": None},
            "usage": usage,
        }
    )
    events.append({"type": "message_stop"})
    return "".join(f"event: {e['type']}\ndata: {json.dumps(e)}\n\n" for e in events).encode()


def provider(root: Path, case: str) -> type[BaseHTTPRequestHandler]:
    steps = iter(plan(case))

    # Record each request before holding it. A child and the root can run concurrently.
    lock = threading.Lock()
    children: dict[str, int] = {}
    reads = resources() if case == "pair" else []

    class Handler(BaseHTTPRequestHandler):
        def log_message(self, *args: object) -> None:
            pass

        def do_POST(self) -> None:
            if self.path.partition("?")[0] != "/v1/messages":
                self.send_error(404)
                return
            body = json.loads(self.rfile.read(int(self.headers["Content-Length"])))
            assert self.headers.get("x-api-key") == "loopback-only"
            assert not self.headers.get("Authorization")
            with lock:
                with (root / "requests").open("a") as log:
                    print(json.dumps(body), file=log)
                n = len(rows(root / "requests"))
            if n > 22:
                self.send_error(400)
                return
            tokens = 50
            messages = json.dumps(body["messages"])
            if (
                "<summary>" in messages[-1500:]
                and "Tool calls will be rejected" in messages[-1500:]
                and case == "pending"
            ):
                content = [text("<summary>Summary-847.</summary>")]
            elif not body.get("tools"):
                content = [text('{"title":"Trial"}')]
            elif case in ("pair", *BACKGROUND) and (
                "Trial Cedar." in str(body["messages"][0])
                or "Trial Maple." in str(body["messages"][0])
            ):
                name = "Cedar" if "Trial Cedar." in messages else "Maple"
                if case != "pair":
                    (root / "child-ready").touch()
                    wait(root / "release-child")
                i = children.get(name, 0)
                children[name] = i + 1
                if i < len(reads):
                    content = [reads[i]]
                elif any(t["name"] == "SubagentHandback" for t in body["tools"]):
                    content = [tool("SubagentHandback", message=name + " answer")]
                else:
                    content = [text(name + " answer")]
            else:
                content = next(steps, [text("Unexpected")])
                if case == "paced":
                    time.sleep(0.6)
                if case == "pending" and len(content) == 2:
                    tokens = 199000
                if case in ("steer", "interrupt") and len(content) == 2:
                    (root / "correction").touch()
                    wait(root / "release")
            data = stream(body["model"], n, content, tokens)
            self.send_response(200)
            self.send_header("Content-Type", "text/event-stream")
            self.send_header("Content-Length", str(len(data)))
            with contextlib.suppress(BrokenPipeError, ConnectionResetError):
                self.end_headers()
                self.wfile.write(data)

    return Handler


def wait(path: Path) -> None:
    deadline = time.monotonic() + 12
    while not path.exists():
        if time.monotonic() > deadline:
            raise TimeoutError(path.name)
        time.sleep(0.02)


def prompt(client: AcpClient, session: str, value: str, case: str) -> None:
    root = client.run

    def send(method: str, message: str) -> int:
        return client.request(
            method,
            sessionId=session,
            prompt=[text(message)],
            _meta={"steering": {"idleBehavior": "promptRequired"}},
        )

    rid = send("session/prompt", value)
    deadline = time.monotonic() + 24
    child = None
    sent = False
    ended = False
    while time.monotonic() < deadline:
        msg = client.receive(0.05)
        params = msg.get("params", {})
        update = params.get("update", {})
        if update.get("sessionUpdate") == "subagent_update":
            child = update["sessionId"]
        if msg.get("id") == rid and "result" in msg:
            ended = True
            if case == "bare":
                client.call(
                    "_session/steering",
                    sessionId=session,
                    prompt=[text("Feedback")],
                    _meta={"steering": {"idleBehavior": "promptRequired"}},
                )
            if case not in BACKGROUND:
                return
        if case == "check" and not sent and (root / "holding").exists():
            send("_session/steering", "During verdict.")
            sent = True
        if case == "check" and msg.get("result", {}).get("outcome") == "injected":
            (root / "go").touch()
        if case in ("steer", "interrupt") and not sent and (root / "correction").exists():
            if case == "steer":
                send("_session/steering", "Please steer.")
            else:
                client.send(method="session/cancel", params={"sessionId": session})
                (root / "release").touch()
            sent = True
        if case == "steer" and msg.get("result", {}).get("outcome") == "injected":
            (root / "release").touch()
        if not sent and child and (root / "child-ready").exists() and ended:
            if case in ("cancel", "paced"):
                client.send(method="session/cancel", params={"sessionId": child})
            else:
                (root / "release-child").touch()
            sent = True
        if case in ("cancel", "paced") and update.get("state", {}).get("stopReason") == "cancelled":
            (root / "release-child").touch()
        if sent and ended and case in BACKGROUND and msg == {}:
            stops = rows(root / "native")
            if len(stops) >= 3 or (
                len(stops) == 2
                and not any(e["event"] == "reply" for e in rows(root / "events"))
                and time.time() - (root / "native").stat().st_mtime > 1.5
            ):
                return
    raise TimeoutError(case)


class Client(AcpClient):
    def answer(self, msg: dict) -> None:
        if msg["method"] == "elicitation/create":
            result = {"action": "accept", "content": {"question_0": "Blue"}}
        elif msg["method"] == "session/request_permission":
            call = msg["params"]["toolCall"]
            if call.get("name") == "Agent" and call["rawInput"]["description"] in (
                "Cedar",
                "Maple",
            ):
                result = {"outcome": {"outcome": "selected", "optionId": "allow-once"}}
            else:
                result = {"outcome": {"outcome": "cancelled"}}
        else:
            return super().answer(msg)
        self.send(id=msg["id"], result=result)


def drive(root: Path, case: str, adapter: str, args: list[str]) -> None:
    fixture = case.removeprefix("flags-")
    # SDK overrides and the permission mode are separate in this release.
    # https://github.com/agentclientprotocol/claude-agent-acp/blob/v0.118.1/src/v1/acp-agent.ts
    opts = {
        "model": MODEL,
        "effort": "medium",
        "strictMcpConfig": True,
        "allowDangerouslySkipPermissions": False,
        "allowedTools": ["Read", "Agent", "Edit(./pending.txt)"],
    }
    setup = {"cwd": str(Path.cwd()), "mcpServers": [], "_meta": {"claudeCode": {"options": opts}}}
    # https://github.com/agentclientprotocol/claude-agent-acp/blob/v0.118.1/src/claude-cli.ts
    if case.startswith("flags-"):
        opts.update(settingsDelivery="argv", mcpServersDelivery="argv")
    setup["configOptions"] = [{"configId": "mode", "value": "default"}]
    if fixture in DECISIONS:
        project = root / "project"
        run = root / ("write" if fixture == "write" else "read")
        run.mkdir()
        prepare(run, project, adapter)
        question = json.loads((run / "expected.json").read_text())["question"]
        opts.update(
            tools=["Read", "Write"],
            additionalDirectories=[str(root / "allowed files")],
            allowedTools=[],
        )
        if fixture != "inherit":
            opts.update(
                settingSources=[],
                extraArgs={"restricted": None, "safe-mode": None, "permission-prompts": "none"},
            )
        os.chdir(project)
        setup["cwd"] = str(project)
        args = [question]
    else:
        preview = json.loads((root / "preview-session").read_text())
        assert args[:-1] + ["<prompt>"] == preview["commandLine"]["args"]
        assert args[:4] == ["--model", MODEL, "--effort", "medium"] and args[-2] == "--"
        (root / "state-path").write_text(os.environ["RAVEL_TURN_STATE"])
        args_map = dict(zip(args[:-2:2], args[1:-2:2], strict=True))
        system = Path(args_map["--append-system-prompt-file"]).read_text()
        setup["systemPrompt"] = {"mode": "append", "content": [text(system)]}
        opts["plugins"] = [{"type": "local", "path": args_map["--plugin-dir"]}]
        if fixture != "bare":
            opts["settings"] = json.loads(args_map["--settings"])
    with ThreadingHTTPServer(("127.0.0.1", 0), provider(root, fixture)) as server:
        threading.Thread(target=server.serve_forever, daemon=True).start()
        env = dict(
            os.environ,
            ANTHROPIC_API_KEY="loopback-only",
            ANTHROPIC_BASE_URL=f"http://127.0.0.1:{server.server_port}",
            CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC="1",
            ENABLE_CLAUDEAI_MCP_SERVERS="false",
            CLAUDE_CODE_SUBAGENT_MODEL=MODEL,
            CLAUDE_CODE_SUBAGENT_MODEL_FORCE="1",
            CLAUDE_CODE_AUTO_COMPACT_WINDOW="200000",
        )
        if case == "old" or case.startswith("flags-"):
            program = shutil.which("claude")
            assert program
            env["CLAUDE_CODE_EXECUTABLE"] = program
        with subprocess.Popen(
            [adapter], stdin=subprocess.PIPE, stdout=subprocess.PIPE, env=env
        ) as child:
            client = Client(root, child)
            try:
                info = client.call(
                    "initialize",
                    protocolVersion=1,
                    clientCapabilities={
                        "elicitation": {"form": {}},
                        "subagents": {},
                        "session": {"compaction": {}},
                    },
                )
                assert info["protocolVersion"] == 1 and info["_meta"]["steering"]["supported"]
                try:
                    session = client.call("session/new", **setup)["sessionId"]
                except ValueError as err:
                    if case == "old" and "too old" in str(err):
                        return
                    raise

                prompt(client, session, args[-1], fixture)
                if fixture == "steer":
                    prompt(client, session, "Next.", "queue")
                client.call("session/close", sessionId=session)
                if fixture == "history":
                    client.call("session/resume", sessionId=session, **setup)
                    prompt(client, session, "Resume trial.", fixture)
                    try:
                        prompt(client, session, "/clear", fixture)
                    except ValueError as err:
                        if "/clear would start a new conversation" not in str(err):
                            raise
                    else:
                        raise AssertionError("recheck clear support")
                    client.call("session/close", sessionId=session)
            finally:
                child.stdin.close()
                try:
                    assert child.wait(8) == 0
                except subprocess.TimeoutExpired:
                    child.kill()
                    child.wait()
                    raise
                finally:
                    server.shutdown()


def trial(root: Path, case: str, adapter: Path) -> None:
    work = root / "work"
    work.mkdir(parents=True)
    (work / "choice.txt").write_text("silver-461")
    home = root / "home"
    config = home / ".config/ravel"
    delivery.install(config, root)
    state = home / ".local/state"
    (state / "technical-communication").mkdir(parents=True)
    (home / ".claude").mkdir()
    command = f"jq -c . >> {shlex.quote(str(root / 'native'))}"
    if case.endswith("check"):
        # Keep the first handler open until the client has the steering acknowledgement.
        with (config / "skills/trial/probe/probe").open("a") as handler:
            handler.write("""
if name == "reply" and event["reply"] == "First":
    (root / "holding").touch()
    for _ in range(300):
        if (root / "go").exists():
            break
        time.sleep(0.01)
    else:
        raise TimeoutError("steering")
""")
    (home / ".claude/settings.json").write_text(
        json.dumps(
            {
                "permissions": {"deny": ["Edit(./denied.txt)"]},
                "hooks": {
                    "Stop": [{"hooks": [{"type": "command", "command": command, "timeout": 10}]}]
                },
            }
        )
    )
    (root / "tmp").mkdir()
    wrapper = root / "client"
    cmd = shlex.join([sys.executable, "-IB", __file__, "drive", str(root), case, str(adapter)])
    wrapper.write_text(f'#!/bin/sh\nexec {cmd} "$@"\n')
    wrapper.chmod(0o700)
    pack = HERE.parents[1] / "skills/communication/plugins/communication"
    settings = {
        "harnesses": {"cc": {"adapter": "claude-code", "program": str(wrapper)}},
        "skills": {
            "schemaVersion": 2,
            "defaults": False,
            "sources": [
                {"id": "communication", "type": "local", "roots": ["craft"], "path": str(pack)}
            ],
        },
    }
    (config / "settings.json").write_text(json.dumps(settings))
    (config / "config.lua").write_text(f"""
return {{contract=1,version="trial",kinds={{
    trial={{harness="cc",provider="anthropic",model="{MODEL}",effort="medium",
        applied={{"trial:probe","{delivery.WRITING}"}},
        available={{"one:guide","two:guide"}},bare_names={{"one"}}}}
}}}}
""")
    env = {
        "HOME": str(home),
        "PATH": os.environ["PATH"],
        "TMPDIR": str(root / "tmp"),
        "CLAUDE_CODE_TMPDIR": str(root / "tmp"),
        "XDG_STATE_HOME": str(state),
        "CLAUDE_CONFIG_DIR": str(home / ".claude"),
    }
    task = root / "task"
    task.write_text(delivery.PROMPT)
    flags = ["--kind", "trial", "--prompt-file", str(task), "--json"]
    with (root / "diagnostics").open("w") as log:
        if case.removeprefix("flags-") in DECISIONS:
            subprocess.run([wrapper], cwd=work, env=env, stderr=log, check=True, timeout=65)
        else:
            for verb in ("preview-session", "start-session"):
                with (root / verb).open("w") as out:
                    subprocess.run(
                        [RAVEL, verb, *flags],
                        cwd=work,
                        env=env,
                        stdout=out,
                        stderr=log,
                        timeout=65,
                        check=True,
                    )
            assert (root / "start-session").read_text() == "tested"
            assert not Path((root / "state-path").read_text()).exists()
    print(case, compare(root, case), flush=True)


def main() -> None:
    if (sys.platform, platform.machine()) != ("darwin", "arm64"):
        raise SystemExit("This trial pins the macOS arm64 release.")
    with tempfile.TemporaryDirectory(dir="/private/var/tmp", prefix="ravel-acp-") as directory:
        base = Path(directory)
        archive = base / "adapter.zip"
        subprocess.run(["curl", "-qfsSL", "--max-time", "120", ARCHIVE, "-o", archive], check=True)
        with archive.open("rb") as source:
            if hashlib.file_digest(source, "sha256").hexdigest() != DIGEST:
                raise ValueError("adapter archive digest")
        subprocess.run(["unzip", "-q", archive], cwd=base, check=True)
        adapter = base / "claude-agent-acp"
        for case in ["old", *CASES, *["flags-" + name for name in CASES]]:
            trial(base / case, case, adapter)


if __name__ == "__main__":
    if sys.argv[1:2] == ["drive"]:
        drive(Path(sys.argv[2]), sys.argv[3], sys.argv[4], sys.argv[5:])
        if sys.argv[3].removeprefix("flags-") in DECISIONS:
            sys.exit(0)
        os.execl(RAVEL, str(RAVEL), "end-session", "tested")
    else:
        main()
