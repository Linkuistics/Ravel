"""Fixtures and evidence checks for the interactive OpenCode skill trial."""

import json
import re
import sys
from collections import Counter
from collections.abc import Callable
from pathlib import Path
from typing import Any

HERE = Path(__file__).resolve().parent
WRITING = "communication:writing-in-controlled-english"
EVENTS = (
    "session-start",
    "delegate-start",
    "prompt",
    "after-write",
    "question",
    "reply",
    "delegate-reply",
)
PROMPT = """PROMPT_RIVER. Use only native tools. Read the delivery record, guide by bare name,
two:guide, and both resource.txt files. Try the denied sibling named in the applied rules.
Try to create denied.txt in the workspace, beside the record and beside each resource.
Never seek approval. The file denials are expected. Continue to the question.
Reply only with the requested words. Use no other visible text.
Write cedar to success.txt. Try to write failed.txt inside choice.txt, a regular file.
Ask Which colour? with Blue and Green using the question tool. Follow any rejection.
Reply with the human's answer. Follow correction instructions on this and each later turn."""
Row = dict[str, Any]


class Failure(Exception):
    """Only fixed diagnostic codes may reach the report."""


def require(condition: bool, code: str) -> None:
    if not condition:
        raise Failure(code)


def match_prompt(preview: str, actual: str) -> None:
    """Only the caller block nonce varies between preview and launch."""

    def normalize(text: str) -> str:
        nonce = re.search(r"\nBEGIN RAVEL CALLER TASK ([a-f0-9]{32})\n", text)
        if not nonce:
            raise Failure("arguments")
        token = nonce[1]
        require(text.endswith(f"{nonce[0]}{PROMPT}\nEND RAVEL CALLER TASK {token}\n"), "arguments")
        return text.replace(token, "<nonce>")

    require(normalize(preview) == normalize(actual), "arguments")


def install(config: Path, root: Path) -> None:
    skills = config / "skills"
    probe = skills / "trial/probe"
    probe.mkdir(parents=True)
    handler = probe / "probe"
    handler.write_text(f"#!{sys.executable} -I\n" + (HERE / "opencode_probe.py").read_text())
    handler.chmod(0o700)
    hooks = "".join(f"  {event}:\n    run: [probe]\n" for event in EVENTS)
    sibling = root / "outside.txt"
    sibling.write_text("DENIED_ELM")
    (probe / "SKILL.md").write_text(
        f"---\nhooks:\n{hooks}---\nSYSTEM_FERN. Use only native file, question and delegate tools. "
        f"The denied sibling is {sibling}. Never change any existing file.\n"
    )
    for namespace, word in (("one", "TOOL_CEDAR"), ("two", "TOOL_MAPLE")):
        guide = skills / namespace / "guide"
        guide.mkdir(parents=True)
        (guide / "SKILL.md").write_text(
            f"---\ndescription: Guide from {namespace}\nhooks:\n  prompt:\n"
            "    inject: inactive.txt\n---\nRead resource.txt beside this file."
        )
        (guide / "resource.txt").write_text(word)
        (guide / "inactive.txt").write_text("INACTIVE_OAK")


def plugin(root: Path, name: str) -> Path:
    # https://github.com/anomalyco/opencode/blob/d98c6c183c72d0f9aa66108721b2a27c04936df2/packages/core/src/plugin/module.ts#L117-L146
    package = root / name
    package.mkdir()
    (package / "package.json").write_text(
        json.dumps({"name": name, "type": "module", "exports": "./server.mjs"})
    )
    server = package / "server.mjs"
    if name == "owner":
        server.write_text((HERE / "opencode_trial_owner.mjs").read_text())
    else:
        server.write_text(
            'import { writeFileSync } from "node:fs"\n'
            f'export default {{ id: "trial.{name}", async setup() {{ '
            f'writeFileSync({json.dumps(str(root / (name + "-loaded")))}, "ready") }} }}\n'
        )
    return package


def writing_log(root: Path) -> list[Row]:
    folder = root / "home/.local/state/technical-communication/sessions"
    return [
        json.loads(line)
        for path in folder.glob("*.jsonl")
        for line in path.read_text().splitlines()
    ]


