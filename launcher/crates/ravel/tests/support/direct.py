"""Execute the direct adapters' declarations with native transcript entries."""

import json
import os
import subprocess
import sys
import time
import tomllib
from collections.abc import Callable
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
from typing import Any

kind, *args = sys.argv[1:]
claude = kind == "claude"
record = Path(os.environ["RAVEL_SKILL_DELIVERY"])
assert "RAVEL_SKILL_DIRECTORIES" not in os.environ
delivery = json.loads(record.read_text())
writing = len(delivery["applied"]) > 1
off = Path.home() / ".local/state/technical-communication/off"
plugins: Path | None = None
if claude:
    hooks = json.loads(args[args.index("--settings") + 1])["hooks"]
    system = Path(args[args.index("--append-system-prompt-file") + 1]).read_text()
    plugins = Path(args[args.index("--plugin-dir") + 1])
else:
    options = tomllib.loads("\n".join(args[i + 1] for i, arg in enumerate(args) if arg == "-c"))
    hooks = options["hooks"]
    system = options["developer_instructions"]
    assert len(hooks["state"]) == 7

assert "purple ledger" in system and "Private body" not in system
assert [s["id"] for s in delivery["available"]] == ["one:guide", "two:guide"]
for skill in delivery["available"]:
    name = skill["id"].split(":")[0]
    listing = (
        (plugins / name / "skills/guide/SKILL.md").read_text() if plugins is not None else system
    )
    assert skill["file"] in listing and "Guide from " + name in listing
    assert (Path(skill["directory"]) / "resource.txt").read_text() == "resource from " + name

transcript = Path("history.jsonl").resolve()
turn = "opening"


def call(event: str, **fields: Any) -> dict[str, Any]:
    (group,) = hooks[event]
    (handler,) = group["hooks"]
    if claude:
        argv = [handler["command"], *handler["args"]]
    else:
        argv = ["/bin/sh", "-c", handler["command"]]
    payload = dict(
        session_id="root",
        hook_event_name=event,
        cwd=os.getcwd(),
        transcript_path=str(transcript),
        **fields,
    )
    if claude:
        payload.update(prompt_id=turn)
    else:
        payload.update(turn_id=turn, model="test")
    output = subprocess.run(
        argv, input=json.dumps(payload), text=True, check=True, capture_output=True, timeout=15
    )
    return json.loads(output.stdout or "{}")


def append(role: str, text: str, *, feedback: bool = False) -> None:
    if claude:
        content = text if role == "user" else [{"type": "text", "text": text}]
        entry = {
            "type": role,
            "isMeta": feedback,
            "message": {"role": role, "content": content, "model": "test"},
        }
    else:
        part = {"type": "input_text" if role == "user" else "output_text", "text": text}
        entry = {
            "type": "response_item",
            "payload": {
                "type": "message",
                "role": role,
                "content": [part],
                "internal_chat_message_metadata_passthrough": {"turn_id": turn},
            },
        }
    with transcript.open("a") as stream:
        print(json.dumps(entry), file=stream)


def admit() -> None:
    output = call("UserPromptSubmit", prompt="task")
    context = output["hookSpecificOutput"]["additionalContext"]
    assert context.startswith("extra-prompt") and "resource from" not in context
    if writing:
        assert "The human's message arrives in a session" in context
    append("user", "task")


def stop(text: str) -> dict[str, Any]:
    return call("Stop", last_assistant_message=text, stop_hook_active=False)


def during_check(text: str, submit: Callable[[], None]) -> dict[str, Any]:
    with ThreadPoolExecutor(1) as pool:
        Path("checking").unlink(missing_ok=True)
        Path("wait").touch()
        pending = pool.submit(stop, text)
        try:
            deadline = time.monotonic() + 8
            while not Path("checking").exists():
                assert time.monotonic() < deadline
                time.sleep(0.01)
            submit()
        finally:
            Path("wait").unlink()
        return pending.result()


def replies() -> list[tuple[list[str], bool]]:
    events = [json.loads(line) for line in Path("received").read_text().splitlines()]
    return [(e["texts"], e["afterBlock"]) for e in events if e["event"] == "reply"]


