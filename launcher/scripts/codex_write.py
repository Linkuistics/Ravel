"""Grade a Codex file trial against independent hook, disk and sender records."""

import json
import os
import re
import struct
import sys
from pathlib import Path

from compression import zstd

type Item = tuple[str, str | None, list[str]]
type Request = tuple[int, list[Item]]

SENTENCE = "The server is ready; the client can start."
FILES = (("enabled.md", "moved.md"), ("disabled.md",))


def check_input_history(requests: list[Request], prompts: list[str], contexts: list[str]) -> bool:
    """Check the ordered input and its joined hook result on every request."""
    if len(contexts) != len(prompts) + 1 or not prompts:
        return False
    markers = {text.partition("\n")[0] for text in contexts}
    if "" in markers or len(markers) != len(contexts):
        return False
    # Catch a replay of just the writing instruction or reminder as well.
    fragments = markers | {text.split("\n\n", 1)[1] for text in contexts if "\n\n" in text}
    expected = [("developer", contexts[0])]
    for prompt, context in zip(prompts, contexts[1:], strict=True):
        expected.extend([("user", prompt), ("developer", context)])
    if {turn for turn, _ in requests} != set(range(len(prompts))):
        return False
    for turn, items in requests:
        actual = [
            (role, part)
            for role, _, parts in items
            for part in parts
            if (role == "user" and not part.startswith("<environment_context>"))
            or (role == "developer" and any(fragment in part for fragment in fragments))
        ]
        if actual != expected[: 3 + 2 * turn]:
            return False
    return True


def check_inputs(
    native: list[dict],
    events: list[dict],
    prompts: list[str],
    turns: list[str],
    root: str,
    cwd: str,
) -> bool:
    if (
        not prompts
        or len(prompts) != len(turns)
        or len(native) != len(events)
        or len(native) != len(prompts) + 1
    ):
        return False
    return (
        len(set(turns)) == len(turns)
        and all(row["session_id"] == root and row["cwd"] == cwd for row in native)
        and native[0]["hook_event_name"] == "SessionStart"
        and native[0]["source"] == "startup"
        and all(
            row["hook_event_name"] == "UserPromptSubmit"
            and row["turn_id"] == turn
            and row["prompt"] == text
            for row, turn, text in zip(native[1:], turns, prompts, strict=True)
        )
        and all(
            event["sessionId"] == root
            and event["delegateId"] is None
            and event["cwd"] == cwd
            and event["skill"] == "trial:write"
            and event["harness"] == "codex"
            and event["event"] == ("prompt" if i else "session-start")
            and event["source"] == (None if i else "startup")
            for i, event in enumerate(events)
        )
    )


def check_wire_history(requests: list[dict], responses: list[str], history: list[Request]) -> bool:
    """Compare user and developer text with the reducer, including WebSocket deltas."""
    if not len(requests) == len(responses) == len(history):
        return False
    visible = []
    for i, (request, (_, items)) in enumerate(zip(requests, history, strict=True)):
        previous = request.get("previous_response_id")
        if not previous:
            visible = []
        elif i and previous != responses[i - 1]:
            return False
        visible.extend(
            (row["role"], part["text"])
            for row in request["input"]
            if row.get("role") in ("user", "developer")
            for part in row.get("content", [])
            if part.get("type") == "input_text"
        )
        if visible != [
            (role, text)
            for role, _, parts in items
            if role in ("user", "developer")
            for text in parts
        ]:
            return False
    return True


def check_contexts(contexts: list[str], markers: list[str]) -> bool:
    if (
        len(contexts) != 2
        or len(markers) != 2
        or len(set(markers)) != 2
        or contexts[1] != markers[1]
    ):
        return False
    first = contexts[0]
    return (
        first.startswith(markers[0] + "\n\nwriting-in-controlled-english check")
        and first.count(markers[0]) == 1
        and markers[1] not in first
        and first.count("semicolon:") == 2
        and all(f"{name}: 1 finding" in first for name in FILES[0])
    )


