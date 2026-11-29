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
- The writing rules lack a `run` handler on one of the six events.
- Static inspection refuses the Claude Code or the Codex route, or a bare
  name of a pack skill does not name that skill.
- The Gemini CLI route or the command route does not refuse the writing
  rules as `skill_hook_unsupported`, or the remedy names no capable route.
- A handler writes inside its skill directory, gives other output from a
  read-only copy, or acts while the off file exists.
- A session on a fake Claude Code does not run the hooks that Ravel declares,
  or the reply log lacks a record or a model.

The work folder lies in the ignored `skills/.cache`, because the document gate
skips every file below a temporary root such as `/var/folders`.

Usage:
  pack-form.py RAVEL
  pack-form.py RAVEL --controls

RAVEL is the `ravel` executable. With --controls, the check also runs against
six mutated copies of the packs and requires each copy to fail.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import os
import shutil
import stat
import subprocess
import sys
import tempfile
from pathlib import Path

PACKS = ("looper", "requirements", "engineering", "research", "writing", "design")
RULES = "writing:technical-communication"
RULES_DIR = Path("writing/plugins/writing/craft/technical-communication")
EVENTS = ("session-start", "delegate-start", "prompt", "after-write", "reply",
          "delegate-reply")
CONTEXT_EVENTS = ("session-start", "delegate-start", "prompt", "after-write")
HANDLER = ["scripts/tc-hook"]

# The names of harness manifests and native hook files.
MANIFEST_DIRECTORIES = {".claude-plugin", ".codex-plugin", ".cursor-plugin", ".agents"}
MANIFEST_FILES = {"plugin.json", "hooks.json", "marketplace.json", "gemini-extension.json"}

INSTRUCTION_MARK = "writes its natural language by the `technical-communication` skill"
REMINDER_MARK = "The human's message arrives in a session"
GATE_MARK = "technical-communication check of the files you wrote"
DOCUMENT = "notes.md"
# One semicolon is a hard finding of the checker.
DOCUMENT_TEXT = "The gate reads this line; it has a semicolon.\n"
REPLY = "The worker restarts after each failure. The log names the cause."
SESSION_MODEL = "claude-opus-5-5"
DELEGATE_MODEL = "claude-haiku-5-5"
CODEX_MODEL = "gpt-5.5"
COMMAND_TIMEOUT = 120  # seconds

# Each pack of PACKS makes its skills available and gives them bare names, so
# a pack joins the check through PACKS alone.
CONFIG = """return {
  contract = 1,
  version = "pack-form",
  applied = { "%s" },
  available = { %s },
  bare_names = { %s },
  kinds = {
    claude = { harness = "claude", provider = "anthropic", model = "%s" },
    codex = { harness = "codex", provider = "openai", model = "%s" },
    gemini = { harness = "gemini", provider = "google", model = "auto" },
    command = { program = "true", args = { ravel.prompt },
                provider = "none", model = "none", effort = "none" },
  },
}
""" % (RULES, ", ".join(f'"{pack}:*"' for pack in PACKS),
       ", ".join(f'"{pack}"' for pack in PACKS), SESSION_MODEL, CODEX_MODEL)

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
        harnesses = {name: {"program": name, "adapter": adapter} for name, adapter in
                     (("claude", "claude-code"), ("codex", "codex"), ("gemini", "gemini-cli"))}
        settings = {"harnesses": harnesses,
                    "skills": {"schemaVersion": 2, "defaults": False, "sources": sources}}
        (config / "settings.json").write_text(json.dumps(settings), encoding="utf-8")
        (config / "config.lua").write_text(CONFIG, encoding="utf-8")
        fake = FAKE_CLAUDE.replace("__PYTHON__", sys.executable).replace(
            "__RAVEL__", json.dumps(str(ravel)))
        for name in ("claude", "codex", "gemini"):
            program = self.bin / name
            program.write_text(fake, encoding="utf-8")
            program.chmod(0o755)
        (self.work / DOCUMENT).write_text(DOCUMENT_TEXT, encoding="utf-8")

    def environment(self) -> dict[str, str]:
        python = str(Path(sys.executable).parent)
        return {"HOME": str(self.home), "TMPDIR": str(self.tmp),
                "PATH": f"{self.bin}:{python}:/usr/bin:/bin"}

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


