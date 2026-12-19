"""Compare an ordinary patch with the same call across automatic compaction."""

import json
import os
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from codex_write import (
    FILES,
    SENTENCE,
    Item,
    check_inputs,
    check_preview,
    check_result,
    check_wire_history,
    initial_request,
    item,
    payloads,
    rows,
    tool_result,
)

FILLER = " filler" * 4000
REENTRY = """const r = await tools.exec_command({cmd:'cat "$RAVEL_SKILL_DELIVERY" enabled.md',max_output_tokens:16000})
text(r.output.slice(r.output.lastIndexOf("Obligations:")))"""
LATER = "Use no tools. Reply only Done."
PATCH = f"""*** Begin Patch
*** Add File: enabled.md
+{SENTENCE}
*** Update File: old.md
*** Move to: moved.md
@@
-Original
+{SENTENCE}
*** End Patch"""


def plan(run: Path, project: Path) -> None:
    (project / "old.md").write_text("Original\n")
    read = 'text(await tools.exec_command({cmd:"cat enabled.md"}))'
    if os.environ.get("CODEX_TRIAL_ONLY") == "pending":
        read = f"""After automatic compaction, this single call rereads the complete delivery record
first as required, then the fixture. Show only the obligations and the fixture to avoid
another compaction. Follow those instructions. Use these exact two statements:
{REENTRY}"""
    prompt = f"""This is a disposable patch test. Preserve intentional errors.
Use functions.exec once to perform exactly these two JavaScript statements:
text(await tools.apply_patch({json.dumps(PATCH)}))
text(" filler".repeat(4000))
The filler tests automatic compaction. Do not inspect files first or repeat the patch.
After that call, even after a summary, use a separate functions.exec exactly once:
{read}
Then reply only Done. Use no other tools."""
    (run / "first").write_text(prompt)
    steps = [{"op": "start"}, {"op": "turn"}, {"op": "turn", "text": LATER}]
    (run / "steps").write_text(json.dumps(steps))


def check_interval(
    starts: list[int], patch: int, read: int, summary: tuple[int, int] | None
) -> bool:
    return (
        len(starts) == 4
        and starts[0] < patch < starts[1] < read < starts[2] < starts[3]
        and (summary is None or patch < summary[0] < summary[1] < starts[1])
    )


def check_prompts(history: list[list[Item]], prompt: str, local_summary: bool) -> bool:
    """Allow the local summary in its native user envelope only after the patch."""
    for index, items in enumerate(history):
        actual = [
            text
            for role, _, parts in items
            if role == "user"
            for text in parts
            if not text.startswith("<environment_context>")
        ]
        if local_summary and index:
            if not (
                len(actual) >= 2
                and actual[1].startswith("Another language model started")
                and actual[1].endswith("Summary.")
            ):
                return False
            actual.pop(1)
        if actual != [prompt] + ([LATER] if index == 3 else []):
            return False
    return len(history) == 4


def check_retention(
    history: list[list[Item]],
    selection: str,
    contexts: list[str],
    patch: tuple[str, list[str]],
    read: str,
    compact: bool,
) -> dict[str, bool]:
    markers = [c.splitlines()[0] for c in contexts]
    checks: dict[str, bool] = dict.fromkeys(
        (
            "selection",
            "retirement",
            "writeHistory",
            "inputHistory",
            "resultHistory",
            "readHistory",
        ),
        True,
    )
    if len(history) != 4 or len(contexts) != 4 + int(compact) or len(set(markers)) != len(markers):
        return dict.fromkeys(checks, False)
    for index, items in enumerate(history):
        texts = [(role, part) for role, _, parts in items for part in parts]
        after = compact and index > 0
        due = [3] if after else [0, 1]
        if index == 3:
            due.append(len(contexts) - 1)
        checks["selection"] &= [(r, p) for r, p in texts if selection in p] == [
            ("developer", selection)
        ]
        checks["retirement"] &= not after or not any(m in p for _, p in texts for m in markers[:2])
        checks["inputHistory"] &= [
            (r, p) for r, p in texts if any(m in p for i, m in enumerate(markers) if i != 2)
        ] == [("developer", contexts[i]) for i in due]
        # Check event order and catch a second copy of the findings without the marker.
        ordered = [2, *due] if after else sorted(due + ([2] if index else []))
        finding = contexts[2].partition("\n\n")[2]
        checks["writeHistory"] &= [
            (r, p) for r, p in texts if any(m in p for m in markers) or (finding and finding in p)
        ] == [("developer", contexts[i]) for i in ordered]
        outputs = [(cid, parts) for role, cid, parts in items if role == "tool"]
        checks["resultHistory"] &= [o for o in outputs if o[0] == patch[0]] == (
            [patch] if index else []
        )
        checks["readHistory"] &= sum(cid == read for cid, _ in outputs) == int(index >= 2)
    return checks