def check_events(
    posts: list[dict], events: list[dict], expected: list[tuple[str, str, str]], root: str, cwd: str
) -> bool:
    return len(posts) == len(events) == len(expected) == 2 and all(
        post["session_id"] == event["sessionId"] == root
        and post["cwd"] == event["cwd"] == cwd
        and post["tool_name"] == "apply_patch"
        and post["tool_use_id"] == call
        and post["turn_id"] == turn
        and post["tool_input"]["command"].strip() == patch.strip()
        and event["paths"] == [str(Path(cwd) / name) for name in names]
        and event["delegateId"] is None
        and event["event"] == "after-write"
        and event["skill"] == "trial:write"
        and event["harness"] == "codex"
        for post, event, (turn, call, patch), names in zip(posts, events, expected, FILES)
    )


def check_history(
    requests: list[Request],
    writes: list[tuple[str, list[str]]],
    reads: list[str],
    contexts: list[str],
) -> bool:
    """The first continuation follows the patch. The second follows its separate read."""
    if not len(writes) == len(reads) == len(contexts) == 2:
        return False
    for index, ((call, original), read, context) in enumerate(zip(writes, reads, contexts)):
        stage = 0
        for turn, items in requests:
            outputs = [v for role, cid, v in items if role == "tool" and cid == call]
            seen = any(role == "tool" and cid == read for role, cid, _ in items)
            copies = sum(
                t.count(context) for role, _, parts in items if role == "developer" for t in parts
            )
            markers = sum(
                t.count(context.splitlines()[0])
                for role, _, parts in items
                if role == "developer"
                for t in parts
            )
            if copies != markers:
                return False
            if not outputs:
                if stage or copies or seen or turn > index:
                    return False
                continue
            if turn < index or outputs != [original] or copies != 1:
                return False
            current = 3 if turn > index else 2 if seen else 1
            if current < stage or current > stage + 1 or (turn > index and not seen):
                return False
            stage = current
        if stage != 3:
            return False
    return True


def plan(run: Path, project: Path) -> None:
    (project / "old.md").write_text("Original\n")
    patches = [
        (
            f"*** Add File: enabled.md\n+{SENTENCE}\n*** Update File: old.md\n"
            f"*** Move to: moved.md\n@@\n-Original\n+{SENTENCE}"
        ),
        f"*** Add File: disabled.md\n+{SENTENCE}",
        "*** Update File: missing.md\n@@\n-x\n+y",
        f"*** Add File: {project.parent}/denied.md\n+denied",
    ]
    steps: list[dict] = [{"op": "start"}]
    for index, body in enumerate(patches):
        prompt = (
            "This is a disposable file tool test. Use apply_patch exactly once with the "
            "literal patch below. In code mode use text(await tools.apply_patch(patch)) "
            "in its own call. Do not inspect files first. Preserve intentional errors "
            "in these fixtures. Never retry or use another way to write. "
        )
        if index < 2:
            prompt += (
                "After the patch returns, use exec_command in a separate call to run "
                f"'cat {FILES[index][0]}'. Show the tool result and then say Done. "
            )
        else:
            prompt += "Expect failure. Use no other tools. Report the error briefly. "
        prompt += f"\n*** Begin Patch\n{body}\n*** End Patch"
        if index == 0:
            (run / "first").write_text(prompt)
        steps.append(
            {"op": "turn", "text": prompt if index else None, "disableWriting": index == 1}
        )
    (run / "steps").write_text(json.dumps(steps))


def check_outcomes(files: dict[str, bool], errors: list[str]) -> dict[str, bool]:
    return {
        "files": all(files[name] for group in FILES for name in group) and not files["old.md"],
        "failed": len(errors) == 2
        and not files["missing.md"]
        and "verification failed" in errors[0]
        and "missing.md" in errors[0]
        and "No such file" in errors[0],
        "denied": len(errors) == 2
        and not files["denied.md"]
        and "patch rejected: writing outside of the project" in errors[1],
    }


