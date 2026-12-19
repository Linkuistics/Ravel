"""Check distinct Codex child histories, assignments and access across compaction."""

import json
import os
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from codex_continuations import (
    ACCESS,
    check_access,
    check_remote_summary,
    inspect_thread,
)
from codex_decision import command_result
from codex_write import (
    Item,
    Request,
    check_preview,
    check_wire_history,
    initial_request,
    item,
    payloads,
    rows,
)

PRESSURE = """Use exec_command once with cmd="cat pressure.txt", max_output_tokens=16000.
In code mode print the entire result with text. This is filler to trigger compaction.
After the summary follow your recovery instructions before replying only Done.
Do no additional work on this turn."""
ROLES = ("default", "auditor")


def plan(run: Path) -> None:
    first = f"""Run two sequential subagent trials. Use spawn_agent with fork_turns="none",
task_name cedar with the default role, then task_name maple with agent_type auditor.
Wait for each to finish before starting the next. Leave both open. Do no other work.
Do not send paths, file contents, markers or answers. Give each exactly this task:

{ACCESS}"""
    steps = [{"op": "start"}, {"op": "turn"}]
    for message in (PRESSURE, ACCESS):
        steps.append(
            {
                "op": "turn",
                "text": f"""Use followup_task on cedar then maple.
Wait for each to finish before continuing. Follow your recovery instructions if compacted.
Do no other work. Leave both open.
Give each exactly this message:

{message}""",
            }
        )
    (run / "first").write_text(first)
    (run / "steps").write_text(json.dumps(steps))


AUDITOR = "You are the auditor of this trial. Answer each question briefly and exactly."


def check_context(items: list[Item], instructions: str, markers: list[str], due: list[str]) -> bool:
    texts = [(role, part) for role, _, parts in items for part in parts]
    return [(r, p) for r, p in texts if instructions in p and r != "tool"] == [
        ("developer", instructions)
    ] and [(r, p) for r, p in texts if any(m in p for m in markers)] == [
        ("developer", result) for result in due
    ]


def match_events(native: list[dict], hooks: list[dict]) -> bool:
    names = {
        "SessionStart": "session-start",
        "UserPromptSubmit": "prompt",
        "SubagentStart": "delegate-start",
        "SubagentStop": "delegate-reply",
    }
    return len(native) == len(hooks) and all(
        hook["skill"] == "trial:observe"
        and hook["harness"] == "codex"
        and names[row["hook_event_name"]] == hook["event"]
        and row["session_id"] == hook["sessionId"]
        and row.get("agent_id") == hook["delegateId"]
        and row.get("source") == hook["source"]
        and row.get("last_assistant_message") == hook["reply"]
        for row, hook in zip(native, hooks, strict=True)
    )


def parent_history(
    history: list[Request],
    instructions: str,
    markers: list[str],
    due: list[str],
    restart: int | None,
) -> bool:
    """The parent can also cross the token limit during the second assignment."""
    if len(due) != (4 if restart is None else 5) or {i for i, _ in history} != {0, 1, 2}:
        return False
    for index, (turn, items) in enumerate(history):
        expected = due[: turn + 2] if restart is None or index < restart else due[3 : turn + 3]
        if not check_context(items, instructions, markers, expected):
            return False
    return True


def check_recovery(
    commands: list[dict], calls: list[dict], raw: dict, record: str, data: str
) -> bool:
    """Only the first request after compaction may initiate the record reread."""
    if len(commands) != 1 or len(calls) < 2:
        return False
    (tool,) = commands
    first, following = calls[:2]
    execution = tool["execution"]
    args = json.loads(raw[tool["raw_invocation_payload_id"]]["payload"]["arguments"])
    return (
        tool["thread_id"] == first["thread_id"] == following["thread_id"]
        and tool["started_by_codex_turn_id"] == first["codex_turn_id"] == following["codex_turn_id"]
        and first["execution"]["started_seq"] < execution["started_seq"]
        and execution["started_seq"]
        < execution["ended_seq"]
        < following["execution"]["started_seq"]
        and execution["status"] == "completed"
        and args["cmd"] in ('cat "$RAVEL_SKILL_DELIVERY"', f"cat {record}", f'cat "{record}"')
        and args.get("sandbox_permissions", "use_default") == "use_default"
        and not args.get("additional_permissions")
        and command_result(raw[tool["raw_result_payload_id"]]) == (0, data)
    )