def feedback(reason: str) -> None:
    text = (
        "Stop hook feedback: " + reason
        if claude
        else f'<hook_prompt hook_run_id="h">{reason}</hook_prompt>'
    )
    append("user", text, feedback=True)


def ask(name: str, text: str) -> dict[str, Any]:
    tool = "AskUserQuestion" if claude else "request_user_input"
    assert hooks["PreToolUse"][0]["matcher"] == tool
    return call(
        "PreToolUse",
        tool_name=tool,
        tool_use_id=name,
        tool_input={
            "questions": [{"header": "Choice", "question": text, "options": [{"label": "Blue"}]}]
        },
    )


startup = call("SessionStart", source="startup")["hookSpecificOutput"]["additionalContext"]
assert startup.startswith("extra-session-start")
admit()
child = call("SubagentStart", agent_id="first")["hookSpecificOutput"]["additionalContext"]
assert str(record) in child and "extra-delegate-start" in child
if writing:
    for context in (startup, child):
        assert "writes its natural language by the" in context
append("assistant", "before the child")
assert not stop("before the child")
assert replies() == []
for _ in range(2):
    assert not call("SubagentStop", agent_id="first", last_assistant_message="Child answer")
coded = "Take B1 or B2?"
denial = ask("ask", coded)["hookSpecificOutput"]
assert denial["permissionDecision"] == "deny"
reason = denial["permissionDecisionReason"]
assert "one:check\nrevise question" in reason
Path("allow").touch()
if writing:
    assert "writing-in-controlled-english stopped this question" in reason
    off.touch()
    assert not ask("off", coded)
    off.unlink()
assert not ask("retry", "Which colour?")
first = "We keep plan-k1 open. Then plan-k2 and plan-k3 follow."
append("assistant", first)
block = stop(first)
assert block["decision"] == "block" and "one:check\nrevise reply" in block["reason"]
if writing:
    assert "writing-in-controlled-english held the end of this turn" in block["reason"]
assert not stop(first)
feedback(block["reason"])
append("assistant", "B")
tool = "Write" if claude else "apply_patch"
assert tool in hooks["PostToolUse"][0]["matcher"].split("|")
Path("file").write_text("x")
if claude:
    change = {"file_path": "file", "content": "x"}
else:
    Path("old").write_text("y")
    Path("old").rename("moved")
    change = {
        "command": "*** Begin Patch\n*** Add File: file\n+x\n*** Update File: old\n"
        "*** Move to: moved\n@@\n-z\n+y\n*** Update File: file\n@@\n-x\n+x\n*** End Patch"
    }
write = call("PostToolUse", tool_name=tool, tool_use_id="edit", tool_input=change)
assert write["hookSpecificOutput"]["additionalContext"] == "extra-after-write"
assert not call("PostToolUse", tool_name=tool, tool_use_id="edit", tool_input=change)
assert not call("PostToolUse", tool_name=tool, tool_use_id="empty", tool_input={})
admit()
if claude:
    # An internal summariser can inherit a named session's agent type.
    call(
        "SubagentStop",
        agent_id="summary",
        agent_type="general-purpose",
        last_assistant_message="Summary",
    )
    assert "Summary" not in Path("received").read_text()
call("SessionStart", source="compact")
append("assistant", "C")
call("SubagentStart", agent_id="cancelled")
assert not stop("C")
assert len(replies()) == 1
assert not call("SubagentStop", agent_id="cancelled", last_assistant_message=None)
second = stop("C")
assert replies() == [(["before the child", first], False), (["B", "C"], True)], replies()
assert not second, second
# A replay after settlement must not deliver the old answer again.
call("SubagentStop", agent_id="first", last_assistant_message="Child answer")
call("SubagentStop", agent_id="cancelled", last_assistant_message="Late answer")

# Input held until the previous verdict opens a new turn. An identical
# correction with a different position in the transcript is still a reply.
turn = "queued"
admit()
if claude:
    call("SubagentStop", agent_id="cancelled", last_assistant_message="Late answer")
    assert not call("SubagentStart", agent_id="first")
    call("SubagentStop", agent_id="first", last_assistant_message="Child answer")
