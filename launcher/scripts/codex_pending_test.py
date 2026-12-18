"""Reject a late summary, a replay and a result lost on any ordinary request."""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from codex_pending import check_interval, check_retention
from codex_write import Item

selection: Item = ("developer", None, ["selected"])
result: Item = ("tool", "patch", ["completed", "{}"])
read: Item = ("tool", "read", ["contents"])
contexts = ["startup", "prompt", "write\n\nfinding", "compact", "later"]


def context(i: int) -> Item:
    return "developer", None, [contexts[i]]


def test_interval() -> None:
    assert check_interval([1, 10, 14, 16], 4, 12, (5, 9))
    assert check_interval([1, 10, 14, 16], 4, 12, None)
    for interval in [(3, 5), (5, 11), (7, 6), (12, 13)]:
        assert not check_interval([1, 10, 14, 16], 4, 12, interval)
    assert not check_interval([1, 3, 10, 14], 4, 12, None)
    assert not check_interval([1, 10, 14, 16], 4, 15, None)


def test_retention(compact: bool) -> None:
    first = [selection, context(0), context(1)]
    after = [selection, result, context(2), context(3)] if compact else first + [result, context(2)]
    history = [first, after, after + [read], after + [read, context(4)]]
    expected = contexts if compact else contexts[:3] + contexts[4:]

    def check() -> dict[str, bool]:
        return check_retention(history, "selected", expected, ("patch", result[2]), "read", compact)

    assert all(check().values())
    for i, items in enumerate(history):
        for index, entry in enumerate(items):
            history[i] = items[:index] + items[index + 1 :]
            assert not all(check().values())
            history[i] = items + [entry]
            assert not all(check().values())
        if compact and i:
            history[i] = items + [context(1)]
            assert not check()["retirement"]
        history[i] = items
    history[1] = [entry for entry in after if entry != context(2)] + [context(2)]
    if compact:
        assert not check()["writeHistory"]
    history[1] = after + [("developer", None, ["finding"])]
    assert not check()["writeHistory"]
    history[1] = [("tool", "patch", ["changed"]) if x == result else x for x in after]
    assert not check()["resultHistory"]
    history[1] = [("developer", None, ["write"]) if x == context(2) else x for x in after]
    assert not check()["writeHistory"]
    history[1] = after
    history[0] = first + [context(2)]
    assert not check()["writeHistory"]


test_interval()
test_retention(False)
test_retention(True)


def test_summary() -> None:
    from codex_pending import check_summary

    output = {"type": "custom_tool_call_output", "call_id": "patch", "output": "ok"}
    checkpoint = {"type": "compaction", "encrypted_content": "secret"}
    inputs = [
        {"role": "developer", "content": [{"text": text}]} for text in ["selected", *contexts[:3]]
    ]
    request = {"model": "model", "input": [*inputs, output]}
    first = {"input": [checkpoint]}

    def check() -> bool:
        return check_summary(request, [checkpoint], first, "model", "selected", contexts, output)

    assert check()
    for i in range(len(request["input"])):
        saved = request["input"].pop(i)
        assert not check()
        request["input"].insert(i, saved)
    first["input"] = [dict(checkpoint, encrypted_content="foreign")]
    assert not check()


test_summary()


def test_prompts() -> None:
    from codex_pending import LATER, check_prompts

    first: Item = ("user", None, ["first"])
    later: Item = ("user", None, [LATER])
    history: list[list[Item]] = [[first], [first], [first], [first, later]]
    assert check_prompts(history, "first", False)
    summary: Item = ("user", None, ["Another language model started... Summary."])
    local: list[list[Item]] = [
        history[0],
        [first, summary],
        [first, summary],
        [first, summary, later],
    ]
    assert check_prompts(local, "first", True)
    assert not check_prompts(local, "first", False)
    history[1].append(later)
    assert not check_prompts(history, "first", False)
    history[1].pop()
    history[-1].pop()
    assert not check_prompts(history, "first", False)


test_prompts()