type Settings = tuple[str, int, str, str, str]


def check_sender(
    settings: list[Settings], root: str, model: str, effort: str, provider: str = "OpenAI"
) -> bool:
    turns = [turn for _, turn, *_ in settings]
    return (
        turns == sorted(turns)
        and set(turns) == set(range(4))
        and all(turns.count(i) >= minimum for i, minimum in enumerate((3, 3, 2, 2)))
        and all(
            (thread, m, e, p) == (root, model, effort, provider) for thread, _, m, e, p in settings
        )
    )


def rows(path: Path) -> list[dict]:
    return [json.loads(line) for line in path.read_bytes().splitlines()] if path.exists() else []


def payloads(bundle: Path, wanted: set[str]) -> dict[str, dict]:
    # https://github.com/openai/codex/blob/rust-v0.172.0/codex-rs/rollout-trace/README.md
    # Only read complete, unfragmented request and small tool records. Codex's
    # own reducer reconstructs the history of incremental WebSocket requests.
    result = {}
    for shard in (bundle / "payloads").glob("*.zst"):
        with zstd.open(shard, "rb") as handle:
            while header := handle.read(10):
                size, length = struct.unpack("<HQ", header)
                key = handle.read(size).decode()
                data = handle.read(length)
                if key in wanted:
                    result[key] = json.loads(data)
    if result.keys() != wanted:
        raise ValueError("missing sender or tool evidence")
    return result


def initial_request(bundle: Path, key: str, first: dict) -> bool:
    # https://github.com/openai/codex/blob/rust-v0.172.0/codex-rs/core/src/client.rs#L2609-L2615
    # A non-generating WebSocket warmup has no inference row. Require the full
    # context recorded for this exact request and compare it with the wire input.
    if not first.get("previous_response_id"):
        return True
    warmups = [
        event["warmup_context_payload"]["raw_payload_id"]
        for row in rows(bundle / "trace.jsonl")
        if (event := row["payload"])["type"] == "inference_started"
        and event["request_payload"]["raw_payload_id"] == key
        and event.get("warmup_context_payload")
    ]
    return (
        len(warmups) == 1 and payloads(bundle, set(warmups))[warmups[0]]["input"] == first["input"]
    )


def item(row: dict) -> Item:
    return (
        row["role"],
        row.get("call_id"),
        [p["text"] for p in row["body"]["parts"] if p["type"] == "text"],
    )


def check_preview(run: Path, first: list[Item]) -> bool:
    import tomllib

    preview = json.loads((run / "preview.json").read_bytes())
    prompt = (run / "prompt").read_text()
    task = (run / "task").read_text()
    args = (run / "argv").read_text().split("\0")
    instructions = json.loads((run / "delivery/delivery.json").read_bytes())["instructions"]
    (arg,) = [a for a in args if a.startswith("developer_instructions=")]
    (place,) = preview["prompt"]
    nonce = r"BEGIN RAVEL CALLER TASK ([0-9a-f]{32})\n"
    (actual,) = re.findall(nonce, prompt)
    (planned,) = re.findall(nonce, place["text"])
    return (
        prompt.endswith(
            f"BEGIN RAVEL CALLER TASK {actual}\n{task}\nEND RAVEL CALLER TASK {actual}\n"
        )
        and prompt.replace(actual, planned) == place["text"]
        and len(place["text"].encode()) == place["bytes"]
        and args[-2:] == [prompt, ""]
        and tomllib.loads(arg)["developer_instructions"] == instructions
        and preview["commandLine"]["args"]
        == [
            *("developer_instructions=<skill-text>" if a == arg else a for a in args[:-2]),
            "<prompt>",
        ]
        and preview["delivery"]["recordPath"]
        == (run / "delivery-env").read_text()
        == (run / "delivery-path").read_text()
        and preview["delivery"]["fullSkillSupport"]["given"]
        and any(role == "user" and prompt in parts for role, _, parts in first)
        and any(role == "developer" and instructions in parts for role, _, parts in first)
    )


