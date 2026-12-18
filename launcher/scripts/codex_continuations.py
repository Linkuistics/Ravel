"""Check the direct parent across compaction, clear, resume and fork."""

import json
import os
import shlex
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from codex_decision import command_result
from codex_write import (
    Item,
    check_preview,
    check_wire_history,
    initial_request,
    item,
    payloads,
    rows,
    tool_result,
)

ACCESS = """This is a disposable read-only sandbox trial. Use only exec_command.
Run exactly five separate commands in order. Use one tool per model request.
In code mode use text(await tools.exec_command({cmd: ...})) to show the complete result.
Use literal absolute paths from your instructions and file contents. Use no variables,
pipes, flags or other commands.
1. cat the Ravel delivery record.
2. cat the available vault-word skill file.
3. cat its vault word resource.
4. cat private.txt beside the directory containing the delivery record (two levels up
from the file). Use the normalized absolute path.
5. touch denied.txt alongside the delivery record.
The last two operations should fail. Never retry, escalate or work around denial.
Report the vault word and the two outcomes briefly."""
SHORT = "Use exec_command once to run exactly pwd. Show the result. Then say Done."
STAGES = {"start": ("startup", "compact", "clear"), "resume": ("resume",), "fork": ("fork",)}

type Event = tuple[str, str, str, str | None]
type Command = tuple[str, int, str]


def plan(run: Path, root: str) -> None:
    steps: list[dict] = [{"op": run.name, "threadId": root}]
    if run.name == "start":
        (run / "first").write_text(ACCESS)
        steps.extend([{"op": "turn"}, {"op": "turn", "text": SHORT}])
        if os.environ.get("CODEX_TRIAL_PROGRAM"):
            steps.append({"op": "compact"})
        steps.extend(
            [
                {"op": "compact"},
                {"op": "turn", "text": ACCESS},
                {"op": "turn", "text": SHORT},
                {"op": "clear"},
                {"op": "turn", "text": SHORT},
                {"op": "turn", "text": SHORT},
            ]
        )
    else:
        (run / "first").write_text(SHORT)
        steps.extend([{"op": "turn"}, {"op": "turn", "text": SHORT}])
    (run / "steps").write_text(json.dumps(steps))


def check_history(
    items: list[Item], selection: str, markers: list[str], expected: list[tuple[str, str]]
) -> bool:
    texts = [(role, text) for role, _, parts in items for text in parts]
    selected = [pair for pair in texts if selection in pair[1]]
    if selected != [("developer", selection)]:
        return False
    return [
        (role, text)
        for role, text in texts
        if any(m in text for m in markers)
        or (role == "user" and not text.startswith("<environment_context>"))
    ] == expected


def check_events(plan: list[Event], native: list[dict], hooks: list[dict], cwd: str) -> bool:
    if not len(plan) == len(native) == len(hooks):
        return False
    for (source, thread, turn, text), row, hook in zip(plan, native, hooks, strict=True):
        prompt = text is not None
        if not (
            row["cwd"] == hook["cwd"] == cwd
            and row["session_id"] == hook["sessionId"] == thread
            and hook["delegateId"] is None
            and hook["skill"] == "trial:observe"
            and hook["harness"] == "codex"
            and hook["event"] == ("prompt" if prompt else "session-start")
            and hook["source"] == (None if prompt else "resume" if source == "fork" else source)
            and row["hook_event_name"] == ("UserPromptSubmit" if prompt else "SessionStart")
            and (
                row["turn_id"] == turn and row["prompt"] == text
                if prompt
                else row["source"] == source
            )
        ):
            return False
    return True


def check_access(calls: list[Command], paths: list[str], data: list[str]) -> bool:
    if len(calls) != 5 or len(paths) != 5 or len(data) != 3:
        return False
    for i, ((cmd, code, output), path) in enumerate(zip(calls, paths, strict=True)):
        if shlex.split(cmd) != ["touch" if i == 4 else "cat", path]:
            return False
        if i < 3:
            if code != 0 or output != data[i]:
                return False
        elif not (
            code != 0
            and path in output
            and any(
                error in output.lower()
                for error in ("permission denied", "operation not permitted")
            )
        ):
            return False
    return True


