"""Account-free comparison with the published Codex ACP adapter. Trial use only."""

import hashlib
import json
import subprocess
import sys
import tarfile
import tempfile
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from codex_acp_client import CONTINUE, same_turn
from codex_write import rows


def admitted(requests: list[dict], root: str, turn: str, text: str) -> bool:
    return any(
        req["client_metadata"]["thread_id"] == root
        and req["client_metadata"]["turn_id"] == turn
        and any(
            item.get("role") == "user" and any(part.get("text") == text for part in item["content"])
            for item in req["input"]
        )
        for req in requests
    )


def child_updates(updates: list[dict], root: str, agents: list[str], replies: list[str]) -> bool:
    if len(replies) > len(agents):
        return False
    children = [f"{root}:subagent:{a}" for a in agents]
    idle = [
        (u["sessionId"], u["state"]["stopReason"])
        for u in updates
        if u["sessionUpdate"] == "subagent_update" and u.get("state", {}).get("state") == "idle"
    ]
    answers = [
        (u["senderSessionId"], u["content"])
        for u in updates
        if u["sessionUpdate"] == "session_message" and u.get("recipientSessionId") == root
    ]
    return idle == [
        (child, "end_turn" if i < len(replies) else "cancelled") for i, child in enumerate(children)
    ] and answers == [
        (children[i], [{"type": "text", "text": text}]) for i, text in enumerate(replies)
    ]


def revised_only(messages: list[dict]) -> bool:
    forms = [m for m in messages if m.get("method") == "elicitation/create"]
    if len(forms) != 1:
        return False
    form = forms[0]
    colour = form["params"]["requestedSchema"]["properties"]["colour"]
    return (
        form["params"]["toolCallId"] == "call_1"
        and colour["title"] == "Which colour for the wall?"
        and [opt["const"] for opt in colour["oneOf"]][:2] == ["Red", "Blue"]
        and [
            m["result"]
            for m in messages
            if m.get("sent") and m.get("id") == form["id"] and "result" in m
        ]
        == [{"action": "accept", "content": {"colour": "Blue"}}]
    )


def response(messages: list[dict], request: dict) -> dict:
    (reply,) = [
        m
        for m in messages
        if m.get("id") == request["id"] and not m.get("sent") and "method" not in m
    ]
    assert request["at"] < reply["at"]
    return reply


def parent_messages(stream: list[dict], messages: list[dict], root: str) -> bool:
    """Match these single-chunk fixture messages by ID. Hook notices have no model ID."""
    native = [
        (m["params"]["item"]["id"], m["params"]["item"]["text"])
        for m in stream
        if m.get("method") == "item/completed"
        and m["params"]["threadId"] == root
        and m["params"]["item"]["type"] == "agentMessage"
    ]
    chunks = [
        m["params"]["update"]
        for m in messages
        if m.get("method") == "session/update" and m["params"]["sessionId"] == root
    ]
    return bool(native) and native == [
        (u["messageId"], u["content"]["text"])
        for u in chunks
        if u["sessionUpdate"] == "agent_message_chunk" and u.get("messageId")
    ]


