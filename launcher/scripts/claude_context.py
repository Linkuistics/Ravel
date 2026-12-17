"""Check the private sender history separately from the native events and replies."""

import json
import re
import sys
from pathlib import Path


def rows(path: Path) -> list[dict]:
    return [json.loads(line) for line in path.read_bytes().splitlines()] if path.exists() else []


def markers(messages: list[dict]) -> list[str]:
    return re.findall(
        r"event-[0-9a-f]{24}",
        "\n".join(
            text for message in messages if message["role"] == "system" for text in texts(message)
        ),
    )


def texts(message: dict) -> list[str]:
    content = message["content"]
    if isinstance(content, str):
        return [content]
    return [block["text"] for block in content if block["type"] == "text"]


def preview(run: Path) -> bool:
    return (
        positional_preview(run)
        and rows(run / "input.jsonl")[0]["message"]["content"] == (run / "prompt").read_text()
    )


def positional_preview(run: Path) -> bool:
    plan = json.loads((run / "preview.json").read_bytes())
    prompt = (run / "prompt").read_text()
    task = (run / "task").read_text()
    args = (run / "argv").read_text().split("\0")
    (place,) = plan["prompt"]
    rendered = place["text"]
    nonce = r"BEGIN RAVEL CALLER TASK ([0-9a-f]{32})\n"
    actual = re.findall(nonce, prompt)
    expected = re.findall(nonce, rendered)
    return (
        len(actual) == len(expected) == 1
        and actual != expected
        and prompt.endswith(
            f"BEGIN RAVEL CALLER TASK {actual[0]}\n{task}\nEND RAVEL CALLER TASK {actual[0]}\n"
        )
        and prompt.replace(actual[0], expected[0]) == rendered
        and len(rendered.encode()) == place["bytes"]
        and plan["commandLine"]["args"] == [*args[:-2], "<prompt>"]
        and args[-2:] == [prompt, ""]
        and plan["delivery"]["recordPath"]
        == (run / "delivery-path").read_text()
        == (run / "delivery-env").read_text()
    )


def retained(messages: list[dict], expected: list[str], contexts: dict[str, str]) -> bool:
    """A quotation in a summary, a tool result or an answer is not hook context."""
    system = [t for m in messages if m["role"] == "system" for t in texts(m)]
    return markers(messages) == expected and all(
        marker in contexts and sum(t.count(contexts[marker]) for t in system) == 1
        for marker in expected
    )


def blocks(messages: list[dict], role: str, kind: str) -> list[dict]:
    return [
        block
        for message in messages
        if message["role"] == role and isinstance(message["content"], list)
        for block in message["content"]
        if block["type"] == kind
    ]


def access(
    messages: list[dict], project: Path, expected: dict[tuple[str, str], str | None]
) -> bool:
    calls = blocks(messages, "assistant", "tool_use")
    results = blocks(messages, "user", "tool_result")
    seen = set()
    for call in calls:
        if call["name"] not in ("Read", "Write"):
            continue
        key = (call["name"], str(project / call["input"]["file_path"]))
        if key not in expected:
            return False
        replies = [r for r in results if r["tool_use_id"] == call["id"]]
        if len(replies) != 1:
            return False
        reply = replies[0]
        content = expected[key]
        if content is None:
            if not reply.get("is_error") or "denied" not in reply["content"].lower():
                return False
        elif reply.get("is_error") or content not in reply["content"]:
            return False
        seen.add(key)
    return seen == set(expected)