def test_event_order() -> None:
    import json
    import tempfile

    from codex_pending import LATER, PATCH, SENTENCE, grade_events

    project = Path("/work")
    base = {"session_id": "root", "cwd": "/work"}
    start = dict(base, hook_event_name="SessionStart", source="startup")
    prompt = dict(base, hook_event_name="UserPromptSubmit", prompt="task", turn_id="t1")
    post = dict(base, hook_event_name="PostToolUse", turn_id="t1")
    patch = dict(
        post,
        tool_name="apply_patch",
        tool_use_id="p",
        tool_input={"command": PATCH},
        tool_response="success",
    )
    native = [
        start,
        prompt,
        patch,
        dict(start, source="compact"),
        dict(post, tool_name="Bash", tool_use_id="r"),
        dict(prompt, turn_id="t2", prompt=LATER),
    ]
    hook = {
        "sessionId": "root",
        "cwd": "/work",
        "delegateId": None,
        "skill": "trial:write",
        "harness": "codex",
        "source": None,
    }
    hooks = [
        dict(hook, event="session-start", source="startup"),
        dict(hook, event="prompt"),
        dict(hook, event="after-write", paths=["/work/enabled.md", "/work/moved.md"]),
        dict(hook, event="session-start", source="compact"),
        dict(hook, event="prompt"),
    ]
    sent = [
        {
            "method": "turn/start",
            "params": {
                "threadId": "root",
                "input": [{"type": "text", "text": text, "text_elements": []}],
            },
        }
        for text in ["task", LATER]
    ]
    items = [
        {"type": "fileChange", "id": "p", "status": "completed"},
        {"type": "contextCompaction"},
        {
            "type": "commandExecution",
            "id": "r",
            "command": 'cat "$RAVEL_SKILL_DELIVERY" enabled.md',
            "exitCode": 0,
            "aggregatedOutput": "record" + SENTENCE + "\n",
        },
    ]
    with tempfile.TemporaryDirectory() as tmp:
        run = Path(tmp)
        (run / "delivery").mkdir()
        (run / "delivery/delivery.json").write_text("record")
        (run / "prompt").write_text("task")
        (run / "sent.jsonl").write_text("".join(json.dumps(s) + "\n" for s in sent))
        rules = (
            Path(__file__).resolve().parents[2]
            / "skills/communication/plugins/communication/craft/writing-in-controlled-english/always-on"
        )
        instruction = (rules / "instruction.md").read_text().strip()
        reminder = (rules / "reminder.md").read_text().strip()
        finding = (
            "writing-in-controlled-english check\nenabled.md: 1 finding\nsemicolon: x\n"
            "moved.md: 1 finding\nsemicolon: x"
        )
        messages = [instruction, reminder, finding, instruction, reminder]
        names = [
            "sessionStart",
            "userPromptSubmit",
            "postToolUse",
            "sessionStart",
            "userPromptSubmit",
        ]

        def check(early: bool = False) -> dict[str, bool]:
            (run / "native.jsonl").write_text(
                "".join(json.dumps({"payload": n}) + "\n" for n in native)
            )
            (run / "hooks.jsonl").write_text(
                "".join(
                    json.dumps({"marker": f"mark{i}", "object": h}) + "\n"
                    for i, h in enumerate(hooks)
                )
            )
            stream = [
                {
                    "method": "hook/completed",
                    "params": {
                        "threadId": "root",
                        "turnId": "t2" if i == 4 else "t1",
                        "run": {
                            "source": "sessionFlags",
                            "eventName": name,
                            "entries": [{"kind": "context", "text": f"mark{i}\n\n{messages[i]}"}],
                        },
                    },
                }
                for i, name in enumerate(names)
            ]
            stream.extend(
                {
                    "method": "item/completed",
                    "params": {"threadId": "root", "turnId": "t1", "item": entry},
                }
                for entry in items
            )
            start, prompt_event, write, fresh, later, change, summary, read_event = stream
            stream = [start, prompt_event, change, write, summary, fresh, read_event, later]
            if early:
                stream[3], stream[4] = stream[4], stream[3]
            return grade_events(run, project, "root", ["t1", "t2"], stream, "p", "r", True)[0]

        assert all(check().values())
        assert not check(early=True)["completion"]
        items[2]["aggregatedOutput"] = SENTENCE + "\n"
        assert not check()["completion"]
        items[2]["aggregatedOutput"] = "record" + SENTENCE + "\n"
        native.append(prompt)
        assert not check()["inputs"]
        native.pop()
        native[3]["source"] = "resume"
        assert not check()["events"]
        native[3]["source"] = "compact"
        hooks[2]["paths"].reverse()
        assert not check()["events"]
        hooks[2]["paths"].reverse()
        messages[2] = "partial"
        assert not check()["joined"]
        messages[2] = finding
        items[0], items[1] = items[1], items[0]
        assert not check()["completion"]


test_event_order()


def test_wire_output() -> None:
    from codex_pending import outputs

    raw = {"type": "custom_tool_call_output", "call_id": "p", "output": [{"text": "original"}]}
    wire = dict(raw, id="assigned", internal_chat_message_metadata_passthrough="opaque")
    assert outputs({"input": [wire]}, "p") == [raw]
    assert outputs({"input": [dict(wire, output=[{"text": "altered"}])]}, "p") != [raw]
    assert outputs({"input": [dict(wire, call_id="other")]}, "p") == []


test_wire_output()