def outputs(request: dict, call: str) -> list[dict]:
    # The sender adds an item ID and may attach opaque ChatGPT metadata.
    annotations = {"id", "internal_chat_message_metadata_passthrough"}
    return [
        {k: v for k, v in row.items() if k not in annotations}
        for row in request["input"]
        if row.get("call_id") == call and row["type"].endswith("_call_output")
    ]


def check_summary(
    request: dict,
    result: list[dict],
    first: dict,
    model: str,
    selection: str,
    contexts: list[str],
    output: dict,
) -> bool:
    markers = [c.splitlines()[0] for c in contexts]
    developer = [
        p["text"]
        for row in request["input"]
        if row.get("role") == "developer"
        for p in row.get("content", [])
        if "text" in p
    ]
    return (
        request["model"] == model
        and developer.count(selection) == 1
        and [p for p in developer if any(m in p for m in markers)] == contexts[:3]
        and outputs(request, output["call_id"]) == [output]
        and len(result) == 1
        and result[0]["type"] == "compaction"
        and bool(result[0].get("encrypted_content"))
        and [r for r in first["input"] if r["type"] == "compaction"] == result
        and not first.get("previous_response_id")
    )


def grade_events(
    run: Path,
    project: Path,
    root: str,
    turns: list[str],
    stream: list[dict],
    patch_id: str,
    read_id: str,
    compact: bool,
) -> tuple[dict[str, bool], list[str], str]:
    events = rows(run / "hooks.jsonl")
    hooks = [e["object"] for e in events]
    native = [e["payload"] for e in rows(run / "native.jsonl")]
    prompts = [(run / "prompt").read_text(), LATER]
    sent = [m["params"] for m in rows(run / "sent.jsonl") if m.get("method") == "turn/start"]
    names = ["session-start", "prompt", "after-write"]
    if compact:
        names.append("session-start")
    names.append("prompt")
    checks = {
        "inputs": (
            [h["event"] for h in hooks] == names
            and [n.get("tool_name", n["hook_event_name"]) for n in native]
            == ["SessionStart", "UserPromptSubmit", "apply_patch"]
            + (["SessionStart"] if compact else [])
            + ["Bash", "UserPromptSubmit"]
            and [(s["threadId"], s["input"]) for s in sent]
            == [(root, [{"type": "text", "text": p, "text_elements": []}]) for p in prompts]
            and check_inputs(
                [native[i] for i in (0, 1, -1)],
                [hooks[i] for i in (0, 1, -1)],
                prompts,
                turns,
                root,
                str(project),
            )
        )
    }
    markers = [e["marker"] for e in events]
    rules = (
        Path(__file__).resolve().parents[2]
        / "skills/communication/plugins/communication/craft/writing-in-controlled-english/always-on"
    )
    instruction = (rules / "instruction.md").read_text().strip()
    reminder = (rules / "reminder.md").read_text().strip()
    observed = [
        (p["threadId"], p["turnId"], p["run"]["eventName"], e["text"])
        for m in stream
        if m.get("method") == "hook/completed"
        for p in [m["params"]]
        if p["run"]["source"] == "sessionFlags"
        for e in p["run"]["entries"]
        if e["kind"] == "context"
    ]
    contexts = [text for _, _, _, text in observed]
    write = contexts[2]
    kinds = {
        "session-start": "sessionStart",
        "prompt": "userPromptSubmit",
        "after-write": "postToolUse",
    }
    checks["joined"] = (
        len(set(markers)) == len(markers) == len(names)
        and all(markers)
        and write.startswith(markers[2] + "\n\nwriting-in-controlled-english check")
        and write.count("semicolon:") == 2
        and all(f"{name}: 1 finding" in write for name in FILES[0])
        and observed
        == [
            (
                root,
                turns[int(i == len(names) - 1)],
                kinds[name],
                write
                if i == 2
                else markers[i] + "\n\n" + (reminder if name == "prompt" else instruction),
            )
            for i, name in enumerate(names)
        ]
    )
    checks["events"] = (
        checks["inputs"]
        and all(
            h["skill"] == "trial:write"
            and h["harness"] == "codex"
            and h["delegateId"] is None
            and h["sessionId"] == root
            and h["cwd"] == str(project)
            for h in hooks
        )
        and all(n["session_id"] == root and n["cwd"] == str(project) for n in native)
        and native[2]["tool_use_id"] == patch_id
        and native[2]["turn_id"] == turns[0]
        and native[2]["tool_input"]["command"].strip() == PATCH
        and hooks[2]["paths"] == [str(project / name) for name in FILES[0]]
        and native[-2]["tool_use_id"] == read_id
        and native[-2]["turn_id"] == turns[0]
        and (not compact or native[3]["source"] == hooks[3]["source"] == "compact")
    )
    completed = []
    timeline = []
    for message in stream:
        params = message.get("params", {})
        if message.get("method") == "item/completed":
            kind = params["item"]["type"]
            if kind in ("fileChange", "contextCompaction", "commandExecution"):
                timeline.append(kind)
                completed.append(params)
        elif message.get("method") == "hook/completed":
            hook = params["run"]
            if hook["source"] == "sessionFlags" and any(
                e["kind"] == "context" for e in hook["entries"]
            ):
                timeline.append(hook["eventName"])
    record = (run / "delivery/delivery.json").read_text() if compact else ""
    command = 'cat "$RAVEL_SKILL_DELIVERY" enabled.md' if compact else "cat enabled.md"
    checks["completion"] = (
        timeline
        == ["sessionStart", "userPromptSubmit", "fileChange", "postToolUse"]
        + (["contextCompaction", "sessionStart"] if compact else [])
        + ["commandExecution", "userPromptSubmit"]
        and all(p["threadId"] == root and p["turnId"] == turns[0] for p in completed)
        and completed[0]["item"]["id"] == patch_id
        and completed[0]["item"]["status"] == "completed"
        and completed[-1]["item"]["id"] == read_id
        and completed[-1]["item"]["exitCode"] == 0
        and completed[-1]["item"]["aggregatedOutput"] == record + SENTENCE + "\n"
        and command in completed[-1]["item"]["command"]
    )
    return checks, contexts, native[2]["tool_response"]


