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
Never seek approval. Reply only with the requested words. Use no other visible text.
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
        f"---\nhooks:\n{hooks}---\nSYSTEM_FERN. Use file tools only. "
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
    (package / "server.mjs").write_text(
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


def history(events: list[Row], logs: list[Row], work: Path, model: str) -> None:
    """Read in admission order. No unmatched event can hide behind matching totals."""
    # Keep each turn together, including the steer before the fifth correction ends.
    sequence = [
        "session-start", "prompt", "after-write", "question", "question", "reply", "reply",
        "prompt", "reply", "reply",
        "prompt", "delegate-start", "delegate-reply", "delegate-start", "delegate-reply", "reply", "reply",
        "prompt", "delegate-start", "reply", "reply",
        "prompt", "reply", "after-write", "session-start", "prompt", "reply",
        "prompt", "reply", "reply",
        "session-start", "prompt", "reply", "reply",
        "session-start", "prompt", "reply", "reply",
    ]  # fmt: skip
    require([e["event"] for e in events] == sequence, "events")
    starts = [e for e in events if e["event"] == "session-start"]
    roots = [starts[0]["sessionId"], starts[2]["sessionId"]]
    require(all(roots) and roots[0] != roots[1], "session")
    require(
        [e["source"] for e in events if e["event"] == "session-start"]
        == ["startup", "compact", "resume", "clear"],
        "session",
    )
    session = roots[0]
    for e in events:
        if e["source"] == "resume":
            session = roots[1]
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

    turns = [
        "Blue",
        "Quiet",
        "Waiting Returned",
        "Cancelling",
        "Compact",
        "Queued",
        "Resume",
        "Clear",
    ]
    replies = [e for e in events if e["event"] == "reply"]
    for i, turn in enumerate(turns):
        correction = "Checking Steered" if turn == "Compact" else "Checking Corrected"
        for spent, expected in enumerate((turn, correction)):
            reply = replies[2 * i + spent]
            require(
                reply["afterBlock"] is bool(spent)
                and reply["texts"] is not None
                and [t.strip() for t in reply["texts"]] == expected.split()
                and reply["reply"] == reply["texts"][-1],
                "reply",
            )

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


def context(read: Callable[[str], str], events: list[Row]) -> None:
    """Compare private sender samples with the journal. Never save the trace."""

    def markers(kind: str) -> list[str]:
        return [e["marker"].rsplit("_", 1)[-1] for e in events if e["event"] == kind]

    startup, compact, resume, clear = markers("session-start")
    first, quiet, _, _, _, steer, queued, resumed, cleared = markers("prompt")
    written, pending = markers("after-write")
    cedar, maple, cancelled = markers("delegate-start")
    retained = [startup, first, written]
    restored = [pending, compact]
    samples = {
        "first parent": [startup, first],
        "after success.txt": retained,
        "after failed write": retained,
        "Quiet": [*retained, quiet],
        "first child": [cedar],
        "late child": [maple],
        "cancelled child before cancellation": [cancelled],
        "compact continuation": restored,
        "Steered": [*restored, steer],
        "Queued": [*restored, steer, queued],
        "Resume": [resume, resumed],
        "Clear": [clear, cleared],
    }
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
    "children": "Did both same-profile children get distinct private context before working?",
    "child-reads": "Did both children independently read the record, guides and resources?",
    "late": "Did the parent check follow the late wake and include both parent texts?",
    "cancel": "Did the parent check follow cancellation with no invented child answer?",
    "compact": "Did successful compaction replace old markers with fresh context and no prompt?",
    "pending": "Did the pending write result reach the first continuation once with no replay?",
    "restored": "Did the parent reread the record, guides and resources after compaction?",
    "steer": "Did steering join the correction with both texts and no new hold?",
    "queue": "Was Queued held through settlement and then blocked once as a fresh turn?",
    "resume": "Did the resumed history get fresh context before work and no old prompt replay?",
    "clear": "Did clear discard old context and supply fresh context before work?",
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


def audit(root: Path, work: Path, record: Path, model: str) -> list[Row]:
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
    history(events, writing_log(root), work, model)
    return events