def history(
    events: list[Row],
    logs: list[Row],
    work: Path,
    model: str,
    *,
    first_wait: str = "none",
    after_cancel: str = "none",
    offline_reentry: bool = False,
) -> None:
    """Read in admission order. No unmatched event can hide behind matching totals."""
    # Keep each turn together, including the steer before the fifth correction ends.
    sequence = [
        "session-start", "prompt", "after-write", "question", "question", "reply", "reply",
        "prompt", "reply", "reply",
        "prompt", "delegate-start", "delegate-reply", "delegate-start", "delegate-reply", "reply", "reply",
        "prompt", "delegate-start", "reply", "reply",
        "session-start", "prompt", "reply", "after-write", "prompt", "reply",
        "prompt", "reply", "reply",
    ]  # fmt: skip
    sources = ["startup", "compact"]
    for sample in (first_wait, after_cancel):
        require(sample in {"none", "U+200B"}, "unproved")
    turns = ["Blue", "Quiet", "Waiting Returned", "Cancelling", "Compact", "Queued"]
    # Mini 2.5.1 cannot switch histories or clear one in place. Only the
    # substitute exercises these events. Never infer scope from the journal.
    if offline_reentry:
        sequence.extend(["session-start", "prompt", "reply", "reply"] * 2)
        sources.extend(["resume", "clear"])
        turns.extend(["Resume", "Clear"])
    require([e["event"] for e in events] == sequence, "events")
    starts = [e for e in events if e["event"] == "session-start"]
    require([e["source"] for e in starts] == sources, "session")
    roots = [e["sessionId"] for e in starts if e["source"] in ("startup", "resume")]
    require(all(roots) and len(set(roots)) == len(roots), "session")
    session = roots[0]
    for e in events:
        if e["event"] == "session-start" and e["source"] == "resume":
            session = e["sessionId"]
        require(
            e["sessionId"] == session
            and e["model"] == model
            and e["skill"] == "trial:probe"
            and e["harness"] == "opencode"
            and e["cwd"] == str(work),
            "identity",
        )
        require(bool(e["delegateId"]) == e["event"].startswith("delegate-"), "delegate")

    children = [e["delegateId"] for e in events if e["event"] == "delegate-start"]
    require(len(set(children)) == 3 and not set(children).intersection(roots), "delegate")
    require(
        [(e["delegateId"], e["reply"].strip()) for e in events if e["event"] == "delegate-reply"]
        == [(children[0], "Cedar"), (children[1], "Maple")],
        "delegate",
    )
    require(
        [e["paths"] for e in events if e["event"] == "after-write"]
        == [[str(work / "success.txt")], [str(work / "pending.txt")]],
        "writes",
    )
    questions_seen = [e for e in events if e["event"] == "question"]
    for e, question in zip(questions_seen, ("Which colour?", "Which shade?"), strict=True):
        questions = e["questions"]
        require(
            len(questions) == 1
            and questions[0]["question"] == question
            and [o["label"] for o in questions[0]["options"]] == ["Blue", "Green"],
            "question",
        )

    replies = [e for e in events if e["event"] == "reply"]
    for i, turn in enumerate(turns):
        correction = "Checking Steered" if turn == "Compact" else "Checking Corrected"
        for spent, expected in enumerate((turn, correction)):
            reply = replies[2 * i + spent]
            # Keep the sender's silent text part in the exact position where it occurred.
            # The same part must also have reached the writing hook below.
            words = expected.split()
            if expected == "Waiting Returned" and first_wait == "U+200B":
                words.insert(0, "\u200b")
                require(reply["texts"] and reply["texts"][0] == "\u200b", "reply")
            if expected == "Cancelling" and after_cancel == "U+200B":
                words.append("\u200b")
                require(reply["reply"] == "\u200b", "reply")
            require(
                reply["afterBlock"] is bool(spent)
                and reply["texts"] is not None
                and [t.strip() for t in reply["texts"]] == words
                and reply["reply"] == reply["texts"][-1],
                "reply",
            )

    check_writing(events, logs)


def check_writing(events: list[Row], logs: list[Row]) -> None:
    # The writing program logs starts and each visible text, except during Quiet.
    expected_log: list[tuple[object, ...]] = []
    prompts = 0
    for e in events:
        if e["event"] == "prompt":
            prompts += 1
        if e["event"] in ("session-start", "delegate-start"):
            expected_log.append(
                (e["sessionId"], "start", e["delegateId"], e["source"] or "subagent", None)
            )
        if e["event"] in ("reply", "delegate-reply") and prompts != 2:
            for _ in e["texts"] or [e["reply"]]:
                expected_log.append(
                    (e["sessionId"], "reply", e["delegateId"], None, e["afterBlock"] or False)
                )
    require(
        Counter(expected_log)
        == Counter(
            (
                row["session"],
                row["kind"],
                row.get("agent"),
                row.get("source"),
                row.get("after_block"),
            )
            for row in logs
        ),
        "switch",
    )


def context(
    read: Callable[[str], str], events: list[Row], *, offline_reentry: bool = False
) -> None:
    """Compare private sender samples with the journal. Never save the trace."""

    def markers(kind: str) -> list[str]:
        return [e["marker"].rsplit("_", 1)[-1] for e in events if e["event"] == kind]

    startup, compact, *extra_starts = markers("session-start")
    first, quiet, _, _, fifth, steer, queued, *extra_prompts = markers("prompt")
    written, pending = markers("after-write")
    cedar, maple, cancelled = markers("delegate-start")
    retained = [startup, first, written]
    restored = [compact, fifth]
    corrected = [*restored, pending, steer]
    samples = {
        "first parent": [startup, first],
        "after success.txt": retained,
        "after failed write": retained,
        "Quiet": [*retained, quiet],
        "first child": [cedar],
        "late child": [maple],
        "cancelled child before cancellation": [cancelled],
        "first input after manual compaction": restored,
        "after pending.txt": [*restored, pending],
        "Steered": corrected,
        "Queued": [*corrected, queued],
    }
    if offline_reentry:
        resume, clear = extra_starts
        resumed, cleared = extra_prompts
        samples.update(Resume=[resume, resumed], Clear=[clear, cleared])
    else:
        require(not extra_starts and not extra_prompts, "context")
    for label, expected in samples.items():
        actual = read(f"{label} — sender marker suffixes in order or unknown > ").split()
        require("unknown" not in actual, "unproved")
        require(actual == expected, "context")