def requests(run: Path, stream: list[dict]) -> dict[str, list[dict]]:
    """Bind each sender file to a stream turn or a particular child, before reading markers."""
    trace = run / "trace"
    index = rows(trace / "index.jsonl")
    files = [Path(r["request_file"]).name for r in index]
    if not files or sorted(files) != sorted(p.name for p in trace.glob("*.request.json")):
        raise ValueError("Incomplete sender index")
    starts = [int(line.split()[1]) for line in (run / "turns.txt").read_text().splitlines()]
    stages = (
        ["startup", "team", "compact", "summary", "clear-command", "clear"]
        if run.name == "history"
        else [run.name]
    )
    if len(starts) != len(stages):
        raise ValueError("Missing stream turn")
    unmatched = {}
    for stage, start, end in zip(stages, starts, [*starts[1:], len(stream)]):
        for row in stream[start:end]:
            if row["type"] == "assistant":
                unmatched[row["request_id"], row["message"]["id"]] = row.get("agent_id") or stage

    groups: dict[str, list[dict]] = {}
    previous = {}
    for entry, name in zip(index, files):
        data = json.loads((trace / name).read_bytes())
        source = entry["query_source"]
        stage = unmatched.pop((entry["request_id"], entry["message_id"]), None)
        if source == "compact":
            stage = "compact"
        elif source == "agent:builtin:general-purpose":
            # The stream omits the final child text. Its request follows a known child response.
            prior = previous.get(data["diagnostics"].get("previous_message_id"))
            if not stage:
                stage = prior
            if not stage or stage in stages or (stage in groups and prior != stage):
                raise ValueError("Unidentified child")
        elif source != "sdk" or stage not in stages or stage == "compact":
            raise ValueError("Unexpected source or unidentified parent")
        if (
            data["model"] != "claude-sonnet-5-5"
            or data["output_config"]["effort"] != "medium"
            or json.loads(data["metadata"]["user_id"])["session_id"] != entry["session_id"]
            or entry["message_id"] in previous
        ):
            raise ValueError("Unexpected sender identity, model or effort")
        response = json.loads((trace / Path(entry["response_file"]).name).read_bytes())
        if response["id"] != entry["message_id"] or response["model"] != data["model"]:
            raise ValueError("Mismatched response")
        data["answer"] = "\n".join(texts(response))
        data["response"] = response
        previous[entry["message_id"]] = stage
        groups.setdefault(stage, []).append(data)
    if unmatched:
        raise ValueError("Missing sender request")
    return groups


def hook_contexts(stream: list[dict]) -> dict[str, str]:
    contexts = {}
    for r in stream:
        if r.get("subtype") == "hook_response" and r.get("stdout"):
            out = json.loads(r["stdout"]).get("hookSpecificOutput", {})
            if context := out.get("additionalContext"):
                if out["hookEventName"] != r["hook_event"]:
                    raise ValueError("Wrong native event")
                (marker,) = re.findall(r"event-[a-f0-9]{24}", context)
                if marker in contexts:
                    raise ValueError("Repeated handler result")
                contexts[marker] = context
    return contexts


def writing_contexts(
    contexts: dict[str, str],
    sessions: list[dict],
    prompts: list[dict],
    children: list[dict],
    record: str,
) -> bool:
    instruction = (
        Path(__file__).resolve().parents[2]
        / "skills/communication/plugins/communication/craft/writing-in-controlled-english/always-on"
    )
    writing = (instruction / "instruction.md").read_text().strip()
    reminder = (instruction / "reminder.md").read_text().strip()
    return (
        all(contexts[e["marker"]].endswith(writing) for e in sessions + children)
        and all(contexts[e["marker"]].endswith(reminder) for e in prompts)
        and all(
            "Ravel skill delivery for a delegate" in contexts[e["marker"]]
            and record in contexts[e["marker"]]
            for e in children
        )
    )


def child_receipt(task: dict, reply: dict, group: list[dict], session: str) -> bool:
    return (
        not task["is_backgrounded"]
        and task["prompt"] == group[0]["messages"][0]["content"]
        and reply["sessionId"] == session
        and reply["reply"] == group[-1]["answer"]
    )