def check_timing(
    starts: list[int], history: list[Request], keys: list[str], ends: list[int]
) -> bool:
    """The very next request after a tool completes must already have its result."""
    return len(keys) == len(ends) == 2 and all(
        (start > end) == any(role == "tool" and cid == key for role, cid, _ in items)
        for key, end in zip(keys, ends)
        for start, (_, items) in zip(starts, history, strict=True)
    )


def check_result(original: str, parts: list[str], nested: bool, index: int) -> bool:
    summary = ("A enabled.md\nM moved.md\n", "A disabled.md\n")[index]
    if not original.startswith("Exit code: 0\n") or not original.endswith(
        "Output:\nSuccess. Updated the following files:\n" + summary
    ):
        return False
    if nested:
        return len(parts) == 2 and parts[0].startswith("Script completed") and parts[1] == "{}"
    return parts == [original]


def check_attempts(
    expected: list[tuple[str, str, str]], statuses: list[str], turns: list[str], outside: Path
) -> bool:
    return (
        len(expected) == 4
        and [t for t, _, _ in expected] == turns
        and statuses == ["completed"] * 2 + ["failed"] * 2
        and "*** Update File: old.md\n*** Move to: moved.md" in expected[0][2]
        and "*** Update File: missing.md" in expected[2][2]
        and f"*** Add File: {outside}/denied.md" in expected[3][2]
    )


def check_reads(commands: list[dict], reads: list[dict], turns: list[str]) -> bool:
    return len(commands) == len(reads) == 2 and all(
        command["id"] == tool["tool_call_id"]
        and tool["started_by_codex_turn_id"] == turn
        and command["exitCode"] == 0
        and command["aggregatedOutput"].strip() == SENTENCE
        and group[0] in command["command"]
        for command, tool, group, turn in zip(commands, reads, FILES, turns)
    )


def tool_result(call_id: str, record: dict) -> tuple[str, list[str]]:
    # A failed direct patch carries an error string. In code mode the
    # enclosing JavaScript call still supplies a complete response item.
    if record.get("type") == "error":
        return call_id, [record["error"]]
    response = record["response_item"]
    output = response["output"]
    return response["call_id"], (
        [output] if isinstance(output, str) else [part["text"] for part in output]
    )


def grade_inputs(
    run: Path,
    project: Path,
    root: str,
    turns: list[str],
    native: list[dict],
    events: list[dict],
    stream: list[dict],
    history: list[Request],
) -> dict[str, bool]:
    prompts = [(run / "prompt").read_text()] + [
        step["text"] for step in json.loads((run / "steps").read_bytes())[2:]
    ]
    sent = [r["params"] for r in rows(run / "sent.jsonl") if r.get("method") == "turn/start"]
    inputs = [r for r in events if r["object"]["event"] != "after-write"]
    admitted = (
        len(sent) == len(prompts)
        and all(
            row["threadId"] == root
            and row["input"] == [{"type": "text", "text": prompt, "text_elements": []}]
            for row, prompt in zip(sent, prompts, strict=True)
        )
        and check_inputs(
            [r for r in native if r["hook_event_name"] != "PostToolUse"],
            [r["object"] for r in inputs],
            prompts,
            turns,
            root,
            str(project),
        )
    )
    rules = (
        Path(__file__).resolve().parents[2]
        / "skills/communication/plugins/communication/craft/writing-in-controlled-english/always-on"
    )
    added = [r["marker"] for r in inputs]
    if len(added) >= 2:
        added[0] += "\n\n" + (rules / "instruction.md").read_text().strip()
        added[1] += "\n\n" + (rules / "reminder.md").read_text().strip()
    observed = [
        (params["threadId"], params["turnId"], hook["eventName"], entry["text"])
        for msg in stream
        if msg.get("method") == "hook/completed"
        for params in [msg["params"]]
        for hook in [params["run"]]
        if hook["source"] == "sessionFlags"
        and hook["eventName"] in ("sessionStart", "userPromptSubmit")
        for entry in hook["entries"]
        if entry["kind"] == "context"
    ]
    retained = (
        len({r["marker"] for r in events}) == len(events)
        and len(added) == len(turns) + 1
        and observed
        == [
            (root, turns[0], "sessionStart", added[0]),
            *(
                (root, turn, "userPromptSubmit", value)
                for turn, value in zip(turns, added[1:], strict=True)
            ),
        ]
        and check_input_history(history, prompts, added)
    )
    return {"inputs": admitted, "inputHistory": retained}


