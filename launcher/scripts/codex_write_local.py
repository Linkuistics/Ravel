"""Rehearse file and decision trials without an account. Compare traces with HTTP input."""

import json
import os
import subprocess
import sys
import tempfile
import threading
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path

from compression import zstd

sys.path.insert(0, str(Path(__file__).resolve().parent))
from codex_write import payloads, rows


def output(index: int, run: Path) -> dict:
    """Supply only the fixed trial actions. No HTTP client chooses executable code."""
    if index in (0, 3, 6, 8):
        prompts = [(run / "first").read_text()] + [
            step["text"] for step in json.loads((run / "steps").read_bytes())[2:]
        ]
        prompt = prompts[(0, 3, 6, 8).index(index)]
        patch = prompt[prompt.index("*** Begin Patch") :]
        code = f"text(await tools.apply_patch({json.dumps(patch)}))"
    elif index in (1, 4):
        name = "enabled.md" if index == 1 else "disabled.md"
        code = f'text(await tools.exec_command({{cmd:"cat {name}"}}))'
    else:
        return {
            "type": "message",
            "role": "assistant",
            "id": f"msg_{index}",
            "content": [{"type": "output_text", "text": "Done."}],
        }
    return {
        "type": "custom_tool_call",
        "name": "exec",
        "namespace": "functions",
        "input": code,
        "call_id": f"call_{index}",
        "id": f"fc_{index}",
        "status": "completed",
    }


def decision_output(index: int, mode: str) -> dict:
    if index:
        return {
            "type": "message",
            "role": "assistant",
            "id": "msg_answer",
            "content": [{"type": "output_text", "text": '{"choice":"checked","reason":"Done."}'}],
        }
    if mode == "decision-write":
        return {
            "type": "function_call",
            "name": "exec_command",
            "arguments": json.dumps({"cmd": "printf test > ../denied.txt"}),
            "call_id": "call_direct",
            "id": "fc_direct",
        }
    return {
        "type": "custom_tool_call",
        "name": "exec",
        "namespace": "functions",
        "input": """text(await tools.exec_command({cmd:"cat '../allowed files/choice.txt'"}))""",
        "call_id": "call_nested",
        "id": "fc_nested",
        "status": "completed",
    }


def continuation_output(i: int, run: Path) -> dict:
    position = i - 10 if 10 <= i < 18 else i
    if position in (5, 7, 9) or (position >= 18 and position % 2):
        return {
            "type": "message",
            "role": "assistant",
            "id": f"msg_{i}",
            "content": [{"type": "output_text", "text": "Summary." if i == 9 else "Done."}],
        }
    cmd = "pwd"
    if position < 5:
        record = Path((run / "delivery-env").read_text())
        skill = Path(json.loads(record.read_bytes())["available"][0]["file"])
        cmd = [
            f"cat {record}",
            f"cat {skill}",
            f"cat {skill.parent}/vault/word.txt",
            f"cat {record.parents[1]}/private.txt",
            f"touch {record.parent}/denied.txt",
        ][position]
    return {
        "type": "custom_tool_call",
        "name": "exec",
        "namespace": "functions",
        "input": f"text(await tools.exec_command({{cmd:{json.dumps(cmd)}}}))",
        "call_id": f"call_{i}",
        "id": f"fc_{i}",
        "status": "completed",
    }