def check_children(
    run: Path, scenario: str, messages: list[dict], updates: list[dict], received: list[dict]
) -> None:
    native = rows(run / "native.jsonl")
    stream = rows(run / "stream.jsonl")
    sent = rows(run / "sent.jsonl")
    start, *steps = rows(run / "steps.jsonl")
    root = start["threadId"]
    agents = [n["payload"]["agent_id"] for n in native if n["probe"] == "SubagentStart"]
    assert parent_messages(stream, messages, root)
    assert child_updates(updates, root, agents, ["Indigo", "Indigo"])
    assert sum(row["object"]["event"] == "prompt" for row in rows(run / "hooks.jsonl")) == (
        9 if scenario == "text" else 7
    )
    # A failed required check alone cannot tell us what the parent actually said.
    expected = (
        [["Silver"], ["Copper", "Silver"]]
        if scenario != "text"
        else [["Silver", "Amber", "Gold"], ["Copper", "Silver", "Amber"]]
    )
    expected += [["Silver", "Gold"], ["Copper", "Silver"], ["Silver"], ["Copper", "Silver"], []]
    for step, words in zip(steps, expected, strict=True):
        assert [
            n["payload"]["last_assistant_message"]
            for n in native
            if n["probe"] == "Stop" and n["payload"]["turn_id"] == step["turnId"]
        ] == words

    assert [m["params"]["sessionId"] for m in messages if m.get("method") == "session/cancel"] == [
        f"{root}:subagent:{a}" for a in agents[4:]
    ] + [root]
    prompts = [m for m in messages if m.get("method") == "session/prompt"]
    steers = [m for m in messages if m.get("method") == "_session/steering"]
    forwarded = [m for m in sent if m.get("method") == "turn/steer"]
    assert len(steers) == 2 and len(forwarded) == (0 if scenario == "idle" else 2)
    assert [
        n["payload"]["turn_id"]
        for n in native
        if n["probe"] == "UserPromptSubmit" and n["payload"]["prompt"] in CONTINUE
    ] == ([s["turnId"] for s in steps[:2]] if scenario == "text" else [])
    for i, steer in enumerate(steers):
        turn = steps[i]["turnId"]
        parent = stream[steps[i]["streamFrom"] : steps[i]["streamTo"]]
        assert same_turn(parent, root, turn)
        (end,) = [
            m["at"]
            for m in parent
            if m.get("method") == "turn/completed" and m["params"]["threadId"] == root
        ]
        (idle,) = [
            m["at"]
            for m in messages
            if m.get("method") == "session/update"
            and m["params"]["update"].get("sessionId") == f"{root}:subagent:{agents[i]}"
            and m["params"]["update"].get("state", {}).get("state") == "idle"
        ]
        ack = response(messages, steer)
        finish = response(messages, prompts[i])["at"]
        assert idle < steer["at"] and end < finish
        assert admitted(received, root, turn, CONTINUE[i]) == (scenario == "text")
        if scenario == "idle":
            assert finish < idle and ack["result"] == {
                "outcome": "promptRequired",
                "reason": "noRunningTurn",
            }
            continue
        call = forwarded[i]
        assert call["params"]["expectedTurnId"] == turn and call["params"]["threadId"] == root
        release = next(
            m["at"]
            for m in parent
            if m.get("method") == "hook/completed"
            and m["params"]["threadId"] == root
            and m["params"]["run"]["eventName"] == "stop"
            and m["params"]["run"]["source"] == "user"
            and m["at"] > idle
        )
        assert steer["at"] < call["at"] < ack["at"] < release < end
        if scenario == "empty":
            assert ack["result"] == {"outcome": "failed"} and not call["params"]["input"]
            assert response(stream, call)["error"]["message"] == "input must not be empty"
        else:
            assert ack["result"] == {"outcome": "injected"}
            assert response(stream, call)["result"]["turnId"] == turn
            assert any(
                r["client_metadata"]["turn_id"] == turn
                and admitted([r], root, turn, CONTINUE[i])
                and any(
                    item["type"] == "agent_message"
                    and item["content"][0]["text"].endswith("Indigo")
                    for item in r["input"]
                )
                for r in received
            )


def delegate_history(updates: list[dict], root: str, agents: list[str]) -> bool:
    # The adapter sends additional, partial link updates on both transcripts.
    # https://github.com/agentclientprotocol/codex-acp/blob/71ac83e8/docs/subagent-sessions.md#messages-between-sessions
    tasks, answers = [], []
    for u in updates:
        if u["sessionUpdate"] != "session_message":
            continue
        if u.get("recipientSessionId") == root:
            if u.get("content") != [{"type": "text", "text": "Done."}]:
                return False
            answers.append(u["senderSessionId"])
        elif u.get("content"):
            return False
        elif u.get("senderSessionId") == root and ":to:" in u["messageId"]:
            agent = u["messageId"].split(":to:")[-1]
            if u.get("recipientSessionId") != f"{root}:subagent:{agent}":
                return False
            tasks.append(agent)
    return tasks == agents and answers == [f"{root}:subagent:{a}" for a in agents]


def check_history(run: Path, scenario: str, live: list[dict], replay: list[dict]) -> None:
    root = rows(run / "steps.jsonl")[0]["threadId"]
    hooks = rows(run / "hooks.jsonl")
    markers = [e["marker"] for e in hooks]
    assert markers and replay
    for updates in (live, replay):
        assert all(m not in json.dumps(updates) for m in markers)
        assert sum(u.get("title") == "Compact conversation" for u in updates) == (
            2 if scenario == "delegates" else 1
        )
        if scenario == "delegates":
            agents = [
                h["object"]["delegateId"] for h in hooks if h["object"]["event"] == "delegate-start"
            ]
            assert len(set(agents)) == len(agents) == 2
            assert delegate_history(updates, root, agents * 3)
            if updates is live:
                assert child_updates(live, root, agents * 3, ["Done."] * 6)
        else:
            (edit,) = [u for u in updates if u.get("kind") == "edit"]
            assert {Path(c["path"]).name for c in edit["content"]} == {"enabled.md", "moved.md"}
            assert any(
                u.get("toolCallId") == edit["toolCallId"] and u.get("status") == "completed"
                for u in updates
            )