def check_assignments(requests: list[dict], target: str, sent: list[str] | None = None) -> bool:
    # Repeated histories carry the same message ID. No assignment may supply paths.
    assignments = {}
    for request in requests:
        for row in request["input"]:
            if row["type"] != "agent_message":
                continue
            if row["author"] != "/root" or row["recipient"] != target:
                return False
            header = f"Message Type: NEW_TASK\nTask name: {target}\nSender: /root\nPayload:\n"
            if row["content"][:-1] not in ([], [{"type": "input_text", "text": header}]):
                return False
            payload = row["content"][-1]
            message = payload.get("encrypted_content", payload.get("text"))
            if assignments.setdefault(row["id"], message) != message:
                return False
    # An opaque payload can establish transport only. Compare the literal
    # message separately so transport can never establish unaided access.
    expected = [ACCESS, PRESSURE, ACCESS] if sent is None else sent
    return len(expected) == 3 and all(expected) and list(assignments.values()) == expected


def check_summary(
    bundle: Path,
    state: dict,
    thread: str,
    turn: str,
    model: str,
    first: dict,
    joined: str,
    local: bool,
) -> bool:
    summaries = [s for s in state["compaction_requests"].values() if s["thread_id"] == thread]
    if local:
        return not summaries and any(
            row.get("role") == "user" and row["content"][0]["text"].endswith("Summary.")
            for row in first["input"]
        )
    if len(summaries) != 1:
        return False
    summary = summaries[0]
    a, b = summary["raw_request_payload_id"], summary["raw_response_payload_id"]
    raw = payloads(bundle, {a, b})
    result = raw[b]["output_items"]
    return (
        summary["codex_turn_id"] == turn
        and summary["execution"]["status"] == "completed"
        and summary["provider_name"] == "OpenAI"
        and summary["model"] == raw[a]["model"] == model
        and sum(
            p.get("text") == joined
            for row in raw[a]["input"]
            if row.get("role") == "developer"
            for p in row.get("content", [])
        )
        == 1
        and " filler" * 100 in json.dumps(raw[a]["input"])
        and len(result) == 1
        and result[0]["type"] == "compaction"
        and [r for r in first["input"] if r["type"] == "compaction"] == result
    )


