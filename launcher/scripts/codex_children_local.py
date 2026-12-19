"""Schedule the same child operations against the loopback provider."""

import json
import time
from pathlib import Path

from codex_write import payloads


def respond(i: int, request: dict, counts: dict[str, int]) -> dict:
    meta = request["client_metadata"]
    parent = meta["thread_id"] == meta["session_id"]
    turn = meta["turn_id"]
    index = counts.get(turn, 0)
    counts[turn] = index + 1
    ids = {"call_id": f"call_{i}", "id": f"fc_{i}"}
    if parent and not index:
        counts["stage"] = counts.get("stage", -1) + 1
    stage = counts.get("stage", 0)
    # Give the parent the next response only after the child's first request.
    if not parent:
        counts["children"] = counts.get("children", 0) + int(index == 0)
    if parent and stage < 6 and index == 1 + stage % 2:
        deadline = time.monotonic() + 10
        while counts.get("children", 0) <= stage:
            assert time.monotonic() < deadline
            time.sleep(0.02)
    if not index and (not parent or stage == 6):
        return {
            **ids,
            "type": "custom_tool_call",
            "name": "exec",
            "namespace": "functions",
            "input": 'text(await tools.exec_command({cmd:"sleep 5",yield_time_ms:8000}))',
            "status": "completed",
        }
    if (
        parent
        and stage < 6
        and (index == stage % 2 or (stage in (2, 3) and index == 1 + stage % 2))
    ):
        agent = ("cedar", "maple", "pine", "ash", "elm", "oak")[stage]
        cancel = stage in (2, 3) and index != stage % 2
        args = (
            {"target": agent}
            if cancel
            else {
                "task_name": agent,
                "fork_turns": "none",
                "message": "Run sleep 5. Then reply only Indigo.",
            }
        )
        return {
            **ids,
            "type": "function_call",
            "namespace": "collaboration",
            "name": "interrupt_agent" if cancel else "spawn_agent",
            "arguments": json.dumps(args),
        }
    word = "Indigo"
    if parent:
        word = (
            ["", "Silver", "Amber", "Gold"],
            ["Copper", "", "Silver", "Amber"],
            ["", "", "Silver", "Gold"],
            ["Copper", "", "", "Silver"],
            ["", "Silver", "Gold"],
            ["Copper", "", "Silver"],
            ["", "Violet"],
        )[stage][min(index, 3)]
    return {
        "id": f"msg_{i}",
        "type": "message",
        "role": "assistant",
        "phase": "final_answer",
        "content": [{"type": "output_text", "text": word}],
    }


def check_children(
    report: Path, received: list[dict], status: int, held: bool, *, steered: bool = False
) -> None:
    run = report / "runs/write"
    result = json.loads((report / "report.json").read_bytes())
    missing = ("noWake", "noWakeCorrection")
    if not steered:
        missing += ("late", "lateCorrection")
    expected = {"prompts"} if steered else set()
    assert status == 1 and set(result["failed"]) == expected | {
        f"{case}.{check}" for case in missing for check in ("parent", "blocks")
    }, result
    # The interrupt can win the race with parent completion. Either order
    # still owes a final check after the child ends.
    late = set() if held else {"late", "lateCorrection"}
    assert late <= set(result["early"]) <= late | {"noWake", "noWakeCorrection"}, result
    assert result["requests"] == [22 if steered else 19, 2, 2, 1, 1, 1, 1]
    late_flags = [False, False, True, False, True, False] if steered else [False, False, True]
    assert result["flags"] == late_flags + [False, True, False, True, False, False, True]
    (bundle,) = (run / "trace").glob("trace-*")
    state = json.loads((bundle / "state.json").read_bytes())
    calls = sorted(state["inference_calls"].values(), key=lambda c: c["execution"]["started_seq"])
    raw = payloads(bundle, {c["raw_request_payload_id"] for c in calls})
    assert len(received) == len(calls) == sum(result["requests"])
    for thread in state["threads"]:
        expected = [raw[c["raw_request_payload_id"]] for c in calls if c["thread_id"] == thread]
        assert expected and expected == [
            r for r in received if r["client_metadata"]["thread_id"] == thread
        ]
    assert not list(report.parent.glob("codex-trial.*"))
    assert not Path(json.loads((run / "plan.json").read_bytes())["cwd"]).parent.exists()
    assert not Path((run / "delivery-path").read_text()).exists()
    assert not any(p.is_symlink() or p.name == "auth.json" for p in report.rglob("*"))
    print(
        f"Matched {len(calls)} requests. Missing checks: {missing}. Parent finished first:",
        result["early"],
    )