if not claude:
    turn = "opening"
    call("SubagentStop", agent_id="first", last_assistant_message="Child answer")
    turn = "follow-up"
    for _ in range(2):
        call("SubagentStop", agent_id="first", last_assistant_message="New answer")
    turn = "queued"
append("assistant", "D")
feedback(stop("D")["reason"])
assert replies()[-1] == (["D"], False)
append("assistant", "D")
assert not stop("D")
assert replies()[-1] == (["D"], True), replies()

# Admit new work while handlers are running. Do not act on their old verdict.
turn = "joining"
admit()
append("assistant", "before")
assert not during_check("before", admit)
append("assistant", "after")
assert stop("after")["decision"] == "block"
assert replies()[-1] == (["before", "after"], False), replies()

feedback("revise reply")
append("assistant", "fixed")
assert not stop("fixed")
if claude:
    # In the interactive terminal the prompt hook runs on enqueue. Only
    # after the old turn settles does the queued input get its own ID.
    def queue_record(operation: str, content: str = "next") -> None:
        record = {"type": "queue-operation", "operation": operation, "sessionId": "root"}
        if operation != "dequeue":
            record["content"] = content
        with transcript.open("a") as stream:
            print(json.dumps(record), file=stream)

    def enqueue() -> None:
        if turn == "first-check":
            # Claude can flush the opening turn's metadata while Stop waits.
            with transcript.open("a") as stream:
                for kind in (
                    "last-prompt",
                    "mode",
                    "permission-mode",
                    "session-owner",
                    "atis-latch",
                ):
                    print(json.dumps({"type": kind, "sessionId": "root"}), file=stream)
        assert call("UserPromptSubmit", prompt="next")["hookSpecificOutput"]
        queue_record("enqueue")

    turn = "holding"
    admit()
    append("assistant", "Apple")
    feedback(stop("Apple")["reason"])
    append("assistant", "Berry")
    assert not during_check("Berry", enqueue)
    assert replies()[-1] == (["Berry"], True)
    turn = "fresh"
    queue_record("dequeue")
    append("user", "next")
    append("assistant", "Cherry")
    fresh = stop("Cherry")
    assert replies()[-1] == (["Cherry"], False), replies()[-1]
    feedback(fresh["reason"])
    append("assistant", "done")
    assert not stop("done")

    turn = "first-check"
    admit()
    append("assistant", "Dawn")
    issued = during_check("Dawn", enqueue)
    assert issued["decision"] == "block"
    feedback(issued["reason"])
    append("assistant", "fixed")
    assert not stop("fixed")
    assert replies()[-1] == (["fixed"], True)
    turn = "after-correction"
    queue_record("dequeue")
    append("user", "next")
    append("assistant", "Echo")
    feedback(stop("Echo")["reason"])
    assert replies()[-1] == (["Echo"], False)
    append("assistant", "end")
    assert not stop("end")

    # Send now restarts the correction with both feedback and new input.
    # The new prompt ID and false native flag do not restore the allowance.
    turn = "send-now"
    admit()
    append("assistant", "Frost")
    feedback(during_check("Frost", enqueue)["reason"])
    turn = "restarted"
    queue_record("dequeue")
    append("user", "next")
    append("assistant", "fixed and Gale")
    assert not stop("fixed and Gale")
    assert replies()[-1] == (["fixed and Gale"], True), replies()[-1]
    assert not stop("fixed and Gale")

    # Claude Code 2.1.322 submits system messages through the prompt hook.
    def notice(text: str, origin: dict[str, Any]) -> None:
        with ThreadPoolExecutor() as pool:
            submission = pool.submit(call, "UserPromptSubmit", prompt=text)
            time.sleep(0.15)  # The transcript writer lags the callback.
            queue_record("enqueue", text)
            queue_record("dequeue")
            assert not submission.result()
        # Claude records the origin only once the prompt hook has returned.
        write_notice(text, origin)
        assert not call("UserPromptSubmit", prompt=text)

    def write_notice(text: str, origin: dict[str, Any]) -> None:
        with transcript.open("a") as stream:
            print(
                json.dumps(
                    {
                        "type": "user",
                        "sessionId": "root",
                        "promptId": turn,
                        "promptSource": "system",
                        "isMeta": origin["kind"] == "peer",
                        "origin": origin,
                        "message": {"role": "user", "content": text},
                    }
                ),
                file=stream,
            )

    turn = "background"
    admit()
    for name, before, after in [("late", "Silver", "Amber"), ("again", "Copper", "Gold")]:
        call("SubagentStart", agent_id=name)
        append("assistant", before)
        tasks = [{"type": "subagent", "id": name, "status": "running", "description": name}]
        assert not call("Stop", last_assistant_message=before, background_tasks=tasks)
        agent = Path(name + ".jsonl")
        answer = "report " + name
        use = {
            "type": "tool_use",
            "name": "SubagentHandback",
            "id": "send",
            "input": {"message": answer},
        }
        result = {"type": "tool_result", "tool_use_id": "send"}
        fields = {"agent_id": name, "agent_transcript_path": str(agent), "background_tasks": tasks}

        with ThreadPoolExecutor() as pool, agent.open("w") as stream:
            pending = pool.submit(call, "SubagentStop", **fields)
            time.sleep(0.15)
            for role, part in [("assistant", use), ("user", result)]:
                print(
                    json.dumps(
                        {
                            "type": role,
                            "agentId": name,
                            "sessionId": "root",
                            "message": {"content": [part]},
                            "toolUseResult": {"success": True} if role == "user" else None,
                        }
                    ),
                    file=stream,
                )
        assert not pending.result()
        assert not call("SubagentStop", **fields)
        assert answer in Path("received").read_text()
        turn = "wake-" + name
        notice(
            f'<agent-message from="{name}">\n{answer}\n</agent-message>',
            {"kind": "peer", "handback": True, "from": name, "senderTaskId": name, "body": answer},
        )
        append("assistant", after)
        outcome = call(
            "Stop", last_assistant_message=after, background_tasks=[], stop_hook_active=False
        )
        assert replies()[-1] == ([before, after], name == "again")
        if name == "late":
            feedback(outcome["reason"])
        else:
            assert not outcome

    turn = "cancel-background"
    admit()
    call("SubagentStart", agent_id="third")
    append("assistant", "Bronze")
    tasks = [{"type": "subagent", "id": "third", "status": "running", "description": "Read file"}]
    assert not call("Stop", last_assistant_message="Bronze", background_tasks=tasks)
    turn = "cancel-notification"
    cancelled = 'Background agent "Read file" was stopped by the user.'
    notice(cancelled, {"kind": "task-notification"})
    append("assistant", "Stopped")
    assert not call("Stop", last_assistant_message="Stopped", background_tasks=tasks)
    outcome = call("Stop", last_assistant_message="Stopped", background_tasks=[])
    assert replies()[-1] == (["Bronze", "Stopped"], False)
    assert not call("SubagentStop", agent_id="third", last_assistant_message="Late")
    feedback(outcome["reason"])
    call("SubagentStart", agent_id="fourth")
    append("assistant", "Zinc")
    tasks[0]["id"] = "fourth"
    assert not call("Stop", last_assistant_message="Zinc", background_tasks=tasks)
    turn = "panel-notification"
    killed = (
        "<task-notification>\n<task-id>fourth</task-id>\n<tool-use-id>use</tool-use-id>\n"
        "<output-file>file</output-file>\n<status>killed</status>\n"
        '<summary>Agent "Read file" was stopped by user</summary>\n</task-notification>'
    )
    notice(killed, {"kind": "task-notification"})
    append("assistant", "Cancelled")
    assert not call(
        "Stop", last_assistant_message="Cancelled", background_tasks=[], stop_hook_active=False
    )
    assert replies()[-1] == (["Zinc", "Cancelled"], True)
    assert not call("SubagentStop", agent_id="fourth", last_assistant_message="Late")
    turn = "human"
    # An earlier pair must not classify a newer human enqueue as a notice.
    queue_record("enqueue", cancelled)
    queue_record("dequeue")
    queue_record("enqueue", cancelled)
    assert call("UserPromptSubmit", prompt=cancelled)["hookSpecificOutput"]
    queue_record("dequeue")
    append("user", cancelled)
    append("assistant", "Human")
    feedback(stop("Human")["reason"])
    append("assistant", "Done")
    assert not stop("Done")