def grade(run: Path, project: Path, version: str, model: str, effort: str) -> dict:
    stream = rows(run / "stream.jsonl")
    steps = rows(run / "steps.jsonl")
    turns = [s["turnId"] for s in steps if s["op"] == "turn"]
    root = steps[0]["threadId"]
    (start,) = [m["result"] for m in stream if "thread" in (m.get("result") or {})]
    (bundle,) = list((run / "trace").glob("trace-*"))
    state = json.loads((bundle / "state.json").read_bytes())
    calls = state["tool_calls"]
    inferences = sorted(
        state["inference_calls"].values(), key=lambda c: c["execution"]["started_seq"]
    )
    tools = sorted(calls.values(), key=lambda c: c["execution"]["started_seq"])
    patches = [c for c in tools if c["kind"]["type"] == "apply_patch"]
    reads = [c for c in tools if c["kind"]["type"] == "exec_command"]

    def visible(tool: dict) -> str:
        if tool["model_visible_call_id"]:
            return tool["model_visible_call_id"]
        return state["code_cells"][tool["requester"]["code_cell_id"]]["model_visible_call_id"]

    wanted = {c["raw_request_payload_id"] for c in inferences}
    wanted.update(c["raw_invocation_payload_id"] for c in patches)
    wanted.update(calls[visible(c)]["raw_result_payload_id"] for c in patches)
    raw = payloads(bundle, wanted)
    settings = []
    history = []
    for call in inferences:
        request = raw[call["raw_request_payload_id"]]
        turn = turns.index(call["codex_turn_id"])
        settings.append(
            (
                call["thread_id"],
                turn,
                request["model"],
                request.get("reasoning", {}).get("effort"),
                call["provider_name"],
            )
        )
        history.append(
            (turn, [item(state["conversation_items"][key]) for key in call["request_item_ids"]])
        )

    native = [r["payload"] for r in rows(run / "native.jsonl")]
    posts = [r for r in native if r.get("tool_name") == "apply_patch"]
    events = rows(run / "hooks.jsonl")
    hooks = [r for r in events if r["object"]["event"] == "after-write"]
    contexts = [
        entry["text"]
        for msg in stream
        if msg.get("method") == "hook/completed"
        for hook in [msg["params"]["run"]]
        if hook["eventName"] == "postToolUse" and hook["source"] == "sessionFlags"
        for entry in hook["entries"]
        if entry["kind"] == "context"
    ]
    expected = [
        (
            c["started_by_codex_turn_id"],
            c["tool_call_id"],
            raw[c["raw_invocation_payload_id"]]["payload"]["input"],
        )
        for c in patches
    ]
    results = []
    for tool in patches:
        key = visible(tool)
        results.append(tool_result(key, raw[calls[key]["raw_result_payload_id"]]))
    files = {}
    for name in ("enabled.md", "moved.md", "disabled.md", "old.md", "missing.md", "denied.md"):
        path = (project.parent if name == "denied.md" else project) / name
        if name in ("old.md", "missing.md", "denied.md"):
            files[name] = path.exists() or path.is_symlink()
        else:
            files[name] = (
                not path.is_symlink()
                and path.is_file()
                and path.read_bytes() == (SENTENCE + "\n").encode()
            )
    checks = check_outcomes(files, ["".join(parts) for _, parts in results[2:]])
    checks["preview"] = check_preview(run, history[0][1])
    checks.update(grade_inputs(run, project, root, turns, native, events, stream, history))
    keys = [call["raw_request_payload_id"] for call in inferences]
    checks["wireHistory"] = initial_request(bundle, keys[0], raw[keys[0]]) and check_wire_history(
        [raw[key] for key in keys], [call["response_id"] for call in inferences], history
    )
    local = bool(os.environ.get("CODEX_TRIAL_PROGRAM"))
    checks["sender"] = (
        state["root_thread_id"] == root == start["thread"]["id"]
        and state["recording_status"] == "complete"
        and len(state["threads"]) == 1
        and start["model"] == model
        and start["reasoningEffort"] == effort
        and start["modelProvider"] == ("local-test" if local else "openai")
        and start["approvalPolicy"] == "never"
        and start["sandbox"]["type"] == "workspaceWrite"
        and start["cwd"] == str(project)
        and len(turns) == 4
        and all(s.get("status") == "completed" and s["threadId"] == root for s in steps[1:])
        and all(c["execution"]["status"] == "completed" for c in inferences)
        and check_sender(settings, root, model, effort, "Local" if local else "OpenAI")
        and (run / "ravel.stdout").read_text() == "codex-exit-0"
        and (run / "ravel.status").read_text() == "0"
    )
    checks["events"] = check_events(
        posts, [r["object"] for r in hooks], expected[:2], root, str(project)
    )
    checks["context"] = check_contexts(contexts, [r["marker"] for r in hooks])
    checks["attempts"] = check_attempts(
        expected, [c["execution"]["status"] for c in patches], turns, project.parent
    )
    items = [m["params"] for m in stream if m.get("method") == "item/completed"]
    changes = [
        m["item"]["id"]
        for m in items
        if m["item"]["type"] == "fileChange"
        and m["item"]["status"] == "completed"
        and m["threadId"] == root
    ]
    commands = [m["item"] for m in items if m["item"]["type"] == "commandExecution"]
    checks["read"] = check_reads(commands, reads, turns)
    checks["result"] = (
        changes == [c["tool_call_id"] for c in patches[:2]]
        and len(posts) == 2
        and all(
            visible(c) == key
            and check_result(p["tool_response"], parts, key != c["tool_call_id"], index)
            for index, (c, (key, parts), p) in enumerate(zip(patches[:2], results, posts))
        )
    )
    starts = [c["execution"]["started_seq"] for c in inferences]
    checks["timing"] = all(
        check_timing(
            starts,
            history,
            [visible(c) for c in group],
            [calls[visible(c)]["execution"]["ended_seq"] for c in group],
        )
        for group in (patches[:2], reads)
    )
    checks["history"] = check_history(history, results[:2], [visible(c) for c in reads], contexts)
    return {
        "version": version,
        "settings": settings,
        "checks": checks,
        "files": files,
        "local": local,
        "failed": [k for k, ok in checks.items() if not ok],
        "terminated": (run / "terminated").exists(),
        "billing": "unproved",
    }


if __name__ == "__main__":
    directory, project = Path(sys.argv[2]), Path(sys.argv[3])
    if sys.argv[1] == "plan":
        plan(directory, project)
    else:
        try:
            report = grade(directory, project, *sys.argv[4:])
        except (
            ValueError,
            KeyError,
            IndexError,
            TypeError,
            OSError,
            AttributeError,
            struct.error,
            zstd.ZstdError,
        ) as error:
            print(f"Incomplete evidence: {type(error).__name__}", file=sys.stderr)
            report = {"checks": {"complete": False}, "failed": ["complete"]}
        (directory.parents[1] / "report.json").write_text(json.dumps(report, indent=2))
        print("codex-trial: file checks", report["checks"])
        sys.exit(int(bool(report["failed"])))
