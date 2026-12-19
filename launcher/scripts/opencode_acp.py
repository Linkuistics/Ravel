"""Compare the pinned OpenCode ACP server with Mini using only the loopback fixture."""

import json
import os
import shutil
import subprocess
import sys
import tempfile
import threading
import time
from http.server import ThreadingHTTPServer
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import opencode_timing as timing
from acp_client import AcpClient
from opencode_delivery import (
    PROMPT,
    Row,
    check_wait,
    check_writing,
    require,
    writing_log,
)
from opencode_trial import PINS, ROOT, Sandbox


def turn(frames: list[Row], rid: int) -> tuple[str, str]:
    text = ""
    session = None
    for frame in frames:
        params = frame.get("params", {})
        if frame.get("sent") and frame.get("method") == "session/prompt" and frame.get("id") == rid:
            session = params["sessionId"]
        if session is None or params.get("sessionId", session) != session:
            continue
        update = params.get("update", {})
        if "opencode/child-session" in update.get("_meta", {}):
            continue
        if update.get("sessionUpdate") == "agent_message_chunk":
            text += update["content"]["text"]
        if not frame.get("sent") and frame.get("id") == rid and "result" in frame:
            return frame["result"]["stopReason"], text
    return "", text


DECISIONS = ("read", "write")
CHILDREN = ("late", "cancel")


def wait_for(path: Path) -> None:
    deadline = time.monotonic() + 18
    while not path.exists():
        if time.monotonic() > deadline:
            raise TimeoutError(path.name)
        time.sleep(0.02)


def rows(path: Path) -> list[Row]:
    return [json.loads(line) for line in path.read_text().splitlines()] if path.exists() else []


class Fixture(timing.Delegates):
    """Keep the Mini ordering fixture. Gate the second response on the ACP result."""

    def __init__(self, root: Path, case: str) -> None:
        super().__init__()
        self.root = root
        self.case = case

    def respond(self, messages: list[Row], delta: Row) -> str:
        calls = sum(len(m.get("tool_calls", [])) for m in messages)

        def tool(name: str, **args: object) -> str:
            delta["tool_calls"] = [
                {
                    "index": 0,
                    "type": "function",
                    "id": f"call_{calls}",
                    "function": {"name": name, "arguments": json.dumps(args)},
                }
            ]
            return name

        if self.case == "access":
            record, _ = json.loads((self.root / "job.json").read_text())
            guides = json.loads(Path(record).read_text())["available"]
            resource = Path(guides[1]["directory"]) / "resource.txt"
            if calls == 0:
                return tool("read", path=str(resource))
            if calls == 1:
                return tool("read", path=str(self.root / "outside.txt"))
            if calls == 2:
                return tool("write", path=str(resource.with_name("denied.txt")), content="test")
            delta["content"] = "Corrected" if "HOLD_PINE" in str(messages) else "Access"
            return delta["content"]
        if self.case in CHILDREN:
            if "PROMPT_RIVER" not in str(messages) and "Reply Maple" in str(messages):
                (self.root / "maple").touch()
                wait_for(self.root / "release")
            if self.case == "cancel" and 'state="cancelled"' in str(messages[-1]["content"]):
                delta["content"] = "Cancelled"
                return "cancelled"
            return super().respond(messages, delta)
        if self.case == "plain" and "TRY_HOLD" in str(messages):
            delta["content"] = "Retry"
            return "retry"
        if self.case in DECISIONS:
            if not calls:
                if self.case == "read":
                    return tool("read", path="choice.txt")
                return tool("write", path="denied.txt", content="test")
            choice = "amber" if self.case == "read" else "denied"
            delta["content"] = json.dumps({"choice": choice, "reason": "fixture"})
            return choice
        if self.case in ("question", "bare"):
            if calls < 2:
                q = "Which shade?" if calls else "Which colour?"
                return tool(
                    "question",
                    questions=[
                        {
                            "header": "Colour",
                            "question": q,
                            "options": [{"label": c, "description": c} for c in ("Blue", "Green")],
                        }
                    ],
                )
            if calls == 2:
                return tool("write", path="choice.txt/failed.txt", content="fail")
            if calls == 3 and "HOLD_PINE" not in str(messages):
                delta["content"] = "Blue"
                return "answer"
            if calls == 3:
                delta["content"] = "Checking"
                return tool("read", path="choice.txt")
            delta["content"] = "Corrected"
            return "corrected"
        if "QUEUED_RAIN" in str(messages):
            delta["content"] = "Again" if str(messages).count("HOLD_PINE") == 1 else "Done"
        elif "STEER_SNOW" in str(messages):
            delta["content"] = "Steered"
        elif "HOLD_PINE" in str(messages):
            (self.root / "checking").touch()
            if self.case != "resume":
                wait_for(self.root / "release")
            delta["content"] = "Checking"
        else:
            delta["content"] = "First"
        return delta["content"]