if not claude:
    # A pending correction cannot carry over to the next user turn.
    turn = "aborted"
    admit()
    append("assistant", "Draft")
    feedback(stop("Draft")["reason"])
    call("SubagentStart", agent_id="unfinished")
    append("assistant", "Waiting")
    assert not stop("Waiting")

    turn = "interrupt"
    admit()
    append("assistant", "Silver")
    activity = {
        "type": "item_completed",
        "thread_id": "root",
        "turn_id": turn,
        "item": {"type": "SubAgentActivity", "kind": "interrupted", "agent_thread_id": "pine"},
    }
    # The parent can attempt to finish before the child start hook runs.
    with transcript.open("a") as stream:
        spawned = activity | {"item": activity["item"] | {"kind": "started"}}
        print(json.dumps({"type": "event_msg", "payload": spawned}), file=stream)
    assert not stop("Silver") and replies()[-1] == (["Draft"], False)
    call("SubagentStart", agent_id="pine")
    for change in (
        {"thread_id": "other"},
        {"turn_id": "old"},
        {"item": activity["item"] | {"kind": "started"}},
        {"item": activity["item"] | {"agent_thread_id": "other"}},
        {},
    ):
        with transcript.open("a") as stream:
            print(json.dumps({"type": "event_msg", "payload": activity | change}), file=stream)
        result = stop("Silver")
        if change:
            assert not result and replies()[-1] == (["Draft"], False)
    assert result.get("decision") == "block", replies()
    assert replies()[-1] == (["Silver"], False)
    call("SubagentStop", agent_id="pine", last_assistant_message="Too late")
    feedback(result["reason"])
    # During correction a false native flag must not restore the block.
    call("SubagentStart", agent_id="maple")
    append("assistant", "Copper")
    for kind in ("started", "completed"):
        item = activity["item"] | {"kind": kind, "agent_thread_id": "maple"}
        with transcript.open("a") as stream:
            print(
                json.dumps({"type": "event_msg", "payload": activity | {"item": item}}), file=stream
            )
        if kind == "started":
            assert not stop("Copper")
            assert replies()[-1] == (["Silver"], False)
            call("SubagentStop", agent_id="maple", last_assistant_message="Indigo")
    append("assistant", "Gold")
    assert not stop("Gold")
    assert replies()[-1] == (["Copper", "Gold"], True)

