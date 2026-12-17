"""Damage independent observations of a file trial, including later requests."""

import copy
import json
import sys
import tempfile
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from codex_write import (
    Item,
    check_contexts,
    check_events,
    check_history,
    check_outcomes,
    check_preview,
    check_result,
    check_sender,
    check_timing,
)

contexts = [
    (
        "Write marker one.\n\nwriting-in-controlled-english check of the files you wrote:\n"
        "enabled.md: 1 finding\n  1:20 semicolon: Split.\n"
        "moved.md: 1 finding\n  1:20 semicolon: Split."
    ),
    "Write marker two.",
]
markers = ["Write marker one.", "Write marker two."]
assert check_contexts(contexts, markers)
for bad in (
    contexts[:1],
    contexts[::-1],
    [contexts[0].replace("moved.md", "old.md"), contexts[1]],
    [contexts[0].replace("semicolon:", "other:"), contexts[1]],
    [contexts[0], contexts[1] + "\n\nunexpected finding"],
):
    assert not check_contexts(bad, markers)

paths = [["/w/enabled.md", "/w/moved.md"], ["/w/disabled.md"]]
patches = [
    (
        "*** Begin Patch\n*** Add File: enabled.md\n+x\n*** Update File: old.md\n"
        "*** Move to: moved.md\n@@\n-y\n+x\n*** End Patch"
    ),
    "*** Begin Patch\n*** Add File: disabled.md\n+x\n*** End Patch",
]
posts = [
    {
        "session_id": "root",
        "cwd": "/w",
        "tool_name": "apply_patch",
        "tool_use_id": f"id{i}",
        "tool_input": {"command": patch},
        "turn_id": f"t{i}",
    }
    for i, patch in enumerate(patches)
]
events = [
    {
        "paths": p,
        "cwd": "/w",
        "sessionId": "root",
        "delegateId": None,
        "event": "after-write",
        "skill": "trial:write",
        "harness": "codex",
    }
    for p in paths
]
expected = [("t0", "id0", patches[0]), ("t1", "id1", patches[1])]
assert check_events(posts, events, expected, "root", "/w")
for key, value in (
    ("paths", paths[0][::-1]),
    ("paths", paths[0][:1]),
    ("delegateId", "child"),
    ("sessionId", "other"),
):
    assert not check_events(
        posts, [dict(events[0], **{key: value}), events[1]], expected, "root", "/w"
    )
for key, value in (
    ("tool_input", posts[1]["tool_input"]),
    ("tool_use_id", "other"),
    ("turn_id", "t1"),
    ("cwd", "/other"),
):
    assert not check_events(
        [dict(posts[0], **{key: value}), posts[1]], events, expected, "root", "/w"
    )
assert not check_events(posts, events + events[:1], expected, "root", "/w")
assert not check_events(posts + posts[:1], events, expected, "root", "/w")

writes = [("w0", ["completed", "{}"]), ("w1", ["completed", "{}"])]
reads = ["r0", "r1"]
requests = []
history = []
for index in range(4):
    requests.append((index, history.copy()))
    if index < 2:
        history += [("tool", *writes[index]), ("developer", None, [contexts[index]])]
        requests.append((index, history.copy()))
        history.append(("tool", reads[index], ["read"]))
        requests.append((index, history.copy()))


def holds(sample: list) -> bool:
    return check_history(sample, writes, reads, contexts)


assert holds(requests)
for stage in range(1, len(requests)):
    for i in range(2):
        if stage < 1 + 3 * i:
            continue
        for fault in ("missing", "duplicate", "quotation", "changed"):
            damaged = copy.deepcopy(requests)
            items = damaged[stage][1]
            pos = 3 * i + 1
            if fault == "missing":
                items.pop(pos)
            elif fault == "duplicate":
                items.append(items[pos])
            elif fault == "quotation":
                items[pos] = ("assistant", None, [contexts[i]])
            else:
                items[pos - 1][2][0] += " changed"
            assert not holds(damaged), (stage, i, fault)
for stage in (1, 2, 4, 5):
    assert not holds(requests[:stage] + requests[stage + 1 :])
assert not holds(requests[:6])


settings = [("parent", i, "model", "medium", "OpenAI") for i in (0, 0, 0, 1, 1, 1, 2, 2, 3, 3)]
assert check_sender(settings, "parent", "model", "medium")
for bad_row in (
    ("child", 0, "model", "medium", "OpenAI"),
    ("parent", 2, "model", "medium", "OpenAI"),
    ("parent", 0, "wrong", "medium", "OpenAI"),
    ("parent", 0, "model", "high", "OpenAI"),
    ("parent", 0, "model", "medium", "other"),
):
    assert not check_sender([bad_row, *settings[1:]], "parent", "model", "medium")