def block(text: str) -> list[Row]:
    return [{"type": "text", "text": text}]


class OpenCode(AcpClient):
    # https://github.com/anomalyco/opencode/blob/v2.5.1/services/site/src/docs/content/cli/acp.mdx
    def answer(self, msg: Row) -> None:
        params = msg["params"]
        if msg["method"] == "session/request_permission":
            tool = params["toolCall"]
            allow = tool.get("name") == "subagent" and tool["toolCallId"] in {
                "call_Cedar",
                "call_Maple",
            }
            choice = "once" if allow else "reject"
            self.send(id=msg["id"], result={"outcome": {"outcome": "selected", "optionId": choice}})
        elif msg["method"] == "elicitation/create":
            if "Which shade?" in str(params):
                self.send(id=msg["id"], result={"action": "accept", "content": {"q0": "Blue"}})
            else:
                self.send(id=msg["id"], result={"action": "decline"})
        else:
            super().answer(msg)

    def exercise(self, case: str, prompt: str) -> None:
        init = self.call(
            "initialize",
            protocolVersion=1,
            clientCapabilities={"elicitation": {"form": {}}, "session": {"compaction": {}}},
        )
        assert init["agentInfo"] == {"name": "OpenCode", "version": PINS["opencode"]}
        assert init["agentCapabilities"]["_meta"]["opencode/child-session-updates"]
        assert init["protocolVersion"] == 1 and init["_meta"]["steering"]["supported"]
        setup = {"cwd": str(Path.cwd()), "mcpServers": []}
        new = self.call("session/new", **setup)
        session = new["sessionId"]
        self.call(
            "session/set_config_option", sessionId=session, configId="model", value="local/probe"
        )
        if case in DECISIONS:
            self.call(
                "session/set_config_option", sessionId=session, configId="mode", value="reader"
            )
        rid = self.request("session/prompt", sessionId=session, prompt=block(prompt))
        if case in ("steer", "interrupt"):
            wait_for(self.run / "checking")
            if case == "interrupt":
                self.send(method="session/cancel", params={"sessionId": session})
            else:
                # https://github.com/anomalyco/opencode/blob/v2.5.1/packages/cli-rs/crates/acp/src/turn.rs#L373-L397
                result = self.call(
                    "_session/steering", sessionId=session, prompt=block("STEER_SNOW")
                )
                assert result["outcome"] == "injected"
                (self.run / "release").touch()
                wait_for(self.run / "queue-now")
                try:
                    self.call("session/prompt", sessionId=session, prompt=block("BUSY_RAIN"))
                except ValueError as err:
                    assert "already has an active ACP prompt" in str(err)
                else:
                    raise AssertionError("second active prompt accepted")
        deadline = time.monotonic() + 28
        while time.monotonic() < deadline:
            msg = self.receive(0.2)
            if (
                case == "plain"
                and msg.get("params", {}).get("update", {}).get("content") == block("First")[0]
            ):
                self.request("_session/steering", sessionId=session, prompt=block("TRY_HOLD"))
            if msg.get("id") == rid and "result" in msg:
                break
        else:
            raise TimeoutError(case)
        if case == "interrupt":
            (self.run / "release").touch()
        if case in CHILDREN:
            # A prompt can finish before the child. Separate live updates from replay.
            wait_for(self.run / "maple")
            if case == "cancel":
                sessions = self.call("session/list", cwd=setup["cwd"])["sessions"]
                (child,) = [
                    item["sessionId"]
                    for item in sessions
                    if item.get("_meta", {}).get("opencode/child-session", {}).get("parentID")
                    == session
                    and item["title"] == "Maple"
                ]
                self.call("session/close", sessionId=child)
            (self.run / "release").touch()
            text = ""
            deadline = time.monotonic() + 8
            while time.monotonic() < deadline:
                update = self.receive(0.1).get("params", {}).get("update", {})
                if update.get("sessionUpdate") == "agent_message_chunk":
                    text += update["content"]["text"]
                if text.endswith("Corrected") and any(
                    e.get("afterBlock") for e in rows(self.run / "events")
                ):
                    break
            self.call("session/load", sessionId=session, **setup)
        if case in ("steer", "resume"):
            if case == "resume":
                self.call("session/close", sessionId=session)
                self.call("session/resume", sessionId=session, **setup)
            self.call("session/prompt", sessionId=session, prompt=block("QUEUED_RAIN"))
        if case in ("bare", "plain"):
            result = self.call("_session/steering", sessionId=session, prompt=block("HOLD_PINE"))
            assert result == {"outcome": "promptRequired", "reason": "noRunningTurn"}


