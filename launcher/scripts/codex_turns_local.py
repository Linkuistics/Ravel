"""Scripted responses for the direct Codex turn trial."""

import json
import re
from pathlib import Path

from codex_turns import PRESSURE, REREAD
from codex_write import payloads


def respond(i: int, compact: bool, request: dict, waits: int) -> list[dict]:
    def say(text: str, phase: str = "final_answer") -> dict:
        return {
            "id": f"msg_{i}",
            "type": "message",
            "role": "assistant",
            "phase": phase,
            "content": [{"type": "output_text", "text": text}],
        }

    def command(code: str) -> dict:
        return {
            "id": f"fc_{i}",
            "type": "custom_tool_call",
            "name": "exec",
            "namespace": "functions",
            "input": code,
            "call_id": f"call_{i}",
            "status": "completed",
        }

    if compact:
        return [
            [say("Copper")],
            [say("Silver", "commentary"), command(PRESSURE)],
            [say("Summary.")],
            [command(REREAD)],
            [say("Gold")],
        ][i]
    # Steering can yield the running cell. Finish it before the next text.
    for entry in reversed(request["input"]):
        if entry["type"] not in ("custom_tool_call_output", "function_call_output"):
            continue
        cell = re.search(r"Script running with cell ID (\d+)", json.dumps(entry))
        if cell:
            return [
                {
                    "id": f"fc_{i}",
                    "type": "function_call",
                    "name": "wait",
                    "namespace": "functions",
                    "call_id": f"call_{i}",
                    "arguments": json.dumps({"cell_id": cell[1], "yield_time_ms": 5000}),
                }
            ]
        break
    slot = i - waits
    if i < 2:
        question = {
            "id": "colour",
            "header": "Colour",
            "question": "Which colour for the wall?" if i else "Which colour for paint-k42?",
            "options": [
                {"label": c, "description": f"Paint it {c.lower()}."} for c in ("Red", "Blue")
            ],
        }
        return [
            {
                "id": f"fc_{i}",
                "type": "function_call",
                "name": "request_user_input",
                "call_id": f"call_{i}",
                "arguments": json.dumps({"questions": [question]}),
            }
        ]
    if slot in (5, 8, 12):
        return [
            say({5: "Birch", 8: "Berry", 12: "Dusk"}[slot], "commentary"),
            command(
                'text(await tools.exec_command({cmd:"sleep 2 && echo ready",yield_time_ms:5000}))'
            ),
        ]
    return [
        say(
            {
                2: "Blue paint-k42 wall-k43 room-k44",
                3: "Done",
                4: "Amber",
                6: "Cedar",
                7: "Apple",
                9: "Plum",
                10: "Cherry",
                11: "Done",
                13: "Night",
                14: "Done",
                15: "Dawn",
                16: "Echo",
                17: "Forest",
            }[slot]
        )
    ]


def check_turns(report: Path, received: list[dict], status: int, compact: bool) -> None:
    run = report / "runs/write"
    result = json.loads((report / "report.json").read_bytes())
    assert result["failed"] == (["reasonRetained"] if compact else ["pendingAdmission"]), result
    assert status == 1
    (bundle,) = (run / "trace").glob("trace-*")
    state = json.loads((bundle / "state.json").read_bytes())
    calls = sorted(state["inference_calls"].values(), key=lambda c: c["execution"]["started_seq"])
    keys = [c["raw_request_payload_id"] for c in calls]
    raw = payloads(bundle, set(keys))
    ordinary = received
    if compact:
        summary = received[2]["input"]
        assert summary[-1]["content"][0]["text"].startswith("You are performing")
        assert " filler" * 4000 in json.dumps(summary)
        assert len(received) == 5
        # Local compaction rebuilds history from user messages and our fixed summary.
        # https://github.com/openai/codex/blob/rust-v0.172.0/codex-rs/core/src/compact.rs#L745-L763
        (prompt,) = [
            m
            for m in received[1]["input"]
            if m.get("role") == "user" and m["content"][0]["text"].startswith("<hook_prompt")
        ]
        assert prompt in summary
        assert all(prompt not in r["input"] for r in received[3:])
        ordinary = received[:2] + received[3:]
    else:
        assert 17 <= len(received) <= 19
        assert all(
            t["execution"]["status"] == "completed"
            for key, t in state["tool_calls"].items()
            if key != "call_0"
        )
    assert ordinary == [raw[key] for key in keys]
    assert not Path(json.loads((run / "plan.json").read_bytes())["cwd"]).exists()
    assert not Path((run / "delivery-path").read_text()).exists()
    assert not list(report.parent.glob("codex-trial.*"))
    print(
        f"Matched {len(ordinary)} ordinary requests. The temporary project and delivery are gone."
    )
