#!/usr/bin/env python3
"""The hook core of the writing-in-controlled-english skill.

Ravel runs `tc-hook` with no argument for each hook in the skill's front
matter, with the hook object of the form on standard input. The object names
the event. The form is the hook contract of Ravel's skill form, in Ravel's
launcher/docs/specs/skill-discovery.md, section "Hooks". Ravel maps each form
event to the native event of each harness, so the core reads one object on
every harness.

The core checks the off file first. Every path ends in exit 0, and the core
prints at most one JSON object. That object adds context, or for the events
`question` and `reply` it blocks with a message for the model. The event
`delegate-reply` prints nothing.
"""

import importlib.util
import json
import os
import re
import sys

# The hooks run in place from an installed source, such as a Homebrew keg, and
# a file written there changes the source's digest. The import of ste-lint.py
# below would otherwise write its bytecode into scripts/__pycache__. tc-hook
# passes -B too; this setting covers a run without the guard.
sys.dont_write_bytecode = True

SCRIPTS = os.path.dirname(os.path.realpath(__file__))
SKILL_DIR = os.path.dirname(SCRIPTS)
ALWAYS_ON = os.path.join(SKILL_DIR, "always-on")

GATE_MESSAGE_LIMIT = 1500
GATE_FINDING_LIMIT = 10
GATE_FILE_LIMIT = 1_000_000  # bytes; a larger file is not worth the delay

PROSE_SUFFIXES = (".md", ".markdown", ".txt")
DIAGRAM_SUFFIXES = {".d2": "d2", ".mmd": "mermaid", ".mermaid": "mermaid"}
TEMP_ROOTS = ("/tmp", "/private/tmp", "/var/folders", "/private/var/folders")
SKIPPED_DIRECTORIES = {".git", ".jj", "LICENSES", "vendor", "third_party",
                       "node_modules"}
LICENCE_PREFIXES = ("LICENSE", "LICENCE", "COPYING", "NOTICE")
HISTORIC_TASK = re.compile(r"^\d+-(DONE|ABANDONED)-")
GENERATED = ("@generated", "DO NOT EDIT")


def load_checker():
    """Load ste-lint.py by path, so the core runs the checker's own functions."""
    spec = importlib.util.spec_from_file_location(
        "ste_lint", os.path.join(SCRIPTS, "ste-lint.py"))
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


# --- the hook object of the form ----------------------------------------------

# The form events, and the core event that serves each one.
FORM_EVENTS = {"session-start": "session-start",
               "delegate-start": "subagent-start",
               "prompt": "prompt",
               "after-write": "write",
               "question": "question",
               "reply": "reply",
               "delegate-reply": "delegate-reply"}


class Form:
    """The hook object of the form, schema version 1.

    The object holds event, harness, sessionId, delegateId, source, cwd, paths,
    questions, reply, texts, afterBlock and model. A field that the harness
    does not supply is null, or an empty list for paths. Ravel places the
    context or the block of the output in the native output of the harness.
    """

    def __init__(self, hook):
        self.hook = hook
        self.harness = self.text("harness") or "unknown"
        self.session = self.text("sessionId")
        self.agent = self.text("delegateId")  # present only inside a delegate
        self.source = self.text("source")
        self.model = self.text("model")
        self.reply = self.text("reply") or ""
        self.cwd = self.text("cwd") or os.getcwd()
        self.questions = hook.get("questions")
        self.after_block = hook.get("afterBlock") is True

    def texts(self):
        """The texts of the turn, or the reply alone when Ravel cannot read them."""
        texts = self.hook.get("texts")
        if isinstance(texts, list) and all(isinstance(text, str) for text in texts):
            return texts
        return [self.reply]

    def text(self, field):
        value = self.hook.get(field)
        return value if isinstance(value, str) and value else None

    def written_paths(self):
        paths = self.hook.get("paths")
        if not isinstance(paths, list):
            return []
        return [path for path in paths if isinstance(path, str) and path]


# --- the layers ---------------------------------------------------------------

def read_text_file(path):
    with open(path, "rb") as fh:
        return fh.read().decode("utf-8")


def under(path, root):
    return path == root or path.startswith(root.rstrip(os.sep) + os.sep)


def is_temporary(path):
    roots = list(TEMP_ROOTS)
    if os.environ.get("TMPDIR"):
        roots.append(os.environ["TMPDIR"])
    roots += [os.path.realpath(root) for root in roots]
    candidates = {path, os.path.realpath(path)}
    return any(under(candidate, root) for candidate in candidates for root in roots)


def diagram_language(path):
    """The diagram language of a file name, or None."""
    return DIAGRAM_SUFFIXES.get(os.path.splitext(path)[1].lower())


def never_gated(path, text):
    """True for a file in a class that the gate skips.

    The skip set decides what the gate checks, not what an author converts.
    Upstream prose that a project adapts as its own converts, also inside
    `vendor` or `third_party`, although the gate does not check it there.
    """
    if not path.lower().endswith(PROSE_SUFFIXES) and diagram_language(path) is None:
        return True
    if is_temporary(path):
        return True
    parts = path.split(os.sep)
    name = parts[-1]
    if SKIPPED_DIRECTORIES.intersection(parts[:-1]):
        return True
    if name.upper().startswith(LICENCE_PREFIXES):
        return True
    if ".grove" in parts[:-1] and HISTORIC_TASK.match(name):
        return True
    head = "\n".join(text.splitlines()[:5])
    return any(mark in head for mark in GENERATED)