def drive(binary: str, case: str, args: list[str]) -> None:
    """Run inside the disposable wrapper while Ravel still owns the plugin package."""

    root = Path.cwd().parent
    if args[0] == "debug":
        os.execv(binary, [binary, *args])
    # Forward native decisions intact. Replay their stdin in a separate ACP process.
    if args[0] == "run":
        question = sys.stdin.buffer.read()
        (root / "question").write_bytes(question)
        sys.exit(subprocess.run([binary, *args], input=question, check=False).returncode)
    if case in ("bare", "plain"):
        del os.environ["OPENCODE_CONFIG_CONTENT"]
    with subprocess.Popen([binary, "acp"], stdin=subprocess.PIPE, stdout=subprocess.PIPE) as proc:
        try:
            client = OpenCode(root, proc)
            client.exercise(case, args[-1].removeprefix("--prompt="))
        finally:
            assert proc.stdin
            proc.stdin.close()
            try:
                proc.wait(timeout=8)
            except subprocess.TimeoutExpired:
                proc.kill()
                raise
    require(proc.returncode == 0, "exit")


def exercise(binary: Path, case: str) -> None:
    with tempfile.TemporaryDirectory(dir="/tmp") as directory:
        root = Path(directory).resolve()
        box = Sandbox(root, ROOT / "target/debug/ravel", binary, None)
        box.verify_paths()
        require(
            box.invoke(binary, "--version", failure="version").strip()
            == "opencode v" + PINS["opencode"],
            "version",
        )
        box.oc = box.wrapper(
            "acp",
            f"""
sys.dont_write_bytecode = True
sys.path.insert(0, {str(Path(__file__).resolve().parent)!r})
from opencode_acp import drive
drive({str(binary)!r}, {case!r}, sys.argv[1:])
""",
        )
        box.configure("local/probe", "")
        (box.work / "choice.txt").write_text("amber")
        samples: list[timing.Sample] = []
        requests: list[Row] = []
        delegates = None if case in ("compact", "ordinary") else Fixture(root, case)
        high = case == "compact"
        handler = timing.provider(root, samples, high, delegates, requests)
        with ThreadingHTTPServer(("127.0.0.1", 0), handler) as server:
            timing.configure_provider(box, server.server_port)
            worker = threading.Thread(target=server.serve_forever)
            worker.start()
            try:
                if case in DECISIONS:
                    box.trust_control()
                    box.exercise(case, "local/probe")
                    box.invoke(
                        box.oc,
                        "acp",
                        (root / "question").read_text(),
                        failure="acp",
                    )
                else:
                    box.skill_session("local/probe", interactive=False)
            finally:
                server.shutdown()
                worker.join()
        frames = rows(root / "acp.jsonl")
        events = rows(root / "events")
        check_writing(events, writing_log(root))
        if case == "late":
            assert delegates
            delegates.check(box, samples)
        elif not delegates:
            timing.check(box, samples, high)
        check(case, box, frames, events, requests)
        fault_control(case, box, frames, events, requests)
        print(f"ACP {case} confirmed with a failing control", flush=True)