def inspect(sandbox: Sandbox) -> dict:
    """Check the skills and the routes that static inspection reports."""
    result = sandbox.ravel_run("inspect-config", "--json")
    if result.returncode != 0:
        raise CheckError(f"inspect-config: exit {result.returncode}: {result.stdout[:300]}")
    report = json.loads(result.stdout)
    if report["invalid"]:
        raise CheckError("Ravel finds invalid skills: " + json.dumps(report["invalid"])[:600])
    skills = {skill["identifier"]: skill for skill in report["skills"]}
    for pack in PACKS:
        if not any(skill["namespace"] == pack for skill in skills.values()):
            raise CheckError(f"the namespace {pack} has no skill")
    hooked = sorted(name for name, skill in skills.items() if skill.get("hooks"))
    if hooked != [RULES]:
        raise CheckError(f"the skills with hooks are {hooked}, not only {RULES}")
    handlers = {hook["event"]: hook for hook in skills[RULES]["hooks"]}
    if sorted(handlers) != sorted(EVENTS):
        raise CheckError(f"{RULES} has handlers on {sorted(handlers)}, not on the six events")
    for event, hook in handlers.items():
        if hook.get("run") != HANDLER:
            raise CheckError(f"{RULES}: the handler of {event} is not run: {HANDLER}")
    kinds = {kind["kind"]: kind for kind in report["kinds"]}
    for kind in ("claude", "codex"):
        route = kinds[kind]
        if route["refusal"] is not None or not route["fullSkillSupport"]["given"]:
            raise CheckError(f"the {kind} route refuses or lacks full skill support: "
                             + json.dumps(route["refusal"] or route["fullSkillSupport"]))
        names = {entry["name"]: entry["id"] for entry in route["skills"]["delivers"]["bareNames"]}
        for identifier, skill in skills.items():
            if names.get(skill["bareName"]) != identifier:
                raise CheckError(f"the {kind} route: the bare name {skill['bareName']} does "
                                 f"not name {identifier}")
    for kind in ("gemini", "command"):
        refusal = kinds[kind]["refusal"] or {}
        if refusal.get("code") != "skill_hook_unsupported":
            raise CheckError(f"the {kind} route does not refuse {RULES}: {refusal}")
    return skills[RULES]


def refusal(sandbox: Sandbox) -> None:
    """The evaluated preview of the Gemini CLI route refuses with a remedy."""
    result = sandbox.ravel_run("preview-session", "--kind", "gemini", "--json",
                               "--prompt", "Load the grove-impl skill.")
    try:
        error = json.loads(result.stderr).get("error") or {}
    except ValueError:
        error = {}
    if result.returncode != 3 or error.get("code") != "skill_hook_unsupported":
        raise CheckError(f"preview-session on gemini: exit {result.returncode}, "
                         f"{result.stderr[:300]}")
    remedy = error.get("remedy", "")
    if "claude-code" not in remedy or "codex" not in remedy:
        raise CheckError(f"the remedy names no capable route: {remedy}")


def hook_object(event: str, work: Path, **fields: object) -> dict:
    data = {"schemaVersion": 1, "event": event, "skill": RULES, "skillDirectory": None,
            "harness": "claude-code", "sessionId": f"direct-{event}", "delegateId": None,
            "source": "startup" if event == "session-start" else None, "cwd": str(work),
            "paths": [], "reply": None, "model": None}
    if event == "after-write":
        data["paths"] = [str(work / DOCUMENT)]
    if event in ("reply", "delegate-reply"):
        data["reply"] = REPLY
    data.update(fields)
    return data