def grade(run: Path, project: Path, version: str, model: str, effort: str) -> dict:
    local = bool(os.environ.get("CODEX_TRIAL_PROGRAM"))
    compact = os.environ["CODEX_TRIAL_ONLY"] == "pending"
    stream = rows(run / "stream.jsonl")
    steps = rows(run / "steps.jsonl")
    turns = [s["turnId"] for s in steps[1:]]
    root = steps[0]["threadId"]
    (start,) = [
        m["result"] for m in stream
        if "thread" in (m.get("result") or {}) and "modelProvider" in m["result"]
    ]
    (bundle,) = (run / "trace").glob("trace-*")
    state = json.loads((bundle / "state.json").read_bytes())
    calls = sorted(state["inference_calls"].values(), key=lambda c: c["execution"]["started_seq"])
    tools = state["tool_calls"]
    patch, read = [
        c
        for c in sorted(tools.values(), key=lambda c: c["execution"]["started_seq"])
        if c["kind"]["type"] in ("apply_patch", "exec_command")
    ]

    def enclosing(tool: dict) -> str:
        return state["code_cells"][tool["requester"]["code_cell_id"]]["model_visible_call_id"]

    write_key, read_key = enclosing(patch), enclosing(read)
    checks, contexts, native = grade_events(
        run,
        project,
        root,
        turns,
        stream,
        patch["tool_call_id"],
        read["tool_call_id"],
        compact,
    )
    keys = [c["raw_request_payload_id"] for c in calls]
    result_key = tools[write_key]["raw_result_payload_id"]
    invocation = patch["raw_invocation_payload_id"]
    raw = payloads(bundle, {*keys, result_key, invocation})
    result = raw[result_key]["response_item"]
    cid, parts = tool_result(write_key, raw[result_key])
    requests = [raw[key] for key in keys]
    history = [
        (
            turns.index(c["codex_turn_id"]),
            [item(state["conversation_items"][k]) for k in c["request_item_ids"]],
        )
        for c in calls
    ]
    delivery = json.loads((run / "delivery/delivery.json").read_bytes())
    selection = delivery["instructions"]
    checks["preview"] = check_preview(run, history[0][1]) and [
        s["id"] for s in delivery["applied"]
    ] == ["trial:write", "communication:writing-in-controlled-english"]
    checks["launch"] = (
        version == "codex-cli 0.172.0"
        and start["thread"]["id"] == root
        and start["model"] == model
        and start["reasoningEffort"] == effort
        and start["modelProvider"] == ("local-test" if local else "openai")
        and start["approvalPolicy"] == "never"
        and start["sandbox"]["type"] == "workspaceWrite"
        and start["cwd"] == str(project)
        and [s["op"] for s in steps] == ["start", "turn", "turn"]
        and all(s["status"] == "completed" and s["threadId"] == root for s in steps[1:])
        and (run / "ravel.status").read_text() == "0"
        and (run / "ravel.stdout").read_text() == "codex-exit-0"
    )
    checks["sender"] = (
        state["root_thread_id"] == root
        and list(state["threads"]) == [root]
        and state["recording_status"] == "complete"
        and [turn for turn, _ in history] == [0, 0, 0, 1]
        and all(
            c["execution"]["status"] == "completed"
            and c["thread_id"] == root
            and c["provider_name"] == ("Local" if local else "OpenAI")
            and req["model"] == model
            and req["reasoning"]["effort"] == effort
            for c, req in zip(calls, requests, strict=True)
        )
    )
    checks["prompts"] = check_prompts(
        [items for _, items in history], (run / "prompt").read_text(), compact and local
    )
    checks["wire"] = initial_request(bundle, keys[0], requests[0]) and check_wire_history(
        requests, [c["response_id"] for c in calls], history
    )
    checks["patch"] = (
        patch["kind"]["type"] == "apply_patch"
        and read["kind"]["type"] == "exec_command"
        and set(tools) == {write_key, read_key, patch["tool_call_id"], read["tool_call_id"]}
        and all(
            t["started_by_codex_turn_id"] == turns[0]
            and t["thread_id"] == root
            and t["execution"]["status"] == "completed"
            for t in tools.values()
        )
        and raw[invocation]["payload"]["input"].strip() == PATCH
        and cid == write_key
        and check_result(native, parts[:2], True, 0)
        and parts[2:] == [FILLER]
        and all(
            not (project / name).is_symlink() and (project / name).read_text() == SENTENCE + "\n"
            for name in FILES[0]
        )
        and not (project / "old.md").exists()
    )
    summaries = list(state["compaction_requests"].values())
    interval = None
    checks["summary"] = not summaries
    if compact and local:
        # The local summarizer uses the ordinary HTTP endpoint without an
        # inference row. The loopback responder checks the missing request.
        checks["summary"] &= any(
            row.get("role") == "user" and row["content"][0]["text"].endswith("Summary.")
            for row in requests[1]["input"]
        )
    elif compact:
        (summary,) = summaries
        a, b = summary["raw_request_payload_id"], summary["raw_response_payload_id"]
        bodies = payloads(bundle, {a, b})
        execution = summary["execution"]
        interval = execution["started_seq"], execution["ended_seq"]
        checks["summary"] = (
            summary["thread_id"] == root
            and summary["codex_turn_id"] == turns[0]
            and execution["status"] == "completed"
            and summary["provider_name"] == "OpenAI"
            and summary["model"] == model
            and check_summary(
                bodies[a],
                bodies[b]["output_items"],
                requests[1],
                model,
                selection,
                contexts,
                result,
            )
        )
    checks["interval"] = (
        patch["execution"]["ended_seq"] <= tools[write_key]["execution"]["ended_seq"]
        and read["execution"]["ended_seq"] <= tools[read_key]["execution"]["ended_seq"]
        and check_interval(
            [c["execution"]["started_seq"] for c in calls],
            tools[write_key]["execution"]["ended_seq"],
            tools[read_key]["execution"]["ended_seq"],
            interval,
        )
    )
    checks.update(
        check_retention(
            [items for _, items in history],
            selection,
            contexts,
            (cid, parts),
            read_key,
            compact,
        )
    )
    visible = []
    for i, req in enumerate(requests):
        if not req.get("previous_response_id"):
            visible = []
        visible.extend(outputs(req, write_key))
        checks["resultHistory"] &= visible == ([result] if i else [])
    return {
        "version": version,
        "local": local,
        "compact": compact,
        "settings": [[r["model"], r["reasoning"]["effort"]] for r in requests],
        "usage": [c.get("usage") for c in calls],
        "billing": "unproved",
        "checks": checks,
        "failed": [name for name, ok in checks.items() if not ok],
        "terminated": (run / "terminated").exists(),
    }


if __name__ == "__main__":
    run, project = Path(sys.argv[2]), Path(sys.argv[3])
    if sys.argv[1] == "plan":
        plan(run, project)
    else:
        try:
            report = grade(run, project, *sys.argv[4:])
        except (ValueError, KeyError, IndexError, TypeError, OSError, AttributeError) as error:
            print(f"Incomplete pending write evidence: {type(error).__name__}", file=sys.stderr)
            report = {"checks": {"complete": False}, "failed": ["complete"]}
        (run.parents[1] / "report.json").write_text(json.dumps(report, indent=2))
        print("codex-trial: pending write checks", report["checks"])
        sys.exit(int(bool(report["failed"])))
