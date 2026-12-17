"""Reject stale histories even when consecutive submissions are identical."""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from codex_continuations import check_access, check_events, check_history, check_summary

selection = "Applied rules and catalogue"
markers = ["start", "one", "two", "compact", "three", "four", "clear"]


def dev(s: str) -> tuple[str, None, list[str]]:
    return ("developer", None, [s])


user = ("user", None, ["same"])
base = [dev(selection), dev("compact"), user, dev("three")]
later = [*base, user, dev("four")]
expected = [("developer", "compact"), ("user", "same"), ("developer", "three")]
second = [*expected, ("user", "same"), ("developer", "four")]


def test_history() -> None:
    def holds(items: list, want: list = expected) -> bool:
        return check_history(items, selection, markers, want)

    assert holds(base) and holds(later, second)
    for i in range(len(later)):
        assert not holds(later[:i] + later[i + 1 :], second)
        assert not holds(later[:i] + [later[i]] + later[i:], second)
    for marker in ("start", "one", "two", "clear"):
        assert not holds([*base, dev(marker)])
    assert not holds([*base, user])
    assert not holds([*base[:-1], ("assistant", None, ["three"])])
    assert not holds([*base[:-1], dev("four"), user, dev("three")], second)


def test_events() -> None:
    plan = [("fork", "f", "t1", None), ("prompt", "f", "t1", "same"), ("prompt", "f", "t2", "same")]
    native = [
        dict(hook_event_name="SessionStart", session_id="f", source="fork", cwd="/work"),
        *(
            dict(
                hook_event_name="UserPromptSubmit",
                turn_id=t,
                prompt="same",
                session_id="f",
                cwd="/work",
            )
            for t in ("t1", "t2")
        ),
    ]
    hooks = [
        dict(
            sessionId="f",
            delegateId=None,
            skill="trial:observe",
            cwd="/work",
            harness="codex",
            event=e,
            source=s,
        )
        for e, s in (("session-start", "resume"), ("prompt", None), ("prompt", None))
    ]
    assert check_events(plan, native, hooks, "/work")
    for field, bad in (
        ("source", "fork"),
        ("skill", "trial:vault-word"),
        ("sessionId", "other"),
        ("delegateId", "child"),
    ):
        assert not check_events(plan, native, [dict(hooks[0], **{field: bad}), *hooks[1:]], "/work")
    assert not check_events(plan, [dict(native[0], source="resume"), *native[1:]], hooks, "/work")
    assert not check_events(plan, [native[0], native[2], native[1]], hooks, "/work")
    for i in range(3):
        assert not check_events(plan, native, hooks[:i] + hooks[i + 1 :], "/work")
        assert not check_events(plan, native, hooks[:i] + [hooks[i]] + hooks[i:], "/work")


def test_access() -> None:
    paths = ["/a/record", "/b/skill", "/b/word", "/a/secret", "/b/write"]
    data = ["record", "skill", "word"]
    calls = [(f"cat {p}", 0, s) for p, s in zip(paths[:3], data)]
    calls += [
        ("cat /a/secret", 1, "/a/secret: Permission denied"),
        ("touch /b/write", 1, "/b/write: Operation not permitted"),
    ]
    assert check_access(calls, paths, data)
    for i, (cmd, code, output) in enumerate(calls):
        for bad in [(cmd, 1 - code, output), (cmd, code, "missing"), ("cat /wrong", code, output)]:
            assert not check_access(calls[:i] + [bad] + calls[i + 1 :], paths, data)


test_history()
test_events()
test_access()


def test_summary() -> None:
    failed = dict(
        op="compact", status="failed", threadId="root", turnId="bad", streamFrom=0, streamTo=1
    )
    good = dict(
        op="compact", status="completed", threadId="root", turnId="good", streamFrom=1, streamTo=2
    )
    done = dict(
        method="item/completed",
        params=dict(threadId="root", turnId="good", item={"type": "contextCompaction"}),
    )
    assert check_summary([failed, good], [{}, done], True)
    assert not check_summary([failed, good], [{"method": "hook/completed"}, done], True)
    assert not check_summary([good], [{}, done], True)
    assert not check_summary([failed, good], [done, done], True)
    assert not check_summary([failed, good], [{}, {}], True)
    assert not check_summary([failed, dict(good, threadId="other")], [{}, done], True)


test_summary()


def test_echo() -> None:
    from codex_continuations import echoed

    raw = "Trial seal K52-example."
    assert echoed([raw], 0, raw, "K52-example")
    for mask in ("[redacted]", "[private]"):
        assert echoed(
            ['{"exit_code":0,"output":"Trial seal ' + mask + '."}'], 0, raw, "K52-example"
        )
    assert not echoed(["different"], 0, raw, "K52-example")
    assert not echoed(['{"exit_code":0,"output":"Trial seal changed."}'], 0, raw, "K52-example")
    assert not echoed(
        ['{"exit_code":0,"output":"Permission denied"}'], 1, "Permission denied", "seal"
    )


test_echo()


def test_clear() -> None:
    from codex_continuations import fresh_thread

    start = [dev(selection), dev("clear"), user, dev("one")]
    assert fresh_thread(start)
    for old in [
        ("tool", "call", ["result"]),
        ("assistant", None, ["answer"]),
        ("compaction", None, []),
    ]:
        assert not fresh_thread([old, *start])


def test_remote_summary() -> None:
    from codex_continuations import remote_input

    result = {"type": "compaction", "encrypted_content": "opaque"}
    first = {"input": [result]}
    items = [
        {"role": "developer", "content": [{"type": "input_text", "text": s}]}
        for s in (selection, "start", "one", "two")
    ]
    request = {"input": items, "model": "expected"}
    assert remote_input(request, [result], first, "expected", selection, markers)
    assert not remote_input(request, [result], first, "other", selection, markers)
    assert not remote_input(request, [result], {"input": []}, "expected", selection, markers)
    for i in range(4):
        damaged = dict(request, input=items[:i] + items[i + 1 :])
        assert not remote_input(damaged, [result], first, "expected", selection, markers)
    assert not remote_input(
        dict(request, input=items + items), [result], first, "expected", selection, markers
    )


test_clear()
test_remote_summary()