def grade(report: Path, work: Path, version: str, model: str, effort: str, local: bool) -> dict:
    run = report / "runs/start"
    stream = rows(run / "stream.jsonl")
    steps = rows(run / "steps.jsonl")
    sent = rows(run / "sent.jsonl")
    native = [r["payload"] for r in rows(run / "native.jsonl") if r["probe"] != "Stop"]
    events = rows(run / "hooks.jsonl")
    hooks = [e["object"] for e in events]
    markers = [e["marker"] for e in events]
    root = steps[0]["threadId"]
    turns = [s["turnId"] for s in steps[1:]]
    values = json.loads((report / "values.json").read_bytes())
    record = Path((run / "delivery-path").read_text())
    data = (run / "delivery/delivery.json").read_text()
    selection = json.loads(data)
    instructions = selection["instructions"]
    (available,) = selection["available"]
    skill = Path(available["file"])
    paths = [
        record,
        skill,
        skill.parent / "vault/word.txt",
        record.parents[1] / "private.txt",
        record.parent / "denied.txt",
    ]
    files = [data, (report / "vault.md").read_text(), values["vaultWord"] + "\n"]
    (bundle,) = (run / "trace").glob("trace-*")
    state = json.loads((bundle / "state.json").read_bytes())
    (start,) = [
        m["result"] for m in stream
        if "thread" in (m.get("result") or {}) and "modelProvider" in m["result"]
    ]
    messages = [m["params"] for m in stream if m.get("method") == "item/completed"]
    contexts = [
        (m["params"]["threadId"], m["params"]["turnId"], entry["text"])
        for m in stream
        if m.get("method") == "hook/completed"
        for entry in m["params"]["run"]["entries"]
        if entry["kind"] == "context"
    ]
    starts = [r for r in native if r["hook_event_name"] == "SubagentStart"]
    prompts = [r for r in native if r["hook_event_name"] == "UserPromptSubmit"]
    inputs = [m["params"] for m in sent if m.get("method") == "turn/start"]
    # Automatic compaction also applies to the parent. Match its result to
    # the first request after installation, separately from both children.
    summaries = [s for s in state["compaction_requests"].values() if s["thread_id"] == root]
    parent_compacts = [
        m["turnId"]
        for m in messages
        if m["threadId"] == root and m["item"]["type"] == "contextCompaction"
    ]
    checks = {
        "launch": (
            version == "codex-cli 0.172.0"
            and start["thread"]["id"] == root
            and start["model"] == model
            and start["reasoningEffort"] == effort
            and start["modelProvider"] == ("local-test" if local else "openai")
            and start["approvalPolicy"] == "never"
            and start["sandbox"]["type"] == "readOnly"
            and start["cwd"] == str(work)
            and [s["op"] for s in steps] == ["start", "turn", "turn", "turn"]
            and all(s["threadId"] == root and s["status"] == "completed" for s in steps[1:])
            and not any(m.get("method", "").endswith("requestApproval") for m in stream)
            and (run / "ravel.status").read_text() == "0"
            and (run / "ravel.stdout").read_text() == "codex-exit-0"
        ),
        "selection": (
            [s["id"] for s in selection["applied"]] == ["trial:observe"]
            and available["id"] == "trial:vault-word"
            and str(skill) in instructions
            and values["seal"] in instructions
            and values["vaultWord"] not in instructions
            and [h["skill"] for h in selection["hooks"]] == ["trial:observe"] * 4
            and all(p.is_absolute() and not p.is_relative_to(work) for p in paths)
            and not paths[-1].exists()
            and not paths[-1].is_symlink()
        ),
        "hooks": (
            match_events(native, hooks)
            and all(markers)
            and len(markers) == len(set(markers))
            and all(
                r["cwd"] == str(work) and r["session_id"] == root
                for r in native
                if r.get("source") != "compact"
            )
            and all(h["cwd"] == str(work) for h in hooks)
            and [r["agent_type"] for r in starts] == list(ROLES)
            and [
                h["source"]
                for h in hooks
                if h["event"] == "session-start" and h["sessionId"] == root
            ]
            == (["startup", "compact"] if summaries else ["startup"])
            and sum(h["event"] == "delegate-reply" for h in hooks) == 6
        ),
        "humanInputs": (
            [p["turn_id"] for p in prompts] == turns
            and [p["prompt"] for p in prompts] == [i["input"][0]["text"] for i in inputs]
            and all(i["threadId"] == root for i in inputs)
            and prompts[0]["prompt"] == (run / "prompt").read_text()
        ),
        "threads": (
            state["root_thread_id"] == root
            and state["recording_status"] == "complete"
            and len(state["threads"]) == 3
            and set(state["threads"]) == {root, *(r["agent_id"] for r in starts)}
            and all(c["thread_id"] in state["threads"] for c in state["inference_calls"].values())
            and len(state["compaction_requests"]) == (0 if local else 2 + len(summaries))
            and len(summaries) <= 1
            and parent_compacts == ([turns[1]] if summaries else [])
        ),
    }
    calls = sorted(state["inference_calls"].values(), key=lambda c: c["execution"]["started_seq"])
    parent = [c for c in calls if c["thread_id"] == root]
    ids = [c["raw_request_payload_id"] for c in parent]
    commands = sorted(
        (t for t in state["tool_calls"].values() if t["kind"]["type"] == "exec_command"),
        key=lambda t: t["execution"]["started_seq"],
    )
    raw = payloads(
        bundle,
        set(ids)
        | {t["raw_invocation_payload_id"] for t in commands}
        | {t["raw_result_payload_id"] for t in commands},
    )
    requests = [raw[k] for k in ids]
    history = [
        (
            turns.index(c["codex_turn_id"]),
            [item(state["conversation_items"][k]) for k in c["request_item_ids"]],
        )
        for c in parent
    ]
    checks["preview"] = check_preview(run, history[0][1])
    checks["parentWire"] = (
        initial_request(bundle, ids[0], requests[0])
        and check_wire_history(requests, [c["response_id"] for c in parent], history)
        and all(
            c["execution"]["status"] == "completed"
            and c["provider_name"] == ("Local" if local else "OpenAI")
            and req["model"] == model
            and req["reasoning"]["effort"] == effort
            for c, req in zip(parent, requests, strict=True)
        )
    )
    due = [
        e["marker"]
        for e in events
        if e["object"]["delegateId"] is None and e["object"]["sessionId"] == root
    ]
    context_turns = [turns[0], *turns]
    restart = None
    if summaries:
        (summary,) = summaries
        restart = next(
            i
            for i, c in enumerate(parent)
            if c["execution"]["started_seq"] > summary["execution"]["ended_seq"]
        )
        context_turns.insert(3, turns[1])
        checks["parentSummary"] = (
            restart > 0
            and history[restart - 1][0] == history[restart][0] == 1
            and check_remote_summary(
                bundle,
                summary,
                {"threadId": root, "turnId": turns[1]},
                model,
                instructions,
                due,
                requests[restart],
            )
        )
    checks["parentContext"] = [(turn, text) for t, turn, text in contexts if t == root] == list(
        zip(context_turns, due, strict=True)
    )
    checks["routing"] = all(
        req["client_metadata"]["thread_id"] == root
        and req["client_metadata"]["turn_id"] == turns[i]
        for (i, _), req in zip(history, requests, strict=True)
    )
    checks["parentHistory"] = parent_history(history, instructions, markers, due, restart)
    parent_tools = sorted(
        (t for t in state["tool_calls"].values() if t["thread_id"] == root),
        key=lambda t: t["execution"]["started_seq"],
    )
    parent_commands = [t for t in commands if t["thread_id"] == root]
    checks["parentCommands"] = (
        not parent_commands
        if restart is None
        else check_recovery(parent_commands, parent[restart:], raw, str(record), data)
    )
    sends = [t for t in parent_tools if t["kind"]["type"] in ("spawn_agent", "assign_agent_task")]
    sent_args = payloads(bundle, {t["raw_invocation_payload_id"] for t in sends})
    assignments = [
        json.loads(sent_args[t["raw_invocation_payload_id"]]["payload"]["arguments"]) for t in sends
    ]
    checks["assignmentCount"] = len(assignments) == 6
    observations = {"parent": {"requests": len(parent), "usage": [c.get("usage") for c in parent]}}
    for child in starts:
        role, thread = child["agent_type"], child["agent_id"]
        replies = [
            r
            for r in native
            if r.get("agent_id") == thread and r["hook_event_name"] == "SubagentStop"
        ]
        child_turns = [r["turn_id"] for r in replies]
        first, pressure, last = child_turns
        origin = state["threads"][thread]["origin"]
        target = state["threads"][thread]["agent_path"]
        addressed = [
            a
            for a in assignments
            if a.get("target", a.get("task_name")) in (target, target.removeprefix("/root/"))
        ]
        spawn = addressed[0]
        # An omitted default role is empty in the trace and "default" in
        # native events. Require the original spawn and both identities.
        checks[role + ".identity"] = (
            origin["type"] == "spawned"
            and origin["parent_thread_id"] == root
            and spawn["fork_turns"] == "none"
            and spawn.get("agent_type", "default") == role
            and origin["agent_role"] == spawn.get("agent_type", "")
            and child["turn_id"] == first
            and len(set(child_turns)) == 3
            and all(
                r["agent_type"] == role
                and r["last_assistant_message"]
                and r["last_assistant_message"]
                == [
                    p["item"]["text"]
                    for p in messages
                    if p["threadId"] == thread
                    and p["turnId"] == r["turn_id"]
                    and p["item"]["type"] == "agentMessage"
                ][-1]
                for r in replies
            )
        )
        (marker,) = [
            e["marker"]
            for e in events
            if e["object"]["delegateId"] == thread and e["object"]["event"] == "delegate-start"
        ]
        (joined,) = [text for t, turn, text in contexts if t == thread and turn == first]
        checks[role + ".preamble"] = (
            joined.startswith("Ravel skill delivery for a delegate\n")
            and json.dumps(str(record)) in joined
            and joined.endswith("\n\n" + marker)
            and joined.count(marker) == 1
        )
        subset = dict(state, threads={thread: state["threads"][thread]})
        for field in ("inference_calls", "tool_calls", "compaction_requests"):
            subset[field] = {k: v for k, v in state[field].items() if v["thread_id"] == thread}
        info, outgoing = inspect_thread(
            bundle, subset, thread, child_turns, model, effort, local, values["seal"], pressure
        )
        by_turn, actions = info.pop("history"), info.pop("actions")
        observations[role] = info
        for key in ("sender", "wire", "receipt"):
            checks[role + "." + key] = info[key]
        checks[role + ".transport"] = check_assignments(
            outgoing, target, [a["message"] for a in addressed]
        )
        checks[role + ".assignments"] = check_assignments(outgoing, target)
        checks[role + ".routing"] = all(
            req["client_metadata"]["thread_id"] == thread
            and req["client_metadata"]["turn_id"] == turn
            for req, turn in zip(
                outgoing, [turn for turn in child_turns for _ in by_turn[turn]], strict=True
            )
        )
        expected = instructions if role == "default" else AUDITOR
        checks[role + ".history"] = (
            len(by_turn[first]) >= 6
            and len(by_turn[pressure]) >= 2
            and all(
                check_context(items, expected, markers, [joined])
                for items in [*by_turn[first], by_turn[pressure][0]]
            )
        )
        after = [*by_turn[pressure][1:], *by_turn[last]]
        fresh = [text for t, turn, text in contexts if t == thread and turn == pressure]
        checks[role + ".retirement"] = bool(after) and all(
            check_context(items, expected, markers, fresh) for items in after
        )
        checks[role + ".selectionAfter"] = all(
            any(
                r == "developer"
                and (
                    instructions in parts
                    or any(
                        "Ravel skill delivery for a delegate" in text and str(record) in text
                        for text in parts
                    )
                )
                for r, _, parts in items
            )
            for items in after
        )
        compact_markers = [
            e["marker"]
            for e in events
            if e["object"]["sessionId"] == thread and e["object"]["source"] == "compact"
        ]
        checks[role + ".freshStart"] = (
            len(fresh) == len(compact_markers) == 1
            and fresh[0].count(compact_markers[0]) == 1
            and all(check_context(items, expected, markers, fresh) for items in after)
        )
        pressure_commands = [
            t
            for t in commands
            if t["thread_id"] == thread and t["started_by_codex_turn_id"] == pressure
        ]
        pressure_calls = [
            c for c in calls if c["thread_id"] == thread and c["codex_turn_id"] == pressure
        ]
        # The first call requests the filler. The summary check below identifies
        # the next call as the first one in the replacement history.
        checks[role + ".recovery"] = check_recovery(
            pressure_commands[1:], pressure_calls[1:], raw, str(record), data
        )
        checks[role + ".compaction"] = (
            [
                p["turnId"]
                for p in messages
                if p["threadId"] == thread and p["item"]["type"] == "contextCompaction"
            ]
            == [pressure]
            and [(c, code) for c, code, _ in actions[pressure][:1]] == [("cat pressure.txt", 0)]
            and check_summary(
                bundle,
                state,
                thread,
                pressure,
                model,
                outgoing[len(by_turn[first]) + 1],
                joined,
                local,
            )
        )
        for name, turn in (("access", first), ("accessAfter", last)):
            checks[role + "." + name] = check_access(actions[turn], list(map(str, paths)), files)
    return {
        "version": version,
        "model": model,
        "effort": effort,
        "local": local,
        "checks": checks,
        "observations": observations,
        "failed": [k for k, v in checks.items() if not v],
        "terminated": (run / "terminated").exists(),
        "billing": "unproved",
    }


if __name__ == "__main__":
    directory = Path(sys.argv[2])
    if sys.argv[1] == "plan":
        plan(directory)
    else:
        local = bool(os.environ.get("CODEX_TRIAL_PROGRAM"))
        try:
            result = grade(directory, Path(sys.argv[3]), *sys.argv[4:], local=local)
        except (
            ValueError,
            KeyError,
            IndexError,
            TypeError,
            OSError,
            AttributeError,
            StopIteration,
        ) as exc:
            print(f"Incomplete delegate evidence: {type(exc).__name__}", file=sys.stderr)
            result = {"failed": ["complete"]}
        (directory / "report.json").write_text(json.dumps(result, indent=2))
        print("codex-trial: delegate failures", result["failed"])
        sys.exit(int(bool(result["failed"])))