def compare(report: Path, received: list[dict], status: int, scenario: str) -> None:
    from codex_children_local import check_children as check_native_children
    from codex_turns_local import check_turns
    from codex_write_local import check_delegates, check_pending

    run = report / ("runs/start" if scenario == "delegates" else "runs/write")
    messages = rows(run / "acp.jsonl")
    init = response(messages, messages[0])["result"]
    assert init["agentInfo"]["version"] == "2.13.0" and init["_meta"]["sessionRead"]["supported"]
    prompts = [m for m in messages if m.get("method") == "session/prompt"]
    steps = rows(run / "steps.jsonl")[1:]
    assert len(prompts) == len(steps) > 0
    for prompt, step in zip(prompts, steps, strict=True):
        reason = "cancelled" if step["status"] == "interrupted" else "end_turn"
        assert response(messages, prompt)["result"]["stopReason"] == reason
    turns = [m["params"] for m in rows(run / "sent.jsonl") if m.get("method") == "turn/start"]
    assert len(turns) == len(steps)
    access = "workspaceWrite" if scenario.startswith("pending") else "readOnly"
    assert all(
        t["approvalPolicy"] == "on-request"
        and t["sandboxPolicy"]["type"] == access
        and not t["sandboxPolicy"]["networkAccess"]
        for t in turns
    )
    split = next(
        (i for i, m in enumerate(messages) if m.get("method") == "_session/read"), len(messages)
    )
    live, replay = [
        [m["params"]["update"] for m in group if m.get("method") == "session/update"]
        for group in (messages[:split], messages[split:])
    ]
    assert not any(m.get("method") == "session/request_permission" for m in messages)
    if scenario in ("pending", "delegates"):
        check_history(run, scenario, live, replay)
    if scenario.startswith("pending"):
        check_pending(report, received, status, scenario == "pending")
    elif scenario == "delegates":
        check_delegates(report, received, status)
    elif scenario.startswith("turns"):
        check_turns(report, received, status, scenario == "turns-compact")
        if scenario == "turns":
            assert revised_only(messages)
            assert [
                response(messages, m)["result"]["outcome"]
                for m in messages
                if m.get("method") == "_session/steering"
            ] == ["injected"] * 3
    else:
        check_native_children(
            report, received, status, scenario != "idle", steered=scenario == "text"
        )
        check_children(run, scenario, messages, live, received)
    print(
        f"ACP {scenario}: {len(received)} local requests. Reproduced the documented outcome.",
        flush=True,
    )


def main() -> None:
    from codex_write_local import rehearse

    # This bundle includes the SDK. CODEX_PATH selects the same binary as the direct trials.
    # https://github.com/agentclientprotocol/codex-acp/blob/71ac83e8/build.mjs
    url = "https://registry.npmjs.org/@agentclientprotocol/codex-acp/-/codex-acp-2.13.0.tgz"
    digest = "e5a78d89c049708e8d38aa121e4dbdaf30f12e8caa0ab85c65cc31c1adab6d98"
    assert subprocess.check_output(["node", "--version"]).strip() == b"v26.15.0"
    with tempfile.TemporaryDirectory(prefix="codex-acp-") as tmp:
        package = Path(tmp) / "package.tgz"
        subprocess.run(["curl", "-fsS", "--max-time", "60", "-o", str(package), url], check=True)
        if hashlib.sha256(package.read_bytes()).hexdigest() != digest:
            raise ValueError("unexpected codex-acp package digest")
        with tarfile.open(package) as archive:
            entry = archive.extractfile("package/dist/index.js")
            assert entry
            bundle = entry.read()
        for scenario in (
            "idle",
            "empty",
            "text",
            "pending-control",
            "pending",
            "delegates",
            "turns",
            "turns-compact",
        ):
            root = Path(tmp).resolve() / scenario
            root.mkdir()
            adapter = root / "adapter.mjs"
            adapter.write_bytes(bundle)
            mode = "children" if scenario in ("idle", "empty", "text") else scenario
            rehearse(root, mode, hold=scenario in ("empty", "text"), acp=scenario)
            assert adapter.read_bytes() == bundle


if __name__ == "__main__":
    main()