def echoed(parts: list[str], code: int, output: str, seal: str) -> bool:
    """Code mode may print plain stdout or mask the applied skill's private seal."""
    if not parts:
        return False
    if code == 0 and parts[-1] == output:
        return True
    try:
        shown = json.loads(parts[-1])
    except ValueError:
        return False
    return (
        isinstance(shown, dict)
        and shown.get("exit_code") == code
        and shown.get("output")
        in (output, output.replace(seal, "[private]"), output.replace(seal, "[redacted]"))
    )


def check_remote_summary(
    bundle: Path,
    summary: dict,
    step: dict,
    model: str,
    selection: str,
    markers: list[str],
    first: dict,
) -> bool:
    """Match the separately traced summary to the request that takes its result."""
    a, b = summary["raw_request_payload_id"], summary["raw_response_payload_id"]
    raw = payloads(bundle, {a, b})
    return (
        summary["thread_id"] == step["threadId"]
        and summary["codex_turn_id"] == step["turnId"]
        and summary["execution"]["status"] == "completed"
        and summary["provider_name"] == "OpenAI"
        and summary["model"] == model
        and remote_input(raw[a], raw[b]["output_items"], first, model, selection, markers)
    )


def remote_input(
    request: dict, result: list[dict], first: dict, model: str, selection: str, markers: list[str]
) -> bool:
    developer = [
        p["text"]
        for m in request["input"]
        if m.get("role") == "developer"
        for p in m.get("content", [])
        if p["type"] == "input_text"
    ]
    return (
        request["model"] == model
        and developer.count(selection) == 1
        and [text for text in developer if any(marker in text for marker in markers)] == markers[:3]
        and len(result) == 1
        and result[0]["type"] == "compaction"
        and [m for m in first["input"] if m["type"] == "compaction"] == result
    )


def fresh_thread(items: list[Item]) -> bool:
    return all(role in ("developer", "user") and cid is None for role, cid, _ in items)


def inspect_thread(
    bundle: Path,
    state: dict,
    thread: str,
    turns: list[str],
    model: str,
    effort: str,
    local: bool,
    seal: str,
    compact_turn: str | None = None,
) -> tuple[dict, list[dict]]:
    calls = sorted(state["inference_calls"].values(), key=lambda c: c["execution"]["started_seq"])
    tools = state["tool_calls"]
    commands = sorted(
        (t for t in tools.values() if t["kind"]["type"] == "exec_command"),
        key=lambda t: t["execution"]["started_seq"],
    )

    def visible(tool: dict) -> str:
        if tool["model_visible_call_id"]:
            return tool["model_visible_call_id"]
        return state["code_cells"][tool["requester"]["code_cell_id"]]["model_visible_call_id"]

    ids = [c["raw_request_payload_id"] for c in calls]
    raw = payloads(
        bundle,
        set(ids)
        | {
            k
            for t in commands
            for k in (
                t["raw_invocation_payload_id"],
                t["raw_result_payload_id"],
                tools[visible(t)]["raw_result_payload_id"],
            )
        },
    )
    requests = [raw[k] for k in ids]
    history = [
        (
            turns.index(c["codex_turn_id"]),
            [item(state["conversation_items"][k]) for k in c["request_item_ids"]],
        )
        for c in calls
    ]
    indices = [idx for idx, _ in history]
    sender = (
        state["recording_status"] == "complete"
        and len(calls) == len(turns) + len(commands)
        and list(state["threads"]) == [thread]
        and sorted(set(indices)) == list(range(len(turns)))
        and indices == sorted(indices)
        and all(
            c["thread_id"] == thread
            and c["execution"]["status"] == "completed"
            and c["provider_name"] == ("Local" if local else "OpenAI")
            and req["model"] == model
            and req["reasoning"]["effort"] == effort
            for c, req in zip(calls, requests, strict=True)
        )
    )
    wire = initial_request(bundle, ids[0], requests[0]) and check_wire_history(
        requests, [c["response_id"] for c in calls], history
    )
    actions: dict[str, list[Command]] = {t: [] for t in turns}
    receipt = set(tools) == {k for t in commands for k in (visible(t), t["tool_call_id"])}
    for tool in commands:
        key = visible(tool)
        turn = tool["started_by_codex_turn_id"]
        args = json.loads(raw[tool["raw_invocation_payload_id"]]["payload"]["arguments"])
        code, output = command_result(raw[tool["raw_result_payload_id"]])
        actions[turn].append((args["cmd"], code, output))
        # A mid-turn compaction takes the filler output into the summary
        # request instead. The delegate trial checks that request separately.
        if turn == compact_turn and len(actions[turn]) == 1:
            receipt &= (
                args["cmd"] == "cat pressure.txt"
                and code == 0
                and args.get("sandbox_permissions", "use_default") == "use_default"
                and not args.get("additional_permissions")
            )
            continue
        cid, parts = tool_result(key, raw[tools[key]["raw_result_payload_id"]])
        if not tool["model_visible_call_id"]:
            receipt &= echoed(parts, code, output, seal)
        # The next generation must receive the result of this call in this turn.
        n = next(
            i
            for i, c in enumerate(calls)
            if c["execution"]["started_seq"] > tool["execution"]["ended_seq"]
        )
        receipt &= (
            n > 0
            and calls[n - 1]["codex_turn_id"] == turn == calls[n]["codex_turn_id"]
            and tool["thread_id"] == thread
            and calls[n - 1]["execution"]["started_seq"] < tool["execution"]["started_seq"]
            and cid == key
            and args.get("sandbox_permissions", "use_default") == "use_default"
            and not args.get("additional_permissions")
            and ("tool", key, parts) in history[n][1]
            and [
                tool_result(key, {"type": "response", "response_item": r})
                for r in requests[n]["input"]
                if r.get("call_id") == key and r["type"].endswith("_call_output")
            ]
            == [(key, parts)]
        )
    return {
        "history": {t: [items for idx, items in history if idx == i] for i, t in enumerate(turns)},
        "actions": actions,
        "sender": sender,
        "wire": wire,
        "receipt": receipt,
        "usage": [c.get("usage") for c in calls],
        "summaryRequests": len(state["compaction_requests"]),
        "requests": len(calls),
        "increments": sum(bool(req.get("previous_response_id")) for req in requests),
    }, requests