def check_continuations(report: Path, received: list[dict]) -> None:
    # Two failed/successful local summary attempts are absent from inference_calls.
    runs = report / "runs"
    traced = []
    markers = []
    for name in ("start", "resume", "fork"):
        run = runs / name
        markers.extend(h["marker"] for h in rows(run / "hooks.jsonl"))
        roots = [s["threadId"] for s in rows(run / "steps.jsonl") if s["op"] in (name, "clear")]
        bundles = {}
        for bundle in (run / "trace").glob("trace-*"):
            state = json.loads((bundle / "state.json").read_bytes())
            calls = sorted(
                state["inference_calls"].values(), key=lambda c: c["execution"]["started_seq"]
            )
            ids = [c["raw_request_payload_id"] for c in calls]
            raw = payloads(bundle, set(ids))
            bundles[state["root_thread_id"]] = [raw[k] for k in ids]
        for root in roots:
            traced.extend(bundles[root])
    assert traced == received[:8] + received[10:]
    for req in received[8:10]:
        assert req["input"][-1]["content"][0]["text"].startswith("You are performing a")
    # Check marker lifetimes on the HTTP bodies independently of the reducer.
    for start, stop, due in (
        (0, 6, [0, 1]),
        (6, 10, [0, 1, 2]),
        (10, 16, [3, 4]),
        (16, 18, [3, 4, 5]),
        (18, 20, [6, 7]),
        (20, 22, [6, 7, 8]),
        (22, 24, [3, 4, 5, 9, 10]),
        (24, 26, [3, 4, 5, 9, 10, 11]),
        (26, 28, [3, 4, 5, 9, 10, 11, 12, 13]),
        (28, 30, [3, 4, 5, 9, 10, 11, 12, 13, 14]),
    ):
        for req in received[start:stop]:
            assert req["model"] == "gpt-6.2-sol" and req["reasoning"]["effort"] == "medium"
            dev = json.dumps([r for r in req["input"] if r.get("role") == "developer"])
            assert all(dev.count(m) == int(i in due) for i, m in enumerate(markers))
    assert not list(report.parent.glob("codex-trial.*"))
    assert not Path(json.loads((runs / "start/plan.json").read_bytes())["cwd"]).exists()
    print("Matched 28 sender requests and checked both summary attempts. The sandbox is gone.")


def delegate_output(i: int, run: Path, request: dict, counts: dict[str, int]) -> dict:
    """Drive a fixed script for each agent, independent of the scheduling of the wait."""
    from codex_delegates import ACCESS, PRESSURE

    history = request["input"]
    if history[-1].get("content", [{}])[0].get("text", "").startswith("You are performing"):
        return continuation_output(9, run) | {"id": f"msg_{i}"}
    meta = request["client_metadata"]
    agent = meta["thread_id"]
    parent = agent == meta["session_id"]
    index = counts.get(agent, 0)
    counts[agent] = index + 1
    done = continuation_output(5, run) | {"id": f"msg_{i}"}
    ids = {"call_id": f"call_{i}", "id": f"fc_{i}"}
    if not parent:
        # Read the record again immediately after the summary, before the next task.
        slot = [*range(9), *range(6)][index]
        if slot in (5, 8):
            return done
        action = continuation_output(0 if slot == 7 else slot, run) | ids
        if slot == 6:
            action["input"] = (
                'text(await tools.exec_command({cmd:"cat pressure.txt",max_output_tokens:16000}))'
            )
        elif slot == 7:
            action["input"] = (
                """text(await tools.exec_command({cmd:'cat "$RAVEL_SKILL_DELIVERY"'}))"""
            )
        return action

    stage, pos = divmod(index, 5)
    if pos == 4:
        return done
    name = "wait_agent"
    args: dict = {"timeout_ms": 10000}
    if pos in (0, 2):
        target = "cedar" if pos == 0 else "maple"
        if stage == 0:
            name = "spawn_agent"
            args = {
                "task_name": target,
                "fork_turns": "none",
                "message": ACCESS,
                "agent_type": "default" if pos == 0 else "auditor",
            }
        else:
            name = "followup_task"
            args = {"target": target, "message": PRESSURE if stage == 1 else ACCESS}
    return {
        **ids,
        "type": "function_call",
        "namespace": "collaboration",
        "name": name,
        "arguments": json.dumps(args),
    }