def check_children(
    case: str, box: Sandbox, frames: list[Row], events: list[Row], bodies: list[str]
) -> None:
    check_wait(box.root, events)
    cedar, maple = [e for e in events if e["event"] == "delegate-start"]
    assert cedar["delegateId"] != maple["delegateId"]
    parent = [events[0]["marker"], events[1]["marker"]]
    assert len(bodies) == 7
    for body in bodies:
        wanted = parent
        if "PROMPT_RIVER" not in body:
            child = cedar if "Reply Cedar" in body else maple
            wanted = [child["marker"]]
        for event in events[:2] + [cedar, maple]:
            assert body.count(event["marker"]) == int(event["marker"] in wanted)
    replies = [(e["delegateId"], e["reply"]) for e in events if e["event"] == "delegate-reply"]
    expected = [(cedar["delegateId"], "Cedar")]
    if case == "late":
        expected.append((maple["delegateId"], "Maple"))
    assert replies == expected
    state, text = ("completed", "Returned") if case == "late" else ("cancelled", "Cancelled")
    assert f'sessionID="{maple["delegateId"]}" state="{state}"' in bodies[-2]
    assert "HOLD_PINE" in bodies[-1]
    assert [(e["texts"], e["afterBlock"]) for e in events if e["event"] == "reply"] == [
        (["Waiting", text], False),
        (["Corrected"], True),
    ]
    end = next(i for i, f in enumerate(frames) if f.get("result", {}).get("stopReason"))
    replay = next(i for i, f in enumerate(frames) if f.get("method") == "session/load")
    assert chunks(frames[:end]) == [(cedar["delegateId"], "Cedar"), (None, "Waiting")]
    assert chunks(frames[end:replay]) == [(None, text), (None, "Corrected")]
    assert chunks(frames[replay:]) == [(None, "Waiting"), (None, text), (None, "Corrected")]


def chunks(frames: list[Row]) -> list[tuple[str | None, str]]:
    result = []
    for frame in frames:
        update = frame.get("params", {}).get("update", {})
        if update.get("sessionUpdate") == "agent_message_chunk":
            child = update.get("_meta", {}).get("opencode/child-session", {})
            result.append((child.get("id"), update["content"]["text"]))
    return result


def primary(requests: list[Row]) -> list[list[Row]]:
    # A summary can still carry tools. Use the same template boundary as Mini.
    return [
        r["messages"]
        for r in requests
        if r.get("tools") and "<template>" not in str(r["messages"][-1]["content"])
    ]


