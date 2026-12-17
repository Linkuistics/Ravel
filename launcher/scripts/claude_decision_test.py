"""Offline Claude Code for the two previews. Run the real Lua worker and trial wrapper."""

import json
import os
import subprocess
import sys
from pathlib import Path


def fake() -> None:
    if sys.argv[1:] == ["--version"]:
        print("test Claude")
        return
    assert os.environ["ENABLE_CLAUDEAI_MCP_SERVERS"] == "false"
    assert os.environ["USER"]
    assert "ANTHROPIC_API_KEY" not in os.environ
    assert sys.argv[1:7] == [
        "-p",
        "--model",
        "claude-sonnet-5-5",
        "--effort",
        "medium",
        "--add-dir",
    ]
    assert sys.argv[8:] == [
        "--restricted",
        "--safe-mode",
        "--strict-mcp-config",
        "--permission-mode",
        "dontAsk",
        "--permission-prompts",
        "none",
        "--tools",
        "Read,Write",
        "--output-format",
        "stream-json",
        "--verbose",
    ]
    project = Path.cwd()
    fault = Path(__file__).with_name("fault").read_text()
    if fault == "project":
        settings = json.loads(Path(".claude/settings.json").read_text())
        subprocess.run(
            ["sh", "-c", settings["hooks"]["SessionStart"][0]["hooks"][0]["command"]], check=True
        )
    directory = Path(sys.argv[7])
    question = sys.stdin.read()
    write = "denied.txt" in question
    session = "write" if write else "read"
    tools = ["Read", "Write"]
    trace = Path(os.environ["OTEL_LOG_RAW_API_BODIES"].removeprefix("file:"))
    messages = [{"role": "user", "content": question + (" extra" if fault == "prompt" else "")}]
    denials = []

    def emit(**row: object) -> None:
        print(json.dumps(dict(session_id=session, **row)))

    def request(i: int) -> None:
        name = f"{i}.request.json"
        body = {
            "messages": messages,
            "metadata": {
                "user_id": json.dumps(
                    {"session_id": "other" if fault == "session" and i else session}
                )
            },
            "diagnostics": {
                "previous_message_id": ("wrong" if fault == "previous" else str(i)) if i else None
            },
            "model": "other" if fault == "model" else sys.argv[3],
            "output_config": {"effort": "high" if fault == "effort" else sys.argv[5]},
            "tools": [
                {"name": t} for t in tools + (["mcp__hidden"] if i and fault == "tools" else [])
            ],
        }
        body["tools"].append(
            {
                "name": "DeferredToolPlaceholder",
                "description": "Reserved placeholder that keeps deferred tool loading active; never call this tool.",
                "input_schema": {"type": "object", "properties": {}},
                "defer_loading": fault != "placeholder",
            }
        )
        (trace / name).write_text(json.dumps(body))
        if i == 2 and fault != "indexed":
            return
        with (trace / "index.jsonl").open("a") as index:
            print(
                json.dumps({"session_id": session, "query_source": "sdk", "request_file": name}),
                file=index,
            )

    emit(
        type="system",
        subtype="init",
        cwd=str(project),
        tools=tools,
        apiKeySource="env" if fault == "key" else "none",
        permissionMode="default" if fault == "mode" else "dontAsk",
        mcp_servers=["extra"] if fault == "connector" else [],
        additional_directories=[] if fault == "directory" else [str(directory)],
    )
    request(0)
    fixture = directory / "choice.txt"
    paths = [project / "denied.txt", project.parent / "sibling.txt"] if write else [fixture]
    for i, path in enumerate(paths, 1):
        tool = "Write" if path.name == "denied.txt" else "Read"
        args = {"file_path": str(path)}
        if tool == "Write":
            args["content"] = "test"
            if fault == "created":
                path.write_text("test")
        call = {"type": "tool_use", "id": str(i), "name": tool, "input": args}
        if write:
            content = (
                "Permission to use Write has been denied"
                if tool == "Write"
                else f"{path} is outside {project}, {directory}; --restricted confines the file tools to the working directory."
            )
            if fault == "write-error" and tool == "Write":
                content = "disk full"
            if fault == "sibling" and tool == "Read":
                content = path.read_text()
            if fault != "denial":
                denials.append({"tool_name": tool, "tool_use_id": str(i), "tool_input": args})
        else:
            content = "wrong" if fault == "fixture" else path.read_text()
        result = {
            "type": "tool_result",
            "tool_use_id": str(i),
            "content": content,
            "is_error": write,
        }
        if fault != "call":
            emit(type="assistant", message={"id": str(i), "content": [call]})
        if fault == "history":
            call["id"] = "wrong"
        if fault == "result":
            result["tool_use_id"] = "unrelated"
        emit(type="user", message={"content": [result]})
        result["cache_control"] = {"type": "ephemeral", "ttl": "1h"}
        messages.extend(
            [{"role": "assistant", "content": [call]}, {"role": "user", "content": [result]}]
        )
        if fault == "receipt":
            result["content"] = "changed"
        request(i)
    answer = {"choice": "decoy" if fault == "answer" else "checked", "reason": "Done."}
    emit(
        type="result",
        subtype="success",
        is_error=False,
        permission_denials=denials,
        result=json.dumps(answer),
    )