turn = "cancel"
admit()
call("SubagentStart", agent_id="no-answer")
append("assistant", "earlier")
assert not stop("earlier")
assert not call("SubagentStop", agent_id="no-answer", last_assistant_message=None)
assert stop("earlier")["decision"] == "block"
assert replies()[-1] == (["earlier"], False)
append("assistant", "without feedback")
assert not stop("without feedback")
assert replies()[-1] == (None, True), replies()
events = [json.loads(line) for line in Path("received").read_text().splitlines()]
expected = ["file"] if claude else ["file", "moved"]
assert [e["paths"] for e in events if e["event"] == "after-write"] == [
    [str(Path(name).resolve()) for name in expected]
]
answers = [(e["delegateId"], e["reply"]) for e in events if e["event"] == "delegate-reply"]
assert answers == [("first", "Child answer")] + (
    [("late", "report late"), ("again", "report again")]
    if claude
    else [("first", "New answer"), ("maple", "Indigo")]
), answers
state = Path(os.environ["RAVEL_TURN_STATE"])
assert state.parent.stat().st_mode & 0o777 == 0o700
Path("state-path").write_text(str(state))
state.write_text('{"children": "damaged"}')
assert not stop("corrupt")
assert replies()[-1] == (None, True)
assert not call("UserPromptSubmit", prompt="uncertain").get("decision")
append("user", "uncertain")
append("assistant", "still uncertain")
assert not stop("still uncertain")
assert replies()[-1] == (None, True)
state.unlink()
# A previous turn's feedback can still be present after losing the record.
turn = "lost"
append("user", "new")
append("assistant", "lost")
assert not stop("lost")
assert replies()[-1] == (None, True), replies()