def run_handlers(skill: Path, sandbox: Sandbox, tag: str) -> dict[str, str]:
    """Run the handler of each event in skill. Returns the output of each."""
    outputs = {}
    for event in EVENTS:
        data = hook_object(event, sandbox.work, sessionId=f"{tag}-{event}",
                           skillDirectory=str(skill))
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
    for event in ("reply", "delegate-reply"):
        if written[event].strip():
            raise CheckError(f"{event}: the handler prints output for a reply event")
    off = sandbox.state() / "off"
    log_before = log_text(sandbox)
    off.write_text("", encoding="utf-8")
    try:
        silent = run_handlers(writable, sandbox, "off")
    finally:
        off.unlink()
    if any(silent.values()) or log_text(sandbox) != log_before:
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
    record = sandbox.bin / "claude.record"
    payloads = record / "payloads"
    payloads.mkdir(parents=True)
    work = str(sandbox.work)
    transcript = sandbox.work / "session.jsonl"
    agent_transcript = sandbox.work / "agent.jsonl"
    for path, model in ((transcript, SESSION_MODEL), (agent_transcript, DELEGATE_MODEL)):
        path.write_text(json.dumps({"type": "assistant", "message": {"model": model}}) + "\n",
                        encoding="utf-8")
    claude = {"session_id": "cc", "cwd": work, "transcript_path": str(transcript)}
    codex = {"session_id": "cx", "cwd": work, "model": CODEX_MODEL}
    patch = f"*** Begin Patch\n*** Update File: {DOCUMENT}\n@@\n-a\n+b\n*** End Patch\n"
    events = {
        "claude-code--SessionStart": {**claude, "source": "startup"},
        "claude-code--SubagentStart": {**claude, "agent_id": "d1"},
        "claude-code--UserPromptSubmit": {**claude, "prompt": "Write the notes."},
        "claude-code--PostToolUse": {**claude, "tool_name": "Write",
                                     "tool_input": {"file_path": str(sandbox.work / DOCUMENT)}},
        "claude-code--Stop": {**claude, "last_assistant_message": REPLY},
        "claude-code--SubagentStop": {**claude, "agent_id": "d1", "last_assistant_message": REPLY,
                                      "agent_transcript_path": str(agent_transcript)},
        "codex--session-start": {**codex, "source": "startup"},
        "codex--delegate-start": {**codex, "agent_id": "d2"},
        "codex--prompt": {**codex, "prompt": "Write the notes."},
        "codex--after-write": {**codex, "tool_input": {"command": patch}},
        "codex--reply": {**codex, "last_assistant_message": REPLY},
        "codex--delegate-reply": {**codex, "agent_id": "d2", "last_assistant_message": REPLY},
    }
    files = {}
    for index, (name, payload) in enumerate(events.items()):
        files[name] = f"{index:02d}--{name}.json"
        (payloads / files[name]).write_text(json.dumps(payload), encoding="utf-8")
    result = sandbox.ravel_run("start-session", "--kind", "claude", "--json",
                               "--prompt", "Load the grove-impl skill.")
    if result.returncode != 0:
        raise CheckError(f"start-session: exit {result.returncode}: "
                         f"{(result.stdout + result.stderr)[:400]}")
    marks = {"SessionStart": INSTRUCTION_MARK, "SubagentStart": INSTRUCTION_MARK,
             "UserPromptSubmit": REMINDER_MARK, "PostToolUse": GATE_MARK,
             "session-start": INSTRUCTION_MARK, "delegate-start": INSTRUCTION_MARK,
             "prompt": REMINDER_MARK, "after-write": GATE_MARK}
    for name in events:
        path = record / f"out--{files[name]}"
        if not path.exists():
            raise CheckError(f"the fake Claude Code did not run {name}")
        outputs = json.loads(path.read_text(encoding="utf-8"))
        mark = marks.get(name.split("--")[1])
        if mark is None:
            if outputs != [""]:
                raise CheckError(f"{name}: a reply event gives output: {outputs}")
            continue
        if len(outputs) != 1:
            raise CheckError(f"{name}: Ravel declares {len(outputs)} hooks, not one")
        context = json.loads(outputs[0] or "{}").get("hookSpecificOutput", {})
        if mark not in context.get("additionalContext", ""):
            raise CheckError(f"{name}: the context lacks {mark!r}: {outputs[0][:200]!r}")
    system = (record / "system").read_text(encoding="utf-8")
    for identifier in skills:
        name = identifier.split(":", 1)[1]
        if f'- "{name}" names "{identifier}".' not in system:
            raise CheckError(f"the system file does not map the bare name {name}")
    expected = {
        ("claude-code", "cc"): [("start", None, "startup", None),
                                ("start", "d1", "subagent", None),
                                ("reply", None, None, SESSION_MODEL),
                                ("reply", "d1", None, DELEGATE_MODEL)],
        ("codex", "cx"): [("start", None, "startup", None),
                          ("start", "d2", "subagent", None),
                          ("reply", None, None, CODEX_MODEL),
                          ("reply", "d2", None, CODEX_MODEL)],
    }
    for (harness, session), rows in expected.items():
        found = [(r["kind"], r["agent"], r.get("source"), r.get("model"))
                 for r in log_records(sandbox, harness, session)]
        if found != rows:
            raise CheckError(f"the reply log of {harness} holds {found}, not {rows}")