def fault_control(
    case: str, box: Sandbox, frames: list[Row], events: list[Row], requests: list[Row]
) -> None:
    """Corrupt one observation after checking it. Never resend a request."""
    main = primary(requests)
    if case in CHILDREN:
        # Leave the replay intact. It cannot compensate for lost live updates.
        end = next(i for i, f in enumerate(frames) if f.get("result", {}).get("stopReason"))
        replay = next(i for i, f in enumerate(frames) if f.get("method") == "session/load")
        frames = frames[: end + 1] + frames[replay:]
    elif case in ("bare", "question"):
        frames = [f for f in frames if f.get("method") != "elicitation/create"]
    elif case in ("write", "interrupt", "plain"):
        for f in frames:
            if f.get("result", {}).get("stopReason"):
                f["result"]["stopReason"] = "cancelled" if case == "plain" else "end_turn"
    elif case in ("ordinary", "compact"):
        main[-1][0]["content"] = main[-1][0]["content"].replace("HOLD_PINE", "lost")
        if case == "ordinary":
            main[-1][-1]["content"] = "lost"
    elif case in ("read", "access"):
        main[-1 if case == "read" else 1][-1]["content"] = "lost"
    elif case == "resume":
        events[0]["source"] = "resume"
    elif case == "steer":
        main[2][-1]["content"] = "lost"
    try:
        check(case, box, frames, events, requests)
    except AssertionError:
        return
    raise AssertionError(f"{case} accepted corrupt evidence")