assert not check_sender(settings[:-1], "parent", "model", "medium")

files = {
    "enabled.md": True,
    "moved.md": True,
    "disabled.md": True,
    "old.md": False,
    "missing.md": False,
    "denied.md": False,
}
errors = [
    "apply_patch verification failed: missing.md: No such file or directory",
    "patch rejected: writing outside of the project",
]
assert all(check_outcomes(files, errors).values())
for name, value in files.items():
    assert not all(check_outcomes({**files, name: not value}, errors).values())
for broken in (errors[::-1], errors[:1], ["unrelated", errors[1]]):
    assert not all(check_outcomes(files, broken).values())

# A duplicated fragment can be hidden by a check of the complete context alone.
damaged = copy.deepcopy(requests)
damaged[1][1].append(("developer", None, [markers[0]]))
assert not holds(damaged)


assert check_timing([0, 2, 4, 6, 8, 10, 12, 14], requests, ["w0", "w1"], [1, 7])
assert not check_timing([0, 2, 4, 6, 8, 10, 12, 14], requests, ["w0", "w1"], [1, 5])
original = "Exit code: 0\nWall time: 0.1 seconds\nOutput:\nSuccess. Updated the following files:\nA disabled.md\n"
assert check_result(original, [original], False, 1)
assert check_result(original, ["Script completed\n", "{}"], True, 1)
assert not check_result(original, [original[:-2]], False, 1)
assert not check_result(original, ["Script completed\n", "altered"], True, 1)
assert not check_result(
    original.replace("disabled", "other"), ["Script completed\n", "{}"], True, 1
)

with tempfile.TemporaryDirectory() as directory:
    run = Path(directory)
    (run / "delivery").mkdir()
    (run / "delivery/delivery.json").write_text('{"instructions":"Rules"}')
    (run / "delivery-path").write_text("/record")
    (run / "delivery-env").write_text("/record")
    (run / "task").write_text("Trial")
    nonce = "a" * 32
    prompt = f"BEGIN RAVEL CALLER TASK {nonce}\nTrial\nEND RAVEL CALLER TASK {nonce}\n"
    (run / "prompt").write_text(prompt)
    (run / "argv").write_text(f'developer_instructions="Rules"\0--\0{prompt}\0')
    preview = {
        "commandLine": {"args": ["developer_instructions=<skill-text>", "--", "<prompt>"]},
        "prompt": [{"text": prompt.replace(nonce, "b" * 32), "bytes": len(prompt)}],
        "delivery": {"recordPath": "/record", "fullSkillSupport": {"given": True}},
    }
    (run / "preview.json").write_text(json.dumps(preview))
    first: list[Item] = [("developer", None, ["Rules"]), ("user", None, [prompt])]
    assert check_preview(run, first)
    assert not check_preview(run, first[1:])
    assert not check_preview(run, first[:1])
    (run / "task").write_text("Different")
    assert not check_preview(run, first)


def test_attempts_and_reads() -> None:
    from codex_write import check_attempts, check_reads

    turns = ["t0", "t1", "t2", "t3"]
    calls = [
        *expected,
        ("t2", "id2", "*** Update File: missing.md"),
        ("t3", "id3", "*** Add File: /outer/denied.md"),
    ]
    statuses = ["completed", "completed", "failed", "failed"]
    assert check_attempts(calls, statuses, turns, Path("/outer"))
    assert not check_attempts(calls, statuses, turns, Path("/different"))
    assert not check_attempts(calls, statuses[::-1], turns, Path("/outer"))
    assert not check_attempts(calls[::-1], statuses, turns, Path("/outer"))

    commands = [
        {
            "id": f"read{i}",
            "exitCode": 0,
            "command": f"cat {name}.md",
            "aggregatedOutput": "The server is ready; the client can start.\n",
        }
        for i, name in enumerate(("enabled", "disabled"))
    ]
    read_calls = [
        {"tool_call_id": f"read{i}", "started_by_codex_turn_id": turns[i]} for i in range(2)
    ]
    assert check_reads(commands, read_calls, turns)
    for key, bad in (
        ("exitCode", 1),
        ("id", "other"),
        ("aggregatedOutput", ""),
        ("command", "cat other"),
    ):
        assert not check_reads([dict(commands[0], **{key: bad}), commands[1]], read_calls, turns)


test_attempts_and_reads()


def test_tool_result() -> None:
    from codex_write import tool_result

    assert tool_result("call", {"type": "error", "error": "failed"}) == ("call", ["failed"])
    direct = {"call_id": "edit", "output": "full result"}
    assert tool_result("edit", {"response_item": direct}) == ("edit", ["full result"])
    nested = {"call_id": "exec", "output": [{"text": "completed"}, {"text": "{}"}]}
    assert tool_result("exec", {"response_item": nested}) == ("exec", ["completed", "{}"])