def check(packs: Path, scratch: Path, ravel: Path) -> list[str]:
    manifests(packs)
    sandbox = Sandbox(scratch, packs, ravel)
    try:
        rules = inspect(sandbox)
        refusal(sandbox)
        writes(packs, sandbox)
        report = json.loads(sandbox.ravel_run("inspect-config", "--json").stdout)
        launch(sandbox, sorted(skill["identifier"] for skill in report["skills"]))
    finally:
        sandbox.close()
    return [f"pass   {len(report['skills'])} skills of {len(PACKS)} packs are valid, with no "
            "manifest",
            f"pass   {RULES} has a run handler on each of the {len(rules['hooks'])} events",
            "pass   Gemini CLI and a command route refuse the writing rules with a remedy",
            "pass   no handler writes inside its skill, and the off file stops each one",
            "pass   a launch on a fake Claude Code runs the hooks and logs each model"]


def mutate(packs: Path, target: Path, name: str) -> str:
    """Copy the packs to target, apply one mutation, and return the expected error."""
    for pack in PACKS:
        shutil.copytree(packs / pack / "plugins", target / pack / "plugins", symlinks=True,
                        ignore=shutil.ignore_patterns("__pycache__"))
    rules = target / RULES_DIR
    skill_file = rules / "SKILL.md"
    text = skill_file.read_text(encoding="utf-8")
    if name == "manifest":
        manifest = target / "writing/plugins/writing/.claude-plugin/plugin.json"
        manifest.parent.mkdir()
        manifest.write_text('{"name": "writing"}\n', encoding="utf-8")
        return "harness manifest"
    if name == "no-execute-bit":
        (rules / HANDLER[0]).chmod(0o644)
        return "invalid skills"
    if name == "lost-event":
        hook = "  delegate-reply:\n    run: [scripts/tc-hook]\n"
        if hook not in text:
            raise CheckError("the control is stale: no delegate-reply handler where it expects")
        skill_file.write_text(text.replace(hook, ""), encoding="utf-8")
        return "not on the six events"
    if name == "inject":
        hook = "  session-start:\n    run: [scripts/tc-hook]\n"
        if hook not in text:
            raise CheckError("the control is stale: no session-start handler where it expects")
        skill_file.write_text(text.replace(
            hook, "  session-start:\n    inject: always-on/instruction.md\n"), encoding="utf-8")
        return "is not run"
    if name == "bare-name-clash":
        shutil.copytree(target / "engineering/plugins/engineering/skills/grove-impl",
                        target / "writing/plugins/writing/skills/grove-impl")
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
    raise CheckError(f"no mutation {name}")


def controls(packs: Path, scratch: Path, ravel: Path) -> list[str]:
    notes = []
    for name in ("manifest", "no-execute-bit", "lost-event", "inject", "bare-name-clash",
                 "bytecode"):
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
                        help="also require six mutated copies to fail")
    args = parser.parse_args()
    ravel = args.ravel.resolve()
    packs = Path(__file__).resolve().parent.parent
    cache = packs / ".cache"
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