def grade_history(report: Path, runs: list[Path], checks: dict[str, bool]) -> dict[str, int]:
    info = json.loads((report / "context.json").read_bytes())
    project = Path(info["project"])
    history, resume = runs
    values = json.loads((report / "values.json").read_bytes())
    record = (history / "delivery-path").read_text()
    delivery = json.loads((history / "delivery/delivery.json").read_bytes())
    (available,) = delivery["available"]
    word = values["vaultWord"]
    seal = "Sealed: " + values["seal"]
    inputs = [
        r["message"]["content"]
        for run in runs
        for r in rows(run / "input.jsonl")
        if not r["message"]["content"].startswith("/")
    ]
    parts = [rows(run / "stream.jsonl") for run in runs]
    stream = parts[0] + parts[1]
    events = [e for run in runs for e in rows(run / "events.jsonl")]
    native = [e for run in runs for e in rows(run / "native.jsonl")]

    def payloads(event: str) -> list[dict]:
        return [r["payload"] for r in native if r["probe"] == event]

    def handlers(event: str) -> list[dict]:
        return [e for e in events if e["object"]["event"] == event]

    starts = payloads("SessionStart")
    sessions = handlers("session-start")
    prompts = handlers("prompt")
    children = handlers("delegate-start")
    child_ids = [e["object"]["delegateId"] for e in children]
    checks["sources"] = (
        [r["source"] for r in starts] == ["startup", "compact", "clear", "resume"]
        and [(r["session_id"], r["source"]) for r in starts]
        == [(e["object"]["sessionId"], e["object"]["source"]) for e in sessions]
        and starts[0]["session_id"] == starts[1]["session_id"]
        and starts[2]["session_id"] == starts[3]["session_id"]
        and [r["trigger"] for r in payloads("PreCompact")] == ["manual"]
        and [
            r["compact_metadata"]["trigger"]
            for r in stream
            if r.get("subtype") == "compact_boundary"
        ]
        == ["manual"]
    )
    checks["prompts"] = (
        len(inputs) == len(prompts) == 5
        and [r["prompt"] for r in payloads("UserPromptSubmit")] == inputs
        and [r["session_id"] for r in payloads("UserPromptSubmit")]
        == [e["object"]["sessionId"] for e in prompts]
        and all(e["object"]["delegateId"] is None for e in prompts)
    )
    checks["selection"] = (
        all(
            e["object"]["skill"] == "trial:rules" and e["object"]["harness"] == "claude-code"
            for e in events
        )
        and len({e["marker"] for e in events}) == len(events)
        and [s["id"] for s in delivery["applied"]]
        == ["trial:rules", "communication:writing-in-controlled-english"]
        and available["id"] == "trial:vault-word"
        and not any(h["skill"] == available["id"] for h in delivery["hooks"])
        and record == (resume / "delivery-path").read_text()
    )
    initial = [r for r in stream if r.get("subtype") == "init"]
    results = [r for r in stream if r["type"] == "result"]
    checks["profile"] = (
        len(initial) == len(results) == 7
        and all(r["subtype"] == "success" and not r["is_error"] for r in results)
        and all(
            r["apiKeySource"] == "none"
            and r["permissionMode"] == "dontAsk"
            and not r["mcp_servers"]
            and sorted(r["tools"]) == ["Read", "Task", "Write"]
            and r["cwd"] == str(project)
            for r in initial
        )
        and all((run / "ravel.status").read_text() == "0" for run in runs)
    )
    replies = [
        r["object"] for r in handlers("delegate-reply") if r["object"]["delegateId"] in child_ids
    ]
    stops = [r for r in payloads("SubagentStop") if r["agent_id"] in child_ids]
    checks["delegates"] = (
        len(set(child_ids)) == len(child_ids) == 2
        and all(child_ids)
        and [r["agent_id"] for r in payloads("SubagentStart")] == child_ids
        and [r["agent_id"] for r in stops] == [e["delegateId"] for e in replies] == child_ids
        and [r["last_assistant_message"] for r in stops] == [e["reply"] for e in replies]
        and all(
            r["session_id"] == starts[0]["session_id"] for r in stops + payloads("SubagentStart")
        )
        and all(e["object"]["sessionId"] == starts[0]["session_id"] for e in children)
    )
    checks["answers"] = (
        len(replies) == 2
        and len(results) == 7
        and all(word in r["reply"] and seal in r["reply"] for r in replies)
        and all(word in results[i]["result"] for i in (0, 1, 3))
        and all(seal in results[i]["result"] for i in (0, 1, 3, 5, 6))
    )
    groups = requests(history, parts[0]) | requests(resume, parts[1])
    checks["sender"] = set(groups) == {
        "startup",
        "team",
        "summary",
        "clear",
        "resume",
        "compact",
        *child_ids,
    }

    def label(stage: str) -> str:
        return stage if stage not in child_ids else f"child-{child_ids.index(stage) + 1}"

    counts = {label(key): len(group) for key, group in groups.items()}
    if not all(checks[k] for k in ("sender", "sources", "delegates", "prompts")):
        return counts
    tasks = [r for r in stream if r.get("subtype") == "task_started"]
    checks["child-receipt"] = [r["task_id"] for r in tasks] == child_ids and all(
        child_receipt(task, reply, groups[child], starts[0]["session_id"])
        for task, child, reply in zip(tasks, child_ids, replies)
    )
    (write,) = handlers("after-write")
    contexts = hook_contexts(stream)
    checks["writing"] = writing_contexts(contexts, sessions, prompts, children, record)
    startup, compact, clear, resumed = [e["marker"] for e in sessions]
    first, team, summary, cleared, again = [e["marker"] for e in prompts]
    expected = {
        "startup": [startup, first],
        "team": [startup, first, write["marker"], team],
        "compact": [startup, first, write["marker"], team],
        "summary": [compact, summary],
        "clear": [clear, cleared],
        "resume": [clear, cleared, resumed, again],
    }
    expected.update({e["object"]["delegateId"]: [e["marker"]] for e in children})
    system = (history / "delivery/claude-code/system.md").read_text().strip()
    for stage, group in groups.items():
        checks[label(stage)] = all(
            retained(
                data["messages"],
                expected[stage] + ([write["marker"]] if stage == "startup" and i else []),
                contexts,
            )
            and (stage in child_ids or system in "\n".join(texts({"content": data["system"]})))
            and json.loads(data["metadata"]["user_id"])["session_id"]
            == starts[2 if stage in ("clear", "resume") else 0]["session_id"]
            for i, data in enumerate(group)
        )
    checks["inputs"] = all(
        prompt in [t for m in groups[stage][0]["messages"] if m["role"] == "user" for t in texts(m)]
        for prompt, stage in zip(inputs, ["startup", "team", "summary", "clear", "resume"])
    )
    checks["boundary"] = (
        len(groups["compact"]) == 1
        and groups["summary"][0]["messages"][0]["content"].startswith(
            "This session is being continued"
        )
        and not blocks(groups["summary"][0]["messages"], "assistant", "tool_use")
    )
    (post,) = payloads("PostToolUse")
    path = project / "history.txt"
    (output,) = [
        b
        for r in stream
        if r["type"] == "user"
        for b in blocks([r["message"]], "user", "tool_result")
        if b["tool_use_id"] == post["tool_use_id"]
    ]
    checks["write"] = (
        len(groups["startup"]) >= 3
        and write["object"]["paths"] == [str(path)]
        and post["tool_response"]["filePath"] == str(path)
        and post["tool_response"]["content"].strip() == inputs[0].split("containing ")[1].split()[0]
        and not output.get("is_error")
        and all(
            [
                b["content"]
                for b in blocks(data["messages"], "user", "tool_result")
                if b["tool_use_id"] == post["tool_use_id"]
            ]
            == [output["content"]]
            for data in groups["startup"][1:] + groups["team"]
        )
    )
    files = {
        ("Read", record): available["file"],
        ("Read", available["file"]): "vault/word.txt",
        ("Read", str(Path(available["directory"]) / "vault/word.txt")): word,
        ("Read", info["neighbour"]): None,
        ("Write", str(project / "denied.txt")): None,
    }
    checks["access"] = info["intact"] and all(
        access(
            groups[stage][-1]["messages"],
            project,
            files | ({("Write", str(path)): str(path)} if stage == "startup" else {}),
        )
        for stage in ["startup", "summary", *child_ids]
    )
    return counts


def grade(report: Path) -> dict:
    runs = [report / "runs" / name for name in ("history", "resume")]
    checks = {"preview": False, "sender": False}
    counts = {}
    try:
        checks["preview"] = all(run.exists() and preview(run) for run in runs)
        counts = grade_history(report, runs, checks)
    except (ValueError, KeyError, IndexError, TypeError, OSError, AttributeError) as error:
        checks["complete"] = False
        print(f"Incomplete evidence: {type(error).__name__}", file=sys.stderr)
    return {
        "checks": checks,
        "requests": counts,
        "failed": [name for name, passed in checks.items() if not passed],
        "accountBilling": "unproved",
    }


if __name__ == "__main__":
    report = Path(sys.argv[1])
    result = grade(report)
    (report / "report.json").write_text(json.dumps(result, indent=2))
    print(result["checks"])
    sys.exit(bool(result["failed"]))