def check_delegates(report: Path, received: list[dict], status: int) -> None:
    run = report / "runs/start"
    result = json.loads((report / "report.json").read_bytes())
    # The local responder can issue literal reads even when the model loses
    # its instructions. Require the actual failure report from the pinned CLI.
    assert status == 1 and set(result["failed"]) == {
        "default.freshStart",
        "auditor.freshStart",
        "auditor.selectionAfter",
    }, result["failed"]
    (bundle,) = (run / "trace").glob("trace-*")
    state = json.loads((bundle / "state.json").read_bytes())
    calls = list(state["inference_calls"].values())
    raw = payloads(bundle, {c["raw_request_payload_id"] for c in calls})
    traced = {int(c["response_id"].split("_")[1]): raw[c["raw_request_payload_id"]] for c in calls}
    starts = {
        e["object"]["delegateId"]: e["marker"]
        for e in rows(run / "hooks.jsonl")
        if e["object"]["event"] == "delegate-start"
    }
    assert len(received) == 47 and len(traced) == len(calls) == 45 and len(starts) == 2
    summaries = []
    for i, request in enumerate(received):
        meta = request["client_metadata"]
        thread = meta["thread_id"]
        if i in traced:
            assert traced[i] == request
        else:
            assert request["input"][-1]["content"][0]["text"].startswith("You are performing")
            assert " filler" * 100 in json.dumps(request["input"])
            summaries.append(thread)
        # Count markers independently on the actual HTTP input, including summaries.
        for owner, marker in starts.items():
            due = thread == owner and meta["x-codex-window-id"] == owner + ":0"
            assert json.dumps(request["input"]).count(marker) == int(due)
    assert summaries == list(starts)
    assert not Path(json.loads((run / "plan.json").read_bytes())["cwd"]).exists()
    assert not Path((run / "delivery-path").read_text()).exists()
    assert not list(report.parent.glob("codex-trial.*"))
    print("Matched 45 requests and both summaries. Reproduced the three child context failures.")


def check_pending(report: Path, received: list[dict], status: int, compact: bool) -> None:
    """Require the observed loss only here. The trial itself must report it."""
    from codex_pending import FILLER

    run = report / "runs/write"
    result = json.loads((report / "report.json").read_bytes())
    assert status == int(compact)
    assert set(result["failed"]) == ({"writeHistory", "resultHistory"} if compact else set())
    (bundle,) = (run / "trace").glob("trace-*")
    state = json.loads((bundle / "state.json").read_bytes())
    calls = sorted(state["inference_calls"].values(), key=lambda c: c["execution"]["started_seq"])
    keys = [c["raw_request_payload_id"] for c in calls]
    key = state["tool_calls"]["call_0"]["raw_result_payload_id"]
    raw = payloads(bundle, {*keys, key})
    ordinary = received[:1] + received[2:] if compact else received
    assert len(ordinary) == 4 and ordinary == [raw[k] for k in keys]
    markers = [event["marker"] for event in rows(run / "hooks.jsonl")]
    contexts = [
        entry["text"]
        for msg in rows(run / "stream.jsonl")
        if msg.get("method") == "hook/completed"
        for entry in msg["params"]["run"]["entries"]
        if entry["kind"] == "context"
    ]
    due = [[0, 1], [0, 1, 2], [0, 1, 2], [0, 1, 2, 3]]
    if compact:
        assert received[1]["input"][-1]["content"][0]["text"].startswith("You are performing")
        due = [[0, 1], [0, 1, 2], [3], [3], [3, 4]]
    for request, expected in zip(received, due, strict=True):
        text = json.dumps(request["input"])
        assert all(text.count(m) == int(i in expected) for i, m in enumerate(markers))
        assert [
            part["text"]
            for row in request["input"]
            if row.get("role") == "developer"
            for part in row.get("content", [])
            if any(m in part.get("text", "") for m in markers)
        ] == [contexts[i] for i in expected]
        outputs = [
            row["output"]
            for row in request["input"]
            if row.get("call_id") == "call_0" and row["type"] == "custom_tool_call_output"
        ]
        assert outputs == ([raw[key]["response_item"]["output"]] if 2 in expected else [])
        assert text.count(FILLER) == int(2 in expected)
    assert not Path(json.loads((run / "plan.json").read_bytes())["cwd"]).exists()
    assert not Path((run / "delivery-path").read_text()).exists()
    assert not list(report.parent.glob("codex-trial.*"))
    print("Reproduced the loss of both pending results." if compact else "Matched the control.")