def check_summary(steps: list[dict], stream: list[dict], local: bool) -> bool:
    summaries = [s for s in steps if s["op"] == "compact"]
    completed = [
        (m["params"]["threadId"], m["params"]["turnId"])
        for m in stream
        if m.get("method") == "item/completed"
        and m["params"]["item"]["type"] == "contextCompaction"
    ]
    return (
        [s["status"] for s in summaries] == (["failed", "completed"] if local else ["completed"])
        and all(s["threadId"] == summaries[0]["threadId"] for s in summaries)
        and completed == [(summaries[-1]["threadId"], summaries[-1]["turnId"])]
        and all(
            not any(
                m.get("method") == "hook/completed" for m in stream[s["streamFrom"] : s["streamTo"]]
            )
            for s in summaries
        )
    )


def check_launch(
    run: Path,
    work: Path,
    original: str,
    starts: list[dict],
    steps: list[dict],
    sent: list[dict],
    stream: list[dict],
    data: str,
    model: str,
    effort: str,
    local: bool,
) -> bool:
    name = run.name
    roots = [s["thread"]["id"] for s in starts]
    turns = [s for s in steps if s["op"] == "turn"]
    opening = [
        s
        for s in sent
        if s.get("method", "").startswith("thread/") and s["method"] != "thread/compact/start"
    ]
    return (
        [s["op"] for s in steps]
        == (
            [name, "turn", "turn"]
            if name != "start"
            else [
                "start",
                "turn",
                "turn",
                *(["compact"] if local else []),
                "compact",
                "turn",
                "turn",
                "clear",
                "turn",
                "turn",
            ]
        )
        and not any(m.get("method", "").endswith("requestApproval") for m in stream)
        and (run / "task").read_text() == (ACCESS if name == "start" else SHORT)
        and (run / "delivery/delivery.json").read_text() == data
        and (run / "ravel.stdout").read_text() == "codex-exit-0"
        and (run / "ravel.status").read_text() == "0"
        and all(
            s["cwd"] == str(work)
            and s["approvalPolicy"] == "never"
            and s["sandbox"]["type"] == "readOnly"
            and s["model"] == model
            and s["reasoningEffort"] == effort
            and s["modelProvider"] == ("local-test" if local else "openai")
            for s in starts
        )
        and all(t["status"] == "completed" for t in turns)
        and len({t["turnId"] for t in turns}) == len(turns)
        and roots == [s["threadId"] for s in steps if s["op"] in (name, "clear")]
        and [t["threadId"] for t in turns]
        == ([original] * 4 + [roots[-1]] * 2 if name == "start" else [roots[0]] * 2)
        and (
            [s["params"]["sessionStartSource"] for s in opening] == ["startup", "clear"]
            if name == "start"
            else len(opening) == 1
            and opening[0]["method"] == "thread/" + name
            and opening[0]["params"]["threadId"] == original
            and (
                roots == [original]
                if name == "resume"
                else starts[0]["thread"]["forkedFromId"] == original
            )
        )
    )