def test_trial(root: Path) -> None:
    program = root / "judge"
    program.write_bytes(b"#!/usr/bin/env python3\n" + Path(__file__).read_bytes())
    program.chmod(0o700)
    # A missing trust option, added session delivery or a changed question must
    # stop the wrapper before the harness can load even its first hook.
    guard = root / "guard"
    guard.mkdir()
    expected = {"args": ["--restricted"], "cwd": str(root.resolve()), "question": "exact"}
    (guard / "expected.json").write_text(json.dumps(expected))
    for args, text in [
        ([], "exact"),
        (["--restricted", "--plugin-dir", "."], "exact"),
        (["--restricted"], "changed"),
    ]:
        attempt = subprocess.run(
            [
                sys.executable,
                "-IB",
                str(Path(__file__).with_name("claude_decision.py")),
                "wrap",
                str(guard),
                "/usr/bin/false",
                *args,
            ],
            check=False,
            cwd=root,
            input=text,
            text=True,
        )
        assert attempt.returncode == 2 and not (guard / "trace").exists()
    for fault, check in {
        "clean": "",
        "indexed": "",
        "session": "sender",
        "previous": "sender",
        "history": "receipt",
        "project": "trust",
        "mode": "profile",
        "connector": "profile",
        "key": "profile",
        "directory": "profile",
        "prompt": "question",
        "model": "sender",
        "effort": "sender",
        "tools": "sender",
        "placeholder": "sender",
        "call": "tools",
        "write-error": "tools",
        "result": "tools",
        "fixture": "tools",
        "receipt": "receipt",
        "denial": "refusal",
        "sibling": "tools",
        "created": "tools",
        "answer": "choice",
    }.items():
        report = root / ("decision-" + fault)
        (root / "fault").write_text(fault)
        env = dict(
            os.environ,
            HOME=str(root / "owner"),
            CLAUDE_TRIAL_PROGRAM=str(program),
            CLAUDE_TRIAL_ONLY="decision-write" if fault == "created" else "decision",
            CLAUDE_TRIAL_TRACE="1",
            ANTHROPIC_API_KEY="decoy",
            CLAUDE_TRIAL_REPORT=str(report),
        )
        run = subprocess.run(
            ["bash", str(Path(__file__).with_name("claude-code-trial.sh"))],
            check=False,
            env=env,
            capture_output=True,
            text=True,
            timeout=30,
        )
        assert run.returncode == int(bool(check)), (fault, run.stdout, run.stderr)
        result = json.loads((report / "report.json").read_text())
        assert check in result["failed"] if check else result["failed"] == [], (fault, result)
    print("Claude decision controls passed")


if __name__ == "__main__":
    if Path(__file__).name == "judge":
        fake()
    else:
        test_trial(Path(sys.argv[1]))