def display_path(path, cwd):
    relative = os.path.relpath(path, cwd)
    return path if relative.startswith("..") else relative


def gate_message(entries):
    """Build the gate's message from (file, hard findings) pairs, within the limit.

    Returns None when no file has a hard finding.
    """
    entries = [(name, found) for name, found in entries if found]
    if not entries:
        return None
    closing = ("The skill expects these findings fixed, or a justified departure "
               "marked, before you finish. If this document was not converted "
               "before your edit, convert it first, as its own change.")
    if all(f["rule"] == DIAGRAM_RULE for _, found in entries for f in found):
        closing = DIAGRAM_CLOSING
    elif any(f["rule"] == DIAGRAM_RULE for _, found in entries for f in found):
        closing += " " + DIAGRAM_CLOSING
    total = sum(len(found) for _, found in entries)
    listed = min(GATE_FINDING_LIMIT, total)
    while True:
        lines = ["writing-in-controlled-english check of the files you wrote:"]
        remaining = listed
        for name, found in entries:
            lines.append(f"{name}: {len(found)} finding{'' if len(found) == 1 else 's'}")
            for finding in found[:remaining]:
                lines.append(f"  {finding['line']}:{finding['col']} "
                             f"{finding['rule']}: {finding['message']}")
            remaining = max(0, remaining - len(found))
        if total > listed:
            lines.append(f"{total - listed} more findings are not listed.")
        lines.append(closing)
        message = "\n".join(lines)
        if len(message) <= GATE_MESSAGE_LIMIT or listed == 0:
            return message[:GATE_MESSAGE_LIMIT]
        listed -= 1


DIAGRAM_RULE = "coded-reference"
DIAGRAM_CLOSING = ("Write the text of each box and arrow in plain words: say what "
                   "the part does for the reader.")


def diagram_findings(checker, language, text, first_line=1):
    """The findings of the diagram check, in the shape of the checker's findings.

    The writing sitting of 4 December 2026 decided that the gate reports each
    task handle and option code in a diagram label, whatever the level of
    coded-reference."""
    return [{"line": first_line + f["line"] - 1, "col": f["col"], "rule": DIAGRAM_RULE,
             "message": f"The diagram text '{f['label'][:60]}' holds the code "
                        f"'{f['match']}'."}
            for f in checker.diagram_findings(text, language)]


def gate(checker, paths, cwd):
    entries = []
    for path in paths:
        path = os.path.normpath(path if os.path.isabs(path) else os.path.join(cwd, path))
        try:
            if os.path.getsize(path) > GATE_FILE_LIMIT:
                continue
            text = read_text_file(path)
        except (OSError, UnicodeDecodeError):
            continue
        if never_gated(path, text):
            continue
        language = diagram_language(path)
        if language is not None:
            found = diagram_findings(checker, language, text)
        else:
            result = checker.analyse(text, path, "auto", reply=False)
            found = [f for f in result["findings"] if f["level"] == checker.HARD]
            for fenced, first_line, body in checker.markdown_diagrams(text):
                found += diagram_findings(checker, fenced, body, first_line)
            found.sort(key=lambda f: (f["line"], f["col"]))
        entries.append((display_path(path, cwd), found))
    return gate_message(entries)


def always_on_text(name):
    with open(os.path.join(ALWAYS_ON, name), encoding="utf-8") as fh:
        return fh.read().strip()


def handle(hook, event, checker):
    """Serve one event. Returns ("context", TEXT), ("block", MESSAGE) or None."""
    if event in ("session-start", "subagent-start"):
        text = always_on_text("instruction.md")
        source = "subagent" if event == "subagent-start" else hook.source
        checker.log_start(hook.harness, hook.session, hook.agent, source)
        return "context", text
    if event == "prompt":
        return "context", always_on_text("reminder.md")
    if event == "write":
        return "context", gate(checker, hook.written_paths(), hook.cwd)
    if event == "question":
        return "block", checker.question_block(hook.questions)
    if event == "reply":
        # Ravel ignores a second block in a turn, so the core needs no guard.
        texts = hook.texts()
        checker.log_turn(texts, hook.harness, hook.session, hook.agent, hook.model,
                         hook.after_block)
        return "block", checker.turn_block(texts)
    if event == "delegate-reply":
        checker.log_turn([hook.reply], hook.harness, hook.session, hook.agent,
                         hook.model)
    return None


def read_object():
    """The JSON object on standard input, or None."""
    raw = sys.stdin.buffer.read().decode("utf-8", errors="replace")
    payload = json.loads(raw) if raw.strip() else {}
    return payload if isinstance(payload, dict) else None


def main(argv):
    # Ravel runs the core with no argument. The event is in the hook object.
    if len(argv) != 1:
        return 0
    checker = load_checker()
    if os.path.exists(os.path.join(checker.state_dir(), "off")):
        return 0
    hook = read_object()
    if hook is None or hook.get("schemaVersion") != 1:
        return 0
    event = FORM_EVENTS.get(hook.get("event"))
    if event is None:
        return 0
    output = handle(Form(hook), event, checker)
    if output and output[1]:
        # one complete object, written once; ASCII escapes survive any locale
        data = json.dumps({output[0]: output[1]}) + "\n"
        sys.stdout.buffer.write(data.encode("ascii"))
        sys.stdout.buffer.flush()
    return 0


if __name__ == "__main__":
    try:
        main(sys.argv)
    except BaseException:  # noqa: BLE001 - a hook failure never reaches the model
        pass
    sys.exit(0)