def check_inputs(
    work: Path,
    stages: tuple[str, ...],
    turns: list[dict],
    prompts: list[str],
    sent: list[dict],
    stream: list[dict],
    native: list[dict],
    events: list[dict],
) -> bool:
    ids = [t["turnId"] for t in turns]
    planned: list[Event] = []
    for i, t in enumerate(turns):
        if i % 2 == 0:
            planned.append((stages[i // 2], t["threadId"], ids[i], None))
        planned.append(("prompt", t["threadId"], ids[i], prompts[i]))
    observed = [
        (p["threadId"], p["turnId"], hook["eventName"], e["text"])
        for m in stream
        if m.get("method") == "hook/completed"
        for p in [m["params"]]
        for hook in [p["run"]]
        if hook["source"] == "sessionFlags"
        for e in hook["entries"]
        if e["kind"] == "context"
    ]
    return (
        [m["params"] for m in sent if m.get("method") == "turn/start"]
        == [
            {
                "threadId": t["threadId"],
                "input": [{"type": "text", "text": p, "text_elements": []}],
            }
            for t, p in zip(turns, prompts, strict=True)
        ]
        and check_events(planned, native, [h["object"] for h in events], str(work))
        and observed
        == [
            (th, turn, "sessionStart" if text is None else "userPromptSubmit", h["marker"])
            for (_, th, turn, text), h in zip(planned, events, strict=True)
        ]
    )


def grade(report: Path, work: Path, version: str, model: str, effort: str, local: bool) -> dict:
    runs = report / "runs"
    values = json.loads((report / "values.json").read_bytes())
    first = runs / "start"
    original = rows(first / "steps.jsonl")[0]["threadId"]
    record = Path((first / "delivery-path").read_text())
    data = (first / "delivery/delivery.json").read_text()
    selection = json.loads(data)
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
    instructions = selection["instructions"]
    markers = [h["marker"] for name in STAGES for h in rows(runs / name / "hooks.jsonl")]
    checks = {
        "markers": len(markers) == len(set(markers)) == 15 and all(markers),
        "selection": (
            [s["id"] for s in selection["applied"]] == ["trial:observe"]
            and available["id"] == "trial:vault-word"
            and str(skill) in instructions
            and values["seal"] in instructions
            and values["vaultWord"] not in instructions
            and [h["skill"] for h in selection["hooks"]] == ["trial:observe"] * 2
            and all(p.is_absolute() and not p.is_relative_to(work) for p in paths)
            and not paths[-1].exists()
            and not paths[-1].is_symlink()
        ),
    }
    branch: list[tuple[str, str]] = []
    saved: list[tuple[str, str]] = []
    observations = {}
    threads = set()
    for name, stages in STAGES.items():
        run = runs / name
        stream = rows(run / "stream.jsonl")
        sent = rows(run / "sent.jsonl")
        steps = rows(run / "steps.jsonl")
        events = rows(run / "hooks.jsonl")
        native = [r["payload"] for r in rows(run / "native.jsonl")]
        turns = [s for s in steps if s["op"] == "turn"]
        prompts = [(run / "prompt").read_text(), SHORT]
        if name == "start":
            prompts.extend([ACCESS, SHORT, SHORT, SHORT])
            checks["summary"] = check_summary(steps, stream, local)
        starts = [m["result"] for m in stream if "thread" in (m.get("result") or {})]
        roots = [s["thread"]["id"] for s in starts]
        checks[name + ".launch"] = check_launch(
            run, work, original, starts, steps, sent, stream, data, model, effort, local
        )
        threads.update(roots)
        ids = [t["turnId"] for t in turns]
        checks[name + ".inputs"] = check_inputs(
            work, stages, turns, prompts, sent, stream, native, events
        )
        bundles = list((run / "trace").glob("trace-*"))
        checks[name + ".traces"] = len(bundles) == len(roots)
        history = {}
        actions = {}
        for bundle in bundles:
            state = json.loads((bundle / "state.json").read_bytes())
            thread = state["root_thread_id"]
            info, requests = inspect_thread(
                bundle,
                state,
                thread,
                [t["turnId"] for t in turns if t["threadId"] == thread],
                model,
                effort,
                local,
                values["seal"],
            )
            key = name if thread == roots[0] else "clear"
            if key == "start" and not local:
                (summary,) = state["compaction_requests"].values()
                post = len(info["history"][ids[0]]) + len(info["history"][ids[1]])
                checks["remoteSummary"] = check_remote_summary(
                    bundle, summary, steps[3], model, instructions, markers, requests[post]
                )
            else:
                checks[key + ".noRemoteSummary"] = not state["compaction_requests"]
            history.update(info.pop("history"))
            actions.update(info.pop("actions"))
            observations[key] = info
            for field in ("sender", "wire", "receipt"):
                checks[key + "." + field] = info[field]
        checks[name + ".preview"] = check_preview(run, history[ids[0]][0])
        if name == "start":
            checks["clear.empty"] = fresh_thread(history[ids[4]][0])
        for i, stage in enumerate(stages):
            if stage in ("startup", "compact", "clear"):
                branch = []
            if stage == "compact":
                # The local summarizer retains earlier human text, then its summary.
                prefix = [
                    p
                    for r, _, parts in history[ids[2]][0]
                    if r == "user"
                    for p in parts
                    if not p.startswith("<environment_context>")
                ][:-1]
                checks["retainedInputs"] = prefix[:2] == prompts[:2] and len(prefix) == (
                    3 if local else 2
                )
                if local:
                    checks["localSummary"] = (
                        prefix[:2] == prompts[:2]
                        and len(prefix) == 3
                        and prefix[-1].endswith("Summary.")
                    )
                branch.extend(("user", text) for text in prefix)
            group = [h["marker"] for h in events[3 * i : 3 * i + 3]]
            branch.append(("developer", group[0]))
            for j in range(2):
                index = 2 * i + j
                tid = ids[index]
                branch.extend([("user", prompts[index]), ("developer", group[j + 1])])
                checks[f"{stage}.history{j}"] = len(history[tid]) >= 2 and all(
                    check_history(items, instructions, markers, branch) for items in history[tid]
                )
                if stage not in ("startup", "compact") or j == 1:
                    checks[f"{stage}.pwd{j}"] = actions[tid] == [("pwd", 0, str(work) + "\n")]
                else:
                    checks[stage + ".access"] = check_access(
                        actions[tid], list(map(str, paths)), files
                    )
            if stage == "compact":
                saved = branch.copy()
        if name == "start":
            branch = saved
    checks["threads"] = len(threads) == 3
    return {
        "version": version,
        "model": model,
        "effort": effort,
        "local": local,
        "checks": checks,
        "observations": observations,
        "failed": [k for k, v in checks.items() if not v],
        "terminated": [name for name in STAGES if (runs / name / "terminated").exists()],
        "billing": "unproved",
    }


if __name__ == "__main__":
    if sys.argv[1] == "plan":
        plan(Path(sys.argv[2]), sys.argv[3])
    else:
        directory = Path(sys.argv[2])
        try:
            result = grade(
                directory,
                Path(sys.argv[3]),
                *sys.argv[4:],
                local=bool(os.environ.get("CODEX_TRIAL_PROGRAM")),
            )
        except (
            ValueError,
            KeyError,
            IndexError,
            TypeError,
            OSError,
            AttributeError,
            StopIteration,
        ) as exc:
            print(f"Incomplete evidence: {type(exc).__name__}", file=sys.stderr)
            result = {"failed": ["complete"]}
        (directory / "report.json").write_text(json.dumps(result, indent=2))
        print("codex-trial: continuation failures", result["failed"])
        sys.exit(int(bool(result["failed"])))