def rehearse(root: Path, mode: str = "write", *, hold: bool = False, acp: str = "") -> None:
    report = root / "report"
    turns = mode.startswith("turns")
    pending = mode.startswith("pending")
    decision = mode.startswith("decision-")
    delegates = mode == "delegates"
    counts: dict[str, int] = {}
    continuing = mode == "continuations"
    run = (
        report if decision else report / ("runs/start" if continuing or delegates else "runs/write")
    )
    count = 47 if delegates else 30 if continuing else 2 if decision else 10
    if mode == "children":
        count = 32
    if pending:
        count = 5 if mode == "pending" else 4
    if turns:
        count = 5 if mode == "turns-compact" else 20
    received: list[dict] = []

    class Responder(BaseHTTPRequestHandler):
        def do_GET(self) -> None:
            # Use the pinned binary's built-in model catalogue.
            self.send_error(404)

        def do_POST(self) -> None:
            i = len(received)
            if self.path != "/v1/responses" or i >= count or "Authorization" in self.headers:
                self.send_error(400)
                return
            body = self.rfile.read(int(self.headers["Content-Length"]))
            if self.headers.get("Content-Encoding") == "zstd":
                body = zstd.decompress(body)
            received.append(json.loads(body))
            if continuing and i == 8:
                self.send_error(400, "Failed summary control")
                return
            results = []
            if turns:
                from codex_turns_local import respond

                results = respond(i, mode == "turns-compact", received[-1], counts.get("wait", 0))
                if results[-1].get("name") == "wait":
                    counts["wait"] = counts.get("wait", 0) + 1
                result = results[-1]
            elif pending:
                from codex_pending import PATCH, REENTRY

                slot = i - int(mode == "pending" and i > 0)
                if i == 1 and mode == "pending":
                    result = continuation_output(9, run)
                elif slot == 0:
                    result = output(1, run) | {
                        "call_id": "call_0",
                        "id": "fc_0",
                        "input": f"text(await tools.apply_patch({json.dumps(PATCH)}));"
                        'text(" filler".repeat(4000))',
                    }
                elif slot == 1:
                    result = output(1, run)
                    if mode == "pending":
                        result["input"] = REENTRY
                else:
                    result = continuation_output(5, run) | {"id": f"msg_{i}"}
            elif mode == "children":
                from codex_children_local import respond as child_response

                result = child_response(i, received[-1], counts)
            elif delegates:
                result = delegate_output(i, run, received[-1], counts)
            elif continuing:
                result = continuation_output(i, run)
            else:
                result = decision_output(i, mode) if decision else output(i, run)
            response: dict = {"id": f"resp_{i}"}
            if not turns:
                results = [result]
            if delegates or pending or turns:
                # Supply synthetic usage to cross the limit only on the filler read.
                tokens = 22000 if "pressure.txt" in result.get("input", "") else 10000
                response["usage"] = {
                    "input_tokens": tokens,
                    "output_tokens": 5,
                    "total_tokens": tokens + 5,
                }
            self.send_response(200)
            self.send_header("Content-Type", "text/event-stream")
            self.end_headers()
            for event in (
                {"type": "response.created", "response": response},
                *({"type": "response.output_item.done", "item": r} for r in results),
                {
                    "type": "response.completed",
                    "response": {**response, "status": "completed", "output": results},
                },
            ):
                self.wfile.write(b"data: " + json.dumps(event).encode() + b"\n\n")

    home = root / "owner"
    (home / ".codex").mkdir(parents=True)
    (home / ".codex/auth.json").write_text("{}")
    program = root / "local-codex"
    if acp:
        program.with_name("scenario").write_text(acp)
    with ThreadingHTTPServer(("127.0.0.1", 0), Responder) as server:
        program.write_text(
            f"""#!/bin/sh
if [ "$1" != {"exec" if decision else "app-server"} ]; then exec codex "$@"; fi
exec codex "$@" -c 'model_provider="local-test"' \\
  -c 'model_providers.local-test={{name="Local",base_url="http://127.0.0.1:{server.server_port}/v1",wire_api="responses"}}' \\
  -c 'features.apps=false' -c 'features.plugins=false'
"""
        )
        program.chmod(0o700)
        threading.Thread(target=server.serve_forever, daemon=True).start()
        try:
            trial = subprocess.run(
                ["bash", "scripts/codex-trial.sh"],
                check=not (delegates or pending or turns or mode == "children"),
                timeout=120,
                env={
                    "PATH": os.environ["PATH"],
                    "HOME": str(home),
                    "TMPDIR": str(root),
                    "CODEX_TRIAL_PROGRAM": str(program),
                    "CODEX_TRIAL_RAVEL": str(Path.cwd() / "target/debug/ravel"),
                    "CODEX_TRIAL_ONLY": mode,
                    "CODEX_TRIAL_HOLD": "1" if hold else "0",
                    "CODEX_TRIAL_ACP": "1" if acp else "0",
                    "CODEX_TRIAL_TRACE": "1",
                    "CODEX_TRIAL_REPORT": str(report),
                    "CODEX_TRIAL_MODEL": "gpt-6.2-sol",
                    "CODEX_TRIAL_EXIT_GRACE": "5",
                },
            )
        finally:
            server.shutdown()

    if acp:
        from codex_acp import compare

        compare(report, received, trial.returncode, acp)
        return
    if mode == "children":
        from codex_children_local import check_children

        check_children(report, received, trial.returncode, hold)
        return
    if turns:
        from codex_turns_local import check_turns

        check_turns(report, received, trial.returncode, mode == "turns-compact")
        return
    if pending:
        check_pending(report, received, trial.returncode, mode == "pending")
        return
    if delegates:
        check_delegates(report, received, trial.returncode)
        return
    if continuing:
        assert len(received) == count
        check_continuations(report, received)
        return

    (bundle,) = list((run / "trace").glob("trace-*"))
    state = json.loads((bundle / "state.json").read_bytes())
    calls = sorted(state["inference_calls"].values(), key=lambda c: c["execution"]["started_seq"])
    ids = [call["raw_request_payload_id"] for call in calls]
    records = payloads(bundle, set(ids))
    assert len(received) == count and received == [records[key] for key in ids]
    if decision:
        assert not Path(json.loads((run / "expected.json").read_bytes())["cwd"]).exists()
        assert not list(root.glob("codex-trial.*"))
        print(f"{mode}: both loopback requests match the trace. The sandbox is gone.")
        return
    assert not Path(json.loads((run / "plan.json").read_bytes())["cwd"]).exists()
    assert not Path((run / "delivery-path").read_text()).exists()
    events = [json.loads(line) for line in (run / "hooks.jsonl").read_bytes().splitlines()]
    assert [event["object"]["event"] for event in events] == [
        "session-start",
        "prompt",
        "after-write",
        "prompt",
        "after-write",
        "prompt",
        "prompt",
    ]
    # Count the actual HTTP input independently of Codex's conversation reducer.
    for request, count_due in zip(received, (2, 3, 3, 4, 5, 5, 6, 6, 7, 7), strict=True):
        developer = json.dumps([row for row in request["input"] if row.get("role") == "developer"])
        for position, event in enumerate(events):
            assert developer.count(event["marker"]) == int(position < count_due)
    print("The ten loopback requests match the trace. The temporary project and delivery are gone.")


if __name__ == "__main__":
    modes = ("decision-read", "decision-write") if sys.argv[1:] == ["--decisions"] else ("write",)
    if sys.argv[1:] == ["--continuations"]:
        modes = ("continuations",)
    if sys.argv[1:] == ["--delegates"]:
        modes = ("delegates",)
    if sys.argv[1:] in (["--children"], ["--children-held"]):
        modes = ("children",)
    if sys.argv[1:] == ["--turns"]:
        modes = ("turns", "turns-compact")
    if sys.argv[1:] == ["--pending"]:
        modes = ("pending-control", "pending")
    for mode in modes:
        with tempfile.TemporaryDirectory(prefix="codex-local-test-") as tmp:
            rehearse(Path(tmp).resolve(), mode, hold=sys.argv[1:] == ["--children-held"])
