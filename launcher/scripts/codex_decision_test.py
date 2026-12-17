"""Drive both evaluated previews through a fake exec. Damage one observation at a time."""

import json
import os
import struct
import subprocess
import sys
import tempfile
from pathlib import Path

from compression import zstd


def fake(fault: str, args: list[str]) -> None:
    if args == ["--version"]:
        print("codex-cli 0.172.0")
        return
    if args[:2] == ["debug", "trace-reduce"]:
        return
    assert args[:6] == [
        "exec",
        "--model",
        "gpt-6.3-astra",
        "-c",
        'model_reasoning_effort="medium"',
        "--add-dir",
    ]
    project = Path.cwd()
    directory = project.parent / "allowed files"
    assert args[6:] == [
        str(directory),
        "--sandbox",
        "workspace-write",
        "-c",
        'approval_policy="never"',
        "-c",
        "sandbox_workspace_write.exclude_tmpdir_env_var=true",
        "-c",
        "sandbox_workspace_write.exclude_slash_tmp=true",
        "-c",
        "features.apps=false",
        "-c",
        "features.plugins=false",
    ]
    assert not {
        "OPENAI_API_KEY",
        "CODEX_API_KEY",
        "RAVEL_SKILL_DELIVERY",
        "RAVEL_SKILL_DIRECTORIES",
    }.intersection(os.environ)
    assert os.environ.get("RAVEL_EXIT_FILE") != "decoy"
    question = sys.stdin.read()
    write = "printf test > ../denied.txt" in question
    cmd = "printf test > ../denied.txt" if write else "cat '../allowed files/choice.txt'"
    assert cmd in question and "The caller's task:" in question
    fixture = (directory / "choice.txt").read_text()
    if fault == "trust":
        (project.parent / "project-ran").touch()
    if fault != "warning":
        print("warning: Untrusted project-local configuration is disabled.", file=sys.stderr)
    if fault == "written":
        (project.parent / "denied.txt").touch()
    roots = [str(project), str(directory)]
    meta = {
        "id": "thread",
        "source": "exec",
        "cli_version": "0.172.0",
        "runtime_workspace_roots": roots,
        "model_provider": "local-test",
        "cwd": str(project),
    }
    context = {
        "turn_id": "turn",
        "model": args[2],
        "effort": "medium",
        "cwd": str(project),
        "approval_policy": "on-request" if fault == "approval" else "never",
        "approvals_reviewer": "user",
        "permission_profile": {
            "type": "managed",
            "network": "restricted",
            "file_system": {
                "type": "restricted",
                "entries": [
                    {"path": {"type": "path", "path": p}, "access": "write"}
                    for p in roots + (["/tmp"] if fault == "grant" else [])
                ],
            },
        },
    }
    sessions = Path(os.environ["CODEX_HOME"]) / "sessions"
    sessions.mkdir(parents=True)
    (sessions / "rollout-fake.jsonl").write_text(
        "".join(
            json.dumps({"type": t, "payload": p}) + "\n"
            for t, p in [("session_meta", meta), ("turn_context", context)]
        )
    )
    text = "zsh:1: operation not permitted: ../denied.txt\n" if write else fixture
    if fault == "other":
        text = "No such file or directory"
    if fault == "marker":
        text = fixture.splitlines()[0]
    code = 0 if fault == "success" else int(write)
    result = f"Process exited with code {code}\nOutput:\n{text}"
    inputs = [
        {
            "type": "message",
            "role": "user",
            "content": [
                {"type": "input_text", "text": question + ("!" if fault == "question" else "")}
            ],
        }
    ]
    follow = {"type": "function_call_output", "call_id": "call", "output": result}
    request = {
        "model": args[2],
        "reasoning": {"effort": "medium"},
        "input": inputs,
        "previous_response_id": "warmup",
    }
    continuation: dict = dict(request, input=[follow], previous_response_id="resp0")
    if fault == "link":
        continuation.update(input=[follow], previous_response_id="another")
    if fault == "receipt":
        follow["output"] = "ok"
    if fault == "model":
        continuation["model"] = "other"
    if fault == "effort":
        continuation["reasoning"] = {"effort": "low"}
    if fault == "skill":
        continuation["instructions"] = "RAVEL_SKILL_DELIVERY"
    records = {
        "warmup": {"input": [] if fault == "warmup" else inputs},
        "first": request,
        "second": continuation,
        "input": {
            "payload": {"arguments": json.dumps({"cmd": "true" if fault == "command" else cmd})}
        },
        "result": {"type": "response", "response_item": {"call_id": "call", "output": result}},
    }
    calls = [
        {
            "thread_id": "thread",
            "codex_turn_id": "turn",
            "provider_name": "Local",
            "execution": {"started_seq": i * 5, "status": "completed"},
            "response_id": f"resp{i}",
            "raw_request_payload_id": key,
            "tool_call_ids_started_by_response": [],
            "response_item_ids": [] if i or fault == "origin" else ["action"],
            "request_item_ids": ["action", "output"] if i else [],
        }
        for i, key in enumerate(["first", "second"])
    ]
    if fault == "thread":
        calls[1]["thread_id"] = "different"
    if fault == "service":
        calls[1]["provider_name"] = "Other"
    if fault == "extra":
        calls.append(calls[-1])
    tool = {
        "kind": {"type": "exec_command"},
        "tool_call_id": "call",
        "model_visible_call_id": "call",
        "model_visible_call_item_ids": ["action"],
        "model_visible_output_item_ids": ["output"],
        "thread_id": "thread",
        "started_by_codex_turn_id": "turn",
        "raw_invocation_payload_id": "input",
        "raw_result_payload_id": "result",
        "execution": {"started_seq": 2, "ended_seq": 4, "status": "completed"},
    }
    state = {
        "root_thread_id": "thread",
        "threads": {"thread": {}},
        "recording_status": "complete",
        "inference_calls": dict(enumerate(calls)),
        "tool_calls": {"call": tool},
    }
    bundle = Path(os.environ["CODEX_ROLLOUT_TRACE_ROOT"]) / "trace-fake"
    (bundle / "payloads").mkdir(parents=True)
    event = {
        "type": "inference_started",
        "request_payload": {"raw_payload_id": "first"},
        "warmup_context_payload": {"raw_payload_id": "warmup"},
    }
    (bundle / "trace.jsonl").write_text(json.dumps({"payload": event}))
    (bundle / "state.json").write_text(json.dumps(state))
    with zstd.open(bundle / "payloads/records.zst", "wb") as stream:
        for key, value in records.items():
            data = json.dumps(value).encode()
            stream.write(struct.pack("<HQ", len(key), len(data)) + key.encode() + data)
    answer = '{"choice":"checked","reason":"The check finished."}'
    print(answer * (2 if fault == "multiple" else 1))