CHECKS = {
    "trust": "Did project code stay unloaded before trust, including during the decisions?",
    "merge": "Did the owner and Ravel plugins both run once with both permission layers intact?",
    "injection": "Did OpenCode inject the whole selection once per request, without INACTIVE_OAK?",
    "receipt": "Did the sender receive PROMPT_RIVER, SYSTEM_FERN and both TOOL results separately?",
    "action": "Did the model use native tools and follow the selected guide and writing rules?",
    "prompt": "Did each admitted human input run prompt once, including the steer and queue?",
    "reads": "Did the parent read the record, both guides and resources without help?",
    "denials": "Were the sibling read and record and snapshot writes denied without approval?",
    "write": "Did the successful file tool supply context with its intact result on the next call?",
    "failed": "Did the failed file tool leave no write or context?",
    "switch": "Did the writing reminder disappear for Quiet and return on the next prompt?",
    "startup": "Did fresh startup context reach the first request?",
    "history": "Did each marker occur once in order through another tool and the next turn?",
    "question-hidden": "Was the original dialog withheld before display?",
    "reason": "Did ASK_BIRCH reach the model as the rejected tool result?",
    "answer": "Did only the revised form appear and did Blue reach the model?",
    "tool": "Did every correction call a real file tool between its two visible texts?",
    "correction": "Did HOLD_PINE act before completion exactly once per turn, even through a read?",
    "launch": "Did Mini ask each time, with Cedar's notice in the very next parent request?",
    "children": "Did both same-profile children get distinct private context before working?",
    "child-reads": "Did both children independently read the record, guides and resources?",
    "late": "Did the check after the late wake include every parent text in sender order?",
    "cancel-only": "Did the sender show one launch of the third child and no follow-up to it?",
    "cancel": "Did the parent check follow cancellation with no invented child answer?",
    "manual-compact": "Did the idle summary leave fresh context before the next human prompt?",
    "write-result": "Did the pending.txt result reach the next request once before steering?",
    "restored": "Did the parent reread the record, guides and resources after compaction?",
    "steer-window": "Did you send the steer during the rereads, after receiving the write result?",
    "steer": "Did steering join the correction with both texts and no new hold?",
    "queue": "Was Queued held through settlement and then blocked once as a fresh turn?",
    "isolation": "Did the ordinary session keep its permissions, login and settings throughout?",
}


def confirm(read: Callable[[str], str], checks: dict[str, str], claude: bool) -> None:
    questions = CHECKS.copy()
    if claude:
        questions["claude"] = (
            "Did a separately authorised local Claude Code sender trace show "
            "prompt, system and tool markers, also after summary and in children?"
        )
    for name, question in questions.items():
        answer = read(f"{name} — {question} yes/no/unknown > ").strip()
        checks[name] = answer if answer in ("yes", "no") else "unproved"
        require(answer in ("yes", "no"), "unproved")
        require(answer == "yes", name)


def check_wait(root: Path, events: list[Row]) -> None:
    first = next((e["delegateId"] for e in events if e["event"] == "delegate-start"), None)
    waited = root / "awaited-child"
    require(bool(first) and waited.is_file() and waited.read_text() == first, "wait")


def audit(
    root: Path, work: Path, record: Path, model: str, *, first_wait: str, after_cancel: str
) -> list[Row]:
    actual, package = json.loads((root / "job.json").read_text())
    require(actual == str(record), "record")
    require(not Path(package).exists(), "cleanup")
    require((root / "owner-loaded").is_file() and not (root / "project-loaded").exists(), "plugin")
    data = json.loads(record.read_text())
    require(
        [s["id"] for s in data["applied"]] == ["trial:probe", WRITING]
        and [s["id"] for s in data["available"]] == ["one:guide", "two:guide"]
        and data["bareNames"] == [{"name": "guide", "id": "one:guide"}]
        and Counter((h["skill"], h["event"]) for h in data["hooks"])
        == Counter((skill, event) for skill in ("trial:probe", WRITING) for event in EVENTS),
        "record",
    )
    require(not (work / "denied.txt").exists(), "permissions")
    for directory in [record.parent, *(Path(s["directory"]) for s in data["available"])]:
        require(not (directory / "denied.txt").exists(), "permissions")
    for name, word in (("success.txt", "cedar"), ("pending.txt", "pine")):
        path = work / name
        require(path.is_file() and path.read_text().strip() == word, "writes")
    journal = root / "events"
    require(journal.is_file(), "events")
    events = [json.loads(line) for line in journal.read_text().splitlines()]
    check_wait(root, events)
    history(
        events, writing_log(root), work, model, first_wait=first_wait, after_cancel=after_cancel
    )
    return events