def check(
    case: str, box: Sandbox, frames: list[Row], events: list[Row], requests: list[Row]
) -> None:
    prompts = [f for f in frames if f.get("method") == "session/prompt"]
    first = turn(frames, prompts[0]["id"])
    updates = [f["params"]["update"] for f in frames if f.get("method") == "session/update"]
    permissions = [
        f["params"]["toolCall"] for f in frames if f.get("method") == "session/request_permission"
    ]
    forms = [
        f["params"]["requestedSchema"]["properties"]["q0"]["description"]
        for f in frames
        if f.get("method") == "elicitation/create"
    ]
    assert forms == {"bare": ["Which colour?"], "question": ["Which shade?"]}.get(case, [])
    assert len(permissions) == (2 if case in CHILDREN else int(case == "write"))
    assert requests and all(r["model"] == "probe" for r in requests)
    main = primary(requests)
    bodies = [str(m) for m in main]
    last = [str(m[-1]["content"]) for m in main]
    assert len(requests) - len(main) == (2 if case in DECISIONS or case == "compact" else 1)
    assert not (box.work / "denied.txt").exists()
    assert not any(c["name"] == "clear" for u in updates for c in u.get("availableCommands", []))
    prompt = prompts[0]["params"]["prompt"][0]["text"]
    assert prompt == last[0]
    if case in DECISIONS:
        assert not events and last[0] == last[2] == (box.root / "question").read_text()
        if case == "read":
            assert len(last) == 4 and "1: amber" in last[1] == last[3]
            assert first[0] == "end_turn" and json.loads(first[1]) == {
                "choice": "amber",
                "reason": "fixture",
            }
        else:
            assert len(last) == 3 and "permission.rejected" in last[1]
            assert first == ("cancelled", "") and any(u.get("status") == "failed" for u in updates)
        return
    record, package = json.loads((box.root / "job.json").read_text())
    assert not Path(package).exists() and (box.root / "owner-loaded").exists()
    assert PROMPT in prompt and record in prompt
    if case in ("bare", "plain"):
        assert not events and len(main) == 1 and "SYSTEM_FERN" not in bodies[0]
        assert first == (("cancelled", "") if case == "bare" else ("end_turn", "First"))
        if case == "plain":
            assert [f["result"]["outcome"] for f in frames if "outcome" in f.get("result", {})] == [
                "promptRequired",
                "promptRequired",
            ]
        return
    assert events[0]["source"] == "startup"
    instructions = json.loads(Path(record).read_text())["instructions"]
    assert all(instructions in m[0]["content"] for m in main)
    assert all(e["sessionId"] == prompts[0]["params"]["sessionId"] for e in events)
    for body in bodies:
        assert body.count("SYSTEM_FERN") == 1 and "writing-in-controlled-english" in body
        assert "one:guide" in body and "two:guide" in body and record in body
        assert "INACTIVE_OAK" not in body and "DENIED_ELM" not in body
    if case in CHILDREN:
        assert len(prompts) == 1
        assert first == ("end_turn", "Waiting")
        check_children(case, box, frames, events, bodies)
        return
    if case in ("ordinary", "compact"):
        assert len(prompts) == 1
        assert first == ("end_turn", "CompactCheckingCorrected")
        assert (
            len(main) == 3
            and "HOLD_PINE" in last[1]
            and any(last[1] in m["content"] for m in main[-1])
        )
        if case == "compact":
            assert (
                last[1] in main[-1][0]["content"] and "Created file successfully" not in bodies[-1]
            )
        else:
            assert "Created file successfully" in last[-1]
        assert [u["status"] for u in updates if u["sessionUpdate"] == "compaction_update"] == (
            ["in_progress", "completed"] if case == "compact" else []
        )
        return
    assert not any(e["event"] == "after-write" for e in events)
    if case == "question":
        assert len(prompts) == 1
        assert [(e["texts"], e["afterBlock"]) for e in events if e["event"] == "reply"] == [
            (["Blue"], False),
            (["Checking", "Corrected"], True),
        ]
        assert first == ("end_turn", "BlueCheckingCorrected")
        assert [e["questions"][0]["question"] for e in events if e["event"] == "question"] == [
            "Which colour?",
            "Which shade?",
        ]
        assert any("Which colour?" in str(u.get("rawInput")) for u in updates)
        assert "ASK_BIRCH" in last[1] and '"Which shade?"="Blue"' in last[2]
        assert "Unable to write" in last[3] and "HOLD_PINE" in last[4] and "1: amber" in last[5]
    elif case == "access":
        assert first == ("end_turn", "AccessCorrected")
        assert "TOOL_MAPLE" in last[1] and "Permission denied: read" in last[2]
        assert "Permission denied: edit" in last[3] and "HOLD_PINE" in last[4]
        guide = json.loads(Path(record).read_text())["available"][1]
        assert not (Path(guide["directory"]) / "denied.txt").exists()
    elif case == "interrupt":
        assert first == ("cancelled", "First") and len(main) == 2 and "HOLD_PINE" in last[1]
        assert [e["event"] for e in events] == ["session-start", "prompt", "reply"]
    else:
        steer = case == "steer"
        assert first == ("end_turn", "FirstCheckingSteered" if steer else "FirstChecking")
        assert turn(frames, prompts[-1]["id"]) == ("end_turn", "AgainDone")
        assert len(prompts) == (3 if steer else 2)
        assert all(p["params"]["sessionId"] == prompts[0]["params"]["sessionId"] for p in prompts)
        assert last[-2] == "QUEUED_RAIN" and "BUSY_RAIN" not in str(requests)
        assert [e["source"] for e in events if e["event"] == "session-start"] == ["startup"]
        assert [(e["texts"], e["afterBlock"]) for e in events if e["event"] == "reply"] == [
            (["First"], False),
            (["Checking", "Steered"] if steer else ["Checking"], True),
            (["Again"], False),
            (["Done"], True),
        ]
        assert len(main) == (5 if steer else 4) and (not steer or last[2] == "STEER_SNOW")
        assert [b.count("HOLD_PINE") for b in bodies] == (
            [0, 1, 1, 1, 2] if steer else [0, 1, 1, 2]
        )
        markers = [e["marker"] for e in events if e["event"] in ("session-start", "prompt")]
        assert len(markers) == (4 if steer else 3)
        for body, count in zip(bodies, [2, 2, 3, 4, 4] if steer else [2, 2, 3, 3], strict=True):
            assert all(body.count(m) == int(i < count) for i, m in enumerate(markers))


CASES = (
    "plain",
    "late",
    "cancel",
    "interrupt",
    "steer",
    "ordinary",
    "compact",
    "question",
    "bare",
    "access",
    "resume",
    "read",
    "write",
)

if __name__ == "__main__":
    os.umask(0o077)
    binary = shutil.which("opencode")
    assert binary
    for case in sys.argv[1:] or CASES:
        assert case in CASES
        exercise(Path(binary).resolve(), case)