test_tool_result()


def test_input_history() -> None:
    from codex_write import check_input_history

    prompts = ["first", "next", "third", "last"]
    added = ["startup\n\nrules", "p0\n\nreminder", "p1", "p2", "p3"]
    sample = []
    items: list[Item] = [("developer", None, [added[0]])]
    for turn, prompt in enumerate(prompts):
        items.extend([("user", None, [prompt]), ("developer", None, [added[turn + 1]])])
        sample.append((turn, items.copy()))
        items.append(("tool", str(turn), ["output"]))
        sample.append((turn, items.copy()))
    assert check_input_history(sample, prompts, added)
    for stage, (_, entries) in enumerate(sample):
        for index, (role, _, parts) in enumerate(entries):
            if role == "tool":
                continue
            for replacement in (
                [],
                [entries[index], entries[index]],
                [("assistant", None, parts)],
                [(role, None, [parts[0] + " changed"])],
            ):
                broken = copy.deepcopy(sample)
                broken[stage][1][index : index + 1] = replacement
                assert not check_input_history(broken, prompts, added), (stage, index)
    for extra in [("developer", None, ["p3"]), ("user", None, ["invented"])]:
        assert not check_input_history([(0, sample[0][1] + [extra]), *sample[1:]], prompts, added)
    assert not check_input_history(sample[:-2], prompts, added)
    assert not check_input_history(sample, prompts, added[:-1])
    assert not check_input_history(sample, prompts, [*added[:-1], ""])
    for replay in ("rules", "reminder", "p0"):
        last_turn, last = sample[-1]
        duplicate = (last_turn, [*last, ("developer", None, [replay])])
        assert not check_input_history([*sample[:-1], duplicate], prompts, added)


test_input_history()


def test_inputs() -> None:
    from codex_write import check_inputs

    prompts = ["first", "next", "third", "last"]
    turns = ["a", "b", "c", "d"]
    common = {"session_id": "root", "cwd": "/w"}
    native = [
        dict(common, hook_event_name="SessionStart", source="startup"),
        *(
            dict(common, hook_event_name="UserPromptSubmit", prompt=p, turn_id=t)
            for p, t in zip(prompts, turns)
        ),
    ]
    base = {
        "sessionId": "root",
        "cwd": "/w",
        "delegateId": None,
        "skill": "trial:write",
        "harness": "codex",
    }
    hooks = [
        dict(base, event="session-start", source="startup"),
        *[dict(base, event="prompt", source=None) for _ in prompts],
    ]

    def valid(payloads: list[dict], objects: list[dict]) -> bool:
        return check_inputs(payloads, objects, prompts, turns, "root", "/w")

    assert valid(native, hooks)
    assert not check_inputs(native[:1], hooks[:1], [], [], "root", "/w")
    for i in range(len(native)):
        for evidence in (native, hooks):
            for change in ([], [evidence[i]] * 2):
                broken = evidence[:i] + change + evidence[i + 1 :]
                assert not (valid(broken, hooks) if evidence is native else valid(native, broken))
    for key, value in (("prompt", "wrong"), ("turn_id", "b"), ("session_id", "child")):
        assert not valid([native[0], dict(native[1], **{key: value}), *native[2:]], hooks)
    assert not valid([dict(native[0], source="resume"), *native[1:]], hooks)
    for key, value in (("delegateId", "child"), ("skill", "available"), ("source", "resume")):
        assert not valid(native, [dict(hooks[0], **{key: value}), *hooks[1:]])


test_inputs()


def test_wire_history() -> None:
    from codex_write import check_wire_history

    def message(role: str, text: str) -> dict:
        return {"role": role, "content": [{"type": "input_text", "text": text}]}

    first = {"input": [message("user", "input"), message("developer", "context")]}
    delta = {"input": [message("developer", "write")], "previous_response_id": "answer"}
    full = {"input": first["input"] + delta["input"]}
    start: list[Item] = [("user", None, ["input"]), ("developer", None, ["context"])]
    sample = [(0, start), (0, [*start, ("developer", None, ["write"])])]
    for second in (full, delta):
        assert check_wire_history([first, second], ["answer", "end"], sample)
    for broken in (
        dict(delta, previous_response_id="other"),
        dict(delta, input=[]),
        dict(full, previous_response_id="answer"),
        {"input": first["input"][1:]},
    ):
        assert not check_wire_history([first, broken], ["answer", "end"], sample)


test_wire_history()