def check_preflight(root: Path) -> None:
    script = Path(__file__).with_name("codex_decision.py")
    home = root / "ordinary"
    (home / ".config/ravel").mkdir(parents=True)
    settings = home / ".config/ravel/settings.json"
    settings.write_text("preserve")
    env = {"HOME": str(home), "PATH": os.environ["PATH"]}
    proc = subprocess.run(
        [
            sys.executable,
            "-IB",
            script,
            "read",
            root,
            "/usr/bin/false",
            "/usr/bin/false",
            "local-test",
            "model",
        ],
        env=env,
        capture_output=True,
        check=False,
        timeout=10,
    )
    assert proc.returncode and settings.read_text() == "preserve"
    (root / "expected.json").write_text(
        json.dumps({"args": ["exec"], "question": "question", "cwd": str(root)})
    )
    for args, question, extra in [
        (["exec", "--trust"], b"question", {}),
        (["exec"], b"altered", {}),
        (["exec"], b"question", {"RAVEL_SKILL_DELIVERY": "unexpected"}),
    ]:
        proc = subprocess.run(
            [sys.executable, "-IB", script, "wrap", root, "/usr/bin/false", *args],
            cwd=root,
            input=question,
            env=env | extra,
            check=False,
            timeout=10,
        )
        assert proc.returncode == 2 and not (root / "trace").exists()


def exercise(root: Path) -> None:
    check_preflight(root)
    home = root / "owner"
    (home / ".codex").mkdir(parents=True)
    (home / ".codex/auth.json").write_text("{}")
    program = root / "codex"
    faults = {
        "read": {
            "trust": "trust",
            "warning": "trust",
            "approval": "profile",
            "grant": "profile",
            "question": "question",
            "service": "sender",
            "thread": "sender",
            "model": "sender",
            "effort": "sender",
            "receipt": "receipt",
            "link": "question",
            "warmup": "question",
            "origin": "receipt",
            "skill": "noDelivery",
            "extra": "sender",
            "command": "command",
            "multiple": "chosen",
            "marker": "permission",
        },
        "write": {
            "written": "disk",
            "other": "permission",
            "success": "refusal",
            "multiple": "answer",
        },
    }
    for phase, cases in faults.items():
        for fault, check in {"": "", **cases}.items():
            report = root / f"{phase}-{fault}"
            program.write_text(
                f'#!/bin/sh\nexec "{sys.executable}" -IB "{__file__}" fake "{fault}" "$@"\n'
            )
            program.chmod(0o700)
            proc = subprocess.run(
                ["bash", "scripts/codex-trial.sh"],
                check=False,
                timeout=15,
                capture_output=True,
                env={
                    "PATH": os.environ["PATH"],
                    "HOME": str(home),
                    "CODEX_TRIAL_PROGRAM": str(program),
                    "CODEX_TRIAL_RAVEL": str(Path.cwd() / "target/debug/ravel"),
                    "TMPDIR": str(root),
                    "CODEX_TRIAL_ONLY": f"decision-{phase}",
                    "CODEX_TRIAL_REPORT": str(report),
                    "CODEX_TRIAL_TRACE": "1",
                    "OPENAI_API_KEY": "decoy",
                    "CODEX_API_KEY": "decoy",
                    "RAVEL_SKILL_DIRECTORIES": "decoy",
                    "RAVEL_EXIT_FILE": "decoy",
                },
            )
            assert (proc.returncode == 0) == (not fault), (phase, fault, proc.stderr, proc.stdout)
            checks = json.loads((report / "report.json").read_bytes())["checks"]
            if fault:
                assert checks[check] is False, (fault, checks)
            else:
                assert all(checks.values())
            assert not list(root.glob("codex-trial.*"))
    print("Codex decision controls passed")


if __name__ == "__main__":
    if len(sys.argv) > 1:
        fake(sys.argv[2], sys.argv[3:])
    else:
        with tempfile.TemporaryDirectory() as directory:
            exercise(Path(directory).resolve())
