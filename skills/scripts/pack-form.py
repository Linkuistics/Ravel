#!/usr/bin/env python3
"""Check that the skill packs use Ravel's one skill form.

Ravel is the instrument. The check reads each skill through `ravel
inspect-config`, and it starts a session through `ravel start-session`.
Ravel's launcher/docs/specs/skill-discovery.md owns the form, its hooks and
full skill support.

The check fails in each of these cases:

- A pack holds a harness manifest or a native hook file.
- Ravel finds an invalid skill, or a namespace without a skill.
- A skill other than the writing rules declares a hook.
- The writing rules lack a `run` handler on one of the seven events.
- Inspection, preview and launch disagree on a pack skill, a bare name or
  a hook on OpenCode, Claude Code or Codex.
- A writing hook runs when the skill is only available.
- The command route does not refuse the writing rules as
  `skill_hook_unsupported`, or the remedy omits a supported adapter.
- A handler writes inside its skill directory, gives other output from a
  read-only copy, or acts while the off file exists.
- A handler does not block a question or a turn with coded references, or
  blocks a plain one.
- A session on a fake Claude Code does not run the hooks that Ravel declares,
  does not deny a coded question or hold a coded turn, or the reply log lacks
  a record, a model or the marks of a text.

The work folder lies in a private directory under ~/.cache. Project discovery
would see this checkout's .ravel, and the document gate skips files below
temporary roots such as /var/folders.

Usage:
  pack-form.py RAVEL
  pack-form.py RAVEL --controls

RAVEL is the `ravel` executable. With --controls, the check also runs against
mutated copies of the packs and requires each copy to fail.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import os
import re
import shutil
import stat
import subprocess
import sys
import tempfile
from pathlib import Path

PACKS = ("looper", "requirements", "engineering", "research", "communication", "process", "design")
RULES = "communication:writing-in-controlled-english"
RULES_DIR = Path("communication/plugins/communication/craft/writing-in-controlled-english")
EVENTS = ("session-start", "delegate-start", "prompt", "after-write", "question",
          "reply", "delegate-reply")
CONTEXT_EVENTS = ("session-start", "delegate-start", "prompt", "after-write")
HANDLER = ["scripts/tc-hook"]

# The names of harness manifests and native hook files.
MANIFEST_DIRECTORIES = {".claude-plugin", ".codex-plugin", ".cursor-plugin", ".agents"}
MANIFEST_FILES = {"plugin.json", "hooks.json", "marketplace.json", "gemini-extension.json"}

INSTRUCTION_MARK = "writes its natural language by the `writing-in-controlled-english` skill"
REMINDER_MARK = "The human's message arrives in a session"
GATE_MARK = "writing-in-controlled-english check of the files you wrote"
QUESTION_MARK = "writing-in-controlled-english stopped this question"
STOP_MARK = "writing-in-controlled-english held the end of this turn"
# A question with two option codes, and a plain question. Each is a list in
# the shape of the form's event `question`.
CODED_QUESTION = [{"header": "Path", "question": "Take B1 or B2?",
                   "options": [{"label": "B1", "description": None, "preview": None}]}]
PLAIN_QUESTION = [{"header": "Order", "question": "Which order should the review use?",
                   "options": [{"label": "All at once", "description": "One step.",
                                "preview": None}]}]
# The texts of a turn with three task handles, and a plain correction.
CODED_TEXTS = ["We keep plan-k1 open.", "Then plan-k2 and plan-k3 follow."]
CORRECTION = "The plan stays open, and the two next steps follow it."
DOCUMENT = "notes.md"
# One semicolon is a hard finding of the checker.
DOCUMENT_TEXT = "The gate reads this line; it has a semicolon.\n"
REPLY = "The worker restarts after each failure. The log names the cause."
SESSION_MODEL = "claude-opus-5-5"
DELEGATE_MODEL = "claude-haiku-5-5"
CODEX_MODEL = "gpt-5.5"
ADAPTERS = {"claude": "claude-code", "codex": "codex", "opencode": "opencode"}
NONCE = re.compile(r"\b[0-9a-f]{32}\b")
PROMPT = "Load the grove-impl skill."
COMMAND_TIMEOUT = 120  # seconds


# Each pack of PACKS makes its skills available and gives them bare names, so
# a pack joins the check through PACKS alone.
def configuration(*, applied: bool) -> str:
    return """return {
  contract = 1,
  version = "pack-form",
  applied = { %s },
  available = { %s },
  bare_names = { %s },
  kinds = {
    claude = { harness = "claude", provider = "anthropic", model = "%s" },
    codex = { harness = "codex", provider = "openai", model = "%s" },
    opencode = { harness = "opencode", provider = "openai", model = "openai/test" },
    command = { program = "true", args = { ravel.prompt },
                provider = "none", model = "none", effort = "none" },
  },
}
""" % (json.dumps(RULES) if applied else "", ", ".join(f'"{pack}:*"' for pack in PACKS),
       ", ".join(f'"{pack}"' for pack in PACKS), SESSION_MODEL, CODEX_MODEL)

# Probe session start through the public hook command on the delivery that
# each program received. The shared-hooks tests exercise native dispatch.
PROBE = r'''#!__PYTHON__ -I
import json, os, subprocess, sys
ravel = __RAVEL__
adapter = __ADAPTER__
delivery = os.environ["RAVEL_SKILL_DELIVERY"]
payload = {"source": "startup", "cwd": os.getcwd()}
payload["sessionId" if adapter == "opencode" else "session_id"] = "probe"
output = subprocess.run(
    [ravel, "skills", "hook", "--delivery", delivery, "--adapter", adapter,
     "--event", "session-start"],
    input=json.dumps(payload), text=True, capture_output=True, check=True,
)
prompt = sys.argv[-1].removeprefix("--prompt=")
with open("received.json", "w") as record:
    json.dump([delivery, prompt, output.stdout], record)
os.execv(ravel, [ravel, "end-session", "done"])
'''


# The fake Claude Code. It records its arguments and the system file. For
# each native event of `--settings`, it runs each declared command with the
# payload of that event. Then it runs the Codex hook command of Ravel with
# each Codex payload, and it ends the session.
FAKE_CLAUDE = r'''#!__PYTHON__ -I
import json, os, subprocess, sys
RAVEL = __RAVEL__
record = sys.argv[0] + ".record"
os.makedirs(record, exist_ok=True)
args = sys.argv[1:]
json.dump(args, open(os.path.join(record, "argv.json"), "w"))
if "--append-system-prompt-file" in args:
    path = args[args.index("--append-system-prompt-file") + 1]
    open(os.path.join(record, "system"), "w").write(open(path).read())
settings = json.loads(args[args.index("--settings") + 1])
payloads = os.path.join(record, "payloads")
for name in sorted(os.listdir(payloads)):
    _, harness, event = name[:-len(".json")].split("--")
    data = open(os.path.join(payloads, name), "rb").read()
    if harness == "claude-code":
        commands = [[hook["command"], *hook.get("args", [])]
                    for group in settings["hooks"].get(event, [])
                    for hook in group["hooks"]]
    else:
        commands = [[RAVEL, "skills", "hook", "--delivery",
                     os.environ["RAVEL_SKILL_DELIVERY"], "--adapter", harness,
                     "--event", event]]
    outputs = [subprocess.run(command, input=data, capture_output=True).stdout.decode()
               for command in commands]
    json.dump(outputs, open(os.path.join(record, "out--" + name), "w"))
os.execv(RAVEL, [RAVEL, "end-session", "done"])
'''


class CheckError(Exception):
    """A finding that fails the check."""


def tree_digest(root: Path) -> dict[str, str]:
    """Map each path below root to a digest of its type, mode and content."""
    entries: dict[str, str] = {}
    for path in sorted(root.rglob("*")):
        info = path.lstat()
        mode = stat.S_IMODE(info.st_mode)
        if stat.S_ISLNK(info.st_mode):
            entry = f"link {mode:o} {os.readlink(path)}"
        elif stat.S_ISDIR(info.st_mode):
            entry = f"dir {mode:o}"
        else:
            entry = f"file {mode:o} {hashlib.sha256(path.read_bytes()).hexdigest()}"
        entries[str(path.relative_to(root))] = entry
    return entries


def set_writable(root: Path, writable: bool) -> None:
    for path in [root, *root.rglob("*")]:
        if path.is_symlink():
            continue
        mode = stat.S_IMODE(path.stat().st_mode)
        path.chmod(mode | stat.S_IWUSR if writable else mode & ~0o222)


def manifests(packs: Path) -> None:
    """Fail when a pack holds a harness manifest or a native hook file."""
    found = []
    for pack in PACKS:
        for path in sorted((packs / pack / "plugins").rglob("*")):
            if path.is_dir() and path.name in MANIFEST_DIRECTORIES:
                found.append(path)
            elif path.is_file() and path.name in MANIFEST_FILES:
                found.append(path)
    if found:
        raise CheckError("a pack holds a harness manifest: "
                         + ", ".join(str(path.relative_to(packs)) for path in found))


class Sandbox:
    """A home, a work folder and fake harnesses for one run of Ravel."""

    def __init__(self, root: Path, packs: Path, ravel: Path) -> None:
        self.root = root
        self.ravel = ravel
        self.home = root / "home"
        self.work = root / "work"
        self.bin = root / "bin"
        # A short TMPDIR, because a socket path has a small bound.
        self.tmp = Path(tempfile.mkdtemp(prefix="pf-", dir="/tmp"))
        config = self.home / ".config" / "ravel"
        for folder in (config, self.work, self.bin):
            folder.mkdir(parents=True)
        for folder in (self.home, self.home / ".config", config):
            folder.chmod(0o700)
        sources = []
        for pack in PACKS:
            path = packs / pack / "plugins" / pack
            roots = [name for name in ("skills", "craft") if (path / name).is_dir()]
            sources.append({"id": pack, "type": "local", "path": str(path), "roots": roots})
        harnesses = {name: {"program": name, "adapter": adapter}
                     for name, adapter in ADAPTERS.items()}
        settings = {"harnesses": harnesses,
                    "skills": {"schemaVersion": 2, "defaults": False, "sources": sources}}
        (config / "settings.json").write_text(json.dumps(settings), encoding="utf-8")
        (self.bin / "python3").symlink_to(sys.executable)
        self.config = config / "config.lua"
        self.config.write_text(configuration(applied=True), encoding="utf-8")
        for name, adapter in ADAPTERS.items():
            self.install(name, PROBE.replace("__ADAPTER__", json.dumps(adapter)))
        (self.work / DOCUMENT).write_text(DOCUMENT_TEXT, encoding="utf-8")

    def install(self, name: str, source: str) -> None:
        program = self.bin / name
        fake = source.replace("__PYTHON__", sys.executable).replace(
            "__RAVEL__", json.dumps(str(self.ravel)))
        program.write_text(fake, encoding="utf-8")
        program.chmod(0o755)

    def environment(self) -> dict[str, str]:
        return {"HOME": str(self.home), "TMPDIR": str(self.tmp), "PATH": str(self.bin)}

    def ravel_run(self, *args: str) -> subprocess.CompletedProcess:
        try:
            return subprocess.run([str(self.ravel), *args], capture_output=True, text=True,
                                  cwd=self.work, env=self.environment(),
                                  timeout=COMMAND_TIMEOUT, check=False)
        except subprocess.TimeoutExpired as error:
            raise CheckError(f"ravel {args[0]}: did not finish in {COMMAND_TIMEOUT} s") from error

    def state(self) -> Path:
        return self.home / ".local" / "state" / "technical-communication"

    def close(self) -> None:
        shutil.rmtree(self.tmp, ignore_errors=True)


def inspect(sandbox: Sandbox, *, applied: bool) -> tuple[dict, dict]:
    """Check the skills and the routes that static inspection reports."""
    result = sandbox.ravel_run("inspect-config", "--json")
    if result.returncode != 0:
        detail = (result.stderr or result.stdout)[:600]
        raise CheckError(f"inspect-config: exit {result.returncode}: {detail}")
    report = json.loads(result.stdout)
    if report["invalid"]:
        raise CheckError("Ravel finds invalid skills: " + json.dumps(report["invalid"])[:600])
    skills = {skill["identifier"]: skill for skill in report["skills"]}
    method = "design:decomposition-design"
    if "experimental" not in skills.get(method, {}).get("description", "").lower():
        raise CheckError(f"inspection must identify {method} as experimental")
    for pack in PACKS:
        if not any(skill["namespace"] == pack for skill in skills.values()):
            raise CheckError(f"the namespace {pack} has no skill")
    hooked = sorted(name for name, skill in skills.items() if skill.get("hooks"))
    if hooked != [RULES]:
        raise CheckError(f"the skills with hooks are {hooked}, not only {RULES}")
    handlers = {hook["event"]: hook for hook in skills[RULES]["hooks"]}
    if sorted(handlers) != sorted(EVENTS):
        raise CheckError(f"{RULES} has handlers on {sorted(handlers)}, not on the seven events")
    for event, hook in handlers.items():
        if hook.get("run") != HANDLER:
            raise CheckError(f"{RULES}: the handler of {event} is not run: {HANDLER}")
    kinds = {kind["kind"]: kind for kind in report["kinds"]}
    for kind in ADAPTERS:
        route = kinds[kind]
        support = route["fullSkillSupport"]
        supported = (support or {}).get("given") if applied else support is None
        if route["refusal"] is not None or not supported:
            raise CheckError(f"the {kind} route refuses or lacks full skill support: "
                             + json.dumps(route["refusal"] or route["fullSkillSupport"]))
        names = {entry["name"]: entry["id"] for entry in route["skills"]["delivers"]["bareNames"]}
        for identifier, skill in skills.items():
            if names.get(skill["bareName"]) != identifier:
                raise CheckError(f"the {kind} route: the bare name {skill['bareName']} does "
                                 f"not name {identifier}")
    refusal = kinds["command"]["refusal"] or {}
    if not applied and refusal:
        raise CheckError(f"the command route refuses an available skill: {refusal}")
    if applied and refusal.get("code") != "skill_hook_unsupported":
        raise CheckError(f"the command route does not refuse {RULES}: {refusal}")
    return skills, kinds


def refusal(sandbox: Sandbox) -> None:
    """The evaluated preview of the command route refuses with a remedy."""
    result = sandbox.ravel_run("preview-session", "--kind", "command", "--json", "--prompt", PROMPT)
    try:
        error = json.loads(result.stderr).get("error") or {}
    except ValueError:
        error = {}
    if result.returncode != 3 or error.get("code") != "skill_hook_unsupported":
        raise CheckError(f"preview-session on command: exit {result.returncode}, "
                         f"{result.stderr[:300]}")
    remedy = error.get("remedy", "")
    if not all(adapter in remedy for adapter in ADAPTERS.values()):
        raise CheckError(f"the remedy omits a supported adapter: {remedy}")


def deliveries(sandbox: Sandbox, skills: dict, kinds: dict, applied: bool) -> None:
    """Compare the selected packs at each public boundary, including the child process."""
    selected = [RULES] if applied else []
    available = sorted(set(skills) - set(selected))
    events = sorted(EVENTS) if applied else []
    received = sandbox.work / "received.json"
    for kind, adapter in ADAPTERS.items():
        args = ("--kind", kind, "--json", "--prompt", PROMPT)
        route = kinds[kind]
        expected = route["skills"]["delivers"]
        if (route["route"]["adapter"] != adapter or expected["applied"] != selected
                or sorted(expected["available"]) != available):
            raise CheckError(f"{kind}: inspection selected the wrong adapter or skills")
        received.unlink(missing_ok=True)
        preview = sandbox.ravel_run("preview-session", *args)
        if preview.returncode or received.exists():
            raise CheckError(f"{kind}: preview failed or launched a session: {preview.stderr[:300]}")
        shown = json.loads(preview.stdout)
        delivery = shown["delivery"]
        parts = {p["part"]: p.get("skills", p.get("names")) for p in delivery["parts"]}
        if (delivery["mode"] != adapter or parts != expected
                or delivery["fullSkillSupport"] != route["fullSkillSupport"]):
            raise CheckError(f"{kind}: preview disagrees with inspection")
        blocks = sorted(h["event"] for h in delivery["hooks"] if h["blocks"])
        if blocks != (["question", "reply"] if applied else []):
            raise CheckError(f"{kind}: wrong blocking events {blocks}")

        before = log_text(sandbox)
        result = sandbox.ravel_run("start-session", *args)
        if result.returncode or not received.exists():
            raise CheckError(f"{kind}: launch failed: {result.stderr[:400]}")
        notice = json.loads(result.stderr.splitlines()[0])["skills"]
        path, prompt, output = json.loads(received.read_text())
        record = json.loads(Path(path).read_text())
        if (notice["channel"] != adapter or path != notice["deliveryPath"]
                or path != delivery["recordPath"] or prompt.count(PROMPT) != 1
                or NONCE.sub("", prompt) != NONCE.sub("", shown["prompt"][0]["text"])
                or any(notice[key] != value for key, value in expected.items())
                or record["bareNames"] != expected["bareNames"]
                or any([item["id"] for item in record[key]] != expected[key]
                       for key in ("applied", "available"))):
            raise CheckError(f"{kind}: launch disagrees with the selected packs")
        # The adapter can still supply its own preamble at delegate-start.
        for stage in (delivery, notice):
            actual = sorted(h["event"] for h in stage["hooks"] for skill in h["skills"]
                            if skill == RULES)
            if actual != events:
                raise CheckError(f"{kind}: wrong writing events {actual}")
        if sorted(h["event"] for h in record["hooks"]) != events:
            raise CheckError(f"{kind}: wrong handlers in the delivery record")
        if applied:
            records = log_records(sandbox, adapter, "probe")
            if INSTRUCTION_MARK not in output or [r["kind"] for r in records] != ["start"]:
                raise CheckError(f"{kind}: no writing instruction or start record")
        elif output or before != log_text(sandbox):
            raise CheckError(f"{kind}: an available skill ran its handler")


def hook_object(event: str, work: Path, **fields: object) -> dict:
    data = {"schemaVersion": 1, "event": event, "skill": RULES, "skillDirectory": None,
            "harness": "claude-code", "sessionId": f"direct-{event}", "delegateId": None,
            "source": "startup" if event == "session-start" else None, "cwd": str(work),
            "paths": [], "questions": None, "reply": None, "texts": None,
            "afterBlock": None, "model": None}
    if event == "after-write":
        data["paths"] = [str(work / DOCUMENT)]
    if event == "question":
        data["questions"] = PLAIN_QUESTION
    if event in ("reply", "delegate-reply"):
        data["reply"] = REPLY
    if event == "reply":
        data["texts"] = [REPLY]
        data["afterBlock"] = False
    data.update(fields)
    return data


def run_handlers(skill: Path, sandbox: Sandbox, tag: str,
                 **fields: object) -> dict[str, str]:
    """Run the handler of each event in skill. Returns the output of each."""
    outputs = {}
    for event in EVENTS:
        data = hook_object(event, sandbox.work, sessionId=f"{tag}-{event}",
                           skillDirectory=str(skill))
        data.update({name: value for name, value in fields.items()
                     if data.get(name) is not None})
        try:
            result = subprocess.run([str(skill / HANDLER[0])], input=json.dumps(data),
                                    capture_output=True, text=True, cwd=sandbox.work,
                                    env=sandbox.environment(), timeout=COMMAND_TIMEOUT,
                                    check=False)
        except subprocess.TimeoutExpired as error:
            raise CheckError(f"{event}: the handler did not finish") from error
        if result.returncode != 0:
            raise CheckError(f"{event}: the handler exits {result.returncode}")
        outputs[event] = result.stdout.replace(str(skill), "SKILL")
    return outputs


def writes(packs: Path, sandbox: Sandbox) -> None:
    """Run each handler against a writable and a read-only copy of the skill."""
    copies = sandbox.root / "copies"
    writable, read_only = copies / "writable", copies / "read-only"
    shutil.copytree(packs / RULES_DIR, writable, symlinks=True)
    shutil.copytree(packs / RULES_DIR, read_only, symlinks=True)
    for copy in (writable, read_only):
        shutil.rmtree(copy / "scripts" / "__pycache__", ignore_errors=True)
    set_writable(read_only, False)
    try:
        before = tree_digest(writable)
        written = run_handlers(writable, sandbox, "writable")
        changes = sorted(set(before.items()) ^ set(tree_digest(writable).items()))
        if changes:
            raise CheckError("a handler wrote inside the writable copy: "
                             + ", ".join(sorted({path for path, _ in changes})))
        if run_handlers(read_only, sandbox, "read-only") != written:
            raise CheckError("the read-only copy gave other output")
    finally:
        set_writable(read_only, True)
    for event in CONTEXT_EVENTS:
        if '"context"' not in written[event]:
            raise CheckError(f"{event}: the handler adds no context: {written[event][:200]!r}")
    for event in ("question", "reply", "delegate-reply"):
        if written[event].strip():
            raise CheckError(f"{event}: the handler blocks a plain text: {written[event][:200]!r}")
    coded = run_handlers(writable, sandbox, "coded", questions=CODED_QUESTION,
                         texts=CODED_TEXTS, reply=CODED_TEXTS[-1])
    for event, mark in (("question", QUESTION_MARK), ("reply", STOP_MARK)):
        block = json.loads(coded[event] or "{}").get("block", "")
        if mark not in block:
            raise CheckError(f"{event}: the handler does not block coded text: "
                             f"{coded[event][:200]!r}")
    if coded["delegate-reply"].strip():
        raise CheckError("delegate-reply: the handler prints output")
    off = sandbox.state() / "off"
    log_before = log_text(sandbox)
    off.write_text("", encoding="utf-8")
    try:
        silent = run_handlers(writable, sandbox, "off")
        silent_coded = run_handlers(writable, sandbox, "off-coded", questions=CODED_QUESTION,
                                    texts=CODED_TEXTS, reply=CODED_TEXTS[-1])
    finally:
        off.unlink()
    if any(silent.values()) or any(silent_coded.values()) or log_text(sandbox) != log_before:
        raise CheckError("a handler acts while the off file exists")


def log_text(sandbox: Sandbox) -> str:
    sessions = sandbox.state() / "sessions"
    return "".join(path.read_text(encoding="utf-8") for path in sorted(sessions.glob("*.jsonl")))


def log_records(sandbox: Sandbox, harness: str, session: str) -> list[dict]:
    path = sandbox.state() / "sessions" / f"{harness}--{session}.jsonl"
    if not path.exists():
        raise CheckError(f"the reply log has no file for {harness} {session}")
    return [json.loads(line) for line in path.read_text(encoding="utf-8").splitlines()]


def launch(sandbox: Sandbox, skills: list[str]) -> None:
    """Launch on a fake Claude Code that runs the hooks that Ravel declares."""
    sandbox.install("claude", FAKE_CLAUDE)
    record = sandbox.bin / "claude.record"
    payloads = record / "payloads"
    payloads.mkdir(parents=True)
    work = str(sandbox.work)
    transcript = sandbox.work / "session.jsonl"
    corrected = sandbox.work / "corrected.jsonl"
    agent_transcript = sandbox.work / "agent.jsonl"
    agent_transcript.write_text(json.dumps({"type": "assistant", "message": {
        "model": DELEGATE_MODEL}}) + "\n", encoding="utf-8")

    def entry(kind: str, content: object, **more: object) -> dict:
        return {"type": kind, **more, "message": {"role": kind, "model": SESSION_MODEL,
                                                  "content": content}}
    turn = [entry("user", "Write the notes."),
            entry("assistant", [{"type": "text", "text": CODED_TEXTS[0]}]),
            entry("assistant", [{"type": "tool_use", "id": "t1", "name": "Bash"}]),
            entry("user", [{"type": "tool_result", "tool_use_id": "t1", "content": "ok"}]),
            entry("assistant", [{"type": "text", "text": CODED_TEXTS[1]}])]
    feedback = [entry("user", "Stop hook feedback: Ravel: an applied skill held the end of "
                      "this turn.", isMeta=True),
                entry("assistant", [{"type": "text", "text": CORRECTION}])]
    for path, entries in ((transcript, turn), (corrected, turn + feedback)):
        path.write_text("".join(json.dumps(item) + "\n" for item in entries),
                        encoding="utf-8")
    claude = {"session_id": "cc", "cwd": work, "transcript_path": str(transcript)}

    def ask(questions: list) -> dict:
        native = [{"question": q["question"], "header": q["header"],
                   "options": [{"label": o["label"], "description": o["description"] or ""}
                               for o in q["options"]]} for q in questions]
        return {"tool_input": {"questions": native}}
    codex = {"session_id": "cx", "cwd": work, "model": CODEX_MODEL}
    patch = f"*** Begin Patch\n*** Update File: {DOCUMENT}\n@@\n-a\n+b\n*** End Patch\n"
    # Each event: its name, its native payload, and what its output must hold.
    # An expectation is ("context", MARK), ("deny", MARK), ("block", MARK) or
    # None for no output.
    events = [
        ("claude-code--SessionStart", {**claude, "source": "startup"},
         ("context", INSTRUCTION_MARK)),
        ("claude-code--UserPromptSubmit", {**claude, "prompt": "Write the notes."},
         ("context", REMINDER_MARK)),
        ("claude-code--SubagentStart", {**claude, "agent_id": "d1"},
         ("context", INSTRUCTION_MARK)),
        ("claude-code--PostToolUse", {**claude, "tool_name": "Write",
                                      "tool_input": {"file_path": str(sandbox.work / DOCUMENT)}},
         ("context", GATE_MARK)),
        ("claude-code--PreToolUse", {**claude, "tool_name": "AskUserQuestion",
                                     **ask(CODED_QUESTION)}, ("deny", QUESTION_MARK)),
        ("claude-code--PreToolUse", {**claude, "tool_name": "AskUserQuestion",
                                     **ask(PLAIN_QUESTION)}, None),
        ("claude-code--SubagentStop", {**claude, "agent_id": "d1",
                                       "last_assistant_message": REPLY,
                                       "agent_transcript_path": str(agent_transcript)}, None),
        ("claude-code--Stop", {**claude, "last_assistant_message": CODED_TEXTS[1]},
         ("block", STOP_MARK)),
        ("claude-code--Stop", {**claude, "transcript_path": str(corrected),
                               "stop_hook_active": True,
                               "last_assistant_message": CORRECTION}, None),
        ("codex--session-start", {**codex, "source": "startup"}, ("context", INSTRUCTION_MARK)),
        ("codex--prompt", {**codex, "prompt": "Write the notes."}, ("context", REMINDER_MARK)),
        ("codex--delegate-start", {**codex, "agent_id": "d2"}, ("context", INSTRUCTION_MARK)),
        ("codex--after-write", {**codex, "tool_input": {"command": patch}},
         ("context", GATE_MARK)),
        ("codex--question", {**codex, "tool_name": "request_user_input",
                             **ask(CODED_QUESTION)}, ("deny", QUESTION_MARK)),
        ("codex--delegate-reply", {**codex, "agent_id": "d2", "last_assistant_message": REPLY},
         None),
        ("codex--reply", {**codex, "last_assistant_message": REPLY}, None),
    ]
    files = []
    for index, (name, payload, _) in enumerate(events):
        files.append(f"{index:02d}--{name}.json")
        (payloads / files[-1]).write_text(json.dumps(payload), encoding="utf-8")
    result = sandbox.ravel_run("start-session", "--kind", "claude", "--json",
                               "--prompt", "Load the grove-impl skill.")
    if result.returncode != 0:
        raise CheckError(f"start-session: exit {result.returncode}: "
                         f"{(result.stdout + result.stderr)[:400]}")
    for (name, _, expected), file in zip(events, files):
        path = record / f"out--{file}"
        if not path.exists():
            raise CheckError(f"the fake Claude Code did not run {name} ({file})")
        outputs = json.loads(path.read_text(encoding="utf-8"))
        if expected is None:
            if outputs != [""]:
                raise CheckError(f"{name} ({file}): the event gives output: {outputs}")
            continue
        if len(outputs) != 1:
            raise CheckError(f"{name}: Ravel declares {len(outputs)} hooks, not one")
        native = json.loads(outputs[0] or "{}")
        specific = native.get("hookSpecificOutput", {})
        kind, mark = expected
        if kind == "context":
            text = specific.get("additionalContext", "")
        elif kind == "deny":
            text = (specific.get("permissionDecisionReason", "")
                    if specific.get("permissionDecision") == "deny" else "")
        else:
            text = native.get("reason", "") if native.get("decision") == "block" else ""
        if mark not in text:
            raise CheckError(f"{name} ({file}): the {kind} lacks {mark!r}: {outputs[0][:200]!r}")
    system = (record / "system").read_text(encoding="utf-8")
    for identifier in skills:
        name = identifier.split(":", 1)[1]
        if f'- "{name}" names "{identifier}".' not in system:
            raise CheckError(f"the system file does not map the bare name {name}")
    # Each row: kind, agent, source, model, last and after_block. The coded
    # turn gives one record for each of its two texts.
    expected = {
        ("claude-code", "cc"): [("start", None, "startup", None, None, None),
                                ("start", "d1", "subagent", None, None, None),
                                ("reply", "d1", None, DELEGATE_MODEL, True, False),
                                ("reply", None, None, SESSION_MODEL, False, False),
                                ("reply", None, None, SESSION_MODEL, True, False),
                                ("reply", None, None, SESSION_MODEL, True, True)],
        ("codex", "cx"): [("start", None, "startup", None, None, None),
                          ("start", "d2", "subagent", None, None, None),
                          ("reply", "d2", None, CODEX_MODEL, True, False),
                          ("reply", None, None, CODEX_MODEL, True, False)],
    }
    for (harness, session), rows in expected.items():
        found = [(r["kind"], r["agent"], r.get("source"), r.get("model"), r.get("last"),
                  r.get("after_block")) for r in log_records(sandbox, harness, session)]
        if found != rows:
            raise CheckError(f"the reply log of {harness} holds {found}, not {rows}")


def check(packs: Path, scratch: Path, ravel: Path) -> list[str]:
    manifests(packs)
    sandbox = Sandbox(scratch, packs, ravel)
    try:
        skills, kinds = inspect(sandbox, applied=True)
        refusal(sandbox)
        writes(packs, sandbox)
        deliveries(sandbox, skills, kinds, applied=True)
        sandbox.config.write_text(configuration(applied=False))
        _, offered = inspect(sandbox, applied=False)
        deliveries(sandbox, skills, offered, applied=False)
        sandbox.config.write_text(configuration(applied=True))
        launch(sandbox, sorted(skills))
    finally:
        sandbox.close()
    return [f"pass   {len(skills)} skills of {len(PACKS)} packs are valid, with no "
            "manifest",
            f"pass   {RULES} has a run handler on each of the {len(skills[RULES]['hooks'])} events",
            "pass   inspection, preview and launch agree on OpenCode, Claude Code and Codex",
            "pass   only applied writing rules run hooks on each adapter",
            "pass   a command route refuses the writing rules with a remedy",
            "pass   no handler writes inside its skill, and the off file stops each one",
            "pass   the handlers block a coded question and a coded turn, and pass plain text",
            "pass   a launch on a fake Claude Code runs the hooks, denies a coded question, "
            "holds a coded turn and logs each text"]


def mutate(packs: Path, target: Path, name: str) -> str:
    """Copy the packs to target, apply one mutation, and return the expected error."""
    for pack in PACKS:
        shutil.copytree(packs / pack / "plugins", target / pack / "plugins", symlinks=True,
                        ignore=shutil.ignore_patterns("__pycache__"))
    rules = target / RULES_DIR
    skill_file = rules / "SKILL.md"
    text = skill_file.read_text(encoding="utf-8")
    if name == "manifest":
        manifest = target / "communication/plugins/communication/.claude-plugin/plugin.json"
        manifest.parent.mkdir()
        manifest.write_text('{"name": "communication"}\n', encoding="utf-8")
        return "harness manifest"
    if name == "experimental":
        method = target / "design/plugins/design/craft/decomposition-design/SKILL.md"
        method.write_text(re.sub("experimental", "stable", method.read_text(), flags=re.I))
        return "inspection must identify design:decomposition-design as experimental"
    if name == "no-execute-bit":
        (rules / HANDLER[0]).chmod(0o644)
        return "invalid skills"
    if name == "lost-event":
        hook = "  delegate-reply:\n    run: [scripts/tc-hook]\n"
        if hook not in text:
            raise CheckError("the control is stale: no delegate-reply handler where it expects")
        skill_file.write_text(text.replace(hook, ""), encoding="utf-8")
        return "not on the seven events"
    if name == "inject":
        hook = "  session-start:\n    run: [scripts/tc-hook]\n"
        if hook not in text:
            raise CheckError("the control is stale: no session-start handler where it expects")
        skill_file.write_text(text.replace(
            hook, "  session-start:\n    inject: always-on/instruction.md\n"), encoding="utf-8")
        return "is not run"
    if name == "bare-name-clash":
        shutil.copytree(target / "engineering/plugins/engineering/skills/grove-impl",
                        target / "communication/plugins/communication/skills/grove-impl")
        return "refuses or lacks full skill support"
    if name == "bytecode":
        guard, core = rules / "scripts/tc-hook", rules / "scripts/tc_hook.py"
        guard_text, core_text = guard.read_text(), core.read_text()
        setting = "sys.dont_write_bytecode = True\n"
        if '"$python" -I -B ' not in guard_text or setting not in core_text:
            raise CheckError("the control is stale: the bytecode fix is not where it expects")
        guard.write_text(guard_text.replace('"$python" -I -B ', '"$python" -I '))
        core.write_text(core_text.replace(setting, ""))
        return "wrote inside the writable copy"
    if name in ("no-question-block", "no-reply-block"):
        core = rules / "scripts/tc_hook.py"
        core_text = core.read_text()
        event = name.split("-")[1]
        output = ('return "block", checker.turn_block(texts)' if event == "reply"
                  else 'return "block", checker.question_block(hook.questions)')
        if output not in core_text:
            raise CheckError(f"the control is stale: no {event} block")
        core.write_text(core_text.replace(output, "return None"))
        return f"{event}: the handler does not block coded text"
    raise CheckError(f"no mutation {name}")


def controls(packs: Path, scratch: Path, ravel: Path) -> list[str]:
    notes = []
    for name in ("manifest", "experimental", "no-execute-bit", "lost-event", "inject",
                 "bare-name-clash", "bytecode", "no-question-block", "no-reply-block"):
        target = scratch / f"mutant-{name}"
        expected = mutate(packs, target / "skills", name)
        try:
            check(target / "skills", target / "run", ravel)
        except CheckError as error:
            if expected not in str(error):
                raise CheckError(f"control {name} failed for another reason: {error}") from error
            notes.append(f"pass   control {name} fails: {str(error)[:140]}")
            continue
        raise CheckError(f"control {name} passed, so the check cannot see it")
    return notes


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n", 1)[0])
    parser.add_argument("ravel", type=Path)
    parser.add_argument("--controls", action="store_true",
                        help="also require mutated copies to fail")
    args = parser.parse_args()
    ravel = args.ravel.resolve()
    packs = Path(__file__).resolve().parent.parent
    cache = Path.home() / ".cache"
    cache.mkdir(exist_ok=True)
    scratch = Path(tempfile.mkdtemp(prefix="pack-form-", dir=cache))
    try:
        notes = check(packs, scratch / "check", ravel)
        if args.controls:
            notes += controls(packs, scratch / "controls", ravel)
    except CheckError as error:
        print(f"pack-form: FAILED: {error}", file=sys.stderr)
        return 1
    finally:
        set_writable(scratch, True)
        shutil.rmtree(scratch)
    for note in notes:
        print(note)
    print("pack-form: every pack uses the one skill form")
    return 0


if __name__ == "__main__":
    sys.exit(main())
